use rust_i18n::t;
use yew::prelude::*;

use crate::i18n::use_i18n;

#[function_component(Mythology)]
pub fn mythology() -> Html {
    use_i18n();

    html! {
        <section class="chapter mythology" id="mythology">
            <div class="wrap mythology-text">
                <h2 class="chapter-title">{ t!("mythology.title") }</h2>
                <p class="lead">{ t!("mythology.body") }</p>
                <blockquote>{ t!("mythology.quote") }</blockquote>
            </div>
        </section>
    }
}
