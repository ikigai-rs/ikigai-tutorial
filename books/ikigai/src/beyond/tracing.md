# Tracing a resolution

[Twenty minutes with the CLI](../front-door/cli.md) introduced the `trace` command.
In [What resolution buys you](../getting-started/payoff.md), you used `issue_traced` to
draw a tree with one child. You have also seen requests cross a socket in
[A kernel behind a socket](socket.md) and mounts fall back in
[Preferential resolution](preference.md). A trace shows which route a request took,
which capability it used, and where it stopped. It can also record a refusal before an
endpoint runs.

## An event per invocation

While a tracer is installed, the kernel hands it one `TraceEvent` per invocation of the
resolution being traced. The fields are the questions you would ask afterwards:

| field | what it answers |
|---|---|
| `target` | which name — the *canonical* one, after any rewrite |
| `span`, `parent` | where in the tree; `(span, parent)` pairs rebuild it |
| `cache_hit` | served, or computed |
| `started`, `ended` | when, if the kernel has a clock; `None` if it does not |
| `thread` | which worker ran it |
| `capability` | the authority it ran under — `None` for root, the scopes otherwise |
| `notes` | facts attached to this hop: by the endpoint, or by the kernel |

Nothing is recorded when no tracer is installed; an untraced resolution pays one atomic
load. The events are plain, serializable data, which is why they can cross a wire.

## Two ways to install one, and they are exclusive

`Kernel::set_tracer` installs a tracer on the kernel. Every resolution after it records
there until `clear_tracer` — one collector for that kernel, which is what the
REPL's `trace` does around exactly one call. `Kernel::issue_traced(request, cap, tracer)`
records **this resolution** into `tracer` and nothing else, with its own span numbering
starting at 0.

The two are exclusive, not additive. A resolution routed through `issue_traced` does
not land in the global collector, and a host that sets one *and* traces some calls
per-request will not see those calls globally. That is deliberate: the alternative is a
double write, and the per-call form exists for a server tracing one connection's call
while other tenants' resolutions run beside it — with a single global slot their events
would interleave into whichever collector was installed last. The wire servers use the
per-call form for that reason. It is a contract you would otherwise discover by reading
the kernel, which is not where a host author looks, so it is written here.

## What a denial looks like

The kernel enforces a declared `requires` before dispatch, so a refused endpoint is never
entered — and nothing inside it can report the refusal. The kernel records it instead:
an event whose `notes` carry `("denied", <the scope the caller lacked>)`, with
`started` and `ended` both `None` and `cache_hit` false, because nothing ran. `counter`
from [Multi-verb endpoints](../building/multi-verb.md) declares a write scope on its
`Sink`; here a narrow caller tries to write, through `issue_traced`:

```rust
# extern crate building_endpoints;
# extern crate ikigai_core;
# extern crate futures;
use std::sync::{Arc, Mutex};
use futures::executor::block_on;
use ikigai_core::{
    ArgRef, Capability, Error, Iri, Request, TraceEvent, Tracer, Verb, DENIED_NOTE,
};

#[derive(Default)]
struct Recorder(Mutex<Vec<TraceEvent>>);
impl Tracer for Recorder {
    fn record(&self, event: TraceEvent) {
        self.0.lock().unwrap().push(event);
    }
}

let kernel = building_endpoints::kernel_in(None);
let reader = Capability::root().attenuate(["urn:cap:kernel:inspect"]);
let write = Request::new(Verb::Sink, Iri::parse("urn:iki:tutorial:counter").unwrap())
    .with_arg("content", ArgRef::Inline(b"3".to_vec()));

let recorder = Arc::new(Recorder::default());
let err = block_on(kernel.issue_traced(write, &reader, recorder.clone())).unwrap_err();
assert!(matches!(err, Error::Denied(_)));

// One event, for something that never ran.
let events = recorder.0.lock().unwrap();
assert_eq!(events.len(), 1);
let denial = &events[0];
assert_eq!(denial.target, "urn:iki:tutorial:counter");
assert!(denial.started.is_none() && denial.ended.is_none() && !denial.cache_hit);
assert_eq!(denial.capability.as_deref(), Some(&["urn:cap:kernel:inspect".to_string()][..]));
assert!(denial
    .notes
    .iter()
    .any(|(key, scope)| key == DENIED_NOTE && scope == "urn:cap:tutorial:counter:write"));
```

Why record it at all? Because a refused authority is a security fact, and the one action
that could log it is the one that was refused. A log built on this seam sees every
denial; without it a denial reaches no observer inside the kernel.

In the REPL the same refusal draws as a tree. Since `ikigai-cli` 0.1.46 `trace` renders the
nodes it collected even when the resolution failed (core 0.1.92 made a failed invocation a trace
node, and the kernel's refusal was already an event), then prints where it stopped:

```text
ikigai> cap urn:cap:kernel:inspect
narrowed — capability: urn:cap:kernel:inspect
ikigai> trace urn:file:notes.txt
trace  urn:file:notes.txt
  client      ikigai repl  ·  capability: urn:cap:kernel:inspect
  transport   embedded · in-process · trace includes only this request's chain

urn:file:notes.txt   file · denied · main · — · cap ✗ · denied=urn:cap:fs:read:*
urn:file:notes.txt   cap ✗ denied: denied: capability does not grant `urn:cap:fs:read:*` (declared by `urn:file:notes.txt`; any grant under `urn:cap:fs:read:` satisfies it)
```

The first line is a denial *event*, the kind the listing above records, drawn: the endpoint that would have
answered (`file`), the outcome (`denied`), no duration (`—`, it never ran), the authority mark,
and the scope the kernel found missing as the event's note. The last line is the error, and its
`cap ✗` is the authority dimension made visible: the message names the scope lacked and the
resource that declared it.

The node's mark says what happened to the session's authority at that hop. Under a narrowed
session, `cap ✓` is a hop that ran under that capability unchanged; `cap ↓` followed by scopes
is a hop that ran under less (an attenuation, or a mount's clamp), and names what it held; and
`cap ✗` is a hop the kernel refused, as here, so the mark and the outcome agree. A refused hop
that had been attenuated first keeps its scopes (`cap ↓ … ✗`), because which authority was
refused is the diagnosis. A root session draws no mark at all. Before `ikigai-cli` 0.1.48 a
refused hop under an unchanged capability was drawn `cap ✓`, which read as "authorized", the
one thing that node was not; and before 0.1.46 the REPL printed the last line
alone, and the event existed in the kernel undrawn.

## Before it runs: the dry run

A trace is an autopsy: it tells you what happened to a request you already sent, and for a
write that means the write has happened (or has been refused) by the time you read it.
`urn:kernel:explain` asks the same question **without invoking the target endpoint**. Give it a
`target` and a `verb`, and it walks the chain a real request would walk, asking each space
whether it would answer, and stops short of invoking the endpoint: no endpoint runs, no
cache entry is touched, no alias counter moves. What comes back is the route and the
verdict: which space answered, which endpoint at which door, the scopes its declaration
requires for that verb, and which of them the capability lacks.

Here is the denial above, asked about first, by the same narrow reader:

<!-- urn-gate: unbound urn:iki:tutorial:countr — a deliberately misspelled name, to show
     how explain reports a miss. -->

```rust
# extern crate building_endpoints;
# extern crate ikigai_core;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{ArgRef, Capability, Iri, Request, Verb};

let kernel = building_endpoints::kernel_in(None);
let reader = Capability::root().attenuate(["urn:cap:kernel:inspect"]);
let explain = |args: &[(&str, &str)], cap: &Capability| {
    let mut ask = Request::new(Verb::Source, Iri::parse("urn:kernel:explain").unwrap());
    for (name, value) in args {
        ask = ask.with_arg(*name, ArgRef::Inline(value.as_bytes().to_vec()));
    }
    String::from_utf8(block_on(kernel.issue(ask, cap)).unwrap().bytes).unwrap()
};

let would = explain(&[("target", "urn:iki:tutorial:counter"), ("verb", "sink")], &reader);
assert_eq!(
    would,
    "\
explain sink urn:iki:tutorial:counter
  capability  urn:cap:kernel:inspect
  chain       root
  spaces, in the order they are consulted:
    1. root  fallback        answered
  endpoint    counter (urn:ikigai:endpoint:counter)
  door        urn:iki:tutorial:counter (exact)
  bindings    (none)
  requires    urn:cap:tutorial:counter:write
  denied      yes: the capability lacks urn:cap:tutorial:counter:write — a real request is refused before the endpoint is entered
  cacheable   never: a sink is never stored
"
);

// An operator holding more can ask on someone else's behalf: `scopes=` answers for a
// capability ATTENUATED from the asker's, so root sees what the reader would see…
let for_reader = explain(
    &[("target", "urn:iki:tutorial:counter"), ("verb", "sink"), ("scopes", "urn:cap:kernel:inspect")],
    &Capability::root(),
);
assert!(for_reader.contains("  capability  attenuated to urn:cap:kernel:inspect\n"));
assert!(for_reader.contains("  denied      yes: the capability lacks urn:cap:tutorial:counter:write"));

// …and never more: a reader cannot ask what root would be allowed to do.
let mut wider = Request::new(Verb::Source, Iri::parse("urn:kernel:explain").unwrap());
for (name, value) in [("target", "urn:iki:tutorial:counter"), ("scopes", "urn:cap:tutorial:counter:write")] {
    wider = wider.with_arg(name, ArgRef::Inline(value.as_bytes().to_vec()));
}
assert!(block_on(kernel.issue(wider, &reader)).is_err());

// A name nothing answers says so, member by member.
let typo = explain(&[("target", "urn:iki:tutorial:countr")], &Capability::root());
assert!(typo.contains("    1. root  fallback        declined\n"));
assert!(typo.ends_with("  verdict     unresolved: nothing in the chain answers this name\n"));
```

Read the answer as three questions. *Where would it go?* The root space answers, with
`counter` at its exact door, and no grammar bindings. *Would it be let in?* No: the Sink's
declaration requires the write scope and the reader lacks it. *Would the answer be kept?*
A Sink never is; for a read, the line says the endpoint decides per answer, and points at
`urn:kernel:cached` and `urn:kernel:uncached`, which say after the fact.

Three things to know about it, so it is not mistaken for more than it is:

- **It reports what each space did, not why it declined.** A space that reports no
  structure of its own is marked *opaque*: explain can say it was consulted, not what
  happened inside it.
- **It needs `urn:cap:kernel:inspect`**, like every other look inside the kernel, and it
  is cacheable under `urn:kernel:bindings`, per capability and chain, so rebinding
  anything recomputes it.
- **The name of the narrowing argument is `scopes=`, not `as=`.** `as=` stays what it is
  everywhere else, the face: `as=text/turtle` gives the same answer as a graph.

From the REPL (`ikigai-cli` 0.1.43 and later), the same question is a command,
`explain <iri> [verb]`, a thin view over this resource that works the same in process and
over `--connect`. Ask it about the old spelling from the alias section below, and it shows
the rewrite before any space is consulted:

```text
ikigai> explain urn:fn:toUpper
explain source urn:fn:toUpper
  capability  root
  chain       root
  rewrite     prefix urn:fn: -> urn:iki:fn:   (urn:fn:toUpper => urn:iki:fn:toUpper)
  resolves as urn:iki:fn:toUpper
  spaces, in the order they are consulted:
    1. root  alias           answered — encloses 2 opaque spaces: past them, the chain cannot be inspected
  endpoint    toUpper (urn:ikigai:endpoint:toUpper)
…
  cached now  no   (urn:kernel:cached, live)
```

The `opaque` line is the first limit above, in a real host: the CLI's root is an alias
table over spaces that report no structure, so explain can say the root answered and which
endpoint, and not what the spaces inside it did. The REPL adds the last line itself, from
`urn:kernel:cached`: explain reports the route, and whether an answer is in the cache right
now is a separate, live question.

## What an alias hop looks like

A request whose target arrived through a logical rewrite — [Scope and
alias](../getting-started/scope-and-alias.md) — carries `("alias", "logical -> canonical")`
on **every** event of that resolution: the computed one, the cache hit, the denial, and
the miss. `target` is the canonical name, because that is the name the kernel resolved,
keyed and gated; the alias is disclosed as provenance rather than by editing anything.
The CLI's own table rewrites `urn:fn:` to `urn:iki:fn:`, so an old spelling traces like
this:

```text
ikigai> trace urn:fn:toUpper in="a b"
trace  urn:fn:toUpper
  client      ikigai repl  ·  capability: root (full authority)
  transport   embedded · in-process · trace includes only this request's chain

urn:iki:fn:toUpper   toUpper · computed · main · 0ms · alias=urn:fn:toUpper -> urn:iki:fn:toUpper   → 3b  A B
```

Two more channels carry the same fact with no tracer installed, because a rewrite the
operator cannot see is the bad afternoon this was built to prevent: `source
urn:kernel:aliases` lists the rules with per-rule counters, and a denial on a rewritten
target names the hop in its message. A rewrite that lands on nothing is traced too,
under `("alias-unresolved", <the backing name>)` — an ordinary miss records no event,
but this one is the case where the caller asked for a name that *looks* bound.

## What a confined miss looks like

Inside a severed chain a name outside it is `Unresolved`, and that is indistinguishable
from "no such resource" by design — the whole point of `Confine` is that there is no
decision to read back. The trace is the one place the fact "this name *is* bound, just
not in here" can show. Every event of a resolution in a non-empty chain carries
`("scope", <the chain>)`, innermost first, ending in `root` or `severed`; a miss inside
one adds `("scope-unresolved", <the name>)`:

```rust
# extern crate hello_camel;
# extern crate ikigai_core;
# extern crate futures;
use std::sync::{Arc, Mutex};
use futures::executor::block_on;
use ikigai_core::{
    AsyncFnEndpoint, Capability, Confine, EndpointSpace, Error, Exact, FnEndpoint, Iri,
    Kernel, ReprType, Representation, Request, TraceEvent, Tracer, Verb, DENIED_NOTE,
    SCOPE_MISS_NOTE, SCOPE_NOTE,
};

#[derive(Default)]
struct Recorder(Mutex<Vec<TraceEvent>>);
impl Tracer for Recorder {
    fn record(&self, event: TraceEvent) {
        self.0.lock().unwrap().push(event);
    }
}

// The confined endpoint from "Scope and alias": it may see the document, not `title`.
let excerpt = AsyncFnEndpoint::new("excerpt", |inv| {
    Box::pin(async move { inv.source(&Iri::parse(hello_camel::TITLE).unwrap()).await })
});
let corridor = Arc::new(EndpointSpace::new().bind(
    Exact::new("urn:iki:tutorial:document"),
    FnEndpoint::new("document", |_| {
        Ok(Representation::new(ReprType::new("text/plain"), b"the document".to_vec()))
    }),
));
let kernel = Kernel::new(Arc::new(hello_camel::space().bind_arc(
    Exact::new("urn:iki:tutorial:excerpt"),
    Arc::new(Confine::new(
        Iri::parse("urn:iki:tutorial:ctx:document").unwrap(),
        corridor,
        Arc::new(excerpt),
    )),
)));

let recorder = Arc::new(Recorder::default());
let request = Request::new(Verb::Source, Iri::parse("urn:iki:tutorial:excerpt").unwrap());
let err = block_on(kernel.issue_traced(request, &Capability::root(), recorder.clone()))
    .unwrap_err();
assert!(matches!(err, Error::Unresolved(_)));

// The miss is traced: the chain it happened in, and the name that had no door there.
let events = recorder.0.lock().unwrap();
let miss = events
    .iter()
    .find(|e| e.notes.iter().any(|(key, _)| key == SCOPE_MISS_NOTE))
    .expect("the confined miss is recorded");
let note = |key: &str| miss.notes.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str());
assert_eq!(note(SCOPE_NOTE), Some("urn:iki:tutorial:ctx:document severed"));
assert_eq!(note(SCOPE_MISS_NOTE), Some(hello_camel::TITLE));
assert_eq!(note(DENIED_NOTE), None);
```

Read the last three lines as the three questions an operator asks: *where was it
standing* (a chain named for the document, root cut off), *what did it ask for* (the
title), and *was it refused* (no — it was nowhere to be found). A resolution in the empty
chain carries no scope note at all, so events from before the chain existed are
byte-identical to now.

## Across the wire

The events are data, and the wire carries them: a traced call to a served kernel comes
back with the spans that kernel recorded, and the connected `trace` renders them as-is.
The [Python track](../polyglot/python.md) reads the same events from the other side. A
*mount* inside a local resolution is stitched under the mount's own node, so the remote
execution shows where the local one handed off.

## What not to assume

- **Before `ikigai-cli` 0.1.46 the REPL drew a tree only on success**, and a denial or a
  miss was one line there; since then it draws what it collected ([above](#what-a-denial-looks-like)). Either
  way the event itself is in the kernel, and a Rust host or a log sees it.
- **The REPL has no scope**, so `("scope", …)` notes are visible only from a host that
  resolves in a chain — `issue_in` records them through the global tracer, `Confine`
  through either.
- **A successful `urn:kernel:*` operation records no event.** Reading the catalog is
  introspection, not throughput, and it returns before the trace path; only its
  *denial* is recorded. An observer therefore sees refusals from that namespace and never
  successes, which is the fact worth keeping.
- **Installing a tracer to see denials means building an event for every resolution.**
  There is no denial-only reporter yet; a host that wants only refusals filters in its own
  `record`. Stated so the cost is not a surprise.

Next, [The machine client](agent.md) builds its tools by reading the manifold, the
same source of resource names and contracts that supplies the Emacs aliases.
