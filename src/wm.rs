use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

use crate::applet::AppletBox;
use crate::theme::Theme;

#[derive(Clone, Copy, PartialEq)]
pub enum WindowState {
    Normal,
    Minimized,
    Maximized,
}

pub struct Window {
    pub id: u64,
    pub title: String,
    pub rect: Rect,
    pub z_index: u32,
    pub state: WindowState,
    pub applet: AppletBox,
    pub hovered_button: Option<HitButton>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum HitButton {
    Close,
    Minimize,
    Maximize,
    Titlebar,
    Resize,
    Content,
    None,
}

#[derive(Clone)]
pub struct DragState {
    pub window_id: u64,
    pub offset_x: u16,
    pub offset_y: u16,
}

#[derive(Clone)]
pub struct ResizeState {
    pub window_id: u64,
    pub start_w: u16,
    pub start_h: u16,
    pub start_mouse_x: u16,
    pub start_mouse_y: u16,
}

pub struct WindowManager {
    pub windows: Vec<Window>,
    next_id: u64,
    next_z: u32,
    pub focused: Option<u64>,
    pub dragging: Option<DragState>,
    pub resizing: Option<ResizeState>,
}

impl WindowManager {
    pub fn new() -> Self {
        Self {
            windows: Vec::new(),
            next_id: 1,
            next_z: 0,
            focused: None,
            dragging: None,
            resizing: None,
        }
    }

    pub fn create_window(
        &mut self,
        title: &str,
        x: u16,
        y: u16,
        w: u16,
        h: u16,
        applet: AppletBox,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let z = self.next_z;
        self.next_z += 1;
        self.windows.push(Window {
            id,
            title: title.to_string(),
            rect: Rect { x, y, width: w, height: h },
            z_index: z,
            state: WindowState::Normal,
            applet,
            hovered_button: None,
        });
        self.focused = Some(id);
        id
    }

    pub fn close_window(&mut self, id: u64) {
        if let Some(pos) = self.windows.iter().position(|w| w.id == id) {
            self.windows.remove(pos);
            if self.focused == Some(id) {
                self.focused = self.windows.last().map(|w| w.id);
            }
        }
    }

    pub fn focus_window(&mut self, id: u64) {
        if let Some(win) = self.windows.iter_mut().find(|w| w.id == id) {
            win.z_index = self.next_z;
            self.next_z += 1;
        }
        self.focused = Some(id);
    }

    pub fn focus_next(&mut self) {
        if self.windows.is_empty() {
            return;
        }
        if let Some(fid) = self.focused {
            if let Some(pos) = self.windows.iter().position(|w| w.id == fid) {
                let next = (pos + 1) % self.windows.len();
                self.focus_window(self.windows[next].id);
                return;
            }
        }
        self.focus_window(self.windows[0].id);
    }

    pub fn all_minimized(&self) -> bool {
        self.windows.iter().all(|w| w.state == WindowState::Minimized)
    }

    pub fn minimize_all(&mut self) {
        for win in &mut self.windows {
            win.state = WindowState::Minimized;
        }
        self.focused = None;
    }

    pub fn restore_all(&mut self) {
        for win in &mut self.windows {
            if win.state == WindowState::Minimized {
                win.state = WindowState::Normal;
            }
        }
        if let Some(last) = self.windows.last() {
            self.focused = Some(last.id);
        }
    }

    pub fn toggle_minimize(&mut self, id: u64) {
        if let Some(win) = self.windows.iter_mut().find(|w| w.id == id) {
            win.state = if win.state == WindowState::Minimized {
                self.focused = Some(id);
                WindowState::Normal
            } else {
                WindowState::Minimized
            };
        }
    }

    pub fn toggle_maximize(&mut self, id: u64, screen_w: u16, screen_h: u16) {
        if let Some(win) = self.windows.iter_mut().find(|w| w.id == id) {
            win.state = if win.state == WindowState::Maximized {
                WindowState::Normal
            } else {
                win.rect = Rect {
                    x: 0,
                    y: 0,
                    width: screen_w,
                    height: screen_h.saturating_sub(1),
                };
                WindowState::Maximized
            };
        }
    }

    pub fn start_drag(&mut self, id: u64, mx: u16, my: u16) {
        if let Some(win) = self.windows.iter().find(|w| w.id == id) {
            self.dragging = Some(DragState {
                window_id: id,
                offset_x: mx.saturating_sub(win.rect.x),
                offset_y: my.saturating_sub(win.rect.y),
            });
        }
    }

    pub fn start_resize(&mut self, id: u64, mx: u16, my: u16) {
        if let Some(win) = self.windows.iter().find(|w| w.id == id) {
            self.resizing = Some(ResizeState {
                window_id: id,
                start_w: win.rect.width,
                start_h: win.rect.height,
                start_mouse_x: mx,
                start_mouse_y: my,
            });
        }
    }

    pub fn update_drag(&mut self, mx: u16, my: u16, screen_w: u16, screen_h: u16) {
        let drag = match self.dragging.clone() {
            Some(d) => d,
            None => return,
        };
        if let Some(win) = self.windows.iter_mut().find(|w| w.id == drag.window_id) {
            let nx = mx
                .saturating_sub(drag.offset_x)
                .clamp(0, screen_w.saturating_sub(win.rect.width));
            let ny = my
                .saturating_sub(drag.offset_y)
                .clamp(0, screen_h.saturating_sub(1).saturating_sub(win.rect.height));
            win.rect.x = nx;
            win.rect.y = ny;
        }
    }

    pub fn update_resize(&mut self, mx: u16, my: u16, _screen_w: u16, _screen_h: u16) {
        let resize = match self.resizing.clone() {
            Some(r) => r,
            None => return,
        };
        if let Some(win) = self.windows.iter_mut().find(|w| w.id == resize.window_id) {
            let dw = (mx as i16 - resize.start_mouse_x as i16).max(20 - resize.start_w as i16);
            let dh = (my as i16 - resize.start_mouse_y as i16).max(8 - resize.start_h as i16);
            win.rect.width = (resize.start_w as i16 + dw) as u16;
            win.rect.height = (resize.start_h as i16 + dh) as u16;
        }
    }

    pub fn end_drag_resize(&mut self) {
        self.dragging = None;
        self.resizing = None;
    }

    pub fn hit_test(&self, x: u16, y: u16) -> Option<(u64, HitButton)> {
        for win in self.windows.iter().rev() {
            if win.state == WindowState::Minimized {
                continue;
            }
            let r = win.rect;
            if x < r.x || x >= r.x + r.width || y < r.y || y >= r.y + r.height {
                continue;
            }
            let lx = x - r.x;
            let ly = y - r.y;

            if ly == 0 {
                return Some((win.id, HitButton::None));
            }
            if ly == 1 {
                let right = r.width.saturating_sub(2);
                if lx >= right.saturating_sub(10) && lx <= right {
                    if lx >= right.saturating_sub(2) {
                        return Some((win.id, HitButton::Close));
                    }
                    if lx >= right.saturating_sub(5) && lx < right.saturating_sub(2) {
                        return Some((win.id, HitButton::Maximize));
                    }
                    if lx >= right.saturating_sub(8) && lx < right.saturating_sub(5) {
                        return Some((win.id, HitButton::Minimize));
                    }
                }
                return Some((win.id, HitButton::Titlebar));
            }

            if ly >= r.height.saturating_sub(2) && lx >= r.width.saturating_sub(3) {
                return Some((win.id, HitButton::Resize));
            }

            if ly >= 2 && ly < r.height.saturating_sub(1) && lx >= 1 && lx < r.width.saturating_sub(1) {
                return Some((win.id, HitButton::Content));
            }

            return Some((win.id, HitButton::None));
        }
        None
    }

    pub fn sorted_windows(&self) -> Vec<&Window> {
        let mut wins: Vec<&Window> = self.windows.iter().filter(|w| w.state != WindowState::Minimized).collect();
        wins.sort_by_key(|w| w.z_index);
        wins
    }

    pub fn content_area(&self, win: &Window) -> Rect {
        Rect {
            x: win.rect.x + 1,
            y: win.rect.y + 2,
            width: win.rect.width.saturating_sub(2),
            height: win.rect.height.saturating_sub(4),
        }
    }
}

pub struct WindowFrameWidget<'a> {
    pub window: &'a Window,
    pub theme: &'a Theme,
    pub focused: bool,
}

impl Widget for WindowFrameWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let r = area;
        let theme = self.theme;

        let border_style = if self.focused {
            Style::default().fg(theme.accent)
        } else {
            Style::default().fg(theme.window_border)
        };
        let title_bg = if self.focused {
            theme.accent
        } else {
            theme.window_title_bg
        };
        let title_fg = if self.focused {
            Color::White
        } else {
            theme.window_title_fg
        };

        if r.width < 3 || r.height < 3 {
            return;
        }

        // Top border
        buf.get_mut(r.x, r.y)
            .set_char('╭')
            .set_style(border_style);
        for cx in r.x + 1..r.x + r.width - 1 {
            buf.get_mut(cx, r.y)
                .set_char('─')
                .set_style(border_style);
        }
        buf.get_mut(r.x + r.width - 1, r.y)
            .set_char('╮')
            .set_style(border_style);

        // Titlebar row
        buf.get_mut(r.x, r.y + 1)
            .set_char('│')
            .set_style(border_style);
        for cx in r.x + 1..r.x + r.width - 1 {
            buf.get_mut(cx, r.y + 1)
                .set_char(' ')
                .set_style(Style::default().bg(title_bg));
        }
        buf.get_mut(r.x + r.width - 1, r.y + 1)
            .set_char('│')
            .set_style(border_style);

        // Title text
        let title_start = r.x + 2;
        let title_end = r.x + r.width.saturating_sub(12);
        if title_end > title_start {
            let title_chars: Vec<char> = self.window.title.chars().collect();
            let max_len = (title_end - title_start) as usize;
            for (i, &ch) in title_chars.iter().take(max_len).enumerate() {
                buf.get_mut(title_start + i as u16, r.y + 1)
                    .set_char(ch)
                    .set_style(Style::default().fg(title_fg).bg(title_bg));
            }
        }

        // Buttons
        let right = r.x + r.width - 2;
        let btn_row = r.y + 1;

        let minimize_x = right.saturating_sub(9);
        let maximize_x = right.saturating_sub(6);
        let close_x = right.saturating_sub(3);

        let is_over_min = self.window.hovered_button == Some(HitButton::Minimize);
        let is_over_max = self.window.hovered_button == Some(HitButton::Maximize);
        let is_over_close = self.window.hovered_button == Some(HitButton::Close);

        let min_style = if is_over_min {
            Style::default().fg(theme.fg).bg(theme.titlebar_button_hover)
        } else {
            Style::default().fg(theme.button_normal).bg(title_bg)
        };
        buf.get_mut(minimize_x, btn_row)
            .set_char('[')
            .set_style(min_style);
        buf.get_mut(minimize_x + 1, btn_row)
            .set_char('─')
            .set_style(min_style);
        buf.get_mut(minimize_x + 2, btn_row)
            .set_char(']')
            .set_style(min_style);

        let max_style = if is_over_max {
            Style::default().fg(theme.fg).bg(theme.titlebar_button_hover)
        } else {
            Style::default().fg(theme.button_normal).bg(title_bg)
        };
        buf.get_mut(maximize_x, btn_row)
            .set_char('[')
            .set_style(max_style);
        buf.get_mut(maximize_x + 1, btn_row)
            .set_char('□')
            .set_style(max_style);
        buf.get_mut(maximize_x + 2, btn_row)
            .set_char(']')
            .set_style(max_style);

        let close_style = if is_over_close {
            Style::default().fg(Color::White).bg(theme.titlebar_close_hover)
        } else {
            Style::default().fg(theme.button_close).bg(title_bg)
        };
        buf.get_mut(close_x, btn_row)
            .set_char('[')
            .set_style(close_style);
        buf.get_mut(close_x + 1, btn_row)
            .set_char('X')
            .set_style(close_style);
        buf.get_mut(close_x + 2, btn_row)
            .set_char(']')
            .set_style(close_style);

        // Side borders and content background
        for ly in 2..r.height.saturating_sub(1) {
            let y = r.y + ly;
            buf.get_mut(r.x, y)
                .set_char('│')
                .set_style(border_style);
            for cx in r.x + 1..r.x + r.width - 1 {
                buf.get_mut(cx, y)
                    .set_char(' ')
                    .set_style(Style::default().bg(theme.bg));
            }
            buf.get_mut(r.x + r.width - 1, y)
                .set_char('│')
                .set_style(border_style);
        }

        // Bottom border
        buf.get_mut(r.x, r.y + r.height - 1)
            .set_char('╰')
            .set_style(border_style);
        for cx in r.x + 1..r.x + r.width - 1 {
            buf.get_mut(cx, r.y + r.height - 1)
                .set_char('─')
                .set_style(border_style);
        }
        buf.get_mut(r.x + r.width - 1, r.y + r.height - 1)
            .set_char('╯')
            .set_style(border_style);

        // Resize handle
        if r.width > 4 && r.height > 3 {
            let rh_x = r.x + r.width - 3;
            let rh_y = r.y + r.height - 2;
            buf.get_mut(rh_x, rh_y)
                .set_char('╋')
                .set_style(Style::default().fg(theme.window_border));
        }
    }
}
