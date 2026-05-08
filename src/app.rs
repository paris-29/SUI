use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    backend::CrosstermBackend,
    buffer::Buffer,
    layout::Rect,
    style::Style,
    widgets::Widget,
    Frame, Terminal,
};
use std::io;

use crate::applet::AppletBox;
use crate::branding::{Distro, OsInfo};
use crate::cursor::{Cursor, CursorWidget};
use crate::desktop::{default_icons, render_desktop_bg, BgMode, DesktopIcon, DesktopIconWidget};
use crate::launcher::{Launcher, LauncherAction, LauncherWidget};
use crate::panel::{Panel, PanelHit, PanelWidget};
use crate::theme::{Theme, ThemeKind};
use crate::wm::{HitButton, WindowFrameWidget, WindowManager};

pub struct Notification {
    pub message: String,
    pub ttl: u16,
}

pub struct App {
    pub theme: Theme,
    pub theme_kind: ThemeKind,
    pub cursor: Cursor,
    pub wm: WindowManager,
    pub panel: Panel,
    pub launcher: Launcher,
    pub icons: Vec<DesktopIcon>,
    pub screen_size: (u16, u16),
    pub context_menu_open: bool,
    pub context_menu_items: Vec<ContextMenuItem>,
    pub context_menu_pos: (u16, u16),
    pub context_menu_selected: usize,
    pub running: bool,
    pub app_counter: u64,
    pub exit_confirmation: Option<bool>,
    pub dragging_icon: Option<usize>,
    pub drag_offset: (u16, u16),
    pub distro: Distro,
    pub os_info: OsInfo,
    pub bg_mode: BgMode,
    pub notifications: Vec<Notification>,
    pub show_widgets: bool,
    pub analog_clock: bool,
}

pub struct ContextMenuItem {
    pub label: &'static str,
}

impl App {
    pub fn new() -> Self {
        let theme = Theme::default();
        let os_info = OsInfo::detect();
        let distro = Distro::from_id(&os_info.distro_id);
        Self {
            screen_size: (80, 24),
            cursor: Cursor::new(80, 24),
            wm: WindowManager::new(),
            panel: Panel::new(),
            launcher: Launcher::new(),
            icons: default_icons(),
            context_menu_open: false,
            context_menu_items: Vec::new(),
            context_menu_pos: (0, 0),
            context_menu_selected: 0,
            running: true,
            app_counter: 0,
            exit_confirmation: None,
            theme,
            theme_kind: ThemeKind::Dark,
            dragging_icon: None,
            drag_offset: (0, 0),
            distro,
            os_info,
            bg_mode: BgMode::Logo,
            notifications: Vec::new(),
            show_widgets: true,
            analog_clock: true,
        }
    }

    pub fn notify(&mut self, msg: &str) {
        self.notifications.push(Notification { message: msg.to_string(), ttl: 120 });
    }

    pub fn run(&mut self, terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
        if let Ok(size) = terminal.size() {
            self.screen_size = (size.width, size.height);
        }

        terminal.clear()?;

        while self.running {
            terminal.draw(|f| self.render(f))?;

            let poll_time = std::time::Duration::from_millis(16);
            if crate::event::poll(poll_time)? {
                loop {
                    let event = crossterm::event::read()?;
                    if !crate::event::handle(self, event) {
                        self.running = false;
                        break;
                    }
                    if !crate::event::poll(std::time::Duration::ZERO)? {
                        break;
                    }
                }
            }

            self.update();
        }

        Ok(())
    }

    #[allow(dead_code)]
    pub fn apply_theme(&mut self, kind: ThemeKind) {
        self.theme_kind = kind;
        self.theme = kind.theme();
        for win in &mut self.wm.windows {
            if let Some(settings) = win.applet.as_any().downcast_mut::<crate::settings::SettingsApplet>() {
                settings.set_theme_kind(kind);
            }
        }
    }

    pub fn toggle_show_desktop(&mut self) {
        if self.wm.all_minimized() {
            self.wm.restore_all();
            self.notify("Windows restored");
        } else {
            self.wm.minimize_all();
            self.notify("Show Desktop");
        }
    }

    pub fn update(&mut self) {
        self.app_counter += 1;
        self.panel.update();

        if self.app_counter % 5 == 0 {
            for win in &mut self.wm.windows {
                win.applet.update();
            }
        }

        if self.app_counter % 10 == 0 {
            for win in &mut self.wm.windows {
                if let Some(settings) = win.applet.as_any().downcast_mut::<crate::settings::SettingsApplet>() {
                    let selected = settings.theme_kind();
                    if selected != self.theme_kind {
                        self.theme_kind = selected;
                        self.theme = selected.theme();
                    }
                    self.bg_mode = settings.bg_mode();
                    self.show_widgets = settings.show_widgets();
                    self.analog_clock = settings.analog_clock();
                }
            }
        }

        // Tick notifications
        self.notifications.retain_mut(|n| { n.ttl = n.ttl.saturating_sub(1); n.ttl > 0 });
    }

    pub fn render(&self, f: &mut Frame) {
        let area = f.size();
        let buf = f.buffer_mut();

        if area.width == 0 || area.height == 0 {
            return;
        }

        // ASCII art desktop background with branding
        render_desktop_bg(area, buf, &self.theme, self.app_counter, self.distro, self.bg_mode);
        
        // Desktop Widgets
        if self.show_widgets {
            crate::desktop::render_desktop_widgets(area, buf, &self.theme, self.distro, &self.os_info, self.app_counter, self.analog_clock);
        }

        // Desktop icons
        let icon_widget = DesktopIconWidget {
            icons: &self.icons,
            theme: &self.theme,
            cursor_x: self.cursor.x,
            cursor_y: self.cursor.y,
        };
        icon_widget.render(area, buf);

        // Windows in z-order
        for win in self.wm.sorted_windows() {
            let win_area = win.rect;
            let focused = self.wm.focused == Some(win.id);

            let frame_widget = WindowFrameWidget {
                window: win,
                theme: &self.theme,
                focused,
            };
            frame_widget.render(win_area, buf);

            let content_area = self.wm.content_area(win);
            if content_area.width > 0 && content_area.height > 0 {
                win.applet.render(content_area, buf, &self.theme, focused);
            }
        }

        // Panel
        let panel_area = self.panel.area(area.width, area.height);
        let panel_widget = PanelWidget {
            panel: &self.panel,
            theme: &self.theme,
            wm: &self.wm,
            distro: self.distro,
        };
        panel_widget.render(panel_area, buf);

        // Launcher menu
        if self.launcher.visible {
            let launcher_widget = LauncherWidget {
                launcher: &self.launcher,
                theme: &self.theme,
                screen_w: area.width,
                screen_h: area.height,
                distro: self.distro,
                os_info: &self.os_info,
            };
            launcher_widget.render(area, buf);
        }

        // Context menu
        if self.context_menu_open {
            self.render_context_menu(buf);
        }

        // Exit confirmation dialog
        if self.exit_confirmation.is_some() {
            self.render_exit_dialog(area, buf);
        }

        // Notifications (top-right toasts)
        for (i, notif) in self.notifications.iter().enumerate().take(5) {
            let nw = notif.message.len() as u16 + 4;
            let nx = area.width.saturating_sub(nw + 2);
            let ny = 1 + i as u16 * 2;
            if ny >= area.height { break; }
            let alpha = if notif.ttl < 20 { 0.5 } else { 1.0 };
            let _ = alpha; // visual fade handled by color
            let style = Style::default()
                .fg(self.theme.notification_fg)
                .bg(self.theme.notification_bg);
            let border_style = Style::default()
                .fg(self.theme.accent)
                .bg(self.theme.notification_bg);
            // Background
            for bx in nx..nx + nw {
                if bx < area.width {
                    buf.get_mut(bx, ny).set_char('─').set_style(border_style);
                    if ny + 1 < area.height {
                        buf.get_mut(bx, ny + 1).set_char(' ').set_style(style);
                    }
                }
            }
            // Message
            let msg = format!("  {} ", notif.message);
            for (j, ch) in msg.chars().enumerate() {
                let cx = nx + j as u16;
                if cx < area.width && ny + 1 < area.height {
                    buf.get_mut(cx, ny + 1).set_char(ch).set_style(style);
                }
            }
        }

        // Cursor
        let cursor_widget = CursorWidget {
            cursor: &self.cursor,
        };
        cursor_widget.render(area, buf);
    }

    fn render_context_menu(&self, buf: &mut Buffer) {
        let (x, y) = self.context_menu_pos;
        let item_count = self.context_menu_items.len() as u16;
        let menu_w = 25u16;
        let menu_h = item_count + 2;

        for my in y..y + menu_h {
            for mx in x..x + menu_w {
                buf.get_mut(mx, my)
                    .set_char(' ')
                    .set_style(Style::default().bg(self.theme.menu_bg));
            }
        }

        for (i, item) in self.context_menu_items.iter().enumerate() {
            let iy = y + 1 + i as u16;
            let selected = i == self.context_menu_selected;
            let style = if selected {
                Style::default()
                    .fg(self.theme.highlight_fg)
                    .bg(self.theme.highlight_bg)
            } else {
                Style::default()
                    .fg(self.theme.menu_fg)
                    .bg(self.theme.menu_bg)
            };
            for (j, ch) in item.label.chars().enumerate() {
                let mx = x + 1 + j as u16;
                if mx < x + menu_w.saturating_sub(1) {
                    buf.get_mut(mx, iy)
                        .set_char(ch)
                        .set_style(style);
                }
            }
        }
    }

    fn render_exit_dialog(&self, screen: Rect, buf: &mut Buffer) {
        let yes_selected = self.exit_confirmation.unwrap_or(true);
        let dlg_w = 36u16;
        let dlg_h = 7u16;
        let dx = screen.x + (screen.width.saturating_sub(dlg_w)) / 2;
        let dy = screen.y + (screen.height.saturating_sub(dlg_h)) / 2;

        for y in dy..dy + dlg_h {
            for x in dx..dx + dlg_w {
                let bg = if y == dy || y == dy + dlg_h - 1 || x == dx || x == dx + dlg_w - 1 {
                    self.theme.accent
                } else {
                    self.theme.menu_bg
                };
                buf.get_mut(x, y)
                    .set_char(' ')
                    .set_style(Style::default().bg(bg));
            }
        }

        buf.get_mut(dx, dy).set_char('╭').set_style(Style::default().fg(self.theme.accent));
        buf.get_mut(dx + dlg_w - 1, dy).set_char('╮').set_style(Style::default().fg(self.theme.accent));
        buf.get_mut(dx, dy + dlg_h - 1).set_char('╰').set_style(Style::default().fg(self.theme.accent));
        buf.get_mut(dx + dlg_w - 1, dy + dlg_h - 1).set_char('╯').set_style(Style::default().fg(self.theme.accent));

        let title = " Exit SUI? ";
        let title_x = dx + (dlg_w.saturating_sub(title.len() as u16)) / 2;
        let title_style = Style::default()
            .fg(self.theme.panel_fg)
            .bg(self.theme.accent)
            .add_modifier(ratatui::style::Modifier::BOLD);
        for (i, ch) in title.chars().enumerate() {
            buf.get_mut(title_x + i as u16, dy)
                .set_char(ch)
                .set_style(title_style);
        }

        let msg = " Are you sure? ";
        let msg_x = dx + (dlg_w.saturating_sub(msg.len() as u16)) / 2;
        for (i, ch) in msg.chars().enumerate() {
            buf.get_mut(msg_x + i as u16, dy + 2)
                .set_char(ch)
                .set_style(Style::default().fg(self.theme.fg).bg(self.theme.menu_bg));
        }

        let btn_yes_style = if yes_selected {
            Style::default()
                .fg(self.theme.highlight_fg)
                .bg(self.theme.highlight_bg)
                .add_modifier(ratatui::style::Modifier::BOLD)
        } else {
            Style::default().fg(self.theme.fg).bg(self.theme.menu_bg)
        };
        let btn_no_style = if !yes_selected {
            Style::default()
                .fg(self.theme.highlight_fg)
                .bg(self.theme.highlight_bg)
                .add_modifier(ratatui::style::Modifier::BOLD)
        } else {
            Style::default().fg(self.theme.fg).bg(self.theme.menu_bg)
        };

        let btn_y = dy + 4;
        let yes_x = dx + dlg_w / 2 - 10;
        let no_x = dx + dlg_w / 2 + 2;

        for (i, ch) in " [ Yes ] ".chars().enumerate() {
            buf.get_mut(yes_x + i as u16, btn_y)
                .set_char(ch)
                .set_style(btn_yes_style);
        }
        for (i, ch) in " [ No ] ".chars().enumerate() {
            buf.get_mut(no_x + i as u16, btn_y)
                .set_char(ch)
                .set_style(btn_no_style);
        }

        let hint = "← → to select  Enter to confirm  Esc to cancel";
        let hint_x = dx + (dlg_w.saturating_sub(hint.len() as u16)) / 2;
        for (i, ch) in hint.chars().enumerate() {
            let hx = hint_x + i as u16;
            if hx < dx + dlg_w {
                buf.get_mut(hx, dy + dlg_h - 1)
                    .set_char(ch)
                    .set_style(Style::default().fg(self.theme.panel_fg).bg(self.theme.accent));
            }
        }
    }

    pub fn handle_click(&mut self, x: u16, y: u16) {
        if self.context_menu_open {
            let (mx, my) = self.context_menu_pos;
            let menu_w = 25u16;
            let menu_h = self.context_menu_items.len() as u16 + 2;
            if x < mx || x >= mx + menu_w || y < my || y >= my + menu_h {
                self.close_context_menu();
                return;
            }
            let item_idx = y.saturating_sub(my + 1) as usize;
            if item_idx < self.context_menu_items.len() {
                self.handle_context_action(item_idx);
                self.close_context_menu();
            }
            return;
        }

        if self.launcher.visible {
            let la = self.launcher.area(self.screen_size.0, self.screen_size.1);
            if x >= la.x && x < la.x + la.width && y >= la.y && y < la.y + la.height {
                let item_idx = y.saturating_sub(la.y + 3) as usize;
                let items = self.launcher.filtered_items();
                if item_idx < items.len() {
                    let action = items[item_idx].action.clone();
                    self.launcher.visible = false;
                    self.launcher.filter.clear();
                    self.handle_launcher_action(action);
                }
                return;
            }
            self.launcher.visible = false;
            self.launcher.filter.clear();
            return;
        }

        // Panel
        let panel_area = self.panel.area(self.screen_size.0, self.screen_size.1);
        if y >= panel_area.y && y < panel_area.y + panel_area.height {
            match self.panel.hit_test(x, y, self.screen_size.0, self.screen_size.1, &self.wm) {
                PanelHit::Launcher => {
                    self.launcher.toggle();
                }
                PanelHit::WindowButton(id) => {
                    self.wm.toggle_minimize(id);
                }
                PanelHit::Clock => {
                    self.toggle_show_desktop();
                }
                PanelHit::None => {}
            }
            return;
        }

        // Desktop icons - check if clicking on an icon
        let clicked_idx = self.icons.iter().position(|icon| {
            let ia = icon.area();
            x >= ia.x && x < ia.x + ia.width && y >= ia.y && y < ia.y + ia.height
        });
        if let Some(idx) = clicked_idx {
            let app_name = self.icons[idx].app_name;
            self.open_app(app_name);
            return;
        }

        // Windows
        if let Some((wid, button)) = self.wm.hit_test(x, y) {
            self.wm.focus_window(wid);
            match button {
                HitButton::Close => {
                    self.wm.close_window(wid);
                }
                HitButton::Minimize => {
                    self.wm.toggle_minimize(wid);
                }
                HitButton::Maximize => {
                    self.wm.toggle_maximize(wid, self.screen_size.0, self.screen_size.1);
                }
                HitButton::Titlebar => {
                    self.wm.start_drag(wid, x, y);
                }
                HitButton::Resize => {
                    self.wm.start_resize(wid, x, y);
                }
                HitButton::Content => {
                    let content_rect = if let Some(win) = self.wm.windows.iter().find(|w| w.id == wid) {
                        self.wm.content_area(win)
                    } else {
                        return;
                    };
                    if let Some(win) = self.wm.windows.iter_mut().find(|w| w.id == wid) {
                        let rx = x.saturating_sub(content_rect.x);
                        let ry = y.saturating_sub(content_rect.y);
                        win.applet.handle_click(rx, ry);
                    }
                }
                HitButton::None => {}
            }
            return;
        }
    }

    pub fn handle_right_click(&mut self, x: u16, y: u16) {
        self.context_menu_pos = (x, y);
        self.context_menu_selected = 0;

        // Check if right-click on desktop icon
        if self.icons.iter().any(|icon| {
            let ia = icon.area();
            x >= ia.x && x < ia.x + ia.width && y >= ia.y && y < ia.y + ia.height
        }) {
            self.context_menu_items = vec![
                ContextMenuItem { label: "Open" },
                ContextMenuItem { label: "Move to center" },
            ];
            self.context_menu_open = true;
            return;
        }

        if self.wm.hit_test(x, y).is_some() {
            self.context_menu_items = vec![
                ContextMenuItem { label: "Close" },
                ContextMenuItem { label: "Minimize" },
                ContextMenuItem { label: "Maximize" },
            ];
            self.context_menu_open = true;
            return;
        }

        self.context_menu_items = vec![
            ContextMenuItem { label: "Open Terminal" },
            ContextMenuItem { label: "Open Files" },
            ContextMenuItem { label: "Open Monitor" },
            ContextMenuItem { label: "Open Task Manager" },
            ContextMenuItem { label: "Open Settings" },
        ];
        self.context_menu_open = true;
    }

    pub fn close_context_menu(&mut self) {
        self.context_menu_open = false;
        self.context_menu_items.clear();
        self.context_menu_pos = (0, 0);
        self.context_menu_selected = 0;
    }

    pub fn handle_context_action(&mut self, idx: usize) {
        match idx {
            0 => self.open_app("terminal"),
            1 => self.open_app("files"),
            2 => self.open_app("monitor"),
            3 => self.open_app("taskmgr"),
            4 => self.open_app("settings"),
            _ => {}
        }
    }

    pub fn handle_launcher_action(&mut self, action: LauncherAction) {
        match action {
            LauncherAction::OpenApp(name) => self.open_app(name),
        }
    }

    pub fn open_app(&mut self, name: &str) {
        let offset = (self.app_counter % 10) as u16;
        let x = 10 + offset * 3;
        let y = 5 + offset * 2;

        let (applet, def_w, def_h): (AppletBox, u16, u16) = match name {
            "files" => (Box::new(crate::applet::FilesApplet::new()), 50, 22),
            "monitor" => (Box::new(crate::applet::MonitorApplet::new()), 50, 16),
            "terminal" => (Box::new(crate::applet::TerminalApplet::new()), 60, 18),
            "about" => (Box::new(crate::applet::AboutApplet), 50, 18),
            "settings" => {
                let mut settings = crate::settings::SettingsApplet::new(self.bg_mode, self.show_widgets);
                settings.set_theme_kind(self.theme_kind);
                (Box::new(settings), 60, 22)
            }
            "taskmgr" => (Box::new(crate::applet::TaskManagerApplet::new()), 70, 24),
            "calc" => (Box::new(crate::applet::CalcApplet::new()), 40, 16),
            "clock" => (Box::new(crate::applet::ClockApplet::new()), 32, 18),
            _ => return,
        };
        let title = applet.title().to_string();
        self.wm.create_window(&title, x, y, def_w, def_h, applet);
        self.notify(&format!("Opened {}", title));
    }

    pub fn handle_drag(&mut self, x: u16, y: u16) {
        if self.wm.dragging.is_some() {
            self.wm.update_drag(x, y, self.screen_size.0, self.screen_size.1);
        } else if self.wm.resizing.is_some() {
            self.wm.update_resize(x, y, self.screen_size.0, self.screen_size.1);
        } else if let Some(idx) = self.dragging_icon {
            let icon = &mut self.icons[idx];
            let nx = x.saturating_sub(self.drag_offset.0);
            let ny = y.saturating_sub(self.drag_offset.1);
            icon.x = nx.min(self.screen_size.0.saturating_sub(12));
            icon.y = ny.min(self.screen_size.1.saturating_sub(5));
        }
    }

    pub fn handle_drag_end(&mut self) {
        self.wm.end_drag_resize();
        self.dragging_icon = None;
    }

    pub fn handle_scroll(&mut self, down: bool) {
        if let Some(wid) = self.wm.focused {
            if let Some(win) = self.wm.windows.iter_mut().find(|w| w.id == wid) {
                let code = if down { KeyCode::Down } else { KeyCode::Up };
                let ev = KeyEvent::new(code, KeyModifiers::NONE);
                win.applet.handle_key(&ev);
            }
        }
    }

    pub fn start_icon_drag(&mut self, x: u16, y: u16) {
        if let Some(idx) = self.icons.iter().position(|icon| {
            let ia = icon.area();
            x >= ia.x && x < ia.x + ia.width && y >= ia.y && y < ia.y + ia.height
        }) {
            let icon = &self.icons[idx];
            self.dragging_icon = Some(idx);
            self.drag_offset = (x.saturating_sub(icon.x), y.saturating_sub(icon.y));
        }
    }
}
