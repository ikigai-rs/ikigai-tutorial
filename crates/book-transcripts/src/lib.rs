//! Find every shell transcript a book prints, and decide whether a run matches it.
//!
//! A ```` ```console ```` fence whose lines start with `$ ` is a **transcript**: the book
//! saying "type this, see that". Nothing compiles one, so nothing noticed when one went stale
//! (ledger #165) — `mdbook test` runs Rust, and the ikigai book's REPL replay
//! (`crates/book-urns/tests/book_transcripts.rs`) needs a binary CI does not have. This crate
//! is the half that needs no binary: the scanner and the matcher, unit-tested here. The
//! runner (`src/main.rs`) runs what the scanner found, in a scratch home, against the binaries
//! it is pointed at, and asks the matcher.
//!
//! [`runs`] is the same check for the tutorial's own programs: a shell fence that says
//! `cargo run -p <package>` and the output fence after it, checked by a test in that package's
//! crate (the only place Cargo hands a test the binary) with the scanner and matcher shared
//! from here.
//!
//! ## What a block declares
//!
//! An HTML comment within the five lines above the fence, so it is read as belonging to it:
//!
//! ```text
//! <!-- transcript: run -->        each `$ ` line runs to completion, in order (the default)
//! <!-- transcript: serve -->      ONE `$ ` line, started and left running for the rest of
//!                                 the page; what it prints at startup is the expected output
//! <!-- transcript: stop -->       run shutdown commands, then verify every tracked server
//!                                 exited within five seconds (for example, `kill` by PID)
//! <!-- transcript: restart -->    stop every tracked server, then start ONE displayed command
//!                                 and compare its startup output, like `serve`
//! <!-- transcript: manual — why --> not run, and the reason is said where an editor reads it
//! <!-- transcript: continues -->  the ikigai book's REPL replay: this block is the next part of
//!                                 the block before it (here a page is one session already,
//!                                 so it runs like `run`)
//! <!-- transcript: file NAME -->  ANY fence (toml, markdown, json…): its lines are written to
//!                                 NAME in the page's scratch directory, at that point in the
//!                                 page, creating directories — the page saying "save this as
//!                                 NAME", which the check then does
//! ```
//!
//! A declaration may run over several lines of its comment; everything up to the `-->` is read,
//! joined by single spaces, so a reason wrapped to the page's width is kept whole. Every check
//! that reads one, here and in the ikigai book's REPL replay, reads it with [`declaration`] (or
//! [`declared`], its kind alone).
//!
//! A `run`, `serve` or `continues` block may also name the [`normalizers`] its comparison
//! applies, after a semicolon, and a page may name some once for every block on it:
//!
//! ```text
//! <!-- transcript: run; exit 1; normalize workdir -->
//! <!-- transcript: serve; normalize port, home -->
//! <!-- transcripts: normalize workdir -->
//! ```
//!
//! `exit N` asserts the exit status of EACH command in a `run`, `continues` or `stop` block,
//! in addition to its output. N must be 0..255; termination by a signal does not match a code.
//! Without this clause only output is checked, preserving existing transcripts. Unknown kinds,
//! clauses and malformed exit statuses fail rather than silently dropping an assertion.
//!
//! `stop` requires at least one tracked server and checks that the displayed commands really
//! stopped it; it does not turn a failed shutdown into a pass by killing it first. `restart`
//! requires tracked servers too, terminates their process groups, and starts the displayed
//! command. Both end ALL current port bindings, so the next server may choose another port;
//! certificate fingerprint bindings survive. Use separate pages for independent lifecycles.
//!
//! A command, or a line of its output, may carry `{{#include PATH}}` of a one-line file, which
//! the runner expands as mdbook does when it renders the page ([`expand_includes`]): how a page
//! names a pinned revision held in one file (`books/gonk/starter.rev`) in a command it runs, or
//! the pinned release in what `ikigai --version` prints (`books/operations/ikigai-cli.version`).
//!
//! A `file` block is how a page gives its commands an input (a config file, a fixture) without
//! a heredoc: each command is one `sh -c` line, so a multi-line file cannot be typed into one,
//! and the reader sees the file's whole content where they would copy it from. Its NAME must be
//! relative and stay inside the scratch directory (no `..`), or the block fails.
//!
//! Under `--strict` (how the gonk book is checked) a `console` block with a `$ ` line and no
//! declaration is a FAILURE, not a skip: a transcript nobody runs is the thing this exists to
//! stop, and "I forgot to declare it" must not look like "it passed".
//!
//! ## What a page is
//!
//! **One page is one session**: one scratch directory, the working directory of every block on
//! the page in page order — so a server a `serve` block starts is the one the next block's
//! `curl` reaches, and an item filed in one block is listed in the next. Each `$ ` line is its
//! own `sh -c`, so a `cd` or a shell variable does not carry; the files do. That is a constraint
//! on how a chapter is written, and it is stated here rather than discovered.
//!
//! A page whose reader already has files from an earlier chapter (a download, a recorded week)
//! names them once, as paths from the repository's root, and they are copied into the page's
//! directory before its first block ([`page_workspace`]; the ikigai book's REPL replay reads the
//! same declaration):
//!
//! ```text
//! <!-- transcripts: workspace crates/quakes/quakes-2024-01-01.geojson -->
//! ```
//!
//! ## The home a page did not ask for
//!
//! A page names its homes itself (`--config-home`, `--data-home`), because a reader who copies
//! a command runs it in their REAL home. So `HOME` and `XDG_CONFIG_HOME` are NOT the page's
//! directory: they point into a separate, empty TRAP directory, and a page that leaves a file
//! there fails ([`stray_writes`]) — which is what a command that forgot its `--config-home`
//! does. Until ledger #917 both pointed at the page's directory, so that command passed here
//! and would have written into the reader's real config home. An empty directory is not a
//! write (`ikigai` makes `~/.ikigai/workspace` on every start, and a reader's already exists).
//!
//! A page that genuinely needs `HOME` to be its own directory says so ONCE, anywhere on it,
//! with its reason ([`home_declared`]); the reason is said where an editor reads it:
//!
//! ```text
//! <!-- transcripts: home — what reads `~`, and why no flag can name it -->
//! ```
//!
//! ## What "matches" means
//!
//! Blank lines and trailing whitespace are dropped on both sides. Then an expected line that is
//! exactly `…` matches any run of lines, and a `…` INSIDE a line matches any run of characters
//! on that line — which is how a transcript says "an id is minted here" or "a timestamp" without
//! the page lying about what the reader will see. Everything else matches exactly, after the
//! block's [`normalizers`], if it names any, have rewritten the shapes they name on both sides.

use std::fs;
use std::path::{Path, PathBuf};

pub mod normalizers;
pub mod runs;
pub mod stages;

/// The line prefix a transcript's commands carry.
pub const PROMPT: &str = "$ ";

/// What a block declares about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// Run each command to completion, in order.
    Run,
    /// Start the one command and leave it running for the rest of the page.
    Serve,
    /// Run the displayed shutdown commands, then verify all tracked servers exited.
    Stop,
    /// Stop all tracked servers and start the one displayed command again.
    Restart,
    /// A malformed declaration, refused by the runner.
    Invalid(String),
    /// Not run, for the reason given.
    Manual(String),
    /// Write the block's lines to this path, relative to the page's scratch directory.
    File(String),
    /// The next part of the block before it, one session with it. The REPL replay merges the
    /// two; the console runner already runs a page as one session, so it runs this like
    /// [`Kind::Run`].
    Continues,
    /// Nothing declared. A skip normally, a failure under `--strict`.
    Undeclared,
}

/// One command of a block, and what the page says it prints.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// The command, with `\` continuations joined into one line.
    pub text: String,
    /// The lines the page shows after it, up to the next command.
    pub expected: Vec<String>,
}

/// One transcript block.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    /// The page, relative to the book's `src/`.
    pub file: String,
    /// The block's first line in that page, 1-based.
    pub line: usize,
    /// What it declares.
    pub kind: Kind,
    /// Its commands, in order.
    pub commands: Vec<Command>,
    /// Lines before the first command: output with nothing to have printed it.
    pub orphans: Vec<String>,
    /// A `file` block's lines, verbatim; empty for every other kind.
    pub content: Vec<String>,
    /// The normalizers the block's declaration names, as written (the runner resolves them, and
    /// fails the block on a name it does not know).
    pub normalize: Vec<String>,
    /// An explicit exit status for every command in this block; absent preserves output-only checks.
    pub exit: Option<u8>,
}

/// Every transcript block in one page's markdown: each `console` fence with a `$ ` line, and
/// each fence of any language declared `file`, in page order.
pub fn scan_page(file: &str, text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let fence = lines[i].trim();
        if !fence.starts_with("```") {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut end = start;
        while end < lines.len() && !lines[end].trim_start().starts_with("```") {
            end += 1;
        }
        let body = &lines[start..end];
        let above = &lines[i.saturating_sub(5)..i];
        let Declaration {
            kind,
            normalize,
            exit,
        } = declaration(above);
        if let Kind::File(_) = kind {
            out.push(Block {
                file: file.to_string(),
                line: start + 1,
                kind,
                commands: Vec::new(),
                orphans: Vec::new(),
                content: body.iter().map(|l| l.to_string()).collect(),
                normalize,
                exit,
            });
        } else if fence == "```console" && body.iter().any(|l| l.starts_with(PROMPT)) {
            out.push(Block {
                file: file.to_string(),
                line: start + 1,
                kind,
                commands: commands(body),
                orphans: body
                    .iter()
                    .take_while(|l| !l.starts_with(PROMPT))
                    .filter(|l| !l.trim().is_empty())
                    .map(|l| l.to_string())
                    .collect(),
                content: Vec::new(),
                normalize,
                exit,
            });
        }
        i = end + 1;
    }
    out
}

/// The reason a page gives for running with `HOME` set to its own directory, if it gives one:
/// the first `<!-- transcripts: home — why -->` line on the page. `Some("")` is a declaration
/// with no reason, which the runner refuses. (`transcripts:`, plural, is a page's declaration;
/// `transcript:` belongs to the block below it.)
pub fn home_declared(text: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (_, rest) = line.split_once("transcripts:")?;
        let rest = rest.trim().trim_end_matches("-->").trim();
        let reason = rest.strip_prefix("home")?;
        Some(
            reason
                .trim()
                .trim_start_matches(['—', '-', ':'])
                .trim()
                .to_string(),
        )
    })
}

/// The normalizers a page names for every block on it: each `<!-- transcripts: normalize a, b -->`
/// line, as written.
///
/// ```
/// use book_transcripts::page_normalizers;
///
/// let page = "<!-- transcripts: normalize home, workdir -->\n<!-- transcripts: home — x -->\n";
/// assert_eq!(page_normalizers(page), ["home", "workdir"]);
/// ```
pub fn page_normalizers(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let (_, rest) = line.split_once("transcripts:")?;
            let rest = rest.trim().trim_end_matches("-->").trim();
            Some(names(rest.strip_prefix("normalize")?))
        })
        .flatten()
        .collect()
}

/// The files a page's session starts with: every path its `<!-- transcripts: workspace a, b -->`
/// lines name (commas or spaces between them), relative to the repository's root. The ikigai
/// book's REPL replay starts each transcript's `--files` workspace with them; the console runner
/// copies them into the page's scratch directory before its first block, so a page whose reader
/// downloaded a file a chapter ago finds it there. A path that names a directory stands for every
/// file git tracks under it, kept at its path below the directory.
///
/// ```
/// use book_transcripts::page_workspace;
///
/// let page = "<!-- transcripts: workspace crates/q/a.geojson, books/x/ns/c.jsonld -->\n";
/// assert_eq!(page_workspace(page), ["crates/q/a.geojson", "books/x/ns/c.jsonld"]);
/// ```
pub fn page_workspace(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|line| {
            let (_, rest) = line.split_once("transcripts:")?;
            let rest = rest.trim().strip_prefix("workspace")?;
            Some(names(rest.split("-->").next().unwrap_or(rest)))
        })
        .flatten()
        .collect()
}

/// `a, b c` → `["a", "b", "c"]`: a normalize clause's names.
fn names(list: &str) -> Vec<String> {
    list.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|w| !w.is_empty())
        .map(str::to_string)
        .collect()
}

/// Every file (anything but a directory) under `home`, relative to it, sorted: what a page
/// wrote into a home it did not declare. An empty directory is not a write.
pub fn stray_writes(home: &Path) -> Vec<PathBuf> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            match entry.file_type() {
                Ok(t) if t.is_dir() => walk(root, &path, out),
                _ => out.push(path.strip_prefix(root).unwrap_or(&path).to_path_buf()),
            }
        }
    }
    let mut out = Vec::new();
    walk(home, home, &mut out);
    out.sort();
    out
}

/// Is `name` a path a `file` block may write: relative, and with no `..` to leave the scratch
/// directory by?
pub fn safe_file_name(name: &str) -> bool {
    let path = Path::new(name);
    !name.is_empty()
        && path.is_relative()
        && path
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
}

/// What a block declares: its kind, and the normalizers it names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Declaration {
    /// How the block is checked.
    pub kind: Kind,
    /// The normalizers named after `; normalize`, as written.
    pub normalize: Vec<String>,
    /// An explicit exit status for every command in this block; absent preserves output-only checks.
    pub exit: Option<u8>,
}

/// [`declaration`]'s kind alone.
///
/// ```
/// use book_transcripts::{declared, Kind};
///
/// // A program run declared manual, its output, then a REPL block: the marker is the run's.
/// let page = [
///     "<!-- transcript: manual — the reader's own crate -->",
///     "```bash",
///     "cargo run -p your-endpoints",
///     "```",
///     "",
/// ];
/// assert_eq!(declared(&page), Kind::Undeclared);
///
/// let wrapped = [
///     "<!-- transcript: manual — a server, over two stores another process holds",
///     "     on sockets. -->",
/// ];
/// assert_eq!(
///     declared(&wrapped),
///     Kind::Manual("a server, over two stores another process holds on sockets.".into())
/// );
/// ```
pub fn declared(above: &[&str]) -> Kind {
    declaration(above).kind
}

/// The declaration in the lines above a fence, the nearest one winning. The search stops at
/// the end of an earlier fence: a declaration belongs to the first block after it, never to
/// the next one as well. A comment that does not close on its first line runs on to the line
/// that does, so a reason wrapped over several lines is kept whole.
///
/// The one parser for `<!-- transcript: … -->`: the console runner, the `cargo run` check
/// ([`runs`]) and the ikigai book's REPL replay all call it, so a marker cannot mean one thing
/// to one check and another to the next (ledger #1075).
///
/// A `run`, `serve` or `continues` block may name [`normalizers`] after a semicolon. A `manual`
/// reason or a `file` name is read whole, semicolons and all: a reason is prose.
///
/// ```
/// use book_transcripts::{declaration, Kind};
///
/// let d = declaration(&["<!-- transcript: serve; normalize port, home -->"]);
/// assert_eq!(d.kind, Kind::Serve);
/// assert_eq!(d.normalize, ["port", "home"]);
///
/// let d = declaration(&["<!-- transcript: manual — needs a person; a terminal -->"]);
/// assert_eq!(d.kind, Kind::Manual("needs a person; a terminal".into()));
/// assert!(d.normalize.is_empty());
/// ```
pub fn declaration(above: &[&str]) -> Declaration {
    let plain = |kind| Declaration {
        kind,
        normalize: Vec::new(),
        exit: None,
    };
    for (at, line) in above.iter().enumerate().rev() {
        if line.trim_start().starts_with("```") {
            break;
        }
        let Some((_, rest)) = line.split_once("transcript:") else {
            continue;
        };
        let text = comment_text(rest, &above[at + 1..]);
        let rest = text.as_str();
        if let Some(name) = rest.strip_prefix("file ") {
            return plain(Kind::File(name.trim().to_string()));
        }
        if let Some(reason) = rest.strip_prefix("manual") {
            let reason = reason.trim().trim_start_matches(['—', '-', ':']).trim();
            return plain(Kind::Manual(reason.to_string()));
        }
        let mut clauses = rest.split(';').map(str::trim);
        let head = clauses.next().unwrap_or_default();
        let kind = match head {
            "run" => Kind::Run,
            "serve" => Kind::Serve,
            "stop" => Kind::Stop,
            "restart" => Kind::Restart,
            "continues" => Kind::Continues,
            _ => return plain(Kind::Invalid(format!("unknown transcript kind `{head}`"))),
        };
        let mut normalize = Vec::new();
        let mut exit = None;
        for clause in clauses {
            if let Some(list) = clause.strip_prefix("normalize ") {
                normalize.extend(names(list));
            } else if let Some(code) = clause.strip_prefix("exit ") {
                if exit.is_some() || matches!(kind, Kind::Serve | Kind::Restart) {
                    return plain(Kind::Invalid(
                        "exit must appear once, on a run, continues or stop block".into(),
                    ));
                }
                match code.parse::<u8>() {
                    Ok(code) => exit = Some(code),
                    Err(_) => {
                        return plain(Kind::Invalid(format!(
                            "invalid exit status `{code}`; expected 0..255"
                        )))
                    }
                }
            } else {
                return plain(Kind::Invalid(format!(
                    "unknown transcript clause `{clause}`"
                )));
            }
        }
        return Declaration {
            kind,
            normalize,
            exit,
        };
    }
    plain(Kind::Undeclared)
}

/// A declaration's text: the rest of its first line and, when the comment does not close
/// there, each line after it up to the one that closes it, trimmed and joined by single
/// spaces, without the `-->` or anything after it. No fence can sit between the two:
/// [`declared`] searches upward and stops at the first one, so `after` holds none.
fn comment_text(first: &str, after: &[&str]) -> String {
    let mut text = first.trim().to_string();
    if !first.contains("-->") {
        for line in after {
            let line = line.trim();
            if !line.is_empty() {
                text.push(' ');
                text.push_str(line);
            }
            if line.contains("-->") {
                break;
            }
        }
    }
    let text = text
        .split_once("-->")
        .map_or(text.as_str(), |(head, _)| head);
    text.trim().to_string()
}

/// A block's commands, each with the output lines that follow it.
fn commands(body: &[&str]) -> Vec<Command> {
    let mut out: Vec<Command> = Vec::new();
    let mut i = 0;
    while i < body.len() {
        let line = body[i];
        if let Some(first) = line.strip_prefix(PROMPT) {
            let mut text = first.to_string();
            while text.ends_with('\\') && i + 1 < body.len() {
                text.pop();
                text.truncate(text.trim_end().len());
                i += 1;
                text.push(' ');
                text.push_str(body[i].trim());
            }
            out.push(Command {
                text: text.trim().to_string(),
                expected: Vec::new(),
            });
        } else if let Some(last) = out.last_mut() {
            last.expected.push(line.to_string());
        }
        i += 1;
    }
    out
}

/// Every markdown page under `dir`, sorted, so a report is stable.
pub fn pages(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    collect(dir, &mut out)?;
    out.sort();
    Ok(out)
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
            out.push(path);
        }
    }
    Ok(())
}

/// The one platform line gonk prints first on Linux, before anything else it says: it sets, or
/// leaves alone, the glibc malloc arena limit (`gonk: set the glibc malloc arena limit to 2`,
/// `gonk: leaving the glibc malloc arena limit to MALLOC_ARENA_MAX / GLIBC_TUNABLES`). macOS
/// prints nothing like it, so a page cannot show it without being wrong on one of the two.
pub fn is_platform_notice(line: &str) -> bool {
    line.trim_start().starts_with("gonk: ") && line.contains("glibc malloc arena limit")
}

/// Drop that line where it leads the output, and only there: a copy anywhere else still counts.
pub fn without_leading_platform_notice(lines: Vec<String>) -> Vec<String> {
    let skip = lines.iter().take_while(|l| is_platform_notice(l)).count();
    lines.into_iter().skip(skip).collect()
}

/// Drop what legitimately differs and means nothing: blank lines and trailing whitespace.
pub fn normalize<I, S>(lines: I) -> Vec<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    lines
        .into_iter()
        .map(|l| l.as_ref().trim_end().to_string())
        .filter(|l| !l.is_empty())
        .collect()
}

/// The marker that matches anything: a whole line of it, any lines; inside a line, any text.
pub const ANY: &str = "…";

/// Does one actual line match one expected line, where `…` matches any run of characters?
pub fn line_matches(expected: &str, actual: &str) -> bool {
    let parts: Vec<&str> = expected.split(ANY).collect();
    if parts.len() == 1 {
        return expected == actual;
    }
    let (first, rest) = parts.split_first().expect("split yields one part at least");
    let Some(mut tail) = actual.strip_prefix(first) else {
        return false;
    };
    let (last, middle) = rest.split_last().expect("two parts at least");
    for part in middle {
        match tail.find(part) {
            Some(at) => tail = &tail[at + part.len()..],
            None => return false,
        }
    }
    tail.len() >= last.len() && tail.ends_with(last)
}

/// Does `actual` match `expected`, line by line, where a line that is exactly `…` matches any
/// run of lines (none included) and a `…` within a line matches any text on it?
pub fn matches(expected: &[String], actual: &[String]) -> bool {
    alignment(expected, actual).is_some()
}

/// How `actual` matches `expected`, if it does: for every expected line that is not a lone `…`,
/// the index of the actual line it matched, as `(expected, actual)` pairs in order. The first
/// alignment found is returned (a `…` takes as few lines as it can). This is what a binding
/// normalizer learns from: the line the page shows beside the line the run printed in its place.
///
/// ```
/// use book_transcripts::alignment;
///
/// let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
/// assert_eq!(
///     alignment(&s(&["a", "…", "d"]), &s(&["a", "b", "c", "d"])),
///     Some(vec![(0, 0), (2, 3)])
/// );
/// assert_eq!(alignment(&s(&["a"]), &s(&["b"])), None);
/// ```
pub fn alignment(expected: &[String], actual: &[String]) -> Option<Vec<(usize, usize)>> {
    fn go(
        expected: &[String],
        e: usize,
        actual: &[String],
        a: usize,
        out: &mut Vec<(usize, usize)>,
    ) -> bool {
        let Some(head) = expected.get(e) else {
            return a == actual.len();
        };
        if head.trim() == ANY {
            return (a..=actual.len()).any(|skip| go(expected, e + 1, actual, skip, out));
        }
        match actual.get(a) {
            Some(first) if line_matches(head, first) => {
                out.push((e, a));
                if go(expected, e + 1, actual, a + 1, out) {
                    return true;
                }
                out.pop();
                false
            }
            _ => false,
        }
    }
    let mut out = Vec::new();
    go(expected, 0, actual, 0, &mut out).then_some(out)
}

/// A command with its `{{#include PATH}}`s replaced the way mdbook replaces them when it
/// renders the page, so the line a reader sees and the line the check runs are the same line.
/// PATH is relative to the page's directory, `page_dir`, as it is for mdbook.
///
/// It exists for a PIN held in a one-line file (`books/gonk/starter.rev`): a command such as
/// `git -C starter checkout --quiet {{#include ../../starter.rev}}` names the revision the
/// book checks without a second copy of it on the page, so moving the pin stays a one-line
/// change. Only that shape is taken: a whole file of ONE line, its trailing newline dropped (as
/// mdbook prints it). A line range or an anchor (`{{#include f:2}}`, `{{#include f:name}}`),
/// a file of several lines, an unclosed `{{#include` or a file that cannot be read is an
/// error, never a command run with the include left in it.
///
/// ```
/// use book_transcripts::expand_includes;
///
/// let dir = std::env::temp_dir().join(format!("bt-include-doc-{}", std::process::id()));
/// std::fs::create_dir_all(dir.join("src/ways")).unwrap();
/// std::fs::write(dir.join("starter.rev"), "38f539e\n").unwrap();
/// let page = dir.join("src/ways");
/// assert_eq!(
///     expand_includes("git checkout {{#include ../../starter.rev}}", &page).unwrap(),
///     "git checkout 38f539e"
/// );
/// assert_eq!(expand_includes("no include here", &page).unwrap(), "no include here");
/// std::fs::remove_dir_all(&dir).unwrap();
/// ```
pub fn expand_includes(command: &str, page_dir: &Path) -> Result<String, String> {
    const OPEN: &str = "{{#include ";
    let mut out = String::new();
    let mut rest = command;
    while let Some(at) = rest.find(OPEN) {
        out.push_str(&rest[..at]);
        let after = &rest[at + OPEN.len()..];
        let Some(close) = after.find("}}") else {
            return Err(format!("an unclosed `{OPEN}` in `{command}`"));
        };
        let target = after[..close].trim();
        if target.is_empty() || target.contains(':') {
            return Err(format!(
                "`{{{{#include {target}}}}}`: a command takes a whole one-line file only, \
                 never a line range or an anchor"
            ));
        }
        let path = page_dir.join(target);
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("`{{{{#include {target}}}}}` ({}): {e}", path.display()))?;
        let text = text.trim_end_matches(['\n', '\r']);
        if text.contains('\n') {
            return Err(format!(
                "`{{{{#include {target}}}}}` is several lines; a command takes a one-line file"
            ));
        }
        out.push_str(text);
        rest = &after[close + 2..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Is this command forbidden to run on a machine that has a real gonk? Returns why.
///
/// A real gonk listens on 1062 (HTTP, and QUIC on UDP) and its socket is `~/.ikigai/gonk.sock`.
/// The runner gives every command a scratch `HOME`, so `~` and the default socket are scratch;
/// a PORT is not, and a `curl … :1062/iki/ledger/append` in a page would file an item in the
/// reader's — or the maintainer's — real ledger every time the check ran. So a page may not
/// name that port in anything the runner executes, and the check refuses before running it.
///
/// 1060 stays refused too: it was gonk's default until 2026-10-12, and a live service on this
/// machine may hold it.
pub fn refused(command: &str) -> Option<&'static str> {
    if command.contains("1062") || command.contains("1060") {
        return Some(
            "names port 1062 or 1060, ports a live service on this machine uses — a book's \
             transcript must run against a scratch gonk on a port of its own (the gonk book \
             uses 1070)",
        );
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn only_gonks_glibc_arena_line_is_a_platform_notice_and_only_when_it_leads() {
        for line in [
            "gonk: set the glibc malloc arena limit to 2",
            "gonk: leaving the glibc malloc arena limit to MALLOC_ARENA_MAX / GLIBC_TUNABLES",
        ] {
            assert!(is_platform_notice(line), "{line}");
        }
        assert!(!is_platform_notice("gonk: something else went wrong"));
        assert!(!is_platform_notice(
            "ikigai-gonk 0.1.3 — holding the store at …"
        ));
        let lead = s(&[
            "gonk: set the glibc malloc arena limit to 2",
            "ikigai-gonk 0.1.3 — holding the store at /x",
            "gonk: set the glibc malloc arena limit to 2",
        ]);
        assert_eq!(
            without_leading_platform_notice(lead),
            s(&[
                "ikigai-gonk 0.1.3 — holding the store at /x",
                "gonk: set the glibc malloc arena limit to 2"
            ])
        );
        let none = s(&["ikigai-gonk 0.1.3 — holding the store at /x"]);
        assert_eq!(without_leading_platform_notice(none.clone()), none);
    }

    #[test]
    fn an_inline_ellipsis_matches_any_text_on_the_line() {
        assert!(line_matches(
            "#1 urn:iki:ledger:default:item:…",
            "#1 urn:iki:ledger:default:item:01m495wy306p819ms8h5jyc"
        ));
        assert!(line_matches("a … b … c", "a x b y c"));
        assert!(line_matches("…", ""));
        assert!(!line_matches("#1 …", "#2 x"));
        assert!(!line_matches("a…b", "ab-"), "the end is anchored");
        assert!(
            !line_matches("ab…ba", "aba"),
            "the two ends may not overlap"
        );
    }

    #[test]
    fn a_line_of_ellipsis_matches_any_run_of_lines() {
        assert!(matches(&s(&["a", "…", "d"]), &s(&["a", "b", "c", "d"])));
        assert!(matches(&s(&["a", "…", "d"]), &s(&["a", "d"])));
        assert!(matches(&s(&["a", "…"]), &s(&["a", "b"])));
        assert!(!matches(&s(&["a", "d"]), &s(&["a", "b", "d"])));
        assert!(!matches(&s(&["a"]), &s(&["a", "b"])), "nothing may follow");
        assert!(matches(&s(&["…", "x …"]), &s(&["a", "x 1", "x 2"])));
    }

    #[test]
    fn blank_lines_and_trailing_space_are_not_differences() {
        assert_eq!(normalize(["a  ", "", "b"]), s(&["a", "b"]));
    }

    #[test]
    fn a_page_yields_its_blocks_their_declarations_and_their_commands() {
        let page = "\
Start it:

<!-- transcript: serve -->
```console
$ ikigai-gonk --port 1070
ikigai-gonk 0.1.0 — holding the store at …
```

<!-- transcript: run -->
```console
$ curl -s -X POST --data-binary 'x' \\
    http://127.0.0.1:1070/iki/ledger/append
#1 urn:iki:ledger:default:item:…

$ curl -s http://127.0.0.1:1070/iki/ledger/items
   #1  open    p-  x
```

<!-- transcript: manual — it opens a browser -->
```console
$ open http://localhost:1070/
```

```console
$ echo undeclared
undeclared
```

```text
$ not a console fence, not a transcript
```
";
        let blocks = scan_page("p.md", page);
        assert_eq!(blocks.len(), 4, "{blocks:#?}");
        assert_eq!(blocks[0].kind, Kind::Serve);
        assert_eq!(blocks[0].line, 5);
        assert_eq!(blocks[1].kind, Kind::Run);
        assert_eq!(
            blocks[1].commands[0].text,
            "curl -s -X POST --data-binary 'x' http://127.0.0.1:1070/iki/ledger/append"
        );
        assert_eq!(
            normalize(&blocks[1].commands[0].expected),
            s(&["#1 urn:iki:ledger:default:item:…"])
        );
        assert_eq!(blocks[1].commands.len(), 2);
        assert_eq!(
            blocks[2].kind,
            Kind::Manual("it opens a browser".to_string())
        );
        assert_eq!(blocks[3].kind, Kind::Undeclared);
    }

    #[test]
    fn a_file_declaration_takes_any_fence_and_keeps_its_lines_verbatim() {
        let page = "\
<!-- transcript: file .config/ikigai/config.toml -->
```toml
gonk.port = 1070
  # indented, kept
```

```toml
not = \"declared, so not a block\"
```

<!-- transcript: run -->
```console
$ cat .config/ikigai/config.toml
gonk.port = 1070
```
";
        let blocks = scan_page("p.md", page);
        assert_eq!(blocks.len(), 2, "{blocks:#?}");
        assert_eq!(
            blocks[0].kind,
            Kind::File(".config/ikigai/config.toml".to_string())
        );
        assert_eq!(
            blocks[0].content,
            s(&["gonk.port = 1070", "  # indented, kept"])
        );
        assert!(blocks[0].commands.is_empty());
        assert_eq!(blocks[1].kind, Kind::Run);
    }

    #[test]
    fn a_file_block_may_not_leave_the_scratch_directory() {
        assert!(safe_file_name("review.md"));
        assert!(safe_file_name(".config/ikigai/config.toml"));
        assert!(!safe_file_name("../escape"));
        assert!(!safe_file_name("a/../../b"));
        assert!(!safe_file_name("/etc/passwd"));
        assert!(!safe_file_name(""));
    }

    #[test]
    fn output_before_any_command_is_an_orphan() {
        let blocks = scan_page("p.md", "```console\nstray\n$ true\n```\n");
        assert_eq!(blocks[0].orphans, s(&["stray"]));
    }

    #[test]
    fn a_page_declares_its_home_once_with_a_reason() {
        assert_eq!(home_declared("no declaration\n"), None);
        assert_eq!(
            home_declared("x\n<!-- transcripts: home — the server reads `~` -->\ny\n"),
            Some("the server reads `~`".to_string())
        );
        assert_eq!(
            home_declared("<!-- transcripts: home -->\n"),
            Some(String::new()),
            "declared without a reason: the runner refuses it"
        );
        assert_eq!(
            home_declared("<!-- transcript: run -->\n"),
            None,
            "a block's declaration is not a page's"
        );
    }

    #[test]
    fn a_stray_write_is_a_file_and_an_empty_directory_is_not() {
        let home = std::env::temp_dir().join(format!("bt-stray-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(home.join(".ikigai/workspace")).unwrap();
        assert!(stray_writes(&home).is_empty(), "an empty directory");
        fs::create_dir_all(home.join(".config/ikigai")).unwrap();
        fs::write(home.join(".config/ikigai/config.toml"), "x = 1\n").unwrap();
        assert_eq!(
            stray_writes(&home),
            vec![PathBuf::from(".config/ikigai/config.toml")]
        );
        fs::remove_dir_all(&home).unwrap();
    }

    #[test]
    fn a_declaration_belongs_to_its_own_fence_and_never_reaches_past_an_earlier_one() {
        // Ledger #1075: a program run declared manual, its output fence, then a later block
        // whose five lines above still hold the marker. The marker is the run's alone.
        let above = [
            "<!-- transcript: manual — the reader's own crate -->",
            "```bash",
            "cargo run -p your-endpoints",
            "```",
            "",
        ];
        assert_eq!(declared(&above), Kind::Undeclared);
        assert_eq!(
            declared(&above[..1]),
            Kind::Manual("the reader's own crate".into())
        );
        // The nearest declaration wins.
        assert_eq!(
            declared(&[
                "<!-- transcript: manual — x -->",
                "<!-- transcript: serve -->"
            ]),
            Kind::Serve
        );
    }

    #[test]
    fn a_reason_wrapped_over_several_lines_is_kept_whole() {
        let above = [
            "prose",
            "<!-- transcript: manual — a server, over two stores another repository's process holds on",
            "     sockets; crates/ttt-host/tests/host.rs tests the host itself. -->",
        ];
        assert_eq!(
            declared(&above),
            Kind::Manual(
                "a server, over two stores another repository's process holds on sockets; \
                 crates/ttt-host/tests/host.rs tests the host itself."
                    .into()
            )
        );
        assert_eq!(
            declared(&[
                "<!-- transcript: manual —",
                "",
                "   one",
                "   two",
                "-->",
                "x"
            ]),
            Kind::Manual("one two".into()),
            "blank lines inside the comment add nothing, and the search ends at its close"
        );
        assert_eq!(
            declared(&["<!-- transcript: manual — closed --> trailing words"]),
            Kind::Manual("closed".into())
        );
    }

    #[test]
    fn every_declaration_word_is_read() {
        let kind = |text: &str| declared(&[text]);
        assert_eq!(kind("<!-- transcript: run -->"), Kind::Run);
        assert_eq!(kind("<!-- transcript: serve -->"), Kind::Serve);
        assert_eq!(kind("<!-- transcript: continues -->"), Kind::Continues);
        assert_eq!(
            kind("<!-- transcript: file a/b.toml -->"),
            Kind::File("a/b.toml".into())
        );
        assert_eq!(
            kind("<!-- transcript: manual -->"),
            Kind::Manual(String::new())
        );
        assert_eq!(
            kind("<!-- transcripts: home — a page's -->"),
            Kind::Undeclared
        );
    }

    #[test]
    fn the_real_gonks_port_is_refused() {
        assert!(refused("curl http://127.0.0.1:1062/iki/ledger/items").is_some());
        assert!(refused("ikigai --connect quic://server.local:1062 -c 'source x'").is_some());
        assert!(refused("curl http://127.0.0.1:1070/iki/ledger/items").is_none());
    }

    #[test]
    fn the_old_default_port_stays_refused() {
        // gonk's default until 2026-10-12, and a port a live service may hold.
        assert!(refused("curl http://127.0.0.1:1060/iki/ledger/items").is_some());
        assert!(refused("ikigai --connect quic://server.local:1060 -c 'source x'").is_some());
    }

    #[test]
    fn an_include_is_a_whole_one_line_file_or_an_error() {
        let dir = std::env::temp_dir().join(format!("bt-include-{}", std::process::id()));
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("one.rev"), "abc123\n").unwrap();
        fs::write(dir.join("two.txt"), "a\nb\n").unwrap();
        let page = dir.join("src");
        assert_eq!(
            expand_includes("x {{#include ../one.rev}} y {{#include ../one.rev}}", &page).unwrap(),
            "x abc123 y abc123",
            "every include on the line, each replaced"
        );
        assert!(
            expand_includes("{{#include ../two.txt}}", &page).is_err(),
            "several lines"
        );
        assert!(
            expand_includes("{{#include ../one.rev:1}}", &page).is_err(),
            "a range"
        );
        assert!(
            expand_includes("{{#include ../one.rev:pin}}", &page).is_err(),
            "an anchor"
        );
        assert!(
            expand_includes("{{#include ../one.rev", &page).is_err(),
            "unclosed"
        );
        assert!(
            expand_includes("{{#include ../none.rev}}", &page).is_err(),
            "unreadable"
        );
        fs::remove_dir_all(&dir).unwrap();
    }
}
