/// One chapter per seed chamber: an apple cut across the middle shows a five-pointed star.
pub struct Chapter {
    pub id: &'static str,
    pub label_key: &'static str,
}

impl Chapter {
    pub fn href(&self) -> String {
        format!("#{}", self.id)
    }
}

pub const CHAPTERS: [Chapter; 5] = [
    Chapter {
        id: "origin",
        label_key: "nav.origin",
    },
    Chapter {
        id: "characteristics",
        label_key: "nav.characteristics",
    },
    Chapter {
        id: "mythology",
        label_key: "nav.mythology",
    },
    Chapter {
        id: "regions",
        label_key: "regions.title",
    },
    Chapter {
        id: "series",
        label_key: "nav.series",
    },
];
