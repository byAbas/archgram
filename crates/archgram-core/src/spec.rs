//! The spec types: what a diagram is made of (docs/SPEC.md). Deserialised
//! from JSON with unknown fields refused, so a misspelt field is an error
//! instead of a silent default.

use std::fmt;

use serde::de::{self, Deserializer, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};

/// A whole diagram.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
// Each bool is a switch the spec format itself holds (`legend`, `glow`,
// `credit`, `heading`), read as written.
#[allow(clippy::struct_excessive_bools)]
pub struct Spec {
    /// The spec format's version. Only `1` exists.
    pub archgram: u32,
    /// The kind of diagram: an architecture diagram, this type, unless the
    /// spec says otherwise (docs/features/diagram-kinds.md).
    #[serde(default)]
    pub diagram: DiagramKind,
    /// The diagram's name, written as the SVG's `<title>`.
    pub title: String,
    /// The whole diagram in prose, written as the SVG's `<desc>`.
    pub description: String,
    /// One line shown under the visible title (docs/SPEC.md, Top level).
    #[serde(default)]
    pub subtitle: Option<String>,
    /// Whether the drawing shows its title, and the subtitle, above it.
    #[serde(default = "default_true")]
    pub heading: bool,
    #[serde(default)]
    pub direction: Direction,
    /// How wide the diagram is shown, in CSS pixels; a README on GitHub
    /// when absent ([`crate::readable_width`]).
    #[serde(default, rename = "shownWidth")]
    pub shown_width: Option<f64>,
    #[serde(default)]
    pub card: CardStyle,
    #[serde(default)]
    pub logo: LogoPlace,
    #[serde(default = "default_palette")]
    pub palette: String,
    #[serde(default = "default_true")]
    pub legend: bool,
    /// How a flow's signal is drawn along the lines (DESIGN.md, Components: Signal).
    #[serde(default)]
    pub signal: SignalStyle,
    /// What the still image shows of the flows, where nothing moves.
    #[serde(default)]
    pub still: Still,
    /// How a lit card's border is drawn (DESIGN.md, Components: Signal).
    #[serde(default)]
    pub border: BorderStyle,
    /// How a refused card waits for a flow to pass it (DESIGN.md,
    /// Components: Refusal).
    #[serde(default)]
    pub wait: Wait,
    /// Whether a signal glows, in the styles that have a glow (DESIGN.md,
    /// Components: Signal).
    #[serde(default = "default_true")]
    pub glow: bool,
    /// Whether a small "by archgram" sits in the drawing's bottom-right
    /// corner (DESIGN.md, Components: Credit).
    #[serde(default = "default_true")]
    pub credit: bool,
    pub nodes: Vec<Node>,
    #[serde(default)]
    pub frames: Vec<Frame>,
    #[serde(default)]
    pub edges: Vec<Edge>,
    #[serde(default)]
    pub flows: Vec<Flow>,
    #[serde(default)]
    pub hints: Hints,
}

impl Spec {
    /// A flow in words, its steps' labels in order: `A → B, C → D`, a
    /// branch's nodes joined by commas, and `, refused at D` when a step
    /// refuses it. For a screen reader, which sees no motion, and for the
    /// still image's legend.
    #[must_use]
    pub fn flow_words(&self, flow: &Flow) -> String {
        let label = |id: &str| -> String {
            self.nodes
                .iter()
                .find(|n| n.id == id)
                .map_or_else(|| id.to_owned(), |n| n.label.clone())
        };
        let steps = flow
            .steps
            .iter()
            .map(|s| {
                s.nodes()
                    .iter()
                    .map(|id| label(id))
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .collect::<Vec<_>>()
            .join(" \u{2192} ");
        match &flow.stop {
            Some(id) => format!("{steps}, refused at {}", label(id)),
            None => steps,
        }
    }
}

pub(crate) fn default_palette() -> String {
    "mono".to_owned()
}

pub(crate) fn default_true() -> bool {
    true
}

/// The kind of diagram a spec is (docs/SPEC.md, Top level): what it is
/// made of and what calls what, or the order of the messages between its
/// participants ([`crate::sequence`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum DiagramKind {
    #[default]
    Architecture,
    Sequence,
}

impl DiagramKind {
    /// Every kind this archgram draws, in the order `archgram spec --kinds`
    /// prints them. A test holds it to the kinds a spec may name, so a kind
    /// cannot be drawn without being listed.
    pub const ALL: [DiagramKind; 2] = [DiagramKind::Architecture, DiagramKind::Sequence];

    /// The visible title of a diagram of this kind named `title`:
    /// "Architecture diagram of Online Boutique" (docs/SPEC.md, Top level).
    #[must_use]
    pub fn heading(self, title: &str) -> String {
        let kind = match self {
            DiagramKind::Architecture => "Architecture",
            DiagramKind::Sequence => "Sequence",
        };
        format!("{kind} diagram of {}", title.trim())
    }

    /// The value a spec's `diagram` takes for this kind.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            DiagramKind::Architecture => "architecture",
            DiagramKind::Sequence => "sequence",
        }
    }

    /// The question a reader asks that this kind answers
    /// (docs/features/diagram-kinds.md, Choosing the kind).
    #[must_use]
    pub fn question(self) -> &'static str {
        match self {
            DiagramKind::Architecture => "What is it made of, and what calls what?",
            DiagramKind::Sequence => {
                "In what order do the parts call each other for one request, and what comes back?"
            }
        }
    }

    /// The section of docs/SPEC.md that holds this kind's format, by the
    /// name `archgram spec --section` takes. An architecture's fields begin
    /// in Top level and go on through Hints.
    #[must_use]
    pub fn section(self) -> &'static str {
        match self {
            DiagramKind::Architecture => "top-level",
            DiagramKind::Sequence => "sequence",
        }
    }
}

/// The direction the flow runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    #[default]
    Right,
    Down,
    /// Right while it fits [`crate::readable_width`], and otherwise the
    /// narrower of right and down; decided before layout
    /// ([`crate::draw_with`]).
    Auto,
}

/// The card style every node in the diagram uses (DESIGN.md, Layout).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CardStyle {
    #[default]
    Horizontal,
    Vertical,
}

/// Where a technology logo goes (DESIGN.md, Components: Technology logo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LogoPlace {
    #[default]
    Corner,
    Chip,
    /// Leading the card's second line, before its kind.
    Inline,
    /// In the badge, in place of the kind's icon.
    Icon,
}

/// How a flow's signal is drawn along the lines (DESIGN.md, Components:
/// Signal). Every style keeps the same timing; only the mark differs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SignalStyle {
    /// The line fills with colour from its start to its end.
    #[default]
    Wire,
    /// A glowing spark with a bright trail.
    Spark,
    /// A spark whose whole line flickers.
    Arc,
    /// A dot with a long tail that thins and fades.
    Comet,
    /// A plain dot in a soft ring.
    Dot,
    /// A dot sending out rings.
    Pulse,
    /// Dashes flowing along the line behind a dot.
    Current,
}

/// How a lit card's border is drawn from the arrow that reaches it
/// (DESIGN.md, Components: Signal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BorderStyle {
    /// Both ways round, a dot riding each growing end.
    #[default]
    Spark,
    /// Drawn both ways round, then draining toward the arrow that leaves.
    Drain,
    /// Once round, clockwise from the arrowhead.
    Ring,
    /// Drawn both ways round, then fading while the card is lit.
    Afterglow,
}

/// How a refused card waits for a later flow to pass it (DESIGN.md,
/// Components: Refusal).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Wait {
    /// Its refusal border stays as drawn.
    #[default]
    Solid,
    /// Its refusal border marches round it as dashes.
    Pending,
}

/// What the still image shows of the flows: the picture where nothing moves,
/// as a PNG or under `prefers-reduced-motion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Still {
    /// Nothing: the diagram alone.
    #[default]
    None,
    /// Each flow as a line of text under the legend.
    Legend,
    /// Each step's number on the lines the flows take.
    Numbers,
}

/// One thing in the system.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Node {
    pub id: String,
    pub kind: Kind,
    pub label: String,
    #[serde(default)]
    pub note: Option<String>,
    /// A Simple Icons slug naming the node's technology.
    #[serde(default)]
    pub tech: Option<String>,
    #[serde(default)]
    pub variant: Variant,
    /// The id of the frame the node sits in.
    #[serde(default)]
    pub frame: Option<String>,
    /// What backs the node, its code or its document (docs/SPEC.md,
    /// Sources). Never drawn.
    #[serde(default)]
    pub source: Option<Sources>,
}

/// What a node is. Decides its icon and its category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Service,
    /// Authentication and authorisation, as a service of its own: an auth
    /// service, an identity provider.
    Auth,
    Database,
    Queue,
    Cache,
    Storage,
    Users,
    /// A large language model: one that writes text.
    Llm,
    Model,
    VectorStore,
    Tool,
    Agent,
    File,
    Script,
    Generated,
    Check,
    Browser,
    Mobile,
    Desktop,
}

/// The family a kind belongs to; it decides the hue of the icon's lines.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Core,
    Ai,
    Build,
    Client,
}

impl Kind {
    /// The kind's name in the legend, beside its icon.
    #[must_use]
    pub fn legend_name(self) -> &'static str {
        match self {
            Kind::Service => "Service",
            Kind::Auth => "Auth",
            Kind::Database => "Database",
            Kind::Queue => "Queue",
            Kind::Cache => "Cache",
            Kind::Storage => "Storage",
            Kind::Users => "Users",
            Kind::Llm => "LLM",
            Kind::Model => "AI model",
            Kind::VectorStore => "Vector store",
            Kind::Tool => "Tool",
            Kind::Agent => "Agent",
            Kind::File => "File",
            Kind::Script => "Script",
            Kind::Generated => "Generated",
            Kind::Check => "Validator",
            Kind::Browser => "Browser",
            Kind::Mobile => "Mobile app",
            Kind::Desktop => "Desktop app",
        }
    }

    /// The kind's category (DESIGN.md, Components: Node card).
    #[must_use]
    pub fn category(self) -> Category {
        match self {
            Kind::Service
            | Kind::Auth
            | Kind::Database
            | Kind::Queue
            | Kind::Cache
            | Kind::Storage
            | Kind::Users => Category::Core,
            Kind::Llm | Kind::Model | Kind::VectorStore | Kind::Tool | Kind::Agent => Category::Ai,
            Kind::File | Kind::Script | Kind::Generated | Kind::Check => Category::Build,
            Kind::Browser | Kind::Mobile | Kind::Desktop => Category::Client,
        }
    }
}

/// How many of a thing there are, and whether it is ours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Variant {
    #[default]
    Single,
    Multi,
    External,
}

/// A boundary around nodes: a network, a trust zone, a team's service.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Frame {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub parent: Option<String>,
}

/// Data or a call moving from one node to another.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Edge {
    pub from: String,
    pub to: String,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub style: EdgeStyle,
    /// The code that makes the edge (docs/SPEC.md, Sources). Never drawn.
    #[serde(default)]
    pub source: Option<Sources>,
}

/// What backs a node or an edge, its code or its document: one source, or
/// several for a node that stands for several parts (docs/SPEC.md,
/// Sources).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sources {
    One(String),
    Many(Vec<String>),
}

/// Read by hand rather than as an untagged enum, whose error names neither
/// what a source may be nor anything a spec's author wrote.
impl<'de> Deserialize<'de> for Sources {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Either;
        impl<'de> Visitor<'de> for Either {
            type Value = Sources;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a path, or a list of paths")
            }
            fn visit_str<E: de::Error>(self, source: &str) -> Result<Sources, E> {
                Ok(Sources::One(source.to_owned()))
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Sources, A::Error> {
                let mut list = Vec::new();
                while let Some(source) = seq.next_element::<String>()? {
                    list.push(source);
                }
                Ok(Sources::Many(list))
            }
        }
        deserializer.deserialize_any(Either)
    }
}

impl Sources {
    /// Every source, in order.
    #[must_use]
    pub fn all(&self) -> &[String] {
        match self {
            Sources::One(source) => std::slice::from_ref(source),
            Sources::Many(sources) => sources,
        }
    }
}

/// Solid for the usual path, dashed for one taken only sometimes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EdgeStyle {
    #[default]
    Solid,
    Dashed,
}

/// A path archgram animates, step by step along existing edges.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flow {
    pub name: String,
    pub steps: Vec<Step>,
    /// The node that refuses the flow: its last step, a single node.
    #[serde(default)]
    pub stop: Option<String>,
}

/// One step of a flow: a node, or several reached at once (a branch).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum Step {
    One(String),
    Many(Vec<String>),
}

impl Step {
    /// The step's nodes, in order.
    #[must_use]
    pub fn nodes(&self) -> &[String] {
        match self {
            Step::One(id) => std::slice::from_ref(id),
            Step::Many(ids) => ids,
        }
    }
}

/// Optional help for the layout.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Hints {
    #[serde(default)]
    pub first: Vec<String>,
    #[serde(default)]
    pub last: Vec<String>,
    #[serde(default)]
    pub same_layer: Vec<Vec<String>>,
    #[serde(default)]
    pub order: Vec<Vec<String>>,
}
