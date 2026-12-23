use rust_i18n::t;
use yew::prelude::*;

use crate::components::apple::AppleProfile;
use crate::data::ambrosia::TRAITS;
use crate::i18n::use_i18n;

fn trait_list(keys: &[&str]) -> Html {
    let traits = keys.iter().map(|key| {
        html! {
            <div>
                <dt>{ t!(*key) }</dt>
                <dd>{ t!(format!("{key}_desc")) }</dd>
            </div>
        }
    });
    html! { <dl class="facts">{ for traits }</dl> }
}

#[function_component(Characteristics)]
pub fn characteristics() -> Html {
    use_i18n();
    let (outside, inside) = TRAITS.split_at(TRAITS.len() / 2);

    html! {
        <section class="chapter characteristics" id="characteristics">
            <div class="wrap">
                <header class="characteristics-header">
                    <h2 class="chapter-title">{ t!("characteristics.title") }</h2>
                    <p class="slogan">
                        { t!("characteristics.slogan1") }<br />{ t!("characteristics.slogan2") }
                    </p>
                </header>
                <div class="specimen">
                    { trait_list(outside) }
                    <AppleProfile id="specimen" ground="#F9CE55" blush=true sliced=true />
                    { trait_list(inside) }
                </div>
            </div>
        </section>
    }
}
