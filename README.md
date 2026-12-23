# 🍎 rc-ambrosia-yew — Ambrosia: Food of the Gods

> An interactive editorial article about the Ambrosia apple variety, built with **Yew + Rust + WebAssembly**.

![Ambrosia](https://img.shields.io/badge/Ambrosia-Food%20of%20the%20Gods-C0392B?style=for-the-badge)

## About

This is the first project in the **Apple Varieties** series — a collection where each apple variety is built with a different web framework. The hub lives at [click-on-the-malus-domestica-ide.netlify.app/apple-varieties](https://click-on-the-malus-domestica-ide.netlify.app/apple-varieties).

The Ambrosia apple was a chance seedling discovered in the early 1990s in British Columbia, Canada. Named after the mythical food of the Greek gods, it is now one of the most-produced apple varieties in Canada.

## Tech Stack

- **Rust** — Systems programming language
- **Yew 0.21** — Component framework for Rust targeting WebAssembly
- **Trunk** — WASM web application builder
- **web-sys / wasm-bindgen** — Web API bindings
- **rust-i18n** — Internationalization (20 languages)

## Features

- 🍏 **Cut-the-apple navigation** — Slice the apple in the hero and its five seed chambers become the index; the same star in the header fills up as you read
- 📖 **Five chapters** — Origin (with Timeline and Ambrosia Gold), The Apple (with Nutrition and Culinary), Mythology (with Parentage), World Map and Series
- 🌍 **20 Languages** — Full i18n support for the world's most spoken languages
- 📱 **PWA** — Installable, offline-capable
- ♿ **Accessible** — WCAG AA, keyboard navigation, screen reader support, RTL for Arabic and Urdu
- ⚡ **Performant** — Lighthouse 90+ target, lazy images, no scroll-driven animation
- 🎨 **Colors taken from the fruit** — Shaded skin, sunny skin, flesh, leaf and seed, documented in `src/styles/tokens.css`

## Getting Started

### Prerequisites

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
```

### Development

```bash
trunk serve
```

### Build

```bash
trunk build --release
```

## Project Structure

```
src/
├── main.rs                 # Entry point
├── app.rs                  # Root component
├── components/             # Hero, 10 sections, navbar, footer and the apple drawings (apple.rs)
├── hooks/                  # Reading position (progress + current chapter)
├── data/                   # Chapters, Ambrosia facts and varieties
├── i18n/                   # rust-i18n config + 20 locale files
│   └── locales/
└── styles/                 # tokens, base, components, chapters (+ generated tailwind.css)
```

## Design Inspiration

- [Agriculture & Farm Landing](https://www.figma.com/community/file/1523251924601311280) — Figma Community
- [Greenvest — Sustainable Agriculture](https://dribbble.com/) — Halo Design Studio
- Apple Product Pages — scrollytelling reference

## Requirements Checklist

- [x] counter.dev analytics
- [x] 20 languages (i18n)
- [x] PWA + localStorage/sessionStorage
- [x] GitHub link in footer
- [x] Clean Code (DRY, Object Calisthenics, self-documented)
- [x] No unused imports
- [x] Responsive (320px → 1920px)
- [x] RTL support for Arabic and Urdu

## Author

**Ricardo Camilo**
- GitHub: [ricardo-camilo-programador-frontend-web](https://github.com/ricardo-camilo-programador-frontend-web)
- LinkedIn: [ricardo-camilo-programador-frontend-web-developer](https://www.linkedin.com/in/ricardo-camilo-programador-frontend-web-developer)

## License

MIT © 2026 Ricardo Camilo
