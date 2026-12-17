//! The `archgram` command. Reads files, prints, sets the exit code; the
//! engine in `archgram-core` does everything else.
//!
//! Exit codes: 0 success, 1 the spec has problems or, for `build --check`,
//! the drawing there is not the one the spec draws, 2 the command itself is
//! wrong or a file cannot be read or written.

mod files;
mod preview;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use archgram_core::render::{Mode, Options};
use archgram_core::sources::Found;
use archgram_core::spec::{DiagramKind, Direction};
use archgram_core::tokens::Role;
use archgram_core::{Diagram, Spec, SpecError};
use archgram_icons::Icons;
use archgram_yaml::Positions;

const USAGE: &str = "\
archgram: architecture diagrams from a spec

Usage:
  archgram build <spec> [-o <out.svg>] [--theme auto|light|dark | --split-themes] [--system-font]
                     [--theme-file <archgram.theme.json>] [--preview | --check]
                               Draw the diagram (default output: the spec's name with .svg)
  archgram check <spec>...     Check each spec and list every problem, a source the code
                               no longer has among them
  archgram diff <old spec> <new spec> -o <out.svg> [--json]
                               Draw what a change did to the architecture: both specs as
                               one diagram, each part added, removed or changed marked,
                               and the same changes as text, or as JSON
  archgram spec [--brief | --section <name> | --kinds]
                               Print the spec format this archgram reads (docs/SPEC.md): all
                               of it, its short part, one section, such as theme-file, or the
                               kinds of diagram it draws, each with its section
  archgram guide [--section <name>]
                               Print the rules the draw-<kind>-diagram skills share
                               (docs/GUIDE.md): all of them, or one section, such as colours
  archgram logos <name>...    Print the logo each technology's name stands for, as `tech`
                               takes it: a product's, a package's or an image's name
  archgram theme check <archgram.theme.json>
                               Read a project's design tokens as the theme and show each role's colour
  archgram --version           Print the version
  archgram --help              Print this help

A spec is JSON (.json) or YAML (.yaml, .yml); YAML problems are shown at
their line and column. A spec named <name>.archgram.yaml (or .yml, .json)
draws <name>.svg beside it. -o names another file, and creates its folder
when it does not exist.

Themes: auto (light, dark under the reader's dark mode; the default), light, dark.
--split-themes writes <out>.light.svg and <out>.dark.svg from one layout, for a
  page that picks one per reader (GitHub's <picture> with prefers-color-scheme).
--system-font leaves the text to the reader's font instead of embedding Geist.
  The text is still measured with Geist, so a wider system font can crowd or
  overflow a card; embedding (the default) draws exactly what was measured.
--theme-file draws in a project's own colours: a mapping file names the
  project's DTCG resolver, its light and dark inputs, and the token for each
  role (docs/SPEC.md, Theme file).
--preview also writes a still PNG of each theme, <name>.light.png and
  <name>.dark.png, under .archgram/preview/ at the project's top (the nearest
  folder above the drawing with .git), a folder git ignores. archgram draws
  them itself: no browser, no network.
--check writes nothing: it fails when the drawing already there is not the one
  this command would write, or there is none. Give it the options the drawing
  was made with, and the archgram version that drew it.

A node or an edge may name what backs it, its code or a document (source, a
path from the spec's folder). check fails, and build warns, when that is not
there (docs/SPEC.md, Sources).";

/// The spec format this archgram reads, carried in the binary so a spec's
/// writer, a person or an agent, reads the format of the very command that
/// draws it (docs/PRD.md, 6.5).
const SPEC: &str = include_str!("../../../docs/SPEC.md");

/// The rules the skills share, carried in the binary so a skill reads the
/// rules of the very archgram it runs (docs/PRD.md, 6.6).
const GUIDE: &str = include_str!("../../../docs/GUIDE.md");

fn main() -> ExitCode {
    // A panic is archgram's bug, never the spec's: say so, and where to
    // report it, instead of a bare Rust panic.
    std::panic::set_hook(Box::new(|info| {
        eprintln!(
            "archgram {}: an internal error, a bug in archgram: {info}\n\
             Please report it, with the spec, at https://github.com/byAbas/archgram/issues",
            env!("CARGO_PKG_VERSION")
        );
    }));
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        // Help asked after a command, anywhere among its arguments, is still
        // help: never a spec named `--help`.
        [
            "build" | "check" | "diff" | "guide" | "logos" | "spec" | "theme",
            rest @ ..,
        ] if rest.iter().any(|a| matches!(*a, "--help" | "-h")) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        ["check", paths @ ..] if !paths.is_empty() => check_each(paths),
        ["spec"] => {
            print!("{SPEC}");
            ExitCode::SUCCESS
        }
        ["spec", "--brief"] => print_section(("spec", SPEC), "in-brief"),
        ["spec", "--section", name] => print_section(("spec", SPEC), name),
        ["guide"] => {
            print!("{GUIDE}");
            ExitCode::SUCCESS
        }
        ["guide", "--section", name] => print_section(("guide", GUIDE), name),
        ["spec", "--kinds"] => print_kinds(),
        ["theme", "check", path] => theme_check(path),
        ["logos", names @ ..] if !names.is_empty() => print_logos(names),
        ["build", path, rest @ ..] => match build_options(rest) {
            Ok(b) => build(path, b),
            Err(message) => usage_error(&message),
        },
        ["diff", rest @ ..] => match diff_options(rest) {
            Ok((old, new, out, json)) => diff([old, new], &out, json),
            Err(message) => usage_error(&message),
        },
        ["--version" | "-V"] => {
            println!("archgram {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        ["--help" | "-h"] | [] => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        _ => usage_error(&format!("unrecognised arguments: {}", args.join(" "))),
    }
}

/// One section of a document the binary carries, the spec format or the
/// skills' guide, from its `## ` heading to the next: the same document,
/// printed in part (docs/PRD.md 6.5). `name` is the heading or its short
/// form, `theme-file` for `Theme file`.
fn print_section((what, doc): (&str, &'static str), name: &str) -> ExitCode {
    let sections = sections_of(doc);
    match sections.iter().find(|(id, _)| *id == section_id(name)) {
        Some((_, text)) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        None => usage_error(&format!(
            "the {what} has no section \"{}\"; its sections are: {}",
            printable(name),
            sections
                .iter()
                .map(|(id, _)| id.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

/// The kinds of diagram this archgram draws, one a line: the value a
/// spec's `diagram` takes, the section of the format that describes it, and
/// the question it answers (docs/features/diagram-kinds.md). The first
/// two are columns, so a reader or an agent takes them by position.
fn print_kinds() -> ExitCode {
    let kinds = DiagramKind::ALL;
    let name = kinds.iter().map(|k| k.name().len()).max().unwrap_or(0);
    let section = kinds.iter().map(|k| k.section().len()).max().unwrap_or(0);
    for kind in kinds {
        println!(
            "{:name$}  --section {:section$}  {}",
            kind.name(),
            kind.section(),
            kind.question()
        );
    }
    ExitCode::SUCCESS
}

/// The spec format's sections, each with its short name and its text.
fn sections_of(doc: &'static str) -> Vec<(String, &'static str)> {
    let starts: Vec<usize> = doc.match_indices("\n## ").map(|(i, _)| i + 1).collect();
    starts
        .iter()
        .enumerate()
        .map(|(n, &start)| {
            let end = starts.get(n + 1).copied().unwrap_or(doc.len());
            let text = &doc[start..end];
            let heading = text
                .lines()
                .next()
                .unwrap_or_default()
                .trim_start_matches("## ");
            (section_id(heading), text)
        })
        .collect()
}

/// A section's short name: lowercase, with each run of other characters
/// a hyphen, so `Theme file`, `theme file` and `theme-file` are one.
fn section_id(name: &str) -> String {
    name.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// For each name, the logo it stands for in the set this archgram carries,
/// one line each: `<name>: <slug> (<title>)`, the candidates when it stands
/// for several, or that it has none (docs/PRD.md 6.5).
fn print_logos(names: &[&str]) -> ExitCode {
    use archgram_core::logos::{Found, find};
    let icons = Icons::load();
    for name in names {
        let line = match find(name, &icons) {
            Found::Logo(slug, title) => format!("{slug} ({title})"),
            Found::Candidates(list) => format!(
                "no one logo; one of {}",
                list.iter()
                    .map(|(s, t)| format!("{s} ({t})"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Found::None => "no logo".into(),
        };
        println!("{}: {line}", printable(name));
    }
    ExitCode::SUCCESS
}

fn usage_error(message: &str) -> ExitCode {
    eprintln!("archgram: {message}\n\n{USAGE}");
    ExitCode::from(2)
}

/// What `build` was asked for.
struct Build {
    out: Option<PathBuf>,
    options: Options,
    /// Write one file per theme instead of one with both.
    split: bool,
    /// A mapping file for a project's own colours.
    theme_file: Option<String>,
    /// Also write a still PNG of each theme, to check what a reader sees
    /// (docs/features/reader-check.md).
    preview: bool,
    /// Write nothing: say whether the drawing there is the one the spec
    /// draws (docs/PRD.md 6.5).
    check: bool,
}

fn build_options(rest: &[&str]) -> Result<Build, String> {
    let mut out = None;
    let mut options = Options::default();
    let (mut split, mut themed) = (false, false);
    let mut theme_file = None;
    let (mut preview, mut check) = (false, false);
    let mut it = rest.iter();
    while let Some(arg) = it.next() {
        match *arg {
            "-o" | "--output" => out = Some(PathBuf::from(it.next().ok_or("-o needs a file")?)),
            "--theme" => {
                themed = true;
                options.mode = match it.next().copied() {
                    Some("auto") => Mode::Auto,
                    Some("light") => Mode::Light,
                    Some("dark") => Mode::Dark,
                    other => {
                        return Err(format!(
                            "--theme takes auto, light or dark, not {}",
                            other.unwrap_or("nothing")
                        ));
                    }
                };
            }
            "--system-font" => options.embed_font = false,
            "--split-themes" => split = true,
            "--preview" => preview = true,
            "--check" => check = true,
            "--theme-file" => {
                theme_file = Some((*it.next().ok_or("--theme-file needs a file")?).to_owned());
            }
            other => return Err(format!("unrecognised option {other}")),
        }
    }
    if split && themed {
        return Err("--split-themes writes both themes; leave out --theme".into());
    }
    if check && preview {
        return Err("--check writes nothing; leave out --preview".into());
    }
    Ok(Build {
        out,
        options,
        split,
        theme_file,
        preview,
        check,
    })
}

/// What `diff` was asked for: the old spec, the new one, the drawing's
/// file, and whether the changes are printed as JSON.
fn diff_options<'a>(rest: &[&'a str]) -> Result<(&'a str, &'a str, PathBuf, bool), String> {
    let (mut specs, mut out, mut json) = (Vec::new(), None, false);
    let mut it = rest.iter();
    while let Some(arg) = it.next() {
        match *arg {
            "-o" | "--output" => out = Some(PathBuf::from(it.next().ok_or("-o needs a file")?)),
            "--json" => json = true,
            option if option.starts_with('-') => {
                return Err(format!("unrecognised option {option}"));
            }
            spec => specs.push(spec),
        }
    }
    let [old, new] = specs[..] else {
        return Err("diff takes two specs, the old one and the new one".into());
    };
    let out = out.ok_or("diff needs -o, the file to draw in")?;
    Ok((old, new, out, json))
}

/// The text of a spec or theme file given on the command line, read as
/// `files` reads every file: not through a symbolic link, a regular file,
/// within the size limit.
fn read(path: &str) -> Result<String, ExitCode> {
    let cannot = |why: String| {
        eprintln!("archgram: cannot read {path}: {}", printable(&why));
        ExitCode::from(2)
    };
    let root = std::env::current_dir().unwrap_or_default();
    if let Some(link) = files::link_to(&root, Path::new(path)) {
        return Err(cannot(format!(
            "{} is a symbolic link, which archgram does not follow; give the file it leads to",
            link.display()
        )));
    }
    let bytes = files::read_regular(Path::new(path)).map_err(cannot)?;
    String::from_utf8(bytes).map_err(|_| cannot("it is not UTF-8 text".into()))
}

fn report(path: &str, errors: &[SpecError]) -> ExitCode {
    for e in errors {
        eprintln!("{path}:{}", printable(&e.to_string()));
    }
    eprintln!(
        "{} problem{} in {path}",
        errors.len(),
        if errors.len() == 1 { "" } else { "s" }
    );
    ExitCode::from(1)
}

/// `text` with each control character but the line feed written as its
/// escape (`\u{1b}`), so a spec or theme printed back cannot drive the
/// terminal or a CI log.
fn printable(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_control() && c != '\n' {
                c.escape_debug().to_string()
            } else {
                c.to_string()
            }
        })
        .collect()
}

/// The formats a spec may be written in, by its file's extension.
#[derive(Clone, Copy)]
enum Format {
    Json,
    Yaml,
}

fn format_of(path: &str) -> Result<Format, ExitCode> {
    match Path::new(path).extension().and_then(|e| e.to_str()) {
        Some("json") => Ok(Format::Json),
        Some("yaml" | "yml") => Ok(Format::Yaml),
        _ => Err(usage_error(&format!(
            "{path}: a spec ends in .json, .yaml or .yml"
        ))),
    }
}

/// Reads and checks a spec of any kind in its format, each `tech` against
/// the logos archgram carries; a YAML spec's problems are at its lines and
/// columns, and its positions are kept for the problems found later.
fn parse(text: &str, format: Format) -> Result<(Diagram, Option<Positions>), Vec<SpecError>> {
    let (diagram, positions) = match format {
        Format::Json => (archgram_core::parse(text)?, None),
        Format::Yaml => {
            let (diagram, positions) = archgram_yaml::parse_diagram(text)?;
            (diagram, Some(positions))
        }
    };
    let errors = located(diagram.check_logos(&Icons::load()), positions.as_ref());
    if errors.is_empty() {
        Ok((diagram, positions))
    } else {
        Err(errors)
    }
}

/// The problems, each at its line and column when the spec is YAML.
fn located(errors: Vec<SpecError>, positions: Option<&Positions>) -> Vec<SpecError> {
    errors
        .into_iter()
        .map(|e| match positions {
            Some(p) => p.locate(e),
            None => e,
        })
        .collect()
}

/// Each source the code does not have (docs/SPEC.md, Sources), its path
/// looked up from the spec's folder, only under the project's folder
/// (`files::project`, `files::Lookup`). A file is read only to look for a
/// source's words, and nothing of it is printed or kept.
/// Warns of each card whose name only repeats its logo's; the drawing is
/// still made and `check` still passes.
fn warn_names_repeating_logos(path: &str, diagram: &Diagram, positions: Option<&Positions>) {
    for e in located(diagram.names_repeating_logos(&Icons::load()), positions) {
        eprintln!("archgram: warning: {path}:{}", printable(&e.to_string()));
    }
}

fn missing_sources(path: &str, diagram: &Diagram, positions: Option<&Positions>) -> Vec<SpecError> {
    let owned = diagram.owned();
    if archgram_core::sources::count_owned(&owned) == 0 {
        return Vec::new();
    }
    // Real paths, so they compare alike where the system's own paths go
    // through a link (macOS's /tmp) or take a prefix (Windows' `\\?\`).
    // The spec's folder is the command line's, and `read` has already
    // refused a spec reached through a link under the folder archgram runs in.
    let real = |p: &Path| std::fs::canonicalize(p).ok();
    let cwd = std::env::current_dir().ok().and_then(|cwd| real(&cwd));
    let folder = Path::new(path)
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let lookup = match (real(folder), cwd) {
        (Some(folder), Some(cwd)) => {
            files::project(&folder, &cwd).map(|root| files::Lookup::new(root, folder))
        }
        _ => Err("the spec's folder or the folder archgram runs in cannot be found".into()),
    };
    let find = |source: &str, words: &[&str]| match &lookup {
        Ok(lookup) => lookup.find(source, words),
        Err(why) => Found::Unreadable(why.clone()),
    };
    located(
        archgram_core::sources::check_owned(&owned, &find),
        positions,
    )
}

/// Checks every spec, one with problems or not, so one run lists them all
/// (docs/PRD.md 6.5). A name that is no spec's is a wrong command, said
/// before any is checked.
fn check_each(paths: &[&str]) -> ExitCode {
    if let Some(code) = paths.iter().find_map(|path| format_of(path).err()) {
        return code;
    }
    worst(&paths.iter().map(|path| check(path)).collect::<Vec<_>>())
}

/// The exit code of a command that did several things: 2 when a file could
/// not be read, else 1 when one had a problem, else 0.
fn worst(codes: &[ExitCode]) -> ExitCode {
    [ExitCode::from(2), ExitCode::from(1)]
        .into_iter()
        .find(|code| codes.contains(code))
        .unwrap_or(ExitCode::SUCCESS)
}

fn check(path: &str) -> ExitCode {
    let format = match format_of(path) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let text = match read(path) {
        Ok(t) => t,
        Err(code) => return code,
    };
    let (diagram, positions) = match parse(&text, format) {
        Ok(read) => read,
        Err(errors) => return report(path, &errors),
    };
    let missing = missing_sources(path, &diagram, positions.as_ref());
    if !missing.is_empty() {
        return report(path, &missing);
    }
    warn_names_repeating_logos(path, &diagram, positions.as_ref());
    let sources = match archgram_core::sources::count_owned(&diagram.owned()) {
        0 => String::new(),
        1 => ", 1 source found".into(),
        n => format!(", {n} sources found"),
    };
    let parts = match &diagram {
        Diagram::Architecture(spec) => {
            format!("{} nodes, {} edges", spec.nodes.len(), spec.edges.len())
        }
        Diagram::Sequence(seq) => format!(
            "a sequence, {} participants, {} messages",
            seq.participants.len(),
            seq.message_count()
        ),
    };
    println!("{path}: valid ({parts}{sources})");
    ExitCode::SUCCESS
}

fn build(
    path: &str,
    Build {
        out,
        mut options,
        split,
        theme_file,
        preview,
        check,
    }: Build,
) -> ExitCode {
    if let Some(file) = theme_file {
        match load_theme(&file) {
            Ok(imported) => options.colors = Some(imported.colors),
            Err(code) => return code,
        }
    }
    let format = match format_of(path) {
        Ok(f) => f,
        Err(code) => return code,
    };
    let text = match read(path) {
        Ok(t) => t,
        Err(code) => return code,
    };
    let spec = match parse(&text, format) {
        Ok((diagram, positions)) => {
            // The drawing is still worth having; `check` is what fails.
            for e in missing_sources(path, &diagram, positions.as_ref()) {
                eprintln!("archgram: warning: {path}:{}", printable(&e.to_string()));
            }
            warn_names_repeating_logos(path, &diagram, positions.as_ref());
            match diagram {
                Diagram::Architecture(spec) => spec,
                Diagram::Sequence(seq) => {
                    let out = out.unwrap_or_else(|| default_output(path));
                    return build_sequence(path, &seq, (out, split, preview, check), options);
                }
            }
        }
        Err(errors) => return report(path, &errors),
    };
    if options.embed_font {
        warn_uncovered(&archgram_core::uncovered_characters(&spec, &Icons::load()));
    }
    let out = out.unwrap_or_else(|| default_output(path));
    let drawings = if split {
        match archgram_core::draw_themes(&spec, options, &Icons::load()) {
            Ok((light, dark)) => vec![(themed(&out, "light"), light), (themed(&out, "dark"), dark)],
            Err(errors) => return report(path, &errors),
        }
    } else {
        match archgram_core::draw_with(&spec, options, &Icons::load()) {
            Ok(drawing) => vec![(out.clone(), drawing)],
            Err(errors) => return report(path, &errors),
        }
    };
    if let Some((_, drawing)) = drawings.first()
        && drawing.width > archgram_core::readable_width(&spec)
    {
        eprintln!(
            "archgram: warning: {path}: {}",
            too_wide(&spec, options, drawing)
        );
    }
    if check {
        return check_drawings(path, &drawings);
    }
    let counts = drawings.first().and_then(|(_, d)| d.layout);
    let code = write_drawings(drawings);
    if code != ExitCode::SUCCESS {
        return code;
    }
    if let Some(c) = counts {
        println!("{}", layout_line(c));
    }
    if !preview {
        return code;
    }
    match archgram_core::draw_themes(&spec, options, &Icons::load()) {
        Ok((light, dark)) => write_previews(&out, &light.svg, &dark.svg),
        Err(errors) => report(path, &errors),
    }
}

/// Draws two architecture specs as one diagram, each part the change
/// added, removed or changed marked, and prints the changes
/// (docs/features/diff.md). A difference is not a failure.
fn diff(paths: [&str; 2], out: &Path, json: bool) -> ExitCode {
    // A wrong name is a wrong command, said before either is read.
    if let Some(code) = paths.iter().find_map(|path| format_of(path).err()) {
        return code;
    }
    let (old, new) = match paths.map(architecture) {
        [Ok(old), Ok(new)] => (old, new),
        read => {
            return worst(&read.into_iter().filter_map(Result::err).collect::<Vec<_>>());
        }
    };
    let together = format!("{} and {} together", paths[0], paths[1]);
    let diff = match archgram_core::diff::compare(&old, &new) {
        Ok(diff) => diff,
        Err(errors) => return report(&together, &errors),
    };
    let options = Options::default();
    let icons = Icons::load();
    warn_uncovered(&archgram_core::uncovered_characters(&diff.spec, &icons));
    let drawing = match archgram_core::draw_diff(&diff, options, &icons) {
        Ok(drawing) => drawing,
        Err(errors) => return report(&together, &errors),
    };
    if drawing.width > archgram_core::readable_width(&diff.spec) {
        eprintln!(
            "archgram: warning: {together}: {}",
            too_wide(&diff.spec, options, &drawing)
        );
    }
    let wrote = match write_drawing(out, &drawing) {
        Ok(wrote) => wrote,
        Err(code) => return code,
    };
    if json {
        println!("{}", diff.json());
    } else {
        println!("{}\n{wrote}", printable(&diff.text()));
    }
    ExitCode::SUCCESS
}

/// The architecture spec at `path`, read and checked as `build` reads it;
/// its problems are printed, and another kind of diagram is one.
fn architecture(path: &str) -> Result<Spec, ExitCode> {
    let format = format_of(path)?;
    let (diagram, positions) =
        parse(&read(path)?, format).map_err(|errors| report(path, &errors))?;
    match diagram {
        Diagram::Architecture(spec) => Ok(spec),
        Diagram::Sequence(_) => {
            let problem = SpecError {
                location: archgram_core::Location::Pointer("/diagram".into()),
                message: "a sequence; diff compares architecture specs".into(),
            };
            Err(report(path, &located(vec![problem], positions.as_ref())))
        }
    }
}

/// The layout's counts as `build` prints them, one line in a fixed form
/// that a person reads and a script parses (docs/features/approved-drawing.md).
fn layout_line(c: archgram_core::layout::report::Counts) -> String {
    format!(
        "layout: {} crossings, {} lines through a frame, {} lines running back, {} cards reached side by side",
        c.crossings, c.through_frames, c.running_back, c.side_by_side
    )
}

/// Draws a sequence (docs/features/sequence.md) into `out`, or one file
/// for each theme, and warns, still drawing, when it is wider than keeps
/// its text readable where it is shown.
fn build_sequence(
    path: &str,
    seq: &archgram_core::sequence::Sequence,
    (out, split, preview, check): (PathBuf, bool, bool, bool),
    options: Options,
) -> ExitCode {
    let icons = Icons::load();
    if options.embed_font {
        warn_uncovered(&archgram_core::uncovered_sequence_characters(seq, &icons));
    }
    let drawings = if split {
        let (light, dark) = archgram_core::draw_sequence_themes(seq, options, &icons);
        vec![(themed(&out, "light"), light), (themed(&out, "dark"), dark)]
    } else {
        vec![(
            out.clone(),
            archgram_core::draw_sequence(seq, options, &icons),
        )]
    };
    let limit = archgram_core::readable_width(&seq.as_spec());
    if let Some((_, drawing)) = drawings.first()
        && drawing.width > limit
    {
        let place = shown_place(seq.shown_width);
        eprintln!(
            "archgram: warning: {path}: the drawing is {:.0} px wide, wider than the {limit:.0} px {place}; merge or leave out participants, shorten the longest labels, or split it in two",
            drawing.width
        );
    }
    if check {
        return check_drawings(path, &drawings);
    }
    let code = write_drawings(drawings);
    if !preview || code != ExitCode::SUCCESS {
        return code;
    }
    let (light, dark) = archgram_core::draw_sequence_themes(seq, options, &icons);
    write_previews(&out, &light.svg, &dark.svg)
}

/// Writes the still preview of each theme, `<name>.light.png` and
/// `<name>.dark.png`, where [`preview_files`] says, and says what it wrote
/// (docs/features/reader-check.md, docs/features/approved-drawing.md).
fn write_previews(out: &Path, light: &str, dark: &str) -> ExitCode {
    let files = match preview_files(out) {
        Ok(files) => files,
        Err(e) => {
            eprintln!("archgram: cannot write the previews: {e}");
            return ExitCode::from(2);
        }
    };
    for ((theme, svg), file) in [("light", light), ("dark", dark)].into_iter().zip(files) {
        let png = match preview::png(svg) {
            Ok(png) => png,
            Err(e) => {
                eprintln!("archgram: cannot draw the {theme} preview: {e}");
                return ExitCode::from(2);
            }
        };
        if let Err(e) = write_bytes_replacing(&file, &png) {
            eprintln!("archgram: cannot write {}: {e}", file.display());
            return ExitCode::from(2);
        }
        println!("wrote {} (the still preview, {theme})", file.display());
    }
    ExitCode::SUCCESS
}

/// Where the previews of the drawing at `out` go, light then dark: under
/// `.archgram/preview/` in the project's top folder, the nearest one above
/// the drawing that holds `.git`, else the drawing's own, at the drawing's
/// path inside it, so two drawings of one name never share a preview.
/// `.archgram/` gets a `.gitignore` of `*` when it has none, so git leaves
/// the folder out without a change to the project's own. A symlink on the
/// way is refused, never followed, so a project cannot aim a preview at
/// another folder. The folders are created; the drawing's already is.
fn preview_files(out: &Path) -> std::io::Result<[PathBuf; 2]> {
    let refuse = |what: &Path| {
        std::io::Error::other(format!("{} is a symlink, not a folder", what.display()))
    };
    let cwd = std::env::current_dir()?;
    let drawing = cwd.join(out);
    let name = drawing
        .file_name()
        .ok_or_else(|| std::io::Error::other("the drawing has no file name"))?;
    // Checked before the folder is resolved, which would follow a link and
    // choose the project's top from where it leads.
    if let Some(link) = link_under(&cwd, drawing.parent().unwrap_or(&cwd)) {
        return Err(std::io::Error::other(format!(
            "{} is a symbolic link, which archgram does not follow",
            link.display()
        )));
    }
    let folder = std::fs::canonicalize(drawing.parent().unwrap_or(&cwd))?;
    let top = folder
        .ancestors()
        .find(|a| a.join(".git").exists())
        .unwrap_or(&folder);
    let inside = folder.strip_prefix(top).unwrap_or(Path::new(""));
    let archgram = top.join(".archgram");
    let mut at = archgram.clone();
    for part in Path::new("preview").join(inside).components() {
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(refuse(&at));
        }
        at.push(part);
    }
    if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
        return Err(refuse(&at));
    }
    std::fs::create_dir_all(&at)?;
    let ignore = archgram.join(".gitignore");
    if std::fs::symlink_metadata(&ignore).is_err() {
        use std::io::Write;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&ignore)?
            .write_all(b"*\n")?;
    }
    // Said as the drawing was named: from where it ran, when it was relative.
    let shown = |file: PathBuf| match std::fs::canonicalize(&cwd) {
        Ok(here) if out.is_relative() => file
            .strip_prefix(&here)
            .map(Path::to_path_buf)
            .unwrap_or(file),
        _ => file,
    };
    let file = |theme: &str| shown(at.join(Path::new(name).with_extension(format!("{theme}.png"))));
    Ok([file("light"), file("dark")])
}

/// The symbolic link on the way to the folder `folder`, when it is under
/// `cwd`, where the project's files are and a link may have come with
/// them. A folder outside it is the caller's own choice, such as macOS's
/// `/tmp`, itself a link, and is not checked.
fn link_under(cwd: &Path, folder: &Path) -> Option<PathBuf> {
    files::link_to(cwd, folder).filter(|link| link.starts_with(cwd))
}

/// Writes each drawing to its file and says what it wrote.
fn write_drawings(drawings: Vec<(PathBuf, archgram_core::Drawing)>) -> ExitCode {
    for (file, drawing) in drawings {
        match write_drawing(&file, &drawing) {
            Ok(wrote) => println!("{wrote}"),
            Err(code) => return code,
        }
    }
    ExitCode::SUCCESS
}

/// Writes a drawing to its file, its folder created when missing, and
/// returns what it wrote, to say. A folder on the way that is a symbolic
/// link is refused ([`link_under`]), as one on the way to a spec is: it may
/// have come with the project and lead out of it.
fn write_drawing(file: &Path, drawing: &archgram_core::Drawing) -> Result<String, ExitCode> {
    let cwd = std::env::current_dir().unwrap_or_default();
    if let Some(folder) = file.parent().filter(|f| !f.as_os_str().is_empty()) {
        if let Some(link) = link_under(&cwd, folder) {
            eprintln!(
                "archgram: cannot write {}: {} is a symbolic link, which archgram does not follow; name the folder it leads to",
                file.display(),
                link.display()
            );
            return Err(ExitCode::from(2));
        }
        if let Err(e) = std::fs::create_dir_all(folder) {
            eprintln!(
                "archgram: cannot create the folder {}: {e}",
                folder.display()
            );
            return Err(ExitCode::from(2));
        }
    }
    if let Err(e) = write_replacing(file, &drawing.svg) {
        eprintln!("archgram: cannot write {}: {e}", file.display());
        return Err(ExitCode::from(2));
    }
    Ok(format!(
        "wrote {} ({:.0} × {:.0} px, {})",
        file.display(),
        drawing.width,
        drawing.height,
        match drawing.direction {
            Direction::Down => "top to bottom",
            Direction::Right | Direction::Auto => "left to right",
        }
    ))
}

/// Says of each drawing whether the file there is what `spec` draws, and
/// writes nothing (docs/PRD.md 6.5). The file is read as `files` reads
/// every file, and not through a symbolic link.
fn check_drawings(spec: &str, drawings: &[(PathBuf, archgram_core::Drawing)]) -> ExitCode {
    let cwd = std::env::current_dir().unwrap_or_default();
    let check = |(file, drawing): &(PathBuf, archgram_core::Drawing)| {
        let shown = file.display();
        if let Some(link) = files::link_to(&cwd, file) {
            eprintln!(
                "archgram: cannot read {shown}: {} is a symbolic link, which archgram does not follow",
                link.display()
            );
            return ExitCode::from(2);
        }
        if std::fs::symlink_metadata(file).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound)
        {
            eprintln!(
                "archgram: {shown} is not there; run the same command without --check to draw it"
            );
            return ExitCode::from(1);
        }
        match files::read_regular(file) {
            Ok(there) if is_drawing(&there, &drawing.svg) => {
                println!("{shown}: up to date with {spec}");
                ExitCode::SUCCESS
            }
            Ok(_) => {
                eprintln!(
                    "archgram: {shown} is not what {spec} draws; run the same command without --check to draw it again"
                );
                ExitCode::from(1)
            }
            Err(why) => {
                eprintln!("archgram: cannot read {shown}: {why}");
                ExitCode::from(2)
            }
        }
    };
    worst(&drawings.iter().map(check).collect::<Vec<_>>())
}

/// Whether the file's bytes are the drawing `svg`, as written or with each
/// line end turned into CRLF, as git may check a text file out on Windows.
fn is_drawing(there: &[u8], svg: &str) -> bool {
    there == svg.as_bytes()
        || std::str::from_utf8(there).is_ok_and(|text| text.replace("\r\n", "\n") == svg)
}

/// Where a drawing is shown, as a warning about its width says it: at the
/// width the spec names, or in a README on GitHub.
fn shown_place(shown_width: Option<f64>) -> String {
    match shown_width {
        Some(shown) => format!("that keep its text readable at the {shown:.0} px it is shown at"),
        None => "a README on GitHub shows at a readable size".to_owned(),
    }
}

/// Warns of the characters the embedded font lacks, which the reader's
/// font will draw.
fn warn_uncovered(missing: &[char]) {
    if missing.is_empty() {
        return;
    }
    let list = missing
        .iter()
        .map(|c| format!("{c} (U+{:04X})", u32::from(*c)))
        .collect::<Vec<_>>()
        .join(" ");
    eprintln!(
        "archgram: warning: the embedded font lacks {}; the reader's font will draw {}: {}",
        if missing.len() == 1 {
            "a character"
        } else {
            "some characters"
        },
        if missing.len() == 1 { "it" } else { "them" },
        list
    );
}

/// What to say of a drawing wider than keeps its text readable where it
/// is shown (docs/features/shown-width.md), and what would bring it
/// within: the other direction, written in the spec, when that one fits;
/// otherwise two diagrams. `auto` has already chosen the narrower.
fn too_wide(spec: &Spec, options: Options, drawing: &archgram_core::Drawing) -> String {
    let limit = archgram_core::readable_width(spec);
    let place = shown_place(spec.shown_width);
    let other = match drawing.direction {
        Direction::Down => Some((Direction::Right, "right")),
        Direction::Right | Direction::Auto if spec.direction != Direction::Auto => {
            Some((Direction::Down, "down"))
        }
        Direction::Right | Direction::Auto => None,
    };
    let turned = other.and_then(|(direction, name)| {
        let turned = Spec {
            direction,
            ..spec.clone()
        };
        archgram_core::draw_with(&turned, options, &Icons::load())
            .ok()
            .filter(|d| d.width <= limit)
            .map(|d| {
                format!(
                    "write `direction: {name}`, which draws it {:.0} px wide, or split it in two",
                    d.width
                )
            })
    });
    let advice = turned.unwrap_or_else(|| "split it into two diagrams".to_owned());
    format!(
        "the drawing is {:.0} px wide, wider than the {limit:.0} px {place}; {advice}",
        drawing.width
    )
}

/// Writes `contents` to `path` as a new file beside it, renamed over the
/// old one, as Turborepo restores its cache: a symlink at `path` is
/// replaced, never followed, so a spec cannot aim the drawing at another
/// file, and a reader never sees half a drawing.
fn write_replacing(path: &Path, contents: &str) -> std::io::Result<()> {
    write_bytes_replacing(path, contents.as_bytes())
}

/// [`write_replacing`] for bytes, such as a preview's PNG.
fn write_bytes_replacing(path: &Path, contents: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let name = path
        .file_name()
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "not a file name"))?;
    let temporary = path.with_file_name(format!(
        ".{}.{}.tmp",
        name.to_string_lossy(),
        std::process::id()
    ));
    // `create_new` refuses any file already there, a symlink too.
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)
        .and_then(|mut file| file.write_all(contents));
    let renamed = written.and_then(|()| std::fs::rename(&temporary, path));
    if renamed.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    renamed
}

/// Where a spec draws when `-o` names no file (docs/SPEC.md, Formats):
/// `harness.archgram.yaml` draws `harness.svg` beside it, so the drawing
/// keeps a plain name; any other spec draws its own name with `.svg`.
fn default_output(spec: &str) -> PathBuf {
    let path = Path::new(spec);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or_default();
    for suffix in [".archgram.yaml", ".archgram.yml", ".archgram.json"] {
        if let Some(stem) = name.strip_suffix(suffix)
            && !stem.is_empty()
        {
            return path.with_file_name(format!("{stem}.svg"));
        }
    }
    path.with_extension("svg")
}

/// `diagram.svg` as `diagram.light.svg`, for one theme's file.
fn themed(out: &Path, theme: &str) -> PathBuf {
    out.with_extension(format!("{theme}.svg"))
}

/// Reads a theme's mapping file and the tokens it names, each file by its
/// path beside the mapping and only under the mapping's folder; prints the
/// problems if there are any.
fn load_theme(path: &str) -> Result<archgram_core::theme::Imported, ExitCode> {
    read(path)?;
    // The core joins paths with `/` alone, so it is handed the mapping's
    // name and each file's path from there. Each file is found from the
    // folder as written, where Windows reads `/` and `..` too, and held to
    // the folder's real path, which on Windows is a `\\?\` path that
    // reads neither.
    let real = std::fs::canonicalize(path).map_err(|e| {
        eprintln!("archgram: cannot read {path}: {e}");
        ExitCode::from(2)
    })?;
    let written = Path::new(path).parent().unwrap_or(Path::new(""));
    let (Some(folder), Some(name)) = (real.parent(), real.file_name().and_then(|n| n.to_str()))
    else {
        eprintln!("archgram: {path} is not a file in a folder");
        return Err(ExitCode::from(2));
    };
    let from_disk = |p: &str| read_under(folder, written, p);
    archgram_core::theme::import(name, &from_disk).map_err(|errors| {
        for e in &errors {
            eprintln!("{}", printable(&e.to_string()));
        }
        eprintln!(
            "{} problem{} in the theme {path}",
            errors.len(),
            if errors.len() == 1 { "" } else { "s" }
        );
        ExitCode::from(1)
    })
}

/// The text of the file at `name`, from the mapping file's folder as
/// written (`written`), when its real path is under `folder`, as Turborepo
/// keeps a workspace's files within its repository: neither `..` nor an
/// absolute path nor a symbolic link leads a theme out of its project, no
/// link under the folder is followed at all, and only a regular file is
/// read, within the size limit (SECURITY.md, What archgram reads).
fn read_under(folder: &Path, written: &Path, name: &str) -> Result<String, String> {
    // Outside by its text alone, before the disk is looked at: whether a
    // file is there or not, the answer is the same. From an absolute base,
    // so a mapping in the current folder (written as "") is held too.
    let written = &std::env::current_dir().unwrap_or_default().join(written);
    let base = files::lexical(written);
    let Ok(below) = files::lexical(&written.join(name))
        .strip_prefix(&base)
        .map(Path::to_path_buf)
    else {
        return Err(
            "the file is outside the mapping file's folder, and archgram reads only the files under it"
                .into(),
        );
    };
    // As written, and part by part as the system splits it, so a Windows
    // `\` hides no name from the check.
    let parts = below
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/");
    if let Some(why) = archgram_core::sources::private_part(name)
        .or_else(|| archgram_core::sources::private_part(&parts))
    {
        return Err(why);
    }
    if files::link_to(written, Path::new(name)).is_some() {
        return Err(
            "the file is reached through a symbolic link under the mapping file's folder, which archgram does not follow"
                .into(),
        );
    }
    // The name judged above must be the one opened: a system that folds
    // letters would open `server.key` for `server.\u{212a}ey`.
    files::spelt_on_disk(&base, &below)?;
    let path = written.join(name);
    let path = path.as_path();
    let cannot = |_| "the file cannot be read".to_owned();
    let real = std::fs::canonicalize(path).map_err(cannot)?;
    if !real.starts_with(folder) {
        // Not the folder's real path: on Windows it is a `\\?\` path, which
        // std::fs::canonicalize warns other programs may not read.
        return Err(
            "the file is outside the mapping file's folder, and archgram reads only the files under it"
                .into(),
        );
    }
    let bytes = files::read_regular(&real)?;
    String::from_utf8(bytes).map_err(|_| "the file is not UTF-8 text".into())
}

fn theme_check(path: &str) -> ExitCode {
    let imported = match load_theme(path) {
        Ok(i) => i,
        Err(code) => return code,
    };
    // The role column is as wide as the longest role's name.
    let width = Role::ALL.iter().map(|r| r.name().len()).max().unwrap_or(0);
    for (name, roles) in [("light", &imported.light), ("dark", &imported.dark)] {
        println!("{name}:");
        for (role, source, colour) in roles {
            let from = source
                .as_deref()
                .map_or_else(|| "(mono)".to_owned(), |id| format!("{{{id}}}"));
            println!("  {:<width$} {colour}  {}", role.name(), printable(&from));
        }
    }
    println!("{path}: every pair keeps its contrast in both themes");
    ExitCode::SUCCESS
}
