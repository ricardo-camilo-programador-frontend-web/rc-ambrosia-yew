use rust_i18n::t;
use yew::prelude::*;

use crate::components::apple::tree_outline;
use crate::i18n::use_i18n;

const ROWS: usize = 4;
const TREES_PER_ROW: usize = 21;
const SPACING: f64 = 60.0;

/// The orchard from above: tidy rows, and one tree where nobody planted any.
#[function_component(OrchardPlan)]
fn orchard_plan() -> Html {
    let trees = (0..ROWS * TREES_PER_ROW).map(|index| {
        let x = SPACING * (index % TREES_PER_ROW) as f64;
        let y = SPACING * ((index / TREES_PER_ROW) as f64 + 0.5);
        let turn = index * 37 % 45;
        html! { <use href="#orchard-tree" transform={format!("translate({x} {y}) rotate({turn})")} /> }
    });

    html! {
        <svg class="orchard-plan" viewBox="0 0 1200 240" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
            <defs><path id="orchard-tree" d={tree_outline(20.0)} /></defs>
            <g class="orchard-trees">{ for trees }</g>
            <path class="orchard-seedling" d={tree_outline(13.0)} transform="translate(630 120)" />
        </svg>
    }
}

#[function_component(Origin)]
pub fn origin() -> Html {
    use_i18n();

    html! {
        <section class="chapter origin" id="origin">
            <figure class="orchard">
                <OrchardPlan />
                <figcaption class="wrap">
                    <strong>{ t!("origin.orchard") }</strong>
                    <span>{ t!("origin.location") }</span>
                </figcaption>
            </figure>
            <div class="wrap origin-story">
                <h2 class="chapter-title">{ t!("origin.title") }</h2>
                <p class="lead">{ t!("origin.story") }</p>
                <figure class="origin-quote">
                    <blockquote>{ t!("origin.quote") }</blockquote>
                    <figcaption>{ t!("origin.signature") }</figcaption>
                </figure>
                <img class="origin-photo" src="/images/ambrosia-detail.jpg" alt="" width="1600" height="1067" loading="lazy" />
            </div>
        </section>
    }
}
