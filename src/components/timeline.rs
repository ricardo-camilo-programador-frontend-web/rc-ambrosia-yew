use rust_i18n::t;
use yew::prelude::*;

use crate::data::ambrosia::TIMELINE;
use crate::i18n::use_i18n;

#[function_component(Timeline)]
pub fn timeline() -> Html {
    use_i18n();
    let events = TIMELINE.iter().enumerate().map(|(index, key)| {
        // `--ripeness` goes from 0 to 1 and drives the size and color of each fruit.
        let ripeness = index as f64 / (TIMELINE.len() - 1) as f64;
        html! {
            <li class="branch-fruit" style={format!("--ripeness:{ripeness:.2}")}>
                <span class="fruit" aria-hidden="true"></span>
                <div>
                    <p class="branch-year">{ t!(format!("{key}_year")) }</p>
                    <h3>{ t!(format!("{key}_title")) }</h3>
                    <p>{ t!(format!("{key}_desc")) }</p>
                </div>
            </li>
        }
    });

    html! {
        <section class="chapter timeline" id="timeline">
            <div class="wrap">
                <h2 class="chapter-title">{ t!("timeline.title") }</h2>
                <ol class="branch">{ for events }</ol>
            </div>
        </section>
    }
}
