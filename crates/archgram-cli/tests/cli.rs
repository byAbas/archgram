//! The `archgram` command as a user runs it: files in, files out, exit codes.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn archgram(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_archgram"))
        .args(args)
        .output()
        .expect("the binary runs")
}

fn example(name: &str) -> String {
    format!("{}/../../examples/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// A fresh directory for one test's files, by its real path: on macOS the
/// temporary folder is under `/var`, a symbolic link archgram does not
/// follow (SECURITY.md, What archgram reads).
fn scratch(test: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("archgram-cli-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(&dir).unwrap()
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

#[test]
fn split_themes_writes_one_file_per_theme() {
    let dir = scratch("split");
    let out = dir.join("linkshort.svg");
    let run = archgram(&[
        "build",
        &example("linkshort.json"),
        "-o",
        out.to_str().unwrap(),
        "--split-themes",
    ]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let (light, dark) = (
        read(&dir.join("linkshort.light.svg")),
        read(&dir.join("linkshort.dark.svg")),
    );
    assert!(!dir.join("linkshort.svg").exists());
    for svg in [&light, &dark] {
        assert!(!svg.contains("prefers-color-scheme"), "one theme per file");
    }
    assert_ne!(light, dark);
    // Each is what --theme draws alone.
    let alone = dir.join("alone.svg");
    for (theme, split) in [("light", &light), ("dark", &dark)] {
        let run = archgram(&[
            "build",
            &example("linkshort.json"),
            "-o",
            alone.to_str().unwrap(),
            "--theme",
            theme,
        ]);
        assert!(run.status.success());
        assert_eq!(&read(&alone), split, "{theme}");
    }
}

#[test]
fn split_themes_and_one_theme_do_not_mix() {
    let run = archgram(&[
        "build",
        &example("linkshort.json"),
        "--split-themes",
        "--theme",
        "dark",
    ]);
    assert_eq!(run.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&run.stderr).contains("leave out --theme"));
}

#[test]
fn a_yaml_spec_is_read_and_its_problems_located() {
    let dir = scratch("yaml");
    let spec = dir.join("bad.yaml");
    std::fs::write(
        &spec,
        "archgram: 1\ntitle: t\ndescription: d\nnodes:\n  - { id: a, kind: service, label: A, lable: B }\n",
    )
    .unwrap();
    let run = archgram(&["check", spec.to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&run.stderr).contains("bad.yaml:5:"),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let run = archgram(&["check", &example("linkshort.json").replace(".json", ".txt")]);
    assert_eq!(run.status.code(), Some(2));
}

/// A copy of the folder `from` at `to`, files and folders.
fn copy_folder(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy_folder(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

/// A mapping of archgram's own tokens, every role to its own token, in
/// `dir`, with a copy of the tokens beside it.
fn own_theme(dir: &Path, extra_role: &str) -> PathBuf {
    let tokens = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design-system/tokens");
    copy_folder(&tokens, &dir.join("tokens"));
    own_mapping(dir, "tokens/design.resolver.json", extra_role)
}

/// The mapping of archgram's own tokens in `dir`, naming `resolver`.
fn own_mapping(dir: &Path, resolver: &str, extra_role: &str) -> PathBuf {
    let roles = [
        "badge",
        "canvas",
        "card",
        "card-edge",
        "connector",
        "frame",
        "icon-ai",
        "icon-build",
        "icon-client",
        "icon-core",
        "signal-core",
        "signal-pass",
        "signal-refusal",
        "text",
        "text-muted",
    ]
    .iter()
    .map(|r| format!(r#""{r}": "color.{r}""#))
    .collect::<Vec<_>>()
    .join(", ");
    let mapping = format!(
        r#"{{ "version": 1, "resolver": "{resolver}", "roles": {{ {roles}{extra_role} }},
        "themes": {{ "light": {{ "inputs": {{ "theme": "light" }} }}, "dark": {{ "inputs": {{ "theme": "dark" }} }} }} }}"#
    );
    let path = dir.join("archgram.theme.json");
    std::fs::write(&path, mapping).unwrap();
    path
}

#[test]
fn a_theme_file_is_checked_and_drawn_with() {
    let dir = scratch("theme");
    let theme = own_theme(&dir, "");
    let run = archgram(&["theme", "check", theme.to_str().unwrap()]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let shown = String::from_utf8_lossy(&run.stdout);
    assert!(
        shown.contains("card-edge      #d4d4d4  {color.card-edge}"),
        "{shown}"
    );
    // archgram's own tokens draw what the built-in palette draws.
    let (with, without) = (dir.join("with.svg"), dir.join("without.svg"));
    let spec = example("kinds.json");
    let a = archgram(&[
        "build",
        &spec,
        "-o",
        with.to_str().unwrap(),
        "--theme-file",
        theme.to_str().unwrap(),
    ]);
    let b = archgram(&["build", &spec, "-o", without.to_str().unwrap()]);
    assert!(a.status.success() && b.status.success());
    assert!(
        read(&with) == read(&without),
        "the own tokens draw differently"
    );
}

#[test]
fn a_broken_theme_file_is_a_problem_not_a_drawing() {
    let dir = scratch("theme-broken");
    let theme = own_theme(&dir, r#", "paper": "color.card""#);
    let run = archgram(&["theme", "check", theme.to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&run.stderr)
            .contains("/roles/paper: `paper` is not an archgram role")
    );
    let out = dir.join("never.svg");
    let run = archgram(&[
        "build",
        &example("kinds.json"),
        "-o",
        out.to_str().unwrap(),
        "--theme-file",
        theme.to_str().unwrap(),
    ]);
    assert_eq!(run.status.code(), Some(1));
    assert!(!out.exists());
}

/// A spec's own text printed back in a problem cannot drive the terminal:
/// its control characters are written as escapes.
#[test]
fn problems_print_control_characters_as_escapes() {
    let dir = scratch("escapes");
    let spec = dir.join("spec.json");
    std::fs::write(
        &spec,
        r#"{ "archgram": 1, "title": "t", "description": "d", "palette": "x\u001b[2J",
            "nodes": [{ "id": "a", "kind": "service", "label": "A" }] }"#,
    )
    .unwrap();
    let run = archgram(&["check", spec.to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&run.stderr);
    assert!(!stderr.contains('\u{1b}'), "{stderr}");
    assert!(stderr.contains(r"unknown palette `x\u{1b}[2J`"), "{stderr}");
}

/// The drawing replaces a symlink at its path and never writes through it,
/// so a spec's repository cannot aim it at another file.
#[cfg(unix)]
#[test]
fn a_symlink_at_the_output_is_replaced_not_followed() {
    let dir = scratch("symlink");
    let elsewhere = dir.join("elsewhere.txt");
    std::fs::write(&elsewhere, "keep me").unwrap();
    let out = dir.join("diagram.svg");
    std::os::unix::fs::symlink(&elsewhere, &out).unwrap();
    let run = archgram(&[
        "build",
        &example("linkshort.json"),
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(read(&elsewhere), "keep me");
    assert!(!std::fs::symlink_metadata(&out).unwrap().is_symlink());
    assert!(read(&out).starts_with("<svg"));
    let left: Vec<_> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(left.len(), 2, "no temporary file left: {left:?}");
}

/// A folder on the way to the output that is a link, which a pull request
/// can add, is refused, never followed: neither the drawing, a theme's
/// drawing, nor a preview lands where it leads.
#[cfg(unix)]
#[test]
fn a_symlinked_folder_on_the_way_to_the_output_is_refused() {
    let dir = scratch("output-midlink");
    let elsewhere = scratch("output-elsewhere");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, dir.join("docs/img")).unwrap();
    std::fs::copy(example("linkshort.json"), dir.join("shop.json")).unwrap();
    for out in [
        &["-o", "docs/img/shop.svg"][..],
        &["-o", "docs/img/new/shop.svg", "--split-themes"],
        &["-o", "docs/img/shop.svg", "--preview"],
    ] {
        let run = archgram_in(&dir, &[&["build", "shop.json"][..], out].concat());
        assert_eq!(run.status.code(), Some(2), "{out:?}: {}", stderr(&run));
        assert!(
            stderr(&run).contains("is a symbolic link"),
            "{out:?}: {}",
            stderr(&run)
        );
        let left: Vec<_> = std::fs::read_dir(&elsewhere).unwrap().collect();
        assert!(left.is_empty(), "{out:?} wrote through the link: {left:?}");
    }

    // A folder outside the one archgram runs in is the caller's own
    // choice, a link too (macOS's /tmp is one), and is written to.
    let outside = scratch("output-outside");
    std::os::unix::fs::symlink(&elsewhere, outside.join("img")).unwrap();
    let out = outside.join("img/shop.svg");
    let run = archgram_in(&dir, &["build", "shop.json", "-o", out.to_str().unwrap()]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(elsewhere.join("shop.svg").is_file());
}

/// A junction at `link` to the folder `target`: Windows's folder link,
/// which any user can make, where a symbolic link needs a right that a
/// runner may lack. `mklink` takes no `\\?\` path, which `scratch` gives.
#[cfg(windows)]
fn junction(link: &Path, target: &Path) {
    let plain = |p: &Path| {
        let p = p.to_string_lossy();
        p.strip_prefix(r"\\?\").unwrap_or(&p).to_owned()
    };
    let made = Command::new("cmd")
        .args(["/C", "mklink", "/J", &plain(link), &plain(target)])
        .output()
        .expect("cmd runs");
    assert!(
        made.status.success(),
        "mklink /J: {}",
        String::from_utf8_lossy(&made.stdout)
    );
}

/// On Windows a junction is a symbolic link to archgram (Rust's
/// `is_symlink` counts every name-surrogate reparse point): a folder on
/// the way to the output that is one is refused, and nothing lands where
/// it leads.
#[cfg(windows)]
#[test]
fn a_junction_on_the_way_to_the_output_is_refused() {
    let dir = scratch("output-junction");
    let elsewhere = scratch("output-junction-elsewhere");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    junction(&dir.join("docs").join("img"), &elsewhere);
    std::fs::copy(example("linkshort.json"), dir.join("shop.json")).unwrap();
    for out in [
        &["-o", "docs/img/shop.svg"][..],
        &["-o", "docs/img/new/shop.svg", "--split-themes"],
        &["-o", "docs/img/shop.svg", "--preview"],
    ] {
        let run = archgram_in(&dir, &[&["build", "shop.json"][..], out].concat());
        assert_eq!(run.status.code(), Some(2), "{out:?}: {}", stderr(&run));
        assert!(
            stderr(&run).contains("is a symbolic link"),
            "{out:?}: {}",
            stderr(&run)
        );
        let left: Vec<_> = std::fs::read_dir(&elsewhere).unwrap().collect();
        assert!(
            left.is_empty(),
            "{out:?} wrote through the junction: {left:?}"
        );
    }
}

/// On Windows a theme's file is not read through a junction under the
/// mapping file's folder, as it is not through a symbolic link.
#[cfg(windows)]
#[test]
fn a_theme_is_not_read_through_a_junction() {
    let dir = scratch("theme-junction");
    own_theme(&dir, "");
    junction(&dir.join("linked"), &dir.join("tokens"));
    let theme = own_mapping(&dir, "linked/design.resolver.json", "");
    let run = archgram(&["theme", "check", theme.to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(1), "{}", stderr(&run));
    assert!(stderr(&run).contains("symbolic link"), "{}", stderr(&run));
}

/// On Windows a name that the system reads as a secret file's, though
/// written otherwise, is refused: a trailing dot, the file's default data
/// stream (`::$DATA`) and its short 8.3 name all open the file, and none
/// is a name its folder lists.
#[cfg(windows)]
#[test]
fn a_theme_file_windows_reads_by_another_name_is_refused() {
    let dir = scratch("theme-windows-names");
    own_theme(&dir, "");
    let resolver = read(&dir.join("tokens/design.resolver.json"));
    let secret = dir.join("tokens").join("my-private-server.key");
    std::fs::write(&secret, &resolver).unwrap();
    let mut names = vec![
        "tokens/my-private-server.key.".to_owned(),
        "tokens/my-private-server.key::$DATA".to_owned(),
    ];
    // The short name, when the volume makes them; Windows can turn them off.
    let short = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "(New-Object -ComObject Scripting.FileSystemObject).GetFile('{}').ShortName",
                secret.to_string_lossy().trim_start_matches(r"\\?\")
            ),
        ])
        .output()
        .expect("powershell runs");
    let short = String::from_utf8_lossy(&short.stdout).trim().to_owned();
    if short.contains('~') {
        names.push(format!("tokens/{short}"));
    } else {
        println!("this volume makes no short names; the 8.3 case is not run");
    }
    for name in names {
        let theme = own_mapping(&dir, &name, "");
        let run = archgram(&["theme", "check", theme.to_str().unwrap()]);
        assert_eq!(run.status.code(), Some(1), "{name}: {}", stderr(&run));
        let said = stderr(&run);
        assert!(
            said.contains("the file cannot be read") || said.contains("commonly holds secrets"),
            "{name}: {said}"
        );
    }
}

/// A theme reads only the files under its mapping's folder: `..`, an
/// absolute path and a symlink cannot lead it out.
#[test]
fn a_theme_reads_only_under_its_folder() {
    let dir = scratch("theme-folder");
    own_theme(&dir, "");
    let inside = dir.join("project");
    std::fs::create_dir_all(&inside).unwrap();
    // The absolute path goes into JSON, so a Windows path's `\` is escaped.
    let outside = std::fs::canonicalize(dir.join("tokens/design.resolver.json")).unwrap();
    let absolute = outside.to_str().unwrap().replace('\\', "\\\\");
    let resolvers = ["../tokens/design.resolver.json".to_owned(), absolute];
    // A symlink needs rights on Windows that a runner may lack; the other
    // two leave the folder there as well.
    #[cfg(unix)]
    let resolvers = {
        std::os::unix::fs::symlink(dir.join("tokens"), inside.join("linked")).unwrap();
        let [up, absolute] = resolvers;
        vec![up, absolute, "linked/design.resolver.json".to_owned()]
    };
    for resolver in resolvers {
        let theme = own_mapping(&inside, &resolver, "");
        let run = archgram(&["theme", "check", theme.to_str().unwrap()]);
        assert_eq!(run.status.code(), Some(1), "{resolver}");
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert!(
            stderr.contains("the mapping file's folder"),
            "{resolver}: {stderr}"
        );
    }
}

/// A theme's file is read only by the name it has on disk, so a name that
/// a system folds into a secret file's (macOS folds `ſ` to `s` and the
/// Kelvin sign to `k`) never reaches it past the list of such names.
#[test]
fn a_theme_reads_a_file_only_by_its_name_on_disk() {
    let dir = scratch("theme-folded");
    own_theme(&dir, "");
    let resolver = read(&dir.join("tokens/design.resolver.json"));
    std::fs::create_dir_all(dir.join("tokens/.aws")).unwrap();
    std::fs::write(dir.join("tokens/.aws/design.resolver.json"), &resolver).unwrap();
    std::fs::write(dir.join("tokens/server.key"), &resolver).unwrap();
    for name in [
        "tokens/.aw\u{17f}/design.resolver.json",
        "tokens/server.\u{212a}ey",
    ] {
        let theme = own_mapping(&dir, name, "");
        let run = archgram(&["theme", "check", theme.to_str().unwrap()]);
        assert_eq!(run.status.code(), Some(1), "{name}: {}", stderr(&run));
        assert!(
            stderr(&run).contains("the file cannot be read"),
            "{name}: {}",
            stderr(&run)
        );
    }
    let theme = own_mapping(&dir, "tokens/Design.resolver.json", "");
    let run = archgram(&["theme", "check", theme.to_str().unwrap()]);
    assert!(
        stderr(&run).contains("`Design.resolver.json` is `design.resolver.json` on disk"),
        "{}",
        stderr(&run)
    );
}

/// A spec named `<name>.archgram.yaml` (or `.yml`, `.json`) draws
/// `<name>.svg` beside it, and one theme per file as `<name>.light.svg`;
/// any other spec draws its own name with `.svg` (docs/SPEC.md, Formats).
#[test]
fn an_archgram_spec_draws_its_plain_name() {
    let dir = scratch("names");
    let json = read(Path::new(&example("linkshort.json")));
    let yaml =
        "archgram: 1\ntitle: t\ndescription: d\nnodes:\n  - { id: a, kind: service, label: A }\n";
    for (spec, text, drawn) in [
        ("harness.archgram.yaml", yaml, "harness.svg"),
        ("skills.archgram.yml", yaml, "skills.svg"),
        ("shop.archgram.json", json.as_str(), "shop.svg"),
        ("plain.yaml", yaml, "plain.svg"),
    ] {
        std::fs::write(dir.join(spec), text).unwrap();
        let run = archgram(&["build", dir.join(spec).to_str().unwrap()]);
        assert!(
            run.status.success(),
            "{spec}: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert!(dir.join(drawn).is_file(), "{spec} should draw {drawn}");
    }
    let run = archgram(&[
        "build",
        dir.join("harness.archgram.yaml").to_str().unwrap(),
        "--split-themes",
    ]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    for drawn in ["harness.light.svg", "harness.dark.svg"] {
        assert!(dir.join(drawn).is_file(), "{drawn}");
    }
}

/// `-o` into a folder that does not exist creates the folder.
#[test]
fn the_output_folder_is_created_when_missing() {
    let dir = scratch("folder");
    let out = dir.join("docs").join("diagrams").join("linkshort.svg");
    let run = archgram(&[
        "build",
        &example("linkshort.json"),
        "-o",
        out.to_str().unwrap(),
    ]);
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(read(&out).starts_with("<svg"));
}

/// `archgram spec` prints docs/SPEC.md as this build carries it.
#[test]
fn spec_prints_the_format_it_reads() {
    let run = archgram(&["spec"]);
    assert!(run.status.success());
    let spec = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/SPEC.md"));
    assert_eq!(String::from_utf8_lossy(&run.stdout), spec);
}

/// `archgram` run in `dir`, as CI and the skill run it: from the project's
/// folder, which is where sources may be read (docs/SPEC.md, Sources).
fn archgram_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_archgram"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("the binary runs")
}

const SPEC: &str = "docs/diagrams/clicks.archgram.yaml";

/// A project whose spec, in `docs/diagrams/`, names the code behind its
/// parts and lines (docs/SPEC.md, Sources); `more` adds edges after it.
fn project_with_sources(test: &str, more: &str) -> PathBuf {
    let dir = scratch(test);
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::create_dir_all(dir.join("docs/diagrams")).unwrap();
    std::fs::write(
        dir.join("src/worker.rs"),
        "fn count(click: Click) {\n    links.insert(click);\n}\n",
    )
    .unwrap();
    std::fs::write(
        dir.join(SPEC),
        format!(
            "archgram: 1\ntitle: t\ndescription: d\nnodes:\n  - {{ id: worker, kind: service, label: Worker, source: ../../src/worker.rs }}\n  - {{ id: links, kind: database, label: links, source: ../../src }}\nedges:\n  - {{ from: worker, to: links, source: \"../../src/worker.rs#links.insert(\" }}\n{more}"
        ),
    )
    .unwrap();
    dir
}

fn stderr(run: &Output) -> String {
    String::from_utf8_lossy(&run.stderr).into_owned()
}

#[test]
fn check_holds_each_source_to_the_code_from_the_spec_folder() {
    let dir = project_with_sources("sources-found", "");
    let run = archgram_in(&dir, &["check", SPEC]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(String::from_utf8_lossy(&run.stdout).contains("(2 nodes, 1 edges, 3 sources found)"));

    let dir = project_with_sources(
        "sources-gone",
        "  - { from: links, to: worker, source: \"../../src/worker.rs#links.delete(\" }\n",
    );
    let run = archgram_in(&dir, &["check", SPEC]);
    assert_eq!(run.status.code(), Some(1));
    assert!(
        stderr(&run).contains(
            "clicks.archgram.yaml:9:40: edge links \u{2192} worker: `../../src/worker.rs` does not hold `links.delete(`"
        ),
        "{}",
        stderr(&run)
    );
}

#[test]
fn build_draws_and_warns_of_each_source_the_code_lacks() {
    let dir = project_with_sources(
        "sources-build",
        "  - { from: links, to: worker, source: ../../src/reader.rs }\n",
    );
    let run = archgram_in(&dir, &["build", SPEC]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(
        stderr(&run).contains("archgram: warning: ")
            && stderr(&run).contains("`../../src/reader.rs` does not exist"),
        "{}",
        stderr(&run)
    );
    assert!(dir.join("docs/diagrams/clicks.svg").is_file());
}

/// A source outside the folder archgram runs in is refused by its path
/// alone: a file there and no file there get the same answer, so a spec
/// learns nothing about the disk outside the project.
#[test]
fn a_source_outside_the_project_is_refused_unread() {
    let dir = project_with_sources(
        "sources-outside",
        "  - { from: links, to: worker, source: \"../../../outside.txt#secret\" }\n  - { from: worker, to: worker2, source: \"../../../nothing.txt#secret\" }\n",
    );
    std::fs::write(dir.join("../outside.txt"), "secret").unwrap();
    std::fs::write(
        dir.join(SPEC),
        read(&dir.join(SPEC)).replace(
            "nodes:\n",
            "nodes:\n  - { id: worker2, kind: service, label: W2 }\n",
        ),
    )
    .unwrap();
    let run = archgram_in(&dir, &["check", SPEC]);
    assert_eq!(run.status.code(), Some(1), "{}", stderr(&run));
    let lines: Vec<String> = stderr(&run)
        .lines()
        .filter(|l| l.contains("cannot be read"))
        .map(|l| l.split("cannot be read: ").nth(1).unwrap().to_owned())
        .collect();
    assert_eq!(lines.len(), 2, "{}", stderr(&run));
    assert_eq!(lines[0], lines[1], "both answers alike");
    assert!(lines[0].contains("outside"), "{}", lines[0]);
}

/// A source's file is read only within the size limit, and a name is held
/// to its capitals on disk, so every system answers alike.
#[test]
fn a_large_file_is_not_searched_and_capitals_must_match() {
    let dir = project_with_sources(
        "sources-limits",
        "  - { from: links, to: worker, source: \"../../src/big.bin#needle\" }\n  - { from: worker, to: worker2, source: ../../SRC/worker.rs }\n",
    );
    std::fs::write(
        dir.join(SPEC),
        read(&dir.join(SPEC)).replace(
            "nodes:\n",
            "nodes:\n  - { id: worker2, kind: service, label: W2, source: ../../src/big.bin }\n",
        ),
    )
    .unwrap();
    let big = std::fs::File::create(dir.join("src/big.bin")).unwrap();
    big.set_len(5 * 1024 * 1024).unwrap();
    let run = archgram_in(&dir, &["check", SPEC]);
    let err = stderr(&run);
    assert_eq!(run.status.code(), Some(1), "{err}");
    assert!(
        err.contains("`../../src/big.bin` cannot be searched: it is larger than 4 MiB"),
        "{err}"
    );
    assert!(err.contains("`SRC` is `src` on disk"), "{err}");
    // Cited with no words, the large file is only looked up: one problem
    // for it, not two.
    assert_eq!(err.matches("big.bin").count(), 1, "{err}");
}

/// Symbolic links are not followed, neither to a spec nor to a source, and
/// a FIFO is never opened (it would wait for a writer forever).
#[cfg(unix)]
#[test]
fn links_and_special_files_are_refused() {
    use std::os::unix::fs::symlink;
    let dir = project_with_sources(
        "sources-links",
        "  - { from: links, to: worker, source: \"../../src/passwd#root\" }\n  - { from: worker, to: worker2, source: \"../../src/fifo#abc\" }\n",
    );
    std::fs::write(
        dir.join(SPEC),
        read(&dir.join(SPEC)).replace(
            "nodes:\n",
            "nodes:\n  - { id: worker2, kind: service, label: W2 }\n",
        ),
    )
    .unwrap();
    symlink("/etc/passwd", dir.join("src/passwd")).unwrap();
    let fifo = Command::new("mkfifo")
        .arg(dir.join("src/fifo"))
        .status()
        .unwrap();
    assert!(fifo.success());
    let run = archgram_in(&dir, &["check", SPEC]);
    let err = stderr(&run);
    assert!(err.contains("`passwd` is a symbolic link"), "{err}");
    assert!(
        err.contains("`../../src/fifo` cannot be read: it is neither a file nor a folder"),
        "{err}"
    );

    symlink(
        dir.join(SPEC),
        dir.join("docs/diagrams/linked.archgram.yaml"),
    )
    .unwrap();
    let run = archgram_in(&dir, &["check", "docs/diagrams/linked.archgram.yaml"]);
    assert_eq!(run.status.code(), Some(2));
    assert!(
        stderr(&run).contains("is a symbolic link"),
        "{}",
        stderr(&run)
    );
}

/// A theme in the folder archgram runs in is held to that folder by its
/// path's text: a file outside and no file outside get the same answer.
#[test]
fn a_theme_in_the_current_folder_learns_nothing_outside_it() {
    let dir = scratch("theme-cwd");
    let inside = dir.join("project");
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::write(dir.join("outside.json"), "{}").unwrap();
    let answer = |resolver: &str| {
        std::fs::write(
            inside.join("archgram.theme.json"),
            format!(
                r#"{{"version":1,"resolver":"{resolver}","themes":{{"light":{{"inputs":{{}}}},"dark":{{"inputs":{{}}}}}}}}"#
            ),
        )
        .unwrap();
        let run = archgram_in(&inside, &["theme", "check", "archgram.theme.json"]);
        assert_eq!(run.status.code(), Some(1));
        stderr(&run).replace(resolver, "<resolver>")
    };
    let there = answer("../outside.json");
    assert!(there.contains("the mapping file's folder"), "{there}");
    assert_eq!(there, answer("../nothing.json"));
}

/// The project's folder is the nearest above the spec that holds `.git`, so
/// `check` answers alike from any folder (docs/SPEC.md, Sources).
#[test]
fn sources_are_found_from_any_folder_of_a_project() {
    let dir = project_with_sources("sources-anywhere", "");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    for (from, spec) in [
        (dir.clone(), SPEC.to_owned()),
        (dir.join("docs"), "diagrams/clicks.archgram.yaml".to_owned()),
        (dir.join("docs/diagrams"), "clicks.archgram.yaml".to_owned()),
    ] {
        let run = archgram_in(&from, &["check", &spec]);
        assert!(run.status.success(), "{}: {}", from.display(), stderr(&run));
    }
    let run = archgram(&["check", dir.join(SPEC).to_str().unwrap()]);
    assert!(run.status.success(), "{}", stderr(&run));
}

/// With no `.git` above the spec, the project is the folder archgram runs
/// in, but never a disk's root, which would make the whole system the
/// project.
#[test]
fn the_whole_disk_is_never_the_project() {
    let dir = project_with_sources("sources-disk", "");
    let root = Path::new("/");
    let run = archgram_in(root, &["check", dir.join(SPEC).to_str().unwrap()]);
    assert_eq!(run.status.code(), Some(1), "{}", stderr(&run));
    assert!(stderr(&run).contains("the whole disk"), "{}", stderr(&run));
}

/// Files that commonly hold secrets, and `.git`, are never read: not as a
/// source, not as a theme's file.
#[test]
fn private_files_are_never_read() {
    let dir = project_with_sources(
        "sources-private",
        "  - { from: links, to: worker, source: \"../../.env#TOKEN=abc\" }\n",
    );
    std::fs::write(dir.join(".env"), "TOKEN=abc").unwrap();
    let run = archgram_in(&dir, &["check", SPEC]);
    assert_eq!(run.status.code(), Some(1));
    assert!(
        stderr(&run).contains("commonly holds secrets"),
        "{}",
        stderr(&run)
    );

    let theme = dir.join("archgram.theme.json");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::write(dir.join(".git/config"), "[core]").unwrap();
    std::fs::write(
        &theme,
        r#"{"version":1,"resolver":".git/config","themes":{"light":{"inputs":{}},"dark":{"inputs":{}}}}"#,
    )
    .unwrap();
    let run = archgram_in(&dir, &["theme", "check", "archgram.theme.json"]);
    assert_eq!(run.status.code(), Some(1));
    assert!(stderr(&run).contains("inside `.git`"), "{}", stderr(&run));
}

/// A link in the middle of a source's path, or above a spec under the
/// folder archgram runs in, is not followed either.
#[cfg(unix)]
#[test]
fn links_on_the_way_are_refused() {
    use std::os::unix::fs::symlink;
    let dir = project_with_sources(
        "sources-midlink",
        "  - { from: links, to: worker, source: \"../../linked/worker.rs#links.insert(\" }\n",
    );
    symlink(dir.join("src"), dir.join("linked")).unwrap();
    let run = archgram_in(&dir, &["check", SPEC]);
    assert!(
        stderr(&run).contains("`linked` is a symbolic link"),
        "{}",
        stderr(&run)
    );

    symlink(dir.join("docs"), dir.join("pages")).unwrap();
    let run = archgram_in(&dir, &["check", "pages/diagrams/clicks.archgram.yaml"]);
    assert_eq!(run.status.code(), Some(2));
    assert!(
        stderr(&run).contains("is a symbolic link"),
        "{}",
        stderr(&run)
    );
}

/// A chain of `n` services in `direction`, written as a spec in `dir`.
fn chain_spec(dir: &Path, n: usize, direction: &str) -> PathBuf {
    let nodes: Vec<String> = (0..n)
        .map(|i| format!(r#"{{ "id": "s{i}", "kind": "service", "label": "Service {i}" }}"#))
        .collect();
    let edges: Vec<String> = (1..n)
        .map(|i| format!(r#"{{ "from": "s{}", "to": "s{i}" }}"#, i - 1))
        .collect();
    let spec = dir.join(format!("chain-{n}-{direction}.json"));
    std::fs::write(
        &spec,
        format!(
            r#"{{ "archgram": 1, "title": "chain", "description": "A chain.", "direction": "{direction}", "nodes": [{}], "edges": [{}] }}"#,
            nodes.join(", "),
            edges.join(", ")
        ),
    )
    .unwrap();
    spec
}

/// `build` says the size it drew and the direction, so an agent need not
/// read the SVG for them (docs/PRD.md 6.5).
#[test]
fn build_says_the_size_and_direction_it_drew() {
    let dir = scratch("build-size");
    let run = archgram(&[
        "build",
        &example("linkshort.json"),
        "-o",
        dir.join("l.svg").to_str().unwrap(),
    ]);
    assert!(run.status.success(), "{}", stderr(&run));
    let out = String::from_utf8_lossy(&run.stdout);
    let svg = read(&dir.join("l.svg"));
    let width = svg
        .split(r#" width=""#)
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(out.contains(&format!("({width} × ")), "{out}");
    assert!(
        out.lines().any(|l| l.ends_with("px, left to right)")),
        "{out}"
    );
    assert!(stderr(&run).is_empty(), "{}", stderr(&run));

    let spec = chain_spec(&dir, 9, "auto");
    let run = archgram(&[
        "build",
        spec.to_str().unwrap(),
        "-o",
        dir.join("c.svg").to_str().unwrap(),
    ]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(String::from_utf8_lossy(&run.stdout).contains("px, top to bottom)"));
    assert!(
        stderr(&run).is_empty(),
        "auto fits, so no warning: {}",
        stderr(&run)
    );
}

/// A drawing wider than a README shows is drawn and warned of, with what
/// would bring it within (docs/PRD.md 6.5).
#[test]
fn build_warns_of_a_drawing_too_wide_for_a_readme_and_still_draws() {
    let dir = scratch("build-wide");
    let spec = chain_spec(&dir, 9, "right");
    let out = dir.join("wide.svg");
    let run = archgram(&["build", spec.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(out.exists());
    let warning = stderr(&run);
    assert!(
        warning.contains("px wide, wider than the 1300 px a README on GitHub shows"),
        "{warning}"
    );
    assert!(
        warning.contains("write `direction: down`, which draws it"),
        "{warning}"
    );
}

/// With `shownWidth`, the warning measures against where the diagram is
/// shown, and the drawing is still written: width is never a failure.
#[test]
fn build_warns_against_where_the_diagram_is_shown() {
    let dir = scratch("build-shown");
    let spec = chain_spec(&dir, 6, "right");
    let text = std::fs::read_to_string(&spec).unwrap();
    std::fs::write(
        &spec,
        text.replacen(r#""direction""#, r#""shownWidth": 674, "direction""#, 1),
    )
    .unwrap();
    let out = dir.join("shown.svg");
    let run = archgram(&["build", spec.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(out.exists());
    let warning = stderr(&run);
    assert!(
        warning.contains(
            "wider than the 996 px that keep its text readable at the 674 px it is shown at"
        ),
        "{warning}"
    );
    let check = archgram(&["check", spec.to_str().unwrap()]);
    assert!(check.status.success(), "{}", stderr(&check));
}

fn stdout(run: &Output) -> String {
    String::from_utf8_lossy(&run.stdout).into_owned()
}

/// `spec --brief` prints the format's short part alone: a part of the
/// document, not a copy (docs/PRD.md 6.5).
#[test]
fn spec_brief_is_the_short_part_of_the_format() {
    let full = stdout(&archgram(&["spec"]));
    let run = archgram(&["spec", "--brief"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let brief = stdout(&run);
    assert!(brief.starts_with("## In brief\n"), "{brief}");
    assert!(
        full.contains(&brief),
        "the brief is the document's own section"
    );
    assert!(brief.len() < 3 * 1024, "{} bytes", brief.len());
    assert!(brief.len() * 5 < full.len());
}

/// The short part names every other section once, by the name `--section`
/// takes, so it cannot point at a section that is gone or miss a new one.
#[test]
fn spec_brief_lists_every_section_by_its_name() {
    let brief = stdout(&archgram(&["spec", "--brief"]));
    let listed: Vec<&str> = brief
        .lines()
        .filter_map(|l| l.strip_prefix("- `"))
        .filter_map(|l| l.split('`').next())
        .collect();
    let run = archgram(&["spec", "--section", "no-such-section"]);
    assert_eq!(run.status.code(), Some(2));
    let err = stderr(&run);
    let all: Vec<&str> = err
        .split("its sections are: ")
        .nth(1)
        .and_then(|s| s.lines().next())
        .unwrap()
        .split(", ")
        .filter(|s| *s != "in-brief")
        .collect();
    assert_eq!(listed, all);
    for name in &listed {
        let run = archgram(&["spec", "--section", name]);
        assert!(run.status.success(), "{name}: {}", stderr(&run));
    }
}

/// The short part's example is a spec this archgram draws, with every
/// source found once its files hold the words.
#[test]
fn spec_brief_example_is_a_valid_spec() {
    let brief = stdout(&archgram(&["spec", "--brief"]));
    let yaml = brief
        .split("```yaml\n")
        .nth(1)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let dir = scratch("brief-example");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::fs::create_dir_all(dir.join("docs/diagrams")).unwrap();
    let mut files: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for part in yaml.split("source: ").skip(1) {
        let source = match part.chars().next() {
            Some(q @ ('\'' | '"')) => part[1..].split(q).next().unwrap(),
            _ => part.split([',', '}', ' ', '\n']).next().unwrap(),
        };
        let (path, words) = source.split_once('#').unwrap_or((source, ""));
        let file = files
            .entry(path.trim_start_matches("../../").to_owned())
            .or_default();
        file.push_str(words);
        file.push('\n');
    }
    assert!(!files.is_empty(), "the example names sources");
    for (path, text) in &files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::write(dir.join("docs/diagrams/brief.archgram.yaml"), yaml).unwrap();
    let run = archgram_in(&dir, &["check", "docs/diagrams/brief.archgram.yaml"]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(stdout(&run).contains("valid ("), "{}", stdout(&run));
    // The example every writer starts from teaches no name `check` warns of.
    assert!(
        !stderr(&run).contains("warning"),
        "the brief's example draws a warning: {}",
        stderr(&run)
    );
}

/// `spec --section` takes a heading or its short form, and prints that
/// section alone.
#[test]
fn spec_section_prints_one_section_by_heading_or_name() {
    let by_name = stdout(&archgram(&["spec", "--section", "theme-file"]));
    assert_eq!(
        by_name,
        stdout(&archgram(&["spec", "--section", "Theme file"]))
    );
    assert!(by_name.starts_with("## Theme file\n"), "{by_name}");
    assert!(!by_name.contains("\n## "), "one section only");
    assert!(stdout(&archgram(&["spec"])).contains(&by_name));
    let examples = stdout(&archgram(&["spec", "--section", "examples"]));
    assert!(
        examples.contains("\n### "),
        "a section keeps its own subsections"
    );
}

/// `--help` after a command prints the help, wherever it stands among the
/// command's arguments, rather than being read as a spec's name.
#[test]
fn help_after_a_command_is_the_help() {
    let general = stdout(&archgram(&["--help"]));
    for args in [
        &["build", "--help"][..],
        &["build", "spec.yaml", "-h"],
        &["check", "--help"],
        &["spec", "--help"],
        &["theme", "check", "--help"],
    ] {
        let run = archgram(args);
        assert!(run.status.success(), "{args:?}: {}", stderr(&run));
        assert_eq!(stdout(&run), general, "{args:?}");
    }
    assert!(
        general.contains("[--preview | --check]"),
        "--help lists --preview"
    );
}

/// A logo archgram does not carry is refused with the nearest slugs, each
/// beside its brand's name, since one letter away can be another product,
/// and with the way out when none is the technology.
#[test]
fn a_missing_logo_names_each_suggestion_s_brand() {
    let dir = scratch("logo");
    std::fs::write(
        dir.join("d.archgram.yaml"),
        "archgram: 1\ntitle: t\ndescription: d\nnodes:\n  - { id: docs, kind: service, label: Docs, tech: storyblock }\n",
    )
    .unwrap();
    let run = archgram_in(&dir, &["check", "d.archgram.yaml"]);
    assert_eq!(run.status.code(), Some(1));
    let message = stderr(&run);
    assert!(message.contains("`storyblok` (Storyblok)"), "{message}");
    assert!(message.contains("`storybook` (Storybook)"), "{message}");
    assert!(message.contains("leave `tech` out"), "{message}");
}

/// A sequence diagram (docs/SPEC.md, Sequence) in YAML: `check` reads it
/// and says what it holds; `build` draws it top to bottom, as time runs.
#[test]
fn check_reads_a_sequence_and_build_draws_it() {
    let dir = scratch("sequence");
    let spec = dir.join("sign-in.archgram.yaml");
    std::fs::write(
        &spec,
        "archgram: 1
diagram: sequence
title: sign in
description: The browser signs in through the API.
participants:
  - { id: browser, kind: browser, label: Browser }
  - { id: api, kind: service, label: API }
messages:
  - { from: browser, to: api, label: POST /login }
  - alt:
      - when: password matches
        messages: [ { reply: api, label: session } ]
      - when: else
        messages: [ { reply: api, label: '401', refused: true } ]
",
    )
    .unwrap();
    let path = spec.to_str().unwrap();
    let run = archgram(&["check", path]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(
        stdout(&run),
        format!("{path}: valid (a sequence, 2 participants, 3 messages)\n")
    );
    let run = archgram(&["build", path]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(stdout(&run).contains("top to bottom"), "{}", stdout(&run));
    let svg = read(&dir.join("sign-in.svg"));
    assert!(svg.starts_with("<svg"));
    assert!(svg.contains(r#"class="lifeline""#));
}

/// `spec --kinds` prints every kind this archgram draws, one a line: the
/// value `diagram` takes, the section that holds its format and the
/// question it answers. Each section is one `--section` prints, and names
/// its kind, so the list cannot point at a section that is gone.
#[test]
fn spec_kinds_lists_each_kind_with_its_section() {
    let run = archgram(&["spec", "--kinds"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let out = stdout(&run);
    let mut kinds = Vec::new();
    for line in out.lines() {
        let mut words = line.split_whitespace();
        let kind = words
            .next()
            .unwrap_or_else(|| panic!("an empty line: {out}"));
        assert_eq!(words.next(), Some("--section"), "{line}");
        let section = words.next().unwrap_or_else(|| panic!("no section: {line}"));
        let question = words.collect::<Vec<_>>().join(" ");
        assert!(question.ends_with('?'), "no question: {line}");

        let run = archgram(&["spec", "--section", section]);
        assert!(run.status.success(), "{kind}: {}", stderr(&run));
        assert!(
            stdout(&run).contains(&format!("`{kind}`")),
            "--section {section} does not name `{kind}`"
        );
        kinds.push(kind.to_owned());
    }
    let all: Vec<&str> = archgram_core::spec::DiagramKind::ALL
        .iter()
        .map(|k| k.name())
        .collect();
    assert_eq!(kinds, all, "{out}");
}

/// `spec --section sequence` prints the sequence's part of the format.
#[test]
fn spec_has_a_sequence_section() {
    let run = archgram(&["spec", "--section", "sequence"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let section = stdout(&run);
    assert!(section.starts_with("## Sequence\n"), "{section}");
    assert!(section.contains("diagram: sequence"));
}

/// The colour a theme's drawing gives `--name` on its `:root`, as RGB.
fn root_colour(svg: &str, name: &str) -> [u8; 3] {
    let rule = svg
        .split(":root {")
        .nth(1)
        .unwrap()
        .split('}')
        .next()
        .unwrap();
    let hex = rule
        .split(';')
        .find_map(|d| d.trim().strip_prefix(&format!("{name}:")))
        .unwrap_or_else(|| panic!("no {name} on :root"))
        .trim()
        .trim_start_matches('#');
    let byte = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).unwrap();
    [byte(0), byte(2), byte(4)]
}

/// `build --preview` writes a still PNG of each theme under
/// `.archgram/preview/`, the scratch folder holding no `.git`,
/// at the drawing's size, its canvas the theme's own colour and almost none
/// of it black: what resvg draws of an SVG whose colours it cannot read
/// (docs/features/reader-check.md). Both kinds of diagram, every example.
#[test]
fn build_preview_draws_each_theme_as_the_drawing_shows_it() {
    use resvg::tiny_skia::Pixmap;
    let dir = scratch("preview");
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut drawn = 0;
    for entry in std::fs::read_dir(&examples).unwrap() {
        let spec = entry.unwrap().path();
        if spec.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let name = spec.file_stem().unwrap().to_string_lossy().into_owned();
        let out = dir.join(format!("{name}.svg"));
        let run = archgram(&[
            "build",
            spec.to_str().unwrap(),
            "-o",
            out.to_str().unwrap(),
            "--preview",
        ]);
        assert!(run.status.success(), "{name}: {}", stderr(&run));
        for theme in ["light", "dark"] {
            let png = dir.join(format!(".archgram/preview/{name}.{theme}.png"));
            assert!(
                stdout(&run).contains(&format!("{} (the still preview, {theme})", png.display()))
            );
            let image = Pixmap::decode_png(&std::fs::read(&png).unwrap())
                .unwrap_or_else(|e| panic!("{}: {e}", png.display()));

            let themed = dir.join(format!("{name}.{theme}.svg"));
            let run = archgram(&[
                "build",
                spec.to_str().unwrap(),
                "-o",
                themed.to_str().unwrap(),
                "--theme",
                theme,
            ]);
            assert!(run.status.success(), "{name} {theme}: {}", stderr(&run));
            let svg = read(&themed);
            let size = |attr: &str| -> f64 {
                let v = svg
                    .split(&format!(" {attr}=\""))
                    .nth(1)
                    .unwrap()
                    .split('"')
                    .next()
                    .unwrap();
                v.parse::<f64>().unwrap()
            };
            // The drawing's size, rounded up: no row of it cut off.
            for (got, want, attr) in [
                (image.width(), size("width"), "width"),
                (image.height(), size("height"), "height"),
            ] {
                assert!(
                    f64::from(got) >= want && f64::from(got) < want + 1.0,
                    "{name} {theme}: the preview's {attr} is {got}, the drawing's {want}"
                );
            }

            let canvas = root_colour(&svg, "--canvas");
            // A block near the middle of the left edge, not one pixel: the
            // canvas's grid dots, 1.5 px wide, may fall on any one of them.
            let (x0, y0) = (image.width() / 100 + 2, image.height() / 2);
            let near: Vec<[u8; 3]> = (0..5)
                .flat_map(|dy| (0..5).map(move |dx| (x0 + dx, y0 + dy)))
                .map(|(x, y)| {
                    let p = image.pixel(x, y).unwrap();
                    [p.red(), p.green(), p.blue()]
                })
                .collect();
            let on_canvas = near.iter().filter(|p| **p == canvas).count();
            assert!(
                on_canvas >= 16,
                "{name} {theme}: the canvas is not the theme's {canvas:?}: {near:?}"
            );
            let black = image
                .pixels()
                .iter()
                .filter(|p| p.alpha() > 0 && p.red() < 8 && p.green() < 8 && p.blue() < 8)
                .count();
            // Under 2 %: a drawing resvg could not colour is almost all black.
            assert!(
                black * 50 < image.pixels().len(),
                "{name} {theme}: {black} of {} pixels black",
                image.pixels().len()
            );
        }
        drawn += 1;
    }
    assert!(drawn >= 5, "only {drawn} examples drawn");
    let plain = archgram(&[
        "build",
        examples.join("linkshort.json").to_str().unwrap(),
        "-o",
        dir.join("plain.svg").to_str().unwrap(),
    ]);
    assert!(plain.status.success());
    assert!(
        !dir.join(".archgram/preview/plain.light.png").exists(),
        "no preview without --preview"
    );
}

/// In a project, the previews go under `.archgram/preview/` at its top, the
/// folder that holds `.git`, at the drawing's own path inside it, and
/// `.archgram/` gets a `.gitignore` of `*`, written once and never over one
/// already there; nothing is written beside the drawing
/// (docs/features/approved-drawing.md).
#[test]
fn build_preview_writes_under_the_projects_top_out_of_git() {
    let dir = scratch("preview-top");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    let diagrams = dir.join("docs/diagrams");
    std::fs::create_dir_all(&diagrams).unwrap();
    let spec = diagrams.join("shop.json");
    std::fs::copy(example("linkshort.json"), &spec).unwrap();
    let run = archgram(&["build", spec.to_str().unwrap(), "--preview"]);
    assert!(run.status.success(), "{}", stderr(&run));
    for theme in ["light", "dark"] {
        let png = dir.join(format!(".archgram/preview/docs/diagrams/shop.{theme}.png"));
        assert!(png.is_file(), "{} missing", png.display());
        assert!(stdout(&run).contains(&format!("{} (the still preview, {theme})", png.display())));
    }
    assert_eq!(read(&dir.join(".archgram/.gitignore")), "*\n");
    let beside: Vec<_> = std::fs::read_dir(&diagrams)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("png")))
        .collect();
    assert!(beside.is_empty(), "previews beside the drawing: {beside:?}");

    std::fs::write(dir.join(".archgram/.gitignore"), "kept\n").unwrap();
    let again = archgram(&["build", spec.to_str().unwrap(), "--preview"]);
    assert!(again.status.success(), "{}", stderr(&again));
    assert_eq!(read(&dir.join(".archgram/.gitignore")), "kept\n");
}

/// A symlink where the previews' folder would be is refused, never
/// followed, so a project cannot aim a preview at another folder.
#[cfg(unix)]
#[test]
fn build_preview_refuses_a_symlinked_folder() {
    let dir = scratch("preview-symlink");
    let elsewhere = scratch("preview-elsewhere");
    std::fs::create_dir_all(dir.join(".git")).unwrap();
    std::os::unix::fs::symlink(&elsewhere, dir.join(".archgram")).unwrap();
    let spec = dir.join("shop.json");
    std::fs::copy(example("linkshort.json"), &spec).unwrap();
    let run = archgram(&["build", spec.to_str().unwrap(), "--preview"]);
    assert!(!run.status.success());
    assert!(
        stderr(&run).contains("is a symlink, not a folder"),
        "{}",
        stderr(&run)
    );
    assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);
}

/// `build` prints what makes an architecture's lines hard to follow, in a
/// fixed form a script parses; a sequence has no such line
/// (docs/features/approved-drawing.md).
#[test]
fn build_prints_the_layouts_counts() {
    let dir = scratch("layout-counts");
    let run = archgram(&[
        "build",
        &example("linkshort.json"),
        "-o",
        dir.join("a.svg").to_str().unwrap(),
    ]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(
        stdout(&run).lines().any(|l| l
            == "layout: 0 crossings, 0 lines through a frame, 0 lines running back, 1 cards reached side by side"),
        "{}",
        stdout(&run)
    );
    let seq = archgram(&[
        "build",
        &example("sequence-sign-in.json"),
        "-o",
        dir.join("s.svg").to_str().unwrap(),
    ]);
    assert!(seq.status.success(), "{}", stderr(&seq));
    assert!(!stdout(&seq).contains("layout:"));
}

/// `archgram guide` prints the rules the skills share, docs/GUIDE.md, all of
/// it or one section, as `spec` prints the format (docs/PRD.md 6.5); an
/// unknown section is refused with the names there are.
#[test]
fn guide_prints_the_rules_the_skills_share() {
    let full = stdout(&archgram(&["guide"]));
    let doc =
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/GUIDE.md"))
            .unwrap();
    assert_eq!(full, doc);
    let draw = stdout(&archgram(&["guide", "--section", "check-and-draw"]));
    assert!(draw.starts_with("## Check and draw\n"), "{draw}");
    assert!(full.contains(&draw));
    let wrong = archgram(&["guide", "--section", "no-such-section"]);
    assert_eq!(wrong.status.code(), Some(2));
    assert!(
        stderr(&wrong).contains("the guide has no section"),
        "{}",
        stderr(&wrong)
    );
    assert!(
        stderr(&wrong).contains("what-is-never-read"),
        "{}",
        stderr(&wrong)
    );
}

/// The section the skills name for what is never read is in the guide.
#[test]
fn the_guide_holds_every_section_the_commands_name() {
    let name = "What is never read";
    let run = archgram(&["guide", "--section", name]);
    assert!(run.status.success(), "{name}: {}", stderr(&run));
}

/// The section `--help` gives as each command's example is one that
/// command prints.
#[test]
fn help_names_sections_that_exist() {
    let help = stdout(&archgram(&["--help"]));
    for (command, name) in [("spec", "theme-file"), ("guide", "colours")] {
        assert!(
            help.contains(&format!("such as {name}")),
            "--help names {name}"
        );
        let run = archgram(&[command, "--section", name]);
        assert!(
            run.status.success(),
            "{command} --section {name}: {}",
            stderr(&run)
        );
    }
}

/// `archgram logos` gives each technology's name the slug `tech` takes,
/// from the very set the drawing uses (docs/PRD.md 6.5).
#[test]
fn logos_names_the_slug_each_technology_takes() {
    let run = archgram(&[
        "logos",
        "sentry-sdk",
        "Next.js",
        "Traefik",
        "adminer",
        "mailpit",
    ]);
    assert!(run.status.success(), "{}", stderr(&run));
    let out = stdout(&run);
    for line in [
        "sentry-sdk: sentry (Sentry)",
        "Next.js: nextdotjs (Next.js)",
        "Traefik: no one logo; one of traefikmesh (Traefik Mesh), traefikproxy (Traefik Proxy)",
        "adminer: adminer (Adminer)",
    ] {
        assert!(out.contains(line), "{line} not in:\n{out}");
    }
    assert!(out.contains("mailpit: "), "{out}");
    assert_eq!(archgram(&["logos"]).status.code(), Some(2));
}

/// `check` takes several specs (docs/PRD.md 6.5): one with problems hides
/// none of the others, and the exit code is the worst of them all.
#[test]
fn check_takes_several_specs_and_lists_every_ones_problems() {
    let dir = scratch("check-several");
    let good = example("linkshort.json");
    let mut bad = Vec::new();
    for name in ["one.json", "two.json"] {
        let file = dir.join(name);
        std::fs::write(&file, r#"{"archgram":1,"nope":true}"#).unwrap();
        bad.push(file.to_str().unwrap().to_owned());
    }
    let run = archgram(&["check", &good, &example("rag.json")]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert_eq!(stdout(&run).matches(": valid (").count(), 2);

    let run = archgram(&["check", &bad[0], &good, &bad[1]]);
    assert_eq!(run.status.code(), Some(1), "{}", stderr(&run));
    for file in &bad {
        assert!(
            stderr(&run).contains(&format!("in {file}")),
            "{}",
            stderr(&run)
        );
    }
    assert!(stdout(&run).contains("linkshort.json: valid ("));

    // A file that cannot be read is worse than a problem, wherever it is.
    let gone = dir.join("gone.json");
    let run = archgram(&["check", gone.to_str().unwrap(), &bad[0], &good]);
    assert_eq!(run.status.code(), Some(2), "{}", stderr(&run));
    assert!(stderr(&run).contains("one.json") && stdout(&run).contains(": valid ("));

    // A name that is no spec's is a wrong command: nothing is checked.
    let run = archgram(&["check", &good, "notes.txt"]);
    assert_eq!(run.status.code(), Some(2));
    assert_eq!(stdout(&run), "");
}

/// `build --check` passes on the drawing `build` wrote, fails on another or
/// none, and writes nothing either way (docs/PRD.md 6.5), for each kind of
/// diagram and for one file a theme.
#[test]
fn build_check_says_whether_the_drawing_is_the_specs() {
    let dir = scratch("build-check");
    for (name, options, files) in [
        ("linkshort", &[][..], &["linkshort.svg"][..]),
        ("sequence-oauth", &[][..], &["sequence-oauth.svg"][..]),
        (
            "rag",
            &["--split-themes"][..],
            &["rag.light.svg", "rag.dark.svg"][..],
        ),
    ] {
        let spec = example(&format!("{name}.json"));
        let out = dir.join(format!("new/{name}.svg"));
        let mut draw = vec!["build", &spec, "-o", out.to_str().unwrap()];
        draw.extend(options);
        let mut check = draw.clone();
        check.push("--check");

        let run = archgram(&check);
        assert_eq!(run.status.code(), Some(1), "{name}: {}", stderr(&run));
        assert!(stderr(&run).contains("is not there"), "{}", stderr(&run));
        assert!(!dir.join("new").exists(), "{name}: --check made a folder");

        assert!(archgram(&draw).status.success());
        let run = archgram(&check);
        assert!(run.status.success(), "{name}: {}", stderr(&run));
        assert_eq!(stdout(&run).matches("up to date with").count(), files.len());

        // Any one file of the drawing that differs fails it, and is kept.
        let last = dir.join("new").join(files[files.len() - 1]);
        let drawn = read(&last);
        std::fs::write(&last, drawn.replace('\n', "\r\n")).unwrap();
        let run = archgram(&check);
        assert!(run.status.success(), "{name}, as CRLF: {}", stderr(&run));
        let old = drawn.replacen("</svg>", "<!-- old --></svg>", 1);
        std::fs::write(&last, &old).unwrap();
        let run = archgram(&check);
        assert_eq!(run.status.code(), Some(1), "{name}: {}", stderr(&run));
        assert!(stderr(&run).contains("is not what"), "{}", stderr(&run));
        assert_eq!(read(&last), old, "{name}: --check wrote the drawing");
        std::fs::remove_dir_all(dir.join("new")).unwrap();
    }

    let run = archgram(&["build", &example("rag.json"), "--check", "--preview"]);
    assert_eq!(run.status.code(), Some(2));
    assert!(stderr(&run).contains("leave out --preview"));
}

/// `--check` reads the drawing as archgram reads every file: through no
/// symbolic link (SECURITY.md, What archgram reads).
#[cfg(unix)]
#[test]
fn build_check_reads_no_drawing_through_a_link() {
    let dir = scratch("build-check-link");
    let spec = example("linkshort.json");
    let real = dir.join("real.svg");
    assert!(
        archgram(&["build", &spec, "-o", real.to_str().unwrap()])
            .status
            .success()
    );
    let link = dir.join("link.svg");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let run = archgram(&["build", &spec, "-o", link.to_str().unwrap(), "--check"]);
    assert_eq!(run.status.code(), Some(2), "{}", stderr(&run));
    assert!(
        stderr(&run).contains("is a symbolic link"),
        "{}",
        stderr(&run)
    );
}

/// `diff` draws two specs as one diagram and prints what changed, as text
/// or as JSON alone; a difference exits 0 (docs/features/diff.md).
#[test]
fn diff_draws_the_change_and_lists_it() {
    let dir = scratch("diff");
    let old =
        "archgram: 1\ntitle: t\ndescription: d\nnodes:\n  - { id: a, kind: service, label: A }\n";
    std::fs::write(dir.join("old.yaml"), old).unwrap();
    std::fs::write(
        dir.join("new.yaml"),
        format!(
            "{old}  - {{ id: b, kind: database, label: B }}\nedges:\n  - {{ from: a, to: b }}\n"
        ),
    )
    .unwrap();
    let run = archgram_in(&dir, &["diff", "old.yaml", "new.yaml", "-o", "out/d.svg"]);
    assert!(run.status.success(), "{}", stderr(&run));
    let text = stdout(&run);
    assert!(
        text.starts_with("+ node b \"B\"\n+ edge a \u{2192} b\nwrote "),
        "{text}"
    );
    let svg = read(&dir.join("out/d.svg"));
    assert!(svg.contains(">Added<") && !svg.contains(">Removed<"));

    let run = archgram_in(
        &dir,
        &["diff", "--json", "old.yaml", "new.yaml", "-o", "j.svg"],
    );
    assert!(run.status.success(), "{}", stderr(&run));
    let json = stdout(&run);
    assert!(
        json.starts_with('{') && json.trim_end().ends_with('}'),
        "{json}"
    );
    assert!(json.contains("\"change\": \"added\"") && !json.contains("wrote"));
    assert_eq!(read(&dir.join("j.svg")), svg);

    // Nothing differs: it says so, and the file is still there.
    let run = archgram_in(&dir, &["diff", "old.yaml", "old.yaml", "-o", "same.svg"]);
    assert!(run.status.success(), "{}", stderr(&run));
    assert!(stdout(&run).starts_with("no change\n"));
    assert!(dir.join("same.svg").is_file());
}

#[test]
fn diff_names_the_file_a_problem_is_in_and_refuses_a_sequence() {
    let dir = scratch("diff-problems");
    let good = example("linkshort.json");
    let out = dir.join("d.svg");
    let out = out.to_str().unwrap();
    let bad = dir.join("bad.json");
    std::fs::write(&bad, r#"{"archgram":1,"nope":true}"#).unwrap();
    let bad = bad.to_str().unwrap();
    for pair in [[bad, &good], [&good, bad]] {
        let run = archgram(&["diff", pair[0], pair[1], "-o", out]);
        assert_eq!(run.status.code(), Some(1));
        assert!(stderr(&run).contains("bad.json:"), "{}", stderr(&run));
    }
    let run = archgram(&["diff", &good, &example("sequence-oauth.json"), "-o", out]);
    assert_eq!(run.status.code(), Some(1));
    assert!(
        stderr(&run).contains("sequence-oauth.json:/diagram: a sequence"),
        "{}",
        stderr(&run)
    );
    for wrong in [
        &["diff", &good, "-o", out][..],
        &["diff", &good, &good],
        &["diff", &good, "notes.txt", "-o", out],
        &["diff", &good, &good, "-o", out, "--theme"],
    ] {
        assert_eq!(archgram(wrong).status.code(), Some(2), "{wrong:?}");
    }
    assert!(!Path::new(out).exists(), "nothing is drawn");
}
