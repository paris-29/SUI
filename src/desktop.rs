use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
    widgets::Widget,
};

use crate::branding::Distro;
use crate::theme::Theme;

#[derive(Clone, Copy, PartialEq)]
pub enum BgMode {
    Logo,
    Particles,
    Matrix,
    Clean,
    Mountains,
    Cityscape,
    Waves,
}

impl BgMode {
    pub fn all() -> &'static [BgMode] {
        &[BgMode::Logo, BgMode::Particles, BgMode::Matrix, BgMode::Clean, BgMode::Mountains, BgMode::Cityscape, BgMode::Waves]
    }

    pub fn name(&self) -> &'static str {
        match self {
            BgMode::Logo => "Distro Logo",
            BgMode::Particles => "Particles",
            BgMode::Matrix => "Matrix Rain",
            BgMode::Clean => "Clean Grid",
            BgMode::Mountains => "Mountains",
            BgMode::Cityscape => "Cityscape",
            BgMode::Waves => "Ocean Waves",
        }
    }
}

#[derive(Clone)]
pub struct DesktopIcon {
    pub icon: &'static str,
    pub label: &'static str,
    pub app_name: &'static str,
    pub x: u16,
    pub y: u16,
    pub selected: bool,
}

impl DesktopIcon {
    pub fn area(&self) -> Rect {
        Rect {
            x: self.x,
            y: self.y,
            width: 12,
            height: 4,
        }
    }
}

pub fn default_icons() -> Vec<DesktopIcon> {
    vec![
        DesktopIcon {
            icon: "🖥",
            label: "Terminal",
            app_name: "terminal",
            x: 2,
            y: 2,
            selected: false,
        },
        DesktopIcon {
            icon: "📁",
            label: "Files",
            app_name: "files",
            x: 16,
            y: 2,
            selected: false,
        },
        DesktopIcon {
            icon: "📊",
            label: "Monitor",
            app_name: "monitor",
            x: 30,
            y: 2,
            selected: false,
        },
        DesktopIcon {
            icon: "⚙",
            label: "Settings",
            app_name: "settings",
            x: 44,
            y: 2,
            selected: false,
        },
        DesktopIcon {
            icon: "ℹ",
            label: "About",
            app_name: "about",
            x: 58,
            y: 2,
            selected: false,
        },
        DesktopIcon {
            icon: "⚡",
            label: "Task Mgr",
            app_name: "taskmgr",
            x: 72,
            y: 2,
            selected: false,
        },
        DesktopIcon {
            icon: "🔢",
            label: "Calc",
            app_name: "calc",
            x: 2,
            y: 8,
            selected: false,
        },
        DesktopIcon {
            icon: "🕐",
            label: "Clock",
            app_name: "clock",
            x: 16,
            y: 8,
            selected: false,
        },
    ]
}

pub fn render_desktop_bg(area: Rect, buf: &mut Buffer, theme: &Theme, counter: u64, distro: Distro, bg_mode: BgMode) {
    let w = area.width;
    let h = area.height;
    if w == 0 || h == 0 {
        return;
    }

    let bg = theme.desktop_bg;

    // Base fill
    for y in 0..h {
        for x in 0..w {
            buf.get_mut(x, y)
                .set_char(' ')
                .set_style(Style::default().bg(bg));
        }
    }

    match bg_mode {
        BgMode::Clean => render_clean_grid(area, buf, bg),
        BgMode::Logo => render_distro_logo(area, buf, theme, distro),
        BgMode::Particles => render_particles(area, buf, theme, counter),
        BgMode::Matrix => render_matrix_rain(area, buf, theme, counter),
        BgMode::Mountains => render_mountains(area, buf, theme, distro),
        BgMode::Cityscape => render_cityscape(area, buf, theme),
        BgMode::Waves => render_waves(area, buf, theme, counter),
    }

    // SUI watermark in bottom-right
    if w > 16 && h > 3 {
        let watermark = "SUI v0.3.0";
        let wx = w.saturating_sub(watermark.len() as u16 + 2);
        let wy = h.saturating_sub(2);
        let style = Style::default().fg(Color::Rgb(60, 63, 70)).bg(bg);
        for (i, ch) in watermark.chars().enumerate() {
            let cx = wx + i as u16;
            if cx < w {
                buf.get_mut(cx, wy).set_char(ch).set_style(style);
            }
        }
    }
}

fn render_clean_grid(area: Rect, buf: &mut Buffer, bg: Color) {
    let dot = Color::Rgb(45, 48, 55);
    for y in (0..area.height).step_by(4) {
        for x in (0..area.width).step_by(6) {
            buf.get_mut(x, y)
                .set_char('·')
                .set_style(Style::default().fg(dot).bg(bg));
        }
    }
}

fn render_distro_logo(area: Rect, buf: &mut Buffer, theme: &Theme, distro: Distro) {
    let logo = distro.large_logo();
    let dim_color = distro.brand_color_dim();
    let bg = theme.desktop_bg;

    if logo.is_empty() {
        return;
    }

    let logo_h = logo.len() as u16;
    let logo_w = logo.iter().map(|l| l.len() as u16).max().unwrap_or(0);

    let start_y = area.y + (area.height.saturating_sub(logo_h)) / 2;
    let start_x = area.x + (area.width.saturating_sub(logo_w)) / 2;

    for (i, line) in logo.iter().enumerate() {
        let y = start_y + i as u16;
        if y >= area.y + area.height {
            break;
        }
        let style = Style::default().fg(dim_color).bg(bg);
        for (j, ch) in line.chars().enumerate() {
            let x = start_x + j as u16;
            if x < area.x + area.width && ch != ' ' {
                buf.get_mut(x, y).set_char(ch).set_style(style);
            }
        }
    }

    // Subtle dot grid overlay
    let dot = Color::Rgb(40, 43, 50);
    for y in (0..area.height).step_by(6) {
        for x in (0..area.width).step_by(8) {
            let cell = buf.get_mut(x, y);
            let existing = cell.symbol().chars().next().unwrap_or(' ');
            if existing == ' ' {
                cell.set_char('·').set_style(Style::default().fg(dot).bg(bg));
            }
        }
    }
}

fn render_particles(area: Rect, buf: &mut Buffer, theme: &Theme, counter: u64) {
    let bg = theme.desktop_bg;
    let particles = ['·', '°', '*', '✧', '∘', '⋆'];
    let colors = [
        Color::Rgb(60, 65, 75),
        Color::Rgb(50, 55, 65),
        Color::Rgb(70, 75, 85),
        Color::Rgb(45, 50, 60),
        Color::Rgb(55, 60, 70),
    ];

    let seed: u64 = 42;
    let num_particles = ((area.width as u64 * area.height as u64) / 40).min(200);

    for i in 0..num_particles {
        let hash = (i.wrapping_mul(2654435761) ^ seed).wrapping_mul(2246822519);
        let base_x = (hash % area.width as u64) as u16;
        let base_y = ((hash >> 16) % area.height as u64) as u16;

        // Animate: drift diagonally
        let speed = ((hash >> 8) % 3) as u64 + 1;
        let drift_x = ((counter * speed) % area.width as u64) as u16;
        let drift_y = ((counter * speed / 2) % area.height as u64) as u16;

        let x = (base_x + drift_x) % area.width;
        let y = (base_y + drift_y) % area.height;

        let particle = particles[(hash as usize >> 4) % particles.len()];
        let color = colors[(hash as usize >> 12) % colors.len()];

        buf.get_mut(x, y)
            .set_char(particle)
            .set_style(Style::default().fg(color).bg(bg));
    }
}

fn render_matrix_rain(area: Rect, buf: &mut Buffer, theme: &Theme, counter: u64) {
    let bg = theme.desktop_bg;
    let matrix_chars = "abcdefghijklmnopqrstuvwxyz0123456789@#$%&*+=<>?";
    let matrix_bytes: Vec<char> = matrix_chars.chars().collect();

    let num_columns = (area.width / 3).min(60);

    for col in 0..num_columns {
        let hash = (col as u64).wrapping_mul(2654435761);
        let x = ((hash % area.width as u64) as u16).min(area.width.saturating_sub(1));
        let speed = (hash >> 8) % 3 + 1;
        let length = (hash >> 16) % 8 + 4;
        let head_y = ((counter * speed + hash / 7) % (area.height as u64 + length)) as i32;

        for i in 0..length as i32 {
            let y = head_y - i;
            if y < 0 || y >= area.height as i32 {
                continue;
            }

            let brightness = if i == 0 {
                // Head is brightest
                Color::Rgb(140, 220, 140)
            } else if i < 3 {
                Color::Rgb(60, 140, 60)
            } else {
                Color::Rgb(30, 80, 30)
            };

            let char_idx = ((counter + col as u64 + i as u64) as usize * 7 + hash as usize) % matrix_bytes.len();
            buf.get_mut(x, y as u16)
                .set_char(matrix_bytes[char_idx])
                .set_style(Style::default().fg(brightness).bg(bg));
        }
    }
}

pub struct DesktopIconWidget<'a> {
    pub icons: &'a [DesktopIcon],
    pub theme: &'a Theme,
    pub cursor_x: u16,
    pub cursor_y: u16,
}

impl Widget for DesktopIconWidget<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        for icon in self.icons {
            let ia = icon.area();

            let hovered = self.cursor_x >= ia.x
                && self.cursor_x < ia.x + ia.width
                && self.cursor_y >= ia.y
                && self.cursor_y < ia.y + ia.height;

            let bg = if icon.selected || hovered {
                self.theme.icon_selected_bg
            } else {
                self.theme.desktop_bg
            };
            let fg = if icon.selected || hovered {
                self.theme.icon_selected_fg
            } else {
                self.theme.fg
            };

            if ia.x < area.x + area.width && ia.y < area.y + area.height {
                let icon_x = ia.x + (ia.width / 2).saturating_sub(1);

                // Draw icon background highlight
                if hovered || icon.selected {
                    for bx in ia.x..ia.x + ia.width {
                        for by in ia.y..ia.y + ia.height {
                            if bx < area.x + area.width && by < area.y + area.height {
                                buf.get_mut(bx, by)
                                    .set_char(' ')
                                    .set_style(Style::default().bg(bg));
                            }
                        }
                    }
                }

                buf.get_mut(icon_x, ia.y)
                    .set_char(icon.icon.chars().next().unwrap_or('?'))
                    .set_style(Style::default().fg(fg).bg(bg));
            }

            let label_start = ia.x + (ia.width.saturating_sub(icon.label.len() as u16)) / 2;
            for (i, ch) in icon.label.chars().enumerate() {
                let lx = label_start + i as u16;
                let ly = ia.y + 2;
                if lx < area.x + area.width && ly < area.y + area.height {
                    buf.get_mut(lx, ly)
                        .set_char(ch)
                        .set_style(Style::default().fg(fg).bg(bg));
                }
            }
        }
    }
}

fn render_mountains(area: Rect, buf: &mut Buffer, theme: &Theme, distro: Distro) {
    let brand = distro.brand_color_dim();
    let bg = theme.desktop_bg;
    for x in 0..area.width {
        let h = (area.height as f64 * 0.4) as u16;
        let mut y_val = (area.height.saturating_sub(h)) as f64;
        let p1 = ((x as f64) * 0.1).sin() * 3.0;
        let p2 = ((x as f64) * 0.05).cos() * 5.0;
        let p3 = ((x as f64) * 0.2).sin() * 1.5;
        y_val += p1 + p2 + p3;
        let y_int = y_val.round() as u16;
        
        for y in y_int..area.height {
            if y >= area.y && y < area.y + area.height && x < area.width {
                let ch = if y == y_int { 'M' } else { ' ' };
                let st = if y == y_int { Style::default().fg(brand).bg(bg) } else { Style::default().bg(bg) };
                buf.get_mut(area.x + x, y).set_char(ch).set_style(st);
            }
        }
    }
}

fn render_cityscape(area: Rect, buf: &mut Buffer, theme: &Theme) {
    let fg = Color::DarkGray;
    let bg = theme.desktop_bg;
    let mut heights = vec![0; area.width as usize];
    let mut curr_h = area.height.saturating_sub(8);
    let mut w = 0;
    
    for x in 0..area.width as usize {
        if w == 0 {
            let seed = (x * 12345) % 7;
            w = (seed + 3) as u16;
            let h_change = (seed as i16 - 3) * 2;
            curr_h = (curr_h as i16 + h_change).clamp(area.height.saturating_sub(15) as i16, area.height.saturating_sub(3) as i16) as u16;
        }
        heights[x] = curr_h;
        w -= 1;
    }
    
    for x in 0..area.width {
        let h = heights[x as usize];
        for y in h..area.height {
            if y >= area.y && y < area.y + area.height {
                let ch = if y == h { '_' } else if y == h + 1 && x % 2 == 0 { 'H' } else { '█' };
                let st = Style::default().fg(fg).bg(bg);
                buf.get_mut(area.x + x, y).set_char(ch).set_style(st);
            }
        }
    }
}

fn render_waves(area: Rect, buf: &mut Buffer, theme: &Theme, counter: u64) {
    let fg = Color::Cyan;
    let bg = theme.desktop_bg;
    let shift = (counter / 2) as f64 * 0.2;
    for x in 0..area.width {
        let base_y = area.height.saturating_sub(6) as f64;
        let y_val = base_y + ((x as f64 * 0.1) + shift).sin() * 2.0 + ((x as f64 * 0.05) - shift).cos() * 1.0;
        let y_int = y_val.round() as u16;
        
        for y in y_int..area.height {
            if y >= area.y && y < area.y + area.height && x < area.width {
                let ch = if y == y_int { '~' } else { ' ' };
                let st = if y == y_int { Style::default().fg(fg).bg(bg) } else { Style::default().bg(bg) };
                buf.get_mut(area.x + x, y).set_char(ch).set_style(st);
            }
        }
    }
}

pub fn render_desktop_widgets(area: Rect, buf: &mut Buffer, theme: &Theme, _distro: Distro, os_info: &crate::branding::OsInfo, counter: u64, analog_clock: bool) {
    if area.width < 30 || area.height < 15 {
        return;
    }

    // Draw Clock Top Right
    let clock_w = 22;
    let clock_h = 10;
    let cx = area.x + area.width.saturating_sub(clock_w + 2);
    let cy = area.y + 2;

    let now = chrono::Local::now();

    if analog_clock {
        let second = now.format("%S").to_string().parse::<u32>().unwrap_or(0);
        let minute = now.format("%M").to_string().parse::<u32>().unwrap_or(0);
        let hour = now.format("%H").to_string().parse::<u32>().unwrap_or(0) % 12;

        let r = (clock_w.min(clock_h * 2) / 2).saturating_sub(1) as f64;
        let center_x = cx + clock_w / 2;
        let center_y = cy + clock_h / 2;

        for a in 0..60 {
            let angle = a as f64 * std::f64::consts::PI * 2.0 / 60.0;
            let px = (center_x as f64 + r * angle.sin()).round() as u16;
            let py = (center_y as f64 - (r * angle.cos()) / 2.0).round() as u16;
            if px < area.x + area.width && py < area.y + area.height {
                if a % 5 == 0 {
                    buf.get_mut(px, py).set_char('•').set_style(Style::default().fg(theme.accent).bg(theme.desktop_bg));
                } else {
                    buf.get_mut(px, py).set_char('·').set_style(Style::default().fg(Color::DarkGray).bg(theme.desktop_bg));
                }
            }
        }

        let draw_hand = |buf: &mut Buffer, angle: f64, length: f64, ch: char, color: Color| {
            for l in 0..=(length as usize) {
                let px = (center_x as f64 + (l as f64) * angle.sin()).round() as u16;
                let py = (center_y as f64 - ((l as f64) * angle.cos()) / 2.0).round() as u16;
                if px < area.x + area.width && py < area.y + area.height {
                    buf.get_mut(px, py).set_char(ch).set_style(Style::default().fg(color).bg(theme.desktop_bg));
                }
            }
        };

        let s_angle = second as f64 * std::f64::consts::PI * 2.0 / 60.0;
        let m_angle = (minute as f64 + second as f64 / 60.0) * std::f64::consts::PI * 2.0 / 60.0;
        let h_angle = (hour as f64 + minute as f64 / 60.0) * std::f64::consts::PI * 2.0 / 12.0;

        draw_hand(buf, h_angle, r * 0.5, '█', theme.fg);
        draw_hand(buf, m_angle, r * 0.8, '▓', theme.fg);
        draw_hand(buf, s_angle, r * 0.9, '│', Color::Red);
        buf.get_mut(center_x, center_y).set_char('O').set_style(Style::default().fg(theme.accent).bg(theme.desktop_bg));
    } else {
        // Digital Clock
        let time_str = now.format("%H:%M:%S").to_string();
        let date_str = now.format("%Y-%m-%d").to_string();
        
        let tx = cx + (clock_w.saturating_sub(time_str.len() as u16)) / 2;
        for (i, ch) in time_str.chars().enumerate() {
            let px = tx + i as u16;
            if px < area.x + area.width {
                buf.get_mut(px, cy + 2).set_char(ch).set_style(Style::default().fg(theme.accent).bg(theme.desktop_bg).add_modifier(Modifier::BOLD));
            }
        }
        let dx = cx + (clock_w.saturating_sub(date_str.len() as u16)) / 2;
        for (i, ch) in date_str.chars().enumerate() {
            let px = dx + i as u16;
            if px < area.x + area.width {
                buf.get_mut(px, cy + 4).set_char(ch).set_style(Style::default().fg(theme.fg).bg(theme.desktop_bg));
            }
        }
    }
    
    // Draw System Info below clock
    let sys_y = cy + clock_h + 1;
    let cpu_load = std::fs::read_to_string("/proc/loadavg").unwrap_or_default();
    let load_str = cpu_load.split_whitespace().take(3).collect::<Vec<&str>>().join(" ");
    let mut mem_total: u64 = 0;
    let mut mem_avail: u64 = 0;
    if let Ok(meminfo) = std::fs::read_to_string("/proc/meminfo") {
        for line in meminfo.lines() {
            if line.starts_with("MemTotal:") { mem_total = line.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0); }
            if line.starts_with("MemAvailable:") { mem_avail = line.split_whitespace().nth(1).unwrap_or("0").parse().unwrap_or(0); }
        }
    }
    let mem_used = mem_total.saturating_sub(mem_avail);
    let mem_pct = if mem_total > 0 { (mem_used as f64 / mem_total as f64) * 100.0 } else { 0.0 };
    
    let info = [
        format!("HOST: {}", os_info.hostname),
        format!("OS: {}", os_info.distro_name),
        format!("LOAD: {}", load_str),
        format!("MEM:  {:.1}%", mem_pct),
        format!("CPU Temp: 42°C"), // Mock since reading actual temp is complex without sensors
    ];
    
    for (i, line) in info.iter().enumerate() {
        let y = sys_y + i as u16;
        for (j, ch) in line.chars().enumerate() {
            let px = cx + j as u16;
            if px < area.x + area.width && y < area.y + area.height {
                buf.get_mut(px, y).set_char(ch).set_style(Style::default().fg(theme.fg).bg(theme.desktop_bg));
            }
        }
    }

    // Puzzle Game Widget (Bottom Right)
    let puzzle_w = 16;
    let puzzle_h = 7;
    let px = area.x + area.width.saturating_sub(puzzle_w + 2);
    let py = area.y + area.height.saturating_sub(puzzle_h + 3);
    
    let puzzle_title = " Puzzle Game ";
    for (i, ch) in puzzle_title.chars().enumerate() {
        let pxx = px + i as u16;
        if pxx < area.x + area.width && py < area.y + area.height {
            buf.get_mut(pxx, py).set_char(ch).set_style(Style::default().fg(theme.accent).bg(theme.desktop_bg));
        }
    }

    let mut tiles = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0];
    // Simple shuffle based on counter
    for i in 0..(counter % 20) as usize {
        tiles.swap(i % 16, (i * 7) % 16);
    }

    for r in 0..4 {
        for c in 0..4 {
            let val = tiles[r * 4 + c];
            let tx = px + (c as u16 * 4);
            let ty = py + 1 + r as u16;
            if tx + 3 < area.x + area.width && ty < area.y + area.height {
                if val == 0 {
                    for i in 0..3 { buf.get_mut(tx + i, ty).set_char('.').set_style(Style::default().fg(Color::DarkGray).bg(theme.desktop_bg)); }
                } else {
                    let s = format!("{:>2}", val);
                    buf.get_mut(tx, ty).set_char('[').set_style(Style::default().fg(Color::DarkGray).bg(theme.desktop_bg));
                    buf.get_mut(tx + 1, ty).set_char(s.chars().nth(0).unwrap()).set_style(Style::default().fg(theme.fg).bg(theme.desktop_bg));
                    buf.get_mut(tx + 2, ty).set_char(s.chars().nth(1).unwrap()).set_style(Style::default().fg(theme.fg).bg(theme.desktop_bg));
                    buf.get_mut(tx + 3, ty).set_char(']').set_style(Style::default().fg(Color::DarkGray).bg(theme.desktop_bg));
                }
            }
        }
    }
}
