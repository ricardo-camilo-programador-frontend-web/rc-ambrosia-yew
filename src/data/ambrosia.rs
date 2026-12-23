//! Language-independent facts about the Ambrosia apple.
//! Every sentence lives in `src/i18n/locales`; this module only lists the keys.
//! Sources: Wikipedia, OrangePippin, OrganicAmbrosiaApple.ca

pub const PARENTAGE_FATHER: &str = "Starking Delicious";
pub const PARENTAGE_MOTHER: &str = "Golden Delicious";
pub const POLLINATORS: &[&str] = &["Cortland", "Fuji", "Granny Smith"];

/// Prefixes of `{key}_year`, `{key}_title` and `{key}_desc`, oldest first.
pub const TIMELINE: [&str; 7] = [
    "timeline.1980s",
    "timeline.1990s",
    "timeline.2000s",
    "timeline.2015",
    "timeline.2017",
    "timeline.2021",
    "timeline.2024",
];

/// Prefixes of `{key}` and `{key}_desc`.
pub const TRAITS: [&str; 6] = [
    "characteristics.appearance",
    "characteristics.size",
    "characteristics.taste",
    "characteristics.texture",
    "characteristics.browning",
    "characteristics.ethylene",
];

/// Prefixes of `{key}_title` and `{key}_desc`.
pub const CULINARY_USES: [&str; 5] = [
    "culinary.fresh",
    "culinary.salads",
    "culinary.baking",
    "culinary.cider",
    "culinary.cheese",
];

/// Prefixes of `{key}` and `{key}_desc`.
pub const CLUB_FACTS: [&str; 3] = ["gold.club", "gold.patent", "gold.market"];

pub struct Region {
    pub label_key: &'static str,
    pub longitude: f64,
    pub latitude: f64,
    /// Where the numbered marker sits relative to the place, in map units.
    pub marker_offset: (f64, f64),
}

/// The first region is the birthplace.
pub const REGIONS: [Region; 9] = [
    region("regions.british_columbia", -119.8, 49.2, (-28.0, -34.0)),
    region("regions.ontario", -81.5, 42.9, (-14.0, -44.0)),
    region("regions.nova_scotia", -64.5, 45.0, (34.0, -26.0)),
    region("regions.washington", -120.3, 47.4, (-30.0, 34.0)),
    region("regions.new_york", -76.5, 42.8, (22.0, 40.0)),
    region("regions.chile", -71.0, -35.0, (-42.0, 0.0)),
    region("regions.new_zealand", 175.0, -39.6, (-40.0, -26.0)),
    region("regions.netherlands", 5.5, 52.0, (-34.0, -30.0)),
    region("regions.italy", 11.3, 46.5, (34.0, 30.0)),
];

const fn region(
    label_key: &'static str,
    longitude: f64,
    latitude: f64,
    marker_offset: (f64, f64),
) -> Region {
    Region {
        label_key,
        longitude,
        latitude,
        marker_offset,
    }
}
