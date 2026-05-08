use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

use crate::theme::Theme;

pub struct LauncherItem {
    pub icon: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub action: LauncherAction,
}

#[derive(Clone)]
pub enum LauncherAction {
    OpenApp(&'static str),
}

pub struct Launcher {
    pub items: Vec<LauncherItem>,
    pub visible: bool,
    pub selected: usize,
    pub filter: String,
}

impl Launcher {
    pub fn new() -> Self {
        Self {
            items: vec![
                LauncherItem {
                    icon: "🖥",
                    label: "Terminal",
                    description: "Command-line terminal",
                    action: LauncherAction::OpenApp("terminal"),
                },
                LauncherItem {
                    icon: "📁",
                    label: "File Manager",
                    description: "Browse and manage files",
                    action: LauncherAction::OpenApp("files"),
                },
                LauncherItem {
                    icon: "📊",
                    label: "System Monitor",
                    description: "CPU, memory, and uptime",
                    action: LauncherAction::OpenApp("monitor"),
                },
                LauncherItem {
                    icon: "ℹ",
                    label: "About SUI",
                    description: "Version and controls",
                    action: LauncherAction::OpenApp("about"),
                },
                LauncherItem {
                    icon: "⚙",
                    label: "Settings",
                    description: "Keybinds, theme, config",
                    action: LauncherAction::OpenApp("settings"),
                },
                LauncherItem {
                    icon: "⚡",
                    label: "Task Manager",
                    description: "View and manage processes",
                    action: LauncherAction::OpenApp("taskmgr"),
                },
                LauncherItem {
                    icon: "🔢",
                    label: "Calculator",
                    description: "Math expression calculator",
                    action: LauncherAction::OpenApp("calc"),
                },
                LauncherItem {
                    icon: "🕐",
                    label: "Clock",
                    description: "Clock and calendar",
                    action: LauncherAction::OpenApp("clock"),
                },
            ],
            visible: false,
            selected: 0,
            filter: String::new(),
        }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
        if !self.visible {
            self.filter.clear();
        }
        self.selected = 0;
    }

    pub fn filtered_items(&self) -> Vec<&LauncherItem> {
        if self.filter.is_empty() {
            return self.items.iter().collect();
        }
        let f = self.filter.to_lowercase();
        self.items
            .iter()
            .filter(|item| item.label.to_lowercase().contains(&f))
            .collect()
    }

    pub fn area(&self, screen_w: u16, screen_h: u16) -> Rect {
        let w = 55u16.min(screen_w.saturating_sub(4)); // Increased width
        let header_h = 4u16; // Space for branding header
        let h = (self.filtered_items().len() as u16 + 3 + header_h).min(screen_h.saturating_sub(4));
        Rect {
            x: 2,
            y: screen_h.saturating_sub(1).saturating_sub(h + 1),
            width: w,
            height: h,
        }
    }

    pub fn handle_key(&mut self, key: &KeyEvent) -> Option<LauncherAction> {
        match key.code {
            KeyCode::Up => {
                if self.selected > 0 {
                    self.selected -= 1;
                }
                None
            }
            KeyCode::Down => {
                let n = self.filtered_items().len();
                if self.selected + 1 < n {
                    self.selected += 1;
                }
                None
            }
            KeyCode::Enter => {
                let items = self.filtered_items();
                if self.selected < items.len() {
                    let action = items[self.selected].action.clone();
                    self.visible = false;
                    self.filter.clear();
                    return Some(action);
                }
                None
            }
            KeyCode::Backspace => {
                self.filter.pop();
                self.selected = 0;
                None
            }
            KeyCode::Char(c) => {
                self.filter.push(c);
                self.selected = 0;
                None
            }
            KeyCode::Esc => {
                self.visible = false;
                self.filter.clear();
                None
            }
            _ => None,
        }
    }
}

pub struct LauncherWidget<'a> {
    pub launcher: &'a Launcher,
    pub theme: &'a Theme,
    pub screen_w: u16,
    pub screen_h: u16,
    pub distro: crate::branding::Distro,
    pub os_info: &'a crate::branding::OsInfo,
}

impl Widget for LauncherWidget<'_> {
    fn render(self, _area: Rect, buf: &mut Buffer) {
        if !self.launcher.visible {
            return;
        }

        let items = self.launcher.filtered_items();
        let rect = self.launcher.area(self.screen_w, self.screen_h);

        for y in rect.y..rect.y + rect.height {
            for x in rect.x..rect.x + rect.width {
                buf.get_mut(x, y)
                    .set_char(' ')
                    .set_style(Style::default().bg(self.theme.menu_bg));
            }
        }

        let header_h = 4u16;

        // Branding Header
        let brand_color = self.distro.brand_color();
        let distro_name = format!(" {} ", self.os_info.distro_name);
        for (i, ch) in distro_name.chars().enumerate() {
            let px = rect.x + 2 + i as u16;
            if px < rect.x + rect.width {
                buf.get_mut(px, rect.y + 1).set_char(ch)
                   .set_style(Style::default().fg(brand_color).bg(self.theme.menu_bg).add_modifier(ratatui::style::Modifier::BOLD));
            }
        }

        let sys_info = format!(" Kernel: {} | Arch: {}", self.os_info.kernel, self.os_info.arch);
        for (i, ch) in sys_info.chars().enumerate() {
            let px = rect.x + 2 + i as u16;
            if px < rect.x + rect.width {
                buf.get_mut(px, rect.y + 2).set_char(ch)
                   .set_style(Style::default().fg(Color::DarkGray).bg(self.theme.menu_bg));
            }
        }

        // Search box
        let search = if self.launcher.filter.is_empty() {
            " Type to search...".to_string()
        } else {
            format!(" {}", self.launcher.filter)
        };
        let search_style = Style::default()
            .fg(if self.launcher.filter.is_empty() {
                Color::DarkGray
            } else {
                self.theme.menu_fg
            })
            .bg(self.theme.menu_bg);
        for (i, ch) in search.chars().enumerate() {
            let cx = rect.x + i as u16 + 1;
            if cx < rect.x + rect.width.saturating_sub(1) {
                buf.get_mut(cx, rect.y + header_h)
                    .set_char(ch)
                    .set_style(search_style);
            }
        }

        // Separator
        let sep_y = rect.y + header_h + 1;
        if sep_y < rect.y + rect.height {
            for cx in rect.x + 1..rect.x + rect.width - 1 {
                buf.get_mut(cx, sep_y)
                    .set_char('─')
                    .set_style(Style::default().fg(Color::DarkGray).bg(self.theme.menu_bg));
            }
        }

        // Items
        for (i, item) in items.iter().enumerate() {
            let y = rect.y + header_h + 2 + i as u16;
            if y >= rect.y + rect.height {
                break;
            }
            let selected = i == self.launcher.selected;
            let style = if selected {
                Style::default()
                    .fg(self.theme.highlight_fg)
                    .bg(self.theme.highlight_bg)
            } else {
                Style::default()
                    .fg(self.theme.menu_fg)
                    .bg(self.theme.menu_bg)
            };

            let display = format!(" {} {}  {}", item.icon, item.label, item.description);
            for (j, ch) in display.chars().enumerate() {
                let cx = rect.x + j as u16;
                if cx < rect.x + rect.width.saturating_sub(1) {
                    buf.get_mut(cx, y)
                        .set_char(ch)
                        .set_style(style);
                }
            }
        }
    }
}
