use rust_i18n::t;
use yew::prelude::*;

use crate::components::apple::tree_outline;
use crate::data::varieties::{Variety, HUB_URL, VARIETIES};
use crate::i18n::use_i18n;

fn tree(variety: &Variety) -> Html {
    html! {
        <li class={classes!("tree", variety.framework.is_some().then_some("is-planted"))}>
            <svg viewBox="-24 -24 48 48" aria-hidden="true"><use href="#series-tree" /></svg>
            <span>{ variety.name }</span>
            if let Some(framework) = variety.framework {
                <small>{ framework }</small>
            }
        </li>
    }
}

#[function_component(Series)]
pub fn series() -> Html {
    use_i18n();

    html! {
        <section class="chapter series" id="series">
            <div class="wrap">
                <h2 class="chapter-title">{ t!("series.title") }</h2>
                <p class="lead">
                    { t!("series.description") }{ " " }
                    <strong>{ "Yew + Rust + WebAssembly" }</strong>{ "." }
                </p>
                <svg class="sr-only" aria-hidden="true"><defs><path id="series-tree" d={tree_outline(21.0)} /></defs></svg>
                <ul class="series-legend">
                    <li class="is-planted">{ t!("series.you_are_here") }</li>
                    <li>{ t!("series.coming_soon") }</li>
                </ul>
                <ul class="series-orchard">{ for VARIETIES.iter().map(tree) }</ul>
                <a class="button" href={HUB_URL} target="_blank" rel="noopener">{ t!("series.hub_link") }</a>
            </div>
        </section>
    }
}
