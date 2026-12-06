# Bunshn brand

The one source for Bunshn's colours, fonts, radii and logo. Change them here, nowhere else.

| What | Where |
|---|---|
| Palettes (Catppuccin Latte/Mocha, Neutral light/dark), brand orange, radii, font names | `src/lib.rs` |
| The same tokens for the web, as `--bunshn-*` custom properties | `tokens.css` (generated) |
| Inter and JetBrains Mono (OFL) | `fonts/` |
| The mark: SVG, small cut, `.ico`, 256 px PNG | `logo/` |

## Use

Rust:

```toml
bunshn-brand = { git = "https://github.com/Bunshn/brand", tag = "v0.1.0" }
```

Web (served by GitHub Pages from `main`):

```html
<link rel="stylesheet" href="https://bunshn.dev/brand/tokens.css">
```

```css
body { background: var(--bunshn-background); color: var(--bunshn-foreground); font-family: var(--bunshn-font-sans); }
```

Colours use `light-dark()`, so they follow the page's `color-scheme`.

## Change a token

1. Edit `src/lib.rs`.
2. `BLESS=1 cargo test` regenerates `tokens.css`; plain `cargo test` fails while it is stale.
3. Commit. The web picks it up on push; Rust consumers after a new tag and a bump of theirs.

## Licence

Code and logo: `MIT OR Apache-2.0`. Fonts: SIL OFL 1.1 (`fonts/*-OFL.txt`).
