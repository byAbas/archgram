//! The legend (DESIGN.md, Components: Legend): each entry's swatch, then
//! its text in `typography.legend` and `color.text-muted`.

use crate::font::baseline_in_line;
use crate::layout::legend::{Entry, FlowLine, Swatch, stack_step};
use crate::render::scene::{Anchor, GroupOf, Item};
use crate::render::svg::num;
use crate::tokens::TYPOGRAPHY_LEGEND;

/// The legend's entries, then the flows in words; nothing when it has
/// neither.
pub fn legend(entries: &[Entry], flow_lines: &[FlowLine]) -> Option<Item> {
    if entries.is_empty() && flow_lines.is_empty() {
        return None;
    }
    let mut items = Vec::new();
    let text = |x: f64, top: f64, text: &str| Item::Text {
        class: "legend-text".into(),
        x,
        y: top + baseline_in_line(&TYPOGRAPHY_LEGEND),
        anchor: Anchor::Start,
        text: text.to_owned(),
    };
    for e in entries {
        let b = e.swatch_box;
        let rect = |class: &str, x: f64, y: f64, w: f64, h: f64| Item::Rect {
            class: class.to_owned(),
            x,
            y,
            w,
            h,
            rx: Some(h / 4.0),
        };
        match e.swatch {
            Swatch::Kind(kind) => {
                let scale = b.w / crate::render::icons::GRID;
                items.push(Item::Icon {
                    class: format!(
                        "icon {}",
                        crate::render::card::category_class(kind.category())
                    ),
                    place: crate::render::scene::Place {
                        x: b.x,
                        y: b.y,
                        scale,
                    },
                    stroke_width: crate::tokens::STROKE_ICON / scale,
                    shapes: crate::render::icons::icon(kind),
                });
            }
            Swatch::External => items.push(rect("card external", b.x, b.y, b.w, b.h)),
            Swatch::Boundary => items.push(rect("frame", b.x, b.y, b.w, b.h)),
            Swatch::Sometimes => {
                let middle = b.y + b.h / 2.0;
                items.push(Item::Path {
                    id: None,
                    class: "edge dashed".into(),
                    place: None,
                    d: format!("M{} {}H{}", num(b.x), num(middle), num(b.right())),
                    arrowhead: false,
                });
            }
            Swatch::Multi => {
                let d = stack_step();
                let (w, h) = (b.w - 2.0 * d, b.h - 2.0 * d);
                for step in [2.0, 1.0, 0.0] {
                    items.push(rect("card", b.x + step * d, b.y + (2.0 - step) * d, w, h));
                }
            }
            Swatch::Mark(change) => items.extend(crate::render::mark::sign(
                change,
                crate::geometry::Point {
                    x: b.centre_x(),
                    y: b.centre_y(),
                },
            )),
            Swatch::Call | Swatch::Send | Swatch::Reply | Swatch::Refused => {
                let kind = match e.swatch {
                    Swatch::Call => "call",
                    Swatch::Send => "send",
                    Swatch::Reply => "reply",
                    _ => "refused",
                };
                let middle = b.y + b.h / 2.0;
                items.push(Item::Path {
                    id: None,
                    class: format!("key {kind}"),
                    place: None,
                    d: format!("M{} {}H{}", num(b.x), num(middle), num(b.right())),
                    arrowhead: false,
                });
            }
        }
        items.push(text(e.text_box.x, e.text_box.y, e.text));
    }
    for l in flow_lines {
        items.push(text(l.text_box.x, l.text_box.y, &l.text));
    }
    Some(Item::Group {
        of: GroupOf::Class("legend"),
        items,
    })
}
