# Introduction

This book builds user interfaces the ikigai way: **a view is a resource**. A page is not a
program that fetches data and assembles markup. It is a name the kernel resolves, composed from
other names, cached like any other answer and recomputed when what it was made from changes.
The same model is delivered to a browser as HTML, and later to a native window, a page running
its own kernel, or a terminal, without a second renderer written against a second idea of the
data.

The book teaches by building one small, real app: a **kernel inspector**. It shows a running
kernel to the person running it: what its cache holds, which threads have been cut, how
its spaces are arranged, what its endpoints say about themselves, and its scheduler. If you have
read The ikigai Book you have met every one of those as text. `source urn:kernel:cache` printed
the cache in [Twenty minutes with the CLI](../front-door/cli.html), and the threads and their
cuts were the subject of [Dependencies and golden threads](../getting-started/golden-threads.html).
Here they become pages that update while you watch.

This is the third book in [the library](../library/index.html), which lists every book with who
it is for and where to start.

## The model is the application

**This book's thesis is that the model is the application, and every interface is a face of
it.** An HTML page, a native window, a terminal, a 3D scene, speech and an agent's list of tools
are each a projection of one model. None of them is where the application lives.

Software built only for people pushes agents to work like a humanoid robot: read the pixels,
find the button, click it. That suits a program whose only interface is a screen, and it is
the best an agent can do there. For software we build ourselves, the model comes first. An
agent reads the same model a page is rendered from, and never has to guess at a screen.

Four rules follow from that. They are the position the chapters build toward, and each
chapter says which parts ikigai-ui ships today:

- **One projection per capability.** A person and an agent who hold the same grant see the same
  model. The agent's actions are the kernel's action manifold, `urn:kernel:actions`, under that
  grant.
- **No grant, no element.** What a caller cannot read is not in the model. What a caller can
  read but not write should be shown read-only. That half is planned: in ikigai-ui 0.7.0 a
  write control still appears for a caller who cannot write, and the resource refuses the
  write.
- **Hiding is presentation; refusal is at the resource.** A face may leave a control out, but
  only the resource itself refuses an action, whichever face asked.
- **Composition produces data.** A composed screen is a tree of nodes, never code that runs in
  the renderer.

[One model, many faces](model/faces.md) puts an agent and a page side by side under one grant.
[Security defaults](model/security.md) shows what ikigai-ui withholds, confines and never reads
back.

## What you need

- The ikigai Book's Getting started chapters, beginning with [Resolution](../getting-started/resolution.html),
  or the same ideas from somewhere else: resources, spaces, capabilities and dependencies.
  This book uses them and does not teach them again.
- A browser, for the runnable cells in Part I. They talk to a kernel compiled to WebAssembly
  that holds the whole inspector, the same crates the rest of the book builds.
- Rust, for the listings and for serving the inspector yourself in Part II. The runnable Rust
  listings are compiled and run by `mdbook test` as part of the repository's book checks.
  Listings marked `ignore` show code for discussion and are not run by that check.

## How the book is laid out

**Part I, the model**, is about views as resources, whatever delivers them: a page composed
from parts, a graph turned into a page by XSLT, the same kind of view over a JSON document and a
CSV table, and data that changes while it is shown. The inspector's own views use RDF and XSLT
because the kernel publishes its introspection as graphs; a view composes whatever form its data
already has, and the JSON and CSV chapters show one that never meets RDF. The model does not know
whether it will end up in a browser.

**Part II, delivery targets**, takes the same model to a place a person sees it. Server-rendered
HTML with htmx and a push stream is written; the others (GPUI, WebAssembly in the browser,
WebTransport and the terminal) are reserved, each with a page saying what it will cover and
what it waits on. A new target is a new thin crate and a new chapter, not a rewrite.

**Part III, components**, defines a component once, as data, and reads it in two targets.

Some chapters are not written yet. Their pages say so and say what they will cover; What's new
lists a chapter when it is written.

## The code

The inspector is two crates in this book's repository, split the way every target will be:

- `crates/inspector` is the **model and its artifacts**: the stylesheets, the templates, the
  route-to-view names, and the atoms that hold the note and the example data. It is the same
  crate in every target.
- `crates/inspector-htmx` is a **thin renderer**: a host that serves the inspector over HTTP,
  through the same door library the cli uses.

The book's own in-page kernel, `crates/ui-book-wasm`, is a third, even thinner face: the
inspector's kernel with the cli's engine in front of it, so a cell's line means exactly what it
means at `ikigai`.

The rules every page follows (how a view is made, how its URL is spelled, what the door allows,
what accessible means and how it is checked) were decided before any code was written. Each
chapter names the ones it uses, and what they rule out.

Start with [A page is a composed resource](model/composed.md): read a template, fill it with a
note, then write the note and see the cached view recompute.
