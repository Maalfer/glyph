//! Terminal color model and the built-in theme presets.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

pub const DEFAULT_FG: Color = Color::rgb(0xd8, 0xde, 0xe9);
pub const DEFAULT_BG: Color = Color::rgb(0x14, 0x16, 0x1b);
#[derive(Clone, Debug)]
pub struct Theme {
    pub name: String,
    pub fg: Color,
    pub bg: Color,
    pub panel: Color,
    pub accent: Color,
    pub cursor: Color,
    pub selection: Color,
}

impl Theme {
    pub fn nord() -> Self {
        Self {
            name: "Nord".into(),
            fg: Color::rgb(0xd8, 0xde, 0xe9),
            bg: Color::rgb(0x2e, 0x34, 0x40),
            panel: Color::rgb(0x3b, 0x42, 0x52),
            accent: Color::rgb(0x88, 0xc0, 0xd0),
            cursor: Color::rgb(0xbf, 0x6b, 0x8a), // nord11
            selection: Color::rgb(0x43, 0x4c, 0x5e),
        }
    }

    pub fn dark() -> Self {
        Self {
            name: "Oscuro".into(),
            fg: Color::rgb(0xe6, 0xe8, 0xeb),
            bg: Color::rgb(0x0b, 0x0d, 0x12),
            panel: Color::rgb(0x12, 0x14, 0x1c),
            accent: Color::rgb(0x7c, 0x6d, 0xff),
            cursor: Color::rgb(0x7c, 0x6d, 0xff),
            selection: Color::rgb(0x2d, 0x2f, 0x3a),
        }
    }
    pub fn dracula() -> Self {
        Self {
            name: "Dracula".into(),
            fg: Color::rgb(0xf8, 0xf8, 0xf2),
            bg: Color::rgb(0x28, 0x2a, 0x36),
            panel: Color::rgb(0x21, 0x22, 0x2c),
            accent: Color::rgb(0xbd, 0x93, 0xf9),
            cursor: Color::rgb(0xff, 0x79, 0xc6),
            selection: Color::rgb(0x44, 0x47, 0x5a),
        }
    }
    pub fn monokai() -> Self {
        Self {
            name: "Monokai".into(),
            fg: Color::rgb(0xf8, 0xf8, 0xf2),
            bg: Color::rgb(0x1e, 0x1e, 0x1a),
            panel: Color::rgb(0x2a, 0x2a, 0x24),
            accent: Color::rgb(0xa6, 0xe2, 0x2e),
            cursor: Color::rgb(0xf9, 0x26, 0x72),
            selection: Color::rgb(0x49, 0x48, 0x3e),
        }
    }
    pub fn solarized_dark() -> Self {
        Self {
            name: "Solarized Dark".into(),
            fg: Color::rgb(0x93, 0xa1, 0xa1),
            bg: Color::rgb(0x00, 0x2b, 0x36),
            panel: Color::rgb(0x07, 0x36, 0x42),
            accent: Color::rgb(0x26, 0x8b, 0xd2), // blue
            cursor: Color::rgb(0xb5, 0x89, 0x00), // yellow
            selection: Color::rgb(0x27, 0x46, 0x52),
        }
    }
    pub fn light() -> Self {
        Self {
            name: "Claro".into(),
            fg: Color::rgb(0x2e, 0x34, 0x40),
            bg: Color::rgb(0xf5, 0xf7, 0xfa),
            panel: Color::rgb(0xe8, 0xec, 0xf1),
            accent: Color::rgb(0x5e, 0x81, 0xac),
            cursor: Color::rgb(0x5e, 0x81, 0xac),
            selection: Color::rgb(0xd8, 0xde, 0xe9),
        }
    }
    pub fn tokyo_night() -> Self {
        Self {
            name: "Tokyo Night".into(),
            fg: Color::rgb(0xa9, 0xb1, 0xd6),
            bg: Color::rgb(0x1a, 0x1b, 0x26),
            panel: Color::rgb(0x16, 0x17, 0x22),
            accent: Color::rgb(0x7a, 0xa2, 0xf7),
            cursor: Color::rgb(0xc0, 0xca, 0xf5),
            selection: Color::rgb(0x33, 0x42, 0x5c),
        }
    }
    pub fn catppuccin() -> Self {
        Self {
            name: "Catppuccin Mocha".into(),
            fg: Color::rgb(0xcd, 0xd6, 0xf4),
            bg: Color::rgb(0x1e, 0x1e, 0x2e),
            panel: Color::rgb(0x18, 0x18, 0x25),
            accent: Color::rgb(0xcb, 0xa6, 0xf7), // mauve
            cursor: Color::rgb(0xf5, 0xe0, 0xdc), // rosewater
            selection: Color::rgb(0x45, 0x47, 0x5a),
        }
    }
    pub fn gruvbox() -> Self {
        Self {
            name: "Gruvbox Dark".into(),
            fg: Color::rgb(0xeb, 0xdb, 0xb2),
            bg: Color::rgb(0x28, 0x28, 0x28),
            panel: Color::rgb(0x1d, 0x20, 0x21),
            accent: Color::rgb(0xfe, 0x80, 0x19), // orange
            cursor: Color::rgb(0xfb, 0xf1, 0xc7),
            selection: Color::rgb(0x4a, 0x45, 0x37),
        }
    }
    pub fn one_dark() -> Self {
        Self {
            name: "One Dark".into(),
            fg: Color::rgb(0xab, 0xb2, 0xbf),
            bg: Color::rgb(0x28, 0x2c, 0x34),
            panel: Color::rgb(0x21, 0x25, 0x2d),
            accent: Color::rgb(0x61, 0xaf, 0xef),
            cursor: Color::rgb(0x5c, 0x63, 0x70),
            selection: Color::rgb(0x3e, 0x44, 0x51),
        }
    }
    pub fn rose_pine() -> Self {
        Self {
            name: "Rosé Pine".into(),
            fg: Color::rgb(0xe0, 0xde, 0xf4),
            bg: Color::rgb(0x19, 0x17, 0x24),
            panel: Color::rgb(0x1f, 0x1d, 0x2e),
            accent: Color::rgb(0xeb, 0x6f, 0x92), // rose
            cursor: Color::rgb(0xc4, 0xa7, 0xe7), // iris
            selection: Color::rgb(0x40, 0x3d, 0x52),
        }
    }
    pub fn everforest() -> Self {
        Self {
            name: "Everforest".into(),
            fg: Color::rgb(0xd3, 0xc6, 0xaa),
            bg: Color::rgb(0x2d, 0x35, 0x3b),
            panel: Color::rgb(0x27, 0x2e, 0x33),
            accent: Color::rgb(0xa7, 0xc0, 0x80), // green
            cursor: Color::rgb(0xe6, 0x82, 0x82),
            selection: Color::rgb(0x4a, 0x55, 0x51),
        }
    }
    pub fn kanagawa() -> Self {
        Self {
            name: "Kanagawa".into(),
            fg: Color::rgb(0xdc, 0xd7, 0xba),
            bg: Color::rgb(0x1f, 0x22, 0x33),
            panel: Color::rgb(0x16, 0x16, 0x1e),
            accent: Color::rgb(0x7e, 0x9c, 0xd8), // crystalBlue
            cursor: Color::rgb(0xc8, 0xc0, 0x93),
            selection: Color::rgb(0x2d, 0x4f, 0x67),
        }
    }
    pub fn cyberpunk() -> Self {
        Self {
            name: "Cyberpunk".into(),
            fg: Color::rgb(0xe0, 0xe6, 0xed),
            bg: Color::rgb(0x0d, 0x0d, 0x1f),
            panel: Color::rgb(0x14, 0x14, 0x2e),
            accent: Color::rgb(0xf7, 0x25, 0x85), // hot pink
            cursor: Color::rgb(0x05, 0xff, 0xa1), // neon green
            selection: Color::rgb(0x2a, 0x21, 0x5c),
        }
    }
    pub fn solarized_light() -> Self {
        Self {
            name: "Solarized Light".into(),
            fg: Color::rgb(0x65, 0x7b, 0x83),
            bg: Color::rgb(0xfd, 0xf6, 0xe3),
            panel: Color::rgb(0xee, 0xe8, 0xd5),
            accent: Color::rgb(0x26, 0x8b, 0xd2),
            cursor: Color::rgb(0xcb, 0x4b, 0x16),
            selection: Color::rgb(0xd5, 0xd8, 0xaf),
        }
    }
    pub fn presets() -> Vec<Self> {
        vec![
            Self::dark(),
            Self::tokyo_night(),
            Self::catppuccin(),
            Self::dracula(),
            Self::gruvbox(),
            Self::one_dark(),
            Self::rose_pine(),
            Self::everforest(),
            Self::kanagawa(),
            Self::nord(),
            Self::monokai(),
            Self::cyberpunk(),
            Self::solarized_dark(),
            Self::light(),
            Self::solarized_light(),
        ]
    }
}

pub(super) fn ansi_color(idx: u8) -> Color {
    match idx {
        0 => Color::rgb(0x3b, 0x42, 0x52),  // black
        1 => Color::rgb(0xbf, 0x61, 0x6a),  // red
        2 => Color::rgb(0xa3, 0xbe, 0x8c),  // green
        3 => Color::rgb(0xeb, 0xcb, 0x8b),  // yellow
        4 => Color::rgb(0x81, 0xa1, 0xc1),  // blue
        5 => Color::rgb(0xb4, 0x8e, 0xad),  // magenta
        6 => Color::rgb(0x88, 0xc0, 0xd0),  // cyan
        7 => Color::rgb(0xe5, 0xe9, 0xf0),  // white
        8 => Color::rgb(0x4c, 0x56, 0x6a),  // bright black
        9 => Color::rgb(0xbf, 0x61, 0x6a),  // bright red
        10 => Color::rgb(0xa3, 0xbe, 0x8c), // bright green
        11 => Color::rgb(0xeb, 0xcb, 0x8b), // bright yellow
        12 => Color::rgb(0x81, 0xa1, 0xc1), // bright blue
        13 => Color::rgb(0xb4, 0x8e, 0xad), // bright magenta
        14 => Color::rgb(0x8f, 0xbc, 0xbb), // bright cyan
        15 => Color::rgb(0xec, 0xef, 0xf4), // bright white
        // 256 color
        16..=231 => {
            let i = idx - 16;
            let r = (i / 36) % 6;
            let g = (i / 6) % 6;
            let b = i % 6;
            let to = |v: u8| if v == 0 { 0 } else { 55 + 40 * v };
            Color::rgb(to(r), to(g), to(b))
        }
        232..=255 => {
            let v = 8 + 10 * (idx - 232);
            Color::rgb(v, v, v)
        }
    }
}
