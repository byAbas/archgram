//! What a change does to the architecture (docs/features/diff.md).

use std::path::Path;

use archgram_core::diff::{Change, Diff, compare};
use archgram_core::geometry::Rect;
use archgram_core::logos::NoLogos;
use archgram_core::render::Options;
use archgram_core::{Spec, draw_diff, draw_with, layout, measure, parse_spec};

fn spec(body: &str) -> Spec {
    let json = format!(r#"{{"archgram":1,"title":"t","description":"d","heading":false,{body}}}"#);
    parse_spec(&json).unwrap_or_else(|e| panic!("{e:?}"))
}

fn node(id: &str) -> String {
    format!(r#"{{"id":"{id}","kind":"service","label":"{id}"}}"#)
}

fn diff(old: &Spec, new: &Spec) -> Diff {
    compare(old, new).unwrap_or_else(|e| panic!("{e:?}"))
}

fn example(name: &str) -> Spec {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../examples/{name}.json"));
    parse_spec(&std::fs::read_to_string(path).unwrap()).unwrap()
}

const EXAMPLES: [&str; 5] = [
    "linkshort",
    "rag",
    "kinds",
    "cv-screener-architecture",
    "commit-gates",
];

/// `spec` without its nodes `gone`, and without what named them.
fn without(spec: &Spec, gone: &[usize]) -> Spec {
    let mut out = spec.clone();
    let ids: Vec<String> = gone.iter().map(|&i| spec.nodes[i].id.clone()).collect();
    out.flows.clear();
    out.hints = archgram_core::spec::Hints::default();
    out.nodes.retain(|n| !ids.contains(&n.id));
    out.edges
        .retain(|e| !ids.contains(&e.from) && !ids.contains(&e.to));
    loop {
        let held = |id: &str| {
            out.nodes.iter().any(|n| n.frame.as_deref() == Some(id))
                || out.frames.iter().any(|f| f.parent.as_deref() == Some(id))
        };
        let Some(i) = out.frames.iter().position(|f| !held(&f.id)) else {
            break;
        };
        out.frames.remove(i);
    }
    assert!(archgram_core::validate(&out).is_empty());
    out
}

fn cards(spec: &Spec) -> Vec<(String, Rect)> {
    let placed = layout::place(spec, &measure::card_sizes(spec)).unwrap();
    let ids = spec.nodes.iter().map(|n| n.id.clone());
    ids.zip(placed.nodes).collect()
}

#[test]
fn a_spec_compared_with_itself_has_no_change_and_no_mark() {
    for name in EXAMPLES {
        let s = example(name);
        let d = diff(&s, &s);
        assert!(d.entries.is_empty(), "{name}");
        assert_eq!(d.text(), "no change");
        assert_eq!(d.json(), "{\n  \"changes\": []\n}");
        assert!(d.marks.used().is_empty());
        let svg = draw_diff(&d, Options::default(), &NoLogos).unwrap().svg;
        assert!(!svg.contains("class=\"mark "), "{name}");
        assert!(!svg.contains(">Added<"), "{name}");
    }
}

/// A change that only adds draws every card where the new spec's own
/// drawing has it, and one that only removes where the old one's had it.
#[test]
fn one_way_changes_keep_every_card_in_its_place() {
    for name in EXAMPLES {
        let mut whole = example(name);
        whole.flows.clear();
        whole.hints = archgram_core::spec::Hints::default();
        for i in 0..whole.nodes.len() {
            let less = without(&whole, &[i]);
            for (old, new) in [(&less, &whole), (&whole, &less)] {
                let d = diff(old, new);
                assert_eq!(cards(&d.spec), cards(&whole), "{name} node {i}");
            }
        }
    }
}

/// On changes that both add and remove, the drawing of both holds to the
/// layout's rules: no two cards overlap, and every part of both is there.
#[test]
fn both_specs_parts_are_drawn_and_no_card_overlaps() {
    for name in EXAMPLES {
        let whole = example(name);
        let n = whole.nodes.len();
        for i in 0..n {
            let (old, new) = (without(&whole, &[i]), without(&whole, &[(i + 1) % n]));
            let d = diff(&old, &new);
            assert_eq!(d.spec.nodes.len(), n, "{name} {i}");
            let placed = cards(&d.spec);
            for (a, (one, r)) in placed.iter().enumerate() {
                for (two, q) in &placed[a + 1..] {
                    let apart = r.right() <= q.x
                        || q.right() <= r.x
                        || r.bottom() <= q.y
                        || q.bottom() <= r.y;
                    assert!(apart, "{name} {i}: {one} and {two} overlap");
                }
            }
            let draw = || draw_diff(&d, Options::default(), &NoLogos).unwrap().svg;
            let svg = draw();
            assert_eq!(svg, draw(), "the same bytes");
            assert!(!svg.contains("NaN") && !svg.contains("inf"));
            // Each marked part has its sign, and the legend each kind's.
            let m = &d.marks;
            let marked = [&m.nodes, &m.edges, &m.frames]
                .into_iter()
                .flatten()
                .flatten()
                .count();
            assert_eq!(
                svg.matches("<circle class=\"mark ").count(),
                marked + m.used().len(),
                "{name} {i}"
            );
        }
    }
}

#[test]
fn each_change_is_listed_as_text_and_as_json() {
    let old = spec(&format!(
        r#""nodes":[{},{},{}],"edges":[{{"from":"a","to":"b"}},{{"from":"b","to":"c","label":"x"}}]"#,
        node("a"),
        node("b"),
        node("c")
    ));
    let new = spec(&format!(
        r#""nodes":[{},{{"id":"b","kind":"vector-store","label":"B","variant":"multi"}},{}],"edges":[{{"from":"a","to":"b","label":"y","style":"dashed"}},{{"from":"a","to":"d"}}]"#,
        node("a"),
        node("d")
    ));
    let d = diff(&old, &new);
    assert_eq!(
        d.text(),
        "~ node b \"B\": kind \"service\" \u{2192} \"vector-store\"; label \"b\" \u{2192} \"B\"; variant \"single\" \u{2192} \"multi\"\n\
         - node c \"c\"\n\
         + node d \"d\"\n\
         ~ edge a \u{2192} b: label none \u{2192} \"y\"; style \"solid\" \u{2192} \"dashed\"\n\
         - edge b \u{2192} c\n\
         + edge a \u{2192} d"
    );
    let json: serde_json::Value = serde_json::from_str(&d.json()).unwrap();
    let changes = json["changes"].as_array().unwrap();
    assert_eq!(changes.len(), d.entries.len());
    assert_eq!(
        changes[0],
        serde_json::json!({
            "change": "changed", "part": "node", "id": "b",
            "fields": {
                "kind": { "old": "service", "new": "vector-store" },
                "label": { "old": "b", "new": "B" },
                "variant": { "old": "single", "new": "multi" }
            }
        })
    );
    assert_eq!(
        changes[4],
        serde_json::json!({ "change": "removed", "part": "edge", "from": "b", "to": "c" })
    );
    let svg = draw_diff(&d, Options::default(), &NoLogos).unwrap().svg;
    assert!(svg.contains("removed c") && svg.contains("added the line from a to d"));
}

/// The title and the description are in the list, and nothing marks them.
#[test]
fn a_changed_title_is_in_the_list_alone() {
    let old = spec(&format!(r#""nodes":[{}]"#, node("a")));
    let new = Spec {
        title: "new".into(),
        ..old.clone()
    };
    let d = diff(&old, &new);
    assert_eq!(d.text(), "~ diagram: title \"t\" \u{2192} \"new\"");
    assert!(d.marks.used().is_empty());
}

/// A source, a hint, a flow and the order in the file are not changes.
#[test]
fn what_a_reader_does_not_see_is_no_change() {
    let old = spec(&format!(
        r#""nodes":[{},{}],"edges":[{{"from":"a","to":"b"}}],"flows":[{{"name":"f","steps":["a","b"]}}]"#,
        node("a"),
        node("b")
    ));
    let new = spec(&format!(
        r#""nodes":[{},{{"id":"a","kind":"service","label":"a","source":"src/a.rs"}}],"edges":[{{"from":"a","to":"b"}}],"hints":{{"first":["a"]}}"#,
        node("b")
    ));
    assert_eq!(diff(&old, &new).text(), "no change");
}

fn framed(frames: &str, a: &str, b: &str) -> Spec {
    let at = |id: &str, frame: &str| {
        if frame.is_empty() {
            node(id)
        } else {
            format!(r#"{{"id":"{id}","kind":"service","label":"{id}","frame":"{frame}"}}"#)
        }
    };
    spec(&format!(
        r#""nodes":[{},{}],"frames":[{frames}]"#,
        at("a", a),
        at("b", b)
    ))
}

const VPC: &str = r#"{"id":"vpc","label":"VPC"}"#;
const NET: &str = r#"{"id":"net","label":"Net"}"#;

/// A frame added or removed around kept nodes is one mark (Decided 9), and
/// a removed one is still drawn around them.
#[test]
fn a_frame_around_kept_nodes_is_one_mark() {
    let (bare, inside) = (framed("", "", ""), framed(VPC, "vpc", "vpc"));
    for (old, new, change) in [
        (&bare, &inside, Change::Added),
        (&inside, &bare, Change::Removed),
    ] {
        let d = diff(old, new);
        assert_eq!(d.marks.nodes, [None, None]);
        assert_eq!(d.marks.frames, [Some(change)]);
        assert_eq!(d.entries.len(), 3, "the list names the nodes too");
        assert!(
            d.spec
                .nodes
                .iter()
                .all(|n| n.frame.as_deref() == Some("vpc"))
        );
    }
}

#[test]
fn a_node_moved_between_kept_frames_is_changed() {
    let at = |a: &str| {
        let node = |id: &str, frame: &str| {
            format!(r#"{{"id":"{id}","kind":"service","label":"{id}","frame":"{frame}"}}"#)
        };
        spec(&format!(
            r#""nodes":[{},{},{}],"frames":[{VPC},{NET}]"#,
            node("a", a),
            node("b", "vpc"),
            node("c", "net")
        ))
    };
    let d = diff(&at("vpc"), &at("net"));
    assert_eq!(d.marks.nodes, [Some(Change::Changed), None, None]);
    assert_eq!(d.marks.frames, [None, None]);
}

/// A frame another took the place of has nothing left in it to draw a box
/// around: the list names it, the drawing does not.
#[test]
fn a_replaced_frame_is_in_the_list_alone() {
    let d = diff(&framed(VPC, "vpc", "vpc"), &framed(NET, "net", "net"));
    assert_eq!(d.marks.frames, [Some(Change::Added)]);
    assert!(d.text().contains("- frame vpc \"VPC\""), "{}", d.text());
    draw_diff(&d, Options::default(), &NoLogos).unwrap();
}

/// A hint that holds in each spec but not for the edges of both is left
/// out, never an error.
#[test]
fn a_hint_the_removed_edges_contradict_is_left_out() {
    let nodes = [node("a"), node("b")].join(",");
    let old = spec(&format!(
        r#""nodes":[{nodes}],"edges":[{{"from":"a","to":"b"}}]"#
    ));
    let new = spec(&format!(
        r#""nodes":[{nodes}],"hints":{{"sameLayer":[["a","b"]],"first":["a"]}}"#
    ));
    let d = diff(&old, &new);
    assert!(d.spec.hints.same_layer.is_empty());
    assert_eq!(d.spec.hints.first, ["a"]);
    draw_diff(&d, Options::default(), &NoLogos).unwrap();
}

#[test]
fn two_specs_too_large_together_are_refused() {
    let many = |prefix: &str| {
        let nodes: Vec<String> = (0..150).map(|i| node(&format!("{prefix}{i}"))).collect();
        spec(&format!(r#""nodes":[{}]"#, nodes.join(",")))
    };
    let errors = compare(&many("a"), &many("b")).unwrap_err();
    assert!(errors[0].message.contains("at most 200 nodes"));
}

/// A mark takes no room: the drawing is the one the merged spec has, and
/// taller only by the legend's row.
#[test]
fn a_mark_takes_no_room_from_the_layout() {
    let whole = example("linkshort");
    let d = diff(&without(&whole, &[4]), &whole);
    let marked = draw_diff(&d, Options::default(), &NoLogos).unwrap();
    let plain = draw_with(&d.spec, Options::default(), &NoLogos).unwrap();
    assert!((marked.width - plain.width).abs() < 0.01);
}

/// The diff of linkshort's story in design-system/samples/diff, as drawn;
/// `ARCHGRAM_BLESS=1` writes it.
#[test]
fn the_golden_diff_is_drawn_byte_for_byte() {
    let old = example("linkshort");
    let mut new = without(&old, &[4]);
    let json = r#"{"archgram":1,"title":"t","description":"d","nodes":[{"id":"clickhouse","kind":"database","label":"Click stats","frame":"data"}],"frames":[{"id":"data","label":"Data platform"}]}"#;
    let more = parse_spec(json).unwrap();
    new.nodes.extend(more.nodes);
    new.frames.extend(more.frames);
    for n in &mut new.nodes {
        if n.id == "cache" {
            n.label = "Link cache".into();
        }
        if n.id == "postgres" {
            n.frame = Some("data".into());
        }
    }
    for (from, to) in [("clicks", "clickhouse"), ("api", "clickhouse")] {
        let mut e = new.edges[0].clone();
        (e.from, e.to) = (from.into(), to.into());
        new.edges.push(e);
    }
    assert!(archgram_core::validate(&new).is_empty());
    let svg = draw_diff(&diff(&old, &new), Options::default(), &NoLogos)
        .unwrap()
        .svg;
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/linkshort.diff.svg");
    if std::env::var_os("ARCHGRAM_BLESS").is_some() {
        std::fs::write(&golden, &svg).unwrap();
    }
    let want = std::fs::read_to_string(&golden).expect("run with ARCHGRAM_BLESS=1 to write it");
    assert!(svg == want, "the drawing differs from {}", golden.display());
}
