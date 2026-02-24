use std::cell::RefCell;
use std::sync::OnceLock;
use magnus::{function, gc, prelude::*, block::Proc, Error, Ruby, Symbol, Value};
use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget};

#[cfg(target_os = "macos")]
use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};

use crate::events::convert_window_event;
use crate::window_store;

#[derive(Debug)]
pub enum UserEvent {
    Exit,
    Redraw,
    MenuEvent(muda::MenuEvent),
    TrayEvent(tray_icon::TrayIconEvent),
}

static GLOBAL_PROXY: OnceLock<EventLoopProxy<UserEvent>> = OnceLock::new();

fn sym(ruby: &Ruby, name: &str) -> Symbol {
    ruby.sym_new(name).into()
}

thread_local! {
    static EVENT_LOOP_TARGET: RefCell<Option<*const EventLoopWindowTarget<UserEvent>>> = const { RefCell::new(None) };
    static EXIT_PROXY: RefCell<Option<tao::event_loop::EventLoopProxy<UserEvent>>> = const { RefCell::new(None) };
    static APP_MENU_HANDLER: RefCell<Option<Value>> = const { RefCell::new(None) };
}

pub fn with_event_loop_target<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&EventLoopWindowTarget<UserEvent>) -> R,
{
    EVENT_LOOP_TARGET.with(|cell| {
        let borrow = cell.borrow();
        borrow.map(|ptr| {
            let target = unsafe { &*ptr };
            f(target)
        })
    })
}

fn ranma_app_start(callback: Proc) -> Result<(), Error> {
    let mut event_loop = EventLoopBuilder::with_user_event().build();

    #[cfg(target_os = "macos")]
    {
        event_loop.set_activation_policy(ActivationPolicy::Regular);
        event_loop.set_activate_ignoring_other_apps(true);
    }

    let proxy = event_loop.create_proxy();
    EXIT_PROXY.with(|cell| {
        *cell.borrow_mut() = Some(proxy);
    });

    let _ = GLOBAL_PROXY.set(event_loop.create_proxy());

    // Set up muda menu event handler to forward events via the event loop proxy
    let menu_proxy = event_loop.create_proxy();
    muda::MenuEvent::set_event_handler(Some(move |event| {
        let _ = menu_proxy.send_event(UserEvent::MenuEvent(event));
    }));

    // Set up tray-icon event handler to forward events via the event loop proxy
    let tray_proxy = event_loop.create_proxy();
    tray_icon::TrayIconEvent::set_event_handler(Some(move |event| {
        let _ = tray_proxy.send_event(UserEvent::TrayEvent(event));
    }));

    // Set up the event loop target BEFORE calling the callback,
    // so that AppWindow.new can use it to create windows.
    EVENT_LOOP_TARGET.with(|cell| {
        let target: &EventLoopWindowTarget<UserEvent> = &event_loop;
        *cell.borrow_mut() = Some(target as *const _);
    });

    // Initialize hotkey manager before setup callback
    crate::hotkey::init_manager();

    // Call the setup callback BEFORE run().
    let result = callback.call::<_, Value>(());
    if let Err(e) = result {
        eprintln!("Ranma: Error in App.start callback: {}", e);
        return Err(e);
    }

    event_loop.run(move |event, event_loop_window_target, control_flow| {
        *control_flow = ControlFlow::Wait;

        // Allow Ruby background threads (e.g. image downloaders) to run.
        // Without this, the GVL is held continuously and other threads starve.
        unsafe { rb_sys::rb_thread_schedule(); }

        EVENT_LOOP_TARGET.with(|cell| {
            *cell.borrow_mut() = Some(event_loop_window_target as *const _);
        });

        let ruby = unsafe { Ruby::get_unchecked() };

        match event {
            Event::NewEvents(StartCause::Init) => {
                crate::tray::create_pending_trays();
            }
            Event::NewEvents(_) => {
                while let Ok(event) = global_hotkey::GlobalHotKeyEvent::receiver().try_recv() {
                    crate::hotkey::dispatch_hotkey_event(event.id());
                }
                crate::ime::dispatch_pending_preedit();
            }
            Event::UserEvent(UserEvent::Exit) => {
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::Redraw) => {
                window_store::request_redraw_all();
            }
            Event::UserEvent(UserEvent::MenuEvent(e)) => {
                APP_MENU_HANDLER.with(|cell| {
                    let borrow = cell.borrow();
                    if let Some(ref handler) = *borrow {
                        let hash = ruby.hash_new();
                        let _ = hash.aset(sym(&ruby, "type"), sym(&ruby, "menu_event"));
                        let _ = hash.aset(sym(&ruby, "menu_id"), e.id.0.clone());
                        let result: Result<Value, _> = handler.funcall("call", (hash,));
                        if let Err(err) = result {
                            eprintln!("Ranma: Error in menu event handler: {}", err);
                        }
                    }
                });
            }
            Event::UserEvent(UserEvent::TrayEvent(e)) => {
                if let tray_icon::TrayIconEvent::Click {
                    position,
                    button,
                    button_state: tray_icon::MouseButtonState::Up,
                    ..
                } = e
                {
                    if crate::tray::has_tray_event_handler() {
                        let hash = ruby.hash_new();
                        let _ = hash.aset(sym(&ruby, "type"), sym(&ruby, "tray_click"));
                        let _ = hash.aset(sym(&ruby, "x"), position.x);
                        let _ = hash.aset(sym(&ruby, "y"), position.y);
                        let btn_sym = match button {
                            tray_icon::MouseButton::Left => "left",
                            tray_icon::MouseButton::Right => "right",
                            tray_icon::MouseButton::Middle => "middle",
                        };
                        let _ = hash.aset(sym(&ruby, "button"), sym(&ruby, btn_sym));
                        crate::tray::call_tray_event_handler(&ruby, hash);
                    }
                }
            }
            Event::WindowEvent {
                event: ref win_event,
                window_id,
                ..
            } => {
                let event_hash = convert_window_event(&ruby, win_event);
                window_store::dispatch_event(&ruby, &window_id, event_hash);
            }
            Event::RedrawRequested(window_id) => {
                let hash = ruby.hash_new();
                let type_key: Symbol = ruby.sym_new("type").into();
                let type_val: Symbol = ruby.sym_new("redraw_requested").into();
                let _ = hash.aset(type_key, type_val);
                window_store::dispatch_event(&ruby, &window_id, hash);
            }
            Event::LoopDestroyed => {
                EVENT_LOOP_TARGET.with(|cell| {
                    *cell.borrow_mut() = None;
                });
                EXIT_PROXY.with(|cell| {
                    *cell.borrow_mut() = None;
                });
                APP_MENU_HANDLER.with(|cell| {
                    *cell.borrow_mut() = None;
                });
                window_store::clear_all();
                crate::menu::clear_all();
                crate::tray::clear_all();
                crate::hotkey::clear_all();
                crate::webview::clear_all();
                crate::monitor::clear_video_modes();
            }
            _ => {}
        }
    });
}

fn ranma_app_exit() -> Result<(), Error> {
    EXIT_PROXY.with(|cell| {
        if let Some(proxy) = cell.borrow().as_ref() {
            let _ = proxy.send_event(UserEvent::Exit);
        }
    });
    Ok(())
}

fn ranma_app_request_redraw() -> Result<(), Error> {
    if let Some(proxy) = GLOBAL_PROXY.get() {
        let _ = proxy.send_event(UserEvent::Redraw);
    }
    Ok(())
}

fn ranma_app_on_menu_event(handler: Value) -> Result<(), Error> {
    gc::register_mark_object(handler);
    APP_MENU_HANDLER.with(|cell| {
        *cell.borrow_mut() = Some(handler);
    });
    Ok(())
}

fn ranma_app_on_tray_event(handler: Value) -> Result<(), Error> {
    crate::tray::set_tray_event_handler(handler);
    Ok(())
}

pub fn define_app(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let app_class = module.define_class("App", ruby.class_object())?;
    app_class.define_singleton_method("start", function!(ranma_app_start, 1))?;
    app_class.define_singleton_method("exit", function!(ranma_app_exit, 0))?;
    app_class.define_singleton_method("request_redraw", function!(ranma_app_request_redraw, 0))?;
    app_class.define_singleton_method("on_menu_event", function!(ranma_app_on_menu_event, 1))?;
    app_class.define_singleton_method("on_tray_event", function!(ranma_app_on_tray_event, 1))?;
    Ok(())
}
