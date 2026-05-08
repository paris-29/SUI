use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

use crate::keybind::{default_keybinds, keybinds_by_category};
use crate::theme::{Theme, ThemeKind};
use crate::applet::Applet;
use crate::desktop::BgMode;

#[derive(PartialEq)]
enum SettingsTab {
    Keybinds,
    Appearance,
    About,
}
pub struct SettingsApplet {
    tab: SettingsTab,
    scroll: usize,
    theme_kind: ThemeKind,
    themes: Vec<ThemeKind>,
    theme_scroll: usize,
    bg_mode: BgMode,
    bg_modes: Vec<BgMode>,
    show_widgets: bool,
    analog_clock: bool,
}

impl SettingsApplet {
    pub fn new(current_bg: BgMode, current_widgets: bool) -> Self {
        Self {
            tab: SettingsTab::Keybinds,
            scroll: 0,
            theme_kind: ThemeKind::Dark,
            themes: ThemeKind::all().to_vec(),
            theme_scroll: 0,
            bg_mode: current_bg,
            bg_modes: BgMode::all().to_vec(),
            show_widgets: current_widgets,
            analog_clock: true,
        }
    }

    pub fn set_theme_kind(&mut self, kind: ThemeKind) {
        self.theme_kind = kind;
    }

    pub fn theme_kind(&self) -> ThemeKind {
        self.theme_kind
    }
    
    pub fn bg_mode(&self) -> BgMode {
        self.bg_mode
    }
    
    pub fn show_widgets(&self) -> bool { self.show_widgets }
    pub fn analog_clock(&self) -> bool { self.analog_clock }
}

impl Applet for SettingsApplet {
    fn as_any(&mut self) -> &mut dyn std::any::Any { self }

    fn title(&self) -> &str {
        "Settings"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, focused: bool) {
        if area.width < 10 || area.height < 4 {
            return;
        }

        let tabs = [" Keybinds ", " Appearance ", " About "];
        let mut tab_x = area.x + 1;
        for (i, tab_name) in tabs.iter().enumerate() {
            let is_active = (i == 0 && self.tab == SettingsTab::Keybinds)
                || (i == 1 && self.tab == SettingsTab::Appearance)
                || (i == 2 && self.tab == SettingsTab::About);
            let tab_style = if is_active {
                Style::default()
                    .fg(theme.highlight_fg)
                    .bg(theme.highlight_bg)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(theme.fg).bg(theme.bg)
            };
            for (j, ch) in tab_name.chars().enumerate() {
                let cx = tab_x + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, area.y)
                        .set_char(ch)
                        .set_style(tab_style);
                }
            }
            tab_x += tab_name.len() as u16 + 1;
        }

        let sep_y = area.y + 1;
        if sep_y < area.y + area.height {
            for cx in area.x + 1..area.x + area.width - 1 {
                buf.get_mut(cx, sep_y)
                    .set_char('─')
                    .set_style(Style::default().fg(Color::DarkGray));
            }
        }

        match self.tab {
            SettingsTab::Keybinds => self.render_keybinds(area, buf, theme, focused),
            SettingsTab::Appearance => self.render_theme(area, buf, theme),
            SettingsTab::About => self.render_about(area, buf, theme),
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> bool {
        match self.tab {
            SettingsTab::Keybinds => {
                match key.code {
                    KeyCode::Tab | KeyCode::Char('2') => {
                        self.tab = SettingsTab::Appearance;
                        self.scroll = 0;
                        true
                    }
                    KeyCode::Char('3') => {
                        self.tab = SettingsTab::About;
                        self.scroll = 0;
                        true
                    }
                    KeyCode::Up => {
                        self.scroll = self.scroll.saturating_sub(1);
                        true
                    }
                    KeyCode::Down => {
                        self.scroll += 1;
                        true
                    }
                    _ => false,
                }
            }
            SettingsTab::Appearance => {
                match key.code {
                    KeyCode::Tab | KeyCode::Char('3') => {
                        self.tab = SettingsTab::About;
                        self.scroll = 0;
                        true
                    }
                    KeyCode::Char('1') => {
                        self.tab = SettingsTab::Keybinds;
                        self.scroll = 0;
                        true
                    }
                    KeyCode::Up => {
                        self.theme_scroll = self.theme_scroll.saturating_sub(1);
                        true
                    }
                    KeyCode::Down => {
                        self.theme_scroll = (self.theme_scroll + 1).min(self.themes.len() + 2);
                        true
                    }
                    KeyCode::Enter | KeyCode::Char(' ') => {
                        let total_themes = self.themes.len();
                        if self.theme_scroll < total_themes {
                            self.theme_kind = self.themes[self.theme_scroll];
                        } else if self.theme_scroll == total_themes {
                            // Toggle bg mode
                            let idx = self.bg_modes.iter().position(|&m| m == self.bg_mode).unwrap_or(0);
                            let next = (idx + 1) % self.bg_modes.len();
                            self.bg_mode = self.bg_modes[next];
                        } else if self.theme_scroll == total_themes + 1 {
                            // Toggle widgets
                            self.show_widgets = !self.show_widgets;
                        } else if self.theme_scroll == total_themes + 2 {
                            // Toggle analog clock
                            self.analog_clock = !self.analog_clock;
                        }
                        true
                    }
                    _ => false,
                }
            }
            SettingsTab::About => {
                match key.code {
                    KeyCode::Tab | KeyCode::Char('1') => {
                        self.tab = SettingsTab::Keybinds;
                        self.scroll = 0;
                        true
                    }
                    KeyCode::Char('2') => {
                        self.tab = SettingsTab::Appearance;
                        self.scroll = 0;
                        true
                    }
                    _ => false,
                }
            }
        }
    }

    fn update(&mut self) {}

    fn handle_click(&mut self, x: u16, y: u16) {
        if y < 1 {
            if x < 10 {
                self.tab = SettingsTab::Keybinds;
            } else if x < 18 {
                self.tab = SettingsTab::Appearance;
            } else {
                self.tab = SettingsTab::About;
            }
        }
    }
}

impl SettingsApplet {
    fn render_keybinds(&self, area: Rect, buf: &mut Buffer, theme: &Theme, _focused: bool) {
        let binds = default_keybinds();
        let groups = keybinds_by_category(&binds);

        let mut y = area.y + 2;
        let max_y = area.y + area.height;
        let mut line_idx = 0;

        for (category, items) in &groups {
            if line_idx < self.scroll {
                line_idx += items.len() + 2;
                continue;
            }

            if y >= max_y {
                break;
            }

            let header = format!(" {} ", category);
            let header_style = Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD)
                .bg(theme.bg);
            for (j, ch) in header.chars().enumerate() {
                let cx = area.x + 1 + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, y)
                        .set_char(ch)
                        .set_style(header_style);
                }
            }
            y += 1;
            line_idx += 1;

            for bind in items {
                if y >= max_y {
                    break;
                }
                if line_idx >= self.scroll {
                    let action_style = Style::default().fg(theme.fg).bg(theme.bg);
                    let key_style = Style::default()
                        .fg(Color::Yellow)
                        .bg(theme.bg)
                        .add_modifier(Modifier::BOLD);

                    let mut cx = area.x + 2;
                    for ch in bind.action.chars() {
                        if cx < area.x + area.width {
                            buf.get_mut(cx, y)
                                .set_char(ch)
                                .set_style(action_style);
                            cx += 1;
                        }
                    }

                    let key_x = (area.x + area.width).saturating_sub(bind.keys.len() as u16 + 2);
                    for (j, ch) in bind.keys.chars().enumerate() {
                        let kx = key_x + j as u16;
                        if kx < area.x + area.width {
                            buf.get_mut(kx, y)
                                .set_char(ch)
                                .set_style(key_style);
                        }
                    }
                }
                y += 1;
                line_idx += 1;
            }

            y += 1;
            line_idx += 1;
        }
    }

    fn render_theme(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        if area.height < 4 {
            return;
        }

        let header = " Select a theme (Enter to apply):";
        let header_style = Style::default()
            .fg(theme.accent)
            .add_modifier(Modifier::BOLD)
            .bg(theme.bg);
        for (j, ch) in header.chars().enumerate() {
            let cx = area.x + 1 + j as u16;
            if cx < area.x + area.width {
                buf.get_mut(cx, area.y + 1)
                    .set_char(ch)
                    .set_style(header_style);
            }
        }

        let max_visible = area.height.saturating_sub(4) as usize;
        let total_items = self.themes.len() + 3;
        
        let start_idx = if self.theme_scroll >= max_visible {
            self.theme_scroll.saturating_sub(max_visible - 1)
        } else {
            0
        };

        for i in 0..max_visible {
            let idx = start_idx + i;
            if idx >= total_items {
                break;
            }
            let y = area.y + 3 + i as u16;
            if y >= area.y + area.height {
                break;
            }

            let mut display = String::new();
            let mut selected = false;
            let mut is_theme = false;
            let mut theme_preview = None;

            if idx < self.themes.len() {
                let kind = self.themes[idx];
                selected = kind == self.theme_kind;
                display = format!("Theme: {}", kind.name());
                is_theme = true;
                theme_preview = Some(kind.theme());
            } else if idx == self.themes.len() {
                display = format!("Background Mode: {}", self.bg_mode.name());
            } else if idx == self.themes.len() + 1 {
                display = format!("Desktop Widgets: {}", if self.show_widgets { "On" } else { "Off" });
            } else if idx == self.themes.len() + 2 {
                display = format!("Analog Clock: {}", if self.analog_clock { "On" } else { "Off" });
            }

            let sel_mark = if selected { " ▶ " } else { "   " };
            let full_display = format!("{}{}", sel_mark, display);

            let (item_fg, item_bg) = if idx == self.theme_scroll {
                (theme.highlight_fg, theme.highlight_bg)
            } else {
                (theme.fg, theme.bg)
            };

            let style = Style::default().fg(item_fg).bg(item_bg);
            for (j, ch) in full_display.chars().enumerate() {
                let cx = area.x + 1 + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, y)
                        .set_char(ch)
                        .set_style(style);
                }
            }

            if is_theme {
                if let Some(preview) = theme_preview {
                    let preview_x = area.x + area.width.saturating_sub(8);
                    if preview_x + 7 < area.x + area.width {
                        let colors = [
                            preview.desktop_bg,
                            preview.accent,
                            preview.fg,
                            preview.panel_bg,
                            preview.highlight_bg,
                            preview.button_close,
                        ];
                        for (ci, &c) in colors.iter().enumerate() {
                            let px = preview_x + ci as u16;
                            buf.get_mut(px, y)
                                .set_char('█')
                                .set_style(Style::default().fg(c));
                        }
                    }
                }
            }
        }

        let hint = "↑↓ navigate  Enter apply  1/2/3 Tab switch tab";
        let hint_y = area.y + area.height.saturating_sub(1);
        let hint_style = Style::default().fg(Color::DarkGray).bg(theme.bg);
        for (j, ch) in hint.chars().enumerate() {
            let cx = area.x + 1 + j as u16;
            if cx < area.x + area.width {
                buf.get_mut(cx, hint_y)
                    .set_char(ch)
                    .set_style(hint_style);
            }
        }
    }

    fn render_about(&self, area: Rect, buf: &mut Buffer, theme: &Theme) {
        let logo = vec![
            " ╔══════════════════════════════╗",
            " ║   ███████╗██╗   ██╗██╗      ║",
            " ║   ██╔════╝██║   ██║██║      ║",
            " ║   ███████╗██║   ██║██║      ║",
            " ║   ╚════██║██║   ██║██║      ║",
            " ║   ███████║╚██████╔╝███████╗ ║",
            " ║   ╚══════╝ ╚═════╝ ╚══════╝ ║",
            " ╚══════════════════════════════╝",
        ];

        for (i, line) in logo.iter().enumerate() {
            let y = area.y + 1 + i as u16;
            if y >= area.y + area.height {
                break;
            }
            let style = Style::default().fg(theme.accent).bg(theme.bg);
            for (j, ch) in line.chars().enumerate() {
                let cx = area.x + 1 + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, y)
                        .set_char(ch)
                        .set_style(style);
                }
            }
        }

        let info_y = area.y + 10;
        let lines = vec![
            " SUI v0.2.0",
            " Shell UI Desktop Environment",
            "",
            " Built with Rust + Ratatui + Crossterm",
            " Designed for headless servers and",
            " devices without a display server.",
            "",
            " Features:",
            "   • Window manager with drag/resize",
            "   • Application launcher",
            "   • File manager",
            "   • System monitor",
            "   • Task manager",
            "   • Terminal emulator",
            "   • Theme system (7 themes)",
            "   • ASCII art desktop background",
            "   • Draggable desktop icons",
            "   • System tray widgets",
        ];

        for (i, line) in lines.iter().enumerate() {
            let y = info_y + i as u16;
            if y >= area.y + area.height {
                break;
            }
            let style = if line.starts_with(" SUI v") {
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD)
                    .bg(theme.bg)
            } else {
                Style::default().fg(theme.fg).bg(theme.bg)
            };
            for (j, ch) in line.chars().enumerate() {
                let cx = area.x + 1 + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, y)
                        .set_char(ch)
                        .set_style(style);
                }
            }
        }
    }
}
