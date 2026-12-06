//! `tokens.css` must match the Rust tokens. `BLESS=1 cargo test` rewrites it.

#[test]
fn tokens_css_is_current() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tokens.css");
    let css = bunshn_brand::css();
    if std::env::var_os("BLESS").is_some() {
        std::fs::write(path, &css).unwrap();
    }
    let on_disk = std::fs::read_to_string(path).unwrap_or_default();
    assert_eq!(
        on_disk.replace("\r\n", "\n"),
        css,
        "stale: run `BLESS=1 cargo test`"
    );
}

#[test]
fn palettes_share_roles() {
    use bunshn_brand::{LATTE, MOCHA, NEUTRAL_DARK, NEUTRAL_LIGHT};
    for p in [MOCHA, NEUTRAL_LIGHT, NEUTRAL_DARK] {
        assert!(p.iter().map(|r| r.0).eq(LATTE.iter().map(|r| r.0)));
    }
}

/// The brand guide shows a swatch for every role.
#[test]
fn guide_shows_every_role() {
    let page = include_str!("../index.html");
    for (role, _) in bunshn_brand::LATTE {
        assert!(page.contains(&format!("var(--bunshn-{role})")), "{role}");
    }
}
