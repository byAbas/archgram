//! The compiled tokens keep DESIGN.md's colour rules (Colors: contrast
//! follows WCAG 2.1 AA in both themes).

use archgram_core::color::check;
use archgram_core::tokens::{PALETTES, THEMES};

#[test]
fn every_palette_has_a_light_and_a_dark_theme() {
    for p in PALETTES {
        for t in ["light", "dark"] {
            assert!(archgram_core::tokens::theme(p, t).is_some(), "{p} {t}");
        }
    }
}

#[test]
fn text_reads_at_4_5_to_1_and_lines_at_3_to_1() {
    for t in THEMES {
        let shortfalls = check(&t.colors);
        assert!(
            shortfalls.is_empty(),
            "{} {}: {}",
            t.palette,
            t.theme,
            shortfalls
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; ")
        );
    }
}

/// A diff's marks are circles and lines: 3:1 against the card and the
/// canvas they are drawn on (DESIGN.md, Colors), and against the sign
/// inside them, which is in the card's colour.
#[test]
fn a_mark_stands_out_at_3_to_1() {
    use archgram_core::color::contrast;
    for t in THEMES {
        let c = &t.colors;
        for mark in [c.mark_added, c.mark_removed, c.mark_changed] {
            for ground in [c.card, c.canvas, c.badge] {
                let ratio = contrast(mark, ground);
                assert!(ratio >= 3.0, "{} {mark} on {ground}: {ratio}", t.theme);
            }
        }
    }
}
