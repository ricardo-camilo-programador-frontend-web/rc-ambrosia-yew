use rust_i18n::t;
use yew::prelude::*;

use crate::data::ambrosia::CULINARY_USES;
use crate::i18n::use_i18n;

#[function_component(Culinary)]
pub fn culinary() -> Html {
    use_i18n();
    let uses = CULINARY_USES.iter().map(|key| {
        html! {
            <li>
                <h3>{ t!(format!("{key}_title")) }</h3>
                <p>{ t!(format!("{key}_desc")) }</p>
            </li>
        }
    });

    html! {
        <section class="chapter culinary" id="culinary">
            <div class="wrap culinary-table">
                <img class="culinary-photo" src="/images/ambrosia-culinary.jpg" alt="" width="1600" height="1600" loading="lazy" />
                <div>
                    <h2 class="chapter-title">{ t!("culinary.title") }</h2>
                    <ul class="culinary-uses">{ for uses }</ul>
                </div>
            </div>
        </section>
    }
}
