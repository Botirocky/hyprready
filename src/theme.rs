pub struct Theme {
    pub name: &'static str,
    pub colors: [(&'static str, &'static str); 12],
}

pub const THEMES: [Theme; 4] = [
    Theme {
        name: "catppuccin",
        colors: [
            ("bg", "1e1e2e"),
            ("surface", "313244"),
            ("fg", "cdd6f4"),
            ("muted", "7f849c"),
            ("accent", "cba6f7"),
            ("accent2", "89b4fa"),
            ("red", "f38ba8"),
            ("green", "a6e3a1"),
            ("yellow", "f9e2af"),
            ("blue", "89b4fa"),
            ("magenta", "f5c2e7"),
            ("cyan", "94e2d5"),
        ],
    },
    Theme {
        name: "tokyonight",
        colors: [
            ("bg", "1a1b26"),
            ("surface", "292e42"),
            ("fg", "c0caf5"),
            ("muted", "737aa2"),
            ("accent", "7aa2f7"),
            ("accent2", "bb9af7"),
            ("red", "f7768e"),
            ("green", "9ece6a"),
            ("yellow", "e0af68"),
            ("blue", "7aa2f7"),
            ("magenta", "bb9af7"),
            ("cyan", "7dcfff"),
        ],
    },
    Theme {
        name: "nord",
        colors: [
            ("bg", "2e3440"),
            ("surface", "3b4252"),
            ("fg", "eceff4"),
            ("muted", "8a94a8"),
            ("accent", "88c0d0"),
            ("accent2", "81a1c1"),
            ("red", "bf616a"),
            ("green", "a3be8c"),
            ("yellow", "ebcb8b"),
            ("blue", "81a1c1"),
            ("magenta", "b48ead"),
            ("cyan", "88c0d0"),
        ],
    },
    Theme {
        name: "gruvbox",
        colors: [
            ("bg", "282828"),
            ("surface", "3c3836"),
            ("fg", "ebdbb2"),
            ("muted", "a89984"),
            ("accent", "fabd2f"),
            ("accent2", "fe8019"),
            ("red", "fb4934"),
            ("green", "b8bb26"),
            ("yellow", "fabd2f"),
            ("blue", "83a598"),
            ("magenta", "d3869b"),
            ("cyan", "8ec07c"),
        ],
    },
];

pub const NAMES: [&str; 4] = [
    THEMES[0].name,
    THEMES[1].name,
    THEMES[2].name,
    THEMES[3].name,
];

pub fn find(name: &str) -> &'static Theme {
    THEMES.iter().find(|t| t.name == name).unwrap_or(&THEMES[0])
}

impl Theme {
    pub fn rgb(&self, key: &str) -> [u8; 3] {
        let hex = self
            .colors
            .iter()
            .find(|(k, _)| *k == key)
            .expect("known color key")
            .1;
        let n = u32::from_str_radix(hex, 16).expect("valid hex color");
        [(n >> 16) as u8, (n >> 8) as u8, n as u8]
    }
}
