use rust_i18n::t;
use yew::prelude::*;

use crate::components::apple::AppleProfile;
use crate::data::ambrosia::{PARENTAGE_FATHER, PARENTAGE_MOTHER, POLLINATORS};
use crate::i18n::use_i18n;

const RED_SKIN: &str = "#B3152F";
const GOLDEN_SKIN: &str = "#F2C230";

#[function_component(Parentage)]
pub fn parentage() -> Html {
    use_i18n();

    html! {
        <section class="chapter parentage" id="parentage">
            <div class="wrap">
                <h2 class="chapter-title">{ t!("parentage.title") }</h2>
                <p class="lead">{ t!("parentage.intro") }</p>
                <div class="cross">
                    <figure>
                        <AppleProfile id="father" ground={RED_SKIN} />
                        <figcaption>
                            <strong>{ PARENTAGE_FATHER }</strong>
                            <span>{ t!("parentage.father_role") }</span>
                        </figcaption>
                    </figure>
                    <span class="cross-sign" aria-hidden="true">{ "×" }</span>
                    <figure>
                        <AppleProfile id="mother" ground={GOLDEN_SKIN} />
                        <figcaption>
                            <strong>{ PARENTAGE_MOTHER }</strong>
                            <span>{ t!("parentage.mother_role") }</span>
                        </figcaption>
                    </figure>
                    <span class="cross-sign" aria-hidden="true">{ "=" }</span>
                    <figure class="cross-result">
                        <AppleProfile id="child" ground={GOLDEN_SKIN} blush=true />
                        <figcaption>
                            <strong>{ "Ambrosia" }</strong>
                            <span>{ t!("parentage.result_role") }</span>
                        </figcaption>
                    </figure>
                </div>
                <dl class="pollinators">
                    <dt>{ t!("parentage.pollinators") }</dt>
                    { for POLLINATORS.iter().map(|name| html! { <dd>{ *name }</dd> }) }
                </dl>
            </div>
        </section>
    }
}
