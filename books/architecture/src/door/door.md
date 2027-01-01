# One module, a boundary and a surface

In [The manifold, and the UI that falls out of it](../spine/manifold.md), you read the action list
under a narrowed capability. A **door** is where that kernel meets a browser. It is the component
that accepts a request from the outside,
turns a proof of identity into a principal, hands the resolution exactly that principal's authority
and no more, and serves the answer back as a page. The claim of this chapter is that a door is the
single clearest example of the whole book's thesis, because it is *at once* a security boundary and
a user-experience surface, and it is written **once** so that every page gets both.

## What a door is responsible for

```text
        request  ──▶  ┌───────────────────────────────────────────┐
                      │                  the door                 │
                      │                                           │
   proof (passkey,    │  1. authenticate → mint a principal       │
   certificate,       │  2. admit by Origin; mutations need       │
   token)             │     Origin + SameSite (never a bare GET)  │
                      │  3. resolve under exactly that authority  │
                      │  4. set security headers (CSP, …)         │
                      │  5. escape every value into the page      │
                      │                                           │
                      └───────────────────┬───────────────────────┘
                                          │
                       page  ◀────────────┘   (or a legible refusal,
                                               never a 200 success shell)
```

Read that list once as a security engineer and once as a front-end engineer. The security engineer
sees authentication, cross-site request forgery (CSRF) defense, a content-security policy (CSP),
and output encoding. The front-end
engineer sees sign-in, forms that submit safely, a page that renders, and errors that read well.
**They are the same five steps.** A door that did the security half without the UX half would serve
blank pages; one that did the UX half without the security half is the vulnerability. Writing the
door once is how a project stops re-deciding those five things, differently and wrongly, per page.

## The escaping module, written once

Step five — putting a value into a page — is where injection lives, and it is also where a broken
link lives, and those turn out to be the same problem solved by the same small module.

Consider two functions such a module provides: one that escapes text for HTML, and one that makes a
URL safe to use as a link. The first prevents a value containing markup from becoming markup — a
security property. The second makes a value that is *not* a valid, safe URL render as **plain
text** instead of as a broken or dangerous link (a `javascript:` URL, say) — a correctness and UX
property. One module, one set of rules, and — because the same rules are needed in Rust, in an
XSLT transform, in a page's own script — **one shared set of test vectors** that every language's
copy must pass. A bug fixed in the escaper is fixed everywhere; a divergence between two hand-rolled
escapers is exactly the class of bug this consolidation removes.

The discipline behind it is worth stating because it generalizes: **do not re-implement behavior a
standard already defines.** Escaping, percent-encoding, auth headers, digests — each wants one
implementation in its natural module, called everywhere, not a private copy per caller that drifts.

## The content type carries a trust decision

Picking which representation to send a client is content negotiation — a reach decision, the UX
face of transreption. The same `Content-Type` carries a security decision. HTML that the door
**authored** is served with the strict content-security policy, because the door knows what is in
it. HTML it **did not** author — a value a caller supplied, a document from a writable mount, a
representation from a peer — is served sandboxed, or as `text/plain`, never same-origin with scripts
it did not vet. The media type is simultaneously "what shall I show you" and "how much do I trust
this to run," and the door decides both at once.

## What a URL may and may not carry

A door makes the system's addressing real: a URL path *is* a resource IRI, so links are stable and
the browser's Back button works. That convenience comes with a companion rule that is pure security:
a URL encodes a resource's declared arguments and **nothing else** — no hidden UI state the resource
did not declare, and above all **no bearer token and no personal data in a query string**. URLs are
logged, shared, and cached; the addressing convention and the leak-prevention rule are the same rule
seen from two sides.

## One HTTP behavior, in every language

**A client that works against one ikigai door should work against any of them**, whether the host
is written in Rust, Python, TypeScript, .NET or Clojure. That is the commitment: the same request
gets the same status, the same headers and the same kind of body from every implementation. The Rust
door is the furthest along, and the table below says what it does today. The rules are the accepted
ones in the
[HTTP consistency note](https://github.com/ikigai-rs/ikigai-http/blob/main/docs/research/http-consistency.md)
in `ikigai-http`, which gives each rule's RFC section; this section states them in brief.

### How the rules are kept the same

**Two layers of tests keep the implementations in step**, and each catches what the other cannot.

- **Rule vectors** pin every rule that is a pure function: which type an `Accept` header selects,
  how two tags compare, what a `Retry-After` means. They are JSON files written by hand from the
  RFCs, each case citing its section. An implementation copies them unchanged and runs every case
  in its own unit tests. They reach each edge case of a rule, and the client side too, which
  no server test sends.
- **A behavioral suite** sends real requests over real sockets to a small set of reference
  resources that an implementation mounts, and checks the status, the headers and the body. The
  Rust door runs it now, and the other languages are to run the same file. It catches wiring: a
  `HEAD` that sends a body, a header the framework drops, a write checked against the wrong view.
  A vector, being a function's input and output, cannot see any of those.

Two other ways were weighed and rejected. **One shared Rust core**, as a wasm component or through
a foreign-function interface, would give one behavior by construction, but it would add a native or
wasm runtime to faces built to need none (pure Python; TypeScript that runs unchanged on Deno, Node
and Bun; Clojure on babashka), and it would have to sit between each language's web framework and
its handlers, more glue than the rules themselves. **A written specification alone** drifts the
moment one implementation changes, even between two implementations in the same language.

### The rules in brief

**Each rule below is decided; not every one is built yet.** "Built" means the reference door, the
`ikigai-web` library in `ikigai-cli`, does it in its latest release and the behavioral suite checks
it. "Decided, not built" means a client cannot rely on it today. The mechanism is not finished
either: the vectors for negotiation and preconditions are written but not yet released, and the
other languages so far copy at most the vectors for authentication headers and Range.

| Rule | What a client sees | State |
|---|---|---|
| Content negotiation | `Accept` ranked by quality, then by how specific a type is, with `q=0` excluding a type; `as=` beats `Accept`, and a repeated `as` is `400`; `406` lists the served types; every negotiated answer says `Vary: Accept` | **Built**, except ranking a specific type above a wildcard of equal quality: **Decided, not built** |
| Preconditions | `If-Match` and `If-Range` compared strongly, `If-None-Match` weakly; `304` on a read, `412` on a write; `If-Match` judged against the view the request selects, and `412`, never `500`, for a resource with no readable view | **Built** |
| `HEAD`, `OPTIONS` and `405` | `HEAD` is `GET` without the body, with the same headers; `OPTIONS` answers `204` with `Allow`; every `405` carries `Allow` | **Built**, except `Allow` on every `405`: **Decided, not built** |
| Caching | The kernel's expiry becomes `Cache-Control`; an answer that never expires is `no-cache`; a read made with credentials is `private` | **Built** |
| Error bodies | `text/plain` by default and HTML for a browser; `application/problem+json` when asked, with a stable `type` for each failure class | **Built** for text and HTML; problem details: **Decided, not built** |
| `429` | `Retry-After` in whole seconds, rounded up, never `0`; a client accepts seconds or a date | **Built** |
| CORS | Closed by default; when opened, a preflight is answered from the resource's methods; a cross-site write is checked (`Origin`, `Sec-Fetch-Site`) either way | **Built** |
| Range | One byte range, over a strong validator only; `416` with `Content-Range: bytes */<length>` | **Built** |
| `PATCH` | JSON Merge Patch and JSON Patch for JSON, SPARQL 1.1 Update for graphs, advertised in `Accept-Patch`; `415` for an unknown type, `409` for a failed `test`, `422` for a patch that cannot apply | **Built** for Merge Patch; JSON Patch and SPARQL Update: **Decided, not built** |

### Signing in and signed requests

**Security protocols use maintained libraries, never our own code.** OAuth 2, OpenID Connect,
DPoP and HTTP Message Signatures each come from a maintained library in the door's own language,
because token and signature validation is where homegrown code fails in ways tests do not find. In
Rust, the OAuth client and the token check are written this way and not yet released; the other
languages have none yet.
Shared vectors apply here too, as verification cases with fixed keys and a fixed clock, so a
library chosen in one language can be shown to agree with the library chosen in another.

### Where the rules live

**Each set of rules lives in the repository that owns it.** The rule vectors that are not specific
to serving live in `ikigai-http` (`tests/vectors/`). The behavioral suite lives with the
`ikigai-web` library, the reference server, and so will the vectors only a server needs (problem
details, caching headers, CORS). The failure classes that problem-details types extend stay in
core's failure-class table. A daily check in one place says whether any copy has drifted from its
source.

## Bodies larger than memory

A door also frames what it sends and bounds what it takes, and since the streams release it
does both without holding a whole body. What follows is `ikigai serve --http <port>` from
`ikigai-cli` 0.2.2 (ikigai-web 0.2.2, built with the CLI's `web` feature), with the file
answers of 0.2.3; [Streams, II: a body you can read again](../../streams/replay.html) in
*The ikigai Book* introduces bodies and streams.

- **Framing.** An answer that is one buffer goes whole, with `Content-Length`, as every
  answer did before. An answer that streams is framed by `Content-Length` when its length is
  known and chunked when it is not. A stream that fails part-way fails *visibly*: a chunked
  answer ends without its last chunk, a measured one ends short, and the connection closes;
  never a well-formed shorter body.
- **Ranges.** A `GET` over a body that can seek, knows its length and has a strong validator
  says `Accept-Ranges: bytes` and honors a `Range` of one byte range: `206 Partial Content`,
  or `416 Range Not Satisfiable` when the range lies past the end. `If-Range` is compared
  strongly against the `ETag`, and anything else (a mismatch, a date, several ranges, a
  `Range` that does not parse) is answered with the whole body and `200`. A file is such a
  body from 0.2.3, so a file download resumes.
- **Uploads.** A route named an upload route (`http.upload` in the config home) does not
  read its body into memory: the door writes it to a spill under
  `<config home>/spill/http-<port>` as it arrives, then hands the sink the content's id. Each
  bound is a refusal, never a truncation: `413` past the route's largest body (checked against
  `Content-Length` before a byte is read) or past the caller's spill grant, `408` for a body
  that falls behind the minimum rate after its grace (`http.upload_min_rate`,
  `http.upload_grace`), and `503` when the uploads in flight hold the most the disk may
  (`http.spill_total`; `http.spill_ceiling` bounds one request). A caller granted no spill is
  served as before, its body in memory under the door's ordinary bound.
- **Validators.** Every `ETag` is now one rule over the type and the content id, whatever
  the body's shape, so a buffer and a stream of the same bytes carry the same tag. Before
  0.2.2 the hash ran over the bytes themselves, so every tag changed **once**: a client's
  cache revalidates each stored answer once, a `200` where it had a `304`, and is right from
  then on.

The bounds are the security half and the framing is the UX half, and they are, once more,
the same decisions: a download that cannot pretend to have finished and an upload that
cannot fill the disk are one rule seen from two sides.

## Where this runs, and where it is drawn

A kernel compiled into a page cannot stand in for an HTTP door and a browser enforcing its
response headers. This chapter draws that boundary and describes its rules; it has no runnable
cells for the headers or escaping. The boundary is real in a deployment; here it is drawn,
and labeled as drawn.
