---
# archgram's visual rules, in the DESIGN.md format (google-labs-code/design.md, alpha).
# The values live in the design tokens that `imports:` names (W3C Design Tokens, DTCG 2025.10);
# this file names them by their ids and holds none, as the format's planned token import
# intends (google-labs-code/design.md#13). `components:` is the contract: which roles each
# part of a diagram reads.
version: alpha
name: archgram
description: Minimalist architecture diagrams. Neutral surfaces, colour only in technology logos and in what happens on a flow, one shape per kind of thing.
imports: ./design-system/tokens/design.resolver.json
components:
  canvas:
    backgroundColor: "{color.canvas}"
    rounded: "{rounded.canvas}"
  node-card:
    backgroundColor: "{color.card}"
    textColor: "{color.text}"
    typography: "{typography.title}"
    rounded: "{rounded.card}"
    padding: "{card.padding}"
    height: "{card.horizontal-height}"
  node-card-vertical:
    backgroundColor: "{color.card}"
    textColor: "{color.text}"
    typography: "{typography.title}"
    rounded: "{rounded.card}"
    width: "{card.vertical-min-width}"
    height: "{card.vertical-height}"
  node-subtitle:
    textColor: "{color.text-muted}"
    typography: "{typography.subtitle}"
  edge-label:
    textColor: "{color.text-muted}"
    typography: "{typography.subtitle}"
    width: "{label.max-width}"
  node-external:
    backgroundColor: "{color.badge}"
    borderColor: "{color.connector}"
    textColor: "{color.text}"
    rounded: "{rounded.card}"
  icon-badge:
    backgroundColor: "{color.badge}"
    rounded: "{rounded.badge}"
    size: "{card.horizontal-badge}"
  icon-badge-vertical:
    backgroundColor: "{color.badge}"
    rounded: "{rounded.badge}"
    size: "{card.vertical-badge}"
  icon-core:
    textColor: "{color.icon-core}"
  icon-ai:
    textColor: "{color.icon-ai}"
  icon-build:
    textColor: "{color.icon-build}"
  icon-client:
    textColor: "{color.icon-client}"
  logo-corner:
    textColor: "{color.text-muted}"
    size: "{card.logo-corner}"
  logo-chip:
    backgroundColor: "{color.card}"
    textColor: "{color.text-muted}"
    size: "{card.logo-chip}"
  logo-inline:
    textColor: "{color.text-muted}"
    size: "{card.logo-inline}"
  logo-icon:
    size: "{card.horizontal-icon}"
  frame:
    textColor: "{color.frame}"
    rounded: "{rounded.frame}"
    padding: "{spacing.frame-padding}"
  frame-label:
    textColor: "{color.text-muted}"
    typography: "{typography.frame-label}"
  connector:
    textColor: "{color.connector}"
    rounded: "{rounded.connector}"
    size: "{arrowhead.length}"
  legend:
    textColor: "{color.text-muted}"
    typography: "{typography.legend}"
  mark-added:
    backgroundColor: "{color.mark-added}"
    textColor: "{color.card}"
    size: "{mark.size}"
  mark-removed:
    backgroundColor: "{color.mark-removed}"
    textColor: "{color.card}"
    size: "{mark.size}"
  mark-changed:
    backgroundColor: "{color.mark-changed}"
    textColor: "{color.card}"
    size: "{mark.size}"
  credit:
    textColor: "{color.connector}"
    typography: "{typography.legend}"
  heading:
    textColor: "{color.text}"
    typography: "{typography.heading}"
  heading-subtitle:
    textColor: "{color.text-muted}"
    typography: "{typography.subtitle}"
  signal:
    size: "{signal.dot}"
    backgroundColor: "{color.signal-core}"
  lit-card:
    textColor: "{color.signal-pass}"
    size: "{stroke.card}"
  refused-card:
    textColor: "{color.signal-refusal}"
    size: "{stroke.card}"
  refused-head:
    textColor: "{color.signal-refusal}"
    size: "{stroke.card}"
  refusal-mark:
    textColor: "{color.signal-refusal}"
    size: "{refusal.mark}"
  step-number:
    backgroundColor: "{color.card}"
    textColor: "{color.text}"
    typography: "{typography.legend}"
    size: "{signal.number}"
  lit-step-number:
    textColor: "{color.signal-pass}"
    size: "{stroke.card}"
  lifeline:
    textColor: "{color.frame}"
    size: "{stroke.card}"
  avatar:
    backgroundColor: "{color.card}"
    textColor: "{color.text}"
    typography: "{typography.title}"
    size: "{avatar.size}"
  activation:
    backgroundColor: "{color.card}"
    textColor: "{color.card-edge}"
    width: "{activation.width}"
  sequence-grid:
    textColor: "{color.frame}"
    size: "{grid.dot}"
    padding: "{grid.spacing}"
  message:
    textColor: "{color.message-call}"
    size: "{stroke.message}"
  message-send:
    textColor: "{color.message-send}"
    size: "{stroke.message}"
  message-reply:
    textColor: "{color.connector}"
    size: "{stroke.message}"
  message-label:
    textColor: "{color.text}"
    typography: "{typography.message}"
    width: "{label.max-width}"
  message-label-reply:
    textColor: "{color.text-muted}"
    typography: "{typography.message-reply}"
  message-number:
    textColor: "{color.message-call}"
    typography: "{typography.message-number}"
  label-patch:
    backgroundColor: "{color.card}"
    padding: "{label.patch-pad}"
  pulse:
    textColor: "{color.message-call}"
    size: "{pulse.radius}"
  message-key:
    textColor: "{color.text-muted}"
    typography: "{typography.legend}"
  phase:
    backgroundColor: "{color.card}"
    rounded: "{rounded.frame}"
    height: "{spacing.phase-label}"
  phase-label:
    textColor: "{color.text-muted}"
    typography: "{typography.phase}"
  lit-phase-label:
    textColor: "{color.text}"
  fragment:
    textColor: "{color.frame}"
    rounded: "{rounded.frame}"
    padding: "{spacing.fragment-padding}"
  fragment-tag:
    backgroundColor: "{color.badge}"
    textColor: "{color.text}"
    typography: "{typography.fragment}"
    padding: "{spacing.fragment-tag-pad}"
    height: "{spacing.fragment-tag}"
  fragment-or:
    backgroundColor: "{color.text}"
    textColor: "{color.canvas}"
    typography: "{typography.fragment}"
    height: "{spacing.fragment-tag}"
---

# archgram: Design System

## Overview

A diagram is read in about thirty seconds by someone who did not build the
system. Everything here serves that reader: the eye should find what each
box is, how things connect and where the flow goes, and nothing else should
compete for attention.

The language is minimalist. Surfaces and text are neutral greys; colour
appears only in technology logos and in what happens on a flow: a card a
signal passes, a step that refuses it. There are no shadows, no gradients
and no glow but a signal's faint one. The shapes
carry the meaning, following the conventions architecture diagrams have
settled on: every kind of thing has its own icon, several instances of a
thing are stacked cards, a thing we do not own is a card tinted grey and
edged solid, and a boundary (a VPC, a trust zone) is a dashed frame. A
dash means a boundary, never a card, as the generators readers already
know draw it.

This document holds the rules and the reasons. It holds no values. Every
value is a design token in `design-system/tokens/`, named here by its id
(`color.card`, `rounded.card`, `typography.title`). The front matter holds
two things: `imports:`, which names the tokens, and `components:`, the
contract of which roles each part of a diagram reads.

### Reading the tokens

The tokens come in three tiers.

- Palettes (`palette.light.*`, `palette.dark.*`, in `palettes/<name>.tokens.json`)
  hold values only. The renderer never reads them.
- Roles (`color.*`, in `themes/light.tokens.json` and `themes/dark.tokens.json`)
  say what a colour is for, and point into the palette.
- Components (the front matter above) say which roles each part reads.

`design.resolver.json` resolves them in this order: the `foundation` set
(type, shape, motion: the same everywhere), then the `palette` modifier
(which palette, `mono` by default), then the `theme` modifier (`light` or
`dark`). Palette and theme vary independently: a new palette is one file
defining the same entries, and light and dark work for it at once.

## Colors

The one palette today is `mono`: neutral greys, and its four icon roles
are the text colour, black on light and white on dark, so a diagram is
monochrome and colour belongs to the technology logos and to a flow's
outcome: green where a signal passes a card, red where a step refuses it.
A sequence adds one more: the kind of each message.

- **Canvas** (`color.canvas`): the diagram's background. Near-white in
  light, near-black in dark, painted by the diagram itself so it reads on
  any page.
- **Card** (`color.card`): the fill of a node. Pure white in light; one
  step lighter than the canvas in dark, so cards rise above it in both.
- **Card edge** (`color.card-edge`): the border of a node. Faint; it
  separates a card from the canvas and never frames it.
- **Badge** (`color.badge`): the neutral square behind a node's icon.
- **Text** (`color.text`) and **text muted** (`color.text-muted`): titles,
  then subtitles, frame names, the legend and technology logos.
- **Connector** (`color.connector`) and **frame** (`color.frame`): edges,
  arrowheads and frame borders. Strong enough to follow, quieter than
  text.
- **Icon hues** (`color.icon-core`, `color.icon-ai`, `color.icon-build`,
  `color.icon-client`): the stroke of a node's icon, by its category. In
  `mono` all four are `color.text`; a project's own tokens may give each
  category a hue of its own. Nothing else takes these colours except a
  flow's signal and the edge label it lights.
- **Signal core** (`color.signal-core`): the bright centre of a signal's
  dot, in the styles that have one. Only the signal takes it.
- **Signal pass** (`color.signal-pass`): the border of a card a flow's
  signal passes, drawn while the card is lit (Components: Signal). Green,
  so passing reads at once.
- **Signal refusal** (`color.signal-refusal`): a step that refuses a flow:
  the ✕ on its line, the arrowhead after it, the refusal on its way back
  and the borders of the cards it marks (Components: Refusal). Red, the
  one colour a reader already takes for "stopped".
- **Message call** (`color.message-call`) and **message send**
  (`color.message-send`): a sequence's call that waits and its send that
  does not, on the line, the arrowhead, the number and the point that
  travels it (Components: Sequence). Muted blue and violet, apart from
  the refusal's red and the pass's green.
- **Mark added**, **mark removed** and **mark changed**
  (`color.mark-added`, `color.mark-removed`, `color.mark-changed`): what
  a change did to a part, in a diff alone (Components: Mark). Green, red
  and amber, each repeating the sign it is drawn with. The light theme's
  green is deeper than the pass's, since it also draws lines on the
  canvas.

Rules:

- Colour lives in technology logos, in a flow's outcome and in the kind
  of a sequence's message, where it repeats what the arrowhead and the
  line already say. Icon lines
  and a flow's signal take the icon roles, which in `mono` are the text
  colour; cards, badges, frames and connectors stay neutral, whatever the
  category. A card's border turns `color.signal-pass` while a signal lights
  it and `color.signal-refusal` while a refusal marks it; its fill, icon
  and text never change (Components: Signal, Refusal).
- Hues are muted and there is no neon; a logo's brand colour is its
  brand's own (Components: Technology logo). Only a signal glows, faintly,
  in the styles that have a glow, so it reads against the connector it
  runs along; the spec may turn it off (`glow: false`). A refusal's marks
  and a lit border never glow.
- A flow's signal takes the icon hue of the node it leaves.
- Technology logos are drawn in their brands' own colours, always; a
  logo whose brand gives none is in `color.text-muted`.
- Contrast follows WCAG 2.1 AA in both themes: text 4.5:1 against what it
  sits on, a message's number in its colour among it; icon lines,
  connectors, frame borders and a flow's pass and refusal colours 3:1
  against their background (1.4.11): the pass colour against the card,
  the refusal colour against the card and the canvas; a diff's marks 3:1
  against the card, the badge and the canvas, held for archgram's own
  tokens alone, since `archgram diff` takes no theme file yet.
- A project's own tokens may fill the roles instead of a palette
  (docs/SPEC.md, Theme file); they are held to every rule here, and an
  import that misses a contrast is refused.
- An external node keeps its category's icon hue; its tinted card, not a
  grey icon, says it is not ours.

## Typography

Five styles from `font.sans`:

- `typography.heading`: the drawing's visible title, the one style
  heavier than a node's name and larger, so the eye reads it first.
- `typography.title`: a node's name, a weight step over the text inside
  the diagram, so names are read before kinds and labels.
- `typography.subtitle`: a node's kind, under its name.
- `typography.frame-label`: a frame's name, in capitals with open letter
  spacing, so it reads as a label for a region, not as a node.
- `typography.legend`: the legend's entries.

A sequence sets what happens between its heads in `font.mono`, a
blueprint's face, and its heads in `font.sans` as every kind's:

- `typography.message`: a call's or a send's words, a title's weight.
- `typography.message-reply`: a reply's words, a subtitle's weight.
- `typography.message-number`: a message's number.
- `typography.phase`: a phase's name, in capitals.
- `typography.fragment`: a fragment's operator and guards, and the "or".

Labels are sentence case except frame names. Text is measured with the
font the renderer embeds, so a card is exactly as wide as its title needs.
The renderer embeds a subset of that font, holding only the characters the
diagram shows, so the reader sees the text as it was measured. On request
the text is left to the reader's system font, which is why `font.sans`
and `font.mono` list a fallback stack.

## Layout

- The flow runs one way, left to right by default or top to bottom on
  request. Nodes sit in layers; `spacing.layer-layer` separates layers,
  `spacing.node-node` separates nodes within one, and `spacing.edge-edge`
  separates edges that run side by side or pass a node.
- A card is horizontal by default (icon on the left, text on the right) or
  vertical on request (icon above the text). Horizontal suits wide flows
  and long names; vertical suits few nodes with short names. One diagram
  uses one style.
- A horizontal card has a fixed height (`card.horizontal-height`) and
  grows in width with its title, never below `card.horizontal-min-width`.
  A vertical card has a fixed height (`card.vertical-height`) and grows in
  width with its title, never below `card.vertical-min-width`.
- Cards in one column share the width of its widest card, so their sides
  line up; a column reads as one step of the flow. For several instances
  the front card takes that width and the stack reaches past it.
- Parts of a diagram that share nothing are laid out apart: the largest
  first, the others in rows below it, `spacing.pack` apart. Nodes without
  edges line up in a grid of equal cells instead of standing in the first
  column of an unrelated flow.
- A frame contains its nodes with `spacing.frame-padding` on every side
  and room at the top for its name (`spacing.frame-label`).
- The legend (Components: Legend) sits under the diagram,
  `spacing.section` below it, left-aligned, its entries
  `spacing.legend-entry` apart, in rows `spacing.legend-row` apart no
  wider than the diagram.
- The heading (Components: Heading) sits above everything, left-aligned,
  `spacing.section` over the diagram, as the legend is under it, so the
  three stand apart evenly.
- `spacing.margin` surrounds everything.

A sequence lays out by its own rules (docs/features/sequence.md). Its
participants' heads stand in one row at the top, left to right in the
spec's order, drawn as the spec's `look` draws them, their feet on one
line, each a column as wide as the widest head of either look needs, so
both looks set the same columns. A lifeline runs down from the middle of
each head to below the last thing drawn; messages start and end on it.
Messages take one row each, in the spec's order, time running down the
page: a row is at least `spacing.message-row` high, and taller for a
label of two lines above its line. Two neighbouring heads are at least
`spacing.lifeline-gap` apart, and their lifelines as far apart as the
widest label between them needs, a label never wider than
`label.max-width` and wrapped onto two lines past it, with its arrowhead
beside it. A message to its own lifeline reaches `spacing.self-width` to
the right, with its label beyond. A phase takes the rows of its messages
and `spacing.phase-label` above them for its name, across the whole
drawing. A fragment's frame takes the rows of what it holds and the
lifelines its messages touch, `spacing.fragment-padding` out from them
and that again for each fragment nested inside it, with a row at its top
for its pill and a row for each later guard's. `spacing.margin` surrounds
everything, as in every diagram.

Motion:

- A diagram is still by default. Motion appears only along the flows the
  spec names, to show order: where a request starts, where it branches,
  where it ends.
- A signal travels at `motion.speed`, so a hop lasts in proportion to its
  length, never less than `motion.hop-min` nor more than `motion.hop-max`,
  eased with `motion.ease`. It waits `motion.hop-gap` at each card before
  it leaves; `motion.rest` passes before the cycle repeats. A branch's
  signals leave together; signals that meet at a card arrive together.
- A lit card's border is drawn from the arrowhead round the card, over
  `motion.hop-min`, so it never moves faster than a signal; the last card
  of a flow stays lit until its border has closed.
- A refusal travels back along its flow, `motion.refusal-hop` for each
  line, and `motion.rest` passes after it before the next flow.
- Anything that appears or goes, a signal, an arrowhead's colour or a lit
  border, fades over `motion.fade`.
- Nothing moves for decoration: no ambient background, nothing moving
  where no flow goes.
- Under `prefers-reduced-motion` the diagram is the still image, and the
  still image must carry the whole meaning: the spec chooses whether it
  lists the flows under the legend or numbers their steps on the lines
  (Components: Signal).

A sequence moves one phase at a time, and stays readable throughout:
motion points at a message, it never hides one. The phase that plays has
its name lit; the others' messages dim to `motion.dim`, never further. Its
messages play in the spec's order, each a hop along its line at
`motion.speed`, within `motion.hop-min` and `motion.hop-max`, leaving
`motion.hop-gap` after the one before it arrives. `motion.phase-gap`
passes between one phase and the next. A `par`'s operands start
together, each in its own order, and what follows waits for the last of
them. An `alt`'s ways play as alternatives: the first, then, after
`motion.rewind` while it dims back, the next from where the first began.
An `opt` and a `loop` play their operand once. `motion.rest` passes,
everything shown, before the cycle repeats. Under
`prefers-reduced-motion` the diagram is the still image, each message
numbered.

## Elevation & Depth

Flat. No shadows and no elevation tokens. Depth appears in one place only:
a multi-node card, whose stacked copies (offset by `card.multi-offset`)
say "several instances" rather than "raised".

## Shapes

- `rounded.card` for cards, `rounded.badge` for icon badges,
  `rounded.frame` for frames, `rounded.canvas` for the canvas. Radii grow
  with the size of the thing, so nested shapes stay concentric.
  `rounded.connector` rounds an edge's bends, never by more than half of
  the segment beside it; a step too short for two such bends is drawn as
  one S curve.
- Strokes: `stroke.card` for card edges, `stroke.icon` for icon lines,
  `stroke.connector` for edges, `stroke.frame` for frames.
- Two dash patterns in an architecture diagram, never mixed up:
  `dash.frame` marks a boundary; `dash.edge` marks an edge taken only
  sometimes. A card is never dashed: an external one is tinted instead
  (Components: Variants). A sequence has four of its own: `dash.lifeline`, the
  faintest, for a lifeline; `dash.reply` for a reply; `dash.operand`
  between a fragment's operands; and, in the `avatars` look,
  `dash.fragment` for a fragment's frame. Each has one meaning in the
  diagram that uses it.

## Components

### Node card

The unit of every diagram: a card (`node-card` or `node-card-vertical`)
with an icon in a badge (`icon-badge`, `icon-badge-vertical`), its name,
and under the name its kind (`node-subtitle`), as C4 writes each element's
type under its name ([C4 notation](https://c4model.com/diagrams/notation)).
A card named as its kind ("Browser") says it once. A node's note is never
drawn: the card stays two lines.

The icon says what the thing is; the category says which icon role its
lines take (in `mono`, one colour for all). Which kinds each category
holds is in docs/SPEC.md (Nodes).

| Category | Icon role |
|---|---|
| Core | `icon-core` |
| AI and LLM | `icon-ai` |
| Build and tooling | `icon-build` |
| Clients | `icon-client` |

Each kind has one icon from the free Stroke Rounded set of
[Hugeicons](https://hugeicons.com/icons/stroke-rounded), line art on a
24 square, drawn in `stroke.icon` with round caps and joins:

| Kind | Hugeicons icon |
|---|---|
| service | `code-square` |
| auth | `shield-check` |
| database | `database` |
| queue | `queue-02` |
| cache | `flash` |
| storage | `bucket` |
| users | `user` |
| llm | `bubble-chat-spark` |
| model | `sparkle` |
| vector store | `database-search` |
| tool | `wrench-01` |
| agent | `refresh-dot` |
| file | `file-empty-02` |
| script | `command-line` |
| generated file | `ai-file` |
| check | `check-list` |
| browser | `app-window-mac` |
| mobile | `smart-phone-01` |
| desktop | `computer` |

### Variants

- **Single**: the card as described.
- **Multi-node**: two copies of the card's outline behind it, each offset
  by `card.multi-offset` up and to the right. Several instances of the same
  thing: replicas, a cluster, a pool.
- **External** (`node-external`): the card filled with `color.badge`,
  edged solid in `color.connector`, its icon's badge in `color.card`, so
  it stands apart from our own white cards at a glance. A system we call
  but do not own.

### Technology logo

When a node names its technology, its logo (from Simple Icons) appears in
one of four places, chosen per diagram:

- **Corner** (`logo-corner`, the default): in the card's top-right corner.
  The card keeps room for it beside the title, so the two never meet.
- **Inline** (`logo-inline`): leading the card's second line,
  `card.logo-inline-gap` before the kind.
- **Chip** (`logo-chip`): in a small round chip on the icon badge's lower
  right corner, edged like a card.
- **Icon** (`logo-icon`): in the badge, in place of the kind's icon, at
  the icon's size.

In every place the logo is in its brand's own colour (the logo's `hex` in
Simple Icons), whether or not a flow's signal lights its card, so a reader
knows the technology at a glance; the kind's icon still says which kind of
thing, except in the fourth place, where the logo says both. A brand
colour below 3:1 in a theme against anything one of its logos is drawn on
(a black logo on a dark card) shows as `color.text` in that theme instead,
on every card, so a technology keeps one colour in a drawing. A logo is
drawn on the card's fill, which on an external card is `color.badge`; in
the badge with the fourth place, which on an external card is
`color.card`; in a chip, on `color.card`; and, under a sequence's avatar,
on the canvas. A logo whose brand gives
no colour is in `color.text-muted`, or, in place of the icon, in its
category's hue, as the icon would be.

### Frame

A boundary around a group of nodes (`frame`): a rounded rectangle edged
with `dash.frame` in `color.frame`, no fill, its name at the top left
(`frame-label`), set in capitals, on a patch of canvas so an edge passing
under it does not cut it. Frames nest; an edge may cross a frame's
border. A frame is never shorter or narrower than its name; nodes of a
frame that share no edge line up in a grid inside it.

### Connector

An edge (`connector`): an orthogonal line in `color.connector`, its bends
rounded by `rounded.connector`, ending in an open arrowhead drawn with the
line's own stroke, `arrowhead.length` back along the line and
`arrowhead.width` across it. The tip stops `arrowhead.gap` short of the
card, so the arrowhead never touches the card's edge. The arrowhead takes
the colour of the signal that reaches it, for `motion.hop-gap` from its
arrival, or until a refusal leaves from it. Edges leaving one
side of a card leave from its middle as one trunk and fork in the gap;
edges entering one side each arrive at a point of their own,
`spacing.edge-edge` apart, so a reader can follow every line to the card
it comes from. An edge with a label near
the card, or one drawn against the flow, keeps a port of its own,
`spacing.edge-edge` or more from the trunk. Two edges between four
different cards never run along one line: where one card's trunk would
run on along a line another card's branch has already joined (two cards
each leading to the same two), the edge leaves its trunk for a port of
its own beside it, twice `rounded.connector` away where the side has room,
so the two lines cross once, square, on straight stretches. It never
passes through a card. Where it must change level between two layers it turns twice in the
gap between them, a symmetric step, never a slant; a step shorter than two
radii is one S curve instead, so it never kinks. An edge label, when
there is one, uses `typography.subtitle` on a straight stretch of the line,
in room kept for it: it never covers a card. A label wider than
`label.max-width` wraps onto two lines, centred, split at the space that
keeps the longer line shortest, so a long label does not push two columns
apart; a label with no space stays on one line.

### Signal

A flow's moving marker (`signal`), in the icon hue of the node it leaves.
The spec picks one style for the whole diagram; each keeps the same
timing (Layout: Motion), and lines are drawn with the connector's own
stroke:

- **Wire** (the default): no marker; the line fills with the hue from its
  start to its end. It stays filled while the card it reached is lit.
- **Spark**: a dot of `signal.dot` with a core of `signal.core` in
  `color.signal-core`, in a halo of `signal.halo` that flickers every
  `signal.flicker`; behind it a bright stretch of `signal.bolt` at
  `signal.bolt-width` and a trail of `signal.trail` at
  `signal.trail-opacity`.
- **Arc**: a spark whose whole line glows and flickers every
  `signal.flicker-fast`.
- **Comet**: a dot and a tail of `signal.comet` that thins from
  `signal.bolt-width` and fades toward its end.
- **Dot**: a dot in a ring of `signal.ring` at `signal.ring-opacity`.
- **Pulse**: a dot with a core, sending out rings to `signal.ripple`,
  each over `signal.ripple-period`.
- **Current**: the line runs as dashes of `signal.dash`, moving on by one
  dash and gap every `signal.dash-period`, behind a dot.

The wire, spark and arc styles glow: a second line under the signal, in
light `signal.glow` wide at `signal.glow-opacity`, blurred by
`signal.blur`; in dark, where a light line on a dark canvas needs less,
`signal.glow-dark` at `signal.glow-opacity-dark`, blurred by
`signal.blur-dark`. The other styles have none, and the spec turns the
glow off with `glow: false`.

A card is lit from the moment a signal reaches its arrowhead until every
signal it sends has arrived (`lit-card`): its own border, at its own width
(`stroke.card`), turns `color.signal-pass`, drawn from the point where
the arrow meets the card, both ways round, closing on the far side. The
card takes no fill, and its icon and text keep their colours. The first
card of a flow, which no arrow reaches, draws its border from the far side
and closes it where its signal leaves, as it leaves. The spec picks how
the border is drawn:

- **Spark** (the default): a dot of `signal.core` in the pass colour rides
  each growing end.
- **Drain**: the border drains away toward the arrow that leaves the card,
  as that arrow's signal leaves.
- **Ring**: the border sweeps once round, clockwise from the arrowhead.
- **Afterglow**: once drawn, the border fades back to the card's own edge
  while the card is lit.

### Refusal

A step may refuse its flow. The refusal is marked in
`color.signal-refusal`:

- A ✕ of `refusal.mark` (`refusal-mark`) sits on the line into the
  refusing card, `refusal.mark-gap` before its arrowhead, on a patch of
  the canvas's colour so the line does not cross it; the arrowhead after
  it turns the refusal colour.
- The refusing card's border (`refused-card`) is drawn in the refusal
  colour from the arrowhead, as a lit card's is.
- The refusal then travels back along the flow to the node where the flow
  began, whose border is drawn in the refusal colour from where it
  arrives.
- The refusing card keeps its refusal border until a later flow passes
  it, which draws its border in the pass colour. On request (`wait:
  pending`) it waits as dashes of `refusal.pending` marching round it,
  one step every `motion.pending`.

An edge's label is lit while its signal is seen: the signal's line and
glow fade out round the label, softened by `signal.blur`, as the still line
stops at it, and a copy of the label's text above them takes the signal's
hue, with nothing behind it: no patch, no glow. Where the hue
falls short of text contrast on `color.canvas` in a theme (4.5:1, Colors),
the text is in `color.text` in that theme.

Where nothing moves, the still image shows what the spec chooses: nothing
more than the diagram; each flow in words under the legend, its steps'
labels joined by arrows and a branch's by commas, in the legend's type; or
each step's number on the lines it takes (`step-number`): a pill
`signal.number` high, edged like a line, just before the arrowhead where
the step arrives (behind the ✕ where a flow stops), or as near as it fits
clear of cards, labels, frames' names, a refusal's ✕ and other numbers. Each
line into a card arrives at a point of its own, so each shows its own
number. Steps are counted on from one flow to the next. A refused step keeps its ✕ and
the refusing card its border in the refusal colour; the flow's words end
with the step that refused it.

The numbers sit above the signals, so a line passes under its pill and
the number stays readable. While the flows play, a signal that reaches a
pill lights it (`lit-step-number`): its edge, at its own width
(`stroke.card`), turns `color.signal-pass`, traced as a lit card's border
is, from where the line enters, both ways round, over `motion.hop-min`;
it holds for `motion.hop-gap`, then fades over `motion.fade`, as an
arrowhead does. A signal that comes while it is lit keeps it lit. The
still image keeps the plain pill.

### Legend

Generated from what the diagram uses, in `typography.legend` and
`color.text-muted`, under the diagram, in two groups. First, each kind
of node the diagram draws, in the order the spec first uses it: its
icon, as its card shows it, and the kind's name ("Service", "Database").
Then, on a row of its own, what a card's or a line's look means: several
instances, external, a boundary when a frame is drawn and a path taken only
sometimes when an edge is dashed, each present one, as C4 asks a legend
to explain shapes, borders and line styles
([C4 notation](https://c4model.com/diagrams/notation)). A sequence adds
the kinds of message it draws to that second group. Each entry leads with its swatch,
`legend.swatch-gap` before its text: a kind its icon, a third taller
than `legend.swatch`; several instances a small card with two copies
behind; external a small tinted card; a boundary a small dashed frame;
a path taken only sometimes a short dashed line. The spec turns the legend off
(`legend: false`).

### Mark

What a change did to a part, in the drawing of a diff
([docs/features/diff.md](docs/features/diff.md)): a sign in a filled
circle `mark.size` across, `+` for added, `−` for removed, `~` for
changed, the sign in `color.card`. The circle, the border of the card or
the frame (`mark.border`) and the line with its arrowhead take the mark's
colour; the text, the icon and the fill never do, and a frame and a
dashed line keep their dashes.

- A card carries it on its top edge, `mark.inset` from its left.
- A line carries it on its longest straight stretch that is clear of
  cards, labels, other marks and other lines, on a patch of canvas
  `mark.ring` across.
- A frame carries it before its name, which moves right by the mark and
  `mark.gap`, inside the frame's padding.
- A removed card's name and a removed frame's are struck through, in
  the text's own colour.
- Lines that share their first stretch draw it in the connector's colour
  when one of them stays, else as added, else as changed.
- The legend names each mark the drawing uses, in a row of its own, even
  with `legend: false`: nothing else explains it.

A mark takes no room from the layout.

### Heading

What the drawing shows, above it: "<Kind> diagram of <title>", such as
"Architecture diagram of Online Boutique", in `typography.heading` and
`color.text`, and under it, `spacing.label-gap` below, the spec's
one-line subtitle in a node's kind's type, `typography.subtitle`, and
`color.text-muted`. No symbol beside it: the words say the kind. It is
the one text heavier and larger than a node's name, in Geist's own Semi
Bold, never a faked bold, so it reads first (Typography). It is
left-aligned at the margin, and everything under it moves down by its
height and `spacing.section`, in whole pixels, so a line keeps covering whole
pixels. The drawing is at least as wide as it. Like every text inside
the drawing a screen reader skips it: the SVG is named by its title and
description. The spec turns it off (`heading: false`), and the drawing
is then as it was without one.

### Credit

"by", archgram's mark, then "archgram", a space apart, small and quieter
than any text: the legend's type, `typography.legend`, in
`color.connector`, with the mark as tall as the type is large, its badge
in that colour and its lines cut out of it in `color.canvas`, so it reads
in either theme, and the whole of it shown faded, as one. It sits on a
line of its own `spacing.legend` below
everything else, against the drawing's right edge. As a logotype it keeps
no text contrast (WCAG 1.4.3 exempts logotypes). It is part of the picture, not of
its meaning, so like every text inside the drawing a screen reader skips
it: the SVG is one image, named by its title and description. The spec
turns it off (`credit: false`), and the drawing is then a line shorter.

### Sequence

A sequence diagram's own parts (docs/features/sequence.md; UML 2.5.1,
clause 17). They follow the standard where readers know its symbol, in
archgram's stroke and colours. The spec's `look` picks one of two
drawings, `cards` by default or `avatars`; where this section names
neither, a part is the same in both.

Both are drawn as a blueprint: a faint grid behind thin lines, the words
between the heads in `font.mono`, and each kind of message in its colour.

**Grid** (`sequence-grid`). Dots `grid.dot` in radius, `grid.spacing`
apart, in `color.frame` at `grid.opacity`, over the canvas and the
phases' bands and under everything else, so the drawing reads as a
plan. A label's patch hides the dots behind its words.

**Lifeline** (`lifeline`). A straight vertical line from the middle of
the head's front card, or its circle, to below the last thing drawn,
`stroke.card` wide, `dash.lifeline`, in `color.frame`: the quietest line
in the drawing, a guide the messages hang from (UML 2.5.1, 17.3.4.1).

**Participant head.** Drawn once, at the top of its lifeline, never
again at its foot. A participant that turns a request away is not marked
at rest: its edge takes the refusal colour (`refused-head`) while its
refusal plays (Motion), so the red comes with the refusal that causes it.

- In `cards`: a node card (Node card, Variants, Technology logo),
  unchanged, every head as wide as the widest, so the columns line up.
- In `avatars` (`avatar`): a circle `avatar.size` across, filled with
  `color.card` and edged as a card, the kind's icon in its middle at
  `card.horizontal-icon`, in its category's icon role. The logo sits on
  the circle's lower right edge, in a chip as a vertical card's
  (`logo-chip`); with `logo: icon`, the logo takes the icon's place and
  no chip is drawn. The name is under the circle, `avatar.label-gap`
  below it, in `typography.title`, and its kind under the name in
  `node-subtitle`. An external participant's circle is tinted as an
  external card is (`node-external`); several instances, two circles' outlines behind it,
  offset by `card.multi-offset` up and to the right.

**Activation** (`activation`), in `cards` only. While a participant
answers a call, a light bar on its lifeline, `activation.width` wide,
filled with `color.card` and edged with `color.card-edge` at
`stroke.card`, its ends rounded: from the call's line to its reply's
line (UML 2.5.1, 17.2.4.4, "thin rectangles (gray or white)"). It marks
who is busy without weighing more than the messages.
Answered in each operand of an `alt`, a bar runs to the last of those
replies. A call never answered keeps its bar to the last message its
receiver sends before its caller calls it again, and at least half a row;
a call to itself never answered, half a row. A send and a refused call
start none. A bar over another on the same lifeline, for a call to a
participant already answering one, a call to itself among them, is
moved `activation.offset` to the right (Figure 17.2), and a message to
or from that participant meets the bar it belongs to.

**Message** (`message`, `message-send`, `message-reply`). A horizontal
line between two lifelines, its tip `arrowhead.gap` short of the
receiving lifeline, or of its bar, every one `stroke.message` wide: a
call's in `color.message-call`, a send's in `color.message-send`, a
reply's in `color.connector`. Its arrowhead, drawn with the line in the
line's colour, says what kind of message it is (UML 2.5.1, 17.4.4.1); the
shape tells whether the sender waits, and the colour repeats it:

- a call: solid, ending in a filled arrowhead, `arrowhead.length` back
  along the line and `arrowhead.width` across;
- a send that does not wait: solid, ending in an open arrowhead;
- a reply: `dash.reply`, ending in an open arrowhead.

A message to its own lifeline leaves to the right, `spacing.self-width`
out, turns down and comes back half a row lower, its arrowhead on the
lifeline, its bends rounded as far as the loop's size allows
(`rounded.connector` at most). A refused one reaches further, so its ✕
sits on its way back, clear of the bend.

**Message label** (`message-label`, `message-label-reply`,
`message-number`, `label-patch`). Above its line, centred between the
two lifelines, `spacing.label-gap` clear of the line, as plain text on a
patch of what it sits on (`color.card` in a phase's band, `color.canvas`
outside one), `label.patch-pad` beyond its text, so a lifeline or a dot
of the grid stops at its words. A call's and a send's words are in
`typography.message` and `color.text`, a reply's in
`typography.message-reply` and `color.text-muted`, so the answer reads
quieter than the question. Its number leads it, in
`typography.message-number` and its message's colour, a reply's in
`color.text-muted`. A label wider than `label.max-width` wraps onto two
lines, as an edge's (Connector). A message to itself has its label to the
right of its loop, `spacing.label-gap` from it.

**Phase** (`phase`, `phase-label`, `lit-phase-label`). A band across the
whole drawing, from `spacing.margin` to `spacing.margin`, over its
messages' rows and `spacing.phase-label` above them, filled with
`color.card` with `rounded.frame` corners; the gap between two phases is
the canvas, so neighbouring phases stay apart. Its name sits at its top
left, `spacing.fragment-padding` in, in `typography.phase` capitals and
`color.text-muted`, lit to `color.text` while its phase plays, drawn over
the lifelines on a patch as a label is. Every
phase is filled alike: a tint behind every other one would leave a
connector short of 3:1 against it in light.

**Fragment** (`fragment`, `fragment-tag`). A rectangle with
`rounded.frame` corners, a `stroke.frame` line in `color.frame`, no fill,
round the rows and lifelines its messages take.

- In `cards`, its line is solid; in `avatars`, `dash.fragment`.
- Its pill (`fragment-tag`) stands on its top edge, centred on the line:
  in `cards` `spacing.fragment-padding` in from its left, in `avatars` at
  its middle. It is `spacing.fragment-tag` high, filled with
  `color.badge`, edged with the frame's line, fully round, and holds the
  operator as the spec writes it (`alt`, `opt`, `loop`, `par`), then ` · `
  and the first guard, in `typography.fragment` and `color.text`:
  `alt · password matches`. UML's pentagon (17.6.4.3) and its guard's
  square brackets (17.6.4.2) give way to the pill, which bounds the
  words; the operator's name stays.
- Its operands: divided by `dash.operand` lines across the frame
  (17.6.4.1), each later guard in a pill like the first, on its line at
  the same place, `else` for `else`.
- A guard wider than `label.max-width` wraps onto two lines, the operator
  leading the first, and its pill grows to hold them.
- The lifelines are set far enough apart that a frame and its pills
  reach no lifeline outside the span its messages take.
- A fragment nested in another sits inside it, `spacing.fragment-padding`
  in from its sides; frames never cross.

**Refusal.** A refused message ends in the refusal ✕ (`refusal-mark`),
`refusal.mark-gap` before its arrowhead, on a patch of what it sits on,
its line, arrowhead, number and words in the refusal colour; the head of
the participant that refuses takes it on its edge while the refusal plays
(Refusal, Motion).

**Numbers.** Each message's number, counted in time's order through
every fragment, leads its label, `spacing.label-gap` before the words; a
message without a label shows its number alone. On by default in a
sequence (`still: numbers`): its order is its meaning. A number is shown
in square brackets, two digits at least (`[01]`), so it reads apart from
the words. An `alt`'s ways are alternatives, so each of its messages
carries its way's letter: `[04a]` to `[07a]`, then `[04b]`, each way
starting again from the alt's first number, the count going on after the
`alt` from its longest way; in nested `alt`s, each one's letter in turn
(`[05ab]`).

**Key** (`message-key`). Under the drawing, at its left, as the legend's
entries are (Legend): a short line for each kind of message the drawing
uses, in that kind's colour and dash, then its name in
`typography.legend` and `color.text-muted`: "call, waits", "send, no
wait", "reply", "refused".

**Motion** (Layout: Motion). One phase plays at a time:

- Its name is lit (`lit-phase-label`); the other phases' messages dim to
  `motion.dim`. Heads, lifelines and fragments stay as they are.
- Each of its messages in turn has its line drawn from its sender at
  its own width, in its colour, over its line as it rests; its arrowhead
  takes that colour the moment the line reaches it, so line and head
  change as one. A point (`pulse`), `pulse.radius` across and in the
  message's colour, travels the line as it is drawn and is gone when it
  arrives. A refused message's ✕ appears as it arrives, and the refusing
  head's edge (`refused-head`) shows while its line does. The line stays
  drawn until its phase ends, and fades over `motion.fade`.
- A tint of `color.text` at `motion.tint` grows across the phase's band
  between the two lifelines each message joins, from its sender's toward
  its receiver's as it goes, and keeps what it has covered until the
  phase ends.
- An `alt`'s first way plays; its lines then fade back and its messages
  dim to `motion.dim` while, over `motion.rewind`, an "or"
  (`fragment-or`), a pill `spacing.fragment-tag` high in `color.text`
  with its word in `color.canvas`, appears after the next operand's pill;
  the tint goes, and the next way plays from where the first began.

Nothing else lights: not the heads but a refusing one's edge, the pills
or the bars. The still image, under reduced motion, shows every message
at rest, with its number and its ✕, and no head marked.

## Do's and Don'ts

- Do let the icon say what a thing is and the title say which one.
- Do keep colour to logos, a flow's outcome and a sequence's kinds of
  message; a coloured card or frame is a new rule, written here first.
  The ones written so far are a lit card's border, a refused card's and a
  refusing head's while its refusal plays.
- Do use the external variant for anything the system calls but does not
  own, including managed services and third-party APIs.
- Do name technologies with `tech`, so the logo appears. A logo takes the
  kind's icon's place only when the diagram asks for it (`logo: icon`).
- Don't use neon hues, gradients, shadows or glow; brand colours belong to
  the technology logos alone, and glow to a signal's line.
- Don't animate for decoration; if the flow does not need it, the diagram
  is still.
- Don't write a value in this file. A new value is a token first.
- Do keep a sequence's meaning in its shapes and weights: a filled or
  open arrowhead, a solid or dashed line, a call's words stronger than a
  reply's, a fragment's operator and guards, a bar while a call is
  answered; its colours repeat the kind, and never carry it alone.
- Don't let a sequence's motion hide what it draws: nothing dims below
  `motion.dim`, and every message is readable at every moment.
