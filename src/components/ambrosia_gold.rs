use rust_i18n::t;
use yew::prelude::*;

use crate::data::ambrosia::CLUB_FACTS;
use crate::i18n::use_i18n;

#[function_component(AmbrosiaGold)]
pub fn ambrosia_gold() -> Html {
    use_i18n();
    let facts = CLUB_FACTS.iter().map(|key| {
        html! {
            <div>
                <dt>{ t!(*key) }</dt>
                <dd>{ t!(format!("{key}_desc")) }</dd>
            </div>
        }
    });

    html! {
        <section class="chapter gold" id="ambrosia-gold">
            <img class="gold-photo" src="/images/ambrosia-hero.jpg" alt="" width="1800" height="1350" loading="lazy" />
            <div class="gold-text">
                <h2 class="chapter-title">{ t!("gold.title") }</h2>
                <p class="lead">{ t!("gold.intro") }</p>
                <dl class="facts">{ for facts }</dl>
            </div>
        </section>
    }
}
