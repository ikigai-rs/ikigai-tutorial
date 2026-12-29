# The repositories

One repository per module, all under <https://github.com/ikigai-rs>. This map is derived
from the organization's repository list (`gh repo list ikigai-rs`) on 2026-09-26, grouped
the way the maintainers group them; a few private repositories (the site, the release
tooling, a secrets module and a set of Lisp programs) are omitted. The two under "Teaching" were
added on 2026-11-27, when they were first released. If a name here does not
resolve on GitHub, the list moved before this page did — the organization is the truth.

## The kernel and the host

- [`ikigai-core`](https://github.com/ikigai-rs/ikigai-core) — the kernel workspace:
  `ikigai-core` (kernel, `Description`/`ArgSpec`, capabilities, dependencies and golden threads, clocks),
  `ikigai-vocab` (the vocabulary and the Turtle renderer). Those two are the whole
  workspace — every module crate that once lived here has moved to its own repository.
  Everything else depends on it.
- [`ikigai-cli`](https://github.com/ikigai-rs/ikigai-cli) — the main host and a
  workspace of its own: the `ikigai` binary, the embedded host, the engine (the REPL
  grammar), resolve/wire/scheduler, the IPC and QUIC transports, the MCP projection, and
  the inbound-HTTP transport library.
- [`ikigai-module`](https://github.com/ikigai-rs/ikigai-module) — the loadable-module
  format: `ModuleSpace`, the transports, host-callback resolution.
  [What a module is](modules/index.md) introduces it.

## Compute and data

- [`ikigai-fn`](https://github.com/ikigai-rs/ikigai-fn) — the function library this book
  chains onto, and the smallest complete module crate: read it first if you are writing
  one.
- [`ikigai-fs`](https://github.com/ikigai-rs/ikigai-fs) — the file workspace,
  `urn:file:*`, natively and on a browser's storage.
- [`ikigai-http`](https://github.com/ikigai-rs/ikigai-http) — the outbound HTTP client
  as resources.
- [`ikigai-text`](https://github.com/ikigai-rs/ikigai-text) — Unix-like text endpoints,
  `urn:text:*`, pure pipeline citizens.
- [`ikigai-linkeddata`](https://github.com/ikigai-rs/ikigai-linkeddata) — `ikigai-rdf`
  (transreption between RDF syntaxes), `ikigai-sparql` (the graph face), `ikigai-sniff`.
- [`ikigai-store`](https://github.com/ikigai-rs/ikigai-store) — the persistent RDF
  store: a dataset opened from a path that survives a restart, owned by one process so
  that reads can be cached. `ikigai-sparql` above queries a graph it is handed; this is
  where the bytes live.
- [`ikigai-jsonld`](https://github.com/ikigai-rs/ikigai-jsonld) — JSON-LD
  expand/compact/flatten, lazy-loadable as wasm.
- [`ikigai-compress`](https://github.com/ikigai-rs/ikigai-compress) — gzip and zlib as
  resources, `urn:compress:*` and `urn:decompress:*`, registered as transreptors too.
  <!-- urn-gate: illustration urn:compress: — the family that repository binds; the CLI
       on this machine does not link it, so nothing here can vouch for a name under it. -->
  <!-- urn-gate: illustration urn:decompress: — likewise. -->
- [`ikigai-markdown`](https://github.com/ikigai-rs/ikigai-markdown) — Markdown as a
  graph: one structural lift, every dialect a mapping resource.
- [`ikigai-ledger`](https://github.com/ikigai-rs/ikigai-ledger) — the work ledger:
  items, comments, labels and links as resources, and `next` as a resource with a
  swappable ranking policy.
- [`ikigai-xslt`](https://github.com/ikigai-rs/ikigai-xslt) and
  [`ikigai-xslt-module`](https://github.com/ikigai-rs/ikigai-xslt-module) — XSLT as a
  resource, linked or loadable.
- [`ikigai-shacl`](https://github.com/ikigai-rs/ikigai-shacl) — SHACL validation,
  native and in the browser. [Checking a resource](building/checking.md) mounts it.
- [`ikigai-toolbox`](https://github.com/ikigai-rs/ikigai-toolbox) — the RDF Toolbox
  (turtle-lsp in the browser) served as resources: a page that checks any resource's Turtle
  face, and its shapes, as the viewer. [Checking a resource](building/checking.md) reads through
  it.
- [`ikigai-sexpr`](https://github.com/ikigai-rs/ikigai-sexpr) — s-expressions to SPARQL
  and Turtle, no Lisp engine.
- [`ikigai-lisp`](https://github.com/ikigai-rs/ikigai-lisp) — the Lisp engine
  (`urn:lisp:eval`), whose builtins are the five verbs.
- [`ikigai-script`](https://github.com/ikigai-rs/ikigai-script) — scripts as resources in any
  host: `urn:script:{name}` with content-addressed versions, run as a read or for its effects,
  under the least of what it declares, what its publisher held and the host's ceiling.
  [Scripts are resources](code/scripts.md) mounts it.
- [`ikigai-nl`](https://github.com/ikigai-rs/ikigai-nl) — natural language to a DRAFT script,
  with the model as a drafter and never an actor. [A sentence becomes a
  draft](code/sentence.md) mounts it.

## Personal and platform

- [`ikigai-personal`](https://github.com/ikigai-rs/ikigai-personal) — calendar and
  contacts (macOS EventKit).
- [`ikigai-org`](https://github.com/ikigai-rs/ikigai-org) — the org-mode agenda as the
  same event graph.
- [`ikigai-meeting`](https://github.com/ikigai-rs/ikigai-meeting) — meeting scheduling
  over provider backends.
- [`ikigai-llm`](https://github.com/ikigai-rs/ikigai-llm) — `urn:llm:ask`, one facade
  over pluggable inference backends.

## Polyglot faces

- [`ikigai-python`](https://github.com/ikigai-rs/ikigai-python) — a pure-stdlib Python
  client and servable peer for the wire protocol.
- [`ikigai-ts`](https://github.com/ikigai-rs/ikigai-ts) — the same in
  TypeScript (`@ikigai/ts`), with a runtime adapter for Deno, Node and Bun.

## Trust and governance

- [`ikigai-sign`](https://github.com/ikigai-rs/ikigai-sign) — signatures as RDF graphs.
  `urn:sign:sign` signs bytes (it needs `urn:cap:sign`), and `urn:sign:verify` checks them
  (open). Since 0.7.2 the check can answer a JSON verdict a program reads (`format=json`) and
  can always do the signature math (`mode=complete`). `urn:sign:raw` answers a bare 64-byte
  signature behind its own capability, `urn:cap:sign:raw`, and `urn:sign:jwk` gives a public
  key as a JWK. [Signing a resource](beyond/signing.md) runs it.
- [`ikigai-encrypt`](https://github.com/ikigai-rs/ikigai-encrypt) — encryption.
- [`ikigai-throttle`](https://github.com/ikigai-rs/ikigai-throttle) — rate limit, retry,
  circuit breaker, failover and timeout as space overlays; `Failover` is what a
  prefer-mount is made of.
- [`ikigai-a11y`](https://github.com/ikigai-rs/ikigai-a11y) — layered accessibility
  configuration and the WCAG contrast floor this book's gate measures with.
- [`ikigai-log`](https://github.com/ikigai-rs/ikigai-log) — the log's line grammar and
  its provenance vocabulary.

## Developer tooling and faces

- [`ikigai-repo`](https://github.com/ikigai-rs/ikigai-repo) — git, gh and cargo as
  capability-gated resources.
- [`ikigai-browse`](https://github.com/ikigai-rs/ikigai-browse) — repository browsing
  as resources, with text, HTML and Turtle faces.
- [`ikigai-gonk`](https://github.com/ikigai-rs/ikigai-gonk) — the work-ledger and
  repository-browser host: the ledger (items, comments, links and a next-item ranking), the
  browse family over every repository it is given and SPARQL over its store, through a
  socket, HTTP and QUIC. [The gonk Book](gonk/index.html) teaches it.
- [`ikigai-dev-server`](https://github.com/ikigai-rs/ikigai-dev-server) — **retired.** The
  standalone IPC server that served the browse family before gonk did, whose `Cargo.toml`
  was its manifest; its repository stays readable for that history.
- [`ikigai-web`](https://github.com/ikigai-rs/ikigai-web) — the standalone HTTP and
  SPARQL face (published as `ikigai-web-server`).
- [`ikigai-runbook`](https://github.com/ikigai-rs/ikigai-runbook) — guided, runnable
  demos as resources.
- [`ikigai-conformance`](https://github.com/ikigai-rs/ikigai-conformance) — what "done"
  means for a module, as one test over a kernel: it walks every endpoint and reports
  every violation of the recipe this book teaches at once.
- [`ikigai-name`](https://github.com/ikigai-rs/ikigai-name) — persistent-identifier
  resolution, `urn:name:*`.
  <!-- urn-gate: illustration urn:name: — the family that repository binds; the CLI on
       this machine does not link it, so nothing here can vouch for a name under it. -->
- [`ikigai-emacs`](https://github.com/ikigai-rs/ikigai-emacs) — the editor as a client,
  its commands generated from the manifold.
- [`ikigai-web-demo`](https://github.com/ikigai-rs/ikigai-web-demo) — the kernel in the
  browser, a page assembled by resolution.
- [`ikigai-tutorial`](https://github.com/ikigai-rs/ikigai-tutorial) — this book, the other
  books in [the library](library/index.html), and the crates they teach.

## Teaching

- [`ikigai-learn`](https://github.com/ikigai-rs/ikigai-learn) — self-paced courses as
  resources: units, exercises, review and progress, with a learner's record shared only through
  a release grant they issue and can revoke. [The ikigai-learn Book](learn/index.html) teaches
  it.
- [`ikigai-credential`](https://github.com/ikigai-rs/ikigai-credential) — W3C Verifiable
  Credentials 2.0 in the Open Badges 3.0 profile, issued and verified as resources, with
  `eddsa-rdfc-2022` proofs.

The decks those courses use come from [Lectern](https://github.com/bsletten/lectern-slides), a
Markdown slide tool outside the organization.

## The semantic CMS

- [`ikigai-cms`](https://github.com/ikigai-rs/ikigai-cms) — personal content as one RDF
  graph.
- [`ikigai-cms-web`](https://github.com/ikigai-rs/ikigai-cms-web) — the reading room
  over it.
