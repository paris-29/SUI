use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::{Color, Modifier, Style},
};

use crate::theme::Theme;

pub trait Applet {
    fn title(&self) -> &str;
    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, focused: bool);
    fn handle_key(&mut self, key: &KeyEvent) -> bool;
    fn handle_click(&mut self, _x: u16, _y: u16) {}
    fn update(&mut self);
    fn as_any(&mut self) -> &mut dyn std::any::Any;
}

pub type AppletBox = Box<dyn Applet>;

// ─── Terminal Applet ────────────────────────────────────────────

pub struct TerminalApplet {
    lines: Vec<String>,
    input: String,
    scroll: usize,
    prompt: String,
    cwd: String,
    history: Vec<String>,
    history_idx: Option<usize>,
    cursor_pos: usize,
    last_exit_ok: bool,
}

impl TerminalApplet {
    pub fn new() -> Self {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| "~".to_string());
        let user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
        Self {
            lines: vec![
                format!("SUI Terminal v0.3.0 — {}", cwd),
                "Type commands and press Enter. Use ↑↓ for history.".to_string(),
                String::new(),
            ],
            input: String::new(),
            scroll: 0,
            prompt: format!("{}@sui:{} $ ", user, shorten_path(&cwd)),
            cwd,
            history: Vec::new(),
            history_idx: None,
            cursor_pos: 0,
            last_exit_ok: true,
        }
    }

    fn update_prompt(&mut self) {
        let user = std::env::var("USER").unwrap_or_else(|_| "user".to_string());
        let indicator = if self.last_exit_ok { "✓" } else { "✗" };
        self.prompt = format!("{} {}@sui:{} $ ", indicator, user, shorten_path(&self.cwd));
    }

    fn execute_command(&mut self, cmd: &str) {
        self.lines.push(format!("{}{}", self.prompt, cmd));

        let trimmed = cmd.trim();

        if trimmed.is_empty() {
            return;
        }

        // Add to history
        if self.history.last().map(|h| h.as_str()) != Some(trimmed) {
            self.history.push(trimmed.to_string());
        }
        self.history_idx = None;

        if trimmed == "clear" || trimmed == "cls" {
            self.lines.clear();
            self.last_exit_ok = true;
            self.update_prompt();
            return;
        }

        if trimmed.starts_with("cd ") {
            let dir = trimmed[3..].trim();
            let target = if dir == "~" || dir.is_empty() {
                std::env::var("HOME").unwrap_or_else(|_| "/".to_string())
            } else if dir.starts_with('/') {
                dir.to_string()
            } else {
                let current = std::path::Path::new(&self.cwd);
                current.join(dir).to_string_lossy().to_string()
            };
            match std::env::set_current_dir(&target) {
                Ok(()) => {
                    self.cwd = std::env::current_dir()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_else(|_| target);
                    self.last_exit_ok = true;
                    self.update_prompt();
                }
                Err(e) => {
                    self.lines.push(format!("  cd: {}", e));
                    self.last_exit_ok = false;
                    self.update_prompt();
                }
            }
            return;
        }

        match std::process::Command::new("sh")
            .arg("-c")
            .arg(trimmed)
            .current_dir(&self.cwd)
            .output()
        {
            Ok(output) => {
                if !output.stdout.is_empty() {
                    let stdout = String::from_utf8_lossy(&output.stdout);
                    for line in stdout.trim_end().lines() {
                        self.lines.push(format!("  {}", line));
                    }
                }
                if !output.stderr.is_empty() {
                    let stderr = String::from_utf8_lossy(&output.stderr);
                    for line in stderr.trim_end().lines() {
                        self.lines.push(format!("  {}", line));
                    }
                }
                self.last_exit_ok = output.status.code() == Some(0);
                if !self.last_exit_ok {
                    self.lines.push(format!(
                        "  [exit code: {}]",
                        output.status.code().unwrap_or(-1)
                    ));
                }
            }
            Err(e) => {
                self.lines.push(format!("  error: {}", e));
                self.last_exit_ok = false;
            }
        }
        self.update_prompt();
    }
}

fn shorten_path(path: &str) -> String {
    if let Ok(home) = std::env::var("HOME") {
        if path.starts_with(&home) {
            return format!("~{}", &path[home.len()..]);
        }
    }
    path.to_string()
}

impl Applet for TerminalApplet {
    fn as_any(&mut self) -> &mut dyn std::any::Any { self }

    fn title(&self) -> &str {
        "Terminal"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, focused: bool) {
        if area.width < 5 || area.height < 3 {
            return;
        }

        let max_visible = area.height.saturating_sub(2) as usize;

        let visible_lines: Vec<&String> = self.lines.iter().rev().skip(self.scroll).rev().collect();
        let start = visible_lines.len().saturating_sub(max_visible);
        for i in 0..max_visible {
            let y = area.y + i as u16;
            if y >= area.y + area.height {
                break;
            }
            let idx = start + i;
            if idx < visible_lines.len() {
                let line = &visible_lines[idx];
                for (j, ch) in line.chars().enumerate() {
                    let cx = area.x + j as u16;
                    if cx < area.x + area.width {
                        buf.get_mut(cx, y)
                            .set_char(ch)
                            .set_style(Style::default().fg(theme.fg).bg(theme.bg));
                    }
                }
            }
        }

        let input_y = area.y + area.height.saturating_sub(1);
        if input_y < area.y + area.height {
            let prompt_line = format!("{}{}", self.prompt, self.input);
            let cursor_screen_pos = self.prompt.chars().count() + self.cursor_pos;
            for (j, ch) in prompt_line.chars().enumerate() {
                let cx = area.x + j as u16;
                if cx < area.x + area.width {
                    let style = if focused && j == cursor_screen_pos {
                        Style::default().fg(theme.bg).bg(theme.fg)
                    } else {
                        Style::default().fg(theme.fg).bg(theme.bg)
                    };
                    buf.get_mut(cx, input_y)
                        .set_char(ch)
                        .set_style(style);
                }
            }
            // Render cursor at end if at end of input
            if focused && cursor_screen_pos == prompt_line.chars().count() {
                let cx = area.x + cursor_screen_pos as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, input_y)
                        .set_char(' ')
                        .set_style(Style::default().fg(theme.bg).bg(theme.fg));
                }
            }
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> bool {
        use crossterm::event::KeyModifiers;
        match key.code {
            KeyCode::Enter => {
                let cmd = self.input.clone();
                if !cmd.trim().is_empty() {
                    self.execute_command(&cmd);
                } else {
                    self.lines.push(format!("{}", self.prompt));
                }
                self.input.clear();
                self.cursor_pos = 0;
                self.scroll = 0;
                true
            }
            KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.lines.clear();
                true
            }
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.input.clear();
                self.cursor_pos = 0;
                true
            }
            KeyCode::Char('w') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                // Delete word backward
                let before: String = self.input.chars().take(self.cursor_pos).collect();
                let after: String = self.input.chars().skip(self.cursor_pos).collect();
                let trimmed = before.trim_end();
                let new_end = trimmed.rfind(' ').map(|i| i + 1).unwrap_or(0);
                let new_before: String = before.chars().take(new_end).collect();
                self.cursor_pos = new_before.chars().count();
                self.input = format!("{}{}", new_before, after);
                true
            }
            KeyCode::Char('a') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.cursor_pos = 0;
                true
            }
            KeyCode::Char('e') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.cursor_pos = self.input.chars().count();
                true
            }
            KeyCode::Char(c) => {
                let byte_idx: usize = self.input.chars().take(self.cursor_pos).map(|c| c.len_utf8()).sum();
                self.input.insert(byte_idx, c);
                self.cursor_pos += 1;
                true
            }
            KeyCode::Backspace => {
                if self.cursor_pos > 0 {
                    let byte_idx: usize = self.input.chars().take(self.cursor_pos).map(|c| c.len_utf8()).sum();
                    let prev_char_len = self.input[..byte_idx].chars().last().map(|c| c.len_utf8()).unwrap_or(0);
                    self.input.remove(byte_idx - prev_char_len);
                    self.cursor_pos -= 1;
                }
                true
            }
            KeyCode::Left => {
                if self.cursor_pos > 0 {
                    self.cursor_pos -= 1;
                }
                true
            }
            KeyCode::Right => {
                if self.cursor_pos < self.input.chars().count() {
                    self.cursor_pos += 1;
                }
                true
            }
            KeyCode::Home => {
                self.cursor_pos = 0;
                true
            }
            KeyCode::End => {
                self.cursor_pos = self.input.chars().count();
                true
            }
            KeyCode::Up => {
                if !self.history.is_empty() {
                    let idx = match self.history_idx {
                        Some(i) => i.saturating_sub(1),
                        None => self.history.len() - 1,
                    };
                    self.history_idx = Some(idx);
                    self.input = self.history[idx].clone();
                    self.cursor_pos = self.input.chars().count();
                }
                true
            }
            KeyCode::Down => {
                if let Some(idx) = self.history_idx {
                    if idx + 1 < self.history.len() {
                        let new_idx = idx + 1;
                        self.history_idx = Some(new_idx);
                        self.input = self.history[new_idx].clone();
                        self.cursor_pos = self.input.chars().count();
                    } else {
                        self.history_idx = None;
                        self.input.clear();
                        self.cursor_pos = 0;
                    }
                }
                true
            }
            KeyCode::PageUp => {
                self.scroll = self.scroll.saturating_add(5);
                true
            }
            KeyCode::PageDown => {
                self.scroll = self.scroll.saturating_sub(5);
                true
            }
            KeyCode::Tab => {
                // Basic tab completion
                let before_cursor: String = self.input.chars().take(self.cursor_pos).collect();
                let last_word = before_cursor.split_whitespace().last().unwrap_or("");
                if !last_word.is_empty() {
                    if let Ok(entries) = std::fs::read_dir(&self.cwd) {
                        let matches: Vec<String> = entries
                            .flatten()
                            .filter_map(|e| {
                                let name = e.file_name().to_string_lossy().to_string();
                                if name.starts_with(last_word) { Some(name) } else { None }
                            })
                            .collect();
                        if matches.len() == 1 {
                            let completion = &matches[0][last_word.len()..];
                            let byte_idx: usize = self.input.chars().take(self.cursor_pos).map(|c| c.len_utf8()).sum();
                            self.input.insert_str(byte_idx, completion);
                            self.cursor_pos += completion.chars().count();
                            if std::path::Path::new(&self.cwd).join(&matches[0]).is_dir() {
                                let byte_idx2: usize = self.input.chars().take(self.cursor_pos).map(|c| c.len_utf8()).sum();
                                self.input.insert(byte_idx2, '/');
                                self.cursor_pos += 1;
                            }
                        } else if matches.len() > 1 {
                            self.lines.push(format!("  {}", matches.join("  ")));
                        }
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn update(&mut self) {}
}

// ─── Files Applet ───────────────────────────────────────────────

pub struct FilesApplet {
    entries: Vec<FileEntry>,
    selected: usize,
    scroll: usize,
    cwd: String,
    show_hidden: bool,
}

pub struct FileEntry {
    name: String,
    is_dir: bool,
    size: u64,
}

fn format_size(bytes: u64) -> String {
    if bytes >= 1_073_741_824 { format!("{:.1}G", bytes as f64 / 1_073_741_824.0) }
    else if bytes >= 1_048_576 { format!("{:.1}M", bytes as f64 / 1_048_576.0) }
    else if bytes >= 1024 { format!("{:.1}K", bytes as f64 / 1024.0) }
    else { format!("{}B", bytes) }
}

impl FilesApplet {
    pub fn new() -> Self {
        let cwd = std::env::current_dir()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|_| ".".to_string());
        let entries = Self::read_dir(&cwd, false);
        Self { entries, selected: 0, scroll: 0, cwd, show_hidden: false }
    }

    fn read_dir(path: &str, show_hidden: bool) -> Vec<FileEntry> {
        let mut entries = vec![FileEntry { name: "..".to_string(), is_dir: true, size: 0 }];
        if let Ok(read_dir) = std::fs::read_dir(path) {
            for entry in read_dir.flatten() {
                let p = entry.path();
                let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                if !show_hidden && name.starts_with('.') { continue; }
                let is_dir = p.is_dir();
                let size = p.metadata().map(|m| m.len()).unwrap_or(0);
                entries.push(FileEntry { name, is_dir, size });
            }
        }
        entries[1..].sort_by(|a, b| {
            if a.is_dir != b.is_dir { b.is_dir.cmp(&a.is_dir) }
            else { a.name.to_lowercase().cmp(&b.name.to_lowercase()) }
        });
        entries
    }

    fn refresh(&mut self) {
        self.entries = Self::read_dir(&self.cwd, self.show_hidden);
        self.selected = 0;
        self.scroll = 0;
    }

    fn navigate_up(&mut self) {
        if let Some(parent) = std::path::Path::new(&self.cwd).parent() {
            self.cwd = parent.to_string_lossy().to_string();
            self.refresh();
        }
    }
}

impl Applet for FilesApplet {
    fn as_any(&mut self) -> &mut dyn std::any::Any { self }

    fn title(&self) -> &str {
        "File Manager"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, focused: bool) {
        if area.width < 3 || area.height < 2 { return; }

        let hidden_str = if self.show_hidden { "[H]" } else { "" };
        let header = format!("  {} {} {} items", shorten_path(&self.cwd), hidden_str, self.entries.len());
        let hs = Style::default().fg(Color::DarkGray).bg(theme.bg);
        for (i, ch) in header.chars().enumerate() {
            let cx = area.x + i as u16;
            if cx < area.x + area.width { buf.get_mut(cx, area.y).set_char(ch).set_style(hs); }
        }

        let max_visible = area.height.saturating_sub(2) as usize;
        for i in 0..max_visible {
            let idx = self.scroll + i;
            if idx >= self.entries.len() { break; }
            let entry = &self.entries[idx];
            let y = area.y + 1 + i as u16;
            let selected = idx == self.selected && focused;

            let prefix = if entry.name == ".." { "↩ " } else if entry.is_dir { "📁 " } else { "📄 " };
            let size_str = if entry.is_dir { "     ".to_string() } else { format!("{:>5}", format_size(entry.size)) };
            let name_max = area.width.saturating_sub(8) as usize;
            let truncated: String = entry.name.chars().take(name_max).collect();
            let display = format!("{}{}", prefix, truncated);

            let style = if selected {
                Style::default().fg(theme.highlight_fg).bg(theme.highlight_bg)
            } else if entry.is_dir {
                Style::default().fg(Color::Cyan).bg(theme.bg)
            } else {
                Style::default().fg(theme.fg).bg(theme.bg)
            };

            for (j, ch) in display.chars().enumerate() {
                let cx = area.x + j as u16;
                if cx < area.x + area.width { buf.get_mut(cx, y).set_char(ch).set_style(style); }
            }

            // Size on right side
            if !entry.is_dir {
                let size_x = area.x + area.width.saturating_sub(size_str.len() as u16 + 1);
                for (j, ch) in size_str.chars().enumerate() {
                    let cx = size_x + j as u16;
                    if cx < area.x + area.width {
                        buf.get_mut(cx, y).set_char(ch).set_style(Style::default().fg(Color::DarkGray).bg(if selected { theme.highlight_bg } else { theme.bg }));
                    }
                }
            }
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> bool {
        use crossterm::event::KeyModifiers;
        match key.code {
            KeyCode::Up => {
                if self.selected > 0 { self.selected -= 1; if self.selected < self.scroll { self.scroll = self.selected; } }
                true
            }
            KeyCode::Down => {
                if self.selected + 1 < self.entries.len() {
                    self.selected += 1;
                    let max_visible = 20;
                    if self.selected >= self.scroll + max_visible { self.scroll = self.selected.saturating_sub(max_visible - 1); }
                }
                true
            }
            KeyCode::Enter => {
                if let Some(entry) = self.entries.get(self.selected) {
                    if entry.name == ".." {
                        self.navigate_up();
                    } else if entry.is_dir {
                        let new_path = std::path::Path::new(&self.cwd).join(&entry.name).to_string_lossy().to_string();
                        self.cwd = new_path;
                        self.refresh();
                    }
                }
                true
            }
            KeyCode::Backspace => { self.navigate_up(); true }
            KeyCode::Char('h') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.show_hidden = !self.show_hidden;
                self.refresh();
                true
            }
            _ => false,
        }
    }

    fn update(&mut self) {}
}

// ─── Monitor Applet (enhanced) ─────────────────────────────────

pub struct MonitorApplet {
    hostname: String,
    os_info: String,
    mem_used: u64,
    mem_total: u64,
    uptime_line: String,
    update_counter: u8,
    cpu_percent: f64,
    load_avg: String,
    processes: u64,
    cpu_history: std::collections::VecDeque<f64>,
    mem_history: std::collections::VecDeque<f64>,
}

impl MonitorApplet {
    pub fn new() -> Self {
        let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname")
            .unwrap_or_else(|_| "unknown".to_string())
            .trim()
            .to_string();

        let os_info = std::fs::read_to_string("/proc/sys/kernel/ostype")
            .unwrap_or_else(|_| "Linux".to_string())
            .trim()
            .to_string();

        let mut cpu_history = std::collections::VecDeque::with_capacity(30);
        cpu_history.resize(30, 0.0);
        let mut mem_history = std::collections::VecDeque::with_capacity(30);
        mem_history.resize(30, 0.0);

        Self {
            hostname,
            os_info,
            mem_used: 0,
            mem_total: 0,
            uptime_line: String::new(),
            update_counter: 0,
            cpu_percent: 0.0,
            load_avg: String::new(),
            processes: 0,
            cpu_history,
            mem_history,
        }
    }

    fn read_meminfo(&self) -> (u64, u64, u64) {
        let content = std::fs::read_to_string("/proc/meminfo").unwrap_or_default();
        let mut total = 0;
        let mut available = 0;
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
        (total, available, total.saturating_sub(available))
    }

    fn read_cpu(&self) -> f64 {
        let content = std::fs::read_to_string("/proc/stat").unwrap_or_default();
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
                    return (total.saturating_sub(idle)) as f64 / total as f64 * 100.0;
                }
            }
        }
        0.0
    }

    fn read_uptime(&self) -> String {
        let content = std::fs::read_to_string("/proc/uptime").unwrap_or_default();
        if let Some(secs_str) = content.split_whitespace().next() {
            if let Ok(secs) = secs_str.parse::<f64>() {
                let days = (secs / 86400.0) as u64;
                let hours = ((secs % 86400.0) / 3600.0) as u64;
                let minutes = ((secs % 3600.0) / 60.0) as u64;
                if days > 0 {
                    return format!("{}d {}h {}m", days, hours, minutes);
                }
                return format!("{}h {}m", hours, minutes);
            }
        }
        "unknown".to_string()
    }

    fn render_mem_bar(&self, buf: &mut Buffer, x: u16, y: u16, w: u16, theme: &Theme) {
        let pct = if self.mem_total > 0 {
            (self.mem_used as f64 / self.mem_total as f64).min(1.0)
        } else {
            0.0
        };
        let bar_w = w.saturating_sub(2).max(4) as usize;
        let filled = (bar_w as f64 * pct) as usize;

        let bar_color = if pct > 0.8 {
            Color::Red
        } else if pct > 0.6 {
            Color::Yellow
        } else {
            Color::Green
        };

        for i in 0..bar_w {
            let cx = x + i as u16;
            if i < filled {
                buf.get_mut(cx, y)
                    .set_char('█')
                    .set_style(Style::default().fg(bar_color).bg(theme.bg));
            } else {
                buf.get_mut(cx, y)
                    .set_char('░')
                    .set_style(Style::default().fg(Color::DarkGray).bg(theme.bg));
            }
        }
    }
}

impl Applet for MonitorApplet {
    fn as_any(&mut self) -> &mut dyn std::any::Any { self }

    fn title(&self) -> &str {
        "System Monitor"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, _focused: bool) {
        if area.width < 10 || area.height < 5 {
            return;
        }

        let mut y = area.y + 1;
        let max_y = area.y + area.height;
        let col1_x = area.x + 2;
        let bar_x = area.x + 2;
        let bar_w = area.width.saturating_sub(4) as u16;

        let sys_line = format!(" {} @ {}  |  {}  |  Load: {}",
            self.os_info, self.hostname, self.uptime_line, self.load_avg);
        if y < max_y {
            let style = Style::default().fg(Color::DarkGray).bg(theme.bg);
            for (j, ch) in sys_line.chars().enumerate() {
                let cx = col1_x + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, y).set_char(ch).set_style(style);
                }
            }
        }
        y += 2;

        // CPU
        if y < max_y {
            let cpu_str = format!(" CPU: {:.1}%  [{} procs]", self.cpu_percent, self.processes);
            let style = Style::default().fg(Color::Yellow).bg(theme.bg);
            for (j, ch) in cpu_str.chars().enumerate() {
                let cx = col1_x + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, y).set_char(ch).set_style(style);
                }
            }
        }
        y += 1;

        // CPU bar
        if y < max_y && bar_w > 4 {
            let pct = (self.cpu_percent / 100.0).min(1.0);
            let filled = (bar_w as f64 * pct) as usize;
            for i in 0..bar_w as usize {
                let cx = bar_x + i as u16;
                let c = if i < filled { '█' } else { '░' };
                let color = if pct > 0.8 { Color::Red } else if pct > 0.5 { Color::Yellow } else { Color::Green };
                buf.get_mut(cx, y)
                    .set_char(c)
                    .set_style(Style::default().fg(color).bg(theme.bg));
            }
        }
        y += 2;

        // Memory
        if y < max_y {
            let mem_gb_used = self.mem_used as f64 / 1_048_576.0;
            let mem_gb_total = self.mem_total as f64 / 1_048_576.0;
            let mem_pct = if self.mem_total > 0 { self.mem_used as f64 / self.mem_total as f64 * 100.0 } else { 0.0 };
            let mem_str = format!(" MEM: {:.1}G / {:.1}G ({:.0}%)", mem_gb_used, mem_gb_total, mem_pct);
            let style = Style::default().fg(Color::Cyan).bg(theme.bg);
            for (j, ch) in mem_str.chars().enumerate() {
                let cx = col1_x + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, y).set_char(ch).set_style(style);
                }
            }
        }
        y += 1;

        // Memory bar
        if y < max_y && bar_w > 4 {
            self.render_mem_bar(buf, bar_x, y, bar_w, theme);
        }
        y += 2;

        // Sparklines
        if y + 2 < max_y && area.width > 20 {
            let spark_w = area.width.saturating_sub(4);
            let spark_x = area.x + 2;
            
            // CPU Sparkline
            let cpu_lbl = "CPU History ";
            for (i, ch) in cpu_lbl.chars().enumerate() {
                let cx = spark_x + i as u16;
                if cx < area.x + area.width { buf.get_mut(cx, y).set_char(ch).set_style(Style::default().fg(Color::DarkGray).bg(theme.bg)); }
            }
            self.render_sparkline(buf, spark_x + cpu_lbl.len() as u16, y, spark_w.saturating_sub(cpu_lbl.len() as u16), &self.cpu_history, Color::Yellow, theme.bg);
            y += 1;

            // Mem Sparkline
            let mem_lbl = "MEM History ";
            for (i, ch) in mem_lbl.chars().enumerate() {
                let cx = spark_x + i as u16;
                if cx < area.x + area.width { buf.get_mut(cx, y).set_char(ch).set_style(Style::default().fg(Color::DarkGray).bg(theme.bg)); }
            }
            self.render_sparkline(buf, spark_x + mem_lbl.len() as u16, y, spark_w.saturating_sub(mem_lbl.len() as u16), &self.mem_history, Color::Cyan, theme.bg);
        }
    }

    fn handle_key(&mut self, _key: &KeyEvent) -> bool {
        false
    }

    fn update(&mut self) {
        // Fetch metrics
        if let Ok(content) = std::fs::read_to_string("/proc/stat") {
            if let Some(line) = content.lines().next() {
                let parts: Vec<u64> = line.split_whitespace().skip(1).filter_map(|s| s.parse().ok()).collect();
                if parts.len() >= 3 {
                    let idle = parts[3];
                    let total: u64 = parts.iter().sum();
                    if total > 0 {
                        self.cpu_percent = (total.saturating_sub(idle)) as f64 / total as f64 * 100.0;
                        self.cpu_history.push_back(self.cpu_percent);
                        if self.cpu_history.len() > 100 { self.cpu_history.pop_front(); }
                    }
                }
            }
        }

        if let Ok(content) = std::fs::read_to_string("/proc/meminfo") {
            let mut total = 0u64;
            let mut available = 0u64;
            for line in content.lines() {
                if line.starts_with("MemTotal:") { total = line.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0); }
                if line.starts_with("MemAvailable:") { available = line.split_whitespace().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0); }
            }
            if total > 0 {
                self.mem_total = total;
                self.mem_used = total.saturating_sub(available);
                let pct = (self.mem_used as f64 / total as f64) * 100.0;
                self.mem_history.push_back(pct);
                if self.mem_history.len() > 100 { self.mem_history.pop_front(); }
            }
        }
    }
}

impl MonitorApplet {
    fn render_sparkline(&self, buf: &mut Buffer, x: u16, y: u16, width: u16, history: &std::collections::VecDeque<f64>, fg: Color, bg: Color) {
        let sparks = [' ', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
        let w = width as usize;
        let start_idx = history.len().saturating_sub(w);
        
        let mut cx = x;
        for &val in history.iter().skip(start_idx).take(w) {
            let val = val.clamp(0.0, 100.0);
            let spark_idx = ((val / 100.0) * (sparks.len() as f64 - 1.0)).round() as usize;
            let ch = sparks[spark_idx];
            if cx < x + width {
                buf.get_mut(cx, y).set_char(ch).set_style(Style::default().fg(fg).bg(bg));
                cx += 1;
            }
        }
    }
}

    fn handle_key(&mut self, _key: &KeyEvent) -> bool {
        false
    }

    fn update(&mut self) {
        self.update_counter = self.update_counter.wrapping_add(1);
        if self.update_counter % 10 == 0 {
            self.cpu_percent = self.read_cpu();
            let (total, _avail, used) = self.read_meminfo();
            self.mem_total = total;
            self.mem_used = used;
            self.uptime_line = self.read_uptime();

            self.cpu_history.pop_front();
            self.cpu_history.push_back(self.cpu_percent);

            let mem_pct = if self.mem_total > 0 { self.mem_used as f64 / self.mem_total as f64 * 100.0 } else { 0.0 };
            self.mem_history.pop_front();
            self.mem_history.push_back(mem_pct);

            if let Ok(load) = std::fs::read_to_string("/proc/loadavg") {
                let parts: Vec<&str> = load.split_whitespace().collect();
                if parts.len() >= 3 {
                    self.load_avg = format!("{} {} {}", parts[0], parts[1], parts[2]);
                }
            }

            if let Ok(stat) = std::fs::read_to_string("/proc/stat") {
                let nprocs = stat.lines().filter(|l| l.starts_with("cpu") && l.len() > 3 && l.as_bytes()[3] != b's').count();
                self.processes = nprocs as u64;
            }
        }
    }
}

// ─── Task Manager Applet ───────────────────────────────────────

pub struct TaskManagerApplet {
    processes: Vec<ProcessInfo>,
    sort_by: SortField,
    sort_asc: bool,
    selected: usize,
    scroll: usize,
    update_counter: u8,
}

struct ProcessInfo {
    pid: u32,
    name: String,
    cpu: f64,
    mem_mb: f64,
    state: String,
    user: String,
}

#[derive(PartialEq)]
enum SortField {
    Pid,
    Name,
    Cpu,
    Mem,
}

impl TaskManagerApplet {
    pub fn new() -> Self {
        Self {
            processes: Vec::new(),
            sort_by: SortField::Cpu,
            sort_asc: false,
            selected: 0,
            scroll: 0,
            update_counter: 0,
        }
    }

    fn read_processes(&mut self) {
        let mut procs = Vec::new();
        if let Ok(dir) = std::fs::read_dir("/proc") {
            for entry in dir.flatten() {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();
                let pid: u32 = match name_str.parse() {
                    Ok(p) => p,
                    Err(_) => continue,
                };

                let stat_path = entry.path().join("stat");
                let status_path = entry.path().join("status");

                let content = std::fs::read_to_string(&stat_path).unwrap_or_default();
                let status_content = std::fs::read_to_string(&status_path).unwrap_or_default();

                let fields: Vec<&str> = content.split_whitespace().collect();
                if fields.len() < 22 {
                    continue;
                }

                let proc_name = fields[1].trim_matches('(').trim_matches(')').to_string();
                let state = fields[2].to_string();

                let utime: u64 = fields.get(11).and_then(|v| v.parse().ok()).unwrap_or(0);
                let stime: u64 = fields.get(12).and_then(|v| v.parse().ok()).unwrap_or(0);
                let total_time = utime + stime;

                let cpu = if total_time > 0 && self.update_counter > 0 {
                    (total_time as f64 / 100.0).min(100.0)
                } else {
                    0.0
                };

                let mut rss_kb = 0u64;
                let mut user = String::new();
                for line in status_content.lines() {
                    if line.starts_with("VmRSS:") {
                        if let Some(val) = line.split_whitespace().nth(1) {
                            rss_kb = val.parse().unwrap_or(0);
                        }
                    }
                    if line.starts_with("Uid:") {
                        let uid_str = line.split_whitespace().nth(1).unwrap_or("0");
                        let uid: u32 = uid_str.parse().unwrap_or(0);
                        user = users_name(uid);
                    }
                }

                let mem_mb = rss_kb as f64 / 1024.0;

                procs.push(ProcessInfo {
                    pid,
                    name: proc_name,
                    cpu,
                    mem_mb,
                    state,
                    user,
                });
            }
        }

        procs.sort_by(|a, b| {
            let cmp = match self.sort_by {
                SortField::Pid => a.pid.cmp(&b.pid),
                SortField::Name => a.name.cmp(&b.name),
                SortField::Cpu => a.cpu.partial_cmp(&b.cpu).unwrap_or(std::cmp::Ordering::Equal),
                SortField::Mem => a.mem_mb.partial_cmp(&b.mem_mb).unwrap_or(std::cmp::Ordering::Equal),
            };
            if self.sort_asc { cmp } else { cmp.reverse() }
        });

        self.processes = procs;
    }
}

fn users_name(uid: u32) -> String {
    // Simple fallback: try to read from /etc/passwd
    if let Ok(content) = std::fs::read_to_string("/etc/passwd") {
        for line in content.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() > 2 {
                if let Ok(u) = parts[2].parse::<u32>() {
                    if u == uid {
                        return parts[0].to_string();
                    }
                }
            }
        }
    }
    uid.to_string()
}

impl Applet for TaskManagerApplet {
    fn as_any(&mut self) -> &mut dyn std::any::Any { self }

    fn title(&self) -> &str {
        "Task Manager"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, focused: bool) {
        if area.width < 15 || area.height < 3 {
            return;
        }

        let header_style = Style::default()
            .fg(Color::DarkGray)
            .bg(theme.bg)
            .add_modifier(Modifier::BOLD);
        let headers = [
            (" PID", SortField::Pid),
            (" NAME", SortField::Name),
            (" CPU%", SortField::Cpu),
            (" MEM", SortField::Mem),
            (" STATE", SortField::Name),
            (" USER", SortField::Name),
        ];

        let mut hx = area.x + 1;
        for (hdr, field) in &headers {
            let is_sort = *field == self.sort_by;
            let marker = if is_sort {
                if self.sort_asc { "▲" } else { "▼" }
            } else {
                " "
            };
            let display = format!("{}{}", hdr, marker);
            let style = if is_sort {
                header_style.fg(theme.accent)
            } else {
                header_style
            };
            for (j, ch) in display.chars().enumerate() {
                let cx = hx + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, area.y).set_char(ch).set_style(style);
                }
            }
            hx += 10;
        }

        // sep
        let sep_y = area.y + 1;
        if sep_y < area.y + area.height {
            for cx in area.x + 1..area.x + area.width - 1 {
                buf.get_mut(cx, sep_y)
                    .set_char('─')
                    .set_style(Style::default().fg(Color::DarkGray));
            }
        }

        let max_visible = area.height.saturating_sub(3) as usize;
        for i in 0..max_visible {
            let idx = self.scroll + i;
            if idx >= self.processes.len() {
                break;
            }
            let p = &self.processes[idx];
            let y = area.y + 2 + i as u16;
            if y >= area.y + area.height {
                break;
            }
            let sel = idx == self.selected && focused;
            let row_style = if sel {
                Style::default().fg(theme.highlight_fg).bg(theme.highlight_bg)
            } else {
                Style::default().fg(theme.fg).bg(theme.bg)
            };

            let line = format!(
                " {:>5} {:<12} {:>5.1} {:>6.1}M {:>5} {:<8}",
                p.pid,
                p.name.chars().take(12).collect::<String>(),
                p.cpu,
                p.mem_mb,
                p.state,
                p.user.chars().take(8).collect::<String>(),
            );

            for (j, ch) in line.chars().enumerate() {
                let cx = area.x + j as u16;
                if cx < area.x + area.width {
                    buf.get_mut(cx, y).set_char(ch).set_style(row_style);
                }
            }
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> bool {
        match key.code {
            KeyCode::Up => {
                if self.selected > 0 {
                    self.selected -= 1;
                    if self.selected < self.scroll {
                        self.scroll = self.selected;
                    }
                }
                true
            }
            KeyCode::Down => {
                if self.selected + 1 < self.processes.len() {
                    self.selected += 1;
                    let max_visible = 20usize;
                    if self.selected >= self.scroll + max_visible {
                        self.scroll = self.selected.saturating_sub(max_visible.saturating_sub(1));
                    }
                }
                true
            }
            KeyCode::Char('p') => {
                if self.sort_by == SortField::Pid {
                    self.sort_asc = !self.sort_asc;
                } else {
                    self.sort_by = SortField::Pid;
                    self.sort_asc = true;
                }
                true
            }
            KeyCode::Char('n') => {
                if self.sort_by == SortField::Name {
                    self.sort_asc = !self.sort_asc;
                } else {
                    self.sort_by = SortField::Name;
                    self.sort_asc = true;
                }
                true
            }
            KeyCode::Char('c') => {
                if self.sort_by == SortField::Cpu {
                    self.sort_asc = !self.sort_asc;
                } else {
                    self.sort_by = SortField::Cpu;
                    self.sort_asc = false;
                }
                true
            }
            KeyCode::Char('m') => {
                if self.sort_by == SortField::Mem {
                    self.sort_asc = !self.sort_asc;
                } else {
                    self.sort_by = SortField::Mem;
                    self.sort_asc = false;
                }
                true
            }
            _ => false,
        }
    }

    fn update(&mut self) {
        self.update_counter = self.update_counter.wrapping_add(1);
        if self.update_counter % 20 == 0 {
            self.read_processes();
        }
    }
}

// ─── About Applet ──────────────────────────────────────────────

pub struct AboutApplet;

impl Applet for AboutApplet {
    fn as_any(&mut self) -> &mut dyn std::any::Any { self }

    fn title(&self) -> &str {
        "About SUI"
    }

    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, _focused: bool) {
        let logo = vec![
            "  ███████╗██╗   ██╗██╗",
            "  ██╔════╝██║   ██║██║",
            "  ███████╗██║   ██║██║",
            "  ╚════██║██║   ██║██║",
            "  ███████║╚██████╔╝███████╗",
            "  ╚══════╝ ╚═════╝ ╚══════╝",
        ];

        for (i, line) in logo.iter().enumerate() {
            let y = area.y + i as u16 + 1;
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

        let info_y = area.y + 9;
        let lines = vec![
            " SUI v0.3.0",
            " Shell UI - Desktop Environment for Terminal",
            "",
            " A terminal-based desktop environment designed",
            " for headless servers and devices without a",
            " display server.",
            "",
            " Features:",
            "   9 themes  •  Task manager  •  File manager",
            "   Terminal  •  Monitor  •  Calculator  •  Clock",
            "",
            " Controls:",
            "   Arrow keys  : Move cursor / navigate lists",
            "   Enter/Space : Click / activate",
            "   Escape      : Close menus / defocus",
            "   Tab         : Cycle windows",
            "   Ctrl+Alt+Q  : Quit SUI",
        ];

        for (i, line) in lines.iter().enumerate() {
            let y = info_y + i as u16;
            if y >= area.y + area.height {
                break;
            }
            let style = match i {
                0 => Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD)
                    .bg(theme.bg),
                _ => Style::default().fg(theme.fg).bg(theme.bg),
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

    fn handle_key(&mut self, _key: &KeyEvent) -> bool {
        false
    }

    fn update(&mut self) {}
}

// ─── Calculator Applet ─────────────────────────────────────────

pub struct CalcApplet {
    input: String,
    history: Vec<(String, String)>,
}

impl CalcApplet {
    pub fn new() -> Self {
        Self { input: String::new(), history: Vec::new() }
    }

    fn evaluate(&self, expr: &str) -> Result<f64, String> {
        let expr = expr.trim();
        if expr.is_empty() { return Err("empty".to_string()); }
        Self::parse_expr(&mut expr.chars().peekable())
    }

    fn parse_expr(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, String> {
        let mut result = Self::parse_term(chars)?;
        loop {
            while chars.peek() == Some(&' ') { chars.next(); }
            match chars.peek() {
                Some('+') => { chars.next(); result += Self::parse_term(chars)?; }
                Some('-') => { chars.next(); result -= Self::parse_term(chars)?; }
                _ => break,
            }
        }
        Ok(result)
    }

    fn parse_term(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, String> {
        let mut result = Self::parse_factor(chars)?;
        loop {
            while chars.peek() == Some(&' ') { chars.next(); }
            match chars.peek() {
                Some('*') => { chars.next(); result *= Self::parse_factor(chars)?; }
                Some('/') => { chars.next(); let d = Self::parse_factor(chars)?; if d == 0.0 { return Err("div/0".into()); } result /= d; }
                Some('%') => { chars.next(); let d = Self::parse_factor(chars)?; if d == 0.0 { return Err("mod/0".into()); } result %= d; }
                _ => break,
            }
        }
        Ok(result)
    }

    fn parse_factor(chars: &mut std::iter::Peekable<std::str::Chars>) -> Result<f64, String> {
        while chars.peek() == Some(&' ') { chars.next(); }
        if chars.peek() == Some(&'(') {
            chars.next();
            let r = Self::parse_expr(chars)?;
            while chars.peek() == Some(&' ') { chars.next(); }
            if chars.peek() == Some(&')') { chars.next(); }
            return Ok(r);
        }
        if chars.peek() == Some(&'-') {
            chars.next();
            return Ok(-Self::parse_factor(chars)?);
        }
        let mut num = String::new();
        while let Some(&c) = chars.peek() {
            if c.is_ascii_digit() || c == '.' { num.push(c); chars.next(); } else { break; }
        }
        num.parse::<f64>().map_err(|_| "bad number".to_string())
    }
}

impl Applet for CalcApplet {
    fn as_any(&mut self) -> &mut dyn std::any::Any { self }
    fn title(&self) -> &str { "Calculator" }

    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, _focused: bool) {
        if area.width < 5 || area.height < 3 { return; }
        let title = " ═══ Calculator ═══";
        let ts = Style::default().fg(theme.accent).bg(theme.bg).add_modifier(Modifier::BOLD);
        for (j, ch) in title.chars().enumerate() {
            let cx = area.x + 1 + j as u16;
            if cx < area.x + area.width { buf.get_mut(cx, area.y).set_char(ch).set_style(ts); }
        }
        let max_h = area.height.saturating_sub(4) as usize;
        let start = self.history.len().saturating_sub(max_h);
        for (i, (expr, result)) in self.history.iter().skip(start).enumerate() {
            let y = area.y + 2 + i as u16;
            if y >= area.y + area.height.saturating_sub(2) { break; }
            let line = format!("  {} = {}", expr, result);
            let s = Style::default().fg(theme.fg).bg(theme.bg);
            for (j, ch) in line.chars().enumerate() {
                let cx = area.x + j as u16;
                if cx < area.x + area.width { buf.get_mut(cx, y).set_char(ch).set_style(s); }
            }
        }
        let iy = area.y + area.height.saturating_sub(1);
        let input_line = format!("  > {}", self.input);
        let is = Style::default().fg(Color::Yellow).bg(theme.bg);
        for (j, ch) in input_line.chars().enumerate() {
            let cx = area.x + j as u16;
            if cx < area.x + area.width { buf.get_mut(cx, iy).set_char(ch).set_style(is); }
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> bool {
        match key.code {
            KeyCode::Char(c) if "0123456789.+-*/%(). ".contains(c) => { self.input.push(c); true }
            KeyCode::Backspace => { self.input.pop(); true }
            KeyCode::Enter => {
                if !self.input.trim().is_empty() {
                    let result = match self.evaluate(&self.input) {
                        Ok(v) => format!("{}", v),
                        Err(e) => format!("Error: {}", e),
                    };
                    self.history.push((self.input.clone(), result));
                    self.input.clear();
                }
                true
            }
            _ => false,
        }
    }
    fn update(&mut self) {}
}

// ─── Clock Applet ──────────────────────────────────────────────

#[derive(PartialEq)]
pub enum ClockMode { Digital, Analog }

pub struct ClockApplet {
    time_str: String,
    date_str: String,
    cal_lines: Vec<String>,
    tick: u8,
    mode: ClockMode,
    hour: u32,
    minute: u32,
    second: u32,
}

impl ClockApplet {
    pub fn new() -> Self {
        let mut s = Self { time_str: String::new(), date_str: String::new(), cal_lines: Vec::new(), tick: 0, mode: ClockMode::Digital, hour: 0, minute: 0, second: 0 };
        s.refresh();
        s
    }

    fn refresh(&mut self) {
        let now = chrono::Local::now();
        self.time_str = now.format("%H:%M:%S").to_string();
        self.date_str = now.format("%A, %B %e, %Y").to_string();
        let year = now.format("%Y").to_string().parse::<i32>().unwrap_or(2026);
        let month = now.format("%m").to_string().parse::<u32>().unwrap_or(1);
        let today = now.format("%e").to_string().trim().parse::<u32>().unwrap_or(0);
        self.cal_lines = build_calendar(year, month, today);
        
        self.hour = now.format("%H").to_string().parse().unwrap_or(0) % 12;
        self.minute = now.format("%M").to_string().parse().unwrap_or(0);
        self.second = now.format("%S").to_string().parse().unwrap_or(0);
    }
}

fn build_calendar(year: i32, month: u32, today: u32) -> Vec<String> {
    let names = ["January","February","March","April","May","June","July","August","September","October","November","December"];
    let name = names.get((month - 1) as usize).unwrap_or(&"?");
    let header = format!("    {} {}", name, year);
    let dh = "  Su Mo Tu We Th Fr Sa";
    let y = if month <= 2 { year - 1 } else { year };
    let m = if month <= 2 { month + 12 } else { month };
    let dow = (1 + (13 * (m as i32 + 1)) / 5 + y + y / 4 - y / 100 + y / 400) % 7;
    let first_dow = ((dow + 6) % 7) as usize;
    let dim = match month { 1|3|5|7|8|10|12 => 31, 4|6|9|11 => 30, 2 => if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 { 29 } else { 28 }, _ => 30 };
    let mut lines = vec![header, dh.to_string()];
    let mut line = "  ".to_string();
    for _ in 0..first_dow { line.push_str("   "); }
    for d in 1..=dim {
        if d == today { line.push_str(&format!("{:>2}*", d)); } else { line.push_str(&format!("{:>2} ", d)); }
        if (first_dow + d as usize) % 7 == 0 { lines.push(line); line = "  ".to_string(); }
    }
    if !line.trim().is_empty() { lines.push(line); }
    lines
}

impl Applet for ClockApplet {
    fn as_any(&mut self) -> &mut dyn std::any::Any { self }
    fn title(&self) -> &str { "Clock" }

    fn render(&self, area: Rect, buf: &mut Buffer, theme: &Theme, _focused: bool) {
        if area.width < 10 || area.height < 5 { return; }
        
        let switch_lbl = " Press 'a' to toggle mode ";
        for (i, ch) in switch_lbl.chars().enumerate() {
            let cx = area.x + 1 + i as u16;
            if cx < area.x + area.width { buf.get_mut(cx, area.y + area.height - 1).set_char(ch).set_style(Style::default().fg(Color::DarkGray).bg(theme.bg)); }
        }

        if self.mode == ClockMode::Digital {
            let tx = area.x + (area.width.saturating_sub(self.time_str.len() as u16)) / 2;
            let ty = area.y + 2;
            let ts = Style::default().fg(theme.accent).bg(theme.bg).add_modifier(Modifier::BOLD);
            for (j, ch) in self.time_str.chars().enumerate() {
                let cx = tx + j as u16;
                if cx < area.x + area.width && ty < area.y + area.height { buf.get_mut(cx, ty).set_char(ch).set_style(ts); }
            }
            let dx = area.x + (area.width.saturating_sub(self.date_str.len() as u16)) / 2;
            let dy = ty + 2;
            let ds = Style::default().fg(theme.fg).bg(theme.bg);
            if dy < area.y + area.height {
                for (j, ch) in self.date_str.chars().enumerate() {
                    let cx = dx + j as u16;
                    if cx < area.x + area.width { buf.get_mut(cx, dy).set_char(ch).set_style(ds); }
                }
            }
            for (i, line) in self.cal_lines.iter().enumerate() {
                let y = dy + 2 + i as u16;
                if y >= area.y + area.height - 1 { break; }
                for (j, ch) in line.chars().enumerate() {
                    let cx = area.x + 2 + j as u16;
                    if cx < area.x + area.width {
                        let s = if ch == '*' { Style::default().fg(theme.accent).bg(theme.bg).add_modifier(Modifier::BOLD) }
                        else { Style::default().fg(theme.fg).bg(theme.bg) };
                        buf.get_mut(cx, y).set_char(ch).set_style(s);
                    }
                }
            }
        } else {
            // Analog Mode
            let cx = area.x + area.width / 2;
            let cy = area.y + area.height / 2;
            let r = (area.width.min(area.height * 2) / 2).saturating_sub(2) as f64;
            
            // Draw face
            for a in 0..60 {
                let angle = a as f64 * std::f64::consts::PI * 2.0 / 60.0;
                let px = (cx as f64 + r * angle.sin()).round() as u16;
                let py = (cy as f64 - (r * angle.cos()) / 2.0).round() as u16; // terminal font aspect ratio
                if px >= area.x && px < area.x + area.width && py >= area.y && py < area.y + area.height {
                    if a % 5 == 0 {
                        buf.get_mut(px, py).set_char('•').set_style(Style::default().fg(theme.accent).bg(theme.bg));
                    } else {
                        buf.get_mut(px, py).set_char('·').set_style(Style::default().fg(Color::DarkGray).bg(theme.bg));
                    }
                }
            }

            // Draw Hands
            let draw_hand = |buf: &mut Buffer, angle: f64, length: f64, ch: char, color: Color| {
                for l in 0..=(length as usize) {
                    let px = (cx as f64 + (l as f64) * angle.sin()).round() as u16;
                    let py = (cy as f64 - ((l as f64) * angle.cos()) / 2.0).round() as u16;
                    if px >= area.x && px < area.x + area.width && py >= area.y && py < area.y + area.height {
                        buf.get_mut(px, py).set_char(ch).set_style(Style::default().fg(color).bg(theme.bg));
                    }
                }
            };

            let s_angle = self.second as f64 * std::f64::consts::PI * 2.0 / 60.0;
            let m_angle = (self.minute as f64 + self.second as f64 / 60.0) * std::f64::consts::PI * 2.0 / 60.0;
            let h_angle = (self.hour as f64 + self.minute as f64 / 60.0) * std::f64::consts::PI * 2.0 / 12.0;

            draw_hand(buf, h_angle, r * 0.5, '█', theme.fg);
            draw_hand(buf, m_angle, r * 0.8, '▓', theme.fg);
            draw_hand(buf, s_angle, r * 0.9, '│', Color::Red);
            
            buf.get_mut(cx, cy).set_char('O').set_style(Style::default().fg(theme.accent).bg(theme.bg).add_modifier(Modifier::BOLD));
        }
    }

    fn handle_key(&mut self, key: &KeyEvent) -> bool { 
        if key.code == KeyCode::Char('a') {
            self.mode = if self.mode == ClockMode::Digital { ClockMode::Analog } else { ClockMode::Digital };
            return true;
        }
        false 
    }

    fn update(&mut self) {
        self.tick = self.tick.wrapping_add(1);
        if self.tick % 5 == 0 { self.refresh(); }
    }
}
