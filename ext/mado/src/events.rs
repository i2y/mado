use magnus::{Ruby, RHash, Symbol};
use tao::event::{Event, WindowEvent, StartCause, DeviceEvent, ElementState, MouseButton, TouchPhase, MouseScrollDelta};
use tao::keyboard::KeyCode;

fn sym(ruby: &Ruby, name: &str) -> Symbol {
    ruby.sym_new(name).into()
}

pub fn start_cause_to_symbol(ruby: &Ruby, cause: &StartCause) -> Symbol {
    match cause {
        StartCause::ResumeTimeReached { .. } => sym(ruby, "resume_time_reached"),
        StartCause::WaitCancelled { .. } => sym(ruby, "wait_cancelled"),
        StartCause::Poll => sym(ruby, "poll"),
        StartCause::Init => sym(ruby, "init"),
        _ => sym(ruby, "unknown"),
    }
}

pub fn element_state_to_symbol(ruby: &Ruby, state: &ElementState) -> Symbol {
    match state {
        ElementState::Pressed => sym(ruby, "pressed"),
        ElementState::Released => sym(ruby, "released"),
        _ => sym(ruby, "unknown"),
    }
}

pub fn mouse_button_to_symbol(ruby: &Ruby, button: &MouseButton) -> Symbol {
    match button {
        MouseButton::Left => sym(ruby, "left"),
        MouseButton::Right => sym(ruby, "right"),
        MouseButton::Middle => sym(ruby, "middle"),
        MouseButton::Other(n) => sym(ruby, &format!("other_{}", n)),
        _ => sym(ruby, "unknown"),
    }
}

pub fn key_code_to_symbol(ruby: &Ruby, key: &KeyCode) -> Symbol {
    let name = match key {
        KeyCode::KeyA => "a",
        KeyCode::KeyB => "b",
        KeyCode::KeyC => "c",
        KeyCode::KeyD => "d",
        KeyCode::KeyE => "e",
        KeyCode::KeyF => "f",
        KeyCode::KeyG => "g",
        KeyCode::KeyH => "h",
        KeyCode::KeyI => "i",
        KeyCode::KeyJ => "j",
        KeyCode::KeyK => "k",
        KeyCode::KeyL => "l",
        KeyCode::KeyM => "m",
        KeyCode::KeyN => "n",
        KeyCode::KeyO => "o",
        KeyCode::KeyP => "p",
        KeyCode::KeyQ => "q",
        KeyCode::KeyR => "r",
        KeyCode::KeyS => "s",
        KeyCode::KeyT => "t",
        KeyCode::KeyU => "u",
        KeyCode::KeyV => "v",
        KeyCode::KeyW => "w",
        KeyCode::KeyX => "x",
        KeyCode::KeyY => "y",
        KeyCode::KeyZ => "z",
        KeyCode::Digit0 => "0",
        KeyCode::Digit1 => "1",
        KeyCode::Digit2 => "2",
        KeyCode::Digit3 => "3",
        KeyCode::Digit4 => "4",
        KeyCode::Digit5 => "5",
        KeyCode::Digit6 => "6",
        KeyCode::Digit7 => "7",
        KeyCode::Digit8 => "8",
        KeyCode::Digit9 => "9",
        KeyCode::Escape => "escape",
        KeyCode::F1 => "f1",
        KeyCode::F2 => "f2",
        KeyCode::F3 => "f3",
        KeyCode::F4 => "f4",
        KeyCode::F5 => "f5",
        KeyCode::F6 => "f6",
        KeyCode::F7 => "f7",
        KeyCode::F8 => "f8",
        KeyCode::F9 => "f9",
        KeyCode::F10 => "f10",
        KeyCode::F11 => "f11",
        KeyCode::F12 => "f12",
        KeyCode::Backspace => "backspace",
        KeyCode::Tab => "tab",
        KeyCode::Enter => "enter",
        KeyCode::Space => "space",
        KeyCode::ArrowUp => "up",
        KeyCode::ArrowDown => "down",
        KeyCode::ArrowLeft => "left",
        KeyCode::ArrowRight => "right",
        KeyCode::ShiftLeft => "left_shift",
        KeyCode::ShiftRight => "right_shift",
        KeyCode::ControlLeft => "left_control",
        KeyCode::ControlRight => "right_control",
        KeyCode::AltLeft => "left_alt",
        KeyCode::AltRight => "right_alt",
        KeyCode::SuperLeft => "left_super",
        KeyCode::SuperRight => "right_super",
        KeyCode::Delete => "delete",
        KeyCode::Home => "home",
        KeyCode::End => "end",
        KeyCode::PageUp => "page_up",
        KeyCode::PageDown => "page_down",
        KeyCode::Insert => "insert",
        KeyCode::CapsLock => "caps_lock",
        KeyCode::NumLock => "num_lock",
        KeyCode::ScrollLock => "scroll_lock",
        KeyCode::PrintScreen => "print_screen",
        KeyCode::Pause => "pause",
        KeyCode::Minus => "minus",
        KeyCode::Equal => "equal",
        KeyCode::BracketLeft => "left_bracket",
        KeyCode::BracketRight => "right_bracket",
        KeyCode::Backslash => "backslash",
        KeyCode::Semicolon => "semicolon",
        KeyCode::Quote => "quote",
        KeyCode::Backquote => "backquote",
        KeyCode::Comma => "comma",
        KeyCode::Period => "period",
        KeyCode::Slash => "slash",
        _ => "unknown",
    };
    sym(ruby, name)
}

pub fn convert_window_event<'a>(ruby: &Ruby, event: &WindowEvent<'a>) -> RHash {
    let hash = ruby.hash_new();
    match event {
        WindowEvent::Resized(size) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "resized"));
            let _ = hash.aset(sym(ruby, "width"), size.width);
            let _ = hash.aset(sym(ruby, "height"), size.height);
        }
        WindowEvent::Moved(pos) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "moved"));
            let _ = hash.aset(sym(ruby, "x"), pos.x);
            let _ = hash.aset(sym(ruby, "y"), pos.y);
        }
        WindowEvent::CloseRequested => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "close_requested"));
        }
        WindowEvent::Destroyed => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "destroyed"));
        }
        WindowEvent::DroppedFile(path) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "dropped_file"));
            let _ = hash.aset(sym(ruby, "path"), path.to_string_lossy().to_string());
        }
        WindowEvent::HoveredFile(path) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "hovered_file"));
            let _ = hash.aset(sym(ruby, "path"), path.to_string_lossy().to_string());
        }
        WindowEvent::HoveredFileCancelled => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "hovered_file_cancelled"));
        }
        WindowEvent::Focused(focused) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "focused"));
            let _ = hash.aset(sym(ruby, "focused"), *focused);
        }
        WindowEvent::KeyboardInput { event, is_synthetic, .. } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "keyboard_input"));
            let _ = hash.aset(sym(ruby, "state"), element_state_to_symbol(ruby, &event.state));
            let _ = hash.aset(sym(ruby, "key_code"), key_code_to_symbol(ruby, &event.physical_key));
            let _ = hash.aset(sym(ruby, "is_synthetic"), *is_synthetic);
        }
        WindowEvent::CursorMoved { position, .. } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "cursor_moved"));
            let _ = hash.aset(sym(ruby, "x"), position.x);
            let _ = hash.aset(sym(ruby, "y"), position.y);
        }
        WindowEvent::CursorEntered { .. } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "cursor_entered"));
        }
        WindowEvent::CursorLeft { .. } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "cursor_left"));
        }
        WindowEvent::MouseWheel { delta, phase, .. } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "mouse_wheel"));
            match delta {
                MouseScrollDelta::LineDelta(x, y) => {
                    let _ = hash.aset(sym(ruby, "delta_type"), sym(ruby, "line"));
                    let _ = hash.aset(sym(ruby, "delta_x"), *x as f64);
                    let _ = hash.aset(sym(ruby, "delta_y"), *y as f64);
                }
                MouseScrollDelta::PixelDelta(pos) => {
                    let _ = hash.aset(sym(ruby, "delta_type"), sym(ruby, "pixel"));
                    let _ = hash.aset(sym(ruby, "delta_x"), pos.x);
                    let _ = hash.aset(sym(ruby, "delta_y"), pos.y);
                }
                _ => {}
            }
            let phase_sym = match phase {
                TouchPhase::Started => "started",
                TouchPhase::Moved => "moved",
                TouchPhase::Ended => "ended",
                TouchPhase::Cancelled => "cancelled",
                _ => "unknown",
            };
            let _ = hash.aset(sym(ruby, "phase"), sym(ruby, phase_sym));
        }
        WindowEvent::MouseInput { state, button, .. } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "mouse_input"));
            let _ = hash.aset(sym(ruby, "state"), element_state_to_symbol(ruby, state));
            let _ = hash.aset(sym(ruby, "button"), mouse_button_to_symbol(ruby, button));
        }
        WindowEvent::ScaleFactorChanged { scale_factor, new_inner_size } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "scale_factor_changed"));
            let _ = hash.aset(sym(ruby, "scale_factor"), *scale_factor);
            let _ = hash.aset(sym(ruby, "new_width"), new_inner_size.width);
            let _ = hash.aset(sym(ruby, "new_height"), new_inner_size.height);
        }
        WindowEvent::ModifiersChanged(modifiers) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "modifiers_changed"));
            let _ = hash.aset(sym(ruby, "shift"), modifiers.shift_key());
            let _ = hash.aset(sym(ruby, "ctrl"), modifiers.control_key());
            let _ = hash.aset(sym(ruby, "alt"), modifiers.alt_key());
            let _ = hash.aset(sym(ruby, "logo"), modifiers.super_key());
        }
        WindowEvent::ThemeChanged(theme) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "theme_changed"));
            let theme_sym = match theme {
                tao::window::Theme::Light => "light",
                tao::window::Theme::Dark => "dark",
                _ => "unknown",
            };
            let _ = hash.aset(sym(ruby, "theme"), sym(ruby, theme_sym));
        }
        WindowEvent::ReceivedImeText(text) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "received_ime_text"));
            let _ = hash.aset(sym(ruby, "text"), text.clone());
        }
        WindowEvent::DecorationsClick => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "decorations_click"));
        }
        _ => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "unknown"));
        }
    }
    hash
}

pub fn convert_event<'a>(ruby: &Ruby, event: &Event<'a, ()>) -> Option<RHash> {
    let hash = ruby.hash_new();
    match event {
        Event::NewEvents(cause) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "new_events"));
            let _ = hash.aset(sym(ruby, "cause"), start_cause_to_symbol(ruby, cause));
            Some(hash)
        }
        Event::WindowEvent { window_id, event, .. } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "window_event"));
            let _ = hash.aset(sym(ruby, "window_id"), format!("{:?}", window_id));
            let _ = hash.aset(sym(ruby, "event"), convert_window_event(ruby, event));
            Some(hash)
        }
        Event::DeviceEvent { event, .. } => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "device_event"));
            match event {
                DeviceEvent::MouseMotion { delta, .. } => {
                    let inner = ruby.hash_new();
                    let _ = inner.aset(sym(ruby, "type"), sym(ruby, "mouse_motion"));
                    let _ = inner.aset(sym(ruby, "delta_x"), delta.0);
                    let _ = inner.aset(sym(ruby, "delta_y"), delta.1);
                    let _ = hash.aset(sym(ruby, "event"), inner);
                }
                _ => {
                    let inner = ruby.hash_new();
                    let _ = inner.aset(sym(ruby, "type"), sym(ruby, "unknown"));
                    let _ = hash.aset(sym(ruby, "event"), inner);
                }
            }
            Some(hash)
        }
        Event::MainEventsCleared => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "main_events_cleared"));
            Some(hash)
        }
        Event::RedrawRequested(_window_id) => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "redraw_requested"));
            Some(hash)
        }
        Event::RedrawEventsCleared => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "redraw_events_cleared"));
            Some(hash)
        }
        Event::LoopDestroyed => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "loop_destroyed"));
            Some(hash)
        }
        Event::Suspended => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "suspended"));
            Some(hash)
        }
        Event::Resumed => {
            let _ = hash.aset(sym(ruby, "type"), sym(ruby, "resumed"));
            Some(hash)
        }
        _ => None,
    }
}
