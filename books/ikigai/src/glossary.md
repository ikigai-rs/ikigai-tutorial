# Glossary

The terms introduced in [Resolution](getting-started/resolution.md) and later chapters,
with links to the chapters where you use them.

**Resource.** Anything with a name — a URI, in this system a `urn:*`. A resource is not
an object and not a function: it is a name a kernel can resolve, and what you get back
depends on which verb you asked with. `urn:iki:tutorial:camel-case` is one; so is
`urn:kernel:catalog`. You define one in [Hello, resource](getting-started/hello-resource.md)
and give it a name in [Binding, and a host of your own](getting-started/binding.md).

**Verb.** One of five: `Source` (read), `Sink` (write), `Exists`, `Delete`, `Meta`
(describe yourself). The same five for every resource, so there is no method vocabulary
to learn — and `Meta` is the one that makes the system legible to a machine. An endpoint
answering more than one declares a contract per verb, in [Multi-verb
endpoints](building/multi-verb.md).

**Representation.** What a resolution returns: bytes plus a media type. Not a
language-specific value, because the answer may have crossed a process, a machine or a
language. Declaring the type is what lets a transreptor find a route from what you
produced to what somebody asked for. You return one in [Hello,
resource](getting-started/hello-resource.md) and ask for a different one in [What
resolution buys you](getting-started/payoff.md).

**Transreptor.** An endpoint that converts one representation into another, and — the
part that matters — *declares* which conversions it performs, so the kernel can select
it when a request asks for a type the resource does not produce itself. A resource does
not have a format; it has whatever the kernel can reach. You write one in
[Transreption](building/transreption.md).

**Dependency.** What the kernel records about an answer because resolving it examined a
name: the thread named after the request's own target (every cacheable `Source` and
`Exists` answer since core 0.1.73), the names its sub-requests read, the names a miss looked
for, a live space's own thread (cut when the space is swapped), and `urn:kernel:bindings` for
the faces derived from the binding set. No endpoint declares one. A write cuts its target's
own thread automatically: a dependency the kernel cuts when a write goes through that name.
That is why a composite that never named anything recomputes after a write to what it read,
which you watch in [What resolution buys you](getting-started/payoff.md).

**Golden thread.** A name the application or host chooses for state the kernel cannot see
by resolving it: a table, a key region, "all surnames beginning with R". It names a set of
possible facts, including ones that do not exist yet. An answer attaches to one by
*declaring* it (`.depends_on(..)`), and only an explicit request cuts it (`Kernel::cut`, the
REPL's `sink urn:kernel:cut`). You cut one by hand in [Dependencies and golden
threads](getting-started/golden-threads.md), and a host cuts one per configuration file,
including a file not written yet, in [Configuration](getting-started/configuration.md).

**Dependency set.** What a cached answer carries: its dependencies and its golden threads
together, with those of every answer it was composed from. A cut of any name in it makes the
answer stale, directly or through composition. Precise invalidation, not timeouts.
`urn:kernel:dependents` lists the live entries whose set holds a given name.

**Cut.** The one operation on both kinds: it moves the named thread's generation on, so
every entry whose dependency set holds that name is thrown away at its next lookup. The
kernel cuts a write's target itself; every other cut is an explicit request.

**Thread.** The mechanism the two kinds share, the `Thread` type in `ikigai-core`: a name
with a generation. Said alone, it means the mechanism, not either kind;
`urn:kernel:threads` lists every thread that has been cut. The same five terms, for the whole
ecosystem, are in `ikigai-core`'s
[glossary](https://github.com/ikigai-rs/ikigai-core/blob/main/docs/glossary.md).

**Capability.** The authority a resolution runs under, carried with the invocation and
narrowed — never widened — as it passes down a call chain. What an endpoint *declares*
it requires is what the kernel *enforces*, per verb, before the endpoint runs: declared
equals enforced, and either half without the other is a defect. You declare one on your
own endpoint in [Multi-verb endpoints](building/multi-verb.md), and watch one cross a
socket in Part III's [Exercises](beyond/exercises.md).

**Failure class.** A retry rule that says who may retry a failed request and when, as one
of seven words: `transient`, `retry-after`, `over-budget`, `denied`, `refused`, `permanent`,
`unknown`. Every error has exactly one (`Error::class()`); retry logic reads the class rather than the message. A
**retry budget** (`urn:cap:retry:<n>`) is how many re-issues a whole run may spend, and a **run
deadline** (`not_after`) is how long it has; both are taught in [Failure has a
class](beyond/failure.md).

**Scope.** The resolution chain a request is resolved in: corridors a host injected
ahead of the kernel's root, innermost first, and whether the root is on the end at all.
This differs from a *capability scope*, one `urn:cap:…` string in a capability, which is
what most chapters mean by "a scope". Every sub-request inherits the resolution chain.
Injecting a corridor (`Kernel::issue_in`) is the host's authority, since a corridor placed
ahead of the root can stand in for any door; cutting
the root off (`Confine`) is the one chain-changing move an endpoint gets, and inside a
severed chain a name outside it is unresolvable, never denied. The chain is part of the
cache key. [Scope and alias](getting-started/scope-and-alias.md).

**Alias.** A logical name that resolves to a different backing resource without the
caller knowing — a table of exact and prefix rules, installed on the kernel. The rewrite
is *reported*, so the two names are one resource: one cache entry, one thread,
the floor checked against the backing name, the catalog listing the backing name once,
cycles refused. Not the *alias mount* of Part III, which rewrites on the way out to
another kernel and reports nothing. [Scope and alias](getting-started/scope-and-alias.md).

**Principal.** *Who* asked — a fact a door establishes (a certificate, a passkey, a
socket's peer credential) and stamps on a write as provenance. Not the capability, which
is *what may happen*: an anonymous local caller has authority and no identity, a
signed-in caller with a narrow grant has identity and little authority. Since core 0.1.93
the door mints it into the request's capability as a scope, `urn:cap:principal:<iri>`,
which an endpoint reads with `principal()` and which widens nothing. [Who is
asking](beyond/identity.md).

**Catalog.** `urn:kernel:catalog`: every bound endpoint's description, as one RDF graph,
assembled from the descriptions rather than maintained beside them. Nobody writes it,
so it cannot be out of date. You read your own host's in [What resolution buys
you](getting-started/payoff.md) and query it in [The graph face](building/graph-face.md).

**Manifold.** `urn:kernel:actions`: the capability-scoped list of what the *current
caller* may invoke — the catalog, filtered by authority, per action. It narrows as the
capability narrows, and it is computed, not configured. [The machine
client](beyond/agent.md) is where a client reads it instead of being told.

**Tool list.** What an agent is handed as the things it may do. Here it is not written
down for the agent: it *is* the manifold under the agent's capability, projected — over
MCP, into an editor's generated commands, into a shell's completions. The description an
endpoint carries is the tool definition, which is why [Why an endpoint describes
itself](getting-started/self-description.md) calls it load-bearing.
