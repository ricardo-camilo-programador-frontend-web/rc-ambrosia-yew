use rust_i18n::t;
use yew::prelude::*;

use crate::data::chapters::CHAPTERS;
use crate::data::varieties::{LINKEDIN_URL, SOURCE_URL, X_URL};
use crate::i18n::use_i18n;

#[function_component(Footer)]
pub fn footer() -> Html {
    use_i18n();
    let chapters = CHAPTERS.iter().map(|chapter| {
        html! { <li><a href={chapter.href()}>{ t!(chapter.label_key) }</a></li> }
    });
    let profiles = [
        (SOURCE_URL, t!("footer.github")),
        (LINKEDIN_URL, t!("footer.linkedin")),
        (X_URL, t!("footer.x")),
    ]
    .into_iter()
    .map(|(url, label)| {
        html! { <li><a href={url} target="_blank" rel="noopener">{ label }</a></li> }
    });

    html! {
        <footer class="footer">
            <div class="wrap footer-grid">
                <div>
                    <p class="footer-title">{ t!("footer.title") }</p>
                    <p>{ t!("footer.subtitle") }</p>
                </div>
                <nav aria-label={t!("footer.nav").to_string()}><ul>{ for chapters }</ul></nav>
                <nav aria-label={t!("footer.project").to_string()}><ul>{ for profiles }</ul></nav>
                <p class="footer-copyright">{ t!("footer.copyright") }</p>
            </div>
        </footer>
    }
}
