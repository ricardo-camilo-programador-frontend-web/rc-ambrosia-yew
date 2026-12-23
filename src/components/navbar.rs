use rust_i18n::t;
use web_sys::HtmlSelectElement;
use yew::prelude::*;

use crate::components::apple::AppleCompass;
use crate::data::chapters::CHAPTERS;
use crate::hooks::use_reading_position::use_reading_position;
use crate::i18n::{use_i18n, LANGUAGES};

#[function_component(Navbar)]
pub fn navbar() -> Html {
    let i18n = use_i18n();
    let position = use_reading_position(&i18n.locale);
    let menu_open = use_state_eq(|| false);

    let toggle = {
        let menu_open = menu_open.clone();
        Callback::from(move |_: MouseEvent| menu_open.set(!*menu_open))
    };
    let close = {
        let menu_open = menu_open.setter();
        Callback::from(move |_: MouseEvent| menu_open.set(false))
    };
    let close_on_escape = {
        let menu_open = menu_open.setter();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" {
                menu_open.set(false);
            }
        })
    };
    let change_language = {
        let i18n = i18n.clone();
        Callback::from(move |event: Event| {
            if let Some(select) = event.target_dyn_into::<HtmlSelectElement>() {
                i18n.set_locale(&select.value());
            }
        })
    };

    let links = CHAPTERS.iter().enumerate().map(|(index, chapter)| {
        let is_current = position.chapter == Some(index);
        html! {
            <li>
                <a href={chapter.href()} aria-current={is_current.then_some("location")} onclick={close.clone()}>
                    { t!(chapter.label_key) }
                </a>
            </li>
        }
    });
    let languages = LANGUAGES.iter().map(|language| {
        html! {
            <option value={language.code} lang={language.code} selected={language.code == i18n.locale}>
                { language.name }
            </option>
        }
    });

    html! {
        <header class="navbar" onkeydown={close_on_escape}>
            <div
                class="sr-only"
                role="progressbar"
                aria-label={t!("a11y.progress").to_string()}
                aria-valuemin="0"
                aria-valuemax="100"
                aria-valuenow={position.percent.to_string()}
            />
            <a href="#hero" class="navbar-brand" onclick={close.clone()}>
                <AppleCompass percent={position.percent} chapter={position.chapter} />
                { "Ambrosia" }
            </a>
            <nav aria-label={t!("footer.nav").to_string()}>
                <button
                    type="button"
                    class="nav-toggle"
                    aria-expanded={menu_open.to_string()}
                    aria-controls="primary-nav"
                    aria-label={if *menu_open { t!("nav.close") } else { t!("nav.menu") }.to_string()}
                    onclick={toggle}
                >
                    <span class="nav-toggle-icon" aria-hidden="true"></span>
                </button>
                <ul id="primary-nav" class={classes!("navbar-links", menu_open.then_some("is-open"))}>
                    { for links }
                </ul>
            </nav>
            <select class="lang-switcher" aria-label={t!("nav.language").to_string()} onchange={change_language}>
                { for languages }
            </select>
        </header>
    }
}
