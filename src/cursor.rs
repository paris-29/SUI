use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

pub struct Cursor {
    pub x: u16,
    pub y: u16,
    pub visible: bool,
    pub last_x: u16,
    pub last_y: u16,
}

impl Cursor {
    pub fn new(screen_w: u16, screen_h: u16) -> Self {
        Self {
            x: screen_w / 2,
            y: screen_h / 2,
            visible: true,
            last_x: screen_w / 2,
            last_y: screen_h / 2,
        }
    }

    pub fn move_by(&mut self, dx: i16, dy: i16, max_x: u16, max_y: u16) {
        self.last_x = self.x;
        self.last_y = self.y;
        let nx = self.x as i16 + dx;
        let ny = self.y as i16 + dy;
        let mx = max_x.saturating_sub(1) as i16;
        let my = max_y.saturating_sub(1) as i16;
        self.x = nx.clamp(0, mx) as u16;
        self.y = ny.clamp(0, my) as u16;
    }

    pub fn move_to(&mut self, x: u16, y: u16) {
        self.last_x = self.x;
        self.last_y = self.y;
        self.x = x;
        self.y = y;
    }
}

pub struct CursorWidget<'a> {
    pub cursor: &'a Cursor,
}

impl Widget for CursorWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if !self.cursor.visible {
            return;
        }
        let x = self.cursor.x;
        let y = self.cursor.y;
        if x >= area.width || y >= area.height {
            return;
        }
        let cell = buf.get_mut(x + area.x, y + area.y);
        let s = cell.style();
        let fg = s.fg.unwrap_or(Color::Reset);
        let bg = s.bg.unwrap_or(Color::Reset);
        cell.set_style(Style::default().fg(bg).bg(fg));
    }
}
