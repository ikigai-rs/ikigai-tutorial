# Where to go next

The reference pages include a [glossary](glossary.md) of the terms introduced in
[Resolution](getting-started/resolution.md) and later chapters, a [map of the
repositories](repositories.md) in the organization, and [how to contribute a
module](contribute.md) of your own. The repository list below is the handful this book
leaned on.

## The gonk Book

gonk is the work-ledger and repository-browser host built from the pieces this book teaches:
a durable store, the work ledger, the repository browser and ikigai's own transports, composed
into one server. Its book walks through each way to use it on its own, starting with a ledger
of your own that runs in the page: [The gonk Book](gonk/index.html).

## Building ikigai UIs

A view is a resource too. The third book builds a kernel inspector, the cache, the golden
threads and the arrangement this book printed as text, turned into pages that follow the
kernel's cuts while you watch: [Building ikigai UIs](ui/index.html).

## The ikigai Architecture

How the pieces fit: one ledger item carried through the capability spine, the door, the overlay
chain, the economics of dependencies and caching, and the audit axis, with the patterns that
confine shown to be the patterns that serve. [A space that changes while it
runs](applied/live-space.md) gave you a host whose routing changes while it runs; that dynamic
space is the basis of the overlay chain: [The ikigai Architecture](architecture/index.html).

## Running ikigai

The operator's book: the `ikigai` binary, its flags and subcommands, and what it takes to serve
and run kernels for real, with every command run against a pinned release whenever the books are
built: [Running ikigai](operations/index.html).

## The ikigai-learn Book

Teaching with ikigai's open source pieces: courses as resources, where a course is a list of
names and progress is a question the kernel answers, a course release pinned to a git tag, Lectern
decks as units, and Open Badges 3.0 credentials, with what is built today and what is planned said
plainly: [The ikigai-learn Book](learn/index.html).

[The library](library/index.html) lists the books, with who each is for, what to read first
and where to start.

## The repositories

- [`ikigai-core`](https://github.com/ikigai-rs/ikigai-core) — the kernel,
  `Description`/`ArgSpec`, capabilities, dependencies and golden threads
- [`ikigai-fn`](https://github.com/ikigai-rs/ikigai-fn) — the smallest complete example of
  a space, and the one this book chains onto
- [`ikigai-cli`](https://github.com/ikigai-rs/ikigai-cli) — a real host: transports, the
  engine grammar, MCP projection
- [`ikigai-xslt`](https://github.com/ikigai-rs/ikigai-xslt) — one crate showing both the
  linked and the loadable shape side by side
- [`ikigai-gonk`](https://github.com/ikigai-rs/ikigai-gonk) — the linkage-gated server in
  [A kernel behind a socket](beyond/socket.md), whose `Cargo.toml` is its manifest
  (it took over from the retired `ikigai-dev-server`)
- [`ikigai-emacs`](https://github.com/ikigai-rs/ikigai-emacs) — the client whose command
  surface is generated from the manifold
- [`ikigai-llm`](https://github.com/ikigai-rs/ikigai-llm) — one front grammar over
  pluggable backends, each still addressable on its own

## A closing note on style

You will notice the comments in this codebase are unusually long, and that they argue
rather than describe. That is deliberate: the code says what it does, so a comment that
repeats it earns nothing. What a comment is *for* is the constraint the code cannot state
— why this is not cached, why this lock is dropped before that call, what broke the last
time somebody did the obvious thing.

Where a comment states the *shape* of something that leaves the process, it wants a test
in the same edit — because a test is the only comment the compiler reads. That rule is why
every example in this book is compiled.
