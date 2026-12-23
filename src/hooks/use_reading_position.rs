use gloo::events::EventListener;
use web_sys::{Document, Window};
use yew::prelude::*;

use crate::data::chapters::CHAPTERS;

/// A chapter counts as "being read" once its top crosses this share of the viewport.
const READING_LINE: f64 = 0.4;

#[derive(Clone, Copy, Default, PartialEq)]
pub struct ReadingPosition {
    pub percent: u8,
    pub chapter: Option<usize>,
}

/// Tracks how much of the page was read and which chapter is under the reading line.
/// Consumers re-render only when one of the two values changes.
/// `locale` triggers a new measurement, because translated text changes the page height.
#[hook]
pub fn use_reading_position(locale: &str) -> ReadingPosition {
    let position = use_state_eq(ReadingPosition::default);

    use_effect_with(locale.to_string(), {
        let position = position.setter();
        move |_| {
            let window = web_sys::window();
            let listeners = window.map(|window| {
                position.set(measure(&window));
                ["scroll", "resize"].map(|event| {
                    let (position, source) = (position.clone(), window.clone());
                    EventListener::new(&window, event, move |_| position.set(measure(&source)))
                })
            });
            move || drop(listeners)
        }
    });

    *position
}

fn measure(window: &Window) -> ReadingPosition {
    let Some(document) = window.document() else {
        return ReadingPosition::default();
    };
    let viewport = window
        .inner_height()
        .ok()
        .and_then(|height| height.as_f64())
        .unwrap_or_default();
    ReadingPosition {
        percent: read_percent(window, &document, viewport),
        chapter: current_chapter(&document, viewport * READING_LINE),
    }
}

fn read_percent(window: &Window, document: &Document, viewport: f64) -> u8 {
    let page = document
        .document_element()
        .map(|root| f64::from(root.scroll_height()))
        .unwrap_or_default();
    let scrollable = (page - viewport).max(1.0);
    let scrolled = window.scroll_y().unwrap_or_default();
    (scrolled / scrollable * 100.0).clamp(0.0, 100.0).round() as u8
}

fn current_chapter(document: &Document, reading_line: f64) -> Option<usize> {
    CHAPTERS.iter().rposition(|chapter| {
        document
            .get_element_by_id(chapter.id)
            .is_some_and(|section| section.get_bounding_client_rect().top() <= reading_line)
    })
}
