mod app;
mod clipboard;
mod dpi;
mod event_loop;
mod events;
mod hotkey;
mod ime;
mod menu;
mod monitor;
mod painter;
mod proxy;
mod surface;
mod theme;
mod tray;
mod webview;
mod window;
mod window_store;

use magnus::{Error, Ruby};

#[magnus::init]
fn init(ruby: &Ruby) -> Result<(), Error> {
    let module = ruby.define_module("Ranma")?;

    dpi::define_dpi_classes(ruby, &module)?;
    window::define_window_class(ruby, &module)?;
    window::define_app_window_class(ruby, &module)?;
    event_loop::define_event_loop(ruby, &module)?;
    proxy::define_proxy_class(ruby, &module)?;
    monitor::define_monitor_class(ruby, &module)?;
    app::define_app(ruby, &module)?;
    menu::define_menu_classes(ruby, &module)?;
    tray::define_tray_class(ruby, &module)?;
    theme::define_theme_class(ruby, &module)?;
    clipboard::define_clipboard_class(ruby, &module)?;
    hotkey::define_hotkey_class(ruby, &module)?;
    webview::define_webview_class(ruby, &module)?;
    surface::define_surface_class(ruby, &module)?;
    painter::define_painter_classes(ruby, &module)?;

    Ok(())
}
