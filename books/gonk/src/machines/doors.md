# The three doors, and who is asking

Everything so far reached gonk from the same machine, apart from [Over MCP](../agent/mcp.md), which
used as much of the QUIC door as an agent needs. This part is about reaching it from other machines,
and it starts with what every request has to answer first: **who is asking, and what may they
do?** A kernel answers that with a capability, and gonk's doors are where a request is given one.
There are three, and each authenticates something different.

| door | reached by | authenticates | the capability it grants |
| --- | --- | --- | --- |
| HTTP | a browser, `curl`, on **loopback only** | that the request is from this machine and not cross-site (the `Host`; for a write the `Origin`; for a read from another page, that it navigated here rather than loading this as an image, script, frame or `fetch`, and then only the read half of the grant); a passkey session if there is one | the anonymous grant (read, and only read, of the ledgers `gonk.http.ledger` names, `default` unless told otherwise), plus a signed-in passkey's grant |
| socket | another process of **the same user** (`ikigai --mount`) | the socket file's owner-only mode, and the peer's user id | root (the owner can read the store's files anyway), or what an owner process narrowed itself to with `cap seal` |
| QUIC | another **machine** (`ikigai --connect quic://…`) | a client certificate, pinned by fingerprint, over mutual TLS — no certificate authority | the grant its fingerprint is enrolled under, and a name for the client, `urn:iki:host:gonk:client:<fingerprint>` |

This page opens all three on one scratch gonk and sends a request through each, then reads gonk's
access log to see what gonk knew about each caller. The [next chapter](quic-client.md) is the QUIC
door in depth. In a new empty directory, as in [every
chapter](../introduction.md#a-gonk-per-chapter): if the gonk from [A fresh machine, end to
end](../bridges/fresh-machine.md) is still running, stop it first, since this one takes the same
port.

## Opening the QUIC door

The QUIC door does not open until a certificate is enrolled: a door that every client is refused at
is not worth a listening port. So the first command enrolls one, under the grant name `laptop`, as
a writer of the `default` ledger. Like the server below, it is told which config home to write
into, and `--port` says which port the server will listen on, so the `--connect` line it prints
is right:

<!-- transcript: run -->
```console
$ ikigai-gonk client add laptop --ledger default=write --port 1070 --config-home "$PWD/.config/ikigai"
client `laptop`  …/.config/ikigai/gonk/quic/clients/laptop
  fingerprint  …
  principal    urn:iki:host:gonk:client:…
  enrolled     grant `laptop` (7 scopes) in …/.config/ikigai/gonk/grants.json
  restart ikigai-gonk: trusted certificates are read at startup
  this bundle holds the client's PRIVATE key and the server never reads it — move the directory to the client, then from the client:
    ikigai --connect quic://<gonk host>:1070 --cert-dir <the moved directory>
```

`principal` is the name gonk will give this client on every request it makes: the certificate's
fingerprint, as an IRI. It is a name, not authority; what the client may do is the grant. Then
start gonk, with its standard error — the banner and connection notices — copied to a file this page can
read back:

<!-- transcript: serve -->
```console
$ ikigai-gonk --config-home "$PWD/.config/ikigai" --data-home "$PWD/.ikigai" --port 1070 --no-backup 2>&1 | tee gonk.log
ikigai-gonk 0.1.6 — holding the store at …/.ikigai/store
  instance … — new at every start; open pages compare it
  search  word index of every ledger's titles, bodies and comments at …/.ikigai/store/text-index — … on disk now; derived, so it is rebuilt in the background after an unclean shutdown (searches scan until it is ready)
  http    http://localhost:1070/ — loopback (127.0.0.1:1070); anonymous read: default; 0 passkey(s), sessions 12 h or 60 min idle; anonymous SPARQL budget 1000 ms
…
  socket  …/.ikigai/gonk.sock — owner only
  quic    udp 0.0.0.0:1070 — 1 trusted certificate(s), 1 enrolled
          client  laptop  …  …/.config/ikigai/gonk/quic/clients/laptop/client.crt  trusted and enrolled
  log     segments in …/.config/ikigai/gonk/log (hash-chained; `urn:log:segments`, `urn:log:verify` over the socket only), not in the backup; one `log:Access` entry per request at each door, polls sampled (`gonk.log.access = false` turns them off); passkey sign-ins and sign-outs
…
```

The `http` line says what an anonymous caller at that door may do: read the `default` ledger, and
nothing else. The doors share one store, and a slow read there holds only the request that made it
(gonk PR 370): other pages and calls are still answered while it runs. The `quic` line is followed by one line per trusted certificate: the grant name,
the fingerprint's first sixteen hex digits, the certificate file, and whether it is enrolled.

`--port` moves both network doors: HTTP on TCP 1070, loopback only, and QUIC on UDP 1070, every
interface, because a QUIC door is for other machines. TCP 1070 and UDP 1070 are different ports,
so the two doors share the number. (Through gonk's audit round 4 the QUIC door stayed on UDP 1060,
its default then, whatever `--port` said, so a scratch gonk with an enrolled client collided with
a real one.)
`--quic-bind IP:PORT` still names a bind outright, and naming one changes its meaning from "if
you can" to "must": gonk refuses to start with a bind named and no certificate enrolled, rather
than run with the door silently shut.

## Mounted spaces through HTTP

A [`gonk.mount` peer](../browse/explain.md#mounting-a-peer-under-any-prefix) is reachable through
the HTTP door too. Use the mechanical routes
`/<scheme>/<path>`: for the `urn:metrics:` prefix, `/metrics/today` names
`urn:metrics:today` (the mechanical mapping adds `urn:` and joins path segments with colons).
The method supplies the verb, query parameters the arguments, and `Accept` the representation.
`/resolution/iri/{iri}` renders a page about a name; it is not the route to read a mounted
resource's bytes.

The browser caller needs **both** the peer's read token and `urn:cap:net:<the peer's host>`
(`urn:cap:net:localhost` for a Unix socket). A mount does not give anonymous callers these
scopes. Add them to an invite with the repeatable `--scope` flag described in
[The ledger in a browser](../ledger/browser.md#extra-scopes-and-adding-a-grant). A face makes
these requests under its viewer's session, as [Pages of your own](../faces/own.md) explains.

## One request through each door

<!-- transcript: run -->
```console
$ curl -s http://127.0.0.1:1070/iki/ledger/items
no items match
$ curl -s -X POST --data-binary 'From the HTTP door' http://127.0.0.1:1070/iki/ledger/append
denied: capability does not grant `urn:cap:ledger:write:*` (declared by `urn:iki:ledger:append`; any grant under `urn:cap:ledger:write:` satisfies it)
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:append From the socket'
#1 urn:iki:ledger:default:item:…

[uncacheable]
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir .config/ikigai/gonk/quic/clients/laptop -c 'sink urn:iki:ledger:append From QUIC' -c 'source urn:iki:ledger:items'
#2 urn:iki:ledger:default:item:…

[uncacheable]
   #2  open    no priority set  From QUIC
   #1  open    no priority set  From the socket

2 item(s)

[uncacheable]
— batch: 2 commands · request outcomes: 2 uncacheable
```

Three doors, one ledger, and two items in it. The anonymous HTTP caller read the ledger and was
refused the write: since gonk PR 186 (ledger #1687) the anonymous grant reads the ledgers and
writes nothing, because any process on this machine, or on any machine a reverse tunnel puts the
door on, could otherwise file an item that an unattended worker would read as instructions.
Filing over HTTP takes an identity, a signed-in passkey ([Who you are, and what that
grants](../ledger/browser.md#who-you-are-and-what-that-grants)). The socket and QUIC clients are
the same program, `ikigai`, in its two remote forms: `--mount` composes gonk's resources into a
local kernel under a prefix of your choosing (here `urn:gk:`), and `--connect` sends every command to the server as it is typed, so
the names are gonk's own.

## What gonk knew

Every request a door dispatches is one entry in the hash-chained access log under
`.config/ikigai/gonk/log/`, in a `key=value` shape made for `grep`:

<!-- transcript: run -->
```console
$ grep ' log:Access ' .config/ikigai/gonk/log/*.log
… log:Access urn:iki:ledger:items seq=… door=http verb=source outcome=ok bytes=… dur=… principal=anon credential=https://ikigai-rs.dev/ns/log#anonymous q=as=text/plain&comments=all&deferred=include&holder=any&limit=50&match=title&offset=0&search_mode=all&sort=-modified&status=open&whole_word=false
… log:Access urn:iki:ledger:append seq=… door=http verb=sink outcome=denied dur=0 principal=anon credential=https://ikigai-rs.dev/ns/log#anonymous needs=urn:cap:ledger:write:*
… log:Access urn:iki:ledger:append seq=… door=socket verb=sink outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:owner credential=https://ikigai-rs.dev/ns/log#socketOwner
… log:Access urn:iki:ledger:append seq=… door=quic verb=sink outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
… log:Access urn:iki:ledger:items seq=… door=quic verb=source outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
$ grep 'quic client' gonk.log
ikigai-gonk: quic client … → grant "laptop"
```

Five lines for five requests: the refused HTTP write has a line with `needs=` naming the missing
scope. `door=` is which door, and `principal=` is who the door could say was asking:

- **HTTP**: `anon` on an anonymous read or write; a signed-in passkey's IRI on every request.
- **socket**: `urn:iki:host:gonk:owner`, always — there is exactly one user it lets in.
- **QUIC**: the client's name, `urn:iki:host:gonk:client:<fingerprint>`, on **every** request, reads
  included. The certificate authenticated the connection, so the door knows which client is
  asking whatever it asks. The connection line below the access lines says the same thing with
  the grant it mapped to.

`q=` shows the request's arguments as served, on HTTP only (absent on the other doors). The `curl`
read sent no arguments, yet its line carries a value for every input the listing declares a
default for, the search inputs among them (`match=title`, `search_mode=all`,
`whole_word=false`). Before dispatching, the kernel fills in every
default the resource declares (`ikigai-core` 0.1.104 and later, ledger #19), just as if the caller
had typed those arguments. The line therefore says what the read actually requested: the first
50 open items as plain text.

The QUIC name is not only in the log. The door mints it into the request's **capability**, as
core's principal scope (`urn:cap:principal:<iri>`, `ikigai-core` 0.1.93), and that is where gonk
reads it. A capability carries at most one principal, and when the door narrows a capability the
client carried to the grant it holds, the result keeps the door's name and drops any the client
sent, so it cannot be forged from the client side, and a client that narrows its own capability
(an agent's grant carried with the request) is named all the same. (`ikigai-quic` also still
stamps the name on each request as an argument called `principal`, after removing any the client
sent; until gonk PR 122 that argument was where gonk read it.) A write that names no `author`
records this name as its committer and its verified author, and a write that names anyone else
as its author is refused:

<!-- transcript: run -->
```console
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir .config/ikigai/gonk/quic/clients/laptop -c 'source urn:iki:ledger:item:2' -c 'sink urn:iki:ledger:append author=urn:iki:gonk:passkey:ada Not mine to sign'
   #2  open    no priority set  From QUIC
  iri:      urn:iki:ledger:default:item:…
  filed:    … by urn:iki:host:gonk:client:…
  updated:  …
  author:   urn:iki:host:gonk:client:… (verified)
  committer: urn:iki:host:gonk:client:… at …
[uncacheable]
error: denied: `author=urn:iki:gonk:passkey:ada` refused for committer urn:iki:host:gonk:client:…: it is not the committer, the participants graph <urn:collab:participants> does not enroll the committer to act for it (prov:actedOnBehalfOf), and the committer is not an import principal (ledger:Importer). To write anyway, send no author to be the author yourself, or have the host enroll you to act for that principal
— batch: 2 commands · request outcomes: uncacheable
```

A plain-text author is refused the same way; only the socket, which names no principal, keeps
one as free text ([Over the socket](../agent/socket.md)):

<!-- transcript: run -->
```console
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir .config/ikigai/gonk/quic/clients/laptop -c 'sink urn:iki:ledger:append author=agent-7 Signed by a name'
error: denied: `author=agent-7` refused for committer urn:iki:host:gonk:client:…: an author is a principal's IRI (urn:collab:participant:{name}), not a name. To write anyway, send the IRI of the principal you write for, or no author to be the author yourself
```

### Who wrote it

Since `ikigai-ledger` 0.15 an entry records two things: its **committer**, the principal the door
named, and its **author**, either verified (the committer itself) or claimed. A claim takes an
enrollment in the graph `urn:collab:participants`, which only the owner writes, over the socket.
That is why every writing grant now reads that graph: one principal may run several workers, and
each may sign as itself:

<!-- transcript: run -->
```console
$ ikigai-gonk ledger enroll laptop --acts-for urn:collab:participant:laptop-claude --socket "$PWD/.ikigai/gonk.sock" --config-home "$PWD/.config/ikigai"
enrolled in <urn:collab:participants>: <urn:iki:host:gonk:client:…> <http://www.w3.org/ns/prov#actedOnBehalfOf> <urn:collab:participant:laptop-claude> .
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir .config/ikigai/gonk/quic/clients/laptop -c 'sink urn:iki:ledger:append author=urn:collab:participant:laptop-claude For laptop-claude' -c 'source urn:iki:ledger:item:3'
#3 urn:iki:ledger:default:item:…
[uncacheable]
   #3  open    no priority set  For laptop-claude
  iri:      urn:iki:ledger:default:item:…
  filed:    … by urn:collab:participant:laptop-claude
  updated:  …
  author:   urn:collab:participant:laptop-claude (claimed by a delegate)
  committer: urn:iki:host:gonk:client:… at …
[uncacheable]
— batch: 2 commands · request outcomes: 2 uncacheable
```

`ikigai-gonk ledger enroll gh-sync --importer` lets a sync name any foreign actor, and `ledger
unenroll` undoes either. A grant minted before this release does not hold the graph's read token;
re-mint it with `client add <name> … --force`.

**The client's name has a second, older spelling, and that is where it matters.** The name
follows every host's convention, `urn:iki:host:{name}:client:<fingerprint>`, with this host's
name, `gonk`. Before gonk PR 126 (ledger #1183, 2026-10-10) gonk minted
`urn:iki:gonk:client:<fingerprint>`, and that spelling is a **permanent alias**: never minted
again, and never rewritten where it is stored, so an item filed, or an access line written, by a
QUIC client before the change still says it. Read an older ledger or log, and match both. The door
treats the two as one actor: a client may name *itself* as `author` in either spelling, the old
spelling of *another* machine's fingerprint is refused like the new one, and the item page shows
both spellings of one fingerprint as one actor, in the current form. Enrollment is unchanged:
`clients.json` is keyed by fingerprint, so an enrolled certificate needs nothing redone.

<a id="a-refusal-with-no-line"></a>

### A refusal at the door

`outcome=` is `ok`, or the kind of error the resource answered with: `denied`, `not-found`,
`invalid-argument`, `refused`, `over-budget`, `unsupported`, and `retry-after` for a run a rate
limit turned away (written `endpoint` before `ikigai-throttle` 0.2.0 typed that refusal). A
request the door's own kernel refuses before dispatching it gets a denied line too, with
`needs=` naming the missing scope. That is what happened to the anonymous HTTP write above,
and to this QUIC read. The refusal is also returned to the caller, with the token it wanted:

<!-- transcript: run -->
```console
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir .config/ikigai/gonk/quic/clients/laptop -c 'source urn:iki:store:select'
error: denied: capability does not grant `urn:cap:store:read` (declared by `urn:iki:store:select`)
```

The `laptop` grant holds a ledger's tokens, and the store's broad query door wants the broad read
grant, which no QUIC grant may carry (gonk refuses a session whose grant holds it, rather than
serve the whole dataset to a certificate). The request ends at the door, and the denial is logged.

The grant's narrower store tokens are there for the ledger, which writes under the caller's
capability; they do not let the client write the ledger's graph through the store instead. That
raw write is refused at this door and at HTTP unless the grant was minted with `--ledger-graph`,
which [the next chapter](quic-client.md#writing-the-graph-raw) shows.

### A query past its time budget

A store query that runs past its time budget is logged `outcome=over-budget`, and the caller
gets `OverBudget` with the budget in milliseconds and what to do about it. A client's retry
policy hands that refusal back on the first attempt instead of resending it, because the limit
is on the query, not the hub. An update that only waited for the writer answers `Timeout`,
since that wait can clear.
