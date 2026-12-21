# The ledger in a browser

In [A ledger of your own](your-own.md), you started a scratch gonk, read its ledger with
`curl`, and wrote to it with `ikigai` over the owner's socket. This chapter starts a fresh gonk
and opens its ledger in a browser: pages, forms, and a sign-in. Everything a browser does here
is still a request to a resource, so every step but one can be checked from a shell, and this
chapter does check them. The one that cannot is the
passkey ceremony, which needs a browser and an authenticator; it is marked, and described.

## Start one, and keep what it says

Start a scratch gonk as before, with both its homes in a new empty directory, and this time keep
what it prints in a file as well as on the screen. If the one from [A ledger of your
own](your-own.md) is still running, stop it first (Ctrl-C in its terminal): this one takes the same
port, and the page's answers count from an empty ledger ([A gonk per
chapter](../introduction.md#a-gonk-per-chapter)).

<!-- transcript: serve -->
```console
$ ikigai-gonk --config-home "$PWD/.config/ikigai" --data-home "$PWD/.ikigai" --port 1070 --no-quic --no-backup 2>&1 | tee gonk.log
ikigai-gonk 0.1.6 — holding the store at …/.ikigai/store
  instance … — new at every start; open pages compare it
  search  word index of every ledger's titles, bodies and comments at …/.ikigai/store/text-index — … on disk now; derived, so it is rebuilt in the background after an unclean shutdown (searches scan until it is ready)
  http    http://localhost:1070/ — loopback (127.0.0.1:1070); anonymous read: default; 0 passkey(s), sessions 12 h or 60 min idle; anonymous SPARQL budget 1000 ms
…
  log     segments in …/.config/ikigai/gonk/log (hash-chained; `urn:log:segments`, `urn:log:verify` over the socket only), not in the backup; one `log:Access` entry per request at each door, polls sampled (`gonk.log.access = false` turns them off); passkey sign-ins and sign-outs
…
```

gonk writes its banner and fatal errors to standard error; `2>&1 | tee gonk.log` keeps
those on screen and in a file. On Linux gonk first prints one more line, `gonk: set the glibc
malloc arena limit to 2` (or, when you have set `MALLOC_ARENA_MAX` or `GLIBC_TUNABLES`, `gonk: leaving
the glibc malloc arena limit to MALLOC_ARENA_MAX / GLIBC_TUNABLES`), before the banner; macOS prints
neither, so the transcripts here show the banner alone. Access records go into hash-chained segments under
`.config/ikigai/gonk/log/`, which this chapter reads at the end. These segments are outside
the store and its backup. Leave gonk running, then open another terminal in the **same
directory** for the remaining commands.

The banner's `search` line is the store's word index of the ledgers (since gonk ledger-v0.26.0),
which a later section ranks searches by. A new gonk builds it in the background as it starts, and
its status says when it is done. Wait for it here so the status below is ready before ranking.
Writes may continue during the build. `%3A` is the `:` of the
ledger's graph name, written into the status resource's own name:

<!-- transcript: run -->
```console
$ until ikigai --connect "$PWD/.ikigai/gonk.sock" -c 'source urn:iki:store:text-index:graph:urn%3Aiki%3Aledger%3Agraph%3Adefault' 2>&1 | grep -q 'state: ready'; do sleep 0.2; done
$ ikigai --connect "$PWD/.ikigai/gonk.sock" -c 'source urn:iki:store:text-index:graph:urn%3Aiki%3Aledger%3Agraph%3Adefault'
graph: <urn:iki:ledger:graph:default>
state: ready
format: 3
fingerprint: v3; words: split on non-alphanumerics, lowercased, no stemming; <http://purl.org/dc/terms/title> <https://ikigai-rs.dev/ns/ledger#body>
documents: 0
pending: 0
deleted documents awaiting compaction: 0
size: … bytes
[uncacheable]
```

File something, so the pages have an item to show. An anonymous caller at the HTTP door only
reads (the banner's `anonymous read: default`), so file it over the owner's socket, as in [the
last chapter](your-own.md#served-by-gonk):

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:append Write the gonk book'
#1 urn:iki:ledger:default:item:…
[uncacheable]
```

## The pages

Open <http://localhost:1070/> in a browser. Use `localhost`, not `127.0.0.1`: a passkey is
bound to a host name, and a browser refuses an IP address as one, so a page opened by address
can never sign in.

<!-- transcript: manual — it opens a browser, which a check cannot look at -->
```console
$ open http://localhost:1070/
```

The front page is the first ledger you may read, open items first, with filters for closed
and all and a title search; signed in under a grant that writes the ledger, it has a form that
files an item as well. A page is HTML, and HTML is something
a shell can read as well as a browser. These are the lines that matter in it:

<!-- transcript: run -->
```console
$ curl -s http://localhost:1070/ | grep -o "<title>[^<]*</title>"
<title>Ledger · gonk</title>
$ curl -s http://localhost:1070/ | grep -o "<span class='how-many'>[^<]*</span>"
<span class='how-many'>1 open items</span>
$ curl -s http://localhost:1070/l/default/item/1 | grep -o "<h1 class='item-title'>[^<]*</h1>"
<h1 class='item-title'>Write the gonk book</h1>
```

An item page with recorded summaries has an **Agent sessions** panel listing them raw and newest
first. A field the worker did not report says “not reported”; there are no totals. These are agent
session summaries, not browser sign-in sessions (see [Remote workers](../ways/workers.md#4-the-worker-hands-back-with-evidence)).
An item with no summary has no panel; if the viewer cannot read the session graph, the panel
shows the refusal.

The search also goes to an item by its number. A search that is exactly `N` or `#N` (`%23` is the `#` in an
address) answers a page that refreshes at once to that item, whatever its status, with a link for a browser that does
not refresh; a number the ledger holds no item for is said in the page's status region, over the
unfiltered list. Text that merely contains digits stays a title search:

<!-- transcript: run -->
```console
$ curl -s 'http://localhost:1070/l/default?text=%231' | grep -o "<meta[^>]*http-equiv='refresh'/>"
<meta content='0; url=/l/default/item/1' http-equiv='refresh'/>
$ curl -s 'http://localhost:1070/l/default?text=%231' | grep -o "<a href='/l/default/item/1'>[^<]*</a>"
<a href='/l/default/item/1'>Write the gonk book</a>
$ curl -s 'http://localhost:1070/l/default?text=9' | grep -o 'No item #9 in ledger default.'
No item #9 in ledger default.
```

### Most relevant first

A search lists its rows in the Sort field's order, most recently modified first unless you pick
another. gonk also keeps a **word index** of each ledger's titles, bodies and comments in its store
(since gonk ledger-v0.26.0, gonk PR 430), and the banner's `search` line said where. With the index,
a search page offers **Show the most relevant items first** (`sort=relevance`). It is offered only
when every listed ledger's index reports itself ready. File two more items so there is something to
rank, then search for a word all three titles share:

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:append Check the gonk book' -c 'sink urn:gk:iki:ledger:append Book a room'
#2 urn:iki:ledger:default:item:…
[uncacheable]
#3 urn:iki:ledger:default:item:…
[uncacheable]
— batch: 2 commands · request outcomes: 2 uncacheable
$ curl -s 'http://localhost:1070/l/default?text=book' | grep -o "<a[^>]*>Show the most relevant items first</a>"
<a href='/l/default?status=open&amp;limit=50&amp;text=book&amp;sort=relevance' hx-get='/l/default/items?status=open&amp;limit=50&amp;text=book&amp;sort=relevance' hx-push-url='/l/default?status=open&amp;limit=50&amp;text=book&amp;sort=relevance' hx-swap='outerHTML' hx-target='#ledger'>Show the most relevant items first</a>
$ curl -s 'http://localhost:1070/l/default?text=book&sort=relevance' | grep -o 'Most relevant items first.'
Most relevant items first.
```

A title counts twice as much as a body or a comment, and how often a word appears and how rare it
is across the ledger decide the rest. Ranking needs a search to rank by. Without one, or while an
index is missing or still being built, the page lists nothing and says why. It never shows the same
rows in another order under a heading that claims relevance:

<!-- transcript: run -->
```console
$ curl -s 'http://localhost:1070/l/default?sort=relevance' | grep -o 'Most relevant ordering is not available[^<]*' | sort -u
Most relevant ordering is not available: Give text=, search= or phrase= to sort by relevance in default, where nothing was listed.
```

The index holds no text of its own: excerpts still come from the store, and the index is never
backed up. After an unclean shutdown (a crash, `kill -9`, a power cut) gonk rebuilds it in the
background at the next start. On the first start after upgrading to ledger-v0.26.1, every
enrolled index also rebuilds once. Writes overlapping the build no longer cause relevance ordering
to be refused after it finishes. Searches scan until the rebuild is done and return the same rows, so
only most-relevant-first waits, and the page says so in place of the offer: *Most relevant ordering
is not available: the search index for ledger default is not ready.* `gonk.store.text_index =
false` in gonk's configuration turns the index off. Every search then answers the same rows by
scanning, and only most-relevant-first is refused. [A ledger of your own](your-own.md#finding-items)
shows the searches themselves.

| path | what it shows |
| --- | --- |
| `/` | the first ledger you may read |
| `/l/{ledger}` | one ledger, with the status filters and the search |
| `/l/{ledger}/item/{n}` | one item: body, metadata, labels, links, comments, agent sessions, and the forms that work on it |
| `/sparql` | a query over one ledger's graph, rendered as a table; asked for a results format, the SPARQL 1.1 Protocol |

Every one of those pages is a **transform of a graph face**. The ledger page is
`urn:iki:ledger:default:items` asked for as Turtle and rendered by one XSLT stylesheet,
server-side, so the page cannot show anything the graph does not say. The graph is right
there:

<!-- transcript: run -->
```console
$ curl -s -H 'Accept: text/turtle' http://127.0.0.1:1070/iki/ledger/items | grep dcterms:title
	dcterms:title "Write the gonk book" ;
	dcterms:title "Check the gonk book" ;
	dcterms:title "Book a room" ;
```

and so is a query over it. Asked for a results format rather than HTML, CSV among them,
`/sparql` answers a program instead of a person: it is the SPARQL 1.1 Protocol, run under your
grant. An anonymous caller's query also runs under a time budget, the banner's `anonymous SPARQL
budget 1000 ms`: it runs for at most a second, so one expensive query cannot hold the server
(gonk PR 105, ledger #964). gonk's own queries, the ones behind its pages, never run
under it. The store's own time budget is separate. When a store read, dump, or count runs past
its budget, the store answers `OverBudget` with the budget in milliseconds and what to do about
it. The retry policy returns that answer once. The query used up its allowance, so sending it
again unchanged would not help.

<!-- transcript: run -->
```console
$ curl -s -G -H 'Accept: text/csv' --data-urlencode 'query=PREFIX dcterms: <http://purl.org/dc/terms/> SELECT ?title WHERE { ?item dcterms:title ?title }' http://127.0.0.1:1070/sparql
title
Book a room
Check the gonk book
Write the gonk book
```

Naming no ledger, the query's dataset is the union of every graph your grant may read. For an
anonymous caller that is the ledgers the HTTP door grants, here `default`'s graph alone:

<!-- transcript: run -->
```console
$ curl -s -G -H 'Accept: text/csv' --data-urlencode 'query=SELECT ?g (COUNT(*) AS ?n) WHERE { GRAPH ?g { ?s ?p ?o } } GROUP BY ?g' http://127.0.0.1:1070/sparql
g,n
urn:iki:ledger:graph:default,…
```

`ledger=` narrows the dataset to one ledger's graph and `graph=` to the graphs named. A graph
the grant holds no token for refuses the whole query rather than answering over the part it
can see, and `FROM` is refused rather than quietly ignored, so a grant naming one ledger cannot
read another through this door:

<!-- transcript: run -->
```console
$ curl -s -w '\n%{http_code}\n' -G -H 'Accept: text/csv' --data-urlencode 'ledger=book' --data-urlencode 'query=SELECT ?s WHERE { ?s ?p ?o }' http://127.0.0.1:1070/sparql
denied: this capability does not hold `urn:cap:store:read:graph:urn:iki:ledger:graph:book`, so it cannot query `urn:iki:ledger:graph:book`
403
```

The HTML page is the same resource for a person: an editor over one ledger's graph, with the
answer rendered as a table.

## Render rules and CURIEs

The HTML results follow a rule table served at `/render-rules`. It matches a cell's term kind,
value and prefix, so an item IRI can link to its item regardless of the query's variable name.
The bare-integer rule also checks the column name: a count of three comments must not link to
item 3. Read the table the running server uses:

<!-- transcript: run -->
```console
$ curl -s http://localhost:1070/render-rules | grep '^ *render:curie' | awk '{$1=$1; print}'
render:curie "ledger" .
```

Abbreviation is a rule too (gonk PR 357). A deployment can put this rule in its replacement table
at `<config home>/gonk/render-rules.ttl`:

```turtle
@prefix render: <urn:iki:gonk:render#> .
<urn:example:curie> a render:Rule ;
    render:matchKind "uri" ;
    render:matchPrefix "https://example.org/vocab#" ;
    render:curie "example" .
```

An IRI `https://example.org/vocab#open` then displays as `example:open`. Above the table, a
visible legend binds each prefix actually used once, including prefixes in linked cells.
The shipped table abbreviates the ledger vocabulary as `ledger:`. Display and control rules
match independently: links still match and substitute the full IRI, and their accessible names
include the visible CURIE. Each side orders rules by `render:order`, then the rule IRI.
A CURIE rule needs one namespace and `matchKind "uri"`; conflicting prefix bindings stop startup.
Replacing the table replaces abbreviation and controls together; an empty table leaves full IRIs
without controls. CSV and other machine results keep the original IRIs. Compare the same
constant in the two representations:

<!-- transcript: run -->
```console
$ curl -s -G --data-urlencode 'query=SELECT (<https://ikigai-rs.dev/ns/ledger#open> AS ?state) WHERE {}' http://localhost:1070/sparql > results.html
$ grep -o "<td class='uri'[^<]*</td>" results.html | sed 's/<[^>]*>//g'
ledger:open
$ grep -o 'ledger: is short for [^<]*' results.html
ledger: is short for https://ikigai-rs.dev/ns/ledger# — this table writes it that way.
$ curl -s -G -H 'Accept: text/csv' --data-urlencode 'query=SELECT (<https://ikigai-rs.dev/ns/ledger#open> AS ?state) WHERE {}' http://localhost:1070/sparql
state
https://ikigai-rs.dev/ns/ledger#open
```

## A form is a ledger action

The form a signed-in writer sees does not write anything gonk invented. It posts to `/act`,
which names an action the ledger already declares (`_action=append`), checks every field
against that action's contract, and issues it under your grant. This is the request your
browser sends when you file an item there, here sent with no one signed in:

<!-- transcript: run -->
```console
$ curl -s -w '\n%{http_code}\n' -d _action=append -d _ledger=default -d _then=items --data-urlencode 'content=Read it in a browser' http://localhost:1070/act
denied: capability does not grant `urn:cap:store:write:graph:*` (declared by `urn:iki:gonk:act`; any grant under `urn:cap:store:write:graph:` satisfies it)
403
```

Anonymous, the action is refused by the grant: the anonymous caller holds no write token at all
(gonk PR 186, ledger #1687; before it this request filed the item). Signed in under a grant that
writes `default`, the same request files the item when the page sends it, signed by the browser that
signed in ([below](#a-signed-in-write-comes-from-the-browser-that-signed-in)), and the answer is the fragment of the page
that changed (`_then=items`), which the page swaps in place with [htmx](https://htmx.org). There
is no single-page application and no build step: the server renders, the browser shows.

A door that a browser writes through can be tried by any web page open on this machine, too: a
page on any site can post a form to `localhost`, and the browser would send it with your
sign-in cookie. So the browser's own signals are a **refusal**. A write whose `Origin` (or `Sec-Fetch-Site`) names another site is
answered `403` at the edge, before it reaches anything it names:

<!-- transcript: run -->
```console
$ curl -s -w '\n%{http_code}\n' -H 'Origin: https://elsewhere.example' -d _action=append -d _ledger=default -d _then=items --data-urlencode 'content=Not from here' http://localhost:1070/act
a write from another site is refused: its Origin or Sec-Fetch-Site names a page that is not this server's own
403
```

`curl` sends no `Origin` unless told to, and neither does a script, which is why the request
before it was refused by the grant rather than at the edge. A request whose `Host` is anything but `localhost`, `127.0.0.1` or
`[::1]` (with this port) is refused too, reads included, and the front page is no
exception; that is the defense against DNS rebinding, where a page on another site reaches a
loopback server under its own name:

<!-- transcript: run -->
```console
$ curl -s -w '\n%{http_code}\n' -H 'Host: elsewhere.example' http://127.0.0.1:1070/
this server answers only to its own loopback name (localhost, 127.0.0.1 or [::1], with its port); a request under another Host is refused — it is how a DNS rebinding page reaches a loopback server
421
```

The status is `421 Misdirected Request` (since gonk e45e5f9, `403` before): the request named a
server that is not this one, which is a different refusal from this server declining a request
made to it, and the cross-site write above stays `403`. Refused, rather than served with an empty grant: an empty grant is still offered everything
that needs no grant (the pages, the passkey ceremonies, a resource's description), and gonk's
audit showed another site filling the passkey ceremony's table that way. A refused request
learns nothing, not even which methods a path accepts.

A read from another page is the subtler case, because a link to an item from somewhere else
is ordinary and ought to work. The browser labels every request with where it came from
(`Sec-Fetch-Site`) and what it is for (`Sec-Fetch-Mode`, `Sec-Fetch-Dest`), and gonk draws
its line at the page's **origin**, port included. The port matters: a site is a scheme and a
domain, so a page on `http://localhost:8090` is the *same site* as gonk, and the browser sends
gonk's sign-in cookie with everything that page asks for. Another page that **navigates**
here (a link, a typed address) is answered, under only the read half of whoever is signed in;
another page that **loads** something from here, as an image, a script, a frame or a
`fetch`, is refused at the edge. `curl` can send the labels a browser would:

<!-- transcript: run -->
```console
$ curl -s -w '\n%{http_code}\n' -H 'Sec-Fetch-Site: same-site' -H 'Sec-Fetch-Mode: no-cors' -H 'Sec-Fetch-Dest: image' http://localhost:1070/l/default/item/1
a page that is not this server's own may only NAVIGATE here (a link, or a typed address); it may not load this server's resources as an image, script, frame or fetch
403
$ curl -s -o /dev/null -w '%{http_code}\n' -H 'Sec-Fetch-Site: same-site' -H 'Sec-Fetch-Mode: navigate' -H 'Sec-Fetch-Dest: document' http://localhost:1070/l/default/item/1
200
```

Nothing gonk serves is meant to be embedded in another page, and a load is how a page spends
someone's authority without anyone clicking anything: an `<img>` pointing at a resource that
asks a model for an explanation or a review (the [browse](../browse/explain.md) family's)
would run the model and archive its answer under the signed-in identity's grant. Through gonk
`ed43af3` both kinds of read were answered under the whole grant, which is what that
`<img>` did (gonk PR 100, ledger #880). The read half, for a navigation, is the same caution
one step milder: following a link from elsewhere shows what the identity may read, and does
not spend on its behalf.

## When gonk restarts

Every full page carries the process instance id from the startup banner in a `gonk-instance`
meta tag. `/instance` answers that same id as plain text; it changes at every start, even when
the binary version and store stay the same (gonk PR 356):

<!-- transcript: run -->
```console
$ curl -s http://localhost:1070/instance > instance.txt
$ curl -s http://localhost:1070/ | grep -o "<meta name='gonk-instance' content='[^']*'>" | grep -F "$(cat instance.txt)"
<meta name='gonk-instance' content='…'>
```

A visible tab checks once a minute, and checks immediately when it becomes visible again or
returns from the browser's back/forward cache. When the id differs, it shows “gonk has restarted
since this page loaded, so what it shows may be out of date. Reload this page” and announces it
once through the page's status region. It stops polling and leaves focus where it was. Failed
checks stay silent; without JavaScript no restart notice appears. Reload to get the new page;
you stay signed in, because a restart does not end a session ([below](#the-ceremony)). A change
made elsewhere needs no reload: the ledgers index, a ledger's page, an item's page, a ledger's
lifecycle, doctor and label pages, and the Dashboard's Stalled claims tab ask gonk every 15 seconds
whether what they show has changed (gonk PRs 458, 459 and 461). Since ledger-v0.27.0 so do a
ledger's facet counts, the Harness pages, the views, the browse pages, the feed and the inquiry
pages (gonk PR 463). When it has, the page redraws that
part in place, keeps the scroll position, waits while you are typing or choosing in it, and says
"This page was updated." once in its status region.

A page does not give up the moment gonk goes away, either. While gonk restarts, or its store is
briefly unavailable, a page's requests try again with backoff, and a page that came back `502`,
`503` or `504` reloads itself the same way, saying in its status region that it is waiting and
offering **Stop trying** (gonk PR 398). Two settings in gonk's configuration file say for how
long: `gonk.ui.retry.limit`, how long after the first failure a page stops and shows the error
(`90s` by default, at most an hour, or `off`), and `gonk.ui.retry.base`, the first wait, doubled on
each retry (`1s` by default). Every gonk page, and every framed face, carries them on its `<html>`
in milliseconds. This backoff is for a hub that may recover. A store query's budget refusal is
about the query, not the hub, so it does not start the retry loop.

<!-- transcript: run -->
```console
$ curl -s http://localhost:1070/ | grep -o "data-ui-retry-limit='[0-9]*' data-ui-retry-base='[0-9]*'"
data-ui-retry-limit='90000' data-ui-retry-base='1000'
```

A value that is not a duration (`"soon"`), or a base longer than the limit, stops gonk at start
with a sentence naming the setting. A `500` page and the page a write returns never reload.

## Who you are, and what that grants

An anonymous caller on this machine reads the ledgers in `gonk.http.ledger` (`default`, unless
configured), and nothing else. A ledger outside that list is closed to it,
and the refusal says so in words before it says it in tokens:

<!-- transcript: run -->
```console
$ curl -s http://localhost:1070/l/book
denied: Sign in to read the ledger "book". Sign in with passkey is in the header of every gonk page (the front page is /); then come back to this address.
The grant it needs: urn:cap:ledger:read:book (to read the ledger "book")
```

That is the notice a signed-out visitor reads, here and on every page that needs more than
anonymous authority: the one sentence that fits a signed-out caller, and where the **Sign in with
passkey** button is (a browser that navigates to the page gets gonk's page with the button on
it). A signed-in visitor whose grant does not reach the ledger is told that instead. Anything
more than anonymous, such as filing, delete, another ledger, or reading the repositories gonk
browses, belongs to an **identity**, and an identity is given by invitation:

<!-- transcript: run -->
```console
$ ikigai-gonk passkey invite ada --ledger book=write --browse read --port 1070 --config-home "$PWD/.config/ikigai"
passkey invite for `ada` — grant `ada` (9 scopes) in …/.config/ikigai/gonk/grants.json
  valid for 30 minutes, once
  open  http://localhost:1070/#invite=…
  in a browser on this machine (localhost, not 127.0.0.1); the passkey is enrolled in …/.config/ikigai/gonk/clients.json
```

The same `--config-home` again, so the invite is written into this gonk's config home rather
than a real one; and `--port 1070`, so the link it prints points at this gonk. Each flag is a
**role**, and the command writes the tokens the role means:

<!-- transcript: run -->
```console
$ cat .config/ikigai/gonk/grants.json
{
  "ada": [
    "urn:cap:ledger:read:book",
    "urn:cap:store:read:graph:urn:iki:ledger:graph:book",
    "urn:cap:store:read:graph:urn:iki:ledger:graph:book:session",
    "urn:cap:ledger:write:book",
    "urn:cap:store:write:graph:urn:iki:ledger:graph:book",
    "urn:cap:store:write:graph:urn:iki:ledger:graph:book:session",
    "urn:cap:store:read:graph:urn:collab:participants",
    "urn:cap:browse:read:*",
    "urn:cap:store:read:graph:urn:iki:browse:graph:default"
  ]
}
```

`--ledger book=write` is the writer of one ledger from
[the last chapter](your-own.md#whose-ledger), plus the read of `urn:collab:participants`, the graph
that says who may claim which author ([The three doors](../machines/doors.md#who-wrote-it)).
`--browse read` is the repositories as a role:
read every browse root (`--root <name>` names one instead), and the browse graph's quads. Its
stronger sibling, `--browse derive`, adds minting annotations and spending a mounted model's
inference; it is one word on purpose, and it is refused on a server with no model to spend.
The repositories arrive in [Browse roots](../browse/roots.md).

Two rules sit behind the command. An identity must be **strictly stronger** than anonymous, so
`passkey invite ada --ledger default=read` is refused: signing in would change nothing.
(`default=write` is stronger now that anonymous only reads, and is accepted.) And
a grant name is shared by every passkey and certificate enrolled under it, so writing
different scopes under an existing name is refused unless `--force`, naming each scope the
rewrite would remove and add.

One role is deliberately missing from that grant. `ada` may write `book` through the ledger,
and the grant holds the store's write token for `book`'s graph because the ledger makes its own
writes under the caller's capability. That token is **not** authority to write the graph's
triples directly: gonk's HTTP and QUIC doors refuse a raw store write to a ledger graph, because
that is how an `author` naming somebody else would get in. An identity that really must write
raw (a repair tool, say) is given it by name, with `--ledger-graph book`, which the
[QUIC chapter](../machines/quic-client.md#writing-the-graph-raw) shows.

### The ceremony

<!-- transcript: manual — a passkey is created by a browser and an authenticator (Touch ID, a security key, a phone), which a check cannot be -->
```console
$ open "http://localhost:1070/#invite=…"
```

Open the link the invite printed, in a browser on the machine gonk runs on:

1. A panel, *Create a passkey for this server*, asks for a label (`laptop Touch ID`, say).
2. **Create passkey** brings up the browser's own passkey sheet. Approve it. gonk enrolls the
   credential's public key under the grant `ada`, and the page says so and asks you to sign in.
3. **Sign in with passkey**, in the header, and approve a second time. The page reloads
   signed in. By default, the session ends when you sign out, after twelve hours, or after
   sixty minutes with no request using that session.

Each request answers only for the session named by its cookie. If a request carries two
`gonk_session` cookies, gonk treats it as signed in as nobody, even if one cookie is valid; clear
the duplicate cookie and sign in again. Each passkey keeps at most 16 sessions; opening another
ends its least recently used session (oldest sign-in breaks a tie). Older installations may
have more than 16 until that passkey next signs in.

A restart does not sign anyone out (gonk PR 309). gonk keeps each live session in
`.config/ikigai/gonk/sessions.json`: the SHA-256 of its token, never the token itself, with its
principal, its grant, and when it was issued, last used and ends. The file is readable by gonk's
user only, and a restarted gonk loads the sessions that have not ended, with their idle clock and
their end carried over, so a session that idled out while gonk was down is refused. Signing out
still ends a session, in the file too, and `passkey logout --all` and `passkey revoke` end a
passkey's sessions even when run while gonk is stopped. The same cookie, after gonk has stopped and started
again:

<!-- transcript: manual — the session comes from a passkey ceremony, which needs a browser and an authenticator; checked by hand over Chrome's virtual authenticator for ledger #3875 -->
```console
$ curl -s -b 'gonk_session=…' http://localhost:1070/auth/session
{"label":"laptop Touch ID","person":{"iri":"urn:iki:gonk:person:id:…","label":"ada"},"grant":"ada","grants":["ada"],"scopes":[…],"seconds":…,"writeSeconds":…,"restore":[…],"proofNonce":"…"}
```

The page you reload says *Signed in as laptop Touch ID (grant ada)*, as it did before the restart.

The server sets the session cookie itself, in its answer to the sign-in:
`Set-Cookie: gonk_session=…; HttpOnly; SameSite=Strict`. `HttpOnly` means no script, gonk's own
included, can read it, so a script injected into a page cannot steal the session. (Since gonk PR
394; before it, gonk's page script wrote the cookie.) The sign-in's answer names the session only
by `sessionId`, the SHA-256 of its token, which authorizes nothing (gonk PR 452), so the token
itself is in no response body.

The second click is deliberate: when the creation sheet closes it still holds the window's
focus, and a browser refuses a sign-in prompt from a page without it. The invite is
single-use and expires; gonk stores only its hash, and it is the whole trust anchor of the
registration, so no attestation is parsed. After signing in, `/l/book` is a ledger page
rather than a refusal, and every write `ada` makes carries her passkey as its author.

<a id="a-signed-in-write-comes-from-the-browser-that-signed-in"></a>

### Writes come from the browser that signed in

**A session writes only from the browser that opened it** (gonk PRs 450, 452 and 456). At the
sign-in, the page's script makes a key pair that the browser will not let any script export, and
gonk binds its public half to the session. Every write the page sends is signed with that key,
over a single-use nonce from gonk; that is the `proofNonce` in the answer above. The cookie on its
own is therefore a reader:

- **Copied cookies read but never write.** Sent from `curl` or another browser, a cookie reads
  what the session may read, except the Dashboard's Cache tab. Every write it carries is refused,
  because no signature comes with it.
- **The Cache tab is proof-bound too** (gonk PR 468). It names what other callers have read, so
  its scope, `urn:cap:kernel:inspect`, is kept only by a signed request. Opened by navigation, the
  tab shows a note and no readout; the readout appears when the page's own script asks for the
  panel, signed like a write. Unlike every other tab, it never answers the cookie alone
  ([The Dashboard](dashboard.md#cache)).
- **Session tokens in a request body are refused over HTTP.** The session, sign-out and add-grant
  requests answer `403` with a sentence that names the cookie, whether or not a cookie came too.
  Only the owner's Unix socket still takes a token in the body.
- **Scripts write with a certificate.** A script reaches gonk as a QUIC client ([A QUIC
  client](../machines/quic-client.md)) or at the owner's socket ([Over the
  socket](../agent/socket.md)), never with a person's cookie. Every scripted write in this book does.
- **Forms need the page's script.** With script turned off you can read every page but the
  Cache tab, and a form that changes anything does not save; each page says so in a note above
  its content.

The refusal of a body token, here from a shell with no session at all:

<!-- transcript: run -->
```console
$ curl -s -w '\n%{http_code}\n' -X POST --data-binary 'a-token-copied-from-somewhere' http://localhost:1070/auth/session
denied: `session` over HTTP takes no session token in its body: the session is the `gonk_session` cookie your browser holds since it signed in, which this request sends when it comes from that browser. Sign in again if it has none; a token in the body is answered only on the owner's Unix socket
403
```

**Upgrading from an older gonk** (before ledger-v0.26.3) changes one file and one click. On its
first start, gonk migrates `gonk/sessions.json` to the new format once, and keeps the old file
beside it as `sessions.json.format-1.bak`. A browser session opened before the upgrade has no key
bound, so it still reads but saves nothing. Click **Reopen writes with passkey** in the page's
header and approve with the same passkey: the page binds a key, and its writes save again.

### Write lapses; reading goes on

A session's write does not last as long as the session. Twelve hours after the sign-in (or at
`gonk.http.session_max_hours`, if that is shorter) the session keeps only its read scopes, the
`urn:cap:…:read:…` ones: `ada` can still open `/l/book`, and can no longer file, claim or comment
there. Reading goes on until the session's own end, `gonk.http.session_max_hours` after the sign-in
(12 by default, 1 to 720), or the idle bound. A grant with no read scope ends at the twelve hours,
as every session did before (gonk PR 405). Both bounds count from the sign-in, and using the
session never moves them: an open page polls, so a bound that slid with use would keep write alive
in any forgotten tab, and for a stolen cookie that polls. `/auth/session` answers `writeSeconds`,
the write left (0 once it has lapsed, and for a grant that only reads), and `restore`, the scopes a
fresh sign-in gives back.

Getting write back does not need a sign-out. Confirming with the **same** passkey (the page asks
for a fresh assertion, user verification required) replaces only the session it names with one
of fresh bounds; the passkey's other sessions are left as they are, and the access log records
`op=reassert` (gonk PR 406). Another passkey cannot do it: the assertion is pinned to the
session's own credential. While write is closed, gonk's pages say so with their controls: every
form that writes carries `data-ui-write`, and ikigai-ui 0.5.3's shell grays those out until write
reopens (gonk PR 407). Reading controls stay as they are.

<!-- transcript: manual — writeSeconds and the gray controls need a passkey session, which only a browser and an authenticator make; the anonymous answer is below -->
```console
$ curl -s -b 'gonk_session=…' http://localhost:1070/auth/session
```

A signed-out page checks its session with `GET /auth/session` (gonk PR 444). Without a session,
the endpoint answers an empty object, which the shell reads as nothing to change:

<!-- transcript: run -->
```console
$ curl -s http://localhost:1070/auth/session
{}
```

### Extra scopes and adding a grant

`passkey invite` also accepts repeatable `--scope <urn>` for tokens no role flag names (gonk
PR 348). They join the role tokens in one grant write, with duplicates stored once. A scope
must be a valid, permitted `urn:cap:` token; malformed values, owner tokens, door markers and
broad `exec:*` or `net:*` tokens are refused before anything is written. For example, a face
that reads a mounted socket peer needs its read token and `urn:cap:net:localhost`:

<!-- transcript: run -->
```console
$ ikigai-gonk passkey invite metrics --ledger book=read --scope urn:cap:metrics:read --scope urn:cap:net:localhost --port 1070 --config-home "$PWD/.config/ikigai"
passkey invite for `metrics` — grant `metrics` (5 scopes) in …/.config/ikigai/gonk/grants.json
  valid for 30 minutes, once
  open  http://localhost:1070/#invite=…
  in a browser on this machine (localhost, not 127.0.0.1); the passkey is enrolled in …/.config/ikigai/gonk/clients.json
```

With `--force`, the grant becomes exactly the role flags plus the `--scope` values, including
narrowing: leaving an old scope off removes it. Rewriting a shared grant affects every identity
using it. To widen just one enrolled passkey, the owner instead runs `ikigai-gonk passkey grant
add <label> <grant> --config-home <config home>` (or selects it with `--credential <id>`).
The grant must already exist with scopes and the passkey must not already hold it. The command
changes that passkey alone, records `PasskeyGrantAdded` with `by=owner`, and leaves its live
sessions signed in; their next request sees the union of its grants (gonk PR 349).
`passkey list` shows the grants, their scopes and the addition. `passkey grant remove` removes
one grant; removing the last is refused, so use `passkey revoke` to remove the passkey.

An invite redeemed while signed in can instead add its grant to that passkey after a fresh
passkey assertion, or create a new passkey. On the add path, gonk ends **all old sessions before
writing the wider grant**, then opens one new session from the assertion (gonk PR 352). An old
cookie cannot read the wider grant in between. If recording the widening fails, the grant change
is undone and the passkey stays signed out; sign in again. Owner `grant add` deliberately keeps
sessions; the owner can end them with `passkey logout --all`.

### One person, several devices

A passkey lives on one device: the laptop's Touch ID cannot sign in from a phone. Since gonk
ledger-v0.25.1 (gonk PR 431) a passkey names a **person**, and the person holds the grants, so
every passkey of one person signs in with the same authority, and a write, a claim or a dispatcher
cursor made from any of them is that person's. `gonk/clients.json` keeps a `people` section beside
`passkeys`: each person is `urn:iki:gonk:person:id:<id>`, with a label and the grant list, and each
passkey names its `person`. A signed-in write carries the person's IRI as its author, and the page
shows the person's current label. `passkey list` prints each passkey's person. Since
ledger-v0.27.2 (gonk PR 476), `/auth/session` names it too, as `person` with its IRI and label, so a
page can tell its viewer's own items from a second device; the field grants nothing.

A second device joins a person that exists, so it starts from a passkey already enrolled, which
takes a browser and an authenticator ([the ceremony](#the-ceremony)). Say the passkey `ada`
enrolled above is the laptop's. The owner makes an invite for the phone:

<!-- transcript: manual — a person exists once a passkey is enrolled, which takes a browser and an authenticator -->
```console
$ ikigai-gonk passkey invite --person ada --port 1070 --config-home "$PWD/.config/ikigai"
```

The link it prints enrolls a passkey that names `ada`'s person and holds her grants from its first
request. It writes no grant, and it cannot be redeemed to widen a passkey already signed in. Open
it on the second device, as in [the ceremony](#the-ceremony). A phone is not on this machine, so it
reaches gonk through a TLS proxy and the public origin ([below](#a-phone-through-a-tls-proxy-the-public-origin)).

An invite for a person who does not exist is refused before anything is written. `ada` has an invite and no passkey yet, so this page has no person to invite for; any label shows the refusal:

<!-- transcript: run; exit 1 -->
```console
$ ikigai-gonk passkey invite --person grace --port 1070 --config-home "$PWD/.config/ikigai"
ikigai-gonk: no person is labeled `grace` — `ikigai-gonk passkey list` shows who there is
```

If you already enrolled two passkeys of your own as two people (one per device, before people
existed, or by two invites), put them on one person with `passkey attach`. Name the passkey to move
by its label, or by `--credential <id>`, and the person to move it to:

<!-- transcript: manual — it moves an enrolled passkey, which takes a browser and an authenticator to make -->
```console
$ ikigai-gonk passkey attach "phone" --person "laptop Touch ID" --config-home "$PWD/.config/ikigai"
```

The passkey `phone` then holds that person's grants. The person it named before is kept, so what
was written as that person still reads as its label. Revoking a person's last passkey leaves the
person on record, and nothing can sign in as it. Signing out from a page now ends every device's
session of the person (the button says **Sign out on all devices**).

**The upgrade.** A `clients.json` from before people is migrated the first time the new gonk starts,
or the first time an `ikigai-gonk passkey` command writes it, whichever comes first. Each passkey
gets a person of its own, with its label and grants, and nothing is merged: two passkeys that are
yours stay two people until you `attach` one to the other. The old file is kept as
`gonk/clients.json.before-people`, and a second start changes nothing. Each migrated passkey keeps
a copy of its person's grants, so an older gonk (ledger-v0.18.0 to v0.25.0) still starts and signs
each passkey in with them. gonk's README says what a rollback costs: to roll the file itself back,
stop gonk and copy `gonk/clients.json.before-people` over `gonk/clients.json`, which loses every
enrollment, revocation and grant change made since the upgrade. A claim gonk moved to a person
names the person's IRI, which an older gonk never stamps, so under the older binary its holder
cannot renew or release it until it lapses. At every start gonk moves each live claim held by an
enrolled passkey's IRI to that passkey's person, and since ledger-v0.26.0 (gonk PR 438) the Layers
page's unread marks and feed subscriptions follow the person too.

### A phone through a TLS proxy: the public origin

The HTTP door is plain `http://localhost`, and its passkeys are bound to `localhost`, so a phone
cannot use it. A TLS proxy can: `tailscale serve`, for one, gives this machine an
`https://<host>.<tailnet>.ts.net` address and forwards it to loopback. Since gonk ledger-v0.25.1
(gonk PR 435) gonk can give that proxy a **second loopback listener** of its own, and an origin to
answer as there. Two settings name them, and they come together or not at all. This page starts a
second gonk beside the first to show it, with its own homes, its own port and a public listener on
1072:

<!-- transcript: run -->
```console
$ mkdir -p phone/config
$ printf 'gonk.http.public_origin = "https://box.tail1.ts.net"\ngonk.http.public_bind = "127.0.0.1:1072"\n' > phone/config/config.toml
```

<!-- transcript: serve -->
```console
$ ikigai-gonk --config-home "$PWD/phone/config" --data-home "$PWD/phone/data" --port 1071 --no-quic --no-backup 2>&1 | tee phone.log
ikigai-gonk 0.1.6 — holding the store at …/phone/data/store
…
  http    http://localhost:1071/ — loopback (127.0.0.1:1071); anonymous read: default; 0 passkey(s), sessions 12 h or 60 min idle; anonymous SPARQL budget 1000 ms
  public  https://box.tail1.ts.net/ — loopback 127.0.0.1:1072 for a TLS proxy only (`tailscale serve`); no anonymous grant, `Host` and `Origin` must be this origin, passkeys registered at `box.tail1.ts.net` only, `Secure` session cookie
…
```

The proxy would point at that port and nothing else (`tailscale serve --bg --https=443
http://127.0.0.1:1072`; no proxy runs here). gonk tells proxied traffic apart by the **port** it
arrives on, never by its `Host` header, because behind a loopback proxy every caller is loopback.
So the public listener trusts no caller: it has no anonymous grant at all, `Host` must be the
origin's host, and a write's `Origin` must be the origin. The local listener is unchanged:

<!-- transcript: run -->
```console
$ curl -s http://127.0.0.1:1071/iki/ledger/items
no items match
$ curl -s -H 'Host: box.tail1.ts.net' http://127.0.0.1:1072/iki/ledger/items
denied: capability does not grant `urn:cap:ledger:read:*` (declared by `urn:iki:ledger:items`; any grant under `urn:cap:ledger:read:` satisfies it)
$ curl -s -o /dev/null -w '%{http_code}\n' -H 'Host: localhost' http://127.0.0.1:1072/
421
```

The relying party there is the origin's full host, `box.tail1.ts.net` (never a parent domain:
`ts.net` is a public suffix), and each passkey's stored `rp_id` decides where it may sign in: the
local listener takes only `localhost` passkeys and the public one only passkeys registered at
`box.tail1.ts.net`. The session cookie there carries `Secure`.

**Each listener tells its page where to sign in** (since ledger-v0.26.3, gonk PR 462). A page served
over `https` at a name other than `localhost` asks `/auth/site`, and runs every passkey ceremony
for the relying party the answer names. So at the public origin the header offers **Sign in with
passkey**, and an `#invite=` link opens the **Create passkey** panel, where before the page only
said that passkeys need `localhost`. On the local port the page asks nothing new:

<!-- transcript: run -->
```console
$ curl -s http://localhost:1071/auth/site
{"rpId":"localhost","origin":"http://localhost:1071"}
$ curl -s -H 'Host: box.tail1.ts.net' http://127.0.0.1:1072/auth/site
{"rpId":"box.tail1.ts.net","origin":"https://box.tail1.ts.net"}
```

With a public origin set, `passkey invite` prints two links with the same code, one per origin. A
passkey signs in only at the origin it was made at, so send the public link to a phone:

<!-- transcript: run -->
```console
$ ikigai-gonk passkey invite phone --ledger default=write --port 1071 --config-home "$PWD/phone/config"
passkey invite for `phone` — grant `phone` (7 scopes) in …/phone/config/gonk/grants.json
  valid for 30 minutes, once
  open  http://localhost:1071/#invite=…
  in a browser on this machine (localhost, not 127.0.0.1); the passkey is enrolled in …/phone/config/gonk/clients.json
  or    https://box.tail1.ts.net/#invite=…
  (the public link enrolls a passkey for https://box.tail1.ts.net, the local one for localhost; each signs in only where it was made)
```

A phone's passkey usually joins a person who already signs in on the laptop:
`ikigai-gonk passkey invite --person <person>` prints the same two links, and once the phone opens
the public one, its writes, claims and cursors are that person's.

A malformed or non-`https://` origin, a bind that is not loopback or is the HTTP door's own port,
or one setting without the other stops gonk at start with a sentence saying why. gonk does not
terminate TLS itself. The rest of the page uses the first gonk; stop the second with Ctrl-C in its
terminal whenever you like.

### What an upgrade still needs

A newer gonk upgrades an older install's files where it safely can, as the people migration above
does. Two steps it never takes on its own, because they change what someone holds or what the
ledger says: adding to a grant the tokens its roles mint now, and rewriting findings that name a
file the old way. Since gonk ledger-v0.25.1 (gonk PR 433) gonk plans both read-only when it starts,
prints one line per plan that found something, each naming the exact command that makes the change,
and keeps the answer at `urn:iki:gonk:upgrade:status`. A fresh install has nothing to do, so its
banner printed no such line, and the resource says so:

<!-- transcript: run -->
```console
$ ikigai --connect "$PWD/.ikigai/gonk.sock" -c 'source urn:iki:gonk:upgrade:status'
Upgrade: nothing to do; this install matches a fresh one.
[uncacheable]
```

The resource plans again at each read, so it says what is left after you run a command. To see a
plan find something, put back by hand a grant as an older gonk wrote it. Before `ikigai-ledger`
0.23, a reader of `default` held two tokens and not the session graph's read:

<!-- transcript: run -->
```console
$ jq '. + {"old-reader": ["urn:cap:ledger:read:default", "urn:cap:store:read:graph:urn:iki:ledger:graph:default"]}' .config/ikigai/gonk/grants.json > grants.new && mv grants.new .config/ikigai/gonk/grants.json
$ ikigai --connect "$PWD/.ikigai/gonk.sock" -c 'source urn:iki:gonk:upgrade:status'
upgrade: 1 grant(s) lack 1 token(s) their ledger roles mint now (old-reader), so the requests those tokens allow are refused; add them with `ikigai-gonk client refresh --config-home …/.config/ikigai --write` (without --write it lists them)
[uncacheable]
```

That is the line a start prints too, prefixed `ikigai-gonk: upgrade:`. Run what it names, and the
plan is empty again:

<!-- transcript: run -->
```console
$ ikigai-gonk client refresh --config-home "$PWD/.config/ikigai" --write
grants: …/.config/ikigai/gonk/grants.json
grant `ada`: nothing to add
  ledger book  write
grant `metrics`: nothing to add
  ledger book  read
grant `old-reader`: 1 token to add
  ledger default  read
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default:session
total: added 1 token(s) to 1 of 3 grant(s); nothing removed
wrote …/.config/ikigai/gonk/grants.json
backup …/.config/ikigai/gonk/grants.json.bak-…-refresh
…
$ ikigai --connect "$PWD/.ikigai/gonk.sock" -c 'source urn:iki:gonk:upgrade:status'
Upgrade: nothing to do; this install matches a fresh one.
[uncacheable]
```

`client refresh` only adds: it never takes a token away from a grant, and it keeps the old file
beside the new one. Its last lines (cut here) say what else an upgrade from `ikigai-ledger` 0.22
asks of the owner, and that a running gonk needs no restart to read the new grants. Reading the status needs
`urn:cap:gonk:system:read`, the operator's read, which the owner's socket holds.

### The Layers page: a tab per kind

A **layer** is a shared space on a layer host: talk between people and agents, tasks handed
between machines, feeds of announcements (the task layers a ledger can be bound to are in [Remote
workers](../ways/workers.md#claims-renewed-through-a-task-layer), later in the book). `/layers` is
the page where a person reads layer traffic and posts to it, beside the ledgers. It reads and posts
as ONE identity at a layer host's door, which the `gonk.layers.view` line names. This scratch gonk
has none, and its banner says so:

<!-- transcript: run -->
```console
$ grep '^  layers ' gonk.log
  layers  no gonk.layers.view line, so /layers says it is not configured
```

The page is a passkey's, never an anonymous caller's. Reading it, its tabs and their marks needs
`urn:cap:gonk:layers:read`; posting needs `urn:cap:gonk:layers:say`. gonk mints neither for an
anonymous caller, so a signed-out visitor gets the sign-in notice and the grant it needs, on
`/layers` and on every tab's page alike:

<!-- transcript: run -->
```console
$ curl -s http://localhost:1070/layers | grep -o 'Sign in to read the layers\.'
Sign in to read the layers.
$ curl -s http://localhost:1070/layers/kind/task | grep -o '<code>urn:cap:gonk:layers:[a-z]*</code>'
<code>urn:cap:gonk:layers:read</code>
<code>urn:cap:gonk:layers:say</code>
```

Neither is a role flag's, so they go in with `--scope`, as above:

<!-- transcript: run -->
```console
$ ikigai-gonk passkey invite bea --ledger default=read --scope urn:cap:gonk:layers:read --scope urn:cap:gonk:layers:say --port 1070 --config-home "$PWD/.config/ikigai"
passkey invite for `bea` — grant `bea` (5 scopes) in …/.config/ikigai/gonk/grants.json
  valid for 30 minutes, once
  open  http://localhost:1070/#invite=…
  in a browser on this machine (localhost, not 127.0.0.1); the passkey is enrolled in …/.config/ikigai/gonk/clients.json
```

Signed in under that grant, on a gonk whose `gonk.layers.view` names a layer host, the page is a
list of tabs, **one per kind of layer** (gonk PR 424):

- **The kind is the layer's own.** Each layer's definition says what it is for with
  `ik:layerKind`, one concept of the vocabulary's `ik:LayerKinds`: Talk (`talk`), Tasks
  (`task`), Feed (`feed`), Inquiries (`inquiry`) and Join (`join`), in the order
  `ik:LayerKindOrder` lists them. gonk names no kind itself, so a kind the vocabulary adds is a
  tab with no change to gonk. A layer whose definition names no kind is under **Other**, the last
  tab, shown only when such a layer exists.
- **Each tab is a page,** `/layers/kind/{key}`, the key being the concept's `skos:notation`
  (`/layers/kind/task`). The tabs are plain links in a list labeled "Layer kinds", the shown one
  marked as current, so they work without a script and each can be linked and reloaded.
  `/layers` itself shows the first tab with unread entries, else the first.
- **A tab carries a "new" mark** when any of its layers has entries that this viewer (the
  signed-in passkey) has not been shown. What a viewer has seen is kept per layer, in
  `<data home>/layers-view/cursors.json`; opening a layer marks it read. The marks come with the
  header's unread count, one request per open page per poll whatever the number of tabs, and that
  count needs the read token too:

<!-- transcript: run -->
```console
$ curl -s -w '\n%{http_code}\n' 'http://localhost:1070/layers/~/count?kinds=1'
denied: capability does not grant `urn:cap:gonk:layers:read` (declared by `urn:iki:gonk:fragment:layers-count`)
403
```

- **A reader sees only the kinds they can read.** A tab is there only for a kind of which the
  identity reads at least one layer at its door. Another kind has no tab, and once gonk has read
  the door, its page answers `404`.

This chapter's gonk has no layer host, so the tabs themselves are for a browser on a gonk that has
one:

<!-- transcript: manual — the tabs need a layer host and a signed-in passkey, which no check holds -->
```console
$ open http://localhost:1070/layers/kind/task
```

### Changing a grant, and nothing else: `grant set`

`passkey invite` writes a grant and makes a link; `client add` writes one and mints a
certificate. To change what a grant holds and make nothing else, the owner runs `ikigai-gonk grant
set <name>` with the same grant flags (`--ledger`, `--browse`, `--root`, `--script`, `--scope` and
the rest), which resolve to scopes through the same code (gonk PR 410). It writes that one grant in
`grants.json`: no certificate, no bundle, no enrollment, no invite link, and `clients.json` is not
touched. Say `metrics` must also read `default`. The flags are the whole grant, so the two
`--scope` values are named again:

<!-- transcript: run; exit 1 -->
```console
$ ikigai-gonk grant set metrics --ledger book=read --ledger default=read --scope urn:cap:metrics:read --scope urn:cap:net:localhost --config-home "$PWD/.config/ikigai"
ikigai-gonk: grant `metrics` already exists in …/.config/ikigai/gonk/grants.json with different scopes — nothing was written. Replacing it would widen it:
    adds     urn:cap:ledger:read:default
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default:session
Use --force to replace it, which changes every identity enrolled under it
```

The rules are `passkey invite`'s: a new grant is written as it is, an existing one that would
change is refused, naming every scope the write would remove and add, and an unchanged one writes
nothing. `--print` shows the whole list the flags mean, and the change, and writes nothing,
`--force` or not:

<!-- transcript: run -->
```console
$ ikigai-gonk grant set metrics --ledger book=read --ledger default=read --scope urn:cap:metrics:read --scope urn:cap:net:localhost --print --config-home "$PWD/.config/ikigai"
grant set `metrics` --print: no bundle was minted and nothing was written
  grant `metrics` would hold 8 scope(s):
    urn:cap:ledger:read:book
    urn:cap:store:read:graph:urn:iki:ledger:graph:book
    urn:cap:store:read:graph:urn:iki:ledger:graph:book:session
    urn:cap:ledger:read:default
    urn:cap:store:read:graph:urn:iki:ledger:graph:default
    urn:cap:store:read:graph:urn:iki:ledger:graph:default:session
    urn:cap:metrics:read
    urn:cap:net:localhost
  grant `metrics` in …/.config/ikigai/gonk/grants.json holds a different set; writing it would:
    adds     urn:cap:ledger:read:default
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default:session
  refused without --force — every identity enrolled under `metrics` holds the new list from its next call
```

With `--force` the grant is written whole, after `grants.json` is backed up beside itself:

<!-- transcript: run -->
```console
$ ikigai-gonk grant set metrics --ledger book=read --ledger default=read --scope urn:cap:metrics:read --scope urn:cap:net:localhost --force --config-home "$PWD/.config/ikigai"
grant `metrics` (8 scopes) written in …/.config/ikigai/gonk/grants.json
  REPLACED     grant `metrics` (--force) — every identity enrolled under it holds the new list from its next request or connection:
    adds     urn:cap:ledger:read:default
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default:session
  backup       …/.config/ikigai/gonk/grants.json.bak-…-grant-set
  no certificate, bundle, enrollment or invite was made; a running gonk holds the new list from the next request (HTTP) or connection (QUIC), with no restart
$ ls .config/ikigai/gonk | grep grant-set
grants.json.bak-…-grant-set
$ jq '.metrics | length' .config/ikigai/gonk/grants.json
8
```

The backup is named for the UTC moment and for what made it; restoring it is copying it back over
`grants.json`. As with `--force` on an invite, the new list holds for every passkey and
certificate enrolled under the name, from its next request, with no restart. To widen one passkey
and not the name, `passkey grant add` above is still the tool.

## What it wrote down

Each dispatched request gets a `log:Access` entry in a segment under
`.config/ikigai/gonk/log/`. The grammar is `ikigai-log`'s: when the request started, a class,
the resource, a sequence number, then the door's columns. `credential` says how the door
knew the principal; an error has no `bytes`, and an absent query has no `q`.

<!-- transcript: run -->
```console
$ grep ' urn:iki:gonk:act ' .config/ikigai/gonk/log/*.log
… log:Access urn:iki:gonk:act seq=… door=http verb=sink outcome=denied dur=0 principal=anon credential=https://ikigai-rs.dev/ns/log#anonymous needs=urn:cap:store:write:graph:*
… log:Access urn:iki:gonk:act seq=… door=http verb=sink outcome=denied dur=0 principal=anon credential=https://ikigai-rs.dev/ns/log#anonymous
$ grep ' urn:iki:gonk:page:item:default:1 ' .config/ikigai/gonk/log/*.log
… log:Access urn:iki:gonk:page:item:default:1 seq=… door=http verb=source outcome=ok bytes=… dur=… principal=anon credential=https://ikigai-rs.dev/ns/log#anonymous q=as=text/html
… log:Access urn:iki:gonk:page:item:default:1 seq=… door=http verb=source outcome=denied dur=0 principal=anon credential=https://ikigai-rs.dev/ns/log#anonymous
… log:Access urn:iki:gonk:page:item:default:1 seq=… door=http verb=source outcome=ok bytes=… dur=… principal=anon credential=https://ikigai-rs.dev/ns/log#anonymous q=as=text/html
```

Read them with four things in mind:

- **The resource, not the URL, is the subject.** `/l/default/item/1` (asked three times: by
  `curl` as itself, as an image another page loads, and as another page's link) was
  `urn:iki:gonk:page:item:default:1`; the form was `urn:iki:gonk:act`.
- **`principal` is who the door could say was asking.** An anonymous read or write says
  `anon`; a signed-in request names the passkey's IRI. The door mints that identity into the
  request's capability (core's principal scope), which is where the log reads it.
- **`outcome` is the kernel's, not HTTP's.** A refusal the resource makes (the `/l/book`
  page, below) is a line with `outcome=denied`. A refusal at the edge, before the kernel (the
  cross-site form, the foreign `Host`, the loaded image), is a line too, written by the edge
  itself: `outcome=denied dur=0`, under the resource the path would have reached. The second
  `act` line is the cross-site form and the middle item line is the image. The first `act` line
  records the anonymous form post refused at the door, with `needs=` naming the missing scope.
  Probing shows up in the log ([What gonk knew](../machines/doors.md#what-gonk-knew)).
- **`q` is the arguments the request ran with.** An edge refusal ran nothing, so `q` is absent;
  a page that was rendered says `as=text/html`, the representation the door asked the resource
  for. The kernel fills in every default a resource declares before dispatching it (`ikigai-core`
  0.1.104 and later), so a page over a listing carries the listing's defaults too:

<!-- transcript: run -->
```console
$ grep ' urn:iki:gonk:page:ledger:book ' .config/ikigai/gonk/log/*.log
… log:Access urn:iki:gonk:page:ledger:book seq=… door=http verb=source outcome=denied dur=… principal=anon credential=https://ikigai-rs.dev/ns/log#anonymous q=as=text/html&limit=50&offset=0&status=open
```

That is the `/l/book` refusal above: the first fifty open items, as a page, which is what the
page would have shown had the grant reached `book`.

`dur` is milliseconds, so `grep ' dur=[0-9]\{4,\} ' .config/ikigai/gonk/log/*.log` lists every request that took a
second or more. The first page this gonk rendered is usually one of them: it compiled the
stylesheet. Since ledger-v0.27.1 (gonk PR 467) a line that read the store also carries `wait=`,
the milliseconds its store reads queued for a slot, so a slow line says whether it waited behind
other work or did slow work itself. A cached read or a static page writes no `wait=`.

## What you have now

| resource | anonymous, on loopback | signed in as `ada` |
| --- | --- | --- |
| `default` | read | read (anonymous's grant; hers names only `book`) |
| `book` | the sign-in notice | read, write |
| delete, purge | refused | refused: not in her grant |
| the repositories | none | read, once a root is configured |
| a write's author | none | her passkey |

The pages added no authority and no state of their own. The ledger is the graph it was in the
last chapter; a page is a view of it, a form is one of its actions, and an identity is a name
for a list of tokens in `grants.json`. [Checking what you have](checking.md) checks what those
graphs say. Then [The Dashboard](dashboard.md)
reads every ledger at once, and [A lifecycle for your ledger](lifecycle.md) gives a ledger states
of its own. The following part, [An agent's ledger](../agent/socket.md), reaches the ledger from
another process, the way an agent does. (What a signed-out caller sees of a gonk that two teams share is in
[Two teams, one gonk](../teams/two-teams.md#what-a-signed-out-caller-sees).)
