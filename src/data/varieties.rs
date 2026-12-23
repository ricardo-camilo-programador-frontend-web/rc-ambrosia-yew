/// All 32 apple varieties from the series hub.
/// Source: click-on-the-malus-domestica-ide.netlify.app/apple-varieties
pub struct Variety {
    pub name: &'static str,
    pub emoji: &'static str,
    pub origin: &'static str,
    /// `None` until the variety's site is published.
    pub framework: Option<&'static str>,
}

pub const VARIETIES: &[Variety] = &[
    Variety {
        name: "Ambrosia",
        emoji: "🍎",
        origin: "Canada (BC)",
        framework: Some("Yew"),
    },
    Variety {
        name: "Baldwin",
        emoji: "🍎",
        origin: "USA (MA)",
        framework: None,
    },
    Variety {
        name: "Braeburn",
        emoji: "🍎",
        origin: "New Zealand",
        framework: None,
    },
    Variety {
        name: "Cameo",
        emoji: "🍎",
        origin: "USA (WA)",
        framework: None,
    },
    Variety {
        name: "Cortland",
        emoji: "🍎",
        origin: "USA (NY)",
        framework: None,
    },
    Variety {
        name: "Cox's Orange Pippin",
        emoji: "🍎",
        origin: "England",
        framework: None,
    },
    Variety {
        name: "Crabapple",
        emoji: "🍎",
        origin: "Wild",
        framework: None,
    },
    Variety {
        name: "Empire",
        emoji: "🍎",
        origin: "USA (NY)",
        framework: None,
    },
    Variety {
        name: "Envy",
        emoji: "🍎",
        origin: "New Zealand",
        framework: None,
    },
    Variety {
        name: "Fuji",
        emoji: "🍎",
        origin: "Japan",
        framework: None,
    },
    Variety {
        name: "Golden Delicious",
        emoji: "🍎",
        origin: "USA (WV)",
        framework: None,
    },
    Variety {
        name: "Granny Smith",
        emoji: "🍎",
        origin: "Australia",
        framework: None,
    },
    Variety {
        name: "Honeycrisp",
        emoji: "🍎",
        origin: "USA (MN)",
        framework: None,
    },
    Variety {
        name: "Idared",
        emoji: "🍎",
        origin: "USA (ID)",
        framework: None,
    },
    Variety {
        name: "Jazz",
        emoji: "🍎",
        origin: "New Zealand",
        framework: None,
    },
    Variety {
        name: "Jonagold",
        emoji: "🍎",
        origin: "USA (NY)",
        framework: None,
    },
    Variety {
        name: "Jonathan",
        emoji: "🍎",
        origin: "USA (NY)",
        framework: None,
    },
    Variety {
        name: "Macoun",
        emoji: "🍎",
        origin: "USA (NY)",
        framework: None,
    },
    Variety {
        name: "McIntosh",
        emoji: "🍎",
        origin: "Canada (ON)",
        framework: None,
    },
    Variety {
        name: "Mutsu",
        emoji: "🍎",
        origin: "Japan",
        framework: None,
    },
    Variety {
        name: "Northern Spy",
        emoji: "🍎",
        origin: "USA (CT)",
        framework: None,
    },
    Variety {
        name: "Opal",
        emoji: "🍎",
        origin: "Czech Republic",
        framework: None,
    },
    Variety {
        name: "Pacific Rose",
        emoji: "🍎",
        origin: "New Zealand",
        framework: None,
    },
    Variety {
        name: "Pink Lady",
        emoji: "🍎",
        origin: "Australia",
        framework: None,
    },
    Variety {
        name: "Red Delicious",
        emoji: "🍎",
        origin: "USA (IA)",
        framework: None,
    },
    Variety {
        name: "Rome",
        emoji: "🍎",
        origin: "USA (OH)",
        framework: None,
    },
    Variety {
        name: "Royal Gala",
        emoji: "🍎",
        origin: "New Zealand",
        framework: None,
    },
    Variety {
        name: "SnapDragon",
        emoji: "🍎",
        origin: "USA (NY)",
        framework: None,
    },
    Variety {
        name: "Sonya",
        emoji: "🍎",
        origin: "New Zealand",
        framework: None,
    },
    Variety {
        name: "SugarBee",
        emoji: "🍎",
        origin: "USA (MN)",
        framework: None,
    },
    Variety {
        name: "SweeTango",
        emoji: "🍎",
        origin: "USA (MN)",
        framework: None,
    },
    Variety {
        name: "Winter Banana",
        emoji: "🍎",
        origin: "USA (IN)",
        framework: None,
    },
];

pub const HUB_URL: &str = "https://click-on-the-malus-domestica-ide.netlify.app/apple-varieties";
pub const SOURCE_URL: &str =
    "https://github.com/ricardo-camilo-programador-frontend-web/rc-ambrosia-yew";
pub const LINKEDIN_URL: &str =
    "https://www.linkedin.com/in/ricardo-camilo-programador-frontend-web-developer";
pub const X_URL: &str = "https://x.com/Ricardo50993066";
