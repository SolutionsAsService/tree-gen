pub type Rgb = [u8; 3];

pub struct Palette {
    pub id: &'static str,
    pub label: &'static str,
    pub leaf: [Rgb; 4],
    pub trunk: [Rgb; 3],
    pub pale: [Rgb; 3],
    pub accent: Rgb,
    pub outline: Rgb,
    pub sky: [Rgb; 2],
    pub ground: Rgb,
    pub snowy: bool,
}

const fn h(v: u32) -> Rgb {
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

pub static PALETTES: [Palette; 8] = [
    Palette {
        id: "meadow",
        label: "Meadow",
        leaf: [h(0x1f4d2b), h(0x2f7a3a), h(0x54a845), h(0x9bd35a)],
        trunk: [h(0x3b2416), h(0x6b4423), h(0xa0703a)],
        pale: [h(0x8d8f86), h(0xc9c8bc), h(0xf1efe4)],
        accent: h(0xe9504c),
        outline: h(0x10190f),
        sky: [h(0x9fd7e8), h(0xe3f3e9)],
        ground: h(0x4d7a39),
        snowy: false,
    },
    Palette {
        id: "autumn",
        label: "Autumn",
        leaf: [h(0x6b2412), h(0xb3481a), h(0xe08a24), h(0xf4c542)],
        trunk: [h(0x2f1c12), h(0x5b3a22), h(0x8a5c36)],
        pale: [h(0x8a8378), h(0xcfc6b4), h(0xf3ead6)],
        accent: h(0x8f1d2c),
        outline: h(0x1c0f08),
        sky: [h(0xf2c48a), h(0xfbe9c8)],
        ground: h(0x7a5a2c),
        snowy: false,
    },
    Palette {
        id: "tropical",
        label: "Tropical",
        leaf: [h(0x0b4f4a), h(0x12806a), h(0x2fb36b), h(0xa6e86a)],
        trunk: [h(0x4a2e1b), h(0x7e5430), h(0xb98a4e)],
        pale: [h(0x9c9a86), h(0xd9d5b8), h(0xfaf5dc)],
        accent: h(0xff6f91),
        outline: h(0x0a2a26),
        sky: [h(0x7fe0e8), h(0xfff2c2)],
        ground: h(0xe6c987),
        snowy: false,
    },
    Palette {
        id: "frost",
        label: "Frost",
        leaf: [h(0x1c3b4a), h(0x2f6677), h(0x5a9aa8), h(0xbfe3e6)],
        trunk: [h(0x2b2430), h(0x4d4458), h(0x7b7289)],
        pale: [h(0x9aa6b8), h(0xd4dde8), h(0xffffff)],
        accent: h(0xffffff),
        outline: h(0x0e1a24),
        sky: [h(0xb8cde6), h(0xeef4fb)],
        ground: h(0xdfe9f2),
        snowy: true,
    },
    Palette {
        id: "dusk",
        label: "Dusk",
        leaf: [h(0x1d1b3f), h(0x38407a), h(0x6a72b8), h(0xa9a6f0)],
        trunk: [h(0x1b1228), h(0x3b2652), h(0x66448a)],
        pale: [h(0x6d6a9a), h(0xa9a6d0), h(0xe0def5)],
        accent: h(0xff9ad5),
        outline: h(0x0a0816),
        sky: [h(0x3b2a6b), h(0xf09a8e)],
        ground: h(0x2a1f4a),
        snowy: false,
    },
    Palette {
        id: "gameboy",
        label: "Handheld",
        leaf: [h(0x0f380f), h(0x306230), h(0x8bac0f), h(0x9bbc0f)],
        trunk: [h(0x0f380f), h(0x306230), h(0x8bac0f)],
        pale: [h(0x306230), h(0x8bac0f), h(0x9bbc0f)],
        accent: h(0x0f380f),
        outline: h(0x0f380f),
        sky: [h(0x9bbc0f), h(0x8bac0f)],
        ground: h(0x8bac0f),
        snowy: false,
    },
    Palette {
        id: "candy",
        label: "Blossom",
        leaf: [h(0x8e2a6b), h(0xd4478f), h(0xff7ab6), h(0xffc2dc)],
        trunk: [h(0x4a2a3a), h(0x7d4b5e), h(0xb27b8c)],
        pale: [h(0xa88a98), h(0xe2cfd8), h(0xfff1f6)],
        accent: h(0xfff59d),
        outline: h(0x2a1020),
        sky: [h(0xcfe9ff), h(0xfdf0ff)],
        ground: h(0xbfe6c8),
        snowy: false,
    },
    Palette {
        id: "noir",
        label: "Noir",
        leaf: [h(0x101010), h(0x3a3a3a), h(0x7a7a7a), h(0xc8c8c8)],
        trunk: [h(0x0a0a0a), h(0x2e2e2e), h(0x666666)],
        pale: [h(0x555555), h(0xaaaaaa), h(0xf0f0f0)],
        accent: h(0xffffff),
        outline: h(0x000000),
        sky: [h(0x444444), h(0xbbbbbb)],
        ground: h(0x222222),
        snowy: false,
    },
];

pub fn palette(id: &str) -> &'static Palette {
    PALETTES.iter().find(|p| p.id == id).unwrap_or(&PALETTES[0])
}

// Slot numbers a canvas stores. 0 is empty.
pub const OUTLINE: u8 = 1;
pub const TRUNK: u8 = 2; // 2 dark, 3 mid, 4 light
pub const LEAF: u8 = 5; // 5 darkest .. 8 lightest
pub const ACCENT: u8 = 9;
pub const PALE: u8 = 10; // 10 dark, 11 mid, 12 light
pub const SHADOW: u8 = 13;
pub const SLOTS: usize = 14;

impl Palette {
    /// RGBA for a slot. The shadow is the outline colour at partial opacity.
    pub fn rgba(&self, slot: u8) -> [u8; 4] {
        let (c, a) = match slot {
            OUTLINE => (self.outline, 255),
            2..=4 => (self.trunk[(slot - TRUNK) as usize], 255),
            5..=8 => (self.leaf[(slot - LEAF) as usize], 255),
            ACCENT => (self.accent, 255),
            10..=12 => (self.pale[(slot - PALE) as usize], 255),
            SHADOW => (self.outline, 80),
            _ => ([0, 0, 0], 0),
        };
        [c[0], c[1], c[2], a]
    }

    pub fn hex(&self, slot: u8) -> String {
        let [r, g, b, _] = self.rgba(slot);
        format!("#{r:02x}{g:02x}{b:02x}")
    }
}
