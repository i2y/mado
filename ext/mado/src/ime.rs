//! macOS IME preedit support via ObjC runtime method swizzling.
//!
//! tao 0.34 only emits `ReceivedImeText` for committed text.
//! This module swizzles `setMarkedText:selectedRange:replacementRange:`
//! and `unmarkText` on tao's NSView to capture preedit (composition) text.
//!
//! When a candidate is selected from the IME candidate window,
//! macOS calls `unmarkText` WITHOUT calling `insertText:replacementRange:`.
//! This module detects that case and generates a commit event from the
//! last preedit text.
//!
//! The swizzled methods do NOT touch Ruby. They only store the preedit text
//! in a thread-local queue. Events are dispatched from the event loop via
//! `dispatch_pending_preedit()`.

#[cfg(target_os = "macos")]
use std::cell::RefCell;
#[cfg(target_os = "macos")]
use std::ffi::{c_char, c_void, CStr};
#[cfg(target_os = "macos")]
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_os = "macos")]
use magnus::{Ruby, Symbol};
#[cfg(target_os = "macos")]
use tao::window::WindowId;

// --- ObjC runtime FFI ---

#[cfg(target_os = "macos")]
type Id = *mut c_void;
#[cfg(target_os = "macos")]
type Sel = *mut c_void;
#[cfg(target_os = "macos")]
type Class = *mut c_void;
#[cfg(target_os = "macos")]
type Method = *mut c_void;
#[cfg(target_os = "macos")]
type Imp = *mut c_void;

#[cfg(target_os = "macos")]
#[repr(C)]
#[derive(Copy, Clone)]
struct NSRange {
    location: u64,
    length: u64,
}

#[cfg(target_os = "macos")]
extern "C" {
    fn sel_registerName(name: *const c_char) -> Sel;
    fn object_getClass(obj: Id) -> Class;
    fn class_getInstanceMethod(cls: Class, sel: Sel) -> Method;
    fn method_getImplementation(method: Method) -> Imp;
    fn method_setImplementation(method: Method, imp: Imp) -> Imp;
    fn objc_msgSend();
}

// --- Original IMPs ---

#[cfg(target_os = "macos")]
static mut ORIGINAL_SET_MARKED_TEXT: Option<
    unsafe extern "C" fn(Id, Sel, Id, NSRange, NSRange),
> = None;

#[cfg(target_os = "macos")]
static mut ORIGINAL_UNMARK_TEXT: Option<unsafe extern "C" fn(Id, Sel)> = None;

#[cfg(target_os = "macos")]
static mut ORIGINAL_INSERT_TEXT: Option<
    unsafe extern "C" fn(Id, Sel, Id, NSRange),
> = None;

// --- Pending preedit queue ---

#[cfg(target_os = "macos")]
thread_local! {
    static IME_WINDOW_ID: RefCell<Option<WindowId>> = RefCell::new(None);
    static PENDING_PREEDIT: RefCell<Option<(String, usize)>> = RefCell::new(None);
    static LAST_PREEDIT_TEXT: RefCell<String> = RefCell::new(String::new());
    static INSERT_TEXT_CALLED: RefCell<bool> = RefCell::new(false);
    static PENDING_COMMIT: RefCell<Option<String>> = RefCell::new(None);
}

#[cfg(target_os = "macos")]
static SWIZZLED: AtomicBool = AtomicBool::new(false);

// --- NSString helpers ---

#[cfg(target_os = "macos")]
unsafe fn nsstring_to_rust(obj: Id) -> String {
    if obj.is_null() {
        return String::new();
    }

    let string_sel = sel_registerName(b"string\0".as_ptr() as *const c_char);
    let responds_sel =
        sel_registerName(b"respondsToSelector:\0".as_ptr() as *const c_char);

    let responds_fn: unsafe extern "C" fn(Id, Sel, Sel) -> bool =
        std::mem::transmute(objc_msgSend as *const ());
    let has_string = responds_fn(obj, responds_sel, string_sel);

    let ns_string = if has_string {
        let get_string: unsafe extern "C" fn(Id, Sel) -> Id =
            std::mem::transmute(objc_msgSend as *const ());
        let s = get_string(obj, string_sel);
        if s.is_null() {
            return String::new();
        }
        s
    } else {
        obj
    };

    let utf8_sel = sel_registerName(b"UTF8String\0".as_ptr() as *const c_char);
    let get_utf8: unsafe extern "C" fn(Id, Sel) -> *const c_char =
        std::mem::transmute(objc_msgSend as *const ());
    let utf8_ptr = get_utf8(ns_string, utf8_sel);

    if utf8_ptr.is_null() {
        return String::new();
    }

    CStr::from_ptr(utf8_ptr).to_string_lossy().into_owned()
}

// --- Swizzled methods (NO Ruby access!) ---

#[cfg(target_os = "macos")]
unsafe extern "C" fn swizzled_set_marked_text(
    this: Id,
    cmd: Sel,
    string: Id,
    selected_range: NSRange,
    replacement_range: NSRange,
) {
    let text = nsstring_to_rust(string);
    let cursor_pos = (selected_range.location + selected_range.length) as usize;

    LAST_PREEDIT_TEXT.with(|cell| {
        *cell.borrow_mut() = text.clone();
    });
    INSERT_TEXT_CALLED.with(|cell| {
        *cell.borrow_mut() = false;
    });

    if let Some(original) = ORIGINAL_SET_MARKED_TEXT {
        original(this, cmd, string, selected_range, replacement_range);
    }

    PENDING_PREEDIT.with(|cell| {
        *cell.borrow_mut() = Some((text, cursor_pos));
    });
}

#[cfg(target_os = "macos")]
unsafe extern "C" fn swizzled_unmark_text(this: Id, cmd: Sel) {
    let insert_was_called = INSERT_TEXT_CALLED.with(|cell| *cell.borrow());
    let last_text = LAST_PREEDIT_TEXT.with(|cell| cell.borrow().clone());

    if !insert_was_called && !last_text.is_empty() {
        PENDING_COMMIT.with(|cell| {
            *cell.borrow_mut() = Some(last_text);
        });
    }

    PENDING_PREEDIT.with(|cell| {
        *cell.borrow_mut() = Some((String::new(), 0));
    });

    LAST_PREEDIT_TEXT.with(|cell| {
        cell.borrow_mut().clear();
    });
    INSERT_TEXT_CALLED.with(|cell| {
        *cell.borrow_mut() = false;
    });

    if let Some(original) = ORIGINAL_UNMARK_TEXT {
        original(this, cmd);
    }
}

#[cfg(target_os = "macos")]
unsafe extern "C" fn swizzled_insert_text(
    this: Id,
    cmd: Sel,
    string: Id,
    replacement_range: NSRange,
) {
    INSERT_TEXT_CALLED.with(|cell| {
        *cell.borrow_mut() = true;
    });
    LAST_PREEDIT_TEXT.with(|cell| {
        cell.borrow_mut().clear();
    });

    if let Some(original) = ORIGINAL_INSERT_TEXT {
        original(this, cmd, string, replacement_range);
    }
}

// --- Public API ---

#[cfg(target_os = "macos")]
pub fn setup_ime_swizzle(window_id: WindowId, ns_view_ptr: usize) {
    if SWIZZLED.load(Ordering::Relaxed) {
        IME_WINDOW_ID.with(|cell| {
            *cell.borrow_mut() = Some(window_id);
        });
        return;
    }

    unsafe {
        let view = ns_view_ptr as Id;
        if view.is_null() {
            return;
        }

        let class = object_getClass(view);

        // --- setMarkedText:selectedRange:replacementRange: ---
        let smt_sel = sel_registerName(
            b"setMarkedText:selectedRange:replacementRange:\0".as_ptr()
                as *const c_char,
        );
        let smt_method = class_getInstanceMethod(class, smt_sel);
        if !smt_method.is_null() {
            let original_imp = method_getImplementation(smt_method);
            ORIGINAL_SET_MARKED_TEXT = Some(std::mem::transmute(original_imp));

            let new_imp: unsafe extern "C" fn(Id, Sel, Id, NSRange, NSRange) =
                swizzled_set_marked_text;
            method_setImplementation(smt_method, new_imp as Imp);
        }

        // --- unmarkText ---
        let umt_sel =
            sel_registerName(b"unmarkText\0".as_ptr() as *const c_char);
        let umt_method = class_getInstanceMethod(class, umt_sel);
        if !umt_method.is_null() {
            let original_imp = method_getImplementation(umt_method);
            ORIGINAL_UNMARK_TEXT = Some(std::mem::transmute(original_imp));

            let new_imp: unsafe extern "C" fn(Id, Sel) = swizzled_unmark_text;
            method_setImplementation(umt_method, new_imp as Imp);
        }

        // --- insertText:replacementRange: ---
        let it_sel = sel_registerName(
            b"insertText:replacementRange:\0".as_ptr() as *const c_char,
        );
        let it_method = class_getInstanceMethod(class, it_sel);
        if !it_method.is_null() {
            let original_imp = method_getImplementation(it_method);
            ORIGINAL_INSERT_TEXT = Some(std::mem::transmute(original_imp));

            let new_imp: unsafe extern "C" fn(Id, Sel, Id, NSRange) =
                swizzled_insert_text;
            method_setImplementation(it_method, new_imp as Imp);
        }

        IME_WINDOW_ID.with(|cell| {
            *cell.borrow_mut() = Some(window_id);
        });

        SWIZZLED.store(true, Ordering::Relaxed);
    }
}

#[cfg(target_os = "macos")]
fn sym(ruby: &Ruby, name: &str) -> Symbol {
    ruby.sym_new(name).into()
}

#[cfg(target_os = "macos")]
pub fn dispatch_pending_preedit() {
    let ruby = unsafe { Ruby::get_unchecked() };

    // Dispatch pending preedit (composition text display)
    PENDING_PREEDIT.with(|cell| {
        if let Some((text, cursor_pos)) = cell.borrow_mut().take() {
            IME_WINDOW_ID.with(|wid_cell| {
                if let Some(window_id) = *wid_cell.borrow() {
                    let hash = ruby.hash_new();
                    let _ = hash.aset(sym(&ruby, "type"), sym(&ruby, "ime_preedit"));
                    let _ = hash.aset(sym(&ruby, "text"), text);
                    let _ = hash.aset(sym(&ruby, "cursor_pos"), cursor_pos);
                    crate::window_store::dispatch_event(&ruby, &window_id, hash);
                }
            });
        }
    });

    // Dispatch pending committed text (from candidate window selection)
    PENDING_COMMIT.with(|cell| {
        if let Some(text) = cell.borrow_mut().take() {
            IME_WINDOW_ID.with(|wid_cell| {
                if let Some(window_id) = *wid_cell.borrow() {
                    let hash = ruby.hash_new();
                    let _ = hash.aset(sym(&ruby, "type"), sym(&ruby, "received_ime_text"));
                    let _ = hash.aset(sym(&ruby, "text"), text);
                    crate::window_store::dispatch_event(&ruby, &window_id, hash);
                }
            });
        }
    });
}

#[cfg(not(target_os = "macos"))]
pub fn setup_ime_swizzle(
    _window_id: tao::window::WindowId,
    _ns_view_ptr: usize,
) {
}

#[cfg(not(target_os = "macos"))]
pub fn dispatch_pending_preedit() {}
