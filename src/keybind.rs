pub struct Keybind {
    pub action: &'static str,
    pub keys: &'static str,
    pub category: &'static str,
}

pub fn default_keybinds() -> Vec<Keybind> {
    vec![
        Keybind { action: "Quit SUI", keys: "Ctrl+Alt+Q", category: "Global" },
        Keybind { action: "Copy (in applets)", keys: "Ctrl+C", category: "Global" },
        Keybind { action: "Cycle focus", keys: "Tab", category: "Desktop" },
        Keybind { action: "Close menu", keys: "Escape", category: "Desktop" },
        Keybind { action: "Move cursor", keys: "Arrow Keys", category: "Desktop" },
        Keybind { action: "Click", keys: "Enter / Space", category: "Desktop" },
        Keybind { action: "Right-click", keys: "Mouse Right", category: "Desktop" },
        Keybind { action: "Drag window", keys: "Mouse Drag (titlebar)", category: "Windows" },
        Keybind { action: "Resize window", keys: "Mouse Drag (corner)", category: "Windows" },
        Keybind { action: "Close window", keys: "Click [X]", category: "Windows" },
        Keybind { action: "Minimize window", keys: "Click [─]", category: "Windows" },
        Keybind { action: "Maximize window", keys: "Click [□]", category: "Windows" },
        Keybind { action: "Open launcher", keys: "Click ≡", category: "Launcher" },
        Keybind { action: "Navigate menu", keys: "Arrow Keys", category: "Launcher" },
        Keybind { action: "Select menu item", keys: "Enter", category: "Launcher" },
        Keybind { action: "Filter apps", keys: "Type to search", category: "Launcher" },
        Keybind { action: "Navigate files", keys: "Up / Down", category: "File Manager" },
        Keybind { action: "Open directory", keys: "Enter", category: "File Manager" },
    ]
}

pub fn keybinds_by_category(binds: &[Keybind]) -> Vec<(&'static str, Vec<&Keybind>)> {
    let mut categories: Vec<&'static str> = Vec::new();
    let mut grouped: Vec<(&'static str, Vec<&Keybind>)> = Vec::new();

    for bind in binds {
        if !categories.contains(&bind.category) {
            categories.push(bind.category);
            grouped.push((bind.category, Vec::new()));
        }
    }

    for bind in binds {
        if let Some(group) = grouped.iter_mut().find(|(cat, _)| *cat == bind.category) {
            group.1.push(bind);
        }
    }

    grouped
}
