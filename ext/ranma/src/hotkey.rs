use std::cell::RefCell;
use std::collections::HashMap;
use magnus::{function, gc, method, prelude::*, Error, RArray, Ruby, Symbol, Value};
use global_hotkey::hotkey::{Code, Modifiers as GhModifiers};
use global_hotkey::GlobalHotKeyManager;

thread_local! {
    static HOTKEY_MANAGER: RefCell<Option<GlobalHotKeyManager>> = const { RefCell::new(None) };
    static HOTKEY_HANDLERS: RefCell<HashMap<u32, Value>> = RefCell::new(HashMap::new());
}

pub fn init_manager() {
    let manager = GlobalHotKeyManager::new().expect("Failed to create GlobalHotKeyManager");
    HOTKEY_MANAGER.with(|cell| {
        *cell.borrow_mut() = Some(manager);
    });
}

pub fn dispatch_hotkey_event(id: u32) {
    HOTKEY_HANDLERS.with(|cell| {
        let handlers = cell.borrow();
        if let Some(handler) = handlers.get(&id) {
            let result: Result<Value, _> = handler.funcall("call", ());
            if let Err(e) = result {
                eprintln!("Ranma: Error in hotkey handler: {}", e);
            }
        }
    });
}

pub fn clear_all() {
    HOTKEY_HANDLERS.with(|cell| {
        cell.borrow_mut().clear();
    });
    HOTKEY_MANAGER.with(|cell| {
        *cell.borrow_mut() = None;
    });
}

fn symbol_to_code(ruby: &Ruby, sym: Symbol) -> Result<Code, Error> {
    let name = unsafe { sym.to_s() }.map_err(|_| {
        Error::new(ruby.exception_type_error(), "Expected a Symbol for key")
    })?;
    let code = match name.as_ref() {
        "a" => Code::KeyA,
        "b" => Code::KeyB,
        "c" => Code::KeyC,
        "d" => Code::KeyD,
        "e" => Code::KeyE,
        "f" => Code::KeyF,
        "g" => Code::KeyG,
        "h" => Code::KeyH,
        "i" => Code::KeyI,
        "j" => Code::KeyJ,
        "k" => Code::KeyK,
        "l" => Code::KeyL,
        "m" => Code::KeyM,
        "n" => Code::KeyN,
        "o" => Code::KeyO,
        "p" => Code::KeyP,
        "q" => Code::KeyQ,
        "r" => Code::KeyR,
        "s" => Code::KeyS,
        "t" => Code::KeyT,
        "u" => Code::KeyU,
        "v" => Code::KeyV,
        "w" => Code::KeyW,
        "x" => Code::KeyX,
        "y" => Code::KeyY,
        "z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        "up" => Code::ArrowUp,
        "down" => Code::ArrowDown,
        "left" => Code::ArrowLeft,
        "right" => Code::ArrowRight,
        "home" => Code::Home,
        "end" => Code::End,
        "page_up" => Code::PageUp,
        "page_down" => Code::PageDown,
        "backspace" => Code::Backspace,
        "delete" => Code::Delete,
        "insert" => Code::Insert,
        "enter" => Code::Enter,
        "tab" => Code::Tab,
        "space" => Code::Space,
        "escape" => Code::Escape,
        "comma" => Code::Comma,
        "period" => Code::Period,
        "slash" => Code::Slash,
        "backslash" => Code::Backslash,
        "semicolon" => Code::Semicolon,
        "quote" => Code::Quote,
        "left_bracket" => Code::BracketLeft,
        "right_bracket" => Code::BracketRight,
        "minus" => Code::Minus,
        "equal" => Code::Equal,
        "backquote" => Code::Backquote,
        "caps_lock" => Code::CapsLock,
        "num_lock" => Code::NumLock,
        "scroll_lock" => Code::ScrollLock,
        "print_screen" => Code::PrintScreen,
        "pause" => Code::Pause,
        _ => {
            return Err(Error::new(
                ruby.exception_runtime_error(),
                format!("Unknown key: :{}", name),
            ));
        }
    };
    Ok(code)
}

fn symbols_to_modifiers(ruby: &Ruby, arr: RArray) -> Result<GhModifiers, Error> {
    let mut mods = GhModifiers::empty();
    for val in arr.into_iter() {
        let sym = Symbol::try_convert(val).map_err(|_| {
            Error::new(ruby.exception_type_error(), "Expected Symbol in modifiers array")
        })?;
        let name = unsafe { sym.to_s() }.map_err(|_| {
            Error::new(ruby.exception_type_error(), "Expected a Symbol for modifier")
        })?;
        match name.as_ref() {
            "alt" => mods |= GhModifiers::ALT,
            "shift" => mods |= GhModifiers::SHIFT,
            "control" | "ctrl" => mods |= GhModifiers::CONTROL,
            "super" | "meta" | "command" | "cmd" => mods |= GhModifiers::SUPER,
            _ => {
                return Err(Error::new(
                    ruby.exception_runtime_error(),
                    format!("Unknown modifier: :{}", name),
                ));
            }
        }
    }
    Ok(mods)
}

#[magnus::wrap(class = "Ranma::HotKey", free_immediately, size)]
pub struct RbHotKey {
    hotkey: global_hotkey::hotkey::HotKey,
}

unsafe impl Send for RbHotKey {}

impl RbHotKey {
    fn new(modifiers: RArray, key: Symbol) -> Result<Self, Error> {
        let ruby = unsafe { Ruby::get_unchecked() };
        let gh_mods = symbols_to_modifiers(&ruby, modifiers)?;
        let code = symbol_to_code(&ruby, key)?;
        let mods_opt = if gh_mods.is_empty() {
            None
        } else {
            Some(gh_mods)
        };
        let hotkey = global_hotkey::hotkey::HotKey::new(mods_opt, code);
        Ok(RbHotKey { hotkey })
    }

    fn id(&self) -> u32 {
        self.hotkey.id()
    }

    fn register(&self, handler: Value) -> Result<(), Error> {
        let ruby = unsafe { Ruby::get_unchecked() };
        gc::register_mark_object(handler);
        HOTKEY_MANAGER.with(|cell| {
            let borrow = cell.borrow();
            let manager = borrow.as_ref().ok_or_else(|| {
                Error::new(
                    ruby.exception_runtime_error(),
                    "GlobalHotKeyManager not initialized. Call App.start first.",
                )
            })?;
            manager.register(self.hotkey).map_err(|e| {
                Error::new(
                    ruby.exception_runtime_error(),
                    format!("Failed to register hotkey: {}", e),
                )
            })?;
            HOTKEY_HANDLERS.with(|h| {
                h.borrow_mut().insert(self.hotkey.id(), handler);
            });
            Ok(())
        })
    }

    fn unregister(&self) -> Result<(), Error> {
        let ruby = unsafe { Ruby::get_unchecked() };
        HOTKEY_MANAGER.with(|cell| {
            let borrow = cell.borrow();
            let manager = borrow.as_ref().ok_or_else(|| {
                Error::new(
                    ruby.exception_runtime_error(),
                    "GlobalHotKeyManager not initialized.",
                )
            })?;
            manager.unregister(self.hotkey).map_err(|e| {
                Error::new(
                    ruby.exception_runtime_error(),
                    format!("Failed to unregister hotkey: {}", e),
                )
            })?;
            HOTKEY_HANDLERS.with(|h| {
                h.borrow_mut().remove(&self.hotkey.id());
            });
            Ok(())
        })
    }

    fn inspect(&self) -> String {
        format!("#<Ranma::HotKey id={}>", self.hotkey.id())
    }
}

pub fn define_hotkey_class(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let class = module.define_class("HotKey", ruby.class_object())?;
    class.define_singleton_method("new", function!(RbHotKey::new, 2))?;
    class.define_method("id", method!(RbHotKey::id, 0))?;
    class.define_method("register", method!(RbHotKey::register, 1))?;
    class.define_method("unregister", method!(RbHotKey::unregister, 0))?;
    class.define_method("inspect", method!(RbHotKey::inspect, 0))?;
    class.define_method("to_s", method!(RbHotKey::inspect, 0))?;
    Ok(())
}
