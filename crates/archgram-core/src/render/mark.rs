//! A diff's marks (DESIGN.md, Components: Mark): a sign in a filled
//! circle on a card's top edge, on a line and before a frame's name, the
//! part's own border or line in the same colour, and a line through a
//! removed part's name. They take no room from the layout.

use crate::diff::Change;
use crate::font::text_width;
use crate::geometry::{Point, Rect};
use crate::render::edge::Drawn;
use crate::render::scene::{GroupOf, Item};
use crate::render::svg::num;
use crate::tokens::{
    ARROWHEAD_GAP, ARROWHEAD_LENGTH, MARK_ARM, MARK_GAP, MARK_INSET, MARK_RING, MARK_SIZE,
    TYPOGRAPHY_FRAME_LABEL, TYPOGRAPHY_TITLE,
};

/// The sign in its circle, centred at `c`.
pub fn sign(change: Change, c: Point) -> [Item; 2] {
    let (arm, Point { x, y }) = (MARK_ARM, c);
    let across = format!("M{} {}H{}", num(x - arm), num(y), num(x + arm));
    let d = match change {
        Change::Removed => across,
        Change::Added => format!("{across}M{} {}V{}", num(x), num(y - arm), num(y + arm)),
        // A tilde: up, then down, about the centre.
        Change::Changed => format!(
            "M{} {}C{} {} {} {} {} {}S{} {} {} {}",
            num(x - arm - 0.5),
            num(y + 1.0),
            num(x - 2.5),
            num(y - 2.5),
            num(x - 1.0),
            num(y - 2.5),
            num(x),
            num(y),
            num(x + 2.5),
            num(y + 2.5),
            num(x + arm + 0.5),
            num(y - 1.0)
        ),
    };
    [
        Item::Circle {
            class: format!("mark {}", change.name()),
            cx: x,
            cy: y,
            r: MARK_SIZE / 2.0,
        },
        path("mark-sign".into(), d),
    ]
}

/// [`sign`] on a patch of canvas, where a line may pass under it.
fn ringed(change: Change, c: Point) -> [Item; 3] {
    let [circle, stroke] = sign(change, c);
    let ring = Item::Circle {
        class: "mark-ring".into(),
        cx: c.x,
        cy: c.y,
        r: MARK_RING / 2.0,
    };
    [ring, circle, stroke]
}

fn path(class: String, d: String) -> Item {
    Item::Path {
        id: None,
        class,
        place: None,
        d,
        arrowhead: false,
    }
}

/// Where a card's mark is centred: on its top edge, near its left corner.
pub fn on_card(front: Rect) -> Point {
    Point {
        x: front.x + MARK_INSET,
        y: front.y,
    }
}

/// Marks a drawn card: its border, its sign on the front card `front`, and
/// a line through its name when it is removed.
pub fn card(item: &mut Item, change: Change, front: Rect) {
    let Item::Group {
        of: GroupOf::Node(_),
        items,
    } = item
    else {
        return;
    };
    let mut struck = None;
    for shape in items.iter_mut() {
        match shape {
            Item::Rect { class, .. } if class == "card" || class == "card external" => {
                *class = format!("{class} {}", change.name());
            }
            Item::Text {
                class,
                x,
                y,
                anchor,
                text,
            } if class == "title" && change == Change::Removed => {
                let w = text_width(text, &TYPOGRAPHY_TITLE);
                let start = match anchor {
                    crate::render::scene::Anchor::Start => *x,
                    crate::render::scene::Anchor::Middle => *x - w / 2.0,
                };
                struck = Some(strike("struck", start, w, *y, TYPOGRAPHY_TITLE.size));
            }
            _ => {}
        }
    }
    items.extend(struck);
    items.extend(sign(change, on_card(front)));
}

/// A line through a text `w` wide that starts at `x`, its baseline at `y`:
/// at about half the height of its small letters, 0.3 of its size.
fn strike(class: &str, x: f64, w: f64, y: f64, size: f64) -> Item {
    path(
        class.into(),
        format!("M{} {}H{}", num(x), num(y - 0.3 * size), num(x + w)),
    )
}

/// A frame's name box with room for its mark before it. The room is inside
/// the frame's padding, which every frame keeps past its name.
pub fn name_after_mark(label: Rect) -> Rect {
    Rect {
        x: label.x + MARK_SIZE + MARK_GAP,
        ..label
    }
}

/// Where the mark of a frame whose name box is `label` is centred.
pub fn before_name(label: Rect) -> Point {
    Point {
        x: label.x + MARK_SIZE / 2.0,
        y: label.centre_y(),
    }
}

/// A frame's mark, its name's box `label` as the layout placed it, and a
/// line through the name when it is removed. The name goes over the line
/// in capitals, which are about 0.7 of their size tall.
pub fn frame(change: Change, label: Rect) -> Vec<Item> {
    let mut out = Vec::from(ringed(change, before_name(label)));
    if change == Change::Removed {
        let at = name_after_mark(label);
        let middle = at.y + crate::font::baseline_in_line(&TYPOGRAPHY_FRAME_LABEL);
        out.push(path(
            "struck name".into(),
            format!(
                "M{} {}H{}",
                num(at.x),
                num(middle - 0.35 * TYPOGRAPHY_FRAME_LABEL.size),
                num(at.right())
            ),
        ));
    }
    out
}

/// A marked line's sign: on a straight stretch, clear of the boxes in
/// `blocked` and, when there is such a place, of the other lines, so it
/// names one line. Returns its box with it, for the next to keep clear of.
pub fn line(
    change: Change,
    k: usize,
    drawn: &[Drawn],
    blocked: &[Rect],
) -> Option<(Rect, [Item; 3])> {
    let spots = spots(&drawn[k]);
    let around = |c: Point| Rect {
        x: c.x - MARK_RING / 2.0,
        y: c.y - MARK_RING / 2.0,
        w: MARK_RING,
        h: MARK_RING,
    };
    let clear = |c: Point| !blocked.iter().any(|&b| super::overlaps(around(c), b, 1.0));
    let alone = |c: Point| {
        drawn
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != k)
            .all(|(_, d)| !passes(d, around(c)))
    };
    let c = spots
        .iter()
        .find(|&&c| clear(c) && alone(c))
        .or_else(|| spots.iter().find(|&&c| clear(c)))
        .or(spots.first())
        .copied()?;
    Some((around(c), ringed(change, c)))
}

/// Whether a line runs through the box.
fn passes(d: &Drawn, b: Rect) -> bool {
    d.straights().iter().any(|&(p, q)| {
        let run = Rect {
            x: p.x.min(q.x),
            y: p.y.min(q.y),
            w: (p.x - q.x).abs(),
            h: (p.y - q.y).abs(),
        };
        super::overlaps(run, b, 0.0)
    })
}

/// Where a sign may sit on a line, best first: the middle of each straight
/// stretch, the longest first, then along each in steps of half a circle,
/// clear of its bends and its arrowhead. Last, when none has the room, the
/// middle of the longest.
fn spots(drawn: &Drawn) -> Vec<Point> {
    let straights = drawn.straights();
    let last = straights.len().saturating_sub(1);
    let mut runs: Vec<(Point, Point, f64, f64)> = straights
        .iter()
        .enumerate()
        .map(|(i, &(a, b))| {
            let length = (b.x - a.x).abs().max((b.y - a.y).abs());
            let tip = if i == last { ARROWHEAD_LENGTH } else { 0.0 };
            (a, b, length, length - tip)
        })
        .filter(|r| r.2 > 0.0)
        .collect();
    // Longest first; of two as long, the one nearer the line's start.
    runs.sort_by(|a, b| b.3.total_cmp(&a.3));
    let at = |&(a, b, length, _): &(Point, Point, f64, f64), along: f64| Point {
        x: a.x + (b.x - a.x) / length * along,
        y: a.y + (b.y - a.y) / length * along,
    };
    let edge = MARK_SIZE / 2.0 + ARROWHEAD_GAP;
    let roomy = |r: &&(Point, Point, f64, f64)| r.3 >= 2.0 * edge;
    let mut out: Vec<Point> = runs
        .iter()
        .filter(roomy)
        .map(|r| at(r, r.3 / 2.0))
        .collect();
    for r in runs.iter().filter(roomy) {
        let mut along = edge;
        while along <= r.3 - edge {
            out.push(at(r, along));
            along += MARK_SIZE / 2.0;
        }
    }
    out.extend(runs.first().map(|r| at(r, r.3 / 2.0)));
    out
}
