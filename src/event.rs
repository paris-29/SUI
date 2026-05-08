use std::io;
use std::time::Duration;

use crossterm::event::{self as ct, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::app::App;
use crate::wm::WindowState;

pub fn poll(duration: Duration) -> io::Result<bool> {
    ct::poll(duration)
}

fn cursor_in_focused_content(app: &App) -> bool {
    let wid = match app.wm.focused {
        Some(id) => id,
        None => return false,
    };
    let win = match app.wm.windows.iter().find(|w| w.id == wid) {
        Some(w) => w,
        None => return false,
    };
    if win.state == WindowState::Minimized {
        return false;
    }
    let content = app.wm.content_area(win);
    let cx = app.cursor.x;
    let cy = app.cursor.y;
    cx >= content.x
        && cx < content.x + content.width
        && cy >= content.y
        && cy < content.y + content.height
}

fn forward_to_applet(app: &mut App, code: KeyCode) {
    let wid = match app.wm.focused {
        Some(id) => id,
        None => return,
    };
    if let Some(win) = app.wm.windows.iter_mut().find(|w| w.id == wid) {
        let ev = ct::KeyEvent::new(code, KeyModifiers::NONE);
        win.applet.handle_key(&ev);
    }
}

pub fn handle(app: &mut App, event: Event) -> bool {
    let (sw, sh) = app.screen_size;

    match event {
        Event::Key(key) => {
            if key.kind != KeyEventKind::Press && key.kind != KeyEventKind::Repeat {
                return true;
            }

            if let Some(yes_selected) = app.exit_confirmation {
                match key.code {
                    KeyCode::Left | KeyCode::Right => {
                        app.exit_confirmation = Some(!yes_selected);
                        return true;
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        if yes_selected {
                            return false;
                        }
                        app.exit_confirmation = None;
                        return true;
                    }
                    KeyCode::Esc => {
                        app.exit_confirmation = None;
                        return true;
                    }
                    _ => return true,
                }
            }

            match key.code {
                KeyCode::Char('q')
                    if key.modifiers.contains(KeyModifiers::CONTROL)
                        && key.modifiers.contains(KeyModifiers::ALT) =>
                {
                    app.exit_confirmation = Some(true);
                    return true;
                }
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    if let Some(wid) = app.wm.focused {
                        if let Some(win) = app.wm.windows.iter_mut().find(|w| w.id == wid) {
                            win.applet.handle_key(&key);
                        }
                    }
                    return true;
                }
                KeyCode::Tab => {
                    app.wm.focus_next();
                    return true;
                }
                KeyCode::Esc => {
                    if app.context_menu_open {
                        app.close_context_menu();
                        return true;
                    }
                    if app.launcher.visible {
                        app.launcher.visible = false;
                        app.launcher.filter.clear();
                        return true;
                    }
                    app.wm.focused = None;
                    return true;
                }
                _ => {}
            }

            let in_content = cursor_in_focused_content(app);
            match key.code {
                KeyCode::Up => {
                    if in_content {
                        forward_to_applet(app, KeyCode::Up);
                    } else {
                        app.cursor.move_by(0, -1, sw, sh);
                    }
                    return true;
                }
                KeyCode::Down => {
                    if in_content {
                        forward_to_applet(app, KeyCode::Down);
                    } else {
                        app.cursor.move_by(0, 1, sw, sh);
                    }
                    return true;
                }
                KeyCode::Left => {
                    if in_content {
                        forward_to_applet(app, KeyCode::Left);
                    } else {
                        app.cursor.move_by(-1, 0, sw, sh);
                    }
                    return true;
                }
                KeyCode::Right => {
                    if in_content {
                        forward_to_applet(app, KeyCode::Right);
                    } else {
                        app.cursor.move_by(1, 0, sw, sh);
                    }
                    return true;
                }
                KeyCode::Enter => {
                    if in_content {
                        forward_to_applet(app, KeyCode::Enter);
                    } else {
                        app.handle_click(app.cursor.x, app.cursor.y);
                    }
                    return true;
                }
                KeyCode::Char(' ') => {
                    if !in_content {
                        app.handle_click(app.cursor.x, app.cursor.y);
                        return true;
                    }
                    // Let space fall through to default applet handler below
                }
                _ => {}
            }

            if app.launcher.visible {
                app.launcher.handle_key(&key);
                return true;
            }

            if let Some(wid) = app.wm.focused {
                if let Some(win) = app.wm.windows.iter_mut().find(|w| w.id == wid) {
                    if win.state != WindowState::Minimized {
                        win.applet.handle_key(&key);
                    }
                }
            }
            true
        }

        Event::Mouse(mouse) => {
            let x = mouse.column;
            let y = mouse.row;

            use crossterm::event::MouseEventKind;
            match mouse.kind {
                MouseEventKind::Down(btn) => {
                    app.cursor.move_to(x, y);
                    match btn {
                        crossterm::event::MouseButton::Left => {
                            // Start icon drag if on icon (but still process click)
                            app.start_icon_drag(x, y);
                            app.handle_click(x, y);
                        }
                        crossterm::event::MouseButton::Right => {
                            app.handle_right_click(x, y);
                        }
                        _ => {}
                    }
                }
                MouseEventKind::Drag(_) => {
                    app.cursor.move_to(x, y);
                    app.handle_drag(x, y);
                }
                MouseEventKind::Up(_) => {
                    app.handle_drag_end();
                }
                MouseEventKind::Moved => {
                    app.cursor.move_to(x, y);
                }
                MouseEventKind::ScrollDown => {
                    app.handle_scroll(true);
                }
                MouseEventKind::ScrollUp => {
                    app.handle_scroll(false);
                }
                _ => {}
            }
            true
        }

        Event::Resize(w, h) => {
            app.screen_size = (w, h);
            true
        }

        _ => true,
    }
}
