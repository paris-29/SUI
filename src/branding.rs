use ratatui::style::Color;

/// Detected OS information
pub struct OsInfo {
    pub distro_name: String,
    pub distro_id: String,
    pub version: String,
    pub kernel: String,
    pub hostname: String,
    pub arch: String,
}

impl OsInfo {
    pub fn detect() -> Self {
        let (distro_name, distro_id, version) = read_os_release();
        let kernel = std::fs::read_to_string("/proc/sys/kernel/osrelease")
            .unwrap_or_else(|_| "unknown".into())
            .trim()
            .to_string();
        let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname")
            .unwrap_or_else(|_| "unknown".into())
            .trim()
            .to_string();
        let arch = std::env::consts::ARCH.to_string();

        Self {
            distro_name,
            distro_id,
            version,
            kernel,
            hostname,
            arch,
        }
    }
}

fn read_os_release() -> (String, String, String) {
    let content = std::fs::read_to_string("/etc/os-release")
        .or_else(|_| std::fs::read_to_string("/usr/lib/os-release"))
        .unwrap_or_default();
    let mut name = "Linux".to_string();
    let mut id = "linux".to_string();
    let mut version = String::new();
    for line in content.lines() {
        if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
            name = val.trim_matches('"').to_string();
        } else if let Some(val) = line.strip_prefix("ID=") {
            id = val.trim_matches('"').to_string();
        } else if let Some(val) = line.strip_prefix("VERSION_ID=") {
            version = val.trim_matches('"').to_string();
        }
    }
    (name, id, version)
}

// ─── Distro Identification ─────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum Distro {
    Arch,
    Manjaro,
    EndeavourOS,
    Ubuntu,
    Debian,
    Fedora,
    NixOS,
    Void,
    Gentoo,
    OpenSuse,
    Alpine,
    Kali,
    PopOs,
    CentOS,
    Generic,
}

impl Distro {
    pub fn from_id(id: &str) -> Self {
        match id.to_lowercase().as_str() {
            "arch" | "archlinux" => Distro::Arch,
            "manjaro" => Distro::Manjaro,
            "endeavouros" => Distro::EndeavourOS,
            "ubuntu" => Distro::Ubuntu,
            "debian" => Distro::Debian,
            "fedora" => Distro::Fedora,
            "nixos" => Distro::NixOS,
            "void" => Distro::Void,
            "gentoo" => Distro::Gentoo,
            "opensuse" | "opensuse-leap" | "opensuse-tumbleweed" => Distro::OpenSuse,
            "alpine" => Distro::Alpine,
            "kali" => Distro::Kali,
            "pop" | "pop_os" => Distro::PopOs,
            "centos" | "rhel" | "rocky" | "almalinux" => Distro::CentOS,
            _ => Distro::Generic,
        }
    }

    /// Small 1-2 char icon for panel launcher button
    pub fn panel_icon(&self) -> &'static str {
        match self {
            Distro::Arch | Distro::EndeavourOS => "Λ",
            Distro::Manjaro => "M",
            Distro::Ubuntu => "⊙",
            Distro::Debian => "@",
            Distro::Fedora => "f",
            Distro::NixOS => "λ",
            Distro::Void => "V",
            Distro::Gentoo => "G",
            Distro::OpenSuse => "S",
            Distro::Alpine => "A",
            Distro::Kali => "K",
            Distro::PopOs => "P",
            Distro::CentOS => "C",
            Distro::Generic => "◆",
        }
    }

    /// Accent color for the distro
    pub fn brand_color(&self) -> Color {
        match self {
            Distro::Arch => Color::Rgb(23, 147, 209),    // Arch blue
            Distro::Manjaro => Color::Rgb(52, 190, 91),   // Manjaro green
            Distro::EndeavourOS => Color::Rgb(127, 63, 191), // Purple
            Distro::Ubuntu => Color::Rgb(233, 84, 32),    // Ubuntu orange
            Distro::Debian => Color::Rgb(215, 7, 81),     // Debian red
            Distro::Fedora => Color::Rgb(60, 110, 180),   // Fedora blue
            Distro::NixOS => Color::Rgb(126, 186, 228),   // Nix light blue
            Distro::Void => Color::Rgb(72, 130, 67),      // Void green
            Distro::Gentoo => Color::Rgb(180, 152, 210),  // Gentoo lavender
            Distro::OpenSuse => Color::Rgb(115, 186, 37), // openSUSE green
            Distro::Alpine => Color::Rgb(13, 72, 148),    // Alpine blue
            Distro::Kali => Color::Rgb(48, 104, 166),     // Kali blue
            Distro::PopOs => Color::Rgb(72, 185, 199),    // Pop teal
            Distro::CentOS => Color::Rgb(146, 63, 136),   // CentOS purple
            Distro::Generic => Color::Rgb(100, 150, 200),
        }
    }

    /// Dimmed brand color for backgrounds (50% brightness)
    pub fn brand_color_dim(&self) -> Color {
        match self {
            Distro::Arch => Color::Rgb(11, 73, 104),
            Distro::Manjaro => Color::Rgb(26, 95, 45),
            Distro::EndeavourOS => Color::Rgb(63, 31, 95),
            Distro::Ubuntu => Color::Rgb(116, 42, 16),
            Distro::Debian => Color::Rgb(107, 3, 40),
            Distro::Fedora => Color::Rgb(30, 55, 90),
            Distro::NixOS => Color::Rgb(63, 93, 114),
            Distro::Void => Color::Rgb(36, 65, 33),
            Distro::Gentoo => Color::Rgb(90, 76, 105),
            Distro::OpenSuse => Color::Rgb(57, 93, 18),
            Distro::Alpine => Color::Rgb(6, 36, 74),
            Distro::Kali => Color::Rgb(24, 52, 83),
            Distro::PopOs => Color::Rgb(36, 92, 99),
            Distro::CentOS => Color::Rgb(73, 31, 68),
            Distro::Generic => Color::Rgb(50, 75, 100),
        }
    }

    /// Small ASCII art for the launcher header (5-7 lines)
    pub fn small_logo(&self) -> &'static [&'static str] {
        match self {
            Distro::Arch | Distro::EndeavourOS => &[
                "      /\\      ",
                "     /  \\     ",
                "    /\\   \\    ",
                "   /  .. \\   ",
                "  /  (  ) \\  ",
                " / ,.    ,.\\ ",
                "/_-'    '-_\\",
            ],
            Distro::Manjaro => &[
                " ██████████████ ",
                " ██████  ██████ ",
                " ██████  ██████ ",
                " ██████  ██████ ",
                " ██████  ██████ ",
                " ████    ██████ ",
                " ████    ██████ ",
            ],
            Distro::Ubuntu => &[
                "          _ ",
                "      ---(_)",
                "  _/  ---  \\",
                " (_) |   |  ",
                "  \\  --- _/ ",
                "      ---(_)",
                "          _ ",
            ],
            Distro::Debian => &[
                "    _____  ",
                "   /  __ \\ ",
                "  |  /    |",
                "  |  \\___- ",
                "  -_       ",
                "    --_    ",
            ],
            Distro::Fedora => &[
                "        ,'''''. ",
                "       |   ,.  |",
                "       |  |  '_'",
                "  ,....|  |..   ",
                " /    ,'''''.  |",
                "|  | |  |  | | ",
                " \\  | '..'  | |",
                "  '.googl''''  ",
            ],
            Distro::NixOS => &[
                "  \\\\  \\\\ //  ",
                " ==\\\\__\\\\/ // ",
                "   //   \\\\//  ",
                "==//     //== ",
                " //\\\\___//    ",
                "// /\\\\  \\\\==  ",
                "  // \\\\  \\\\   ",
            ],
            Distro::Void => &[
                "    _______    ",
                " _ \\______ -  ",
                "| \\  ___  \\ | ",
                "| | /   \\ | | ",
                "| | \\___/ | | ",
                "| \\______ \\_| ",
                " -_______\\   ",
            ],
            Distro::Gentoo => &[
                " .------.   ",
                "(  ____ '\\  ",
                " \\ (    \\/  ",
                "  \\ \\       ",
                "   \\ \\      ",
                "    \\ (___  ",
                "     (_____)",
            ],
            Distro::Alpine => &[
                "    /\\ /\\    ",
                "   /  \\  \\   ",
                "  / /\\ \\  \\  ",
                " / /  \\ \\  \\ ",
                "/ /    \\ \\  \\",
                "------------ ",
            ],
            Distro::Kali => &[
                " ,.....   ",
                " |....'/  ",
                " |..../   ",
                " |.../    ",
                " |../  -- ",
                " |./  --  ",
                " '/       ",
            ],
            Distro::PopOs => &[
                " _______ ",
                "|  ___  |",
                "| |   | |",
                "| |___| |",
                "|   ____/",
                "|  |     ",
                "|__|     ",
            ],
            Distro::OpenSuse => &[
                "  _______  ",
                " /       \\ ",
                "|  O   O  |",
                "|    ^    |",
                "|  \\___/  |",
                " \\_______/ ",
            ],
            Distro::CentOS => &[
                " ____    ",
                "/    \\   ",
                "|  C  |  ",
                "|     |  ",
                "\\____/   ",
            ],
            Distro::Generic => &[
                "    .--.    ",
                "   |o_o |   ",
                "   |:_/ |   ",
                "  //   \\ \\  ",
                " (|     | ) ",
                "/'\\_   _/`\\ ",
                "\\___)=(___/ ",
            ],
        }
    }

    /// Large ASCII art for the desktop background (8-15 lines)
    pub fn large_logo(&self) -> &'static [&'static str] {
        match self {
            Distro::Arch | Distro::EndeavourOS => &[
                "                   -`                  ",
                "                  .o+`                 ",
                "                 `ooo/                 ",
                "                `+oooo:                ",
                "               `+oooooo:               ",
                "               -+oooooo+:              ",
                "             `/:-:++oooo+:             ",
                "            `/++++/+++++++:            ",
                "           `/++++++++++++++:           ",
                "          `/+++ooooooooooooo/`         ",
                "         ./ooosssso++osssssso+`        ",
                "        .oossssso-````/ossssss+`       ",
                "       -osssssso.      :ssssssso.      ",
                "      :osssssss/        osssso+++.     ",
                "     /ossssssss/        +ssssooo/-     ",
                "   `/ossssso+/:-        -:/+osssso+-   ",
                "  `+sso+:-`                 `.-/+oso:  ",
                " `++:.                           `-/+/ ",
                " .`                                 `/ ",
            ],
            Distro::Ubuntu => &[
                "              .-/+oossssoo+/-.            ",
                "          `:+ssssssssssssssssss+:`        ",
                "        -+ssssssssssssssssssyyssss+-      ",
                "      .ossssssssssssssssss  dMMMNy sso.   ",
                "     /sssssssssss hdmmNNmmyNMMMMh  ssss/  ",
                "    +sssssssss hm yd MMMMMMMMMMMNd yssss+ ",
                "   /ssssssss  hNMMM  yNMMMMMMMMMmm hssss/ ",
                "  .ssssssssd MMMNh   sNMMMMMMMMMmm  yssss.",
                "  +sss  hhhyNMMNy   +NMMMMMMMMMmmm  dssss+",
                "  oss  yNMMMNyMMh   sMMMMMMMMMMMMMyysssso ",
                "  oss  yNMMMNyMMh   sMMMMMMMMMMMMMyysssso ",
                "  +sss  hhhyNMMNy   +NMMMMMMMMMmmm  dssss+",
                "  .ssssssssd MMMNh   sNMMMMMMMMMmm  yssss.",
                "   /ssssssss  hNMMM  yNMMMMMMMMMmm hssss/ ",
                "    +sssssssss hm yd MMMMMMMMMMMNd yssss+ ",
                "     /sssssssssss hdmmNNmmyNMMMMh  ssss/  ",
                "      .ossssssssssssssssss  dMMMNy sso.   ",
                "        -+ssssssssssssssssssyyssss+-      ",
                "          `:+ssssssssssssssssss+:`        ",
                "              .-/+oossssoo+/-.            ",
            ],
            Distro::Manjaro => &[
                " ██████████████████  ████████ ",
                " ██████████████████  ████████ ",
                " ██████████████████  ████████ ",
                " ██████████████████  ████████ ",
                " ████████            ████████ ",
                " ████████  ████████  ████████ ",
                " ████████  ████████  ████████ ",
                " ████████  ████████  ████████ ",
                " ████████  ████████  ████████ ",
                " ████████  ████████  ████████ ",
                " ████████  ████████  ████████ ",
                " ████████  ████████  ████████ ",
            ],
            _ => &[
                "         a]8888888a             ",
                "       ,d\"\"    `\"\"8b,           ",
                "      d8'        `8b            ",
                "     d8'          `8b           ",
                "     88            88           ",
                "     88,    _____  88           ",
                "     Y8b,  d8888b 88            ",
                "      \"Y8b,d88888 88            ",
                "        \"Y888888\" 88            ",
                "            \"\"\"   88            ",
                "                  88            ",
                "                  88            ",
                "       Y8a     a8P              ",
                "        \"Y88888P\"               ",
            ],
        }
    }
}

// ─── Boot Splash ───────────────────────────────────────────────

pub const SUI_LOGO: [&str; 6] = [
    "  ███████╗██╗   ██╗██╗",
    "  ██╔════╝██║   ██║██║",
    "  ███████╗██║   ██║██║",
    "  ╚════██║██║   ██║██║",
    "  ███████║╚██████╔╝███████╗",
    "  ╚══════╝ ╚═════╝ ╚══════╝",
];
