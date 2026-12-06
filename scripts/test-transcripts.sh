#!/usr/bin/env bash
# Run every shell transcript in the books that are checked this way, against the binaries
# they name, and fail on any that does not say what its command prints (ledger #165).
#
# What runs where is `crates/book-transcripts` (its docs say what a block declares and what
# "matches" means). This script supplies the binaries:
#
#   gonk  is pinned to ONE git revision, in `books/gonk/gonk.rev` — the file the book prints
#         its install line from and CI keys its cache on, so moving gonk is a one-line change.
#         It is installed here, `--locked`, into `target/gonk/<rev>/` (ignored by git) unless
#         that build is already there. The first install compiles RocksDB: minutes, once.
#         ⚠ Each revision builds in its OWN target directory (`target/gonk/<rev>/build`). With
#         one build directory shared across revisions, `cargo install --git --rev <new>` reported
#         the new revision "Fresh" and installed the OLD binary (seen moving 5050879 → 9b182ff,
#         2026-10-06): the pin moved and the check went on testing the previous gonk.
#
#   ikigai is `ikigai-cli` from crates.io, pinned to ONE version in `books/gonk/ikigai-cli.version`
#         (the same one-file shape: the book prints its install line from it, CI keys its cache
#         on it). Choose the release whose transports gonk's lock takes (`ikigai-ipc`, `-wire`,
#         `-web` share the cli's version), so the client a page runs speaks the wire the pinned
#         gonk serves. Installed `--locked` into `target/ikigai-cli/<version>/`.
#
#   the starter is ikigai-gonk-starter, pinned to ONE git revision in `books/gonk/starter.rev`
#         (the same one-file shape as gonk.rev). Each "Ways of working" page ends by generating a
#         repository with the starter's `tools/new.py --process <profile>`, and it gets the
#         starter as a reader does: `git clone https://github.com/ikigai-rs/ikigai-gonk-starter`
#         then `git checkout` of the pinned revision, which the page names with
#         `{{#include ../../starter.rev}}` (the runner expands it as mdbook renders it). It is
#         cloned ONCE here, into `target/gonk-starter/<rev>/`, and the pages' `git clone` of that
#         URL is pointed at that local clone by git's own `url.<base>.insteadOf`, passed in the
#         environment (`GIT_CONFIG_COUNT`, so no config file is written in any home): eight pages
#         make no network fetch, and every one checks out exactly the pinned commit. Without the
#         redirect (the runner run by hand) the same page clones from GitHub and checks out the
#         same commit, so the redirect changes where the bytes come from, never which bytes.
#
#   log-host is this workspace's own `crates/log-host`: the kernel Running ikigai's "Logging"
#         serves, because no released `ikigai` opens a log. Built here and copied alone into
#         `target/log-host/bin/`, as model-stub is.
#
#   the toolbox is ikigai-toolbox's real build, at the commit `books/ikigai/toolbox.rev` pins, made by
#         `scripts/build-toolbox.sh` into `target/toolbox-dist/<rev>/` and named to the pages by
#         `TOOLBOX_DIST`, which "Checking what you have" tells a reader to set after building it.
#         The build runs every time, as it does for the published book, so one that breaks fails
#         here. It runs in this script, not the page, because a page's HOME is the trap above,
#         which rustup would fill. The build needs rustup and node. gonk's lock takes the crate at
#         0.2.1, and v0.2.1 and v0.3.0 hold the same build inputs (`build.sh`, `patches/`, `web/`).
#
#   rage  is pinned to ONE crates.io version in `books/operations/rage.version`: the age-format
#         encryption that same chapter's offsite backup shows. Installed `--locked` into
#         `target/rage/<version>/`.
#
#   model-stub is this workspace's own `crates/model-stub`: a deterministic `urn:llm:` peer on a
#         Unix socket, which "Scripts and sentences in gonk", the "Ways of working" pages and
#         "A project of your own" start and mount so a scratch gonk drafts, explains and reviews without a real model or the
#         network. Built here and copied alone into
#         `target/model-stub/bin/`, so the page's PATH gains that one binary and not the rest of
#         `target/debug`.
#
# ⚠ Every page runs in a SCRATCH home (`HOME` and `XDG_CONFIG_HOME` point into a temporary
# directory), so nothing here reads or writes a real gonk's store, socket or grants; and a
# command naming port 1062 or 1060, ports a live service on this machine uses, is refused before
# it runs.
#
# The ikigai book's transcripts are REPL blocks (`ikigai> …`), not `console` blocks, and are
# replayed by `crates/book-urns/tests/book_transcripts.rs`, which is `#[ignore]`d because it
# needs an `ikigai` on PATH. This script supplies one and runs it (ledger #1023):
#
#   ikigai (for the ikigai Book) is `ikigai-cli` pinned SEPARATELY, in
#         `books/ikigai/ikigai-cli.version`: the gonk Book's pin follows gonk's lock, and the
#         ikigai Book's follows the release its pages were last replayed against, so they move
#         for different reasons. The `web` feature serves the Quakes HTTP view (no page needs
#         QUIC). The feature is in the install path, so a restored default-feature binary
#         is never reused for this build. Installed `--locked`
#         into `target/ikigai-book-cli/<version>+web/`, a root of its own so neither book's cache
#         key can restore or save the other's binary, and put FIRST on PATH for the test.
#
# Running ikigai (the Operations Book) is checked like the gonk Book, by `book-transcripts --strict`,
# against ITS OWN pin:
#
#   ikigai (for Running ikigai) is `ikigai-cli` pinned in `books/operations/ikigai-cli.version`,
#         the one file the book's introduction prints its install line and its `--version` output
#         from, so moving the pin is a one-line change (and a book PR, since the introduction
#         includes it). Built with `quic` AND `web`, because the book's serving chapters use the
#         QUIC transport and the HTTP door; the features are in the directory name, so a build
#         without them is never mistaken for one with. Installed `--locked` into
#         `target/ikigai-ops-cli/<version>+quic+web/`, a root of its own under a cache key of its
#         own. Its pages normalize what legitimately varies, block by block, and a server a page
#         starts on port 0 is reached at the port it printed (`book_transcripts::normalizers`).
#
# The same binary runs the ikigai Book's `console` blocks through `book-transcripts --strict`,
# like the gonk Book's (the "Exploring without Rust" part's script chapter is shell steps).
#
# The same binary then runs `crates/book-urns/tests/book_urns.rs`'s CLI-vocabulary probe
# (ledger #1031), `#[ignore]`d for the same reason: it asks that `ikigai` for every exact name in
# `books/ikigai/cli-vocabulary.txt`, the book's written-down claim about the CLI, so the claim is
# checked against the pinned release on every commit and moving the pin re-checks it.
#
# Every check runs whatever the ones before it say, and the script fails if any does.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

rev="$(tr -d '[:space:]' < books/gonk/gonk.rev)"
case "$rev" in
    *[!0-9a-f]*|'') echo "books/gonk/gonk.rev is not a git revision: '$rev'" >&2; exit 2 ;;
esac
if [ "${#rev}" -ne 40 ]; then
    echo "books/gonk/gonk.rev must be a full 40-character revision, not '$rev'" >&2
    exit 2
fi

# The book's install line names gonk's release tag (`books/gonk/gonk.tag`), which a reader can
# remember; the check installs the revision, which cannot move. A tag can be moved, so the two
# must still agree: the tag's commit is asked of GitHub, and a tag that names any other revision
# (or no longer exists) stops the check before anything is installed.
tag="$(tr -d '[:space:]' < books/gonk/gonk.tag)"
tagged="$(git ls-remote https://github.com/ikigai-rs/ikigai-gonk "refs/tags/$tag^{}" "refs/tags/$tag" | sort -k2 -r | head -n 1 | cut -f1)"
if [ "$tagged" != "$rev" ]; then
    echo "books/gonk/gonk.tag names '$tag', which is '${tagged:-not a tag}' in ikigai-gonk, not books/gonk/gonk.rev ($rev)" >&2
    exit 2
fi

root="target/gonk/$rev"
if [ ! -x "$root/bin/ikigai-gonk" ]; then
    echo "installing ikigai-gonk at $rev into $root (once per revision)"
    cargo install --locked --git https://github.com/ikigai-rs/ikigai-gonk --rev "$rev" \
        --root "$root" --target-dir "$root/build" ikigai-gonk
fi

cli="$(tr -d '[:space:]' < books/gonk/ikigai-cli.version)"
case "$cli" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) echo "books/gonk/ikigai-cli.version is not a version: '$cli'" >&2; exit 2 ;;
esac
# With the `quic` feature, which is not a default: "A QUIC client" connects to gonk's QUIC door
# with `ikigai --connect quic://…`, and a cli built without it refuses `quic://` targets. The
# feature is part of the directory name, so a build without it is never mistaken for one with.
cli_root="target/ikigai-cli/$cli+quic"
if [ ! -x "$cli_root/bin/ikigai" ]; then
    echo "installing ikigai-cli $cli (features: quic) into $cli_root (once per version)"
    cargo install --locked ikigai-cli --version "=$cli" --features quic \
        --root "$cli_root" --target-dir "$cli_root/build"
fi

book_cli="$(tr -d '[:space:]' < books/ikigai/ikigai-cli.version)"
case "$book_cli" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) echo "books/ikigai/ikigai-cli.version is not a version: '$book_cli'" >&2; exit 2 ;;
esac
book_cli_root="target/ikigai-book-cli/$book_cli+web"
if [ ! -x "$book_cli_root/bin/ikigai" ]; then
    echo "installing ikigai-cli $book_cli (features: web) into $book_cli_root (once per version)"
    cargo install --locked ikigai-cli --version "=$book_cli" --features web \
        --root "$book_cli_root" --target-dir "$book_cli_root/build"
fi

ops_cli="$(tr -d '[:space:]' < books/operations/ikigai-cli.version)"
case "$ops_cli" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) echo "books/operations/ikigai-cli.version is not a version: '$ops_cli'" >&2; exit 2 ;;
esac
ops_cli_root="target/ikigai-ops-cli/$ops_cli+quic+web"
if [ ! -x "$ops_cli_root/bin/ikigai" ]; then
    echo "installing ikigai-cli $ops_cli (features: quic, web) into $ops_cli_root (once per version)"
    cargo install --locked ikigai-cli --version "=$ops_cli" --features quic,web \
        --root "$ops_cli_root" --target-dir "$ops_cli_root/build"
fi

cargo build --quiet -p model-stub
stub_root="target/model-stub/bin"
mkdir -p "$stub_root"
cp target/debug/model-stub "$stub_root/"

cargo build --quiet -p log-host
log_host_root="target/log-host/bin"
mkdir -p "$log_host_root"
cp target/debug/log-host "$log_host_root/"

rage_version="$(tr -d '[:space:]' < books/operations/rage.version)"
case "$rage_version" in
    [0-9]*.[0-9]*.[0-9]*) ;;
    *) echo "books/operations/rage.version is not a version: '$rage_version'" >&2; exit 2 ;;
esac
rage_root="target/rage/$rage_version"
if [ ! -x "$rage_root/bin/rage" ]; then
    echo "installing rage $rage_version into $rage_root (once per version)"
    cargo install --locked rage --version "=$rage_version" \
        --root "$rage_root" --target-dir "$rage_root/build"
fi

toolbox_rev="$(tr -d '[:space:]' < books/ikigai/toolbox.rev)"
toolbox_dist="$PWD/target/toolbox-dist/$toolbox_rev"
./scripts/build-toolbox.sh "$toolbox_dist"

starter_rev="$(tr -d '[:space:]' < books/gonk/starter.rev)"
case "$starter_rev" in
    *[!0-9a-f]*|'') echo "books/gonk/starter.rev is not a git revision: '$starter_rev'" >&2; exit 2 ;;
esac
if [ "${#starter_rev}" -ne 40 ]; then
    echo "books/gonk/starter.rev must be a full 40-character revision, not '$starter_rev'" >&2
    exit 2
fi
starter_url="https://github.com/ikigai-rs/ikigai-gonk-starter"
starter="target/gonk-starter/$starter_rev"
if [ ! -d "$starter/.git" ]; then
    echo "cloning ikigai-gonk-starter at $starter_rev into $starter (once per revision)"
    rm -rf "$starter.partial"
    git clone --quiet --no-checkout "$starter_url" "$starter.partial"
    git -C "$starter.partial" checkout --quiet --detach "$starter_rev"
    mv "$starter.partial" "$starter"
fi
# The cache's HEAD is a BRANCH at the pin, never a detached commit, and this runs every time so
# an older cache is repaired too. A reader's `git clone` from GitHub checks out a branch; a clone
# of a repository whose HEAD is detached prints git's detached-HEAD advice, and `--quiet` does
# not silence it. That advice then lands in the page's output as if the reader would see it. It
# stayed hidden while the starter's `main` was the pinned commit, because clone then names the
# matching branch; the starter's `main` moving past the pin is what exposed it.
git -C "$starter" checkout --quiet -B main "$starter_rev"

# deno, when none is on PATH, is Deno at the version below, the release's own Linux x86_64
#         build, unzipped into `target/deno/<version>/` (ignored by git) once: the runner has a
#         python3 and no deno. Elsewhere, install Deno yourself; the script says it is missing.
#         It is fetched HERE, before any book runs, because the gonk Book's "Pages of your own"
#         part runs a face's own modules with it (as the starter's tests do), and the polyglot
#         tracks below need it too. `deno_path` is the directory the gonk pages get on PATH.
deno_version=2.9.7
deno_path="$(dirname "$(command -v deno 2> /dev/null || echo /nonexistent/deno)")"
if ! command -v deno > /dev/null 2>&1 && [ "$(uname -s)-$(uname -m)" = Linux-x86_64 ]; then
    deno_root="target/deno/$deno_version"
    if [ ! -x "$deno_root/deno" ]; then
        echo "fetching deno $deno_version into $deno_root (once per version)"
        mkdir -p "$deno_root"
        curl -fsSL -o "$deno_root/deno.zip" \
            "https://github.com/denoland/deno/releases/download/v$deno_version/deno-x86_64-unknown-linux-gnu.zip"
        unzip -q -o "$deno_root/deno.zip" -d "$deno_root"
        rm "$deno_root/deno.zip"
    fi
    deno_path="$PWD/$deno_root"
fi

status=0

echo "── gonk (ikigai-gonk $rev, ikigai-cli $cli, starter $starter_rev) ──────────────────"
TOOLBOX_DIST="$toolbox_dist" GIT_CONFIG_COUNT=1 \
    GIT_CONFIG_KEY_0="url.$PWD/$starter.insteadOf" GIT_CONFIG_VALUE_0="$starter_url" \
    cargo run --quiet -p book-transcripts -- books/gonk --strict --path "$root/bin" --path "$cli_root/bin" \
    --path "$stub_root" --path "$deno_path" \
    || status=1

# The gonk Book's "The Dashboard" commits its images, so nothing here compares them. This proves the
# one command that regenerates them still runs at the pin, and that the page still has what the
# chapter pictures (a stale entry, the backfill sentence, no tooltip), writing under target/ only.
# It needs Google Chrome and node: under CI a missing one fails it, elsewhere it says so and moves on.
echo "── the Dashboard chapter's capture (ikigai-gonk $rev) ──────────────────"
if [ -n "${CI:-}" ] || command -v google-chrome > /dev/null 2>&1; then
    ./scripts/capture-dashboard.sh --out target/dashboard-capture || status=1
else
    echo "not run: no google-chrome on PATH; ./scripts/capture-dashboard.sh --chrome <path> runs it with another"
fi

# The same for The ikigai Book's "Checking a resource": the one command still runs at the toolbox's
# pin, and the page still says what the chapter pictures, or the capture script stops and says so.
echo "── the Checking a resource chapter's capture (ikigai-toolbox $toolbox_rev) ──────────────────"
if [ -n "${CI:-}" ] || command -v google-chrome > /dev/null 2>&1; then
    ./scripts/capture-toolbox.sh --out target/toolbox-capture || status=1
else
    echo "not run: no google-chrome on PATH; ./scripts/capture-toolbox.sh --chrome <path> runs it with another"
fi

echo "── Running ikigai (ikigai-cli $ops_cli, features quic and web) ──────────────────"
"$ops_cli_root/bin/ikigai" --version
cargo run --quiet -p book-transcripts -- books/operations --strict --path "$ops_cli_root/bin" \
    --path "$log_host_root" --path "$rage_root/bin" \
    || status=1

# The harness's own serving fixture, with the same binary: a QUIC server on port 0 with the
# certificates `cert generate` and `cert add-client` make, reached at the port it printed, and its
# fingerprints held to the ones `add-client` printed. Not a book page; it proves the fixture the
# Operations Book's serving chapters will stand on (`crates/book-transcripts/tests/runner.rs`
# proves the same mechanism with no ikigai at all).
# HTTP also binds port 0, is reached before and after restart, and stops by PID. The QUIC
# fixture restarts into enrollment mode, then checks revocation at the next connection.
echo "── serving fixtures (ikigai-cli $ops_cli): HTTP/QUIC on port 0, restart, stop, revocation ──────────────────"
cargo run --quiet -p book-transcripts -- crates/book-transcripts/tests/fixtures/serving --strict \
    --path "$ops_cli_root/bin" \
    || status=1

# The test runs `ikigai` by name, so the pinned one goes first on PATH; `--version` is printed
# so the log says which binary the pages were replayed against.
echo "── ikigai (ikigai-cli $book_cli) ──────────────────"
PATH="$PWD/$book_cli_root/bin:$PATH"
ikigai --version
cargo test -p book-urns --test book_transcripts -- --ignored --nocapture || status=1

# The ikigai Book's shell steps (`console` blocks: a script replayed with `ikigai --quiet <`, a
# plan written with `-c` and `>`, an exit status) are run by the same runner as the gonk Book's,
# against the same pinned cli, one page one session, starting from the files its
# `transcripts: workspace` names. Its REPL blocks are the replay's above, not this.
echo "── ikigai shell steps (ikigai-cli $book_cli) ──────────────────"
cargo run --quiet -p book-transcripts -- books/ikigai --strict --path "$book_cli_root/bin" \
    || status=1

echo "── ikigai CLI vocabulary (ikigai-cli $book_cli) ──────────────────"
cargo test -p book-urns --test book_urns -- --ignored --nocapture || status=1

# The polyglot tracks' mounted peers, with the same binary first on PATH: each track's binding
# and family steps start a Python or Deno peer and mount it with `ikigai --mount`, which no REPL
# replay can do, so `scripts/polyglot-tracks.sh` starts them from the pages' own lines (with
# ikigai-python and ikigai-ts cloned at `main`) and compares what every command prints,
# verdicts included (ledger #2612). It needs python3 and deno (fetched above); under CI a
# missing one fails it.
PATH="$deno_path:$PATH"
echo "── the polyglot tracks' peers (ikigai-cli $book_cli) ──────────────────"
./scripts/polyglot-tracks.sh || status=1

# The full tic-tac-toe polyglot chapter: the same CLI pin and faces at main, plus the
# workspace host and both HTTP apps. Install blake3 in an isolated environment, as the
# tracks install their Python face; the standalone replay diagnoses a missing dependency.
echo "── tic-tac-toe polyglot stores and apps (ikigai-cli $book_cli) ──────────────────"
ttt_python="$PWD/target/ttt-python"
if python3 -m venv "$ttt_python" && "$ttt_python/bin/pip" install --quiet blake3; then
    PATH="$ttt_python/bin:$PATH" ./scripts/ttt-polyglot-demo.sh || status=1
else
    status=1
fi

exit "$status"
