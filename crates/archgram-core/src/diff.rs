//! What a change does to the architecture (docs/features/diff.md): two
//! specs compared part by part, and merged into one that holds the parts
//! of both, so one layout draws them all.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use serde_json::{Map, Value, json};

use crate::error::{Location, SpecError};
use crate::spec::{Edge, Frame, Hints, Node, Spec, Still};

/// What a change did to a part.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Change {
    Removed,
    Changed,
    Added,
}

impl Change {
    /// The word for it, which is also the class its marks take.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Change::Added => "added",
            Change::Removed => "removed",
            Change::Changed => "changed",
        }
    }

    /// The sign the text prints it with.
    fn sign(self) -> char {
        match self {
            Change::Added => '+',
            Change::Removed => '-',
            Change::Changed => '~',
        }
    }
}

/// The part a change is of, by what pairs it between the two specs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Part {
    /// The spec itself: its title and description.
    Diagram,
    Node {
        id: String,
        label: String,
    },
    Frame {
        id: String,
        label: String,
    },
    Edge {
        from: String,
        to: String,
    },
}

/// One field of a changed part: its value before and after, `None` where
/// the spec leaves it out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    pub name: &'static str,
    pub old: Option<String>,
    pub new: Option<String>,
}

/// One change, as the list gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub change: Change,
    pub part: Part,
    /// What changed of it; empty for a part added or removed.
    pub fields: Vec<Field>,
}

/// The mark each part of the merged spec carries, in its order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marks {
    pub nodes: Vec<Option<Change>>,
    pub edges: Vec<Option<Change>>,
    pub frames: Vec<Option<Change>>,
}

impl Marks {
    /// The marks the drawing uses, in the legend's order.
    #[must_use]
    pub fn used(&self) -> Vec<Change> {
        let all = || self.nodes.iter().chain(&self.edges).chain(&self.frames);
        [Change::Added, Change::Removed, Change::Changed]
            .into_iter()
            .filter(|c| all().any(|m| *m == Some(*c)))
            .collect()
    }
}

/// Two specs compared.
#[derive(Debug, Clone, PartialEq)]
pub struct Diff {
    /// The parts of both: the new spec's, in its order, each removed part
    /// after the one it followed in the old.
    pub spec: Spec,
    pub marks: Marks,
    /// Every change: the title and description, then the nodes, frames and
    /// edges, in the merged spec's order.
    pub entries: Vec<Entry>,
}

/// Compares two architecture specs that have passed validation.
///
/// # Errors
///
/// The two together hold more than one drawing may (docs/SPEC.md,
/// Validation).
pub fn compare(old: &Spec, new: &Spec) -> Result<Diff, Vec<SpecError>> {
    let mut entries = Vec::new();
    let mut top = Vec::new();
    field(&mut top, "title", Some(&old.title), Some(&new.title));
    field(
        &mut top,
        "description",
        Some(&old.description),
        Some(&new.description),
    );
    if !top.is_empty() {
        entries.push(Entry {
            change: Change::Changed,
            part: Part::Diagram,
            fields: top,
        });
    }
    let (nodes, node_marks) = compare_nodes(old, new, &mut entries);
    let (frames, frame_marks) = compare_frames(old, new, &mut entries);
    let (edges, edge_marks) = compare_edges(old, new, &mut entries);
    let mut spec = Spec {
        nodes,
        frames,
        edges,
        // A diff is a still image: no flow plays in it.
        flows: Vec::new(),
        still: Still::None,
        hints: hints(old, new),
        ..new.clone()
    };
    let mut marks = Marks {
        nodes: node_marks,
        edges: edge_marks,
        frames: frame_marks,
    };
    drop_empty_frames(&mut spec, &mut marks);
    settle(&mut spec)?;
    Ok(Diff {
        spec,
        marks,
        entries,
    })
}

/// The nodes of both specs and each one's mark; each change to `entries`.
fn compare_nodes(
    old: &Spec,
    new: &Spec,
    entries: &mut Vec<Entry>,
) -> (Vec<Node>, Vec<Option<Change>>) {
    let around = Around { old, new };
    merged(&old.nodes, &new.nodes, |a, b| a.id == b.id)
        .into_iter()
        .map(|pair| {
            let mut node = pair.drawn().clone();
            let fields = pair.fields(node_fields);
            let mut mark = pair.change(&fields);
            if let Pair::Both(a, b) = pair {
                let (was, is) = (a.frame.as_deref(), b.frame.as_deref());
                node.frame = around.drawn(was, is);
                if around.only(&fields, "frame", was, is) {
                    mark = None;
                }
            }
            entries.extend(pair.change(&fields).map(|change| Entry {
                change,
                part: Part::Node {
                    id: node.id.clone(),
                    label: node.label.clone(),
                },
                fields,
            }));
            (node, mark)
        })
        .unzip()
}

/// [`compare_nodes`], for the frames.
fn compare_frames(
    old: &Spec,
    new: &Spec,
    entries: &mut Vec<Entry>,
) -> (Vec<Frame>, Vec<Option<Change>>) {
    let around = Around { old, new };
    merged(&old.frames, &new.frames, |a, b| a.id == b.id)
        .into_iter()
        .map(|pair| {
            let mut frame = pair.drawn().clone();
            let fields = pair.fields(frame_fields);
            let mut mark = pair.change(&fields);
            if let Pair::Both(a, b) = pair {
                let (was, is) = (a.parent.as_deref(), b.parent.as_deref());
                frame.parent = around.drawn(was, is);
                if around.only(&fields, "parent", was, is) {
                    mark = None;
                }
            }
            entries.extend(pair.change(&fields).map(|change| Entry {
                change,
                part: Part::Frame {
                    id: frame.id.clone(),
                    label: frame.label.clone(),
                },
                fields,
            }));
            (frame, mark)
        })
        .unzip()
}

/// [`compare_nodes`], for the edges, paired by the nodes they join.
fn compare_edges(
    old: &Spec,
    new: &Spec,
    entries: &mut Vec<Entry>,
) -> (Vec<Edge>, Vec<Option<Change>>) {
    merged(&old.edges, &new.edges, same_edge)
        .into_iter()
        .map(|pair| {
            let edge = pair.drawn().clone();
            let fields = pair.fields(edge_fields);
            let mark = pair.change(&fields);
            entries.extend(mark.map(|change| Entry {
                change,
                part: Part::Edge {
                    from: edge.from.clone(),
                    to: edge.to.clone(),
                },
                fields,
            }));
            (edge, mark)
        })
        .unzip()
}

/// A part as the two specs have it.
#[derive(Clone, Copy)]
enum Pair<'a, T> {
    Old(&'a T),
    New(&'a T),
    Both(&'a T, &'a T),
}

impl<'a, T> Pair<'a, T> {
    /// The part the drawing shows: as the new spec has it, else the old.
    fn drawn(&self) -> &'a T {
        match *self {
            Pair::Old(a) => a,
            Pair::New(b) | Pair::Both(_, b) => b,
        }
    }

    /// What differs of a part both have.
    fn fields(&self, compare: impl Fn(&T, &T) -> Vec<Field>) -> Vec<Field> {
        match *self {
            Pair::Both(a, b) => compare(a, b),
            Pair::Old(_) | Pair::New(_) => Vec::new(),
        }
    }

    fn change(&self, fields: &[Field]) -> Option<Change> {
        match self {
            Pair::Old(_) => Some(Change::Removed),
            Pair::New(_) => Some(Change::Added),
            Pair::Both(..) => (!fields.is_empty()).then_some(Change::Changed),
        }
    }
}

fn same_edge(a: &Edge, b: &Edge) -> bool {
    a.from == b.from && a.to == b.to
}

/// The parts of both lists: the new list's order, with each part only the
/// old one has after the part it followed there, or first when it followed
/// none.
fn merged<'a, T>(old: &'a [T], new: &'a [T], same: impl Fn(&T, &T) -> bool) -> Vec<Pair<'a, T>> {
    let mut out: Vec<Pair<T>> = new
        .iter()
        .map(|b| match old.iter().find(|a| same(a, b)) {
            Some(a) => Pair::Both(a, b),
            None => Pair::New(b),
        })
        .collect();
    let mut follows = 0;
    for a in old {
        // Every part of the old list before this one is already there.
        if let Some(at) = out.iter().position(|p| same(p.drawn(), a)) {
            follows = at + 1;
        } else {
            out.insert(follows, Pair::Old(a));
            follows += 1;
        }
    }
    out
}

/// Adds the field when its value differs.
fn field(out: &mut Vec<Field>, name: &'static str, old: Option<&str>, new: Option<&str>) {
    if old != new {
        out.push(Field {
            name,
            old: old.map(str::to_owned),
            new: new.map(str::to_owned),
        });
    }
}

/// A value as the spec writes it, such as `vector-store`.
fn written(value: impl serde::Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(Value::String(text)) => text,
        _ => String::new(),
    }
}

fn node_fields(a: &Node, b: &Node) -> Vec<Field> {
    let mut out = Vec::new();
    let kinds = (written(a.kind), written(b.kind));
    let variants = (written(a.variant), written(b.variant));
    field(&mut out, "kind", Some(&kinds.0), Some(&kinds.1));
    field(&mut out, "label", Some(&a.label), Some(&b.label));
    field(&mut out, "note", a.note.as_deref(), b.note.as_deref());
    field(&mut out, "tech", a.tech.as_deref(), b.tech.as_deref());
    field(&mut out, "variant", Some(&variants.0), Some(&variants.1));
    field(&mut out, "frame", a.frame.as_deref(), b.frame.as_deref());
    out
}

fn frame_fields(a: &Frame, b: &Frame) -> Vec<Field> {
    let mut out = Vec::new();
    field(&mut out, "label", Some(&a.label), Some(&b.label));
    field(&mut out, "parent", a.parent.as_deref(), b.parent.as_deref());
    out
}

fn edge_fields(a: &Edge, b: &Edge) -> Vec<Field> {
    let mut out = Vec::new();
    let styles = (written(a.style), written(b.style));
    field(&mut out, "label", a.label.as_deref(), b.label.as_deref());
    field(&mut out, "style", Some(&styles.0), Some(&styles.1));
    out
}

/// The frames around a part in each spec.
struct Around<'a> {
    old: &'a Spec,
    new: &'a Spec,
}

impl<'a> Around<'a> {
    /// The nearest frame from `at` outwards that both specs have.
    fn kept(of: &'a Spec, other: &Spec, mut at: Option<&'a str>) -> Option<&'a str> {
        while let Some(id) = at {
            if other.frames.iter().any(|f| f.id == id) {
                return Some(id);
            }
            at = of
                .frames
                .iter()
                .find(|f| f.id == id)
                .and_then(|f| f.parent.as_deref());
        }
        None
    }

    /// Whether the part is where it was but for frames the change added or
    /// removed around it.
    fn still_there(&self, old: Option<&'a str>, new: Option<&'a str>) -> bool {
        Self::kept(self.old, self.new, old) == Self::kept(self.new, self.old, new)
    }

    /// Whether `name`, the frame around the part, is all that changed of
    /// it, and only by a frame added or removed, whose own mark shows it
    /// (docs/features/diff.md, Decided 9).
    fn only(
        &self,
        fields: &[Field],
        name: &str,
        old: Option<&'a str>,
        new: Option<&'a str>,
    ) -> bool {
        fields.iter().all(|f| f.name == name) && self.still_there(old, new)
    }

    /// The frame the part is drawn in: the new spec's, or the one the
    /// change removed from around it, so that frame still holds it.
    fn drawn(&self, old: Option<&'a str>, new: Option<&'a str>) -> Option<String> {
        let has = |s: &Spec, id: &str| s.frames.iter().any(|f| f.id == id);
        let removed = old.is_some_and(|id| !has(self.new, id));
        let added = new.is_some_and(|id| !has(self.old, id));
        let around = if removed && !added && self.still_there(old, new) {
            old
        } else {
            new
        };
        around.map(str::to_owned)
    }
}

/// Leaves out of the drawing each removed frame nothing is left in, such as
/// one another frame took the place of: it has no box, and the list alone
/// names it.
fn drop_empty_frames(spec: &mut Spec, marks: &mut Marks) {
    loop {
        let held: BTreeSet<String> = spec
            .nodes
            .iter()
            .filter_map(|n| n.frame.clone())
            .chain(spec.frames.iter().filter_map(|f| f.parent.clone()))
            .collect();
        let Some(i) = spec.frames.iter().position(|f| !held.contains(&f.id)) else {
            return;
        };
        spec.frames.remove(i);
        marks.frames.remove(i);
    }
}

/// The new spec's hints, with each removed node put into the one the old
/// spec's hint became, after the node it followed there.
fn hints(old: &Spec, new: &Spec) -> Hints {
    let gone = |id: &String| !new.nodes.iter().any(|n| n.id == *id);
    let put_back = |before: &[String], after: &mut Vec<String>| {
        for (i, id) in before.iter().enumerate() {
            if !gone(id) || after.contains(id) {
                continue;
            }
            let at = before[..i]
                .iter()
                .rev()
                .find_map(|p| after.iter().position(|x| x == p))
                .map_or(0, |p| p + 1);
            after.insert(at, id.clone());
        }
    };
    let groups = |before: &[Vec<String>], after: &[Vec<String>]| {
        let mut out = after.to_vec();
        for group in before {
            match out
                .iter_mut()
                .find(|g| g.iter().any(|id| group.contains(id)))
            {
                Some(g) => put_back(group, g),
                None if group.iter().all(gone) => out.push(group.clone()),
                None => {}
            }
        }
        out
    };
    let mut out = new.hints.clone();
    put_back(&old.hints.first, &mut out.first);
    put_back(&old.hints.last, &mut out.last);
    out.same_layer = groups(&old.hints.same_layer, &out.same_layer);
    out.order = groups(&old.hints.order, &out.order);
    out
}

/// Holds the merged spec to what a spec may be. A hint that held for one
/// spec may contradict the edges of both; the drawing goes without it. What
/// is left is a drawing too large.
fn settle(spec: &mut Spec) -> Result<(), Vec<SpecError>> {
    loop {
        let errors = crate::validate(spec);
        if errors.is_empty() {
            return Ok(());
        }
        let hint = errors.iter().find_map(|e| match &e.location {
            Location::Pointer(p) => p.strip_prefix("/hints"),
            Location::LineColumn { .. } => None,
        });
        let Some(hint) = hint else {
            return Err(errors);
        };
        let mut path = hint.trim_start_matches('/').split('/');
        let list = path.next().unwrap_or_default();
        let at: Option<usize> = path.next().and_then(|i| i.parse().ok());
        let h = &mut spec.hints;
        let dropped = match (list, at) {
            ("first", Some(i)) if i < h.first.len() => {
                h.first.remove(i);
                true
            }
            ("last", Some(i)) if i < h.last.len() => {
                h.last.remove(i);
                true
            }
            ("sameLayer", Some(i)) if i < h.same_layer.len() => {
                h.same_layer.remove(i);
                true
            }
            ("order", Some(i)) if i < h.order.len() => {
                h.order.remove(i);
                true
            }
            _ => false,
        };
        if !dropped {
            spec.hints = Hints::default();
        }
    }
}

impl Entry {
    /// The change on one line: `+ node cache "URL cache"`.
    #[must_use]
    pub fn line(&self) -> String {
        let mut out = format!("{} ", self.change.sign());
        match &self.part {
            Part::Diagram => out.push_str("diagram"),
            Part::Node { id, label } => {
                let _ = write!(out, "node {id} \"{label}\"");
            }
            Part::Frame { id, label } => {
                let _ = write!(out, "frame {id} \"{label}\"");
            }
            Part::Edge { from, to } => {
                let _ = write!(out, "edge {from} \u{2192} {to}");
            }
        }
        for (i, f) in self.fields.iter().enumerate() {
            let value = |v: &Option<String>| {
                v.as_ref()
                    .map_or_else(|| "none".to_owned(), |v| format!("\"{v}\""))
            };
            let _ = write!(
                out,
                "{} {} {} \u{2192} {}",
                if i == 0 { ":" } else { ";" },
                f.name,
                value(&f.old),
                value(&f.new)
            );
        }
        out
    }

    fn json(&self) -> Value {
        let mut out = Map::new();
        out.insert("change".into(), self.change.name().into());
        let part = match &self.part {
            Part::Diagram => "diagram",
            Part::Node { id, .. } => {
                out.insert("id".into(), id.as_str().into());
                "node"
            }
            Part::Frame { id, .. } => {
                out.insert("id".into(), id.as_str().into());
                "frame"
            }
            Part::Edge { from, to } => {
                out.insert("from".into(), from.as_str().into());
                out.insert("to".into(), to.as_str().into());
                "edge"
            }
        };
        out.insert("part".into(), part.into());
        if !self.fields.is_empty() {
            let fields: Map<String, Value> = self
                .fields
                .iter()
                .map(|f| (f.name.to_owned(), json!({ "old": f.old, "new": f.new })))
                .collect();
            out.insert("fields".into(), fields.into());
        }
        out.into()
    }

    /// The change in words, for a screen reader.
    fn words(&self) -> String {
        let name = match &self.part {
            Part::Diagram => "the diagram".to_owned(),
            Part::Node { label, .. } => label.clone(),
            Part::Frame { label, .. } => format!("the boundary {label}"),
            Part::Edge { from, to } => format!("the line from {from} to {to}"),
        };
        let fields: Vec<String> = self
            .fields
            .iter()
            .map(|f| {
                format!(
                    "{} from {} to {}",
                    f.name,
                    f.old.as_deref().unwrap_or("none"),
                    f.new.as_deref().unwrap_or("none")
                )
            })
            .collect();
        if fields.is_empty() {
            format!("{} {name}", self.change.name())
        } else {
            format!("{} {name}, {}", self.change.name(), fields.join(", "))
        }
    }
}

impl Diff {
    /// The changes, one on a line, or that there are none.
    #[must_use]
    pub fn text(&self) -> String {
        if self.entries.is_empty() {
            return "no change".into();
        }
        self.entries
            .iter()
            .map(Entry::line)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// The changes as one JSON document.
    ///
    /// # Panics
    ///
    /// Never: the document holds only texts.
    #[must_use]
    pub fn json(&self) -> String {
        let changes: Vec<Value> = self.entries.iter().map(Entry::json).collect();
        let text = serde_json::to_string_pretty(&json!({ "changes": changes }));
        // serde_json leaves these control characters as they are; escaped,
        // none can drive a terminal, and the document means the same.
        text.expect("only texts")
            .chars()
            .map(|c| match c {
                '\u{7f}'..='\u{9f}' => format!("\\u{:04x}", u32::from(c)),
                _ => c.to_string(),
            })
            .collect()
    }

    /// The changes in words, after the new spec's own description.
    pub(crate) fn description(&self) -> String {
        let of = |part: &str| {
            self.spec
                .nodes
                .iter()
                .find(|n| n.id == part)
                .map_or_else(|| part.to_owned(), |n| n.label.clone())
        };
        let changes: Vec<String> = self
            .entries
            .iter()
            .filter(|e| e.part != Part::Diagram)
            .map(|e| match &e.part {
                Part::Edge { from, to } => Entry {
                    part: Part::Edge {
                        from: of(from),
                        to: of(to),
                    },
                    ..e.clone()
                }
                .words(),
                _ => e.words(),
            })
            .collect();
        let said = self.spec.description.trim();
        if changes.is_empty() {
            format!("{said} No part changed.")
        } else {
            format!("{said} Changes: {}.", changes.join("; "))
        }
    }
}
