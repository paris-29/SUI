use chrono::Local;
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Style},
    widgets::Widget,
};

use crate::theme::Theme;
use crate::wm::{WindowManager, WindowState};

pub struct Panel {
    pub clock: String,
    pub date_str: String,
    clock_tick: u8,
    pub cpu_usage: f64,
    pub mem_usage: f64,
    pub mem_total: u64,
    pub mem_used: u64,
    pub network_info: String,
    pub battery_info: String,
}

fn format_bytes(b: u64) -> String {
    let kb = b / 1024;
    if kb < 1024 { format!("{}K", kb) } else { format!("{}M", kb / 1024) }
}

impl Panel {
    pub fn new() -> Self {
        Self {
            clock: String::new(),
            date_str: String::new(),
            clock_tick: 0,
            cpu_usage: 0.0,
            mem_usage: 0.0,
            mem_total: 0,
            mem_used: 0,
            network_info: String::new(),
            battery_info: String::new(),
        }
    }

    pub fn update(&mut self) {
        self.clock_tick = self.clock_tick.wrapping_add(1);

        if self.clock_tick % 5 == 0 {
            let now = Local::now();
            self.clock = now.format(" %H:%M:%S ").to_string();
            self.date_str = now.format(" %a %b %e ").to_string();
        }

        if self.clock_tick % 10 == 0 {
            if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
                let mut total = 0u64;
                let mut available = 0u64;
                for line in content.lines() {
                    if line.starts_with("MemTotal:") {
                        if let Some(val) = line.split_whitespace().nth(1) {
                            total = val.parse().unwrap_or(0);
                        }
                    }
                    if line.starts_with("MemAvailable:") {
                        if let Some(val) = line.split_whitespace().nth(1) {
                            available = val.parse().unwrap_or(0);
                        }
                    }
                }
                self.mem_total = total;
                self.mem_used = total.saturating_sub(available);
                self.mem_usage = if total > 0 {
                    self.mem_used as f64 / total as f64
                } else {
                    0.0
                };
            }

            if let Ok(content) = std::fs::read_to_string("/proc/stat") {
                if let Some(line) = content.lines().next() {
                    let parts: Vec<u64> = line
                        .split_whitespace()
                        .skip(1)
                        .filter_map(|s| s.parse().ok())
                        .collect();
                    if parts.len() >= 3 {
                        let idle = parts[3];
                        let total: u64 = parts.iter().sum();
                        if total > 0 {
                            self.cpu_usage = (total.saturating_sub(idle)) as f64 / total as f64;
                        }
                    }
                }
            }

            // Network Info (Mock or simple check)
            let mut rx_bytes = 0;
            let mut tx_bytes = 0;
            if let Ok(net_dev) = std::fs::read_to_string("/proc/net/dev") {
                for line in net_dev.lines().skip(2) {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 10 && !line.contains("lo:") {
                        rx_bytes += parts[1].parse::<u64>().unwrap_or(0);
                        tx_bytes += parts[9].parse::<u64>().unwrap_or(0);
                    }
                }
            }
            self.network_info = format!("▼{} ▲{}", format_bytes(rx_bytes), format_bytes(tx_bytes));

            // Battery Info
            let mut bat_pct = 100;
            let mut bat_status = String::from("AC");
            if let Ok(capacity) = std::fs::read_to_string("/sys/class/power_supply/BAT0/capacity") {
                bat_pct = capacity.trim().parse().unwrap_or(100);
                if let Ok(status) = std::fs::read_to_string("/sys/class/power_supply/BAT0/status") {
                    bat_status = if status.trim() == "Charging" { "⚡".into() } else { "🔋".into() };
                }
            }
            self.battery_info = format!("{}{}%", bat_status, bat_pct);
        }
    }

    pub fn area(&self, screen_w: u16, screen_h: u16) -> Rect {
        if screen_w == 0 || screen_h == 0 {
            return Rect::new(0, 0, 0, 0);
        }
        Rect {
            x: 0,
            y: screen_h.saturating_sub(1),
            width: screen_w,
            height: 1,
        }
    }

    pub fn hit_test(&self, x: u16, y: u16, screen_w: u16, screen_h: u16, wm: &WindowManager) -> PanelHit {
        let area = self.area(screen_w, screen_h);
        if x < area.x || x >= area.x + area.width || y < area.y || y >= area.y + area.height {
            return PanelHit::None;
        }

        if x < 4 {
            return PanelHit::Launcher;
        }

        let mut cx = 5u16;
        for win in &wm.windows {
            let btn_w = (win.title.len() as u16).min(20).saturating_add(2);
            if x >= cx && x < cx + btn_w {
                return PanelHit::WindowButton(win.id);
            }
            cx += btn_w + 1;
        }

        let clock_w = self.clock.len() as u16;
        if x >= screen_w.saturating_sub(clock_w) {
            return PanelHit::Clock;
        }

        PanelHit::None
    }
}

pub enum PanelHit {
    None,
    Launcher,
    WindowButton(u64),
    Clock,
}

pub struct PanelWidget<'a> {
    pub panel: &'a Panel,
    pub theme: &'a Theme,
    pub wm: &'a WindowManager,
    pub distro: crate::branding::Distro,
}

impl Widget for PanelWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width < 3 || area.height < 1 {
            return;
        }

        for cx in area.x..area.x + area.width {
            buf.get_mut(cx, area.y)
                .set_char(' ')
                .set_style(Style::default().bg(self.theme.panel_bg));
        }

        let panel_fg_style = Style::default()
            .fg(self.theme.panel_fg)
            .bg(self.theme.panel_bg);

        // Launcher button (Distro icon)
        let distro_icon = self.distro.panel_icon().chars().next().unwrap_or('≡');
        buf.get_mut(area.x, area.y)
            .set_char(distro_icon)
            .set_style(panel_fg_style);

        let sysinfo_width = 70u16; 
        let max_cx = (area.x + area.width).saturating_sub(sysinfo_width + 2);

        let mut cx = area.x + 1;

        // "Menu" button
        let menu_text = " [::] SUI ";
        let menu_style = Style::default()
            .fg(self.theme.panel_fg)
            .bg(self.theme.accent)
            .add_modifier(ratatui::style::Modifier::BOLD);
        
        for ch in menu_text.chars() {
            if cx < max_cx {
                buf.get_mut(cx, area.y).set_char(ch).set_style(menu_style);
                cx += 1;
            }
        }

        // Add a separator
        if cx < max_cx {
            buf.get_mut(cx, area.y).set_char(' ').set_style(Style::default().bg(self.theme.panel_bg));
            cx += 1;
        }
        
        let mut window_count = 0;
        for win in &self.wm.windows {
            if win.state != WindowState::Minimized {
                window_count += 1;
            }
        }

        // Window count badge
        if window_count > 0 {
            let badge = format!("[{}] ", window_count);
            for ch in badge.chars() {
                if cx < max_cx {
                    buf.get_mut(cx, area.y).set_char(ch).set_style(Style::default().fg(self.theme.accent).bg(self.theme.panel_bg));
                    cx += 1;
                }
            }
        }

        for win in &self.wm.windows {
            if win.state == WindowState::Minimized {
                continue;
            }
            if cx >= max_cx {
                break;
            }
            let label = format!(" {} ", win.title);
            let label_len = label.len() as u16;
            let is_focused = self.wm.focused == Some(win.id);

            let btn_style = if is_focused {
                Style::default()
                    .fg(self.theme.fg)
                    .bg(self.theme.panel_button_active)
                    .add_modifier(if is_focused {
                        ratatui::style::Modifier::BOLD
                    } else {
                        ratatui::style::Modifier::empty()
                    })
            } else {
                Style::default()
                    .fg(self.theme.panel_fg)
                    .bg(self.theme.panel_bg)
            };

            for (i, ch) in label.chars().enumerate() {
                let px = cx + i as u16;
                if px < max_cx {
                    buf.get_mut(px, area.y)
                        .set_char(ch)
                        .set_style(btn_style);
                }
            }
            cx += label_len + 1;
        }

        // Right side: system tray area
        let sys_start = area.x + area.width.saturating_sub(sysinfo_width);

        // Network indicator
        let net_str = format!(" {:<15} ", self.panel.network_info);
        let net_style = Style::default().fg(Color::Cyan).bg(self.theme.panel_bg);
        for (i, ch) in net_str.chars().enumerate() {
            let px = sys_start + i as u16;
            if px < area.x + area.width { buf.get_mut(px, area.y).set_char(ch).set_style(net_style); }
        }
        
        let bat_x = sys_start + 17;
        let bat_str = format!(" {:<7} ", self.panel.battery_info);
        let bat_style = Style::default().fg(Color::Green).bg(self.theme.panel_bg);
        for (i, ch) in bat_str.chars().enumerate() {
            let px = bat_x + i as u16;
            if px < area.x + area.width { buf.get_mut(px, area.y).set_char(ch).set_style(bat_style); }
        }

        // CPU indicator
        let cpu_x = sys_start + 26;
        let cpu_pct = (self.panel.cpu_usage * 100.0) as u8;
        let cpu_color = if cpu_pct > 80 { Color::Red } else if cpu_pct > 50 { Color::Yellow } else { Color::Green };
        let cpu_str = format!(" CPU{: >3}%", cpu_pct);
        let cpu_style = Style::default().fg(cpu_color).bg(self.theme.panel_bg);
        for (i, ch) in cpu_str.chars().enumerate() {
            let px = cpu_x + i as u16;
            if px < area.x + area.width { buf.get_mut(px, area.y).set_char(ch).set_style(cpu_style); }
        }

        // MEM indicator
        let mem_x = sys_start + 35;
        let mem_pct = (self.panel.mem_usage * 100.0) as u8;
        let mem_color = if mem_pct > 80 { Color::Red } else if mem_pct > 50 { Color::Yellow } else { Color::Green };
        let mem_str = format!(" MEM{: >3}%", mem_pct);
        let mem_style = Style::default().fg(mem_color).bg(self.theme.panel_bg);
        for (i, ch) in mem_str.chars().enumerate() {
            let px = mem_x + i as u16;
            if px < area.x + area.width { buf.get_mut(px, area.y).set_char(ch).set_style(mem_style); }
        }

        // Date & Clock
        let clock_x = sys_start + 45;
        let clock_style = Style::default().fg(Color::DarkGray).bg(self.theme.panel_bg);
        let datetime_str = format!("{}{}", self.panel.date_str, self.panel.clock);
        for (i, ch) in datetime_str.chars().enumerate() {
            let px = clock_x + i as u16;
            if px < area.x + area.width { buf.get_mut(px, area.y).set_char(ch).set_style(clock_style); }
        }
    }
}
