# Feature: lifecycle diagrams

| Field   | Value      |
|---------|------------|
| Version | 0.1        |
| Date    | 2026-12-17 |
| Status  | Draft      |
| Release | Planned, after 0.14 |
| Issue   | [#126](https://github.com/byAbas/archgram/issues/126) |

What this kind does and why, in more detail than
`docs/features/diagram-kinds.md`, which names its source of truth and the
decisions shared by every kind. Its fields go into `docs/SPEC.md` and its
symbols into DESIGN.md as it is built.

## Problem

An order, a payment, a job or a pull request is at any moment in one
state, and only some moves lead out of it. Which states there are, what
moves between them, and how it may end is spread over an enum, a few
handlers and a timer. An architecture diagram cannot say it: its boxes
are parts, not states, and it refuses a line from a box to itself
([diagram-kinds.md](diagram-kinds.md#evidence)).

## Who it serves

| User | What they get |
|---|---|
| A reader of a README or a design doc | Every state, what leads from one to the next, and how it can end, well or badly |
| A developer | The states beside the code, each tied to the line that sets it, checked when that line goes |
| An agent | A spec with few fields, and rules that find a state nothing reaches |

## Source of truth

OMG Unified Modeling Language 2.5.1, clause 14, State Machines. The
clauses cited here are those [diagram-kinds.md](diagram-kinds.md) quotes
from the standard. What is marked † is from a secondary source that
describes UML 2.4
(https://www.uml-diagrams.org/state-machine-diagrams.html), since
omg.org refused an automated read on 2026-12-17; it is to be checked
against the standard before the engine is built (Open questions).

- **States and transitions**, each transition with an optional trigger,
  guard and effect (14.2).
- **The start**, the initial pseudostate, "shown as a small solid filled
  circle" (14.2.4.6), with one transition out, with no trigger or guard
  (14.5.6.7).
- **The end**, a final state (14.2.4.5), with no transition out
  (14.5.2.5).
- **A choice**, "shown as a diamond-shaped symbol" (14.2.4.6): the guards
  on its ways out pick one, and `else` is the way when none holds †.
- **A transition to the same state** (14.5.12).
- **A transition with no trigger** is taken when its state is done †.

Left out: parallel regions, history, fork and join, junctions, entry and
exit points, terminate, what a state does inside (entry, do, exit),
internal transitions, protocol state machines, and a transition to or
from a group as a whole.

## Requirements

### Spec

```yaml
archgram: 1
diagram: lifecycle
title: a payment
description: A payment waits until it is paid, or is cancelled after three declined tries.
start: created
states:
  - { id: created, label: Created, source: "../../src/payment.ts#status: 'created'" }
  - { id: awaiting, label: Awaiting payment, waiting: true }
  - { id: charged, choice: true }
  - { id: paid, label: Paid }
  - { id: declined, label: Declined }
  - { id: completed, label: completed, end: succeeded }
  - { id: cancelled, label: cancelled, end: failed }
transitions:
  - { from: created, to: awaiting, event: checkout }
  - { from: awaiting, to: awaiting, event: after 1 h, effect: remind }
  - { from: awaiting, to: charged, event: pay }
  - { from: charged, to: paid, when: ok }
  - { from: charged, to: declined, when: else }
  - { from: declined, to: awaiting, event: retry }
  - { from: declined, to: cancelled, event: after 3 tries }
  - { from: paid, to: completed }
flows:
  - { name: paid at once, steps: [created, awaiting, charged, paid, completed] }
```

- `start` names the state the thing begins in; the filled circle is drawn
  from it.
- A state has `id` and `label`, and may have `note`, `source` and
  `frame`. One of these may say what it is: `waiting: true`, where
  nothing happens until something outside does; `choice: true`, a
  diamond, whose label may be left out; `end: succeeded`, `failed` or
  `neutral`, a final state.
- A transition has `from` and `to`, and may have `event`, `when`,
  `effect` and `source`. The field is `event`, not `on`, which YAML 1.1
  reads as true.
- `frames` group states, one level deep, written as an architecture's.
- `flows` are runs through the states, written as an architecture's; a
  step back to a state already passed is a step like any other.
- `direction`, `hints`, `shownWidth`, `subtitle`, `heading`, `legend`,
  `still`, `palette` and `credit` apply as in architecture. `nodes`,
  `edges`, `card`, `logo`, `signal`, `border`, `wait` and `glow` are
  errors here.

### Validation

A lifecycle is rejected, every problem at its line and column, when:

- `start` is missing, or names no state, a choice or an end;
- a state cannot be reached from `start`, or, other than an end, has no
  transition out;
- an end has a transition out;
- a choice has fewer than two ways out, one without `when`, one with an
  `event`, or `else` on more than one;
- two transitions join the same two states the same way with the same
  `event` and `when`;
- a state is two of waiting, a choice and an end;
- a flow takes a step no transition makes, or a frame is empty or nested.

A thing that never ends, such as a connection that always reconnects, has
no end, and that is no problem. `check` holds every source to the code as
in architecture ([sources.md](sources.md)).

### Layout

- In layers along the flow, as architecture, with the same router: no two
  states overlap and no line passes through one.
- A transition back runs round the states it passes, never over them.
- A transition to its own state is a loop on the side across the flow,
  its label beyond it.
- Two states may be joined both ways, and twice the same way for two
  events: each line keeps its own path and label.

### Rendering

The look is [minimal](../../design-system/samples/lifecycle/README.md)
(Decided, 1): thin, with little on the page, and no glow.

- A state is a capsule edged as a card is, its name inside, with no icon
  and no kind under it. A state that waits has a small open arc before
  its name.
- The start is a small filled circle in the text's colour. A choice is a
  small diamond.
- An end that succeeded is UML's ringed dot in the passing colour; one
  that failed, a ✕ in the refusal colour; a neutral one, the ringed dot
  in the text's colour. Its name is under it. The shape tells the two
  apart without the colour.
- A transition is a hairline with an open arrowhead. Its label, in the
  monospace face, reads as UML writes it, `event [guard] / effect`; a way
  out of a choice shows its guard alone, without brackets.
- Colour is on the ends alone. The legend names the waiting arc, the
  choice and each end the drawing uses.
- Every text holds 4.5:1, and every transition, arc, choice and end 3:1,
  against what it is on, in both themes. A state's edge is as faint as a
  card's: its name marks it, not its edge.

### Animation

- Off unless the spec has a flow. A short streak of light, in the text's
  colour, travels the run's transitions in order; a state's edge darkens
  while the streak is in it, and an end takes its colour's fill as the
  streak arrives.
- The arc of a waiting state turns slowly while a run is in it.
- The runs play one after another. All of it stops under
  `prefers-reduced-motion`; the still image may number the steps or list
  the runs (`still`), and a screen reader hears each run in words.

### Skill

`draw-lifecycle-diagram`, a skill of its own (PRD §6.6). It finds the
states where the code keeps them (an enum, a status column, a state
machine's definition) and each transition at the line that sets the next
state. It draws one thing's lifecycle, and about ten states at most.

## Limits

- A subset of UML, and no claim of conformance: the waiting state and the
  outcome of an end are archgram's own.
- It shows which moves there are, not how often or how long.
- `check` finds a state or a move whose code is gone, not one the code
  has gained.

## Not in this

- Parallel regions and states nested more than one level.
- Reading a state machine from a library's definition, such as XState's.
- `archgram diff` of two lifecycles.

## Success criteria

- Every spec written before draws the same bytes.
- The payment above draws its retry and its loop without a line crossing
  a state, and every transition's label is readable.
- On a test set: no overlap, every line clear of every state,
  byte-identical output across runs and across macOS, Linux and Windows,
  WCAG 2.1 AA in both themes.
- Shown in greys, a reader still tells an end that succeeded from one
  that failed.
- `check` fails, at the spec's line, once the line that sets a state is
  gone.
- The skill: an evaluation case asking what states an order goes through
  draws a lifecycle, at the usual bar (PRD §8).

## Decided (2026-12-17)

1. **The minimal look**, the owner's choice: futuristic by its thin lines
   and its motion, not by glow or colour. UML's symbols alone, named ends
   on archgram's cards, glowing capsules and ring gauges were sketched
   and not taken.
2. **An end says how the thing ended.** UML draws every end alike, and
   how it ends is what a reader of a payment or a job asks first.
3. **A state may be marked as waiting.** It tells a reader where the
   thing can stay until something outside moves it, which is where it
   gets stuck.

## Open questions

- The facts marked † against UML 2.5.1 itself.
- Whether a transition from a whole group ("cancel, from any of these")
  is needed at first: without it each state draws its own line.
- How wide the transitions' labels make a drawing, and how many states
  stay readable in a README; ten is a starting value, to be measured.
- Whether a hairline of 1 px holds in a README that shows the drawing
  smaller.

## Changelog

| Version | Date       | Change |
|---------|------------|--------|
| 0.1     | 2026-12-17 | First draft, from #126 and UML 2.5.1 clause 14: states, transitions with an event, a guard and an effect, a choice, a start, ends that succeeded or failed, a waiting state, one level of groups, runs; the minimal look, from samples. |
