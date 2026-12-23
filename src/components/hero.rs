use rust_i18n::t;
use std::f64::consts::TAU;
use web_sys::Storage;
use yew::prelude::*;

use crate::components::apple::{AppleCut, AppleLid};
use crate::data::chapters::CHAPTERS;
use crate::i18n::use_i18n;

const CUT_STORAGE_KEY: &str = "ambrosia-cut";
/// Distance from the core to the chapter names, as a share of the drawing's width.
const LABEL_DISTANCE: f64 = 33.5;

fn session_storage() -> Option<Storage> {
    web_sys::window()?.session_storage().ok().flatten()
}

fn was_cut() -> bool {
    session_storage()
        .and_then(|storage| storage.get_item(CUT_STORAGE_KEY).ok().flatten())
        .is_some()
}

fn remember_cut(is_cut: bool) {
    let Some(storage) = session_storage() else {
        return;
    };
    let _ = if is_cut {
        storage.set_item(CUT_STORAGE_KEY, "1")
    } else {
        storage.remove_item(CUT_STORAGE_KEY)
    };
}

fn label_position(index: usize) -> String {
    let angle = (index as f64 / CHAPTERS.len() as f64 - 0.25) * TAU;
    format!(
        "left:{:.2}%;top:{:.2}%",
        50.0 + LABEL_DISTANCE * angle.cos(),
        50.0 + LABEL_DISTANCE * angle.sin()
    )
}

#[function_component(Hero)]
pub fn hero() -> Html {
    use_i18n();
    let is_cut = use_state(was_cut);

    let toggle = {
        let is_cut = is_cut.clone();
        Callback::from(move |_: MouseEvent| {
            remember_cut(!*is_cut);
            is_cut.set(!*is_cut);
        })
    };

    let chambers = CHAPTERS.iter().enumerate().map(|(index, chapter)| {
        html! {
            <li style={label_position(index)}>
                <a href={chapter.href()}>{ t!(chapter.label_key) }</a>
            </li>
        }
    });

    html! {
        <section class="hero" id="hero">
            <div class="hero-text">
                <h1 class="hero-title">{ "Ambrosia" }</h1>
                <p class="hero-subtitle">{ t!("hero.subtitle") }</p>
                <p class="hero-tagline">{ t!("hero.tagline") }</p>
                <div class="hero-actions">
                    <button type="button" class="button" aria-expanded={is_cut.to_string()} aria-controls="hero-chambers" onclick={toggle.clone()}>
                        { if *is_cut { t!("hero.close") } else { t!("hero.cut") } }
                    </button>
                    <a href="#origin" class="text-link">{ t!("hero.cta") }</a>
                </div>
            </div>
            <div class={classes!("hero-apple", is_cut.then_some("is-cut"))}>
                <AppleCut />
                <ul class="hero-chambers" id="hero-chambers">{ for chambers }</ul>
                // Pointer shortcut only: the button above does the same for keyboard and screen readers.
                <div class="hero-lid" onclick={toggle}><AppleLid /></div>
            </div>
        </section>
    }
}
