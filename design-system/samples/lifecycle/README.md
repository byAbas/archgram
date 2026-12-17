# Samples: a lifecycle's look

Hand-made samples of the look chosen for a lifecycle
([docs/features/lifecycle.md](../../../docs/features/lifecycle.md), Decided 1).
They are not archgram's output: they were drawn by hand, in the colours
of its tokens, before the engine drew any.

The story is a payment's: created, awaiting payment, then paid and
completed, or declined, retried, and cancelled after three tries.

| File | What it shows |
|---|---|
| `minimal.{light,dark}.svg` | Thin capsules, hairlines, monospace labels; colour on the two ends alone; an arc that turns on the state that waits; a streak of light along the run |

The motion plays in a browser, and not under `prefers-reduced-motion`.

Four looks were sketched before it and not kept: UML's symbols alone,
where a good end and a bad one look the same; the same with named ends on
archgram's cards; glowing capsules on a dotted canvas; and states as ring
gauges. The glow went against DESIGN.md (Colors), and the gauges took
more room and numbered states that have no order.
