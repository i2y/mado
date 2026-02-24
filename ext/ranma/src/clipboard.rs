use magnus::{function, prelude::*, Error, Ruby};

fn ranma_clipboard_get_text() -> Result<String, Error> {
    let ruby = unsafe { Ruby::get_unchecked() };
    let mut clipboard = arboard::Clipboard::new().map_err(|e| {
        Error::new(
            ruby.exception_runtime_error(),
            format!("Failed to access clipboard: {}", e),
        )
    })?;
    clipboard.get_text().map_err(|e| {
        Error::new(
            ruby.exception_runtime_error(),
            format!("Failed to get clipboard text: {}", e),
        )
    })
}

fn ranma_clipboard_set_text(text: String) -> Result<(), Error> {
    let ruby = unsafe { Ruby::get_unchecked() };
    let mut clipboard = arboard::Clipboard::new().map_err(|e| {
        Error::new(
            ruby.exception_runtime_error(),
            format!("Failed to access clipboard: {}", e),
        )
    })?;
    clipboard.set_text(text).map_err(|e| {
        Error::new(
            ruby.exception_runtime_error(),
            format!("Failed to set clipboard text: {}", e),
        )
    })
}

fn ranma_clipboard_clear() -> Result<(), Error> {
    let ruby = unsafe { Ruby::get_unchecked() };
    let mut clipboard = arboard::Clipboard::new().map_err(|e| {
        Error::new(
            ruby.exception_runtime_error(),
            format!("Failed to access clipboard: {}", e),
        )
    })?;
    clipboard.clear().map_err(|e| {
        Error::new(
            ruby.exception_runtime_error(),
            format!("Failed to clear clipboard: {}", e),
        )
    })
}

pub fn define_clipboard_class(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let class = module.define_class("Clipboard", ruby.class_object())?;
    class.define_singleton_method("get_text", function!(ranma_clipboard_get_text, 0))?;
    class.define_singleton_method("set_text", function!(ranma_clipboard_set_text, 1))?;
    class.define_singleton_method("clear", function!(ranma_clipboard_clear, 0))?;
    Ok(())
}
