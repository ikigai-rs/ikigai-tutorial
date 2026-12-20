# Over MCP

An agent framework that speaks the [Model Context Protocol](https://modelcontextprotocol.io/)
rather than ikigai reaches the same ledger through `ikigai mcp`. It projects a kernel's
**capability-scoped manifold**, the set of actions available under the session's capability,
as MCP tools: one tool per action, with the arguments that action declares. Nothing is written
for the agent. The tool list is the ledger's own `Description`s, filtered by a capability, so it
cannot offer what the session may not do.

The [previous chapter](socket.md) showed what the socket cannot bound: every request on it is
the owner's, so a sealed session can still file an item whose `author` claims a passkey. An
agent that must not be able to claim a person needs an identity of its own, on the door where
the author rule runs. That is the QUIC door, covered in full later in
[A QUIC client](../machines/quic-client.md). This chapter sets up the identity it needs: the
agent gets a client certificate and a grant on the server, and `ikigai mcp` reaches gonk through
that door. Three things to see at the end, each on a transcript below:

- the agent's tool list is the ledger's writer actions for one ledger, and nothing else;
- a retried filing files once, because the append is keyed;
- the server names the agent, in the item's `author` and on every access line.

Every command here runs `ikigai` at the version this book pins, which speaks MCP over standard
input and output.

## The server: an identity for the agent

In a new empty directory, as in [every chapter](../introduction.md#a-gonk-per-chapter): if the gonk
from [Over the socket](socket.md) is still running, stop it first, since this one takes the same
port. This chapter's gonk starts only after the agent's certificate is minted, because it reads
the certificates it trusts at startup.

The server mints the agent a certificate and its private key, and enrolls the certificate under
a grant built from a role. It saves the key, the agent's certificate and the server's certificate
as a **bundle** for the agent to use. The agent may write the `default` ledger:

<!-- transcript: run -->
```console
$ mkdir -p .config/ikigai
$ ikigai-gonk client add agent --ledger default=write --port 1070 --config-home "$PWD/.config/ikigai"
client `agent`  …/.config/ikigai/gonk/quic/clients/agent
  fingerprint  …
  principal    urn:iki:host:gonk:client:…
  enrolled     grant `agent` (7 scopes) in …/.config/ikigai/gonk/grants.json
  restart ikigai-gonk: trusted certificates are read at startup
  this bundle holds the client's PRIVATE key and the server never reads it — move the directory to the client, then from the client:
    ikigai --connect quic://<gonk host>:1070 --cert-dir <the moved directory>
```

Five scopes: read and write on `default`, read and write on that ledger's graph, and read
access to the participants graph, which records who may act for whom. The ledger uses the
store's tokens for its own writes. Not delete, not purge, and no other ledger. gonk enforces
this list on every request from that certificate, whatever the client asks for. Start the server, which reads the certificates it trusts at startup:

<!-- transcript: serve -->
```console
$ ikigai-gonk --config-home "$PWD/.config/ikigai" --data-home "$PWD/.ikigai" --port 1070 --no-backup 2>&1 | tee gonk.log
ikigai-gonk 0.1.6 — holding the store at …/.ikigai/store
…
  quic    udp 0.0.0.0:1070 — 1 trusted certificate(s), 1 enrolled
…
```

## The agent's side: a bundle and a ceiling

Leave gonk running in its terminal. Run the remaining commands in a second terminal, in the
same directory.

The agent runs on "another machine", the directory `agent/`, with its own config home. It gets
the bundle (on a real second machine, moved there and deleted here):

<!-- transcript: run -->
```console
$ mkdir -p agent/.config/ikigai
$ cp -R .config/ikigai/gonk/quic/clients/agent agent/gonk
```

and a **grant of its own**, in its own config home's `grants.json`. This is the client-side
ceiling: `ikigai mcp --grant agent` serves the manifold under exactly these scopes, so the
tools of everything else the agent's `ikigai` could reach (its files, its secrets, a model) are
filtered out of the list by capability. `show` narrows what is listed further, to the ledger's
tools; it changes what the agent sees, not what it may call. The scopes are the server's five,
which `ikigai-gonk grants default write` prints. Save the following as
`agent/.config/ikigai/grants.json`:

<!-- transcript: file agent/.config/ikigai/grants.json -->
```json
{
  "agent": {
    "scopes": [
      "urn:cap:ledger:read:default",
      "urn:cap:store:read:graph:urn:iki:ledger:graph:default",
      "urn:cap:ledger:write:default",
      "urn:cap:store:write:graph:urn:iki:ledger:graph:default",
      "urn:cap:store:read:graph:urn:collab:participants"
    ],
    "show": ["ledger-*"]
  }
}
```

There are two ceilings, then, and they are independent. The server's grant is the one that
holds against a compromised agent, because the agent's machine cannot change it. The client's
is the one that keeps the tool list honest, so an agent is not offered a tool that would only
be refused.

## The tool list

An MCP client starts `ikigai mcp` as a child process and talks JSON-RPC to it, one message per
line. Here the messages are a file, so the transcript is repeatable: the handshake, then the
request for the tool list. Save them as `agent/list.jsonl`:

<!-- transcript: file agent/list.jsonl -->
```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"book","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
```

The command is the one an agent framework is configured with. `--override` mounts gonk's QUIC
door at `urn:iki:ledger:`, so every ledger name goes there and nowhere else; `--cert-dir` after
it is that mount's identity; `--grant` is the ceiling above. The page points
`XDG_CONFIG_HOME` at the agent's directory to give it a config home of its own
(`--config-home agent/.config/ikigai` says the same since `ikigai-cli` 0.1.43). The tool names are
picked out of the answer and sorted (byte order, so the list reads the same on every machine), because the full answer carries every argument's
description:

<!-- transcript: run -->
```console
$ env XDG_CONFIG_HOME="$PWD/agent/.config" ikigai mcp --override urn:iki:ledger:=quic://127.0.0.1:1070 --cert-dir agent/gonk --grant agent < agent/list.jsonl | grep -o '"name":"[^"]*__[^"]*"' | LC_ALL=C sort
ikigai mcp: serving the manifold under 5 scope(s)
ikigai mcp: mount   override urn:iki:ledger: -> quic://127.0.0.1:1070  [certs agent/gonk]
"name":"ledger-acknowledgment__sink"
"name":"ledger-append__sink"
"name":"ledger-backfill-closed-at__sink"
"name":"ledger-claim__delete"
"name":"ledger-claim__sink"
"name":"ledger-claim__source"
"name":"ledger-close__sink"
"name":"ledger-comment__sink"
"name":"ledger-condition-met__exists"
"name":"ledger-condition-stuck__exists"
"name":"ledger-condition__delete"
"name":"ledger-condition__sink"
"name":"ledger-condition__source"
"name":"ledger-count__source"
"name":"ledger-counts__source"
"name":"ledger-decision__sink"
"name":"ledger-defer__delete"
"name":"ledger-defer__sink"
"name":"ledger-doctor__source"
"name":"ledger-evidence-kind__exists"
"name":"ledger-evidence-kind__source"
"name":"ledger-history__sink"
"name":"ledger-item-about__delete"
"name":"ledger-item-about__sink"
"name":"ledger-item-closed__exists"
"name":"ledger-item-history__source"
"name":"ledger-item-holder-is__exists"
"name":"ledger-item-notes__source"
"name":"ledger-item-sessions__sink"
"name":"ledger-item-sessions__source"
"name":"ledger-item-state-is__exists"
"name":"ledger-item-state__sink"
"name":"ledger-item-state__source"
"name":"ledger-item__exists"
"name":"ledger-item__sink"
"name":"ledger-item__source"
"name":"ledger-items__source"
"name":"ledger-label__delete"
"name":"ledger-label__sink"
"name":"ledger-lapse__sink"
"name":"ledger-ledgers__source"
"name":"ledger-lifecycle__exists"
"name":"ledger-lifecycle__source"
"name":"ledger-link__delete"
"name":"ledger-link__sink"
"name":"ledger-next__source"
"name":"ledger-note__sink"
"name":"ledger-offers__sink"
"name":"ledger-policy__exists"
"name":"ledger-policy__source"
"name":"ledger-reopen__sink"
"name":"ledger-revisit__delete"
"name":"ledger-revisit__sink"
"name":"ledger-revisit__source"
"name":"ledger-sessions__sink"
"name":"ledger-sessions__source"
"name":"ledger-stalled__source"
"name":"ledger-sweep-replays__sink"
"name":"ledger-transition__source"
"name":"ledger-wait__delete"
"name":"ledger-wait__sink"
"name":"ledger-wait__source"
```

Sixty-two tools, each an endpoint and a verb: `ledger-append__sink` is a `sink` to
`urn:iki:ledger:append`, `ledger-next__source` a `source` of `urn:iki:ledger:next`. Eight of
them arrived with `ikigai-ledger` 0.5.0, and [A lifecycle for your
ledger](../ledger/lifecycle.md) uses most of them over the socket: an item's lifecycle
**state** (`ledger-item-state__*`, a compare-and-set, so of two agents moving one item out of the
same state exactly one wins), the **assertions** an agent can check before it acts
(`ledger-item-state-is__exists`, `-holder-is`, `-closed`), the **lifecycles** themselves as
resources, and the **doctor**, a read-only report of orphaned, abandoned and lease-expired work.
Two more arrived with 0.6.2: `ledger-item-about__sink` and `__delete`, which add and remove what an
item is **about** (a file, a PR, the session that delivered it) without touching its title or body.
And one with 0.9.0: `ledger-count__source`, the number of items a filter admits, without the
listing (the figure part 5 [asks for](../spec/ledger.md#the-walk)).
Two more arrived by 0.14: `ledger-counts__source`, a ledger's dated counts, and
`ledger-backfill-closed-at__sink`, which gives items closed before close times were recorded a
`closedAt` marked as backfilled.
And two with 0.18.0: `ledger-item-history__source`, [what happened to an
item](../ledger/lifecycle.md#what-happened-to-an-item), and `ledger-history__sink`, which only a
principal enrolled as an importer may use, to bring an item's past events from another system.
And three with 0.22.0: `ledger-item-sessions__sink` and `__source`, which record and read the
summaries of the agent sessions that worked an item ([Remote workers](../ways/workers.md#4-the-worker-hands-back-with-evidence)
records one), and `ledger-sessions__source`, every summary in the ledger.
And one with 0.26: `ledger-decision__sink`, a comment that records who decided and when ([A
ledger of your own](../ledger/your-own.md#finding-items) records one).
And three with ledger-v0.27: `ledger-wait__sink`, `__source` and `__delete`, the fair claim queue
a worker waits in ([Remote workers](../ways/workers.md) shows it). The list also holds
`ledger-offers__sink`, `ledger-sweep-replays__sink` and `ledger-transition__source`, which the
same release brought to the door; this page only lists them.
A `__delete` tool is here only where the ledger's writer may delete (a label, a claim, a link, a
deferral, an item's `about`).
`ledger-item__delete` is not: deleting an item takes the ledger's delete token, and purging
takes another, and this grant holds neither.

Every tool that names a ledger takes it as an argument, `ledger`, with the default `default`
(the ledger whose name the IRI may omit, as in [Whose ledger](../ledger/your-own.md#whose-ledger)).
An agent that leaves it out writes to `default`, which is the ledger it was granted. An agent
granted a named ledger passes `ledger` every time, and two such agents are offered the same
tools ([Two teams, one gonk](../teams/two-teams.md#two-tool-lists-and-a-third) compares them).

## Filing, once

The agent files a task with its own name for it, `key=agent-task-1`, the way a hook files a
finding by the finding's id. Then it files the same thing again, as an agent does when it is
not sure the first call landed. Then it reads the item back by that key, and finally it tries
three things outside its grant: an `author` naming a person's passkey, the item's delete tool,
and another ledger.

An MCP client matches each response to its request by `id`, not by position, and `ikigai mcp`
relies on that: since `ikigai-cli` 0.1.67 it runs each `tools/call` on a thread of
its own and writes its answer when it finishes (ledger #1695; 0.1.61 answered one call at a
time), so the answers to calls sent together come back in the order
they finished, not the order they were asked. (The handshake, `tools/list` and notifications are
still answered one at a time, in order, before the next line is read.) That is what an agent
wants, since a slow call no longer holds up a fast one behind it. It also means that calls sent
in one batch are not sequenced: a read by key sent with the append it depends on may run first
and find nothing. An agent that needs one call to land before the next waits for its answer, and
so does this page, which sends the three steps as three runs of `ikigai mcp`, each with its own
handshake. Save the first append as `agent/file.jsonl`:

<!-- transcript: file agent/file.jsonl -->
```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"book","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"ledger-append__sink","arguments":{"content":"Read the notes","key":"agent-task-1"}}}
```

Save the retry as `agent/retry.jsonl`:

<!-- transcript: file agent/retry.jsonl -->
```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"book","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"ledger-append__sink","arguments":{"content":"Read the notes","key":"agent-task-1"}}}
```

Save the read and the three calls outside the grant as `agent/check.jsonl`:

<!-- transcript: file agent/check.jsonl -->
```json
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05","capabilities":{},"clientInfo":{"name":"book","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"ledger-item__source","arguments":{"id":"key:agent-task-1"}}}
{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"ledger-append__sink","arguments":{"content":"Not really Ada","author":"urn:iki:gonk:passkey:ada"}}}
{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"ledger-item__delete","arguments":{"id":"1"}}}
{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"ledger-append__sink","arguments":{"ledger":"acme","content":"Not mine"}}}
```

The four calls in the last file depend on nothing but the first two runs, so they go together,
and their answers are sorted (byte order, which here is `id` order) because they arrive in
whatever order they finished:

<!-- transcript: run -->
```console
$ env XDG_CONFIG_HOME="$PWD/agent/.config" ikigai mcp --override urn:iki:ledger:=quic://127.0.0.1:1070 --cert-dir agent/gonk --grant agent < agent/file.jsonl 2>/dev/null
{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{"listChanged":true}},"serverInfo":{"name":"ikigai","version":"0.7.0"}}}
{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"#1 urn:iki:ledger:default:item:…\n"}],"isError":false}}
$ env XDG_CONFIG_HOME="$PWD/agent/.config" ikigai mcp --override urn:iki:ledger:=quic://127.0.0.1:1070 --cert-dir agent/gonk --grant agent < agent/retry.jsonl 2>/dev/null
{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{"listChanged":true}},"serverInfo":{"name":"ikigai","version":"0.7.0"}}}
{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"#1 urn:iki:ledger:default:item:… existing open\n"}],"isError":false}}
$ env XDG_CONFIG_HOME="$PWD/agent/.config" ikigai mcp --override urn:iki:ledger:=quic://127.0.0.1:1070 --cert-dir agent/gonk --grant agent < agent/check.jsonl 2>/dev/null | LC_ALL=C sort
{"jsonrpc":"2.0","id":1,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{"listChanged":true}},"serverInfo":{"name":"ikigai","version":"0.7.0"}}}
{"jsonrpc":"2.0","id":4,"result":{"content":[{"type":"text","text":"   #1  open    no priority set  Read the notes\n  iri:      urn:iki:ledger:default:item:…\n  key:      agent-task-1\n  filed:    … by urn:iki:host:gonk:client:…\n  updated:  …\n  author:   urn:iki:host:gonk:client:… (verified)\n  committer: urn:iki:host:gonk:client:… at …\n"}],"isError":false}}
{"jsonrpc":"2.0","id":5,"result":{"content":[{"type":"text","text":"denied: `author=urn:iki:gonk:passkey:ada` refused for committer urn:iki:host:gonk:client:…: it is not the committer, the participants graph <urn:collab:participants> does not enroll the committer to act for it (prov:actedOnBehalfOf), and the committer is not an import principal (ledger:Importer). To write anyway, send no author to be the author yourself, or have the host enroll you to act for that principal\nkind: denied; class: denied"}],"isError":true}}
{"jsonrpc":"2.0","id":6,"result":{"content":[{"type":"text","text":"tool `ledger-item__delete` is not available under this capability"}],"isError":true}}
{"jsonrpc":"2.0","id":7,"result":{"content":[{"type":"text","text":"denied: this capability does not hold `urn:cap:ledger:write:acme`. A ledger grant names exactly one ledger — holding a grant over another ledger satisfies the declared family `urn:cap:ledger:write:*` but not this resource, which is the point of naming them\nkind: denied; class: denied"}],"isError":true}}
```

Run without `sort`, the last command prints the same five lines with `id` 1 first and the rest
in any order; an MCP client does not care, because it reads the `id`. (Sent as one file with the
appends, as this page did through `ikigai-cli` 0.1.61, the read by key could overtake the first
append and answer `not found`, which is why the page now waits.)

Read the answers by `id`:

- **2 and 3: one item.** The second append found the key taken and filed nothing; it answered
  with the item that holds it, marked `existing`. The check and the filing are one store update
  in the ledger, so this holds for concurrent retries as well as sequential ones. An agent that
  keys what it files can retry freely.
- **4: the author is the agent.** The item was filed with no `author` argument, so the ledger
  recorded the name of the identity that asked, `urn:iki:host:gonk:client:<fingerprint>`, from
  the certificate the connection was made with, as its committer and its verified author.
- **5: another author refused.** On the QUIC door an `author` must be the caller's own unless the
  owner enrolled the caller to claim it ([The three doors](../machines/doors.md#who-wrote-it)), so the agent cannot file as Ada. This is the residual the socket chapter ended
  on, closed by giving the agent its own door. The refusal's text ends with a line for a program
  rather than a person, `kind: denied; class: denied`. The class tells the agent whether a
  retry makes sense. A `denied` call needs different authority. A store query that runs past
  its time budget comes back once with class `over-budget`. Change the query or ask an
  operator about its budget rather than resending it unchanged. A `transient` failure can be
  retried, and a `retry-after` failure includes a wait in `retry-after-ms:`. An agent reads
  those fields instead of parsing the prose. They are part of the text because the MCP version
  `ikigai mcp` declares (2024-11-05) has no structured slot for them.
- **6: never sent.** The item's delete is not in this session's manifold, so `ikigai mcp`
  refuses the call itself; gonk never sees it, and the refusal is the client's own sentence,
  with no kernel failure to classify.
- **7: sent, and refused by the ledger.** The client's ceiling holds the write *family* (for
  `default`), so the call passes the local check and crosses the wire; the ledger refuses it,
  because a ledger grant names one ledger, with the same `kind: denied; class: denied` line. A
  tool that takes `ledger` as an argument can be asked about any ledger; only a granted one
  answers.

## What the server saw

<!-- transcript: run -->
```console
$ grep 'quic client' gonk.log
ikigai-gonk: quic client … → grant "agent"
$ grep ' door=quic ' .config/ikigai/gonk/log/*.log | LC_ALL=C sort -k3,3 -k7,7
… log:Access urn:iki:ledger:acme:append seq=… door=quic verb=sink outcome=denied dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
… log:Access urn:iki:ledger:default:append seq=… door=quic verb=sink outcome=denied dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
… log:Access urn:iki:ledger:default:append seq=… door=quic verb=sink outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
… log:Access urn:iki:ledger:default:append seq=… door=quic verb=sink outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
… log:Access urn:iki:ledger:default:item:key:agent-task-1 seq=… door=quic verb=source outcome=ok bytes=… dur=… principal=urn:iki:host:gonk:client:… credential=https://ikigai-rs.dev/ns/log#clientCertificate
```

The first admitted connection for this client names its grant; later connections under the same
grant do not repeat the line. One access line per request that reached gonk, each naming the agent,
refusals included. The access lines are sorted by resource and outcome, because the last
run's three requests ran at once and their lines are written as each one finishes, in no fixed
order; unsorted, the log reads the same lines in the order the requests ended. Two things in
the names are worth reading. Every append is logged as `urn:iki:ledger:default:append`: the tool
call carried no `ledger`, the argument's default filled it, and the request went out under the
ledger's full name. And the delete is not in the log at all, because it never left the agent's
machine. A refusal is `outcome=denied` with no `bytes` column: the ledger answered no bytes, only the refusal.

## Wiring it into an agent

An MCP client is configured with a command to start, and this is the command. What the
configuration file looks like is the framework's own; the part that is ikigai's is the line
below, with the server's address and the bundle where the agent's machine keeps it:

<!-- transcript: manual — an agent framework's configuration, and a gonk on another machine -->
```console
$ ikigai mcp --override urn:iki:ledger:=quic://server.local:1062 --cert-dir ~/gonk-agent --grant agent
```

Mount flags go after `mcp`, and they replace the `mount` lines of the agent's own config home
for this process, so nothing else the agent's machine has configured is composed in. A gonk on
the default port opens its QUIC door on UDP 1062.

## What you have now

| caller | how it reaches gonk | under what authority | who the log says |
| --- | --- | --- | --- |
| a browser | HTTP, loopback | anonymous (read only), or a passkey's grant | `anon` reading anonymously, or the passkey |
| `curl`, a hook | HTTP, loopback | anonymous: it reads, and a write is refused | `anon` |
| `ikigai` on this machine | the socket | the owner's, narrowed with `cap seal` | `urn:iki:host:gonk:owner` |
| an agent over MCP | QUIC, with its own certificate | its client's grant on the server, and its own ceiling on the client | the agent's `urn:iki:host:gonk:client:…` |

The agent's tool calls were the ledger's resources by their own names, the same `append`, `item`
and `next` that the page's kernel ran in [the first chapter](../ledger/your-own.md), with the same
contracts. MCP added a way to list them; what made the list safe to hand an agent was the
capability it was computed under, and what made the agent answerable was the door it came in by.

In the next chapter, [Browse roots](../browse/roots.md), gonk serves a repository beside the
ledger, so an item about a file can lead to the file itself.
