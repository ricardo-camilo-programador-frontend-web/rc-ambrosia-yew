use rust_i18n::t;
use yew::prelude::*;

use crate::i18n::use_i18n;

#[function_component(Nutrition)]
pub fn nutrition() -> Html {
    use_i18n();
    let figures = [
        ("52".into(), t!("nutrition.kcal")),
        ("2.4".into(), t!("nutrition.fiber")),
        ("4.6".into(), t!("nutrition.vitc")),
        (t!("nutrition.ethylene_low"), t!("nutrition.ethylene_label")),
        (
            t!("nutrition.antioxidants_high"),
            t!("nutrition.antioxidants_label"),
        ),
    ];
    let figures = figures.into_iter().map(|(value, label)| {
        html! {
            <div>
                <dt>{ label }</dt>
                <dd>{ value }</dd>
            </div>
        }
    });

    html! {
        <section class="chapter nutrition" id="nutrition">
            <div class="wrap">
                <h2 class="chapter-title">{ t!("nutrition.title") }</h2>
                <dl class="figures">{ for figures }</dl>
            </div>
        </section>
    }
}
