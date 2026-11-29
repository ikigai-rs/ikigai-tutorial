# Explain, with a mounted model

[Browse roots](roots.md) showed how to serve a repository as resources: listings, bytes, hashes,
state. Every one of them is computed from the files. This chapter adds the first resource a
**model** writes: `urn:repo:{root}:explain:{path}`, a few sentences saying what a file is for,
derived once per version of the file and kept.

Two things make that more than "call an LLM". The answer is **archived**, keyed by the file's
content hash and a version tag, so the second reader of the same bytes gets it from the store
with no model call. And gonk does not link a model at all: it **mounts** one, at `urn:llm:`,
from another process. The Rust examples below bind a **stub model** directly in a kernel: it
returns a fixed answer without calling a real model. This lets you check the archive rules
without a model service. Later on this page, gonk mounts a socket to show what happens when
a model cannot be reached.

## A model is two names

browse asks a model through a **provider**, `urn:llm:{name}:ask`, with the prompt as an
argument, and reads which model that is from `urn:llm:{name}:model`. So a stand-in is a space
binding those two names. This one, from
[`crates/browse-host`](https://github.com/ikigai-rs/ikigai-tutorial/tree/main/crates/browse-host),
answers an explanation or a review (the next chapter's) depending on what it is asked, and
counts every ask:

```rust,ignore
{{#include ../../../../crates/browse-host/src/lib.rs:stub}}
```

It declares `urn:cap:net:*`, as the real `urn:llm:` module does: asking a model is network use,
and the capability is how a host decides who may spend it. The host puts browse beside it:

```rust,ignore
{{#include ../../../../crates/browse-host/src/lib.rs:kernel}}
```

`ExplainConfig` names which provider writes which layer and holds the store the archive lives
in; `Mount` names the roots. `config_home(None)` keeps browse from reading this machine's
configuration, so the run below is the same on every machine.

## Explaining a file

The repository is a directory holding one file, `src/lib.rs`:

```rust,ignore
{{#include ../../../../crates/browse-host/demo/src/lib.rs}}
```

Before anything is explained, **`explain-status`** says what an explain would cost, without
calling the model. Its plain face is three tab-separated fields: the state, the version tag
the answer would carry, and the model.

```rust
# extern crate browse_host;
# extern crate ikigai_core;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use browse_host::{ask, kernel, Scratch, EXPLANATION};
use ikigai_core::Verb;

let repo = Scratch::new();
let calls = Arc::new(AtomicUsize::new(0));
let browse = kernel(repo.path(), calls.clone());
let source = |iri: &str, args: &[(&str, &str)]| ask(&browse, Verb::Source, iri, args).unwrap();

let status = source("urn:repo:demo:explain-status:src/lib.rs", &[]);
assert_eq!(status, "derive\tcode-v1@stub-1\tstub-1");
assert_eq!(calls.load(Ordering::SeqCst), 0);

let explanation = source("urn:repo:demo:explain:src/lib.rs", &[]);
assert_eq!(explanation.trim(), EXPLANATION);
assert_eq!(calls.load(Ordering::SeqCst), 1);

let status = source("urn:repo:demo:explain-status:src/lib.rs", &[]);
assert_eq!(status, "archived\tcode-v1@stub-1\tstub-1");

// Again: from the archive. The model is not asked.
let json = source("urn:repo:demo:explain:src/lib.rs", &[("as", "application/json")]);
assert!(json.contains(r#""derived":false"#), "{json}");
assert!(json.contains(r#""version_tag":"code-v1@stub-1""#), "{json}");
assert_eq!(calls.load(Ordering::SeqCst), 1);
```

The state is `derive` until something has been archived for these bytes at this tag, and
`archived` after. `explain-status` has a third state, `stub`, for a binary file, which is
described in one line and never sent to a model.

The **version tag** is `{prompt}@{model}`. `code-v1` is the prompt browse uses for source code
(a note, a skill file and plain text each have their own); `stub-1` is what
`urn:llm:stub:model` said. Change either and the archived answer no longer applies, which is the
point: an explanation is evidence about *these bytes, asked this way, of this model*, and the
tag says which. The JSON face carries `derived`, true only on the read that called the model.

## The archive is keyed by the bytes

Edit the file, and the next explain is a new derivation; put the old bytes back, and the old
answer is still there:

```rust
# extern crate browse_host;
# extern crate ikigai_core;
# use std::sync::atomic::{AtomicUsize, Ordering};
# use std::sync::Arc;
use browse_host::{ask, kernel, Scratch, INITIALS_RS};
use ikigai_core::Verb;

let repo = Scratch::new();
let calls = Arc::new(AtomicUsize::new(0));
let browse = kernel(repo.path(), calls.clone());
let source = |iri: &str| ask(&browse, Verb::Source, iri, &[]).unwrap();

source("urn:repo:demo:explain:src/lib.rs");
repo.write("src/lib.rs", &format!("{INITIALS_RS}\n/// Shouts.\npub fn shout() {{}}\n"));
assert!(source("urn:repo:demo:explain-status:src/lib.rs").starts_with("derive\t"));
source("urn:repo:demo:explain:src/lib.rs");
assert_eq!(calls.load(Ordering::SeqCst), 2);

// Two versions archived, newest first: tag, content hash, model, when.
let versions = source("urn:repo:demo:explain-versions:src/lib.rs");
assert_eq!(versions.lines().count(), 2, "{versions}");
assert!(versions.lines().all(|v| v.starts_with("code-v1@stub-1\tsha256:")), "{versions}");

// Back to the first bytes: archived, and no third call.
repo.write("src/lib.rs", INITIALS_RS);
assert!(source("urn:repo:demo:explain-status:src/lib.rs").starts_with("archived\t"));
source("urn:repo:demo:explain:src/lib.rs");
assert_eq!(calls.load(Ordering::SeqCst), 2);
```

Nothing was invalidated, and nothing needed to be. An archive keyed by content cannot go stale:
an edit does not change the old entry, it asks for a different one. That is why gonk can keep
explanations forever and why reverting a file, or checking out an old branch, costs nothing.

## The cost line

A person deciding whether to click **Explain** wants to know what it will cost before it costs
anything. The status resource's HTML face is that sentence, and it is what gonk's file page shows
beside the button:

```rust
# extern crate browse_host;
# extern crate ikigai_core;
# use std::sync::atomic::AtomicUsize;
# use std::sync::Arc;
use browse_host::{ask, kernel, Scratch};
use ikigai_core::Verb;

let repo = Scratch::new();
let browse = kernel(repo.path(), Arc::new(AtomicUsize::new(0)));
let cost = || ask(&browse, Verb::Source, "urn:repo:demo:explain-status:src/lib.rs",
                  &[("as", "text/html")]).unwrap();

assert!(cost().contains("explain: not yet explained at this version — stub-1 will write it, \
                         which may take a while. After that it opens instantly."));
ask(&browse, Verb::Source, "urn:repo:demo:explain:src/lib.rs", &[]).unwrap();
assert!(cost().contains("explain: already explained at this version by stub-1 — \
                         opens instantly from the archive, no model call."));
```

Both sentences come from the same three facts the plain face prints; the page does not guess.

## Served: gonk with a model mounted

gonk composes exactly this, with a real store and a real model. The model is named on the
command line (or by a `gonk.mount` line in `config.toml`) as a peer to mount at `urn:llm:` —
a Unix socket, or `quic://host:port` with a certificate directory. Make a repository to browse,
and start a gonk of your own with a mount whose socket nothing is listening on. (Later chapters, from
[Your first saved query](../scripts/first.md) on, start a stub model process at a path like this one; here
nothing answers, on purpose.) In a new empty directory, as in [every
chapter](../introduction.md#a-gonk-per-chapter): if the gonk from [Browse roots](roots.md) is still
running, stop it first, since this one takes the same port.

Run `mkdir -p demo/src`, then save the following listing as `demo/src/lib.rs`:

<!-- transcript: file demo/src/lib.rs -->
```rust,ignore
/// A name's initials: "Ada Lovelace" is "AL".
pub fn initials(name: &str) -> String {
    name.split(' ').map(|word| &word[..1]).collect()
}
```

<!-- transcript: run -->
```console
$ mkdir -p .config/ikigai
$ printf 'gonk.browse.root = "demo=%s/demo"\n' "$PWD" > .config/ikigai/config.toml
```

<!-- transcript: serve -->
```console
$ ikigai-gonk --config-home "$PWD/.config/ikigai" --data-home "$PWD/.ikigai" --port 1070 --no-quic --no-backup --mount "prefer urn:llm:=$PWD/model.sock"
ikigai-gonk 0.1.3 — holding the store at …/.ikigai/store
  instance … — new at every start; open pages compare it
  search  word index of every ledger's titles, bodies and comments at …/.ikigai/store/text-index — … on disk now; derived, so it is rebuilt in the background after an unclean shutdown (searches scan until it is ready)
  http    http://localhost:1070/ — loopback (127.0.0.1:1070); anonymous read: default; 0 passkey(s), sessions 12 h or 60 min idle; anonymous SPARQL budget 1000 ms
  browse  urn:repo:{demo (watched)}:* — annotations and archive in <urn:iki:browse:graph:default>
…
  backup  …
  views   …
  llm     …/model.sock (sector urn:iki:gonk:sector:name:model; prefer; dialed on first use) — explain/review bound; file urn:llm:coder:ask @400, dir urn:llm:ask @600, review urn:llm:coder:ask @800, pr urn:llm:coder:ask @600 tokens; at most 2000 model calls an hour, every caller together (gonk.mount.calls_per_hour). Deriving needs urn:cap:net:localhost, which `--browse derive` mints and nothing else does
…
```

The `llm` line is the mount: where the model is, that it is **dialed on first use** rather than
at startup (so a model that is down does not stop a ledger from serving), and which provider
writes which layer, with each layer's token ceiling, and how many model calls an hour gonk
allows, every caller together (2000 unless `gonk.mount.calls_per_hour` says otherwise). gonk's defaults ask `urn:llm:coder:ask` for
files and reviews and `urn:llm:ask` for directories — names a peer running the `ikigai-llm`
module serves. The last sentence is the capability: deriving spends the model, so it needs a
network grant that only a `--browse derive` client is given.

Ask over the socket, as in the previous chapter:

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'source urn:gk:repo:demo:explain-status:src/lib.rs' -c 'source urn:gk:repo:demo:explain:src/lib.rs'
derive	code-v1@coder	coder
[uncacheable]
error: unavailable: the mounted peer at …/model.sock is not reachable (the last 1 dial(s) failed; the next is held off for … more)
— batch: 2 commands · request outcomes: uncacheable
```

The status still answers: it reads the archive and never calls the model. With no peer to ask,
the model is named by the provider's last segment, `coder`, instead of what `urn:llm:coder:model`
would have said. The explain itself is refused as `unavailable`, which is the honest answer: a
model that cannot be reached is not an explanation that is empty, and nothing is archived.

## Mounting a peer under any prefix

`gonk.mount` also brings in a dashboard, a classifier or a project's own module. The peer's
names answer through gonk's socket, QUIC and HTTP doors. In gonk's `config.toml`, each line
has the form `prefer <prefix>=<target> [cert-dir] [sector=<name or IRI>]`. Save these examples
as `peers/config.toml`, using your own paths and remote addresses:

<!-- transcript: file peers/config.toml -->
```toml
gonk.mount = "prefer urn:llm:=quic://127.0.0.1:4433 ~/.config/ikigai/gonk/quic/peers/plasma"
gonk.mount = "prefer urn:dashboard:=~/.ikigai/dashboard.sock"
gonk.mount = "prefer urn:x-proj:classify:=quic://build.local:4433 ~/.config/ikigai/gonk/quic/peers/build"
```

These are repeated settings in ikigai's configuration format, as with browse roots. `prefer`
means that an absent peer costs that prefix alone: there is no dial at startup, and a failed
dial backs off from 1 second to 30 seconds. That is separate from a store query's
[budget refusal](../machines/doors.md#a-query-past-its-time-budget), which is not retried. A peer may
listen on a Unix socket or a `quic://` address. The certificate directory is the one the CLI's
`--cert-dir` reads. The example peers get the sector names `plasma`, `dashboard`, and `build`
by default. [A model of your own](../project/model.md#a-peer-on-another-machine) shows how to
override a sector and read its `PeerCall` lines.

Each peer has 20 seconds to describe itself, two thirds of the deadline gonk's callers give gonk. A caller
needs the peer's read token as well as `urn:cap:net:<the peer's host>` (`localhost` for a
socket) to read a mounted resource. At the HTTP door, use the mechanical route: for example,
`/dashboard/today` reads `urn:dashboard:today`. `/resolution/iri/` renders pages rather than
reading the peer's bytes. A [face](../faces/own.md) can read the mechanical route under its
viewer's session, provided that viewer holds both scopes; see
[Mounted spaces through HTTP](../machines/doors.md#mounted-spaces-through-http).

Only the exact `urn:llm:` mount spends the model-call window,
`gonk.mount.calls_per_hour`, and binds explain, review and `urn:nl:sparql`. A dashboard or
classifier mount does neither.

A prefix must have a scheme and at least one segment, ending in `:`: `urn:dashboard:` is
valid; `urn:dashboard` and `urn:` are refused. One peer may own each prefix. Nested mounts
such as `urn:dash:` and `urn:dash:panel:` are composed longest first.

A prefix must also leave gonk's own names with gonk. Startup refuses a prefix that contains,
or sits under, any of these families, naming the family it would replace:

- `urn:iki:ledger:` (the ledger), `urn:iki:store:` (the store) and `urn:iki:gonk:`
  (the pages and gonk's own families).
- `urn:repo:`, `urn:iki:browse:` and `urn:git:` (browse).
- `urn:iki:finding:`, `urn:iki:annotation:` and `urn:space:` (the review queue), and
  `urn:iki:space:` (the views).
- `urn:sparql:`, `urn:script:`, `urn:plan:`, `urn:nl:`, `urn:kernel:`, `urn:toolbox:`
  and `urn:compress:`.
- `urn:layer:`, `urn:layers:` and `urn:collab:` (the task layers, mounted by `gonk.layer`).

You can check a non-model mount without starting a peer. This second gonk uses port 1071
and a separate configuration and data home; the missing socket leaves the mount's names
unavailable, while the ledger still starts. Its `llm` line says that no model is mounted:

<!-- transcript: run -->
```console
$ mkdir -p dashboard-config
$ printf 'gonk.mount = "prefer urn:dashboard:=%s/dashboard.sock"\n' "$PWD" > dashboard-config/config.toml
```

<!-- transcript: serve -->
```console
$ ikigai-gonk --config-home "$PWD/dashboard-config" --data-home "$PWD/dashboard-data" --port 1071 --no-quic --no-backup
ikigai-gonk 0.1.3 — holding the store at …/dashboard-data/store
…
  llm     not mounted — no gonk.mount for urn:llm:; urn:llm:* resolves nowhere, so explain, review and the PR-derived layers are not bound; also mounted: urn:dashboard:* at …/dashboard.sock (sector urn:iki:gonk:sector:name:dashboard; prefer)
…
```

Try an overlapping prefix in a separate configuration. No peer needs to be running: gonk
refuses the line before dialing it.

<!-- transcript: file overlap/config.toml -->
```toml
gonk.mount = "prefer urn:iki:=/tmp/peer.sock"
```

<!-- transcript: run -->
```console
$ ikigai-gonk --config-home "$PWD/overlap" --data-home "$PWD/overlap-data" --port 1072 --no-quic --no-backup
ikigai-gonk: gonk.mount `prefer urn:iki:=/tmp/peer.sock`: `urn:iki:` overlaps `urn:iki:ledger:`, which gonk serves itself — the ledger. A mount is composed in front of gonk's own spaces, so it would hand those names to the peer; mount the peer under a prefix of its own
  (config read from …/overlap/config.toml)
```

## A real model

<!-- transcript: manual — it needs a running model, which this book's checks do not have (no network, no GPU) -->
```console
$ ikigai-gonk --mount "prefer urn:llm:=quic://models.local:4433 /path/to/model-client-certs"
```

A peer that serves `ikigai-llm` (an `ikigai serve` with the module bound, in front of Ollama or
another backend) is mounted the same way; everything above then behaves as it did with the stub,
except that the first explain of each version takes seconds instead of microseconds and the tag
names a real model. The archive is why that is affordable: the model is paid once per version of
each file, however many people read it.

<a id="what-you-built"></a>

## What you have now

In resource terms: the **atoms** are the files and browse's store (the archive); the **model** is
an input nothing here can derive, bound at two names; `explain` is a **composition** of a file and
a model, written into the archive; `explain-status` and `explain-versions` are **views** of the
archive that never call the model. The one piece of code written to answer a request is the stub
model, and in gonk even that is not code but a mount.
