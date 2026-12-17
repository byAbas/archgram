//! archgram's engine: a spec in, a picture out, with no I/O
//! (ARCHITECTURE.md, Bird's eye view).

pub mod color;
pub mod diff;
mod error;
pub mod font;
pub mod geometry;
pub mod layout;
pub mod logos;
mod math;
pub mod measure;
pub mod motion;
pub mod render;
pub mod sequence;
pub mod sources;
pub mod spec;
pub mod theme;
pub mod tokens;
mod validate;

pub use error::{Location, SpecError};
pub use spec::Spec;
pub use validate::{
    FORMAT_VERSION, MAX_EDGES, MAX_FRAME_DEPTH, MAX_FRAMES, MAX_ID_LENGTH, MAX_ITEMS, MAX_NODES,
    MAX_PARTICIPANTS, validate,
};

use serde::Deserialize;
use spec::{DiagramKind, Direction};

/// The widest drawing a README on GitHub shows with its text at a readable
/// size (docs/PRD.md 6.6): `direction: auto` keeps left to right within
/// it, and otherwise chooses the narrower direction.
pub const README_WIDTH: f64 = 1300.0;

/// How wide a README on GitHub shows a drawing, about: the width
/// [`README_WIDTH`] is measured against.
pub const README_SHOWN_WIDTH: f64 = 880.0;

/// The widest drawing that keeps its text readable where `spec` is shown
/// (docs/features/shown-width.md): [`README_WIDTH`] in a README, and
/// `shownWidth` scaled by the same ratio elsewhere, so the smallest text
/// shows at the size it does in a README.
#[must_use]
pub fn readable_width(spec: &Spec) -> f64 {
    spec.shown_width.map_or(README_WIDTH, |shown| {
        shown * README_WIDTH / README_SHOWN_WIDTH
    })
}

/// A drawing, with its size and the direction it was laid out in.
#[derive(Debug, Clone, PartialEq)]
pub struct Drawing {
    pub svg: String,
    pub width: f64,
    pub height: f64,
    /// Right or down: the spec's own direction, or what `auto` came to.
    pub direction: Direction,
    /// What makes its lines hard to follow (docs/features/approved-drawing.md);
    /// `None` for a sequence, whose messages run straight across.
    pub layout: Option<layout::report::Counts>,
}

/// A spec of any kind, read and checked (docs/features/diagram-kinds.md).
#[derive(Debug, Clone, PartialEq)]
pub enum Diagram {
    /// What a system is made of and what calls what; a spec that names no
    /// kind is one.
    Architecture(Spec),
    /// The messages between participants, in order.
    Sequence(sequence::Sequence),
}

impl Diagram {
    /// Every part that may name sources, with its sources, for `check`.
    #[must_use]
    pub fn owned(&self) -> Vec<sources::Owned<'_>> {
        match self {
            Diagram::Architecture(spec) => sources::owned_spec(spec),
            Diagram::Sequence(seq) => seq.owned(),
        }
    }

    /// Each `tech` that `logos` does not carry, located in the spec, with
    /// the nearest slugs suggested.
    #[must_use]
    pub fn check_logos(&self, logos: &dyn logos::Logos) -> Vec<SpecError> {
        match self {
            Diagram::Architecture(spec) => validate::logos(spec, logos),
            Diagram::Sequence(seq) => sequence::check_logos(seq, logos),
        }
    }

    /// Each card whose name only repeats the name of the logo it carries,
    /// located at its label: the logo already says which technology it is,
    /// so the name should say what it does here (docs/SPEC.md, Nodes).
    /// A warning, never a reason the spec fails.
    #[must_use]
    pub fn names_repeating_logos(&self, logos: &dyn logos::Logos) -> Vec<SpecError> {
        let cards: Vec<(String, &str, Option<&str>)> = match self {
            Diagram::Architecture(spec) => spec
                .nodes
                .iter()
                .enumerate()
                .map(|(i, n)| {
                    (
                        format!("/nodes/{i}/label"),
                        n.label.as_str(),
                        n.tech.as_deref(),
                    )
                })
                .collect(),
            Diagram::Sequence(seq) => seq
                .participants
                .iter()
                .enumerate()
                .map(|(i, p)| {
                    (
                        format!("/participants/{i}/label"),
                        p.label.as_str(),
                        p.tech.as_deref(),
                    )
                })
                .collect(),
        };
        cards
            .into_iter()
            .filter_map(|(pointer, label, tech)| {
                let tech = tech?;
                logos.path(tech)?;
                let title = logos.title(tech).unwrap_or(tech);
                repeats_logo(label, title, tech).then(|| {
                    SpecError::at(
                        pointer,
                        format!(
                            "the name \"{label}\" only repeats what its {title} logo shows; name what it does here"
                        ),
                    )
                })
            })
            .collect()
    }
}

/// Whether every word of `label` is a word of the logo's `title` or `slug`,
/// or the start of one ("Postgres" of "PostgreSQL"), or one with more
/// after it.
fn repeats_logo(label: &str, title: &str, slug: &str) -> bool {
    let words = |s: &str| -> Vec<String> {
        s.split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .map(str::to_lowercase)
            .collect()
    };
    let brand: Vec<String> = words(title).into_iter().chain(words(slug)).collect();
    let named = words(label);
    let part = |w: &String, b: &String| {
        let long = |x: &String| x.chars().count() >= 3;
        w == b || (long(w) && long(b) && (b.starts_with(w.as_str()) || w.starts_with(b.as_str())))
    };
    !named.is_empty() && named.iter().all(|w| brand.iter().any(|b| part(w, b)))
}

/// What a spec says of its kind, read before the spec itself, so the spec
/// is read as that kind, with that kind's fields. Every other field is
/// left for that reading.
#[derive(Deserialize)]
struct Probe {
    #[serde(default)]
    diagram: DiagramKind,
}

/// Reads a JSON spec of any kind and checks it: an architecture diagram,
/// or the kind its `diagram` names. Returns the diagram, or every problem
/// found: one when the text is not a well-formed spec, all of them when it
/// is well-formed but breaks the rules in docs/SPEC.md.
///
/// # Errors
///
/// The problems, each with its location in the spec.
pub fn parse(json: &str) -> Result<Diagram, Vec<SpecError>> {
    let Probe { diagram } = read(json)?;
    let (diagram, errors) = match diagram {
        DiagramKind::Architecture => {
            let spec: Spec = read(json)?;
            let errors = validate(&spec);
            (Diagram::Architecture(spec), errors)
        }
        DiagramKind::Sequence => {
            let seq: sequence::Sequence = read(json)?;
            let errors = sequence::validate(&seq);
            (Diagram::Sequence(seq), errors)
        }
    };
    if errors.is_empty() {
        Ok(diagram)
    } else {
        Err(errors)
    }
}

/// The JSON read as `T`, or the one problem that stops it, at its line and
/// column.
fn read<'a, T: Deserialize<'a>>(json: &'a str) -> Result<T, Vec<SpecError>> {
    serde_json::from_str(json).map_err(|e| {
        vec![SpecError {
            location: Location::LineColumn {
                line: e.line(),
                column: e.column(),
            },
            message: without_quoted_text(
                e.to_string().split(" at line ").next().unwrap_or_default(),
            ),
        }]
    })
}

/// Reads a JSON architecture spec and checks it, as [`parse`] does; a spec
/// of another kind is refused at its `diagram`.
///
/// # Errors
///
/// The problems, each with its location in the spec.
pub fn parse_spec(json: &str) -> Result<Spec, Vec<SpecError>> {
    match parse(json)? {
        Diagram::Architecture(spec) => Ok(spec),
        Diagram::Sequence(_) => Err(vec![SpecError::at(
            "/diagram",
            "a sequence diagram; `archgram_core::parse` reads every kind",
        )]),
    }
}

/// serde's message without a text it quotes from the input: `invalid type:
/// string "…"` names the kind of value, not the value, so a file read as a
/// spec by mistake is never printed back (SECURITY.md).
fn without_quoted_text(message: &str) -> String {
    const LEAD: &str = "invalid type: string \"";
    if let (Some(start), Some(end)) = (message.find(LEAD), message.rfind("\", expected"))
        && end + 1 >= start + LEAD.len()
    {
        return format!(
            "{}invalid type: text{}",
            &message[..start],
            &message[end + 1..]
        );
    }
    message.to_owned()
}

/// Reads, checks and draws a JSON spec of any kind: the whole pipeline.
///
/// # Errors
///
/// The spec's problems, as [`parse_spec`] reports them.
pub fn build(json: &str, options: render::Options) -> Result<String, Vec<SpecError>> {
    build_with(json, options, &logos::NoLogos)
}

/// [`build`], with technology logos drawn from `logos`; each `tech` must
/// name one of them.
///
/// # Errors
///
/// The spec's problems, as [`parse_spec`] reports them, and each `tech`
/// that `logos` does not have.
pub fn build_with(
    json: &str,
    options: render::Options,
    logos: &dyn logos::Logos,
) -> Result<String, Vec<SpecError>> {
    let diagram = parse(json)?;
    let errors = diagram.check_logos(logos);
    if !errors.is_empty() {
        return Err(errors);
    }
    match diagram {
        Diagram::Architecture(spec) => draw_with(&spec, options, logos).map(|drawing| drawing.svg),
        Diagram::Sequence(seq) => Ok(draw_sequence(&seq, options, logos).svg),
    }
}

/// Measures, lays out and draws a spec that has passed validation.
///
/// # Errors
///
/// Layout hints that contradict the edges.
pub fn draw(spec: &Spec, options: render::Options) -> Result<String, Vec<SpecError>> {
    draw_with(spec, options, &logos::NoLogos).map(|drawing| drawing.svg)
}

/// [`draw`], with technology logos drawn from `logos` where a node names
/// one it has, and with the drawing's size and direction.
///
/// # Errors
///
/// Layout hints that contradict the edges.
pub fn draw_with(
    spec: &Spec,
    options: render::Options,
    logos: &dyn logos::Logos,
) -> Result<Drawing, Vec<SpecError>> {
    let (spec, placement) = fit(spec, None, options, logos)?;
    let scene = render::scene(&spec, &placement, options, logos);
    Ok(Drawing {
        svg: render::svg::write(&scene),
        width: scene.width,
        height: scene.height,
        direction: spec.direction,
        layout: Some(layout::report::count(&spec, &placement)),
    })
}

/// The spec laid out in its direction, `auto` decided (docs/SPEC.md, Top
/// level): left to right when the drawing is no wider than
/// [`readable_width`], and otherwise the narrower of the two directions, so
/// a wide, shallow diagram does not turn wider still. The spec returned
/// names the direction it was laid out in, so layout only ever sees right
/// or down.
fn fit(
    spec: &Spec,
    marks: Option<&diff::Marks>,
    options: render::Options,
    logos: &dyn logos::Logos,
) -> Result<(Spec, layout::Placement), Vec<SpecError>> {
    let sizes = measure::card_sizes_with(spec, logos);
    let lay = |direction| {
        let spec = Spec {
            direction,
            ..spec.clone()
        };
        let placement = layout::place_marked(&spec, &sizes, marks)?;
        Ok((spec, placement))
    };
    if spec.direction != Direction::Auto {
        return lay(spec.direction);
    }
    let width = |(spec, placement): &(Spec, layout::Placement)| {
        render::scene(spec, placement, options, logos).width
    };
    let right = lay(Direction::Right)?;
    if width(&right) <= readable_width(spec) {
        return Ok(right);
    }
    let down = lay(Direction::Down)?;
    Ok(if width(&down) < width(&right) {
        down
    } else {
        right
    })
}

/// Draws what a change did: both specs' parts in one layout, each that was
/// added, removed or changed with its mark (docs/features/diff.md).
///
/// # Errors
///
/// Layout hints that contradict the edges; [`diff::compare`] leaves none.
pub fn draw_diff(
    diff: &diff::Diff,
    options: render::Options,
    logos: &dyn logos::Logos,
) -> Result<Drawing, Vec<SpecError>> {
    let marks = Some(&diff.marks);
    let (spec, placement) = fit(&diff.spec, marks, options, logos)?;
    let mut scene = render::scene_marked(&spec, &placement, marks, options, logos);
    scene.description = diff.description();
    Ok(Drawing {
        svg: render::svg::write(&scene),
        width: scene.width,
        height: scene.height,
        direction: spec.direction,
        layout: Some(layout::report::count(&spec, &placement)),
    })
}

/// The spec laid out once and drawn twice, light then dark, each file with
/// one theme only: for a page that chooses one per reader, such as GitHub's
/// `<picture>` with `prefers-color-scheme` sources.
///
/// # Errors
///
/// Layout hints that contradict the edges.
pub fn draw_themes(
    spec: &Spec,
    options: render::Options,
    logos: &dyn logos::Logos,
) -> Result<(Drawing, Drawing), Vec<SpecError>> {
    let (spec, placement) = fit(spec, None, options, logos)?;
    let theme = |mode| {
        let scene = render::scene(
            &spec,
            &placement,
            render::Options { mode, ..options },
            logos,
        );
        Drawing {
            svg: render::svg::write(&scene),
            width: scene.width,
            height: scene.height,
            direction: spec.direction,
            layout: Some(layout::report::count(&spec, &placement)),
        }
    };
    Ok((theme(render::Mode::Light), theme(render::Mode::Dark)))
}

/// Lays out and draws a sequence that has passed validation, top to
/// bottom, as time runs (docs/features/sequence.md).
///
/// # Panics
///
/// When `seq` has not passed validation: a message names a participant
/// that does not exist, or a reply answers no call ([`parse`] checks both).
#[must_use]
pub fn draw_sequence(
    seq: &sequence::Sequence,
    options: render::Options,
    logos: &dyn logos::Logos,
) -> Drawing {
    let layout = layout::sequence::place(seq, logos);
    let scene = render::sequence::scene(seq, &layout, options, logos);
    Drawing {
        svg: render::svg::write(&scene),
        width: scene.width,
        height: scene.height,
        direction: Direction::Down,
        layout: None,
    }
}

/// [`draw_sequence`] once laid out and drawn twice, light then dark, each
/// file with one theme only, as [`draw_themes`].
///
/// # Panics
///
/// As [`draw_sequence`].
#[must_use]
pub fn draw_sequence_themes(
    seq: &sequence::Sequence,
    options: render::Options,
    logos: &dyn logos::Logos,
) -> (Drawing, Drawing) {
    let layout = layout::sequence::place(seq, logos);
    let theme = |mode| {
        let scene =
            render::sequence::scene(seq, &layout, render::Options { mode, ..options }, logos);
        Drawing {
            svg: render::svg::write(&scene),
            width: scene.width,
            height: scene.height,
            direction: Direction::Down,
            layout: None,
        }
    };
    (theme(render::Mode::Light), theme(render::Mode::Dark))
}

/// Each `tech` that `logos` does not have, located in the spec, with the
/// nearest slugs suggested. Empty when `logos` has none at all.
#[must_use]
pub fn check_logos(spec: &Spec, logos: &dyn logos::Logos) -> Vec<SpecError> {
    validate::logos(spec, logos)
}

/// The characters in a sequence's text that the embedded font does not
/// have, in order and without repeats, as [`uncovered_characters`].
///
/// # Panics
///
/// As [`draw_sequence`].
#[must_use]
pub fn uncovered_sequence_characters(
    seq: &sequence::Sequence,
    logos: &dyn logos::Logos,
) -> Vec<char> {
    let layout = layout::sequence::place(seq, logos);
    uncovered(render::sequence::text_runs(&layout, logos))
}

/// The characters of `runs` the embedded fonts do not have, each in the
/// face it is set in, in order and without repeats.
fn uncovered(runs: impl IntoIterator<Item = ((font::Family, u16), String)>) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    for ((family, weight), text) in runs {
        for c in font::uncovered(&text, family, weight) {
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    out
}

/// The characters in the spec's text that the embedded font does not have,
/// in order and without repeats. They are drawn in the reader's font.
#[must_use]
pub fn uncovered_characters(spec: &Spec, logos: &dyn logos::Logos) -> Vec<char> {
    uncovered(
        measure::text_runs_with(spec, logos)
            .into_iter()
            .map(|(w, t)| ((font::Family::Sans, w), t.into_owned())),
    )
}

#[cfg(test)]
mod tests {
    use super::repeats_logo;

    #[test]
    fn a_name_that_only_repeats_its_logo_is_found() {
        assert!(repeats_logo("Stripe", "Stripe", "stripe"));
        assert!(repeats_logo("Postgres", "PostgreSQL", "postgresql"));
        assert!(repeats_logo("Gemini", "Google Gemini", "googlegemini"));
        assert!(repeats_logo("Traefik", "Traefik Proxy", "traefikproxy"));
    }

    #[test]
    fn a_name_that_says_more_than_its_logo_is_not() {
        assert!(!repeats_logo("Payments", "Stripe", "stripe"));
        assert!(!repeats_logo("lib/payments/stripe.ts", "Stripe", "stripe"));
        assert!(!repeats_logo(
            "Gemini embedding",
            "Google Gemini",
            "googlegemini"
        ));
        assert!(!repeats_logo("API", "FastAPI", "fastapi"));
        assert!(
            !repeats_logo("Google", "Go", "go"),
            "a short word is no start"
        );
        assert!(!repeats_logo("", "Stripe", "stripe"));
    }
}
