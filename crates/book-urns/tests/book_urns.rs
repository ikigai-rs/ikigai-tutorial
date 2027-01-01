//! Every resource name the book prints must resolve somewhere real.
//!
//! Read `crates/book-urns/src/lib.rs` first: it explains the two authorities and why a
//! gate that cannot tell them apart is worse than no gate at all.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use book_urns::{Context, Exemption, Mention, Scan, Vocabulary};
use futures::executor::block_on;
use ikigai_core::{ArgRef, Capability, Error, Iri, Request, Resolution, Scope, Space, Verb};

/// The repository root, from this crate's manifest directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .canonicalize()
        .expect("the workspace root is two levels up from this crate")
}

fn book_src() -> PathBuf {
    repo_root().join("books/ikigai/src")
}

fn scan() -> Scan {
    book_urns::scan_tree(&book_src()).expect("the book scans")
}

fn vocabulary() -> Vocabulary {
    let path = repo_root().join("books/ikigai/cli-vocabulary.txt");
    let text = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    Vocabulary::parse(&text)
}

/// Is `iri` bound in this space? A `Source` resolution that hits is exactly the question
/// "does anything answer to this name", and it invokes nothing.
///
/// A name with a `{var}` in it is not a name but a TEMPLATE — `urn:iki:tutorial:ttt:cell:{x}:{y}`
/// — and prose quotes those whenever it describes a family of cells. No IRI parses with a
/// brace in it, so resolution cannot answer; the authority is the space's own list of
/// what it binds, and the check is that one of its patterns is that template, verbatim.
/// Same teeth both ways: a renamed template fails here, and an `unbound` template that
/// somebody binds fails its directive.
fn binds(space: &dyn Space, iri: &str) -> bool {
    if iri.contains('{') {
        return space
            .entries()
            .unwrap_or_default()
            .iter()
            .any(|entry| entry.pattern == iri);
    }
    let Ok(parsed) = Iri::parse(iri) else {
        return false;
    };
    let request = Request::new(Verb::Source, parsed);
    matches!(space.resolve(&request, &Scope::empty()), Resolution::Hit(_))
}

/// The hosts this workspace builds — the ones the book actually stands a reader in front
/// of: the two it quotes listings from, and the reader's own, which the exercises name.
fn book_hosts() -> Vec<(&'static str, Arc<dyn Space>)> {
    // Each indexed store starts a commit timer. Share one across the name checks.
    static CATALOG: std::sync::LazyLock<Arc<dyn Space>> =
        std::sync::LazyLock::new(graph_authority::catalog_space);
    vec![
        (
            "hello_camel::space()",
            Arc::new(hello_camel::space()) as Arc<dyn Space>,
        ),
        (
            "building_endpoints::space()",
            Arc::new(building_endpoints::space(None)) as Arc<dyn Space>,
        ),
        (
            "loadable_module::host_space()",
            Arc::new(loadable_module::host_space()) as Arc<dyn Space>,
        ),
        (
            "your_endpoints::module::host_space()",
            Arc::new(your_endpoints::module::host_space()) as Arc<dyn Space>,
        ),
        (
            "tic_tac_toe::space()",
            Arc::new(tic_tac_toe::space()) as Arc<dyn Space>,
        ),
        (
            "time_resource::space()",
            Arc::new(time_resource::space()) as Arc<dyn Space>,
        ),
        (
            "event_fold::space()",
            Arc::new(event_fold::space()) as Arc<dyn Space>,
        ),
        (
            "spreadsheet::space()",
            Arc::new(spreadsheet::space()) as Arc<dyn Space>,
        ),
        (
            "push::space()",
            Arc::new(push::space(Arc::default())) as Arc<dyn Space>,
        ),
        (
            "live_space::Host, after live_space::FOUR_DOORS",
            live_space_root(),
        ),
        (
            "shop::root()",
            Arc::new(shop::root(Arc::default(), Arc::default())) as Arc<dyn Space>,
        ),
        (
            "shop::prefixes(\"shop\"), the prefix space a cell carries as a corridor",
            Arc::new(shop::prefixes("shop")) as Arc<dyn Space>,
        ),
        (
            "tic_tac_toe::declared::declaration_space()",
            Arc::new(tic_tac_toe::declared::declaration_space()) as Arc<dyn Space>,
        ),
        (
            "check_resource::space()",
            Arc::new(check_resource::space()) as Arc<dyn Space>,
        ),
        (
            "ikigai_compress::space(), the host \"Streams, I\" builds in its listings",
            Arc::new(ikigai_compress::space()) as Arc<dyn Space>,
        ),
        (
            "ikigai_fs::cacheable_space(…), the file mount \"Streams, II\" builds in its listings",
            Arc::new(ikigai_fs::cacheable_space(std::env::temp_dir())) as Arc<dyn Space>,
        ),
        (
            "quakes::space(), the recorded week \"Exploring without Rust\" runs on",
            Arc::new(quakes::space()) as Arc<dyn Space>,
        ),
        (
            "script_host::space()",
            Arc::new(script_host::space()) as Arc<dyn Space>,
        ),
        (
            "sentence_draft::space()",
            Arc::new(sentence_draft::space()) as Arc<dyn Space>,
        ),
        ("graph_authority::catalog_space()", Arc::clone(&CATALOG)),
        ("sign_resource::space()", sign_resource::space()),
    ]
}

/// The host of "A space that changes while it runs", with the chapter's first declaration
/// bound: a dynamic space is empty until one is, and the chapter names its four doors.
fn live_space_root() -> Arc<dyn Space> {
    let mut host = live_space::Host::start("workshop");
    host.write(live_space::FOUR_DOORS);
    Arc::clone(&host.root)
}

fn a_book_host_binds(iri: &str) -> Option<&'static str> {
    book_hosts()
        .into_iter()
        .find(|(_, space)| binds(space.as_ref(), iri))
        .map(|(name, _)| name)
        .or_else(|| the_kernel_answers(iri).then_some("hello_camel::kernel()"))
}

/// The third authority: names the **kernel** answers itself. `urn:kernel:*` and the stream
/// builtins `urn:stream:*` are intercepted before any space is consulted, so no `Space` binds
/// them and [`binds`] cannot see them — a Rust example naming `urn:kernel:catalog` would fail
/// the gate while working perfectly. So ask a real kernel: the tutorial host, which carries
/// the renderer the catalog needs.
///
/// "Answers" means the kernel recognized the operation. An unknown `urn:kernel:` or
/// `urn:stream:` suffix comes back `Unresolved`; anything else — a representation, a missing
/// argument, a denial, a facility the host did not install — is the kernel saying the name is
/// one of its own. `Source` is tried first, then `Sink` for the write-only ones
/// (`urn:kernel:cut`), which need a thread to name.
fn the_kernel_answers(iri: &str) -> bool {
    if !iri.starts_with("urn:kernel:") && !iri.starts_with("urn:stream:") {
        return false;
    }
    let Ok(parsed) = Iri::parse(iri) else {
        return false;
    };
    let kernel = hello_camel::kernel();
    let root = Capability::root();
    let recognized = |request: Request| {
        !matches!(
            block_on(kernel.issue(request, &root)),
            Err(Error::Unresolved(_))
        )
    };
    recognized(Request::new(Verb::Source, parsed.clone()))
        || recognized(
            Request::new(Verb::Sink, parsed)
                .with_arg("thread", ArgRef::Inline(b"urn-gate-probe".to_vec())),
        )
}

/// The kernel's own names are recognized by asking the kernel, so a misspelled one still fails:
/// the stream builtins answer (a missing argument, a facility not installed), an unknown
/// suffix under either prefix does not.
#[test]
fn the_kernel_answers_its_stream_builtins_and_nothing_else_under_the_prefix() {
    for name in [
        "urn:stream:collect",
        "urn:stream:text",
        "urn:stream:range",
        "urn:stream:spill",
    ] {
        assert!(the_kernel_answers(name), "{name}");
    }
    assert!(!the_kernel_answers("urn:stream:ranges"));
    assert!(!the_kernel_answers("urn:kernel:urn-gate-probe"));
}

/// A family is reachable if the book, the manifest, or a prefix-routed space can show
/// something under it. `urn:iki:tutorial:module:` is routed by a `ModuleSpace`, so a probe
/// under it
/// hits; `urn:iki:tutorial:` binds exactly, so the evidence is a sibling name instead.
fn family_is_reachable(prefix: &str, scan: &Scan, vocabulary: &Vocabulary) -> bool {
    if vocabulary.covers_family(prefix) {
        return true;
    }
    if a_book_host_binds(&format!("{prefix}urn-gate-probe")).is_some() {
        return true;
    }
    scan.mentions.iter().any(|m| {
        !m.is_prefix
            && m.urn.starts_with(prefix)
            && (vocabulary.covers(&m.urn) || a_book_host_binds(&m.urn).is_some())
    })
}

/// Capability scopes are authority, not resources: nothing resolves `urn:cap:fs:read:…`,
/// and the alias table is deliberately never applied to them. They are checked by the
/// crates that enforce them, not here.
fn is_capability_scope(urn: &str) -> bool {
    urn.starts_with("urn:cap:")
}

/// A node in the description graph — `<urn:ikigai:endpoint:camel-case:input:in>` — is a
/// name too, and the prose quotes several. Nothing *resolves* one: it is the skolem IRI
/// `ikigai-vocab` mints for an endpoint, an input or a contract so the catalog has no
/// blank nodes, or the IRI core mints for one row of the tool list (`urn:ikigai:match:…`,
/// a door and a verb). The authority for such a name is the graph that holds it, so the
/// check is that a tutorial host's catalog or tool list really contains it, in angle
/// brackets. A renamed skolem prefix or a renamed endpoint then fails here rather than
/// leaving the book quoting a graph that no longer exists.
fn is_graph_node(urn: &str) -> bool {
    urn.starts_with("urn:ikigai:endpoint:")
        || urn.starts_with(CONTRACT_PREFIX)
        || urn.starts_with("urn:ikigai:match:")
}

/// The contract prefix: `urn:ikigai:contract:{id}:{verb}:b3:{hex}` (core 0.1.91).
const CONTRACT_PREFIX: &str = "urn:ikigai:contract:";

/// A BLAKE3 digest in a contract IRI, as hex.
const DIGEST_HEX: usize = 64;

/// Whether a contract node spells its digest instead of eliding it. The digest is the
/// contract's content address, so it changes whenever the contract does (a summary's
/// wording included): a page that spells one goes stale on an edit nobody would think of
/// as touching it. The book writes `…` (`book_urns::ELIDED`), and Run prints the real one.
fn spells_a_digest(urn: &str) -> bool {
    urn.starts_with(CONTRACT_PREFIX)
        && urn.split(":b3:").nth(1).is_some_and(|tail| {
            tail.len() >= DIGEST_HEX
                && tail.as_bytes()[..DIGEST_HEX]
                    .iter()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
        })
}

/// Whether `graph` quotes `<node>`, reading an elided digest (`b3:…`) in `node` as exactly
/// 64 lower-case hex digits.
fn quotes(graph: &str, node: &str) -> bool {
    let Some((before, after)) = node.split_once(book_urns::ELIDED) else {
        return graph.contains(&format!("<{node}>"));
    };
    let (open, close) = (format!("<{before}"), format!("{after}>"));
    graph.match_indices(&open).any(|(at, _)| {
        let rest = &graph[at + open.len()..];
        rest.len() >= DIGEST_HEX
            && rest.as_bytes()[..DIGEST_HEX]
                .iter()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(b))
            && rest[DIGEST_HEX..].starts_with(&close)
    })
}

fn the_catalog_contains(node: &str) -> bool {
    use std::sync::OnceLock;
    static GRAPHS: OnceLock<Vec<String>> = OnceLock::new();
    let graphs = GRAPHS.get_or_init(|| {
        // The catalog is Turtle already; the tool list is a plain list of doors unless asked.
        let render = |kernel: &ikigai_core::Kernel, name: &str| {
            let mut request = Request::new(Verb::Source, Iri::parse(name).expect("a constant IRI"));
            if name == "urn:kernel:actions" {
                request = request.with_arg("as", ArgRef::Inline(b"text/turtle".to_vec()));
            }
            let repr = block_on(kernel.issue(request, &Capability::root()))
                .unwrap_or_else(|e| panic!("the tutorial host renders {name}: {e}"));
            String::from_utf8(repr.bytes).expect("Turtle is UTF-8")
        };
        // The page's kernel: Part I's space and the applied chapter's game, so a node the
        // game's `describe` cell prints is checked against a catalog that has it. Building
        // endpoints' kernel, which Part II's Rust examples run against, so a node a
        // `urn:kernel:explain` answer prints there (`counter`'s) is checked too. Each one's
        // catalog (endpoints, inputs, contracts) and its tool list (matches).
        [book_wasm::page_kernel(), building_endpoints::kernel()]
            .iter()
            .flat_map(|kernel| {
                ["urn:kernel:catalog", "urn:kernel:actions"].map(|name| render(kernel, name))
            })
            .collect()
    });
    graphs.iter().any(|graph| quotes(graph, node))
}

#[test]
fn an_elided_digest_matches_sixty_four_hex_digits_and_nothing_else() {
    let hex = "0123456789abcdef".repeat(4);
    let graph = format!(
        "<urn:ikigai:contract:t:source:b3:{hex}> a ik:Action ;\n\
         <urn:ikigai:contract:t:source:b3:{hex}:input:in> ik:inputName \"in\" ."
    );
    assert!(quotes(&graph, "urn:ikigai:contract:t:source:b3:…"));
    assert!(quotes(&graph, "urn:ikigai:contract:t:source:b3:…:input:in"));
    assert!(!quotes(&graph, "urn:ikigai:contract:t:sink:b3:…"));
    assert!(!quotes(
        &graph,
        "urn:ikigai:contract:t:source:b3:…:input:out"
    ));
    assert!(!quotes(&graph, "urn:ikigai:contract:t:source:b3:…:input"));
    assert!(spells_a_digest(&format!(
        "urn:ikigai:contract:t:source:b3:{hex}"
    )));
    assert!(!spells_a_digest("urn:ikigai:contract:t:source:b3:…"));
}

/// The kernel the page runs: `book_wasm::page_kernel()` compiled to wasm. A cell may name
/// only what it binds — Part I's space and the applied chapter's game
/// (`book_wasm::page_space()`), plus the kernel's own `urn:kernel:*` and `urn:stream:*`.
fn the_in_page_kernel_answers(iri: &str) -> bool {
    binds(&book_wasm::page_space(), iri) || the_kernel_answers(iri)
}

fn describe(mention: &Mention) -> String {
    let where_from = match mention.context {
        Context::Cli => "an `ikigai …` shell example",
        Context::Rust => "a Rust example",
        Context::Cell => "a runnable cell",
        Context::LiveCell => "a runnable cell in the page's live host",
        Context::PrefixedCell => "a runnable cell in the page's prefix space",
        Context::Prose => "prose",
    };
    format!("{} ({where_from}) names {}", mention.site(), mention.urn)
}

#[test]
fn every_name_the_book_prints_resolves_somewhere_real() {
    let scan = scan();
    let vocabulary = vocabulary();
    let mut failures: Vec<String> = Vec::new();

    assert!(
        scan.mentions.len() > 20,
        "the scanner found only {} names in {} — it is not reading the book",
        scan.mentions.len(),
        book_src().display()
    );

    for mention in &scan.mentions {
        if is_capability_scope(&mention.urn) {
            continue;
        }
        if is_graph_node(&mention.urn) {
            // A node's SHAPE (`urn:ikigai:contract:{id}:{verb}:b3:{hex}`) is not a node, and
            // says so the way any other placeholder does.
            if matches!(
                scan.exemption(&mention.urn).map(|d| d.kind),
                Some(Exemption::Illustration)
            ) {
                continue;
            }
            if spells_a_digest(&mention.urn) {
                failures.push(format!(
                    "{}: spells a contract's digest. It changes whenever the contract does; \
                     write `b3:…` and let Run print the real one.",
                    describe(mention)
                ));
            } else if !the_catalog_contains(&mention.urn) {
                failures.push(format!(
                    "{}: quotes a graph node no tutorial host's catalog or tool list contains.",
                    describe(mention)
                ));
            }
            continue;
        }

        match scan.exemption(&mention.urn).map(|d| d.kind) {
            Some(Exemption::Illustration) => continue,
            Some(Exemption::Unbound) => {
                if let Some(host) = a_book_host_binds(&mention.urn) {
                    failures.push(format!(
                        "{}: declared `unbound`, but {host} binds it. The prose says this \
                         name is gone; it is not.",
                        describe(mention)
                    ));
                }
                if vocabulary.covers(&mention.urn) {
                    failures.push(format!(
                        "{}: declared `unbound`, but books/ikigai/cli-vocabulary.txt \
                         claims the CLI resolves it.",
                        describe(mention)
                    ));
                }
                continue;
            }
            None => {}
        }

        if mention.is_prefix {
            if !family_is_reachable(&mention.urn, &scan, &vocabulary) {
                failures.push(format!(
                    "{}: nothing the book can reach lives under that prefix.",
                    describe(mention)
                ));
            }
            continue;
        }

        match mention.context {
            // A shell example runs against the CLI, which this workspace does not build.
            // Only the manifest can answer, and moving the goalposts to "some host, any
            // host" would let a name that exists only here look like a working command.
            Context::Cli => {
                if !vocabulary.covers(&mention.urn) {
                    failures.push(format!(
                        "{}: not in books/ikigai/cli-vocabulary.txt. If the CLI really \
                         resolves it, add it there and re-run the probe test; if it does \
                         not, the command in the book does not work.",
                        describe(mention)
                    ));
                }
            }
            // A runnable cell runs in the page, against book_wasm::page_kernel() and
            // nothing else — not the CLI, not the other parts' hosts.
            Context::Cell => {
                if !the_in_page_kernel_answers(&mention.urn) {
                    failures.push(format!(
                        "{}: the in-page kernel (book_wasm::page_kernel()) does not bind \
                         it, so Run would fail. Cells may name only what Part I's space \
                         or the tic-tac-toe game binds.",
                        describe(mention)
                    ));
                }
            }
            // A cell carrying `data-live` runs in the page's live host (book_wasm's `live:`
            // chain): the host of "A space that changes while it runs", whose doors are
            // whatever its cells have written. The chapter's cells write `FOUR_DOORS`.
            Context::LiveCell => {
                if !binds(live_space_root().as_ref(), &mention.urn)
                    && !the_kernel_answers(&mention.urn)
                {
                    failures.push(format!(
                        "{}: the page's live host does not bind it, even after the chapter's \
                         first declaration, so Run would fail.",
                        describe(mention)
                    ));
                }
            }
            // A cell carrying `data-prefixed` runs on the page's kernel with the prefix space
            // of "Short names in a space" ahead of its root, as a corridor: either answers.
            Context::PrefixedCell => {
                if !the_in_page_kernel_answers(&mention.urn)
                    && !binds(&shop::prefixes("shop"), &mention.urn)
                {
                    failures.push(format!(
                        "{}: neither the in-page kernel nor the prefix space binds it, so                          Run would fail.",
                        describe(mention)
                    ));
                }
            }
            // A Rust example runs in a host built right here.
            Context::Rust => {
                if a_book_host_binds(&mention.urn).is_none() {
                    failures.push(format!(
                        "{}: no host this workspace builds binds it.",
                        describe(mention)
                    ));
                }
            }
            // Prose may truthfully name anything the reader can reach either way.
            Context::Prose => {
                if a_book_host_binds(&mention.urn).is_none() && !vocabulary.covers(&mention.urn) {
                    failures.push(format!(
                        "{}: neither a host this workspace builds nor \
                         books/ikigai/cli-vocabulary.txt has it.",
                        describe(mention)
                    ));
                }
            }
        }
    }

    assert!(
        failures.is_empty(),
        "the book names {} resource{} nothing can resolve:\n  {}\n\nDeclare a deliberate \
         exception next to the prose that needs it:\n  <!-- urn-gate: unbound urn:x:y — \
         why -->\n  <!-- urn-gate: illustration urn:x:y — why -->",
        failures.len(),
        if failures.len() == 1 { "" } else { "s" },
        failures.join("\n  ")
    );
}

#[test]
fn no_vocabulary_entry_outlives_the_prose_that_needed_it() {
    let scan = scan();
    let vocabulary = vocabulary();
    // An entry is live when some name the book prints, in a shell example or in prose,
    // falls under it. A prefix entry is live when any printed name starts with it. A
    // printed prefix (`urn:repo:`) is kept reachable by the exact entries under it
    // (`family_is_reachable`), so those are live too: removing the last one would break it.
    let (prefix_mentions, names): (Vec<&Mention>, Vec<&Mention>) = scan
        .mentions
        .iter()
        .filter(|m| matches!(m.context, Context::Cli | Context::Prose))
        .partition(|m| m.is_prefix);
    let printed: Vec<&str> = names.iter().map(|m| m.urn.as_str()).collect();
    let mut stale: Vec<String> = vocabulary
        .exact_entries()
        .iter()
        .filter(|e| {
            !printed.iter().any(|p| p == e)
                && !prefix_mentions
                    .iter()
                    .any(|m| e.starts_with(m.urn.as_str()))
        })
        .cloned()
        .collect();
    stale.extend(
        vocabulary
            .prefix_entries()
            .iter()
            .filter(|prefix| !printed.iter().any(|p| p.starts_with(prefix.as_str())))
            .map(|prefix| format!("{prefix}*")),
    );
    assert!(
        stale.is_empty(),
        "books/ikigai/cli-vocabulary.txt lists {} entr{} no page prints in a shell example \
         or in prose:\n  {}\n\nRemove each one, after checking that no prefix entry \
         elsewhere in the file was relying on it.",
        stale.len(),
        if stale.len() == 1 { "y" } else { "ies" },
        stale.join("\n  ")
    );
}

#[test]
fn no_exemption_outlives_the_prose_that_needed_it() {
    let scan = scan();
    let stale: Vec<String> = scan
        .directives
        .iter()
        .filter(|d| !scan.mentions.iter().any(|m| m.urn == d.urn))
        .map(|d| {
            format!(
                "{}:{} exempts {}, which the book no longer names",
                d.file, d.line, d.urn
            )
        })
        .collect();

    assert!(
        stale.is_empty(),
        "stale urn-gate directives — delete them:\n  {}",
        stale.join("\n  ")
    );
}

#[test]
fn the_book_still_teaches_the_name_this_workspace_binds() {
    // A canary for the scanner itself: if the classifier ever silently stopped finding
    // anything, every other assertion above would pass vacuously.
    let scan = scan();
    assert!(
        scan.mentions
            .iter()
            .any(|m| m.urn == "urn:iki:tutorial:camel-case" && m.context == Context::Rust),
        "no Rust example names urn:iki:tutorial:camel-case — either the book changed or \
         the scanner stopped seeing Rust fences"
    );
    assert!(
        scan.mentions.iter().any(|m| m.context == Context::Cli),
        "no `ikigai …` shell example was classified as CLI — the thinnest part of the \
         book's gate is unguarded again"
    );
    assert!(
        scan.mentions.iter().any(|m| m.context == Context::Cell),
        "no runnable cell was found — either the payoff chapter lost its cells or the \
         scanner stopped reading data-cmd"
    );
}

/// A cross-reference must be checkable, and a chapter number is not.
///
/// The book's five stale numbers all pointed at the right file — merging two books
/// renumbered the second one, and the prose kept the old numbers — so every link resolved
/// and nothing complained. This is the check that would have complained.
///
/// Two rules, and they differ because only one of the two forms can be verified:
///
/// * `[chapter N](target)` is checked against `SUMMARY.md`. A number that disagrees with
///   the real one fails; so does one pointing at a chapter mdbook does not number.
/// * a bare `chapter N` is refused outright — there is no target, so there is nothing to
///   check it against, and it will be wrong after some future reorder with no way to know.
///
/// The fix for both is the same and it is why neither rule is a nuisance: name the
/// chapter. `[Where this actually stands](../modules/status.md)` says where to go and what
/// it is called, and a reorder cannot make either half false.
#[test]
fn a_cross_reference_names_a_chapter_rather_than_numbering_it() {
    let (linked, bare) = book_urns::chapter_numbers_in_tree(&book_src()).expect("the book scans");
    let summary = std::fs::read_to_string(book_src().join("SUMMARY.md")).expect("SUMMARY.md");
    let chapters = book_urns::summary_chapters(&summary);

    assert!(
        chapters.len() > 5,
        "SUMMARY.md parsed to {} numbered chapters — the parser is not reading it",
        chapters.len()
    );

    let mut failures: Vec<String> = Vec::new();
    for link in &linked {
        match book_urns::chapter_for(link, &chapters) {
            Some(chapter) if chapter.number == link.number => failures.push(format!(
                "{}:{}: `[chapter {}]` is right today and wrong after the next reorder. \
                 Write `[{}]({})`.",
                link.file, link.line, link.number, chapter.title, link.target
            )),
            Some(chapter) => failures.push(format!(
                "{}:{}: the prose says chapter {}, but {} is chapter {} — \"{}\". Write \
                 `[{}]({})`.",
                link.file,
                link.line,
                link.number,
                link.target,
                chapter.number,
                chapter.title,
                chapter.title,
                link.target
            )),
            None => failures.push(format!(
                "{}:{}: `[chapter {}]({})` points at something SUMMARY.md does not number \
                 (a prefix chapter, or a file it does not list).",
                link.file, link.line, link.number, link.target
            )),
        }
    }
    for number in &bare {
        failures.push(format!(
            "{}:{}: `{}` has no link, so nothing can check it. Name the chapter instead.",
            number.file, number.line, number.text
        ));
    }

    assert!(
        failures.is_empty(),
        "the book numbers a chapter where it could name one:\n  {}",
        failures.join("\n  ")
    );
}

/// The reader's crate is never quoted. `crates/your-endpoints` exists so the exercises
/// have a file to edit that is NOT one the chapters include listings from — doing exercise
/// 1 used to rewrite the chapter that set it. That property holds only as long as no
/// `{{#include}}` points there, and an include is one line anyone can add in good faith,
/// so this is checked rather than remembered.
#[test]
fn no_chapter_includes_a_listing_from_the_readers_crate() {
    let root = book_src();
    let mut files = Vec::new();
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("the book source is readable") {
            let path = entry.expect("a directory entry").path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
                out.push(path);
            }
        }
    }
    walk(&root, &mut files);
    assert!(files.len() > 10, "the walk is not reading the book");

    let offenders: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let text = std::fs::read_to_string(path).expect("a chapter is readable");
            let file = path
                .strip_prefix(&root)
                .expect("under the book root")
                .to_string_lossy()
                .into_owned();
            text.lines()
                .enumerate()
                .filter(|(_, line)| line.contains("#include") && line.contains("your-endpoints"))
                .map(|(index, _)| format!("{file}:{}", index + 1))
                .collect::<Vec<_>>()
        })
        .collect();

    assert!(
        offenders.is_empty(),
        "a chapter includes a listing from crates/your-endpoints, the file the exercises \
         edit — put the listing in the crate the chapter teaches instead:\n  {}",
        offenders.join("\n  ")
    );
}

/// The instrument behind the gate: probe a real `ikigai` for every exact manifest entry.
///
/// It needs a binary, which `cargo test` does not build, and a check that silently does not
/// run is the failure mode the gate above exists to avoid — so rather than skipping quietly
/// it is `#[ignore]`d, which says so out loud in the test output. CI runs it (ledger #1031):
/// `scripts/test-transcripts.sh`, in `pages.yml`'s `transcripts` job, runs it right after
/// the transcript replay with the same pinned `ikigai-cli` (`books/ikigai/ikigai-cli.version`)
/// first on PATH. By hand, against whatever `ikigai` you have:
///
///     cargo test -p book-urns --test book_urns -- --ignored --nocapture
///
/// Every probe runs in a scratch home, as the replay does: a name that resolves only
/// because of the prober's own config home (a mount, a peer) is not a name the book's
/// reader has, and a probe must not read or reach the prober's live services.
#[test]
#[ignore = "needs an `ikigai` binary on PATH; CI runs it via scripts/test-transcripts.sh"]
fn the_cli_vocabulary_matches_an_installed_binary() {
    let vocabulary = vocabulary();

    let home = std::env::temp_dir().join(format!("book-urns-probe-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(home.join(".config")).expect("a scratch home");
    let ikigai = || {
        let mut cmd = Command::new("ikigai");
        cmd.current_dir(&home)
            .env("HOME", &home)
            .env("XDG_CONFIG_HOME", home.join(".config"))
            .arg("--plain")
            .arg("-c");
        cmd
    };

    let version = ikigai().arg("help").output();
    let Ok(probe) = version else {
        panic!(
            "no `ikigai` on PATH. Install it with `cargo install ikigai-cli --locked`; \
             this test is the only thing that can tell you whether \
             books/ikigai/cli-vocabulary.txt is still true."
        );
    };
    assert!(probe.status.success(), "`ikigai -c help` failed");

    let mut missing = Vec::new();
    for entry in vocabulary.exact_entries() {
        // `describe` answers for anything bound in a space; the kernel's own resources
        // are intercepted before space resolution, so they answer to `source` instead —
        // and one of them, `urn:kernel:cut`, answers only to `sink`. A sink is a write,
        // so it is tried for the kernel's own family alone: cutting a thread in a
        // one-shot process that exits on the next line changes nothing, whereas a
        // probe that sank into `urn:file:` or `urn:llm:config` would.
        let mut commands = vec![format!("describe {entry}"), format!("source {entry}")];
        if entry.starts_with("urn:kernel:") {
            commands.push(format!("sink {entry} urn-gate-probe"));
        }
        let reachable = commands.iter().any(|command| {
            ikigai()
                .arg(command)
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false)
        });
        println!("{} {entry}", if reachable { "ok  " } else { "MISS" });
        if !reachable {
            missing.push(entry.clone());
        }
    }

    for prefix in vocabulary.prefix_entries() {
        println!("skip {prefix}* — a templated family; probe a concrete name by hand");
    }

    let _ = std::fs::remove_dir_all(&home);
    assert!(
        missing.is_empty(),
        "books/ikigai/cli-vocabulary.txt claims names this binary does not resolve: {}",
        missing.join(", ")
    );
}
