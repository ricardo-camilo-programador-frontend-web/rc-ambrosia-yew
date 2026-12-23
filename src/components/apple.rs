//! Every apple on the page is drawn here: seen from above, cut across, in profile and as a tree.
//!
//! Yew lowercases literal tag names, so camelCase SVG elements use the `<@{"tag"}>` form.

use std::f64::consts::{PI, TAU};
use std::fmt::Write;

use yew::prelude::*;

const SKIN_RADIUS: f64 = 186.0;
const CHAMBERS: usize = 5;
const CHAMBER_ANGLE: f64 = 360.0 / CHAMBERS as f64;

const CHAMBER_PATH: &str = "M0 -12C24 -30 25 -66 0 -90C-25 -66 -24 -30 0 -12Z";
const SEED_PATH: &str = "M0 -34C10 -43 9 -60 0 -72C-9 -60 -10 -43 0 -34Z";
const PROFILE_PATH: &str = "M200 72C224 38 326 34 364 104C398 178 352 326 294 372C264 394 226 390 200 374C174 390 136 394 106 372C48 326 2 178 36 104C74 34 176 38 200 72Z";

/// Small deterministic generator: the same apple is painted on every render.
struct Brush(u32);

impl Brush {
    fn between(&mut self, min: f64, max: f64) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        min + f64::from(self.0 >> 8) / f64::from(1_u32 << 24) * (max - min)
    }
}

/// Closed outline around the origin; `radius_at` gives the distance for each angle.
fn outline(radius_at: impl Fn(f64) -> f64) -> String {
    const POINTS: usize = 120;
    let mut path = String::with_capacity(POINTS * 12);
    for point in 0..POINTS {
        let angle = point as f64 / POINTS as f64 * TAU;
        let radius = radius_at(angle);
        let command = if point == 0 { 'M' } else { 'L' };
        let _ = write!(
            path,
            "{command}{:.1} {:.1}",
            radius * angle.cos(),
            radius * angle.sin()
        );
    }
    path.push('Z');
    path
}

/// A circle with five soft shoulders, one over each seed chamber.
fn apple_outline(radius: f64, depth: f64) -> String {
    outline(|angle| radius * (1.0 + depth * ((angle + PI / 2.0) * CHAMBERS as f64).cos()))
}

/// Blush streaks running from the stem outwards, denser on the side that faced the sun.
fn radial_streaks(seed: u32, count: usize) -> String {
    const SUN_ANGLE: f64 = -0.7;
    let mut brush = Brush(seed);
    let mut path = String::new();
    for _ in 0..count {
        let angle = brush.between(0.0, TAU);
        let sun = (1.0 + (angle - SUN_ANGLE).cos()) / 2.0;
        if brush.between(0.0, 1.0) > 0.2 + 0.8 * sun {
            continue;
        }
        let start = brush.between(46.0, 130.0);
        let end = (start + brush.between(24.0, 95.0)).min(SKIN_RADIUS - 3.0);
        let bend = angle + brush.between(-0.05, 0.05);
        let middle = (start + end) / 2.0;
        let _ = write!(
            path,
            "M{:.1} {:.1}Q{:.1} {:.1} {:.1} {:.1}",
            start * angle.cos(),
            start * angle.sin(),
            middle * bend.cos(),
            middle * bend.sin(),
            end * angle.cos(),
            end * angle.sin(),
        );
    }
    path
}

/// Zero-length strokes with round caps: the pale dots on the skin.
fn lenticels(seed: u32, count: usize) -> String {
    let mut brush = Brush(seed);
    (0..count).fold(String::new(), |mut path, _| {
        let angle = brush.between(0.0, TAU);
        let radius = brush.between(70.0, SKIN_RADIUS - 8.0);
        let _ = write!(
            path,
            "M{:.1} {:.1}h0",
            radius * angle.cos(),
            radius * angle.sin()
        );
        path
    })
}

/// Blush streaks following the curve of an apple seen from the side.
fn profile_streaks(seed: u32, count: usize) -> String {
    let point = |across: f64, down: f64| {
        let half_width = 176.0 * (PI * (0.13 + 0.74 * down.powf(0.8))).sin();
        (200.0 + across * half_width, 66.0 + down * 318.0)
    };
    let mut brush = Brush(seed);
    (0..count).fold(String::new(), |mut path, _| {
        let across = brush.between(-1.0, 1.0);
        let top = brush.between(0.0, 0.6);
        let bottom = top + brush.between(0.1, 0.36);
        let (x0, y0) = point(across, top);
        let (x1, y1) = point(across, (top + bottom) / 2.0);
        let (x2, y2) = point(across, bottom);
        let _ = write!(path, "M{x0:.1} {y0:.1}Q{x1:.1} {y1:.1} {x2:.1} {y2:.1}");
        path
    })
}

/// The upper half of the apple, seen from above.
#[function_component(AppleLid)]
pub fn apple_lid() -> Html {
    html! {
        <svg viewBox="-200 -200 400 400" aria-hidden="true">
            <defs>
                <@{"radialGradient"} id="lid-ground" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="190">
                    <stop offset="0" stop-color="#6E6A1F" />
                    <stop offset=".13" stop-color="#B9A83A" />
                    <stop offset=".3" stop-color="#F6CB4B" />
                    <stop offset=".62" stop-color="#F3A13C" />
                    <stop offset="1" stop-color="#DB5A35" />
                </@>
                <@{"linearGradient"} id="lid-sun" gradientUnits="userSpaceOnUse" x1="-150" y1="130" x2="150" y2="-120">
                    <stop offset=".12" stop-color="#D4213D" stop-opacity="0" />
                    <stop offset=".62" stop-color="#D4213D" stop-opacity=".86" />
                    <stop offset="1" stop-color="#96102F" />
                </@>
                <@{"radialGradient"} id="lid-hollow" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="190">
                    <stop offset=".1" stop-color="#fff" stop-opacity="0" />
                    <stop offset=".42" stop-color="#fff" />
                </@>
                <mask id="lid-blush"><circle r="200" fill="url(#lid-hollow)" /></mask>
            </defs>
            <path d={apple_outline(SKIN_RADIUS, 0.006)} fill="url(#lid-ground)" />
            <path d={apple_outline(SKIN_RADIUS, 0.006)} fill="url(#lid-sun)" mask="url(#lid-blush)" />
            <g fill="none" stroke-linecap="round">
                <path d={radial_streaks(7, 300)} stroke="#C4183A" stroke-width="3.4" opacity=".5" />
                <path d={radial_streaks(29, 260)} stroke="#8C0F2C" stroke-width="2" opacity=".5" />
                <path d={radial_streaks(83, 130)} stroke="#FFD874" stroke-width="1.8" opacity=".55" />
                <path d={lenticels(11, 150)} stroke="#FFE9A8" stroke-width="2.6" opacity=".75" />
                <path d="M-96 -112Q-48 -152 8 -150" stroke="#FFF8DA" stroke-width="13" opacity=".5" />
                <path d="M2 3Q12 -14 36 -40" stroke="#2B120B" stroke-width="11" opacity=".28" />
                <path d="M0 0Q4 -24 24 -52" stroke="#5A3517" stroke-width="9" />
                <path d="M20 -47L27 -56" stroke="#7D5226" stroke-width="12" />
            </g>
        </svg>
    }
}

/// The lower half after the cut: skin, flesh and the five seed chambers.
#[function_component(AppleCut)]
pub fn apple_cut() -> Html {
    let vascular_dots = (0..10).map(|dot| {
        let angle = f64::from(dot) / 10.0 * TAU - PI / 2.0;
        html! { <circle cx={(104.0 * angle.cos()).to_string()} cy={(104.0 * angle.sin()).to_string()} r="2.4" /> }
    });

    html! {
        <svg viewBox="-200 -200 400 400" aria-hidden="true">
            <path d={apple_outline(SKIN_RADIUS, 0.006)} fill="#C41C3A" />
            <path d={apple_outline(SKIN_RADIUS - 6.0, 0.006)} fill="#FFDF7E" />
            <path d={apple_outline(SKIN_RADIUS - 11.0, 0.008)} fill="#FFF8DA" />
            <path d={apple_outline(104.0, 0.05)} fill="none" stroke="#E6CE83" stroke-width="1.4" />
            <g fill="#CDB45C">{ for vascular_dots }</g>
            { for (0..CHAMBERS).map(|index| chamber(index, "#F1DC9A", "#4A1F10")) }
        </svg>
    }
}

fn chamber(index: usize, flesh: &'static str, seed: &'static str) -> Html {
    let turn = format!("rotate({})", index as f64 * CHAMBER_ANGLE);
    html! {
        <g transform={turn}>
            <path d={CHAMBER_PATH} fill={flesh} />
            <path d={SEED_PATH} fill={seed} />
        </g>
    }
}

#[derive(Properties, PartialEq)]
pub struct AppleCompassProps {
    pub percent: u8,
    pub chapter: Option<usize>,
}

/// Thumb-sized cut apple: the skin fills up as the page is read, the current chamber turns red.
#[function_component(AppleCompass)]
pub fn apple_compass(props: &AppleCompassProps) -> Html {
    let chambers = (0..CHAMBERS).map(|index| {
        let turn = format!("rotate({})", index as f64 * CHAMBER_ANGLE);
        let state = if props.chapter == Some(index) {
            "compass-chamber is-current"
        } else {
            "compass-chamber"
        };
        html! { <path class={state} d="M0 -14C42 -44 44 -104 0 -142C-44 -104 -42 -44 0 -14Z" transform={turn} /> }
    });

    html! {
        <svg class="compass" viewBox="-200 -200 400 400" aria-hidden="true">
            <circle class="compass-flesh" r="184" />
            <circle
                class="compass-skin"
                r="182"
                pathLength="100"
                stroke-dasharray={format!("{} 100", props.percent)}
                transform="rotate(-90)"
            />
            { for chambers }
        </svg>
    }
}

#[derive(Properties, PartialEq)]
pub struct AppleProfileProps {
    /// Prefix for the SVG definitions; must be unique on the page.
    pub id: &'static str,
    /// Skin color before the sun reaches it.
    pub ground: &'static str,
    /// Streaks of red over the ground color.
    #[prop_or_default]
    pub blush: bool,
    /// Shows the right half sliced open.
    #[prop_or_default]
    pub sliced: bool,
}

/// The apple standing upright, with Ambrosia's tapering shape.
#[function_component(AppleProfile)]
pub fn apple_profile(props: &AppleProfileProps) -> Html {
    let clip_id = format!("{}-clip", props.id);
    let sun_id = format!("{}-sun", props.id);
    let clip = format!("url(#{clip_id})");

    html! {
        <svg viewBox="0 0 400 410" aria-hidden="true">
            <defs>
                <@{"clipPath"} id={clip_id}><path d={PROFILE_PATH} /></@>
                <@{"linearGradient"} id={sun_id.clone()} x1=".9" y1=".1" x2=".1" y2=".8">
                    <stop offset=".1" stop-color="#C81B3B" />
                    <stop offset=".5" stop-color="#DB3440" stop-opacity=".78" />
                    <stop offset=".86" stop-color="#E8603C" stop-opacity="0" />
                </@>
            </defs>
            <path d="M200 84Q202 46 222 16" fill="none" stroke="#5A3517" stroke-width="10" stroke-linecap="round" />
            <g clip-path={clip.clone()}>
                <rect width="400" height="410" fill={props.ground} />
                if props.blush {
                    <rect width="400" height="410" fill={format!("url(#{sun_id})")} />
                    <g fill="none" stroke-linecap="round">
                        <path d={profile_streaks(5, 150)} stroke="#C4183A" stroke-width="4" opacity=".42" />
                        <path d={profile_streaks(41, 80)} stroke="#8C0F2C" stroke-width="2.4" opacity=".4" />
                        <path d={profile_streaks(97, 60)} stroke="#FFD874" stroke-width="2.2" opacity=".5" />
                    </g>
                }
                <path d="M84 116Q104 78 146 76" fill="none" stroke="#FFF8DA" stroke-width="14" stroke-linecap="round" opacity=".45" />
            </g>
            if props.sliced {
                <svg x="200" width="200" height="410" viewBox="200 0 200 410">
                    <path d={PROFILE_PATH} fill="#FFF8DA" stroke="#FFD45C" stroke-width="14" clip-path={clip} />
                    <path d="M200 92C262 128 268 290 200 344" fill="none" stroke="#E6CE83" stroke-width="2.5" />
                    <path d="M200 172C232 180 236 250 200 266Z" fill="#F1DC9A" />
                    <path d="M206 196C220 204 222 234 210 248C202 234 200 210 206 196Z" fill="#4A1F10" />
                </svg>
            }
        </svg>
    }
}

/// Uneven crown of a tree seen from above, shared by both orchard plans.
pub fn tree_outline(radius: f64) -> String {
    outline(|angle| {
        let crown = 0.05 * (angle * 5.0).cos()
            + 0.04 * (angle * 8.0 + 1.0).cos()
            + 0.025 * (angle * 13.0 + 2.0).cos();
        radius * (1.0 + crown)
    })
}
