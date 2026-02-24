use std::cell::RefCell;
use std::collections::HashMap;
use magnus::{gc, prelude::*, Ruby, RHash, Value};
use tao::window::{Window, WindowId};

struct WindowData {
    tao_window: Window,
    event_handler: Option<Value>,
}

thread_local! {
    static WINDOWS: RefCell<HashMap<WindowId, WindowData>> = RefCell::new(HashMap::new());
}

pub fn register(id: WindowId, window: Window) {
    WINDOWS.with(|windows| {
        windows.borrow_mut().insert(
            id,
            WindowData {
                tao_window: window,
                event_handler: None,
            },
        );
    });
}

pub fn with_window<F, R>(id: &WindowId, f: F) -> Option<R>
where
    F: FnOnce(&Window) -> R,
{
    WINDOWS.with(|windows| {
        let windows = windows.borrow();
        windows.get(id).map(|data| f(&data.tao_window))
    })
}

pub fn set_event_handler(id: &WindowId, handler: Value) {
    // Protect the handler from GC — it must survive across event loop iterations.
    gc::register_mark_object(handler);
    WINDOWS.with(|windows| {
        if let Some(data) = windows.borrow_mut().get_mut(id) {
            data.event_handler = Some(handler);
        }
    });
}

pub fn dispatch_event(_ruby: &Ruby, id: &WindowId, event_hash: RHash) {
    WINDOWS.with(|windows| {
        let windows = windows.borrow();
        if let Some(data) = windows.get(id) {
            if let Some(ref handler) = data.event_handler {
                let result: Result<Value, _> = handler.funcall("call", (event_hash,));
                if let Err(e) = result {
                    eprintln!("Ranma: Error in window event handler: {}", e);
                }
            }
        }
    });
}

pub fn remove(id: &WindowId) {
    WINDOWS.with(|windows| {
        windows.borrow_mut().remove(id);
    });
}

pub fn request_redraw_all() {
    WINDOWS.with(|windows| {
        let windows = windows.borrow();
        for data in windows.values() {
            data.tao_window.request_redraw();
        }
    });
}


pub fn clear_all() {
    WINDOWS.with(|windows| {
        windows.borrow_mut().clear();
    });
}
