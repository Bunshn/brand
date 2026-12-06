# Bunshn brand

The one source for Bunshn's colours, fonts, logo and web styling: website, docs and the app.
Change them here, nowhere else. Live guide: **<https://bunshn.dev/brand/>**

## Websites and docs

```html
<link rel="icon" href="https://bunshn.dev/brand/logo/bunshn.svg" type="image/svg+xml">
<link rel="stylesheet" href="https://bunshn.dev/brand/brand.css">
```

`brand.css` styles base elements, prose (`.prose`), code and terminals (`pre`, `pre.term`), the
header (`header.top`, `.brand`), buttons (`.btn`, `.btn.primary`) and the footer. A page adds only
its own layout on top, using `var(--bunshn-*)`. For the variables and fonts alone, link
`tokens.css` instead. Served by GitHub Pages from `main`, so a push here restyles every page.

## The app (Rust)

```toml
bunshn-brand = { git = "https://github.com/Bunshn/brand", tag = "v0.1.1" }
```

Palettes, font bytes, radii and the logo as constants (`src/lib.rs`).

## What is where

| What | Where |
|---|---|
| Web styling: elements, prose, components | `brand.css` |
| Tokens as `--bunshn-*` custom properties and `@font-face` | `tokens.css` (generated) |
| Token values: palettes (Catppuccin Latte/Mocha, Neutral), brand vermilion, radii, font names | `src/lib.rs` |
| Inter and JetBrains Mono (OFL): woff2 for the web, ttf for the app | `fonts/` |
| The mark: SVG, small cut, `.ico`, 256 px PNG | `logo/` |
| The brand guide page | `index.html` |

## Change something

- **A colour, radius or font name**: edit `src/lib.rs`, run `BLESS=1 cargo test` to regenerate
  `tokens.css` (plain `cargo test` fails while it is stale), commit and push. The web updates on
  push; the app after a new tag and a bump of its dependency.
- **Web styling**: edit `brand.css`, check `index.html` in a browser, push.

## Licence

Code and logo: `MIT OR Apache-2.0`. Fonts: SIL OFL 1.1 (`fonts/*-OFL.txt`).
