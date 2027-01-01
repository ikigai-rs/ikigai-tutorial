# A ledger of your own

A **ledger** here is a list of work: items you file, comment on, link, claim and close, and
one question it answers as a resource rather than as a sort order — *what should I do next?*
It is the smallest useful thing gonk serves, and everything later in this book files into it,
so it comes first.

You will use the same ledger three times in this chapter, and they are three views of one
thing rather than three things:

1. **in this page**, where a kernel compiled to wasm holds it and every Run is real;
2. **in a kernel of your own**, a few lines of Rust over two published modules; and
3. **served by gonk**, a binary you start, read with `curl` and written to with `ikigai`
   over the owner's socket.

## In the page

Each cell below sends its line to this page's kernel: `ikigai-ledger` over an in-memory
`ikigai-store`, the same composition the Rust half of this chapter builds. The cells share one
ledger, so run them in order; reload the page for an empty one. Where the ledger mints
something — an item's id, a time — the expected output says `…`.

File three items. The first line of a value is the title; `priority` and `labels` are named
arguments.

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:append Write the gonk book'>
<pre class="ikigai-run-expected">#1 urn:iki:ledger:default:item:…
[uncacheable]</pre>
</div>

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:append priority=0 labels=book Pin gonk to a git rev'>
<pre class="ikigai-run-expected">#2 urn:iki:ledger:default:item:…
[uncacheable]</pre>
</div>

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:append priority=1 Check every transcript'>
<pre class="ikigai-run-expected">#3 urn:iki:ledger:default:item:…
[uncacheable]</pre>
</div>

An item has two names. `#2` is a **label** the ledger gives it for people, numbered in filing
order; `urn:iki:ledger:default:item:…` is its **name**, minted once and never reused, and it is
what a link, a comment or another graph refers to. A write is `[uncacheable]`: it changes the
ledger, so there is nothing to keep.

List them:

<div class="ikigai-run" data-cmd='source urn:iki:ledger:items'>
<pre class="ikigai-run-expected">   #3  open    priority 1  Check every transcript
   #2  open    priority 0  Pin gonk to a git rev  [book]
   #1  open    no priority set  Write the gonk book
3 item(s)
[computed]</pre>
</div>

`no priority set` is no priority at all, which is different from a low one (`priority 0` is the
highest). The list is the most recently updated first; it is a listing, not a recommendation. A comment and a link make the next answer
more interesting: `#2` must happen before `#1` can.

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:comment item=2 The rev lives in books/gonk/gonk.rev.'>
<pre class="ikigai-run-expected">commented on #2 (urn:iki:ledger:default:comment:…)
[uncacheable]</pre>
</div>

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:link item=2 type=blocks 1'>
<pre class="ikigai-run-expected">linked #2 blocks #1
[uncacheable]</pre>
</div>

Now ask:

<div class="ikigai-run" data-cmd='source urn:iki:ledger:next'>
<pre class="ikigai-run-expected"> 1.    #2  open    priority 0  Pin gonk to a git rev  [book]
    p0 — priority 0; last updated …
 2.    #3  open    priority 1  Check every transcript
    p1 — priority 1; last updated …
policy: priority-recency (weighs priority, recency, number)
ready: 2   excluded: 1
  not #1: blocked by #2
[uncacheable]</pre>
</div>

That answer is three things a sort order cannot give you. It is a **ready set**: `#1` is not
ranked low, it is *excluded*, and the reason is printed. Each ranked item says **why** it is
where it is. And the policy is **named** — `priority-recency` is one of the ranking policies
the host registered, and `urn:iki:ledger:policy:priority-recency` describes what it weighs.
`next` is a view over the ledger, not a column in it.

Claim `#3`, and close `#2`. A claim needs a holder, because an unattributed claim is
indistinguishable from none; a close takes its reason as the value, recorded as a comment.

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:claim item=3 you'>
<pre class="ikigai-run-expected">#3 claimed by you at epoch 1
[uncacheable]</pre>
</div>

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:close item=2 Pinned.'>
<pre class="ikigai-run-expected">closed #2 (done)
[uncacheable]</pre>
</div>

<div class="ikigai-run" data-cmd='source urn:iki:ledger:next'>
<pre class="ikigai-run-expected"> 1.    #1  open    no priority set  Write the gonk book
    unprioritized — no priority set, so it ranks below every item that has one; last updated …
policy: priority-recency (weighs priority, recency, number)
ready: 1   excluded: 1
  not #3: claimed by you
[uncacheable]</pre>
</div>

Closing `#2` unblocked `#1` without anybody touching `#1`, and `#3` left the ready set because
somebody has it. Nothing told `next` that anything changed. It reads the clock, so it is
**derived again** on every read, from the ledger as it stands. An answer that does not read the
clock, such as one item, is cached, and a write to what it read cuts it. The [ikigai Book's chapter
on dependencies](../../getting-started/golden-threads.html) teaches that.

The ledger also keeps what happened. An item's **history** lists each edit, claim and close it has
had, oldest first, and says what each one changed:

<div class="ikigai-run" data-cmd='source urn:iki:ledger:item:2:history'>
<pre class="ikigai-run-expected">#2: 2 event(s)
…  link blocks urn:iki:ledger:default:item:…
…  closed done
[computed]</pre>
</div>

`ledgers` lists the ledgers there are, with each one's open and total counts. A program reads it
as JSON with `as=application/json` (ikigai-ledger 0.22.0), the same rows the plain face prints,
under the same read checks:

<div class="ikigai-run" data-cmd='source urn:iki:ledger:ledgers as=application/json'>
<pre class="ikigai-run-expected">{"schema":1,"ledgers":[{"name":"default","graph":"urn:iki:ledger:graph:default","open":2,"total":3}]}
[computed]</pre>
</div>

[A lifecycle for your ledger](lifecycle.md), later in this part, shows what more it can hold.

## In a kernel of your own

That page's kernel is a crate in this repository,
[`crates/ledger-host`](https://github.com/ikigai-rs/ikigai-tutorial/tree/main/crates/ledger-host),
and it is short because it writes no endpoint. The ledger owns no bytes: every read it makes
is a SPARQL query at the store's narrow door for one graph, and every write is a SPARQL update
at another. So a host's whole job is to put the two side by side:

```rust,ignore
{{#include ../../../../crates/ledger-host/src/lib.rs:space}}
```

and to give the kernel a clock, because every item, comment and claim is stamped and the
ledger refuses a write it cannot stamp:

```rust,ignore
{{#include ../../../../crates/ledger-host/src/lib.rs:kernel}}
```

The story clock starts at 2026-10-06T09:00:00Z and advances a second each time it is read, so
two items are never filed "at the same instant" and the times a run prints are the times the
next run prints. A real host passes its own clock to `kernel_with_clock`.

Using a resource from Rust is one request, issued: a verb, a name, named arguments. The body of
a Sink is the argument called `content` — the name the REPL and gonk's HTTP door both put a
value or a request body under.

```rust,ignore
{{#include ../../../../crates/ledger-host/src/lib.rs:ask}}
```

Here is the page's walk again, compiled and run by `mdbook test`:

```rust
# extern crate ikigai_core;
# extern crate ledger_host;
use ikigai_core::Verb;
use ledger_host::{ask, kernel};

let ledger = kernel();
let file = |text: &str, args: &[(&str, &str)]| {
    let mut all = vec![("content", text)];
    all.extend_from_slice(args);
    ask(&ledger, Verb::Sink, "urn:iki:ledger:append", &all).unwrap()
};

assert!(file("Write the gonk book", &[]).starts_with("#1 urn:iki:ledger:default:item:"));
file("Pin gonk to a git rev", &[("priority", "0"), ("labels", "book")]);
file("Check every transcript", &[("priority", "1")]);

ask(&ledger, Verb::Sink, "urn:iki:ledger:link",
    &[("item", "2"), ("type", "blocks"), ("content", "1")]).unwrap();

let next = ask(&ledger, Verb::Source, "urn:iki:ledger:next", &[]).unwrap();
assert!(next.contains("not #1: blocked by #2"), "{next}");

ask(&ledger, Verb::Sink, "urn:iki:ledger:claim",
    &[("item", "3"), ("content", "you")]).unwrap();
ask(&ledger, Verb::Sink, "urn:iki:ledger:close",
    &[("item", "2"), ("content", "Pinned.")]).unwrap();

let next = ask(&ledger, Verb::Source, "urn:iki:ledger:next", &[]).unwrap();
assert!(next.contains("ready: 1"), "{next}");
assert!(next.contains("not #3: claimed by you"), "{next}");
```

### Whose ledger

Every request above ran as **root**, which a host may do for itself. A caller is given less.
The ledger gates each action by the ledger's name, and — because it asks the store under the
*caller's* capability, never its own — the caller also needs the store's grant for that
ledger's graph. Four tokens make a writer of one ledger:

```rust,ignore
{{#include ../../../../crates/ledger-host/src/lib.rs:grant}}
```

and those four reach that ledger and no other. A ledger is named in the resource's IRI
(`urn:iki:ledger:book:append`), not passed as an argument, precisely so that a capability can
bind to it:

```rust
# extern crate ikigai_core;
# extern crate ledger_host;
use ikigai_core::{Error, Verb};
use ledger_host::{ask_as, kernel, write_grant};

let ledger = kernel();
let book = write_grant("book");

let filed = ask_as(&ledger, &book, Verb::Sink, "urn:iki:ledger:book:append",
                   &[("content", "Mine")]).unwrap();
assert!(filed.starts_with("book#1 "), "{filed}");

let refused = ask_as(&ledger, &book, Verb::Sink, "urn:iki:ledger:append",
                     &[("content", "Not mine")]);
assert!(matches!(refused, Err(Error::Denied(_))));
```

A named ledger spells its labels with its name (`book#1`), so two ledgers' `#1`s cannot be
confused in one sentence. The ledger called `default` is the one whose name may be left out.
[Two teams, one gonk](../teams/two-teams.md) gives two teams a named ledger each, in one gonk,
and shows what each team's grant does and does not reach.

## Served by gonk

gonk is that same composition in a process that keeps it: a durable store on disk instead of
an in-memory one, and doors for other processes to reach it by. Install it at the revision
this book pins (see [Which gonk](../introduction.md#which-gonk)), then start one **of your
own** in an empty directory, with its two homes inside that directory:

<!-- transcript: serve -->
```console
$ ikigai-gonk --config-home "$PWD/.config/ikigai" --data-home "$PWD/.ikigai" --port 1070 --no-quic --no-backup
ikigai-gonk 0.1.6 — holding the store at …/.ikigai/store
  instance … — new at every start; open pages compare it
  search  word index of every ledger's titles, bodies and comments at …/.ikigai/store/text-index — … on disk now; derived, so it is rebuilt in the background after an unclean shutdown (searches scan until it is ready)
  http    http://localhost:1070/ — loopback (127.0.0.1:1070); anonymous read: default; 0 passkey(s), sessions 12 h or 60 min idle; anonymous SPARQL budget 1000 ms
…
  socket  …/.ikigai/gonk.sock — owner only
  quic    off (--no-quic)
…
```

⚠ **The two homes are the point of that line.** gonk keeps its files in two places. The
**config home** (`~/.config/ikigai` unless told otherwise) holds `config.toml` and gonk's
`gonk/` directory of clients, grants and certificates; the **data home** (`~/.ikigai`) holds the
store, the socket, backups and the review queue. `--config-home` and `--data-home` move them,
so this gonk keeps everything in the directory you started it in. Started without them, it
would open — or, if one is running, be refused by — the store a real gonk on your machine holds.
(`--store` names the dataset's directory outright, and `--socket` the socket, when only one of
them should move.) The paths are written with `$PWD` so they mean the same directory in every
command on the page. gonk makes a relative home absolute from the directory it started in (since
gonk PR 106, ledger #918; before it, a relative home reached the banner's `mount` line
relative), but it leaves a `--socket` as given, because a Unix socket's path must fit in 104
bytes.
Port 1070 keeps it off a real gonk's 1062; `--no-quic` and `--no-backup` keep it from opening a
network door or writing archives this chapter does not need.

The banner is the server describing itself, a line per door and per family it did or did not
compose. Leave it running and open another terminal in the **same directory**. Every ledger
resource is reachable over HTTP by a mechanical mapping: the path's segments become the name, the method the verb, query
parameters the arguments, and the body the content. Read the ledger that way, and try to file
into it:

<!-- transcript: run -->
```console
$ curl -s http://127.0.0.1:1070/iki/ledger/items
no items match
$ curl -s -X POST --data-binary 'Write the gonk book' http://127.0.0.1:1070/iki/ledger/append
denied: capability does not grant `urn:cap:ledger:write:*` (declared by `urn:iki:ledger:append`; any grant under `urn:cap:ledger:write:` satisfies it)
```

The read is answered and the write is refused, which is what the banner's `anonymous read:
default` said. An anonymous caller on loopback may read the ledgers gonk is configured to serve
that way and write nothing: any process on this machine can reach that door, and an item filed by
any of them could become instructions for an unattended worker that reads the ledger (gonk PR 186,
ledger #1687; before it the same `curl` filed the item). Filing takes an identity, and the
simplest one is yours: the **socket** in the banner's `socket` line, which only the user who
started gonk can open. `ikigai`, the command-line host, reaches it; install it beside gonk at the
version this book pins ([Which gonk](../introduction.md#which-gonk)). `--mount` grafts gonk's
socket into its namespace under a prefix, so `urn:gk:iki:ledger:append` here is gonk's
`urn:iki:ledger:append` ([Over the socket](../agent/socket.md) is the chapter on it):

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:append Write the gonk book' -c 'sink urn:gk:iki:ledger:append priority=0 labels=book Pin gonk to a git rev' -c 'sink urn:gk:iki:ledger:append priority=1 Check every transcript'
#1 urn:iki:ledger:default:item:…
[uncacheable]
#2 urn:iki:ledger:default:item:…
[uncacheable]
#3 urn:iki:ledger:default:item:…
[uncacheable]
— batch: 3 commands · request outcomes: 3 uncacheable
$ curl -s http://127.0.0.1:1070/iki/ledger/items
   #3  open    priority 1  Check every transcript
   #2  open    priority 0  Pin gonk to a git rev  [book]
   #1  open    no priority set  Write the gonk book
3 item(s)
```

The same answers as the page's, from a different host: filed over the socket, read back over
HTTP. Link, claim and close the same way, and ask:

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:link item=2 type=blocks 1' -c 'sink urn:gk:iki:ledger:claim item=3 you' -c 'sink urn:gk:iki:ledger:close item=2 Pinned.'
linked #2 blocks #1
[uncacheable]
#3 claimed by you at epoch 1
[uncacheable]
closed #2 (done)
[uncacheable]
— batch: 3 commands · request outcomes: 3 uncacheable
$ curl -s http://127.0.0.1:1070/iki/ledger/next
 1.    #1  open    no priority set  Write the gonk book
    unprioritized — no priority set, so it ranks below every item that has one; last updated …
policy: priority-recency (weighs priority, recency, number)
ready: 1   excluded: 1
  not #3: claimed by you
```

### Polling for a change

An agent can poll a ledger's revision before fetching its listing. This request reads the
current token from the running gonk; the substitution hides its process-specific value:

<!-- transcript: run -->
```console
$ curl -s http://127.0.0.1:1070/l/default/rev | sed -E 's/data-rev="[^"]+"/data-rev="TOKEN"/'
<span class="page-rev" data-rev="TOKEN" data-every="15" hidden=""></span>
$ curl -s http://127.0.0.1:1070/rev/ledgers | sed -E 's/(data-rev="default=)[^"]+/\1TOKEN/'
<span class="page-rev" data-rev="default=TOKEN" data-every="15" hidden=""></span>
```

A write moves only its own ledger's token. This block saves the `default` token, files one
item into a different ledger, `queue`, and reads `default` again; then it renews the claim on
`#3` (a claim by the same claimant is a renewal, which writes to `default`) and reads `default`
once more. It prints whether each read changed, so the output does not depend on a token's
value. (The `queue` ledger does not exist yet; the append creates it as item 1, and the next
sections build on it.) The anonymous HTTP reader may read only `default`, so this page compares
`default` before and after each write. `/l/queue/rev` answers a caller allowed to read `queue`;
here it refuses (`403`), and the socket does not bind the token:

<!-- transcript: run -->
```console
$ d1=$(curl -s http://127.0.0.1:1070/l/default/rev); ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:queue:append Poll marker' >/dev/null 2>&1; d2=$(curl -s http://127.0.0.1:1070/l/default/rev); [ "$d1" = "$d2" ] && echo 'after a write to queue: default unchanged' || echo 'after a write to queue: default changed'
after a write to queue: default unchanged
$ d2=$(curl -s http://127.0.0.1:1070/l/default/rev); ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:claim item=3 you' >/dev/null 2>&1; d3=$(curl -s http://127.0.0.1:1070/l/default/rev); [ "$d2" = "$d3" ] && echo 'after a write to default: default unchanged' || echo 'after a write to default: default changed'
after a write to default: default changed
$ curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:1070/l/queue/rev
403
```

Keep the actual `data-rev` value and compare it for equality on the next poll. Fetch the
listing on the first look and again only when the token changes. `/l/{ledger}/rev` and
`/rev/ledgers` answer from memory without querying the store; the latter joins the tokens of
the ledgers the caller may read. An ordinary ledger write moves that ledger's token, not the
others. A restart, store-wide update or load, or a dropped listener event can move every token,
so treat a change as a reason to look again, not as a count of writes.

### Narrowing the next item

A worker can ask `next kind=…` for its own kind of work. Filters for `kind`, `labels`,
`without`, `about`, and search run in the store first, so a queue ledger that keeps many open
items of other kinds does not slow it. The store-first read applies when the filter admits at
most 500 open items; above that, `next` reads the whole ledger and gives the same answer. A
narrowed `next` ignores a `blocks` cycle, or a cycle through a ready condition, that no matching
item is upstream or downstream of or waits for, even when that cycle sits in the same connected
graph. A plain `next` refuses over any cycle. `excluded=all` (the default) returns excluded
items and reasons; `excluded=count` returns counts per reason, and `excluded=none` leaves those
details out. Choose the detail the worker needs. At this pin, `next` does not accept `parent`,
even though `items` does.

Try the filter in a separate ledger, so the first ledger's examples stay in place. The JSON
answer names only the task, not the item of another kind:

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:queue:append kind=urn:example:Task Inspect deployment' -c 'sink urn:gk:iki:ledger:queue:append kind=urn:example:Other Other work'
queue#2 urn:iki:ledger:queue:item:…
[uncacheable]
queue#3 urn:iki:ledger:queue:item:…
[uncacheable]
— batch: 2 commands · request outcomes: 2 uncacheable
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'source urn:gk:iki:ledger:queue:next kind=urn:example:Task excluded=none as=application/json' 2>/dev/null | jq -c '{ready, numbers: [.ranking[].item.number]}'
{"ready":1,"numbers":[2]}
```

To see the cycle rule, file two more items of the other kind and make them block each other.
The narrowed `next` still answers with the task; a plain `next` on the same ledger refuses and
names the cycle:

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:queue:append kind=urn:example:Other Cycle A' -c 'sink urn:gk:iki:ledger:queue:append kind=urn:example:Other Cycle B' -c 'sink urn:gk:iki:ledger:queue:link item=4 type=blocks 5' -c 'sink urn:gk:iki:ledger:queue:link item=5 type=blocks 4'
queue#4 urn:iki:ledger:queue:item:…
[uncacheable]
queue#5 urn:iki:ledger:queue:item:…
[uncacheable]
linked queue#4 blocks queue#5
[uncacheable]
linked queue#5 blocks queue#4
[uncacheable]
— batch: 4 commands · request outcomes: 4 uncacheable
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'source urn:gk:iki:ledger:queue:next kind=urn:example:Task excluded=none as=application/json' 2>/dev/null | jq -c '{ready, numbers: [.ranking[].item.number]}'
{"ready":1,"numbers":[2]}
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'source urn:gk:iki:ledger:queue:next' 2>&1
error: endpoint error: the `blocks` graph has a cycle and the ready set cannot be computed: queue#4 → queue#5 → queue#4. Refusing rather than answering "nothing is ready", which is indistinguishable from a finished backlog. Break it with `delete urn:iki:ledger:queue:link item=<a> content=<b> type=blocks`.
```

### Revisiting deferred work

A deferred item can carry a date for a later review. `items deferred=due` takes an explicit
`as_of` date and lists open deferred items due on or before it; it does not resume them.
Defer the other item and ask on its review date:

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:queue:defer item=3 revisit_by=2027-01-10 Waiting for input'
queue#3 deferred, to revisit by 2027-01-10
[uncacheable]
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'source urn:gk:iki:ledger:queue:items deferred=due as_of=2027-01-10 as=application/json' 2>/dev/null | jq -c '[.items[].number]'
[3]
```

### Finding items

`items` looks in titles unless told otherwise. `match=` names the fields to look in, any of
`title`, `body` and `comments`, and `text=` is one substring to find there. Give two items a
comment each, then find the closed one by what its close said (since gonk ledger-v0.24.0,
`ikigai-ledger` 0.24.0):

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:comment item=1 One rule: every command on a page is a transcript CI runs.' -c 'sink urn:gk:iki:ledger:comment item=3 Line the columns up with a ruler.'
commented on #1 (urn:iki:ledger:default:comment:…)

[uncacheable]
commented on #3 (urn:iki:ledger:default:comment:…)

[uncacheable]
— batch: 2 commands · request outcomes: 2 uncacheable
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?status=all&text=pinned&match=comments'
   #2  closed  priority 0  Pin gonk to a git rev  [book]  (done)
  #2 matched in a comment: Pinned.

1 item(s)
```

The line under the item says where it matched. A title match needs no such line, because the
item's own line shows the title.

`search=` takes several words, separated by spaces (`%20` in an address). Every word must match,
and each may match in a different field. With `search_mode=any`, one word is enough:

<!-- transcript: run -->
```console
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?search=gonk%20transcript&match=title,comments'
   #1  open    no priority set  Write the gonk book
  #1 matched in a comment: One rule: every command on a page is a transcript CI runs.

1 item(s)
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?search=gonk%20transcript&match=title,comments&search_mode=any'
   #3  open    priority 1  Check every transcript  claimed:you
   #1  open    no priority set  Write the gonk book
  #1 matched in a comment: One rule: every command on a page is a transcript CI runs.

2 item(s)
```

`#1` has `gonk` in its title and `transcript` in a comment, so it passes the search for both words.
`#3` has only `transcript`, so `any` adds it. `#2` holds `gonk` too, but it is closed, and `items`
lists open items unless `status=` says otherwise.

A word matches inside a longer one, so `rule` finds `ruler`. `whole_word=true` matches only at
word boundaries. A term is matched as written and never read as a pattern, so `c++` and `a.b`
mean those characters:

<!-- transcript: run -->
```console
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?search=rule&match=title,comments'
   #3  open    priority 1  Check every transcript  claimed:you
  #3 matched in a comment: Line the columns up with a ruler.
   #1  open    no priority set  Write the gonk book
  #1 matched in a comment: One rule: every command on a page is a transcrip…

2 item(s)
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?search=rule&match=title,comments&whole_word=true'
   #1  open    no priority set  Write the gonk book
  #1 matched in a comment: One rule: every command on a page is a transcrip…

1 item(s)
```

An excerpt is cut at 40 characters on each side of the first hit, with `…` where it was cut.
`count` and `next` take the same search inputs.

An item's **body** is what follows its title after a blank line, and `body` in `match=` looks
there. `phrase=` wants its words next to each other, in order, inside one title, body or comment
(since gonk ledger-v0.26.0, `ikigai-ledger` 0.26). Case does not matter, and punctuation only
separates words. File an item with a body (a pipe is where `append`'s content lands), then look for
a phrase in titles, bodies and comments at once:

<!-- transcript: run -->
```console
$ printf 'Print the book\n\nThe printer wants every page as one PDF.\n' | ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:append'
#4 urn:iki:ledger:default:item:…
[uncacheable]
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?phrase=every%20page&match=title,body,comments'
   #4  open    no priority set  Print the book
  #4 matched in the body: The printer wants every page as one PDF.

1 item(s)
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?phrase=every%20command&match=title,body,comments'
   #1  open    no priority set  Write the gonk book
  #1 matched in a comment: One rule: every command on a page is a transcript CI runs.

1 item(s)
```

Each row says where it matched: `#4` in its body, `#1` in a comment. `every command` finds `#1`
and not the `page` item, because the two words must stand side by side. gonk keeps a word index of
each ledger's titles, bodies and comments in the store (on by default; `gonk.store.text_index =
false` turns it off), so whole-word and phrase searches check fewer candidates; the rows are the
same with the index off. [The ledger in a browser](browser.md#most-relevant-first) ranks a search
by it.

A write retried after a dropped connection should not land twice. `comment`, `note`, `decision`,
`close`, `reopen`, `defer`, a claim's release and a state move take `idempotency-key=`, one token
per attempt: a repeat under the same token, from the same caller, within 24 hours, gets the first
answer again, byte for byte, and writes nothing (`ikigai-ledger` 0.25). The same token with any
other argument changed is refused. Send one comment twice under one token:

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:comment item=3 idempotency-key=try-1 Columns lined up.' -c 'sink urn:gk:iki:ledger:comment item=3 idempotency-key=try-1 Columns lined up.'
commented on #3 (urn:iki:ledger:default:comment:…)

[uncacheable]
commented on #3 (urn:iki:ledger:default:comment:…)

[uncacheable]
— batch: 2 commands · request outcomes: 2 uncacheable
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?text=lined&match=comments&as=application/json' | jq '[.items[].comments[] | select(tostring | contains("Columns lined up."))] | length'
1
```

Both answers name the same comment, and `#3` holds it once.

A **decision** is a comment that says who decided and when: `decision` takes `item=`,
`decided-by=` (an IRI, which may name a group) and `decided-at=` (a time with its zone, and not
later than the ledger's clock). The item page shows both, marked `(claimed)`, and the JSON marks
each `"claimed"`, because the filer asserts them; the comment's own author and time still record
who filed it and when (`ikigai-ledger` 0.26):

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'sink urn:gk:iki:ledger:decision item=1 decided-by=urn:iki:team:book decided-at=2026-11-01T18:30:00Z Every command on a page is a transcript.'
recorded decision on #1 (urn:iki:ledger:default:comment:…)

[uncacheable]
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?as=application/json' | jq -c '.items[] | select(.number == 1) | .comments[] | select(.kind == "decision") | {kind, decided_by, decided_by_status, decided_at, decided_at_status}'
{"kind":"decision","decided_by":"urn:iki:team:book","decided_by_status":"claimed","decided_at":"2026-11-01T18:30:00Z","decided_at_status":"claimed"}
```

A face that draws a list of items rarely shows their bodies or comments, and in JSON those can be
most of the document. `omit=` leaves any of `body`, `comments` and `attribution` out of each row.
Each row says what it left out in `omitted`. A row read with a search still says where it
matched, in `matches`, even when it leaves out the text that matched:

<!-- transcript: run -->
```console
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?search=ruler&match=comments&omit=body,comments&as=application/json' | jq -c '.items[] | {number, comments, omitted, matches}'
{"number":3,"comments":[],"omitted":["body","comments"],"matches":[{"field":"comments","excerpt":"Line the columns up with a ruler."}]}
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?comments=none&as=application/json' | jq -c '.items[] | {number, comments, omitted}'
{"number":1,"comments":[],"omitted":["comments"]}
{"number":3,"comments":[],"omitted":["comments"]}
{"number":4,"comments":[],"omitted":["comments"]}
$ curl -s 'http://127.0.0.1:1070/iki/ledger/items?comments=none'
invalid argument `comments`: `comments` shapes the JSON face only (as=application/json); the plain face has nothing to leave out, so nothing was read
```

`comments=` is `all` (the default), `last` (only each item's latest comment) or `none`, and `none`
runs no comments query at all. A row read without a search has no `matches`. The plain and Turtle
faces refuse a shape that leaves anything out, because a row there has no way to say it did.

### Guarding an edit

Suppose two writers read #1 and each picks a new title. The second edit could erase the
first. Send the digest you read as `if_digest=` to make the edit depend on the item still
holding that digest.

**Check the write's `Meta` first.** On an older gonk, an HTTP write ignores `if_digest` and
goes through unguarded. Worse, `ikigai -c 'sink … if_digest=…'` treats the unrecognized
word as content and replaces the item's text with it. Use `describe` to check the inputs
for the edit (`sink`). Stop here if that action doesn't list `if_digest`.

<!-- transcript: run -->
```console
$ ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c 'describe urn:gk:iki:ledger:item:1' | grep ':sink:.*ik:inputName "if_digest"'
[computed]
<urn:ikigai:contract:ledger-item:sink:b3:…:input:if_digest> ik:inputName "if_digest" ;
```

Read #1 as JSON and save the whole `item.digest`, including `sha256:`. Both writers start
with this copy. The first edits the title over the owner's socket.

<!-- transcript: run -->
```console
$ curl -fsS 'http://127.0.0.1:1070/iki/ledger/item/1?as=application/json' > before.json
$ jq -r '.item | .title, .digest' before.json
Write the gonk book
sha256:c927065c…
$ digest=$(jq -er '.item.digest' before.json) && ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c "sink urn:gk:iki:ledger:item:1 if_digest=$digest Write the ledger chapter"
updated #1 urn:iki:ledger:default:item:…
[uncacheable]
```

Now try the second title with the **same saved digest**. The ledger answers Conflict
(409 over HTTP). Its message gives both the digest you sent and the one #1 holds now.
Read #1 again to see that the first title survived.

<!-- transcript: run -->
```console
$ digest=$(jq -er '.item.digest' before.json) && ikigai --mount "urn:gk:=$PWD/.ikigai/gonk.sock" -c "sink urn:gk:iki:ledger:item:1 if_digest=$digest Write the introduction"
error: conflict: #1 was not edited because the write expected digest sha256:c927065c… and #1 holds sha256:b3566ad5…, last changed at …, so nothing was written — read #1 again and retry with its new digest if the change is still wanted.
$ curl -fsS 'http://127.0.0.1:1070/iki/ledger/item/1?as=application/json' | jq -r '.item | .title, .digest'
Write the ledger chapter
sha256:b3566ad5…
```

Reconcile the two edits before retrying with the new digest. A one-line `sink` replaces the
item's title AND its body, so send an item that has a body whole. A comment leaves the digest
alone. Changing the title, body, priority, filed-against revision, status or close verdict
changes it.

Edit, close, reopen and item Delete accept `if_digest`. These four writes reject a stray
argument (400 over HTTP). The guard doesn't apply to comments, labels, links, defer or
claims. The HTTP door checks `If-Match` just before a write, leaving time for another
writer to slip in, while the store checks `if_digest` inside the write.

If you still run `ledger-v0.28.0`, the first release with `if_digest`, upgrade: it refuses
every item `delete` from the command line, and `ledger-v0.28.1` accepts them.

### Who can delete an item

What the HTTP door will **not** do is part of the lesson. An anonymous caller on loopback holds
the read grants of the ledgers gonk is configured to serve that way — `default`, unless told
otherwise — and nothing else. Deleting is a separate grant, beyond even a writer's:

<!-- transcript: run -->
```console
$ curl -s -X DELETE http://127.0.0.1:1070/iki/ledger/item/1
denied: capability does not grant `urn:cap:ledger:delete:*` (declared by `urn:iki:ledger:item:1`; any grant under `urn:cap:ledger:delete:` satisfies it)
$ ikigai-gonk grants default delete
[
  "urn:cap:ledger:read:default",
  "urn:cap:store:read:graph:urn:iki:ledger:graph:default",
  "urn:cap:store:read:graph:urn:iki:ledger:graph:default:session",
  "urn:cap:ledger:write:default",
  "urn:cap:store:write:graph:urn:iki:ledger:graph:default",
  "urn:cap:store:write:graph:urn:iki:ledger:graph:default:session",
  "urn:cap:store:read:graph:urn:collab:participants",
  "urn:cap:ledger:delete:default",
  "urn:cap:store:write:graph:urn:iki:ledger:graph:default:deleted"
]
```

`grants` prints the token list for one ledger at one authority, for writing a grant by hand;
the next chapter gives one to a person, with a passkey. Read it as the four-token writer from
the Rust half plus three: the read of `urn:collab:participants`, which says who may claim which
author ([The three doors](../machines/doors.md#who-wrote-it), later in the book), the ledger's
delete grant, and a write grant for a SECOND graph, `…:default:deleted`. A delete is a move into that ledger's graveyard, recoverable by hand, so
it is a write to two graphs, and the caller must be able to make both. The refusal names the token it wanted,
because a capability that is declared is a capability that is enforced, and the other way
round. It is gonk's refusal, from the `ikigai-core` the pinned revision links, and since core
0.1.97 a refusal at a family scope like this one also says what satisfies it: any grant under
`urn:cap:ledger:delete:`, which is exactly what `delete` in the list above adds.

<!-- transcript: manual — it opens a browser, which a check cannot look at -->
```console
$ open http://localhost:1070/
```

opens the same ledger as a page: the three items and `next`, and, once you sign in under a grant
that writes it, a form to file another. That page, and signing in, is the next chapter.

<a id="what-you-built"></a>

## What you have now

| concern | the page | your kernel | gonk |
| --- | --- | --- | --- |
| store | in memory, per page load | in memory, per process | RocksDB, in the data home (`~/.ikigai/store` by default) |
| clock | the story clock | the story clock, or yours | the system's |
| caller | root | root, or a grant | per door: loopback HTTP holds `default`'s read; the socket is the owner's |
| reached by | Run | `ask` | HTTP (reads, anonymously), the socket, QUIC |

In resource terms: the **sets** are the ledgers and each one's items; the only **atoms** that
hold state are one named graph per ledger, which the store holds; every action is a
**composition** over that graph; `items`, `item:{id}` and `next` are **views**. None of that is
code in `ledger-host`, which is a composition of two published spaces and a clock.
