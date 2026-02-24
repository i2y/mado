use std::cell::RefCell;
use std::collections::HashMap;
use magnus::{function, gc, method, prelude::*, Error, Ruby, RHash, Value};
use tray_icon::TrayIconBuilder;

struct PendingTray {
    id: String,
    tooltip: Option<String>,
    icon: Option<(Vec<u8>, u32, u32)>,
    menu_id: Option<String>,
    visible: bool,
}

thread_local! {
    static TRAY_ICONS: RefCell<HashMap<String, tray_icon::TrayIcon>> = RefCell::new(HashMap::new());
    static PENDING_TRAYS: RefCell<Vec<PendingTray>> = RefCell::new(Vec::new());
    static TRAY_EVENT_HANDLER: RefCell<Option<Value>> = const { RefCell::new(None) };
}

pub fn set_tray_event_handler(handler: Value) {
    gc::register_mark_object(handler);
    TRAY_EVENT_HANDLER.with(|cell| {
        *cell.borrow_mut() = Some(handler);
    });
}

pub fn call_tray_event_handler(_ruby: &Ruby, hash: RHash) {
    TRAY_EVENT_HANDLER.with(|cell| {
        let borrow = cell.borrow();
        if let Some(ref handler) = *borrow {
            let result: Result<Value, _> = handler.funcall("call", (hash,));
            if let Err(e) = result {
                eprintln!("Ranma: Error in tray event handler: {}", e);
            }
        }
    });
}

pub fn has_tray_event_handler() -> bool {
    TRAY_EVENT_HANDLER.with(|cell| cell.borrow().is_some())
}

pub fn create_pending_trays() {
    PENDING_TRAYS.with(|cell| {
        let pending: Vec<PendingTray> = cell.borrow_mut().drain(..).collect();
        for tray_cfg in pending {
            let mut builder = TrayIconBuilder::new().with_id(tray_cfg.id.clone());
            if let Some(ref tooltip) = tray_cfg.tooltip {
                builder = builder.with_tooltip(tooltip);
            }
            if let Some((rgba, width, height)) = tray_cfg.icon {
                if let Ok(icon) = tray_icon::Icon::from_rgba(rgba, width, height) {
                    builder = builder.with_icon(icon);
                }
            }
            if let Some(ref menu_id) = tray_cfg.menu_id {
                let menu_id_clone = menu_id.clone();
                crate::menu::with_menu(&menu_id_clone, |menu| {
                    // We need to take ownership of builder temporarily
                    builder = std::mem::replace(&mut builder, TrayIconBuilder::new())
                        .with_menu(Box::new(menu.clone()));
                });
            }
            match builder.build() {
                Ok(tray_icon) => {
                    if !tray_cfg.visible {
                        let _ = tray_icon.set_visible(false);
                    }
                    TRAY_ICONS.with(|icons| {
                        icons.borrow_mut().insert(tray_cfg.id, tray_icon);
                    });
                }
                Err(e) => eprintln!("Ranma: Failed to create tray icon: {}", e),
            }
        }
    });
}

pub fn clear_all() {
    TRAY_ICONS.with(|cell| cell.borrow_mut().clear());
    PENDING_TRAYS.with(|cell| cell.borrow_mut().clear());
    TRAY_EVENT_HANDLER.with(|cell| *cell.borrow_mut() = None);
}

#[magnus::wrap(class = "Ranma::TrayIcon", free_immediately, size)]
pub struct RbTrayIcon {
    tray_id: String,
}

fn default_icon_rgba() -> (Vec<u8>, u32, u32) {
    // 22x22 simple filled circle icon (suitable for macOS menu bar)
    let size: u32 = 22;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let center = size as f64 / 2.0;
    let radius = center - 2.0;
    for y in 0..size {
        for x in 0..size {
            let dx = x as f64 - center;
            let dy = y as f64 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = ((y * size + x) * 4) as usize;
            if dist <= radius {
                // Dark gray filled circle
                rgba[idx] = 80;     // R
                rgba[idx + 1] = 80; // G
                rgba[idx + 2] = 80; // B
                rgba[idx + 3] = 255; // A
            }
        }
    }
    (rgba, size, size)
}

impl RbTrayIcon {
    fn new() -> Self {
        let id = format!("tray_{}", uuid_simple());
        let default_icon = default_icon_rgba();
        PENDING_TRAYS.with(|cell| {
            cell.borrow_mut().push(PendingTray {
                id: id.clone(),
                tooltip: None,
                icon: Some(default_icon),
                menu_id: None,
                visible: true,
            });
        });
        RbTrayIcon { tray_id: id }
    }

    fn set_tooltip(&self, text: String) {
        let updated = TRAY_ICONS.with(|cell| {
            let icons = cell.borrow();
            if let Some(icon) = icons.get(&self.tray_id) {
                let _ = icon.set_tooltip(Some(&text));
                true
            } else {
                false
            }
        });
        if !updated {
            PENDING_TRAYS.with(|cell| {
                let mut pending = cell.borrow_mut();
                if let Some(p) = pending.iter_mut().find(|p| p.id == self.tray_id) {
                    p.tooltip = Some(text);
                }
            });
        }
    }

    fn set_icon(&self, rgba: Vec<u8>, width: u32, height: u32) -> Result<(), Error> {
        let ruby = unsafe { Ruby::get_unchecked() };
        let updated = TRAY_ICONS.with(|cell| {
            let icons = cell.borrow();
            if let Some(icon) = icons.get(&self.tray_id) {
                match tray_icon::Icon::from_rgba(rgba.clone(), width, height) {
                    Ok(tray_icon_icon) => {
                        let _ = icon.set_icon(Some(tray_icon_icon));
                        Ok(true)
                    }
                    Err(e) => Err(Error::new(
                        ruby.exception_runtime_error(),
                        format!("Invalid icon data: {}", e),
                    )),
                }
            } else {
                Ok(false)
            }
        })?;
        if !updated {
            PENDING_TRAYS.with(|cell| {
                let mut pending = cell.borrow_mut();
                if let Some(p) = pending.iter_mut().find(|p| p.id == self.tray_id) {
                    p.icon = Some((rgba, width, height));
                }
            });
        }
        Ok(())
    }

    fn set_menu(&self, menu_id: String) {
        let updated = TRAY_ICONS.with(|cell| {
            let icons = cell.borrow();
            if let Some(icon) = icons.get(&self.tray_id) {
                crate::menu::with_menu(&menu_id, |menu| {
                    let _ = icon.set_menu(Some(Box::new(menu.clone())));
                });
                true
            } else {
                false
            }
        });
        if !updated {
            PENDING_TRAYS.with(|cell| {
                let mut pending = cell.borrow_mut();
                if let Some(p) = pending.iter_mut().find(|p| p.id == self.tray_id) {
                    p.menu_id = Some(menu_id);
                }
            });
        }
    }

    fn set_visible(&self, visible: bool) {
        let updated = TRAY_ICONS.with(|cell| {
            let icons = cell.borrow();
            if let Some(icon) = icons.get(&self.tray_id) {
                let _ = icon.set_visible(visible);
                true
            } else {
                false
            }
        });
        if !updated {
            PENDING_TRAYS.with(|cell| {
                let mut pending = cell.borrow_mut();
                if let Some(p) = pending.iter_mut().find(|p| p.id == self.tray_id) {
                    p.visible = visible;
                }
            });
        }
    }

    fn id(&self) -> String {
        self.tray_id.clone()
    }

    fn inspect(&self) -> String {
        format!("#<Ranma::TrayIcon id={}>", self.tray_id)
    }
}

fn uuid_simple() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{:x}", t)
}

pub fn define_tray_class(ruby: &Ruby, module: &magnus::RModule) -> Result<(), Error> {
    let class = module.define_class("TrayIcon", ruby.class_object())?;
    class.define_singleton_method("new", function!(RbTrayIcon::new, 0))?;
    class.define_method("set_tooltip", method!(RbTrayIcon::set_tooltip, 1))?;
    class.define_method("set_icon", method!(RbTrayIcon::set_icon, 3))?;
    class.define_method("set_menu", method!(RbTrayIcon::set_menu, 1))?;
    class.define_method("set_visible", method!(RbTrayIcon::set_visible, 1))?;
    class.define_method("id", method!(RbTrayIcon::id, 0))?;
    class.define_method("inspect", method!(RbTrayIcon::inspect, 0))?;
    class.define_method("to_s", method!(RbTrayIcon::inspect, 0))?;
    Ok(())
}
