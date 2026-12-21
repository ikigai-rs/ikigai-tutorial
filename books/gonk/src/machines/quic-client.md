# A QUIC client, and the grant it runs under

The [previous chapter](doors.md) opened gonk's QUIC door and sent requests through it. This one
sets up a client the way you would for a second machine: an identity minted on the server, a grant
that says exactly what that identity may do, the identity moved to the client, and the server
refusing everything outside the grant — including a certificate it was never told to trust.

Both "machines" here are directories on one machine: the server keeps its two homes in the page's
directory, as in [every chapter](../introduction.md#a-gonk-per-chapter), and `laptop/` stands in
for the client's machine. If the gonk from [the previous chapter](doors.md) is still running, stop
it first, since this one takes the same port; its `laptop` is a different client from this page's,
with a different certificate. Everything below
works the same with the second one somewhere else, with `127.0.0.1` replaced by the server's
address.

## A repository, and an identity with a grant

The client will read a repository as well as the ledger, so the server browses one:

<!-- transcript: run -->
```console
$ git init -q -b main notes
$ printf '# Notes\n' > notes/README.md
$ mkdir -p .config/ikigai
$ printf 'gonk.browse.root = "notes=%s/notes"\n' "$PWD" > .config/ikigai/config.toml
$ cat .config/ikigai/config.toml
gonk.browse.root = "notes=…/notes"
```

The root's path is written out in full: a `~` in `config.toml` means the home directory of
whoever runs gonk, which is yours, not this page's.

`client add` mints a certificate and its key, writes them as a **bundle** with the server's own
certificate, and enrolls the client's fingerprint under a grant. The grant is built from roles,
never typed as tokens: `--ledger default=write` is the ledger's writer, `--browse read --root
notes` reads that one repository.

<!-- transcript: run -->
```console
$ ikigai-gonk client add laptop --ledger default=write --browse read --root notes --port 1070 --config-home "$PWD/.config/ikigai"
client `laptop`  …/.config/ikigai/gonk/quic/clients/laptop
  fingerprint  …
  principal    urn:iki:host:gonk:client:…
  enrolled     grant `laptop` (9 scopes) in …/.config/ikigai/gonk/grants.json
  restart ikigai-gonk: trusted certificates are read at startup
  this bundle holds the client's PRIVATE key and the server never reads it — move the directory to the client, then from the client:
    ikigai --connect quic://<gonk host>:1070 --cert-dir <the moved directory>
$ ls .config/ikigai/gonk/quic/clients/laptop
client.crt
client.key
server.crt
$ cat .config/ikigai/gonk/grants.json
{
  "laptop": [
    "urn:cap:ledger:read:default",
    "urn:cap:store:read:graph:urn:iki:ledger:graph:default",
    "urn:cap:store:read:graph:urn:iki:ledger:graph:default:session",
    "urn:cap:ledger:write:default",
    "urn:cap:store:write:graph:urn:iki:ledger:graph:default",
    "urn:cap:store:write:graph:urn:iki:ledger:graph:default:session",
    "urn:cap:store:read:graph:urn:collab:participants",
    "urn:cap:browse:read:notes",
    "urn:cap:store:read:graph:urn:iki:browse:graph:default"
  ]
}
```

Seven tokens: the four-token ledger writer from [the first chapter](../ledger/your-own.md), the
read of `urn:collab:participants` that [The three doors](doors.md#who-wrote-it) explains, reading
the `notes` root, and reading browse's graph through the store's narrow door (so the client can
join its items to what browse knows, as [the embedding chapter](../embedding/own-kernel.md), at the
end of the book, does in a kernel of its own).
`clients.json`, beside it, maps the fingerprint to the grant's name. Both files are checked on every
call as well as at connection: editing either changes what a client may do, or revokes it,
without a restart. The
**certificates** gonk trusts are read once, at startup — so start it now:

<!-- transcript: serve -->
```console
$ ikigai-gonk --config-home "$PWD/.config/ikigai" --data-home "$PWD/.ikigai" --port 1070 --no-backup 2>&1 | tee gonk.log
ikigai-gonk 0.1.6 — holding the store at …/.ikigai/store
…
  quic    udp 0.0.0.0:1070 — 1 trusted certificate(s), 1 enrolled
…
```

## The client

The bundle holds the client's private key, so it belongs on the client and nowhere else. Copy it to
the client's home (on a real second machine, move it there and delete it here — `client add`'s
last lines say so):

<!-- transcript: run -->
```console
$ mkdir -p laptop
$ cp -R .config/ikigai/gonk/quic/clients/laptop laptop/gonk
```

and connect with it, naming the bundle with `--cert-dir`:

<!-- transcript: run -->
```console
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir laptop/gonk -c 'sink urn:iki:ledger:append Read the notes' -c 'source urn:repo:notes:tree' -c 'source urn:repo:notes:file:README.md'
#1 urn:iki:ledger:default:item:…

[uncacheable]
README.md	file	8
[uncacheable]
# Notes

[uncacheable]
— batch: 3 commands · request outcomes: 3 uncacheable
```

The client pinned the server by the `server.crt` in its bundle, and the server pinned the client
by its fingerprint. There is no certificate authority anywhere: each side knows exactly one key
for the other, and that is the whole of the trust.

## Outside the grant

A request outside this client's grant is refused either at the door or by the resource itself.
These two requests show the difference:

<!-- transcript: run -->
```console
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir laptop/gonk -c 'delete urn:iki:ledger:item:1' -c 'sink urn:iki:ledger:acme:append Not mine'
error: denied: capability does not grant `urn:cap:ledger:delete:*` (declared by `urn:iki:ledger:item:1`; any grant under `urn:cap:ledger:delete:` satisfies it)
error: denied: this capability does not hold `urn:cap:ledger:write:acme`. A ledger grant names exactly one ledger — holding a grant over another ledger satisfies the declared family `urn:cap:ledger:write:*` but not this resource, which is the point of naming them
```

The first is the family: this grant holds no ledger's delete token at all, so the door refuses it
before dispatch, and the refusal says so itself, naming the prefix any grant under which would
satisfy it. The second is subtler, and it is why a ledger's name is in its IRI rather than an
argument: the client holds the *write* family (for `default`), so the door lets the request
through, and the ledger itself refuses it, because the token names a different ledger.

A certificate the server was never told to trust gets nothing. Mint one with no grant, after the
server started. The hint it prints names the grant's shape rather than a grant, because a
command copied from it could narrow a client's existing authority (it printed a fixed
`--ledger default=write` until gonk PR 106, ledger #918). Its list of roles includes `audit`,
which reads a ledger's graveyard of deleted items and writes nothing (gonk PR 167, ledger #1611;
before it that read came only with `purge`):

<!-- transcript: run -->
```console
$ ikigai-gonk client add stranger --port 1070 --config-home "$PWD/.config/ikigai"
client `stranger`  …/.config/ikigai/gonk/quic/clients/stranger
  fingerprint  …
  principal    urn:iki:host:gonk:client:…
  NOT enrolled — a trusted certificate with no grant is refused. Enroll it:
    ikigai-gonk client add stranger --ledger <ledger>=<read|audit|worker|write|delete|purge>
  restart ikigai-gonk: trusted certificates are read at startup
  this bundle holds the client's PRIVATE key and the server never reads it — move the directory to the client, then from the client:
    ikigai --connect quic://<gonk host>:1070 --cert-dir <the moved directory>
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir .config/ikigai/gonk/quic/clients/stranger -c 'source urn:iki:ledger:items'
ikigai: unavailable: quic transport: …
```

Refused twice over: the running server does not trust the certificate (it was not there at
startup), and if it did, a trusted certificate with no grant is refused anyway. What the client is
told depends on timing, which is why the page prints `…` there: either that the TLS handshake
failed because its certificate `does not match the pinned certificate`, or, if the connection is
torn down first, only `read error: connection lost`. ⚠ The second is all an *honest* client with a
stale bundle may hear, so when a connection is lost straight away, check the bundle against the
server's `clients.json` and restart the server if the certificate was enrolled after it started.

If your client has `connect.retry.*` settings, `ikigai --connect` can retry a transient failure,
such as a hub that is briefly unreachable. A store query that runs past its time budget is
different. gonk answers `OverBudget` with the budget and a remedy, and the client returns it on
the first attempt. Shorten the query or ask an operator about the budget. Retrying an unchanged
query against the same limit will not help.

## What the server saw

<!-- transcript: run -->
```console
$ grep 'quic client' gonk.log
ikigai-gonk: quic client … → grant "laptop"
$ grep ' door=quic ' .config/ikigai/gonk/log/*.log
… log:Access urn:iki:ledger:append seq=… door=quic verb=sink outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
… log:Access urn:repo:notes:tree seq=… door=quic verb=source outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
… log:Access urn:repo:notes:file:README.md seq=… door=quic verb=source outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
… log:Access urn:iki:ledger:item:1 seq=… door=quic verb=delete outcome=denied dur=0 principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate needs=urn:cap:ledger:delete:*
… log:Access urn:iki:ledger:acme:append seq=… door=quic verb=sink outcome=denied dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
```

The first admitted connection names the grant; later connections under the same grant do not
repeat that line. Each access line names the client, including the ledger's refusal and the
delete refused at the door; the latter says `needs=urn:cap:ledger:delete:*`. The stranger,
refused in the handshake, wrote no access line.

## Writing the graph raw

The grant holds the store's write token for the `default` ledger's graph, because the ledger
makes its own writes under the caller's capability ([Whose ledger](../ledger/your-own.md#whose-ledger)).
That token is the ledger's to use. It is not authority to write the graph's triples directly,
through the store, which is how an `author` naming someone else would get past the ledger's own
check; so a network door refuses that raw write, and says what to do instead:

<!-- transcript: run -->
```console
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir laptop/gonk -c 'sink urn:iki:store:graph-update graph=urn:iki:ledger:graph:default INSERT DATA { GRAPH <urn:iki:ledger:graph:default> { <urn:example:note> <urn:example:says> "written raw" } }'
error: denied: a raw store write to the ledger graph <urn:iki:ledger:graph:default> is refused at this door. A ledger grant carries that graph's store token for the ledger's OWN writes, which it issues itself; it is not authority to write the graph's triples directly — that is how an `author` naming someone else would get in. Write through the ledger's endpoints (`urn:iki:ledger:*`). Raw writes are the owner's, at root over the socket, or an identity's whose grant an operator minted with `--ledger-graph <ledger>` (`urn:cap:gonk:raw-write:graph:urn:iki:ledger:graph:default`)
```

An identity that really does need to write raw (a repair or migration tool on another machine)
is given it by name, with `--ledger-graph`, which adds one more token. The grant `laptop` already
exists, so changing it takes `--force`, which names what it changes:

<!-- transcript: run -->
```console
$ ikigai-gonk client add laptop --ledger default=write --browse read --root notes --ledger-graph default --force --port 1070 --config-home "$PWD/.config/ikigai"
client `laptop`  …/.config/ikigai/gonk/quic/clients/laptop
  fingerprint  …
  principal    urn:iki:host:gonk:client:…
  enrolled     grant `laptop` (10 scopes) in …/.config/ikigai/gonk/grants.json
  REPLACED     grant `laptop` (--force) — every identity enrolled under it holds the new list from its next request or connection:
    adds     urn:cap:gonk:raw-write:graph:urn:iki:ledger:graph:default
  restart ikigai-gonk: trusted certificates are read at startup
  the client's identity is unchanged — a client already holding this bundle needs nothing new; it connects as before:
    ikigai --connect quic://<gonk host>:1070 --cert-dir <its bundle>
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir laptop/gonk -c 'sink urn:iki:store:graph-update graph=urn:iki:ledger:graph:default INSERT DATA { GRAPH <urn:iki:ledger:graph:default> { <urn:example:note> <urn:example:says> "written raw" } }'
updated <urn:iki:ledger:graph:default>: +1 -0 quads
[uncacheable]
```

The bundle in `laptop/` was not touched, and the same certificate now holds the new grant, with
no restart: `--force` replaces a client's **grant** and never its key pair. (`ikigai-gonk grants
--ledger-graph default` prints the tokens it adds, for writing a grant by hand.) The raw grant
covers that ledger's graph and not its graveyard of deleted items, which stays the owner's, at
root over the socket.

## A grant before you write it

A scope that no role names goes in with `--scope <urn>`, which may be repeated. `urn:cap:exec:read:git`
is one example, for a client that runs browse's git facades. To see what a set of flags means
before anything is written, add `--print`. It prints the scopes the flags resolve to and, for a
grant that already exists, the lines a write would remove and add. It mints no bundle and writes
nothing, whether or not `--force` is given (gonk PR 362):

<!-- transcript: run -->
```console
$ ikigai-gonk client add laptop --ledger default=write --browse read --root notes --ledger-graph default --scope urn:cap:exec:read:git --print --port 1070 --config-home "$PWD/.config/ikigai"
client add `laptop` --print: no bundle was minted and nothing was written
  grant `laptop` would hold 11 scope(s):
    urn:cap:ledger:read:default
    urn:cap:store:read:graph:urn:iki:ledger:graph:default
    urn:cap:store:read:graph:urn:iki:ledger:graph:default:session
    urn:cap:ledger:write:default
    urn:cap:store:write:graph:urn:iki:ledger:graph:default
    urn:cap:store:write:graph:urn:iki:ledger:graph:default:session
    urn:cap:store:read:graph:urn:collab:participants
    urn:cap:gonk:raw-write:graph:urn:iki:ledger:graph:default
    urn:cap:browse:read:notes
    urn:cap:store:read:graph:urn:iki:browse:graph:default
    urn:cap:exec:read:git
  grant `laptop` in …/.config/ikigai/gonk/grants.json holds a different set; writing it would:
    adds     urn:cap:exec:read:git
  refused without --force — every identity enrolled under `laptop` holds the new list from its next call
$ jq '.laptop | length' .config/ikigai/gonk/grants.json
10
```

The grant still has its eight scopes. The same flags without `--print`, and with `--force`, would
write the ninth. Remember that `--force` writes a grant whole from its flags. A scope that was
added with `--scope` stays only if the next `--force` names it again.

### git is granted by verb

ikigai-repo 0.6.0 split its exec scopes by verb. The git facades now need `urn:cap:exec:read:git`
and the `gh` facades need `urn:cap:exec:read:gh`; `urn:cap:exec:write:git` is reserved for a
future write facade, and the old `urn:cap:exec:git` and `urn:cap:exec:gh` grant nothing. gonk
moved in PR 401 (ledger-v0.24.2 and later), so its grants spell the read scopes,
as above. A gonk started over a `grants.json` that still names an old spelling rewrites
each one in place, once, after backing the file up beside itself
(`grants.json.bak-<UTC stamp>-exec-split`), says so on standard error, and writes one audit
line for each rewritten scope; from then on it refuses
the old spelling, with a sentence naming the new one, at startup, on every QUIC connection, and in
`--scope` and `passkey grant add`. `client refresh` lists the same rewrite without a restart, and
`--write` makes it. Here it is over a grants file an older gonk wrote, in a config home of its own:

<!-- transcript: file older/gonk/grants.json -->
```json
{"reader": ["urn:cap:browse:read:*", "urn:cap:exec:git", "urn:cap:exec:gh"]}
```

<!-- transcript: run -->
```console
$ ikigai-gonk client refresh --write --config-home "$PWD/older"
grants: …/older/gonk/grants.json

grant `reader`: nothing to add, 2 exec spellings to rewrite
  rewrites urn:cap:exec:git -> urn:cap:exec:read:git
  rewrites urn:cap:exec:gh -> urn:cap:exec:read:gh
  names no ledger

exec split (ikigai-repo 0.6.0): rewrote 2 retired exec spelling(s) to the read spelling, in place
total: added 0 token(s) to 0 of 1 grant(s); nothing removed but the retired spellings
wrote …/older/gonk/grants.json
backup …/older/gonk/grants.json.bak-…-refresh

a running gonk needs no restart: the HTTP door (passkeys) re-reads grants.json on every request, and the QUIC door on every new connection. A QUIC connection already open keeps the authority it was minted with until it reconnects (at most 10 minutes, when the door closes it); an armed review queue's grant (gonk.review.arm) is read at startup and needs one
$ jq -c . older/gonk/grants.json
{"reader":["urn:cap:browse:read:*","urn:cap:exec:read:git","urn:cap:exec:read:gh"]}
```

The cli moved first. Since ikigai-cli 0.5.3, an
`ikigai` whose grants file, `--scope` or `--cap` names `urn:cap:exec:git`, `urn:cap:exec:gh`,
`urn:cap:exec:cargo` or `urn:cap:exec:just` refuses to start. It names the file, the grant and
what to write instead, and it never rewrites the file:

<!-- transcript: file old/grants.json -->
```json
{"reader": ["urn:cap:fs:read:*", "urn:cap:exec:git"]}
```

<!-- transcript: run; exit 2 -->
```console
$ ikigai mcp --config-home "$PWD/old" --grant reader < /dev/null
ikigai: …/old/grants.json: grant `reader` names the retired exec scope `urn:cap:exec:git`: replace it with `urn:cap:exec:read:git`
```

Any grant in the file stops the start, not only the one asked for. The fix is the one the message
gives: write `urn:cap:exec:read:git` (or `urn:cap:exec:read:gh`) in place of the old scope, and
delete `urn:cap:exec:cargo` and `urn:cap:exec:just`, which nothing has served since ikigai-repo
0.3.0.

## A grant from an older gonk: `client refresh`

Since gonk ledger-v0.23.0 (ikigai-ledger 0.23.0, gonk PR 385) a ledger keeps its session summaries in
a named graph of their own, `urn:iki:ledger:graph:default:session`. Every role a grant is built from
now names that graph: the store read of it for every role, and the store write for `worker`, `write`,
`delete` and `purge`. That is why `client add` above listed two `…:session` tokens. A grant written
by an older gonk lacks them, and it keeps working for everything else. Make `laptop`'s grant look
like one by taking the two tokens out:

<!-- transcript: run -->
```console
$ jq '.laptop |= map(select(endswith(":session") | not))' .config/ikigai/gonk/grants.json > grants.tmp && cat grants.tmp > .config/ikigai/gonk/grants.json && rm grants.tmp
$ jq '.laptop | length' .config/ikigai/gonk/grants.json
8
```

A writer may hand back work and record the session summary of the agent run that did it, the
way [Remote workers](../ways/workers.md#4-the-worker-hands-back-with-evidence) shows. Under the old
grant the hand-back is written, and the summary is refused, naming what is missing:

<!-- transcript: file handback.txt -->
```text
Read them; nothing to change.
```

<!-- transcript: file session.json -->
```json
{"session": "7c1d22e0", "machineName": "laptop", "harness": "claude", "model": "claude-opus-5-5",
 "exitStatus": 0, "wallClockMs": 60000, "turns": 3, "toolCalls": 4, "inputTokens": 900,
 "outputTokens": 300}
```

<!-- transcript: run -->
```console
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir laptop/gonk -c 'sink urn:iki:ledger:comment item=1 handback=true' < handback.txt
commented on #1 (urn:iki:ledger:default:comment:…) awaiting-dispatcher
[uncacheable]
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir laptop/gonk -c 'sink urn:iki:ledger:item:1:sessions' < session.json
error: denied: this capability does not hold `urn:cap:store:read:graph:urn:iki:ledger:graph:default:session` or `urn:cap:store:write:graph:urn:iki:ledger:graph:default:session`. Since ledger #3661 a ledger's session summaries are in a graph of their own, `urn:iki:ledger:graph:default:session`, so recording a session summary needs that graph's store read and write grants beside the ledger grant. A grant written before then, a worker's among them, lacks these lines: add them
```

`client refresh` repairs every stored grant at once. For each grant it reads back the highest role
the grant holds on each ledger, from that ledger's own tokens, and adds what that role mints now.
It never removes a scope, so `--scope` additions such as a hand-added `urn:cap:exec:read:git` stay.
Without `--write` it is a dry run:

<!-- transcript: run -->
```console
$ ikigai-gonk client refresh --config-home "$PWD/.config/ikigai"
grants: …/.config/ikigai/gonk/grants.json

grant `laptop`: 2 tokens to add
  ledger default  write
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default:session
    adds     urn:cap:store:write:graph:urn:iki:ledger:graph:default:session

total: 2 token(s) to add to 1 of 1 grant(s); nothing removed. Dry run: nothing written. Run again with --write to add them

then, once per ledger, the owner moves the session summaries ikigai-ledger 0.22 wrote into the ledger graph (`plan` lists them and writes nothing; `move` moves them), through the owner's socket:
  printf plan | ikigai -c 'sink urn:iki:ledger:default:sessions'
  printf move | ikigai -c 'sink urn:iki:ledger:default:sessions'

a running gonk needs no restart: the HTTP door (passkeys) re-reads grants.json on every request, and the QUIC door on every new connection. A QUIC connection already open keeps the authority it was minted with until it reconnects (at most 10 minutes, when the door closes it); an armed review queue's grant (gonk.review.arm) is read at startup and needs one
```

`--write` makes the same change. First it copies `grants.json` to a backup beside it, with the time
in the name, and then it writes the new file atomically. A second run finds nothing to add:

<!-- transcript: run -->
```console
$ ikigai-gonk client refresh --write --config-home "$PWD/.config/ikigai"
grants: …/.config/ikigai/gonk/grants.json

grant `laptop`: 2 tokens to add
  ledger default  write
    adds     urn:cap:store:read:graph:urn:iki:ledger:graph:default:session
    adds     urn:cap:store:write:graph:urn:iki:ledger:graph:default:session

total: added 2 token(s) to 1 of 1 grant(s); nothing removed
wrote …/.config/ikigai/gonk/grants.json
backup …/.config/ikigai/gonk/grants.json.bak-…-refresh

then, once per ledger, the owner moves the session summaries ikigai-ledger 0.22 wrote into the ledger graph (`plan` lists them and writes nothing; `move` moves them), through the owner's socket:
  printf plan | ikigai -c 'sink urn:iki:ledger:default:sessions'
  printf move | ikigai -c 'sink urn:iki:ledger:default:sessions'

a running gonk needs no restart: the HTTP door (passkeys) re-reads grants.json on every request, and the QUIC door on every new connection. A QUIC connection already open keeps the authority it was minted with until it reconnects (at most 10 minutes, when the door closes it); an armed review queue's grant (gonk.review.arm) is read at startup and needs one
$ ls .config/ikigai/gonk | grep -c '^grants.json.bak-.*-refresh$'
1
$ jq '.laptop | length' .config/ikigai/gonk/grants.json
10
$ ikigai-gonk client refresh --config-home "$PWD/.config/ikigai"
grants: …/.config/ikigai/gonk/grants.json

grant `laptop`: nothing to add
  ledger default  write

total: 1 grant(s), nothing to add; nothing written

then, once per ledger, the owner moves the session summaries ikigai-ledger 0.22 wrote into the ledger graph (`plan` lists them and writes nothing; `move` moves them), through the owner's socket:
  printf plan | ikigai -c 'sink urn:iki:ledger:default:sessions'
  printf move | ikigai -c 'sink urn:iki:ledger:default:sessions'

a running gonk needs no restart: the HTTP door (passkeys) re-reads grants.json on every request, and the QUIC door on every new connection. A QUIC connection already open keeps the authority it was minted with until it reconnects (at most 10 minutes, when the door closes it); an armed review queue's grant (gonk.review.arm) is read at startup and needs one
```

The running gonk needed no restart: the QUIC door reads grants when a client connects, and each
`ikigai --connect` above is a new connection. The same summary is now recorded on the same
hand-back:

<!-- transcript: run -->
```console
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir laptop/gonk -c 'sink urn:iki:ledger:item:1:sessions' < session.json
recorded session 7c1d22e0 on #1's hand-back
[uncacheable]
```

The passkey door rereads `grants.json` on every request. A client whose QUIC connection is already
open keeps its old authority until it reconnects. A grant the command cannot read as a role is
listed and left alone, such as a ledger that holds only `--ledger-graph`'s raw token or a lone
link-in or mirror token. A script published under an older grant keeps the authority its publisher
held when it was published, so republish it before it reads a session graph. The `plan` and `move`
lines at the end of the report are for summaries an older gonk already recorded.
[Remote workers](../ways/workers.md#where-the-summaries-live) shows them.

## A client's lifecycle

`client list` is every client the server knows: each bundle and each enrolled fingerprint, its
grant, and whether a connection from it would be admitted.

<!-- transcript: run -->
```console
$ ikigai-gonk client list --config-home "$PWD/.config/ikigai"
laptop           …  grant laptop       trusted and enrolled
stranger         …  grant -            trusted, NOT enrolled (refused at connection)
```

A key pair that may have leaked is replaced with `--rotate`: a new identity for the same name,
under the same authority. With no scope flags the old certificate's enrollment moves to the new
one, the same grant, and `grants.json` is not touched (with scope flags the grant is rewritten
as for any `client add`, and refused without `--force` if it changes). Until gonk PR 106 (ledger
#918) a rotation without flags left the new certificate enrolled under nothing, so the client
was refused at its next connection:

<!-- transcript: run -->
```console
$ ikigai-gonk client add laptop --rotate --port 1070 --config-home "$PWD/.config/ikigai"
client `laptop`  …/.config/ikigai/gonk/quic/clients/laptop
  fingerprint  …
  principal    urn:iki:host:gonk:client:…
  enrolled     under grant `laptop`, unchanged — the old certificate's enrollment moved to this one
  ROTATED      the old certificate … was unenrolled — a client still holding the old bundle is refused from its next call; give it this one
  restart ikigai-gonk: trusted certificates are read at startup
  this bundle holds the client's PRIVATE key and the server never reads it — move the directory to the client, then from the client:
    ikigai --connect quic://<gonk host>:1070 --cert-dir <the moved directory>
$ ikigai --connect quic://127.0.0.1:1070 --cert-dir laptop/gonk -c 'source urn:iki:ledger:items'
ikigai: denied: the door at quic://127.0.0.1:1070 refused the connection: the client certificate is not admitted
```

The old bundle is refused at once, and the client is told it was not admitted (cli 0.5.3; the 0.2
releases reported only a transport error): admission is decided on every call, from `clients.json` and
`grants.json` as they read then, so even a connection already open is refused from its next call
(since gonk PR 175, ledger #1710; before it, a client that kept its connection alive kept its old
authority until gonk restarted).
The new one is not trusted until gonk restarts, because the certificates it trusts are read at
startup; so a rotation is a restart and a copy of the new bundle to the client.

A client that should go away entirely is removed, bundle and enrollment:

<!-- transcript: run -->
```console
$ ikigai-gonk client remove stranger --config-home "$PWD/.config/ikigai"
removed  …/.config/ikigai/gonk/quic/clients/stranger
  (its certificate was not enrolled)
  grants.json is unchanged: a grant name may be shared by other certificates and passkeys. Restart ikigai-gonk to stop trusting the certificate at the TLS handshake
$ ikigai-gonk client list --config-home "$PWD/.config/ikigai"
laptop           …  grant laptop       trusted and enrolled
```

`grants.json` is left alone because a grant name may be shared, by other certificates and by
passkeys. `client remove --fingerprint <fp>` removes an enrollment that has no bundle, which is
what `client list` shows as `enrolled, NO bundle`.

## On a second machine

<!-- transcript: manual — a second machine, which a check on one runner does not have -->
```console
$ scp -r server:.config/ikigai/gonk/quic/clients/laptop ~/gonk-laptop
$ ikigai --connect quic://server.local:1062 --cert-dir ~/gonk-laptop -c 'source urn:iki:ledger:next'
```

The same, with the bundle moved rather than copied, the server reachable on UDP 1062 (a gonk on
the default port opens its QUIC door on UDP 1062, every interface), and the client's `ikigai`
built with `--features quic`.
A client that should reach gonk all the time, rather than per command, puts the same two things in
its own config home as a mount, `mount = "prefer urn:iki:ledger:=quic://server.local:1062
/home/you/gonk-laptop"`, and every `urn:iki:ledger:*` it asks then goes to gonk.
