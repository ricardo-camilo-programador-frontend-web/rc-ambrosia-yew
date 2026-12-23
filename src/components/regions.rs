use rust_i18n::t;
use yew::prelude::*;

use crate::data::ambrosia::{Region, REGIONS};
use crate::i18n::use_i18n;

/// Must match the projection used to export `public/images/world-land.svg`.
fn project(region: &Region) -> (f64, f64) {
    const WEST_EDGE: f64 = -135.0;
    const NORTH_EDGE: f64 = 72.0;
    (
        (region.longitude - WEST_EDGE) * 4.0,
        (NORTH_EDGE - region.latitude) * 5.0,
    )
}

fn marker(index: usize, region: &Region) -> Html {
    let (x, y) = project(region);
    let (label_x, label_y) = (x + region.marker_offset.0, y + region.marker_offset.1);
    let class = if index == 0 {
        "marker is-birthplace"
    } else {
        "marker"
    };
    html! {
        <g {class}>
            <line x1={x.to_string()} y1={y.to_string()} x2={label_x.to_string()} y2={label_y.to_string()} />
            <circle cx={x.to_string()} cy={y.to_string()} r="4" />
            <circle cx={label_x.to_string()} cy={label_y.to_string()} r="17" />
            <text x={label_x.to_string()} y={label_y.to_string()} dy=".36em">{ index + 1 }</text>
        </g>
    }
}

#[function_component(Regions)]
pub fn regions() -> Html {
    use_i18n();
    let markers = REGIONS
        .iter()
        .enumerate()
        .map(|(index, region)| marker(index, region));
    let names = REGIONS.iter().map(|region| {
        html! { <li>{ t!(region.label_key) }</li> }
    });

    html! {
        <section class="chapter regions" id="regions">
            <div class="wrap">
                <h2 class="chapter-title">{ t!("regions.title") }</h2>
                <div class="map" aria-hidden="true">
                    <div class="map-canvas">
                        <svg viewBox="0 0 1260 640">{ for markers }</svg>
                    </div>
                </div>
                <ol class="region-list">{ for names }</ol>
            </div>
        </section>
    }
}
