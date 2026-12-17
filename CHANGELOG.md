# Changelog

Each release's changes, newest first. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions
follow [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- `archgram diff <old spec> <new spec> -o <file.svg>` draws two
  architecture specs as one diagram, with what the change added, removed
  and changed marked by a sign and a colour, and prints the same changes
  as text, or as JSON with `--json` (docs/features/diff.md). On an
  update, the `draw-architecture-diagram` skill reports from it.
- `archgram build --check` writes nothing and fails, with exit code 1,
  when the drawing already there is not the one the same command would
  write, or there is none: CI finds a spec that changed without its
  drawing. It takes `build`'s other options, except `--preview`.
- `archgram check` takes several specs: it checks every one, names each
  problem's file, and fails when any of them has a problem.

## [0.13.1] - 2026-11-23

### Fixed

- A YAML spec's aliases were held to 10 000 values but not to their
  size, so a few aliases of one long text could take far more memory
  than the file. They may now add at most 4 MiB of text too
  (docs/SPEC.md, Formats).
- `build -o` followed a folder on the way to the drawing that is a
  symbolic link, which a project can hold, so the drawing and its
  previews could land outside the project. Such a folder is now refused,
  as one on the way to a spec is (SECURITY.md).
- A theme's files were held to the list of files that commonly hold
  secrets by the name as written, which macOS and Windows may fold into
  another one's; each part of a theme file's path must now be written as
  its folder lists it, with the same capitals, as a source's already is
  (docs/SPEC.md, Theme file).
- A spec of any size was checked and laid out, and the time some checks
  and the layout take grows faster than the spec does: a few hundred
  edges could hold a build for minutes. A spec now has at most 200
  nodes, 200 edges and 200 frames, frames 16 deep, ids and `tech` of 64
  characters, and a sequence 50 participants and 1000 items, about ten
  times the largest example; past one it is refused with that problem
  alone (docs/SPEC.md, Validation). A hint names each node once, and a
  reference longer than any id gets no suggestion.
- A theme's resolver could list a set several times down a chain of
  sets, each listing multiplying the sources merged, so a few kilobytes
  held `theme check` for minutes. The resolution order now merges at
  most 1000 sources (docs/SPEC.md, Theme file).
- `build --preview` drew a drawing of any size, so very long labels
  could make it take gigabytes; it now draws none of more than 32
  million pixels (docs/features/reader-check.md).
- `archgram --help` named `facts` as an example of a section of
  `archgram guide`, which the guide does not have; it names `colours`
  now, and a test holds each section the help names to one its command
  prints.
- A logo on an external card, or in the badge with `logo: icon`, kept its
  brand's colour when that colour stood out against a card's fill but not
  against the badge's fill it was drawn on: below 3:1, as with Chainlink's
  blue on a dark external card (2.6:1). A brand colour is now held to
  3:1 against everything its logos are drawn on, and shows as the text
  colour otherwise, the same on every card.

## [0.13.0] - 2026-11-23

### Added

- `archgram logos <name>...` prints the logo each technology's name
  stands for, its slug as a node's `tech` takes it, from a product's,
  a package's or an image's name (`sentry-sdk` gives `sentry`): the
  candidates when it stands for several, or that it has none. A skill
  asks it once for every technology the project names, so every box
  built on one has its logo.
- `archgram guide` prints the rules the drawing skills share,
  docs/GUIDE.md, all of them or one section with `--section`: what is
  never read, checking and drawing, the critique,
  the report and colours. A skill reads the rules of the very archgram it
  runs, as it reads the spec format from `archgram spec`.

- Two kinds of node: `auth`, a service that lets a request in or keeps
  it out at run time (an auth service, an identity provider), with a
  shield; and `llm`, a model that writes text, with a chat bubble and a
  spark. `model` stays for any other model, such as one that embeds.
- `archgram check` and `build` warn of a card whose name only repeats
  its logo's, such as "Stripe" with `tech: stripe`: the logo already
  says which technology it is, so the name should say what the part does
  here ("Payments"). It is a warning, never a failure: the spec still
  passes and the drawing is still made.
- The legend names each kind of node the drawing uses, with its icon, in
  the order the spec first uses it; then, on a row of its own, several
  instances, external, a boundary when a frame is drawn and a path taken
  only sometimes when an edge is dashed, as C4 asks a legend to explain
  shapes, borders and line styles.

### Changed

- One skill for each kind of diagram, in the same `archgram` plugin:
  `draw-architecture-diagram` and `draw-sequence-diagram`, called in
  Claude Code as `/archgram:draw-architecture-diagram`. The README shows
  the prompt for each; no skill guesses another kind from the question.
  Each `SKILL.md` stays under 500 lines, and a test holds it there.
- One prompt draws one diagram: a skill no longer stops for you to
  approve its facts, to narrow a large project, or to delete its own
  files. It asks only before it downloads archgram. Where the code and a
  document disagree, it draws the code and says so in its report. Ask it
  to show you what it found first, and it will.
- An architecture diagram is drawn at the C4 container level: each app,
  service, job, database, queue and outside system one node, the routes
  and files inside them left to a component diagram you ask for. Parts
  shipped and started together, such as a launcher and the program it
  starts, are one node, and the files a program reads or writes on disk
  are not nodes.
- An architecture diagram's lines carry one verb and one object, three
  words at most, that read between the two parts as a sentence of what
  the code does ("Web app stores accounts in App database"), not lists
  of nouns, as C4 asks a label to be specific to the relationship's
  intent.
- Over a limit (about ten nodes, a readable width, `build`'s counts at
  0), a skill shows less rather than splitting the drawing; it splits
  only when you ask, and removes a drawing a split replaces.
- When a project's own archgram is older than the skills' version, a
  skill says so, with the command to upgrade, and draws nothing.

- A card reads as C4 writes an element: its name, and its kind under it
  ("Payments", "Service"). A card named as its kind ("Browser") says it
  once. A node's `note` is no longer drawn; it stays in the spec for
  whoever reads it. What the reader needs goes in the name or on an
  edge. With `logo: inline` the logo leads the kind, and no longer
  brings the technology's name.
- An external system is a grey card edged solid, its badge in the card's
  colour, as C4-PlantUML draws one; a dashed line now marks only a
  boundary, a frame, never a card.
- `check`'s name in the card and the legend is "Validator", with a
  checklist; the shield it had is `auth`'s.
- The heading is larger, in Geist's own Semi Bold, so it reads first,
  and it, the diagram and the legend stand 40 px apart.
- The `archgram` skill names a part with a logo for what it does, puts
  what a reader needs in a name, an edge's label or the report rather
  than a note.
- The skills hold only text and their icon, and run no script of their
  own, as Anthropic's directory asks of a plugin from an organization it
  has not Verified, which refused 0.11.0 for `scripts/size.mjs`.

### Removed

- The facts document, `docs/diagrams/facts.md`, and the skills' scripts
  `archgram-size` and `archgram-facts`. A skill reads only what the
  diagram needs (the file list, each app's manifest, its run files and
  entry points, and the line behind each line it draws), never the whole
  codebase; the spec's sources are the record of what backs the drawing,
  and `archgram check` holds them to the code.

### Fixed

- The example in `archgram spec --brief` named a database "Postgres"
  beside its PostgreSQL logo, the name `check` warns of; it is "Order
  store" now, and a test holds the example to no warning.


## [0.12.0] - 2026-11-20

### Added

- The repository is also a Claude Code marketplace of the `archgram`
  skill's plugin, so Claude Code without a claude.ai account, with an API
  key, Bedrock or Vertex, installs it in one command,
  `/plugin install archgram --marketplace byAbas/archgram`, and
  `claude plugin update archgram@archgram` brings each release. Where
  both are on, Claude Code loads this copy in place of the directory's
  `archgram@synced`.
- `archgram spec --kinds` lists the kinds of diagram this archgram draws,
  one a line: the value a spec's `diagram` takes, the section of the
  format that holds its fields (`--section top-level` for an
  architecture, `--section sequence` for a sequence) and the question it
  answers. Whoever writes a spec, a person or the skill, learns the kinds
  from the command that draws them.
- The `archgram` skill writes the facts it found in one document,
  `docs/diagrams/facts.md`, before any spec: the project's parts with
  their files, the folders it read and those it left out (vendored,
  generated and ignored code), and for each diagram its relations, each
  with its source and the evidence behind it, a line of code, a
  configuration, a name or only a document. It stops for you to approve
  the document, unless you said to go on without it, and draws only
  facts a line of code or a configuration backs. A second diagram of the
  project starts from the same document.
- Before it reads the code, the `archgram` skill measures what it would
  read with a script of its own, `scripts/size.mjs`: the files git
  tracks, less what is never the project's own (vendored, generated,
  minified, lock files, media, what `.gitattributes` marks), in areas no
  larger than one reader takes in. It tells you the size and the areas,
  asks whether to narrow a large scope, and reads area by area. The
  script reads only under the project's folder, follows no link, uses no
  network, and never opens a file that commonly holds secrets (`.env`,
  `*.pem`, `.npmrc` and the rest of the list archgram refuses as a
  source), not even to count its lines.

- Every drawing shows what it is above it, "Architecture diagram of
  <title>" or "Sequence diagram of <title>", and an optional one-line
  `subtitle` under that, in the type of a card's name and note; the spec
  hides both with `heading: false`. The SVG's title and description are
  unchanged.
- Every Simple Icons logo can be drawn, 3,463 in all: the 212 that carry a
  license of their own, such as JavaScript, Rust, OpenJDK, GNU Bash, PHP
  and Vue.js, are no longer left out. Each one's license is named in
  `crates/archgram-icons/data/provenance.tsv` and in
  `THIRD-PARTY-LICENSES`; whoever publishes a diagram with one follows it.
- `archgram build` also prints, for an architecture, what makes its lines
  hard to follow, on one line a script can read: `layout: 0 crossings, 0
  lines through a frame, 0 lines running back, 0 cards reached side by
  side`. Lines that cross, a line through a frame holding neither of its
  ends, a line closing a cycle, and a card reached by lines from
  different sources arriving side by side. The drawing is unchanged.
- `archgram build --preview` also writes a still PNG of each theme,
  `<name>.light.png` and `<name>.dark.png`, rendered inside archgram with
  resvg: no browser, no network, only the embedded fonts. They go under
  `.archgram/preview/` at the project's top, the nearest folder above the
  drawing that holds `.git`, at the drawing's path inside it, and
  `.archgram/` gets a `.gitignore` of `*`, so git leaves them out without
  a change to your `.gitignore`. `archgram --help` lists `--preview`.
- The `archgram` skill looks at its drawing before it reports: it builds
  with `--preview`, critiques what a reader sees in both themes, each
  question of its reader contract answered from the image alone, fixes
  the spec until the drawing passes, and says what it changed. It still
  starts no browser.

### Changed

- The `archgram` skill holds every drawing to the facts you approved:
  its own `scripts/facts.mjs` stamps the facts document on approval and,
  before each build, checks that what you approved is unchanged, that
  every relation is drawn or left out with its reason, and that every
  line is one you approved under its approved label. A diagram split
  after approval needs no new approval when it passes; anything else
  stops and asks you.
- The skill puts your request first, then its limits for a drawing a
  reader follows: one idea, at most three questions, one phase (what
  runs, how it is built, or what is set up), and `build`'s counts at 0.
  Where your request and a limit disagree, it draws what you asked and
  reports the numbers.
- The skill's report is about fifteen lines: what it drew, how exact it
  is, what it changed after looking, what it left out, what archgram
  could not draw, and one question when it has one. Each part's file and
  each line's code stay in the facts document. It no longer says a
  drawing is for a README unless you named one.

- The `archgram` skill learns the kinds of diagram it may draw from
  `archgram spec --kinds`, and from `spec --section top-level` with an
  older archgram, instead of a table of its own. Each kind it draws has
  a pack, `references/kinds/<kind>/`: `find.md`, how to find its facts in
  the code, and `spec.md`, how they become its spec. Architecture and
  sequence are drawn as before; a new kind adds a pack.
- The `archgram` skill downloads nothing you have not agreed to. npx
  installs a missing package without asking when no terminal is
  attached, as in a coding agent, so the skill now looks first, with no
  network: the archgram the project lists, or its own version already on
  the machine (`npx --no --offline … --version`). When it finds none, it
  stops and asks, naming the package, the version, the native program
  and the npm registry, and offers to install that version into the
  project or to let npx download it once. When the project's own
  archgram is older than the skill's version, the report says so, with
  the command to upgrade it, which it runs only when you say so.

## [0.11.0] - 2026-11-17

### Changed

- A sequence diagram is drawn as a blueprint (docs/SPEC.md, How a
  sequence is drawn): a faint grid of dots behind it, thin lines, and its
  labels, numbers, guards and phases' names in Geist Mono, which archgram
  now embeds as it does Geist. Each kind of message has its colour on its
  line, arrowhead and number, a call that waits in blue, a send that does
  not in violet, a reply in grey, a refusal in red, and a key under the
  drawing names the kinds it uses. Numbers read `[01]`, `[04a]`. A label
  and a phase's name sit on a patch, so a lifeline no longer runs through
  their words. As each message plays, a point travels its line, and the
  refusing participant's head is marked only while its refusal plays,
  not at rest. Two colour roles, `message-call` and `message-send`, join
  the theme file's. Architecture diagrams draw the same bytes as before.
- The `archgram` skill pre-approves no command: the three `archgram spec`
  commands that only print now ask the user first, as every other
  command does. Anthropic's plugin directory accepts a pre-approved
  command only from a Verified organization, and refused the version.

### Fixed

- The `archgram` skill reports in full on an update too: each part with
  its file, or that no file backs it, and each edge with its line, those
  the update left as they were included, after what changed. Before, an
  update could report only what changed.
- On an update, the `archgram` skill leaves a spec with no `direction`
  as it is, drawn left to right; only a spec that says `direction: auto`
  gets the direction `build` chose written in its place. Before, it could
  add `direction: right` to a spec that needed none.
- The `archgram` skill runs each command on its own, reads files one at
  a time and edits the spec in place, so an agent that approves only the
  skill's own commands no longer refuses a joined one.
- The plugin's description names sequence diagrams, as the skill's does.
- The plugin's icon is at the plugin's root, `icon.png`, not in
  `.claude-plugin/`, which Anthropic's plugin reference keeps for the
  manifest alone. A test now keeps that folder to the manifest. Its
  corners are transparent, where they were white, so it sits on a dark
  page as it does on a light one.

## [0.10.1] - 2026-10-11

### Fixed

- The `archgram` skill's frontmatter is plain YAML again: a colon in its
  description made the line unreadable to a strict YAML parser, and
  Anthropic's plugin directory held the version for it. A test now keeps
  a plain value free of `: ` and ` #`.

## [0.10.0] - 2026-10-10

### Added

- The `archgram` skill draws from a document the user names, such as a
  docs page, a design doc or an article, in place of the code: a part
  only where a sentence states it, an edge only where a sentence says one
  part reaches another, each with that sentence's words as its source,
  so `archgram check` holds the drawing to the text. Labels use the
  document's own words; what it does not state is reported as a gap. A
  tenth evaluation case draws Azure's Backends for Frontends example.
- Sequence diagrams, after UML's (docs/SPEC.md, Sequence). A spec names
  its kind, `diagram: sequence`; a spec that does not is an architecture
  diagram, as before, and draws the same bytes. A sequence holds
  participants, calls, sends that do not wait, replies, `alt`, `opt`,
  `loop` and `par` fragments with their guards, and refused messages, each
  with its sources, which `archgram check` holds to the code.
  `phase` items divide its story into named steps, drawn as bands across
  the page. `archgram build` draws it top to bottom, thin lifelines, each
  label above its line led by its number (an `alt`'s ways lettered,
  `4a`, `4b`), a call stronger than a reply, each fragment framed with its
  operator and guard in a pill, a refusal's ✕; in one of two looks
  (`look`): `cards`, card heads and a light bar while a participant
  answers a call, or `avatars`, round heads and no bars. It moves one
  phase at a time, each line drawn as it plays with its arrowhead lit as
  it arrives, a faint tint between the lifelines it joins, an `alt`'s
  ways as alternatives, and nothing dimmed below 60%; still under reduced
  motion. `examples/` holds two.
- The `archgram` skill chooses the kind of diagram from the reader's
  question: what a system is made of is architecture, as before; the
  order of the calls of one request, and what comes back, is a sequence,
  drawn from one entry point in the order the code runs, each call
  sourced to its line in the handler, its branches as fragments and its
  steps as phases; a lifecycle or a workflow in lanes, which archgram
  does not draw yet, is said to be so, never drawn as another kind. It
  runs `archgram@0.10.0`.
- Two evaluation cases, `draws-a-sequence` and
  `says-a-kind-it-cannot-draw`, and `run.sh --archgram BIN`, which runs
  the evaluations against an unreleased build, so the skill is tested end
  to end before a release.

### Changed

- An edge label wider than `label.max-width` (120 px) wraps onto two
  lines, split at the space that keeps the longer line shortest, so a
  long label no longer pushes two columns apart. Flowing down, a wrapped
  label reaches half as far across, so its card grows less. A label with
  no space stays on one line.
- The `archgram` skill keeps an edge's label to a few words, two or
  three, naming the call or the data, and puts any detail in a node's
  `note` or its report: a long label pushes the cards apart.

## [0.9.0] - 2026-10-08

### Added

- `shownWidth` says how wide a diagram is shown, in CSS pixels, when it
  is not a README on GitHub. `direction: auto` keeps left to right while
  the drawing keeps its text readable there (`shownWidth × 1300 / 880`,
  996 px for a 674 px column), and `build` warns, still drawing, when it
  is wider, with the other direction's width when that one fits. A spec
  without it draws the same bytes as before.

### Changed

- The `archgram` skill writes `shownWidth` when a diagram is shown
  anywhere but a README on GitHub, and once a drawing is accepted writes
  the direction archgram chose in place of `direction: auto`, so a later
  edit never turns it on its side. An update keeps the spec's direction;
  a drawing too wide for where it is shown follows `build`'s advice.
- Edges entering one side of a card each arrive at a point of their own,
  `spacing.edge-edge` apart, instead of merging into one: lines from
  different cards merged into one point read as one trunk, and a reader
  could not tell which card each came from. The one level with the card
  stays in the middle and straight. With `still: numbers`, each such line
  shows its own number.
- Every node kind's icon now comes from the free Stroke Rounded set of
  Hugeicons, drawn in archgram's own stroke, with round caps and joins.
  A diagram grows by about 4 to 19 %, by its number of cards.
- The `archgram` skill draws in archgram's own colours unless the user
  asks for others, such as the project's own: it no longer reads the
  styling code nor writes a theme unasked. Asked, it finds the project's
  colours as before, and a theme already at the project's root keeps
  being used.

### Fixed

- `--help` (or `-h`) after a command, such as `archgram build --help`,
  prints the help instead of reading `--help` as a spec's name.
- In a YAML spec, an unquoted comma inside `{ }` (`note: TLS, auth`) is
  named as the cause of the unknown field it makes, with the way out:
  quote a value that holds a comma.
- A `tech` archgram has no logo for is refused with each suggested slug
  beside its brand's name, such as `storyblok` (Storyblok) for
  `storybook`, since a slug one letter away can be another product, and
  says to leave `tech` out when none is the technology.
- Edge labels no longer overlap or lie across a frame's border. A card
  too short for the labels of the edges leaving one side, as happens
  flowing down, grows instead of pressing them together, and a label on
  an edge leaving a frame sits past the frame's border.
- The `archgram` skill's description holds no angle brackets: a
  description cannot contain XML tags, and `<name>` read as one. It
  triggers as before.

## [0.8.0] - 2026-10-07

### Added

- `direction: auto` lets archgram choose the direction: left to right
  while it is no wider than 1,300 px, the most a README on GitHub shows
  at a readable size, and otherwise the narrower of left to right and
  top to bottom. The same spec still
  draws the same bytes, and a spec without `direction` keeps left to
  right.
- `archgram build` says the size it drew and the direction
  (`wrote architecture.svg (541 × 678 px, top to bottom)`), and warns
  when the drawing is wider than 1,300 px, with what would bring it
  within.
- `archgram spec --brief` prints the format's short part, about a tenth
  of it: one complete spec that uses each field most diagrams need, and
  a line for each other section. `archgram spec --section <name>` prints
  one section, by its heading or its short name (`theme-file`).

### Changed

- The `archgram` skill reads the short part of the format (`archgram
  spec --brief`), and a section only when it needs one, such as the
  theme file. It pre-approves those two commands, which only print.
- The skill leaves the direction to archgram (`direction: auto`) and
  reads the drawing's size from `archgram build`, rather than editing
  the spec and drawing again when the drawing came out too wide. It
  checks the spec again after every change, the last one included,
  before it draws.
- The skill draws only what the code shows: a note taken from the README
  alone goes to the report as a gap. It names a merged node's parts in
  its note, gives an edge from outside the code the line that receives
  it, changes only what an update found, and names the style it
  recognised; when two styles fit, the one with the more specific sign,
  so a registry that hands its extensions an API makes a plugin host.

## [0.7.0] - 2026-10-07

### Added

- The `archgram` skill's folder is also a Claude Code plugin of that one
  skill, with a manifest, an icon and a README, listed in Anthropic's
  directory for Claude Code. Installing it takes the skill's folder
  alone, not the repository. The README says what the skill runs, its
  privacy (it collects nothing) and its terms (MIT).
- A node or an edge may name the code behind it, `source`: a path from
  the spec's folder, with a few words of the line that makes it after
  `#`. `archgram check` fails, and `archgram build` warns, when that code
  is not there: a part or a line whose code was removed is reported.
  Sources are looked up only under the project's folder (the nearest
  above the spec that holds `.git`), and are never drawn.
- The `archgram` skill writes a source for every node a file backs and
  every edge it draws, and starts an update from what `archgram check`
  says has lost its code.

### Changed

- A spec or theme file reached through a symbolic link under the folder
  archgram runs in is refused, where before it was followed: give
  archgram the file the link leads to.
- The `archgram` skill runs the archgram released with it, named exactly
  (`archgram@0.7.0`), when the project has no archgram of its own, rather
  than the latest on npm. A version published later runs only once a new
  skill names it. A project that lists archgram in its `package.json`
  still draws with its own.
- The skill pre-approves one command, `archgram spec` at its version,
  which only prints the spec format, rather than any command that starts
  with `npx --yes archgram`. `check`, `build`, `theme check` and the
  project's own archgram ask first.
- The skill runs npx with `--loglevel=error`, so npm's own warnings,
  such as `Unknown project config` in a project whose `.npmrc` holds
  pnpm's settings, no longer reach the agent. archgram's output and exit
  code are the same.

### Security

- archgram reads a spec, a theme file and the files a theme names only if
  each is a regular file of at most 4 MiB, reached through no symbolic
  link that may have come with it; a FIFO or a device is never opened.
  Before, a spec in a pull request that CI checks could make archgram
  read a file outside the project, or wait or use memory without end.
- A problem with a spec no longer quotes a text from it: a file read as
  a spec by mistake is not printed back.
- A theme's path that leads out of its folder is refused by its text,
  whether a file is there or not, so a theme cannot learn which files
  exist outside its project; nor does a theme read `.git` or a file that
  commonly holds secrets.

## [0.6.1] - 2026-10-01

0.6.0 was tagged but never reached npm: its packages were staged and
rejected, and npm does not stage a rejected version again. 0.6.1 is the
same release.

### Added

- A step's number lights as a signal passes it: its pill's edge is drawn
  in green from where the line enters, both ways round, and then fades
  as an arrowhead does. The still image keeps the plain number.
- The `archgram` skill works with any coding agent that reads the Agent
  Skills format, not Claude Code alone: Codex, Cursor, GitHub Copilot,
  Gemini CLI and others. Install it with `npx skills add byabas/archgram`.

### Changed

- With `still: numbers`, the numbers sit above the signals, so a line
  passes under them and the digits stay readable.
- The skill leaves `still` out unless asked, or unless the drawing is
  meant to be seen still; then it numbers one or two flows and lists
  more under the legend.

### Fixed

- Two cards that each lead to the same two cards no longer run along one
  line: their lines no longer cross in an X of bends or share a stretch.
- The halo of a `spark` or `arc` signal glows round on every side, not
  in a hard-edged quarter beside the dot.
- With `still: numbers`, lines that meet before a card show their
  numbers in one badge (`1,5`) instead of one above the other, and a
  number keeps clear of a frame's name and of a refusal's ✕.

## [0.5.0] - 2026-09-29

### Added

- A flow may stop at its last step (`stop`): a ✕ marks the line into the
  refusing node, the refusal travels back along the flow to where it
  began, and the refusing card stays red until a later flow passes it,
  so a retry reads as one.
- A lit card's border is drawn from the arrow that reaches it, both ways
  round, in green, on the card's own edge; `border` picks how: `spark`
  (a dot riding each end, the default), `drain`, `ring` or `afterglow`.
  `wait: pending` shows a refused card waiting as marching dashes.
- Two colour roles, `signal-pass` and `signal-refusal`, held to 3:1
  against the card.
- An arrowhead takes the colour of the signal that reaches it.

### Changed

- A lit card takes no fill and keeps its border's width; its icon and
  text keep their colours.
- Only a signal glows, and more softly in dark; `glow: false` turns it
  off. Nothing else glows.
- The last card of a flow stays lit until its border has closed.
- The `archgram` skill walks from a project's entry points at one level
  of detail, names each part after the file that decides, backs every
  edge with the line of code that makes it, draws no wider than 1,300 px,
  and never starts a browser. It recognises the system's style of
  architecture, merges parts with the same relations into one node, and
  keeps a drawing to about ten nodes and twelve edges, and checks each
  line it cites by opening it.

## [0.4.0] - 2026-09-29

### Added

- A spec named `<name>.archgram.yaml` (or `.yml`, `.json`) draws
  `<name>.svg` beside it, so a project keeps each spec next to its
  drawing under a plain name.
- `-o` into a folder that does not exist creates the folder.
- An edge's label lights with its signal: while the signal is seen, the
  label's text takes the signal's colour, and the signal and its glow fade
  out round it, so nothing crosses or boxes the text. A colour too faint
  for text on the canvas shows as the text colour instead.
- A small, quiet "by [mark] archgram" in the drawing's bottom-right
  corner, with archgram's mark between the words; `credit: false` turns
  it off.
- `archgram spec` prints the spec format this archgram reads, so whoever
  writes a spec reads the format of the very command that draws it.
- The `archgram` skill for Claude Code, in `skills/archgram`: it draws a
  project's architecture from its code and docs, in the project's own
  colours, and lists each part with the file behind it.

### Changed

- A diagram is monochrome: icons, signals and lit cards are in the text
  colour, black on light and white on dark; the technology logos keep
  their brands' colours. The legend lists only the variants, since colour
  no longer tells a category apart.
- A technology logo is always in its brand's own colour, not only while a
  flow's signal lights its card. A brand colour that would not show on the
  card in a theme is the text colour there.
- A technology logo in a card's corner is larger, 18px instead of 14, so
  it reads at a glance.

## [0.3.0] - 2026-09-28

### Added

- Flows animate along the lines. A step may branch: several nodes reached
  at once. The timing follows each line's length; branches leave together
  and paths that meet arrive together.
- Seven signal styles (`signal`): the line filling (the default), spark,
  arc, comet, dot, pulse and current.
- A card is lit while a signal is at it: its border and a tint in its
  hue, and its technology logo in its brand's colour.
- What the still image shows of the flows (`still`): nothing more, the
  flows in words under the legend, or each step's number on its lines.
  Under `prefers-reduced-motion` nothing moves. A screen reader hears each
  flow in words.
- A project's own design tokens (W3C Design Tokens 2025.10) as the theme,
  through a mapping file: `--theme-file` and `archgram theme check`. The
  colours must keep the same contrast as archgram's own.
- The command on npm for Node: `npm install archgram` installs the native
  binary for macOS, Linux or Windows, on x64 or arm64.

### Changed

- The embedded fonts carry only the tables a renderer needs: about 49 KB
  each instead of 126 KB, with every character unchanged.
- A crash says it is a bug in archgram and where to report it.

### Fixed

- `check` refuses a layout hint the edges contradict, as `build` does. A
  `sameLayer` group whose nodes a path of edges joins is refused, where
  the layout used to crash.
- A text holding a character XML does not allow is refused: the SVG would
  not open.

### Security

- The drawing is written to a new file and renamed into place, so a
  symlink at the output is replaced, never written through.
- A theme reads only regular files under its mapping file's folder, by
  their real paths.
- A problem prints a spec's control characters as escapes, so a spec
  cannot drive the terminal or a CI log.

## [0.2.0] - 2026-09-27

### Added

- Frames, nested, around groups of nodes.
- Variants: several instances, and external systems.
- A legend of the categories and variants a diagram uses.
- Technology logos from Simple Icons, in four places: the card's corner,
  before its note, a chip on its badge, or in place of its icon.
- YAML specs, with every problem at its line and column.
- `--split-themes`: one file per theme from one layout.

## [0.1.0] - 2026-09-27

### Added

- The JSON spec, validated with every problem at its JSON pointer.
- Every node kind with its own icon; horizontal and vertical cards.
- A layered layout and orthogonal edge routing, with rounded bends and
  open arrowheads.
- One SVG with light and dark, text measured and drawn in an embedded
  subset of Geist.
- `archgram build` and `archgram check`.

[Unreleased]: https://github.com/byAbas/archgram/compare/v0.13.1...HEAD
[0.13.1]: https://github.com/byAbas/archgram/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/byAbas/archgram/compare/v0.12.0...v0.13.0
[0.12.0]: https://github.com/byAbas/archgram/compare/v0.11.0...v0.12.0
[0.11.0]: https://github.com/byAbas/archgram/compare/v0.10.1...v0.11.0
[0.10.1]: https://github.com/byAbas/archgram/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/byAbas/archgram/compare/v0.9.0...v0.10.0
[0.9.0]: https://github.com/byAbas/archgram/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/byAbas/archgram/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/byAbas/archgram/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/byAbas/archgram/compare/v0.5.0...v0.6.1
[0.5.0]: https://github.com/byAbas/archgram/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/byAbas/archgram/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/byAbas/archgram/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/byAbas/archgram/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/byAbas/archgram/releases/tag/v0.1.0
