# The gonk Book — design note

Not published: mdbook builds `src/`, and this file is beside it. It records what the book is
for, how it is laid out, and how each kind of example is kept true, so the next arc starts
from decisions rather than re-deriving them.

## What it is

A second book in `ikigai-tutorial`, beside The ikigai Book, published at
`https://ikigai-rs.github.io/ikigai-tutorial/gonk/`. Same style (taught from the outside in,
every claim checked), same gates (`mdbook test`, the `book-a11y` contrast and structure gate,
axe over the built pages, the no-kernel check), so the two cannot drift apart. Brian, 2026-10-06:
"A Gonk tutorial like the overall ikigai tutorial … to capture the different ways it can be
used stand alone."

## The outline: one part per standalone use, each building on the last

| part | chapter | kind of example | status |
| --- | --- | --- | --- |
| A ledger of your own | A ledger of your own | cells (wasm) · Rust (`crates/ledger-host`) · transcripts | **written** |
| | The ledger in a browser | transcripts (curl of the pages, the form as `/act`, the SPARQL 1.1 Protocol face of `/sparql` over the union of the caller's graphs and its refusal of a ledger outside the grant, the cross-site write, the foreign `Host` and a read another page LOADS (an image) each a `403` at the edge while a read it NAVIGATES to is answered (gonk PR 100, ledger #880), the anonymous SPARQL budget in the banner, `passkey invite --ledger --browse read`, the access log read back from a `tee`d file) · manual (the passkey ceremony, a browser) | **written** |
| | Checking what you have | transcripts against the real RDF Toolbox build (ledger #2024): `scripts/test-transcripts.sh` runs `scripts/build-toolbox.sh` at `books/ikigai/toolbox.rev` and names the build in `TOOLBOX_DIST`, which the page's manual build block tells a reader to set (not built in the page: a page's `HOME` is the trap, which rustup would fill). A `gonk.toolbox.dist` line naming no directory refused at start, the banner, the header link, `/toolbox`, `/toolbox/page`, `/toolbox/check/{iri}`, the `input:` Turtle, the anonymous `403` on `notes`, a cross-site navigation refused, the socket's missing name, `shapes=` as the second input · manual (the browser: what Validate and SHACL report, read from the same engine in Node when the page was written). Checking a layer entry against its shapes waits for ledger #1996 | **written** |
| | The Dashboard | transcripts over a seed (ledger #2973): `ledger/dashboard/seed.py` writes three ledgers' history through an enrolled import principal, its counts held by the page's blocks; the fragments by `curl`, the validator's `304`, the operator tabs' `403`, the socket door's own empty cache, `backfill-closed-at` · captures (19 images in `ledger/dashboard/img/`, `scripts/capture-dashboard.sh`, a real browser over a scratch gonk, a virtual passkey) · manual (opening a browser, the passkey ceremony). The chart has no hover at this pin, and the capture script fails if one appears | **written** |
| | A lifecycle for your ledger | transcripts (ledger #2956, `ikigai-ledger` 0.18.0): `gated.ttl` and a `gonk.ledger.lifecycle` line as `file` blocks; the same document less its `owl:versionInfo` refused at startup, from a second config home; the lifecycle read back; a move the document does not declare refused naming the legal ones, and a state it does not have; `next` plain and with `drain=` and `state=`, a misspelled drain refused, a blocked item still excluded under a filter; `close` with `evidence=`, an item as evidence and one that does not exist; `item:{id}:history` plain and as JSON; the doctor. It sits in this part because it needs only the owner's socket, and every later chapter can assume it. Who wrote each event is shown in Remote workers, because the socket's lines name no one | **written** |
| | Backing up and restoring | transcripts (ledger #3727, gonk ledger-v0.22.2): `urn:iki:gonk:backup`, `backup:status`, a restore piped from `backup:archive:{name}`, `backup:chunks` forced on a two-ledger store (two pieces, the `gonk-chunks/1` manifest read with `jq`), `restore:chunks`, the merge refusal, and a second gonk on port 1071 serving the restored store · prose (the drill's numbers, from gonk's README, not run here) | **written** |
| An agent's ledger | Over the socket | transcripts: `ikigai --mount "urn:gk:=…/gonk.sock" -c …` (alias), why a mounted read is `[uncacheable]` at the client, the config-home `prefer` line (`XDG_CONFIG_HOME`: the cli has no config-home flag), `cap seal` to a `grants` list, the socket's access lines, and what the seal does and does not bound — a sealed ledger grant's raw `urn:iki:store:graph-update` to its graph refused over the socket since 77ac767 (gonk PR 98, ledger #899; ed43af3 admitted it) while root still writes raw, and a sealed session still filing an item whose `author` names a passkey (the socket runs no author rule); `urn:sparql:select` under the alias (`urn:gk:sparql:select`), its default dataset the union of the graphs the caller may read (two at root, one under a sealed ledger read) and a `graph=` outside the seal refused, a deleted graph and a missing one in the same words (ledger #928); `ikigai-cli` pinned beside gonk | **written** |
| | Over MCP | transcripts: `client add agent --ledger default=write`, gonk serving the QUIC door on 1070, the bundle and a client-side `grants.json` ceiling (`show: ["ledger-*"]`) in `agent/`, `ikigai mcp --override urn:iki:ledger:=quic://… --cert-dir agent/gonk --grant agent` fed JSON-RPC from `file` blocks (stdin is null for a `run` command): the 31 tool names (eight new with `ikigai-ledger` 0.5.0: item state, the assertions, lifecycles, the doctor; two with 0.6.2: an item's `about`; one with 0.9.0: `count`), sorted with `LC_ALL=C`; a keyed append twice (`existing`), the item read by `key:`, its `author` the client's principal; a passkey-shaped `author`, a hidden `ledger-item__delete` and another ledger refused; the access log naming the client, and a ledger-less call logged as `default` (ledger #927, from ledger #782's verified path) | **written** |
| The repository browser | Browse roots | transcripts against a scratch git repository the page creates (`git init`, a commit, a `file`-block `config.toml` root); tree/file/hash/state over the socket, a commit picked up by the watcher without a restart, the signed-out `/browse` notice | **written** |
| | Explain, with a mounted model | Rust (`crates/browse-host`): browse over a scratch directory with a STUB model at `urn:llm:stub:{ask,model}` that counts its calls, so "derive once, then from the archive", the version tag, the content-keyed archive and the cost line are asserted; transcripts: the banner with `--mount` (a socket nothing listens on), `explain-status` answering and `explain` refused `unavailable` over the socket; manual for a real model | **written** |
| Review without a reviewer | One-off review, what a finding is | Rust (`crates/browse-host`, the same stub model): a pass minting two pending findings with stable ids, the archive (no second model call), decline with a reason from the closed set, a `should_panic` reproduction, publish with `reproduced=yes` → an annotation `derived_from` the finding, a decision refused without `revises=`, and the capability split (read / derive / annotate) | **written** |
| | The audit protocol | prose with numbers, cited: round 1 (`claude/research/review-exp-2026-10-03/README.md`: led 0.79 vs unled 1.68 serious per 100k tokens) and round 2 (`review-exp2-2026-10-05/README.md`: frontier per-commit review 0.72 against 1.49–1.99 for unled audits, two auditors per repo), the protocol from `claude/audits/README.md`, and a section on what the evidence is NOT. Both in the private `ikigai-devtools`; the chapter says so | **written** |
| A spec in the repository | OpenSpec in one chapter | prose + the committed tree `crates/openspec-ledger/openspec/` (two capabilities, `board` and `moves`; one change, `add-undo`, with a proposal, a delta spec and tasks), included verbatim; the book's one convention beyond OpenSpec (a task cites its requirement by name in a trailing parenthesis) is stated as the book's | **written** |
| | An openspec/ tree as a graph | Rust (`crates/openspec-ledger`): `ikigai-markdown`'s generic lift plus the mapping at `urn:markdown:mapping:openspec` (`config/markdown/mappings/openspec/mapping.ttl`, a config-home layout: one citation in the lift profile for RFC 2119 keywords, six CONSTRUCTs), lifted per document into the store, asked with `graph-select` over the set of document graphs | **written** |
| | Changes and tasks as ledger items | Rust: two queries over the spec graphs ∪ the ledger graph (`OPEN_TASKS`, `FINISHED`) and `sync_ledger` acting on them, filing each task with `key=<task IRI>` (the `existing` answer on a re-run shown, and that re-run leaving a cached `next` cached, asserted with `Kernel::is_cached` (ledger #929); four concurrent syncs filing three items is a test, and so are the check-then-append's twelve and a hand-filed item without the key being filed again); items `about` the task and its requirement; check a box → close; archive (a real directory move) → close the rest. No cells: `urn:markdown:mapping:{name}` is not built for wasm, and the page would replay a frozen tree | **written** |
| Bridges | Filing roborev findings | transcripts: `client add roborev --ledger default=write` and gonk with its QUIC door; a fixture review (gonk's own test fixture, as a `file` block), `--dry-run`, for real over `--quic … --cert-dir …` and the item read back (authored by the client), the hook's own invocation filing nothing (`already`), a fix-job's prose, a ledger outside the grant `Denied`; the owner's socket as the same-user shortcut (files into `reviews`, authored `roborev`), `--gonk` refused naming both (gonk PR 212, ledger #2075; from ledger #2060 to #2078 the page recorded the HTTP door's `403`); the `[[hooks]]` block | **written** |
| | Importing a kata ledger | transcripts: `client add kata --ledger kata=write`, a fixture export (gonk's test fixture) into a ledger of its own over `--quic … --cert-dir …`, `--dry-run` (it reads the ledger), the import, `next` over the imported links, a re-run, a dry run of a later export naming the one new comment, that export converging; the same export over the owner's socket into `default`; what is lost, the two items' `filed` lines side by side (the client's principal, kata's author) (ledger #774) | **written** |
| | Checking out repositories | transcripts: `file://` scratch remotes, clone, `--write-config`, an update, `--all` with its coverage report, a refusal on a dirty checkout; the timer (manual) | **written** |
| | A fresh machine, end to end | transcripts: checkout → `client add roborev` → start (roots, QUIC door) → kata import over the owner's socket (a one-off, by the owner) → the roborev hook over `--quic` → `next`, in one session | **written** |
| Several machines | The three doors | transcripts: `client add --port 1070` (the QUIC door opens only with a certificate enrolled; `--port` makes the printed `--connect` line right), gonk with `--port 1070` (which moves the QUIC door to UDP 1070 too, since gonk PR 93), one request through each door, the access log read back from a `tee`d file (`door=`, `principal=`: `anon`/`owner`/`-` on HTTP and the socket, and the client's `urn:iki:host:gonk:client:<fingerprint>` on every QUIC request), a QUIC write's author filled with that name and a write naming another principal refused, a refusal at the door's floor that writes no line | **written** |
| | A QUIC client | transcripts: `client add laptop --ledger default=write --browse read --root notes`, `grants.json`, the bundle copied to a second directory (`laptop/`), `ikigai --connect quic://… --cert-dir`, refusals outside the grant (delete at the floor, another ledger at the ledger), a stranger's certificate refused in the handshake (the client is told only "connection lost"), the server's log naming the client; a raw store write to the ledger graph refused at the door, then allowed after `--ledger-graph default --force` (the identity kept); `client list`, `--rotate` with no scope flags (the enrollment moves to the new certificate, same grant, since gonk PR 106) with the old bundle refused, `client remove`; a real second machine is manual | **written** |
| Scripts and sentences | Scripts and sentences in gonk | transcripts, the hub's live run of 2026-10-11 (`claude/research/nl-script-demo-2026-10-11.md`, private) as the checked sequence: a STUB model peer (`crates/model-stub`, `model-stub "$PWD/model.sock"`, a `serve` block) mounted by `gonk.mount`; `client add` with `--script 'team-*=publish'`, `--script 'team-*=run'`, `--worker default --script public=run` and `--nl draft`, and `passkey invite` with the same, the grants read back with `jq`; `open-by-label` published public over the socket and run by anonymous HTTP (CSV) and by the worker over QUIC, which claims and cannot close; the anonymous budget at 3 a minute (a cached answer not counted, a write cutting the cache, the refusal's `500`); anonymous drafting refused before any model call (the stub's log); what the drafter reads of the grounding (`parts=`: the actions counted and left out) unfocused and with `focus=` (ledger #1243; a scratch gonk with 48 roots measured in prose: the whole grounding 4.6 MB and refused, the drafter's parts 110 KB and an unfocused draft saved); the demo's draft with its empty preview, its warning, one repair the stub repeats, and the MARK on its first line (ledger #1242); `as=application/json` attempts (a repair) and `as=text/turtle` PROV-O; a draft absent to another holder of the namespace, the owner's catalog; running a draft refused as a draft, for its author and the owner alike (ledger #1261); a QUIC publish refused; the owner's check (the query piped: cli 0.1.52 fills a source's one required argument from a batch's stdin) and publish; a draft refused over a published name. The signed-in HTTP spelling is `manual` (a passkey ceremony) | **written** |
| Several teams | Two teams, one gonk | transcripts (ledger #1603), the applied form of the ikigai Book's "A query's authority is its dataset" (linked, not repeated): the stub model and a scratch repository `shop` as a browse root; `client add` for `alpha-agent` (`--ledger alpha=write`), `beta-agent` and `manager` (`--ledger alpha=read --ledger beta=read --browse read`), all three with `--script 'report-*=run'`, the grants read back with `jq`; the owner files a `default` notice and two items per team over the socket, one per team `about` the same file; each agent's `urn:iki:ledger:{ledger}:next` and the other's refused; one SPARQL file piped to `urn:sparql:select` by each identity over QUIC and to anonymous `/sparql` (four answers, the union of each caller's graphs); the manager's cross-team join with `graph=` both ledgers, alpha's agent refused naming beta's token, and the same query with no `graph=` refused by name at the pin (store 0.2.23, since ledger #2060; at 3edf830 store 0.2.21 answered it EMPTY; the page tells the reader to name the dataset); a review pass and a published finding over the socket, then a join of both ledgers with browse's annotations by the manager, alpha's agent refused naming the browse graph; `report-alpha-open` published `public=true` at the socket SEALED to the lead's grant (standing in for a passkey), run by alpha's agent and the manager and refused to beta's agent at the graph token (a run grant is not a read grant), `report-everyone` over both ledgers refused at publish (no elevation); the signed-out `/l/alpha` notice, anonymous `/sparql` seeing `default` alone, the public report refused at alpha's graph token (`public` is who may run, not what a run reads); a delete over the socket, `next` without it, quads per graph at root (the graveyard listed) and as the manager (not), `graph=…:deleted` refused, `grants alpha purge` holding the graveyard's read token; `urn:kernel:actions` per identity sorted into files and compared with `comm` (alpha and beta differ only by alpha's report, the ledger tools being `{ledger}` templates; the manager lacks the writer's tools and has 19 of the root's) | **written** |
| Ways of working | Solo on one machine | transcripts: the stub model (`model-stub`, which since this part also answers browse's explain, review and judge asks by their system prompts, at `urn:llm:ask` and `urn:llm:coder:ask`, and names itself at `urn:llm:coder:model`), a scratch repository, a gonk with `--no-quic`; over the socket: file with a body as a comment, `next`, `claim lease=30m`, `renew=true`, one explain derived once (the stub's log shows one ask for two reads), a branch and a commit, a `handback=true` comment with the evidence, the release `from=`, `next` excluding the item as awaiting its dispatcher, the close with a note, the doctor clean · manual (the forge: push, `gh pr create`, CI); **With the starter** (transcripts): the pinned starter cloned and checked out, `new.py --process solo`, `LC_ALL=C ls -A`, the `AGENTS.md` headings, `.gonk/process.toml`, `gonk.py init` over the page's socket (it publishes the sample's four saved queries as the owner) and `status`; the default `solo,workers,spec` and the one refused pair in prose | **written** |
| | Remote workers | transcripts: `client add worker-1 --worker default` and `worker-2`, the grant read back with `jq`, gonk with its QUIC door on 1070, bundles copied to `worker-1/` and `worker-2/`; the dispatcher files two items with briefs piped from `file` blocks (a `-c` batch's stdin fills a content-less sink); over QUIC: `next`, a claim, a second worker's claim refused as a `conflict` and its release of the first's claim `denied` (the claim's principal), a renewal, hand-backs with evidence and releases, a worker's close refused at the grant; over the socket: `next` empty (both awaiting), a close, a `rejects=true` that makes the other ready again, the worker's comment attributed to its principal, the refusals in the access log · manual (a worker machine's agent, worktree and forge); the starter's `tools/worker.py` named as the packaged form, not used; **With the starter** (transcripts): `new.py --process workers` (`tools/worker.py`, `worker/`), headings, `process.toml`, `gonk.py init` over QUIC with `worker-1`'s bundle (the identity and alias rows; the four script publishes `failed` at the worker grant; the enrollment lines elided with `…`) and `status` | **written** |
| | Routing work to agents | transcripts (ledger #2060, from the starter's PRs 36 and 37, ledger #1671 and #1687): `client add hub --ledger default=write` (the router, a machine) and `client add lawnboy --worker default`, the router's principal read from `client list` into a file; the pinned starter cloned as the worker's checkout and `gonk.py init` over QUIC; `worker.py init-agents --name lawnboy --agents claude,codex` (and `plan` refusing the sample's placeholder `routers`), `routers` set with `sed` and a `[repos.library]` block appended (the block `worker_repos.py` writes; it needs GitHub, so it is `manual`); three items filed over the socket; the hub's generated checkout and `gonk.py dispatch` over QUIC, the dispatch comment read back; each loop's `plan` (taken, skipped: no dispatch by a router, a label added since); the owner's socket checkout, `dispatch` refused without `--as`, then `--as urn:iki:gonk:passkey:QWRh` (a stand-in for the owner's passkey) skipped until the operator adds it to `routers`; a router's note and a stranger's comment, and the starter's own `brief_comments` printing them as quoted data (fences turned to tildes with `sed` so the Markdown page can show them); the `gonk-worker@.service` lines; `systemctl` and `worker_repos.py` manual | **written** |
| | Review every commit | transcripts: the stub model as above, a scratch repository with a `post-commit` hook (a `file` block) running `ikigai-gonk review request`, `gonk.review.space`/`grant`/`arm` and the exact reviewer grant (a `file` block for `grants.json`), gonk ARMED (the banner's `review` line), a commit whose hook prints the request id, a wait on `urn:iki:gonk:review:depth`, the stub's log (one review, one judge), the findings listing, the judge's verdict read with `jq`, a decline with a reason and a publish with `reproduced=yes` over the socket, the annotation `derived_from` the finding, `ikigai-gonk findings file demo` filing the published finding (`--dry-run`, then twice: `filed`, then `already`; key `urn:iki:finding:{id}`) and the item it made (gonk 3edf830; the hand step with `key=finding:<id>` it replaces would have been filed twice, ledger #1472); roborev and kata named as tools that implement the process, linked to the Bridges chapters (hub, 2026-10-13) · manual (the signed-in Queue page); **With the starter** (transcripts): `new.py --process review-every-commit` (`hooks/git/post-commit` + `review-on-commit.py`, the `[review]` table), `core.hooksPath`, `gonk.py init` with the hook `ok` and `review` missing (the page's gonk serves `demo`, not the generated repository; prose says what the root line and a restart add) and `status` | **written** |
| | Hub and spoke | transcripts, gonk primitives only (the authors' private hub tooling is named only as that): a goal and two arcs filed with briefs piped from `file` blocks, `parent` and `blocks` links, the hub's claim on the goal (no lease), `next` offering one arc and saying why the others wait, a spoke's leased claim and a second spoke's `conflict`, a hand-back and release, the hub's close making the blocked arc ready, the second arc the same way, the hub's OWN item handed back to a person with "Merge?" and cleared by the person's comment, the closes that release the hub's claims, an arc's item showing its `parent`, the doctor clean · manual (a spoke's worktree, pull request, CI and self-merge); **With the starter** (transcripts): `new.py --process hub` (`tools/hub.py`, `.gonk/templates/brief.md`), headings, `process.toml`, `gonk.py init` and `status` | **written** |
| | Spec first | transcripts: a scratch repository with an OpenSpec change (`proposal.md` and the spec part's `tasks.md` as `file` blocks) committed as the proposal; the seeding written out as the requests a seeder sends (keyed by the task IRI, `about` the task and its requirement, labeled with the change; a re-seed answering `existing`), `blocks` in `tasks.md` order, `next` one task at a time, `count about=` a requirement, a box checked in the same commit as the work, a close by `item=key:…`, the change archived with `git mv`, the remaining closes, `next` empty. The lift is not in gonk, so the seeding is not gonk's; the chapter links the spec part's Rust walk for the host that sends the same requests; **With the starter** (transcripts): `new.py --process solo,spec` (the combining example: `spec` has no roles), headings, `process.toml` with both profiles, `gonk.py init`, `seed --dry-run` (eight tasks, six `blocks` links, asking gonk nothing) and `status` | **written** |
| | Periodic unled audits | transcripts: a two-file shell repository as the audited code (so a reproduction runs in the page with no compiler), the audit's brief as a keyed item claimed by the coordinator, two detached worktrees at the pinned commit, each auditor's reproduction run (a glob-expanded name; a doubled dash), two findings filed one item each (keyed, `parent` the audit, `about` the file, the reproduction in the body), the report's budget, unread scope and one suspicion as a comment on the audit, `next`, a finding closed with its evidence. What an auditor does with its budget is an agent's, and is described, not run; **With the starter** (transcripts): `new.py --process audits,review-every-commit` refused with its reason, then `--process audits` (`tools/audit.py`, `.gonk/templates/audit.md`), headings, `process.toml`, `gonk.py init`, `audit.py … --dry-run` (the item it would file) and `status` | **written** |
| | Harness engineering | prose: Böckeler's model in the book's words (guides and sensors, computational and inferential, stages, categories, the steering loop, templates), the article cited and one short phrase quoted; transcripts, all against the pinned starter (the chapter IS the starter, so it has no separate "With the starter" section): `new.py --process solo`, the harness files listed, one guide and the sensor that `statedBy` it shown with `awk -v RS=` (a paragraph each, not the whole graph), `harness.py check`, `gonk.py init` (its `harness` and `hook` rows), a rule made to FIRE (`report` without `--evidence`) and the firing-log segment read back with `cat` and `harness.py firings`, `gonk.py harness` over the page's socket (the page's gonk is the owner, which loading the graph needs) with its four answers, a second load adding nothing; the steering loop shown: one "rule with no sensor" (`stage-files-by-name`, its guide shown, a sensor for it described) and one "never fired" (`edit-without-live-claim`, silent because the hook is off; the claim released and the hook run by hand with a Claude Code tool call piped in, so it fires) and the three things "never fired" can mean; the namespace (`https://ikigai-rs.dev/ns/harness#` answered 404 when the page was written, so the starter's `vocabulary.ttl` is named as the definition; say it is served only once a GET answers 200); the authors' private tooling named as running a larger harness the same way, no detail | **written** |
| A project of your own | Start a project | transcripts (ledger #1137), all against the pinned starter: `new.py --process solo,spec`, its tests, `status` before and after `init`, the whole `init` report over the socket, the QUIC `init` naming what is missing (the operator's restart is manual) | **written** |
| | A spec change, and the items it becomes | transcripts: a change `waive-first-fee` as `file` blocks, `seed --dry-run`, `seed`, an added task re-seeded (one filed), the re-run writing nothing, an item by key, `count about=`, `next` and why | **written** |
| | Claiming | transcripts: two working trees and holders, a fence, one claim per tree, renewal, a one-second lease run out, `next` and the doctor on it, a plain claim refused, a takeover, the old holder's renewal refused with exit 3, the history; an enrolled `--worker` machine's claim, its principal, `ledger:claimKind` from a published query, its close refused. The person's side is a passkey ceremony, named and linked | **written** |
| | Work, evidence, review, close | transcripts, the stub model (`LIBRARY_REVIEW`) and the repository as a browse root: a real defect reproduced by a small script and fixed by a `file`-block patch, the box checked in that commit, one finding refuted by the same script and declined, `report` refused without evidence, then with gonk's own page as evidence, `reject`, a second report, `close`, the next task ready | **written** |
| | Two agents in one repository | transcripts: two worktrees, the refused second claim and `next` moving on, one claim per tree, a claim on a blocked item (advice, not a refusal), a real race counted to one winner, the Claude Code hook's refusal and pass fed by hand; a table of what claiming does not prevent | **written** |
| | Ask the project in SPARQL | transcripts: `init`'s published queries run, one of the reader's own with a parameter, a public script over HTTP (`gonk.http.ledger`), a spec graph from a small Python lift (not `ikigai-markdown`, which gonk does not link; the chapter says so) loaded with `urn:gk:iki:store:load`, the published join still empty under the script ceiling, the same query through `graph-select` answering | **written** |
| | A workflow of your own | transcripts: `next-for-artifact`, a plan of the reader's own, a writing plan refused at publish, a close-with-evidence check over both places evidence lives at this pin (the close's `ledger:evidence`, `gonk.py close`'s `Evidence:` comment), three closes, one listed | **written** |
| | A model of your own | transcripts with no model: `llm.json` as `file` blocks for Ollama, an OpenAI-compatible server, a QUIC peer (certificate exchange and a second gonk on 1071, port 4470) and a hosted API, each read back with `urn:llm:config` through the real `ikigai serve` and, for two, gonk's mount; a peer whose server is down. The final `urn:llm:ask` needs a model, so it is manual, its output by hand against Ollama on 2026-11-03. Written to what the PINNED cli takes (`ikigai-llm` 0.17.1: `api_key`, not `api_key_secret`) | **written** |
| | A query from a sentence | transcripts, the stub model (`ASK_LIBRARY_*`, which name the `library` graph): a draft and its attempts, a draft the check cannot repair, a draft refused a run, a corrected file checked and published by `init`, the drafts retired. One real model's draft (Ollama, `qwen3:8b`, 2026-11-03) is quoted as such, not replayed | **written** |
| Pages of your own | Pages of your own | transcripts (ledger #3219, gonk PR 295, ledger #3199): the pinned starter cloned and its `faces/template` copied to `faces/open`; three `gonk.face` lines refused at start (no directory, a capital in the name, no directory named); the header link; the trailing slash a relative `app.js` needs (the header link at e08ac9f has none, and `/face/name/app.js` answers `404`); the jail refusing a plain and an encoded `..`, a hidden `.env`, a symbolic link out and a `.sh`, and a `PUT`; the CSP header, and an inline-script page served as written with `script-src 'self'` beside it (that the browser then refuses it is `manual`); a same-origin read `200` and a cross-site one `403` (ledger #880); `notes` refused to the anonymous viewer; the first face built in four steps (`open.js` with no DOM, `app.js`, `index.html` as `file` blocks) and run with **Deno** (`--location` the face's address, `--allow-net` gonk's origin, `DENO_DIR` in the page) printing what the page shows, and `notes` refused in words · manual (a browser, and the starter's browser checklist, none of which this book runs) | **written** |
| | A board for an epic | transcripts: `new.py --face board` printing the line; an epic, five children by `parent`, one `blocks`; a close, a lease, a hand-back; `item.children` against the listing (a closed child only in the first); a child's `links`, `claim` and `awaiting`; the board's own `board.js` run with Deno, every column, then a blocker closed and the blocked child Ready; the label tally and gonk's `/l/default?labels=pin` · manual (the page in a browser) | **written** |
| | Plans, projects and who has what | transcripts: three `gonk.face` lines and three header links; a record with three children, a `related` item and a `blocks` chain; `plan.js` run with Deno, next to land before and after a close; `projects.json` served, replaced by a `file` block, the two listings the project page reads (`ops` refused to the anonymous viewer); a one-second lease run out and the claims read with `kit.js`'s `stateOf`, beside the doctor's `lease-expired`; a table of face versus gonk's pages; live updates as future (ledger #3209, #3210; design ledger #2968) · manual (each page in a browser) | **written** |
| Embedding | The ledger, store and browse in your own kernel | Rust (`crates/embed-host`): one dataset handed to the store and to browse with a `SharerWrites` promise (`in_memory_shared_declaring`) and browse confined to that graph; the stub model; three callers' capabilities (agent, headless reviewer, person) each refused outside its lines; the ledger↔browse join through `graph-select` over both graphs; a cached ledger read asserted with `Kernel::is_cached` | **written** |

**A project of your own sits after "Ways of working" and before "Embedding"** (ledger #1137): its
arc applies every part before it to one generated project, so all its links point backward, and it
uses a gonk where Embedding has none. Its ledger is named `library`, never `default`: at starter
9dd92b3, `seed`'s `APPENDED` pattern needs the `<ledger>#N` display, and `default` answers `#N`, so
`seed` files every task, reports each as failed and links none. Move the warning in "Start a project"
when the starter's pin fixes that. Each chapter regenerates the sample in a new empty directory, so
it stands alone, in the "Catch up" section.

**Pages of your own sits after "A project of your own" and before "Embedding"** (ledger #3219): a
face reads items with `parent`, `blocks`, claims, leases and hand-backs, which the parts before it
teach, so all its links point backward; Embedding stays last. A face runs in a browser, which no
check here has, so each chapter keeps its question in a module with no DOM (`open.js`, the
starter's `board.js` and `plan.js`, `kit.js`'s `stateOf`) and runs that module with Deno against
the page's gonk: the same JavaScript, the same `kit.js` reads, printed. What the page draws is
`manual`. Deno is the version the polyglot tracks use, and `scripts/test-transcripts.sh` now
fetches it before the gonk run and puts it on the gonk pages' PATH; every Deno command sets
`DENO_DIR="$PWD/.deno"`, since Deno otherwise writes its caches under `~/.cache/deno`, which the
trap refuses.

**Several teams sits after "Scripts and sentences"** (ledger #1603): its one chapter uses the
QUIC identities of "Several machines", the review of "Review without a reviewer" and the published
scripts of "Scripts and sentences", so it comes after all three, and before the processes.
**Ways of working sits after "Scripts and sentences" and before "Embedding"** (ledger #1435). Its
chapters are processes that COMPOSE the feature parts: remote workers need the QUIC identities of
"Several machines", review every commit needs the review part and a mounted model, spec first
needs "A spec in the repository", so it goes after every part it links to. Embedding stays last
because it is a different kind of use (no gonk at all), not a process around one. Each chapter has
the same sections in the same order (Who, What runs where, The loop step by step, What holds it,
What it costs and when to choose it, With the starter) so that two chapters can be read side by
side. **With the starter** (ledger #1436's profiles, ikigai-rs/ikigai-gonk-starter PR 26) closes
each one with the same process packaged: the starter's `tools/new.py --process <profile>` run
against the pin below, what the generated repository holds for that profile, and what
`tools/gonk.py init` and `status` say about it against the page's own scratch gonk. The loop above
it stays in gonk's primitives, so the section shows the packaging and teaches nothing the chapter
has not. The guide and
sensor words are Böckeler's, used lightly in those six; **Harness engineering** (ledger #1462) is
the seventh chapter and uses them fully, because its subject is the controls around any of the six
rather than a process of its own. It keeps the five questions, and its loop is the starter's
harness from the first step, so it ends without a "With the starter" section. A chapter on
collaborating across organizations comes later and is not in the outline yet.

Unwritten chapters are mdbook DRAFT entries (`- [Title]()`), listed in the sidebar without a
link, so the outline is visible on the published site and nothing 404s.

## How each kind is checked

- **Runnable in the page.** `crates/gonk-book-wasm` is the page's kernel:
  `ledger_host::kernel()` (the ledger over an in-memory store, with the story clock) under the
  CLI's engine. It compiles for `wasm32-unknown-unknown` (`ikigai-store` has a wasm face; the
  ledger needs nothing more). pages.yml binds it with `wasm-bindgen --out-name book_wasm` into
  `books/gonk/book/wasm/`, so the ONE `js/run.js` (a symlink to the ikigai book's) loads it
  unchanged. Its test runs every cell of a page natively, in page order, against one fresh
  kernel, and compares the output with the page's (with `…` for minted ids and times).
- **Rust.** `mdbook test` with the workspace's deps, as for the ikigai book. Listings are
  included by anchor from the crate that compiles them.
- **Shell transcripts.** `crates/book-transcripts` + `scripts/test-transcripts.sh` (ledger
  #165). A `console` fence of `$ ` lines is declared `run`, `serve` or `manual — why` in a
  comment above it; under `--strict` an undeclared one FAILS. One page is one session: a fresh
  scratch directory that is the working directory of every command, in page order. A `serve` block's one command is started and left running; its expected lines
  are its startup banner. A command naming 1062 or 1060 (ports a live service on this machine
  uses) is refused before it runs. pages.yml runs it in
  a `transcripts` job the deploy needs, with the gonk build cached by revision.
  **How a page names a scratch gonk** (gonk PR 94, ledger #799; in the pin since ed43af3):
  by flags, `ikigai-gonk --config-home "$PWD/.config/ikigai" --data-home "$PWD/.ikigai" …`, and
  `--config-home` on `client` and `passkey invite`, and both on `checkout` (since gonk PR 106,
  ledger #918, in the pin since edb9a3d); never `env HOME=…`. `$PWD`, so a path means the same
  directory in every command (gonk makes a relative home absolute since PR 106, but leaves
  `--socket` as given). A browse root is written with `$PWD` too (`printf … "$PWD"`), because a
  `~` in `config.toml` is the home of whoever runs gonk. One exception, said on its page:
  `ikigai` has no config-home flag, so `socket.md`'s config-home section and `mcp.md` set
  `XDG_CONFIG_HOME` on the command (the checkout pages used to set `HOME` too, until checkout
  took the flags).
  **The check sees a missing flag** (ledger #917, part 2): `HOME` and `XDG_CONFIG_HOME` are NOT
  the page's directory but an empty TRAP beside it, and a page that leaves any file in the trap
  fails, naming the files — which is what a command that forgot `--config-home` or
  `--data-home` does, and what would have landed in a reader's real homes. An empty directory is
  not a write (`ikigai` makes `~/.ikigai/workspace` on every start). A page that truly needs
  `HOME` as its own directory declares it once, with its reason:
  `<!-- transcripts: home — why -->` (plural, a PAGE's declaration; none needs it at 2598192).
  Through 77ac767 the runner set `HOME` to the page's directory for every command, so a forgotten
  flag passed here and was reviewed by eye.
  Since arc 2 two more things: a fence of ANY language declared `file NAME` is written to
  `NAME` in the scratch directory at that point in the page (how a page hands its commands a
  config file or a fixture, since one `sh -c` line cannot hold a heredoc), and a `run`
  command's standard error goes to the same pipe as its standard output, so lines come back in
  the order a terminal shows them. A `serve` command runs in its own process group, which is
  what is stopped at the end of the page, so a serve line may be a pipeline
  (`ikigai-gonk … 2>&1 | tee gonk.log`, which is how a page reads the access log back).
  A command may carry `{{#include PATH}}` of a ONE-line file, which the runner expands as mdbook
  renders it (`book_transcripts::expand_includes`; a range, an anchor or a longer file is an
  error), so a page can name a pinned revision in a command it runs and the line checked is the
  line the reader sees: the "With the starter" sections' `git -C starter checkout --quiet
  {{#include ../../starter.rev}}`.
  To adopt it for the ikigai book: rewrite its `ikigai> ` text
  blocks as `console` blocks of `$ ikigai -c …`, and add the book to the script. The matcher is
  a superset of the old replay's (whole-line `…` as before, plus `…` inside a line).

## Serial-reader continuity (ledger #1623)

The check runs each page in a scratch directory of its own, so every page is standalone by
construction, and nothing the check does notices what a reader going front to back carries in.
Brian, 2026-10-15: in this book chapter 1 started a gonk and chapter 2 said to start one again, on
the same port, as if the first were not still running. So every change to this book keeps
serial-reader continuity:

- **Setup, cleanup, names and state.** A change that adds, moves or removes any of them (a gonk, a
  `model-stub`, a socket, a config home, an enrollment or bundle, an install, a scratch repository)
  reads the chapters before and after it.
- **Say what the reader has.** Every chapter that starts a gonk starts it in a new empty directory
  on port 1070 (the introduction's [A gonk per chapter](src/introduction.md#a-gonk-per-chapter)
  says so once), and before its first `serve` block it LINKS the last chapter that started one:
  "if the gonk (and the `model-stub`) from [that chapter](…) is still running, stop it first, since
  this one takes the same port". The last one is not always the previous page: the review and spec
  chapters run no server, so Filing roborev findings names Explain.
- **Standalone still.** A reader may open any chapter, so earlier setup is acknowledged, never
  deleted.
- **Forward and backward.** A forward reference says so ("later in the book", "at the end of the
  book"); "as in [X]" points backward only. The QUIC door is the one that bites: Over MCP uses it
  before Several machines teaches it, so both say which is which.
- **One name per thing.** A socket is `~/.ikigai/gonk.sock` on a reader's machine and
  `$PWD/.ikigai/gonk.sock` on a page; a client called `laptop` on two pages is two clients.

Checked by `crates/book-urns/tests/book_continuity.rs`, in every book: the `serve` rule above (the
link must name the nearest earlier page with a `serve` block), and a link whose text says the next
or previous chapter must point at the neighboring page in `SUMMARY.md`. Both fail on a reorder. A
term used before it is defined, a cleanup that breaks a later chapter and a stale count ("three
chapters of plumbing") are for review: read the neighbors.

## Dependencies, and the temporary pin

gonk is NOT on crates.io. **For now it is pinned to a git revision** (Brian, 2026-10-06), held
in ONE file, `books/gonk/gonk.rev`, which the book prints its install line from
(`{{#include}}`), `scripts/test-transcripts.sh` installs from
(`cargo install --locked --git https://github.com/ikigai-rs/ikigai-gonk --rev <rev>`), and CI
keys its cache on. Moving gonk is a one-line change. What a move changes for a reader goes into `changes.toml` (the What's
new page), never into the introduction, which names only the current pins and any gap a page shows
(ledger #1616). ⚠ **This is temporary.** Publishing gonk
is Brian's call; what it would take: the crate is already publishable in shape (MIT OR
Apache-2.0, every dependency a published crate, `version = "0.1.0"`), so it is a `just release
ikigai-gonk` preflight, then a decision about whether a server binary with a launchd story
belongs on crates.io at all (`cargo install ikigai-gonk` would then replace the git line, and
the pin would become a version in the same file).

⚠ Each revision installs from its OWN target directory (`target/gonk/<rev>/build`). Moving
the pin from 5050879 to 9b182ff with one shared build directory, `cargo install --git --rev`
called the new revision `Fresh` and installed the previous binary, so the check would have gone
on testing the old gonk under the new pin's name.

**The gonk starter is pinned the same way, in `books/gonk/starter.rev`** (ledger #1436's arc), one
full revision of `ikigai-rs/ikigai-gonk-starter`, never a path into a checkout. It was 38f539e (PR 26,
the process profiles) and moved to c7a501a (PR 30, after PR 29) for Harness engineering: PR 29 is
the harness template (`.gonk/harness/`, `tools/harness.py`, the firing log, `gonk.py harness`) and
PR 30 makes `vocabulary.ttl` the namespace's complete public definition, which the chapter names. It moved to 5342b1f (the starter's main on 2026-10-21, ledger #2060) for Routing work to agents: PR 36 (one loop per agent, `init-agents`, `worker_repos.py`, `gonk-worker@.service`) and PR 37 (a router's dispatch, the required `routers`, comments quoted as data), and the later PRs to 45; every "With the starter" section was re-recorded. It moved to 9dd92b3 (the starter's main on 2026-11-02, ledger #2830), with gonk at 564146c and the cli at 0.2.3, for the worker's renewals, keyed reports, exit 3 and disk floor, shown in "Remote workers"; every page was replayed. It stayed at 9dd92b3 when gonk moved to 0de36f0 (ledger #2956): its later commits on 2026-11-03 are a design note and the hub's close recording evidence, which wait for the starter's next move.
The move changed the other six pages' "With the starter" output in three ways and no other: seven
more generated files, `harness.py` in `tools/`, and a `note harness` row after `layout` in `init`. Each "Ways of working" page clones it the way a reader does, `git clone
https://github.com/ikigai-rs/ikigai-gonk-starter starter`, then checks out the pin through an
include (above). `scripts/test-transcripts.sh` clones it ONCE per revision into
`target/gonk-starter/<rev>/` and runs the pages with git's `url.<that clone>.insteadOf` set in the
environment (`GIT_CONFIG_COUNT`/`_KEY_0`/`_VALUE_0`, so no config file lands in any home): eight
pages make no network fetch, and each still checks out exactly the pinned commit, so the redirect
changes where the bytes come from and never which bytes. The clone's own `main` is put at the pin
on every run, so its HEAD is a branch as GitHub's is: a clone of a repository whose HEAD is
detached prints git's detached-HEAD advice whatever `--quiet` says, and once the starter's `main`
moved past the pin (2026-10-14) every "With the starter" page printed it. Run by hand without it, the same pages
clone from GitHub. No CI cache: the clone is a few megabytes and costs seconds. Moving the pin is
the one-line change plus the pages' output where the starter changed it; the introduction prints
the install line from the same file. What the pinned starter does that a reader may trip on, as
the pages show it: its `init` reports a gonk that binds no `urn:nl:sparql` (no model mounted) as
`unknown … could not ask gonk`, because the pinned cli's `describe` of an unbound name exits non-zero
(0.1.56, and 0.1.61 still),
which `gonk.py`'s `offered()` reads as no answer; and over QUIC with a worker grant `init` tries to
publish the sample's saved queries and prints four `failed` rows before `ready.`. Both are the
starter's to change, not this book's, and the pages say what each row means rather than hiding it.

**`ikigai-cli` is pinned the same way, in `books/gonk/ikigai-cli.version`** (arc 2), and since arc 3
it is installed **with its `quic` feature** (not a default; without it `--connect quic://…` is
refused), into `target/ikigai-cli/<version>+quic/`, under a CI cache key ending `-quic`. It IS on
crates.io, so the pin is an exact version (`cargo install --locked ikigai-cli --version =X`), and
the file is one line read by the introduction's install line, the script and CI's cache key. Choose
the release whose transports gonk's lock takes (`ikigai-ipc`, `ikigai-wire` and `ikigai-web` share
the cli's version: 0.1.38 at 9b182ff, 60cf306 and ad0653b; 0.1.41 at ed43af3, 77ac767 and edb9a3d;
0.1.44 at d9c9bcf, 9704b54 and 9f2e89e; 0.1.52 at 2598192; 0.1.55 at 71ca542; 0.1.61 at 3edf830; 0.1.67 at ca0810b and 930ed24; 0.2.3 at 564146c and 0de36f0; 0.5.0 at f03b6b9), so
the client speaks the server's wire; moving gonk is a reason to look at this file too. At 3edf830
the pin is 0.1.61, gonk's own transports, and the exception below is closed (ledger #1472's arc,
2026-10-14). 0.1.62 was already on crates.io and the rule took what gonk links; both link
`ikigai-core` 0.1.99 as published, so a socket mount's family-scope refusal reads the same either
way. 0.1.63 (the evening of 2026-10-14) changed no transport crate's source, so the rule still
takes 0.1.61. ⚠ **At 71ca542 the pin was 0.1.56, one release PAST gonk's 0.1.55 transports** (ledger
#1365), the one exception so far. The
reason is what a page prints: a client that mounts gonk's socket checks a family-scope floor in ITS
OWN kernel, so "Over the socket"'s refusal is worded by the client's `ikigai-core`, and only 0.1.56
links core 0.1.98 or later (0.1.55 links 0.1.96: replayed with 0.1.55, that page printed the refusal
without core 0.1.97's clause while "A QUIC client"'s, refused at gonk's door, printed it with).
0.1.56 changed no wire. Its one behavior change is the QUIC keep-alive: a 0.1.56 client pings, and a
0.1.55 door does not answer pings while it resolves, so a QUIC call silent for more than 15 s can be
lost (cli's own changelog: upgrade doors before clients). No checked page has such a call (the stub
answers at once); the introduction says so for a reader with a real model. When gonk takes the
0.1.56 transports this pin is back to following gonk's lock. (0.1.42 and 0.1.43 were already on
crates.io when the pin moved to edb9a3d, 0.1.45 and 0.1.46 when it moved to d9c9bcf, 0.1.47 when it
moved to 9704b54, and 0.1.50 when it moved to 9f2e89e; the rule takes what gonk links. At 2598192
gonk linked 0.1.52, the head when the pin moved there; 0.1.53 to 0.1.55 changed no wire, so this pin
stayed with gonk's lock. The ikigai Book's REPL transcripts are a separate check,
`crates/book-urns/tests/book_transcripts.rs`, against a SEPARATE pin,
`books/ikigai/ikigai-cli.version`, which the same script installs into its own root and CI caches
under its own key: this pin follows gonk's lock (but for the exception above), that one follows the
release the ikigai Book's pages were last replayed against. That one is 0.1.63 (the evening of
2026-10-14, the second update wave, which links core 0.1.103 as the book's crates do; 0.1.62 that
morning; 0.1.56 before it, ledger #1365; 0.1.55 before that, ledger #1353), the release the
book's crates lock every cli crate at,
`ikigai-engine` (the in-page cells' grammar) among them, and the replay runs it `--quiet`, which
prints only the answers. Moving the ikigai Book's pin to 0.1.52 waited on the replay: from 0.1.48 a
`-c` batch whose stdin is not a terminal fetches the contract of a bare `source` (stdin might fill
its one required argument) and caches it, and the replay drove a REPL block as such a batch, so
"Twenty minutes, nothing compiled" section 6's `urn:kernel:cache` gained two rows an interactive
REPL never shows. The replay now types a block's lines into the REPL on its stdin, the way a reader
does (ledger #1304).)

The book's crates link the PUBLISHED modules, at the versions that revision takes unless a gap is
recorded below: at 930ed24 (ledger #2078) gonk links `ikigai-core` 0.1.110, `ikigai-ledger` 0.12.0,
`ikigai-store` 0.2.23, `ikigai-browse` 0.19.0, `ikigai-script` 0.3.6, `ikigai-nl` 0.4.0 and the cli
crates at 0.1.67; at ca0810b (ledger #2060) the same but `ikigai-core` 0.1.108; before it, at 3edf830 gonk linked `ikigai-core` 0.1.99, `ikigai-ledger` 0.11.1, `ikigai-store`
0.2.21 (in-memory here, `persistent` off; 0.2.21 is a security floor, ledger #1426–#1429),
`ikigai-browse` 0.18.8 (0.18.2 is a security floor: it never serves `.git`, ledger #1126),
`ikigai-script` 0.3.3, `ikigai-nl` 0.4.0 and the cli crates at 0.1.61, with `oxigraph` 0.5 named
directly because browse takes an `oxigraph::store::Store`. A newer release that gonk does not link
yet waits for the pin, so a transcript and a listing are always answered by the same module, unless
the book needs it first.

**The workspace's crates on ledger 0.23.0** (ledger #3789, 2026-11-16): the root `Cargo.toml` pins
`ikigai-ledger = "0.23.0"`, what gonk 4093c8d links, and the lock moved that one package (its
requirements, core ^0.3.4 and store ^0.5.0, were already met). The gonk pin and the starter did not
move. It closes the gap the move to ledger-v0.23.1 (two notes below) opened: the in-page cells on "A ledger of your own" now say
priorities in words (`priority 1`, `no priority set`), as the page's transcripts do, and so do the
Architecture Book's ledger cells (One mechanism, read two ways; Golden threads), whose manifold now
lists `stalled`, `lapse`, `note` and `item:{id}:notes`. `write_grant` stays four tokens: recording a
session summary is the only write that needs the session graph's, and no page's Rust does it.

**The move to ledger-v0.28.1** (ledger #5211, 2026-12-23): `gonk.rev` moves from
8323924 to a22d71f, the commit tagged ledger-v0.28.1 (ikigai-ledger 0.28.1, ikigai-web 0.8.1).
The pull request first pinned 134c620 (ledger-v0.28.0), whose item Delete refused the empty
`content` argument the CLI's `delete` sends (ledger #5212); 0.28.1 accepts it, so “Over the
socket” and “Two teams, one gonk” keep their plain `delete`. “A ledger of your own” reads an
item's digest, edits the item over the owner's socket and tries the stale digest again. The
in-page kernel still uses ikigai-ledger 0.27.0 and the CLI stays at 0.7.0. The introduction
drops the claim that the transport versions match.

**The move to ledger-v0.27.9** (ledger #5173, 2026-12-20): `gonk.rev` moves from
5bd4c91 to 8323924, the commit tagged ledger-v0.27.9. The ledger and Dashboard chapters teach
in-memory revision polling; Remote workers describes the agent lane, and the ledger chapter
explains narrowed `next`, excluded-set options and deferred revisit dates. The new binary reports
`ikigai-gonk 0.1.6` in the startup banners; Over MCP lists 62 tools and the QUIC chapters
show the deduplicated client admission log. Although ikigai-ledger's 0.27.9 release notes list
`parent` among the narrowing filters, the pinned gonk's `next` contract rejects `parent=1`;
`items` accepts it. The chapter states that distinction. The workspace still holds ledger 0.27.0,
so the new examples run against gonk, not its in-page kernel. The CLI remains at 0.7.0, matching
the new gonk's transport crates.

**The move to ledger-v0.27.2** (ledger #4725 rework, 2026-12-05): `gonk.rev` moves on from f7ee457
(ledger-v0.26.3) to 5bd4c91, the commit tagged ledger-v0.27.2, and this note covers ledger-v0.27.0
(d3d06aa) and ledger-v0.27.1 (118c752) too. The move was needed: at f7ee457 the Dashboard's Cache
tab refused its own operator in a browser, because `urn:cap:kernel:inspect` is one of the scopes a
request without a proof of possession drops (PR 450), and every navigation is such a request; the
Dashboard capture failed with "no stale entry to show". ledger-v0.27.0 is gonk PR 465 (ikigai-core
0.5.7; ikigai-ledger 0.27.1's cross-ledger links), PR 463 (the facet, Harness, views, browse,
feed and inquiry pages update themselves: a clause in the browser chapter's restart section) and
PR 464 (`gonk.store.*` evaluation slots, not taught). ledger-v0.27.1 is PR 468 (the Cache tab's
page draws a note and its script asks for the panel signed; the scope stays proof-bound, ledger
#4731: taught in the Dashboard chapter's Cache section and the browser chapter's list, and
`a11y/capture-dashboard.mjs` now waits for the signed panel and checks that the panel and its
three parts answer the cookie alone `403`), PR 467 (`wait=` on door lines), PR 472 (two glibc
malloc arenas by default), PR 473 (a release binary of `ikigai-gonk` on every `ledger-v*` tag, not
taught: the book still installs from source), PR 474 (the Layers post form is offered on the unproven marker) and
PR 466 (tests). ledger-v0.27.2 is PR 476 (`/auth/session` names the `person`: a sentence in One
person, several devices, and the manual session line) and PR 475 (release signing). The
introduction names the crates ledger-v0.27.2 links (core 0.5.8, ledger 0.27.2, store 0.7.2); the
workspace keeps core 0.5.7, ledger 0.27.0 and store 0.7.1, the same minor releases, so the
sentence says that rather than "the same releases".
The pinned cli moves with it, from ikigai-cli 0.5.3 to 0.7.0 (`ikigai-cli.version`): at
ledger-v0.27.2 gonk's lock has `ikigai-ipc`, `-wire` and `-web` at 0.7.0, and cli 0.7.0 is the
release built on those same transports (0.5.3 was built on 0.5). ledger-v0.27.0 also serves
ikigai-ledger's fair claim queue (`ledger-wait`) at gonk's doors, so Remote workers' waiting
section names it instead of saying a door worker cannot wait. The model chapter's key bullet
now names the `ikigai-llm` cli 0.7.0 links (0.22.0, which reads an inline `api_key` with a
deprecation line).

**The move to ledger-v0.26.3** (ledger #4725, 2026-12-03): `gonk.rev` moves from 2e27158
(ledger-v0.26.2) to f7ee457, the commit tagged ledger-v0.26.3. The install line now prints the
tag, from a new one-line file, `books/gonk/gonk.tag`; `scripts/test-transcripts.sh` still installs
the revision and stops when the tag names any other (`git ls-remote`), and `gonk_pin.rs` checks the
tag's shape and that no page spells it. gonk PRs 450, 452 and 456 bind a passkey session's writes
to the browser that signed in: the browser chapter teaches the binding and the `sessions.json`
upgrade, and the scripts chapter's cookie `curl` block, all of whose writes are now refused, is
replaced by prose that sends `ann`'s scripted work through certificates (no gonk page drafts or
publishes a script at this tag). gonk PR 462's two invite links and `/auth/site` join the public
origin section, and gonk PR 460's named schedules get a worked section in Remote workers. PRs
458, 459 and 461 (pages that update themselves) get a sentence where the Book says to reload.
PR 463 is after the tag and is not described.

**The move to ledger-v0.26.2** (ledger #4579, 2026-11-29): `gonk.rev` moves from ca4070f
(ledger-v0.26.1) to 2e27158, the commit tagged ledger-v0.26.2. gonk PR 455 takes
ikigai-store 0.6.5 and ikigai-throttle 0.6.3: a store read, dump, or count that runs past its
time budget answers `OverBudget` once instead of a retryable `Timeout`. The Dashboard and
operator page keep their time-budget explanations, and a scheduled backup can still fall back
to chunks. The model chapter teaches the peer sector and the `PeerCall` log (gonk PR 453).
The browser chapter names the signed-out session GET (gonk PR 444). The item and Dashboard
lenses (gonk PR 442) are only served to the ikigai-ui workspace and are deferred until they
are served as pages.

**The move to ledger-v0.26.1** (ledger #4482, 2026-11-27): `gonk.rev` moves from f6757f8
(ledger-v0.26.0) to ca4070f, the ledger-v0.26.1 tag. gonk PRs 439–448 fix overlapping index
writes and rebuild enrolled indexes on upgrade, isolate and bound passkey sessions, show agent
sessions on item pages, stream a tenant’s graph under its read grant, protect compiled scripts
with their read grant, and audit each startup exec-scope rewrite. The browser, backup, scripts
and QUIC client chapters teach those changes; the existing readiness wait remains for the ranked
search transcript.

**The move to ledger-v0.26.0** (ledger #4411, 2026-11-25): `gonk.rev` moved from af26ff4 (the tag
`ledger-v0.25.0`) to f6757f8, the tag `ledger-v0.26.0`, and this note covers ledger-v0.25.1 (137264f)
too, which the book skipped: the item asked for the next tag after ledger-v0.25.0, and by the time it
ran ledger-v0.26.0 also existed and carried the word index and the person's Layers cursors the item
names. Between them: gonk PR 431 and 434 (people: a passkey names a person, the migration and
`clients.json.before-people`, `passkey invite --person`, `passkey attach`), 432 (the sensors' first
tick phased to the last), 433 (the upgrade status at start), 435 (the public origin for a TLS proxy),
437 (optional arguments refuse unreadable values), 430 (each ledger's graph in the store's text
index, `phrase=`, `sort=relevance`, `ikigai-ledger` 0.26.1) and 438 (a person adopts its passkeys'
Layers cursors and subscriptions). Every banner and output on the pages is from a replay at f6757f8,
not edited by hand: the serve banner says `ikigai-gonk 0.1.3`, and the browser chapter's banner
shows the new `search` line. The new teaching: The ledger in a browser gains "Most relevant first"
(the offer on a search page, the ranked page's count line and the refusal without a search, CI-run;
the not-ready sentence is prose, since a rebuild is over too quickly on a page's ledger to catch),
"One person, several devices" (the refusal of an invite for a person who does not exist is CI-run;
the invite, `attach` and the upgrade are prose and manual blocks, since a person exists only once a
passkey is enrolled, which no check holds), "A phone through a TLS proxy: the public origin" (a
second gonk with `gonk.http.public_origin` and `public_bind`: its banner's `public` line, the local
listener's anonymous read, the public listener's refusal and its `421`, CI-run; no proxy runs) and
"What an upgrade still needs" (`urn:iki:gonk:upgrade:status` fresh, with an old-shaped grant put
back by hand, and after `client refresh --write`, CI-run); A ledger of your own gains a body
search, `phrase=`, `idempotency-key=` and a decision comment, CI-run; Harness engineering gains a
paragraph on gonk's query sensors and their first tick, prose, since a tick takes a published
`harness-*` script and a wait. ⚠ At f6757f8 a write that lands while a
new gonk's first index build still runs is indexed twice (`documents: 2` for one title; 5 of 5 runs
on a scratch gonk, 0 of 5 after waiting for `state: ready`), and `sort=relevance` is then refused
until a restart. So The ledger in a browser waits for the index status's `state: ready` before its
first write and says why; the other pages need no wait, because their phrase and whole-word
searches fall back to a scan with the same rows. The book's crates stay on core 0.3, as the previous note records.

**The move to ledger-v0.25.0** (ledger #4223, 2026-11-24): `gonk.rev` moved from a818896 (the tag
`ledger-v0.24.2`) to af26ff4, the tag `ledger-v0.25.0`, and this note covers ledger-v0.24.3 (d938b15)
too, which the book skipped. Between them: gonk PR 414 (a ledger search that is exactly `N` or `#N`
goes to that item), 422 (the activity graph over closed log segments), 423 (gonk on `ikigai-core`
0.4.2 and the core-0.4 releases, `ikigai-ledger` 0.25.0), 424 (the Layers page as tabs by
`ik:layerKind`, each at `/layers/kind/{key}`, with a new mark per tab and only the kinds the reader
can read), 376 (the dispatcher views, `urn:iki:gonk:dispatch:{ledger}` and `…:item:{number}`, at
`/l/{ledger}/dispatch` and `/l/{ledger}/item/{number}/dispatch`: a preview, then an acknowledgment
of its exact token), and 427 and 428 (the ledger facet and the Queue badge). The serve banner now
says `ikigai-gonk 0.1.2`. The new teaching: Remote workers' step 5 reads the ledger's dispatcher
view, reads it again unchanged, acknowledges the preview's token and is refused a second use of it,
reads one item's view (its own cursor, not advanced by the ledger's acknowledgment) and shows both
HTTP pages refusing an anonymous caller (`a named principal is required for private cursors`), all
CI-run; The ledger in a browser shows a number search going to its item and a number with no
item said in the status region. The Layers tabs are taught in The ledger in a browser, "The Layers
page: a tab per kind", after the extra scopes it needs: the banner's `layers` line, the sign-in
notice and the two tokens on `/layers` and on a tab's page, a `passkey invite --scope` for them,
and the header count (which carries each tab's new mark) refusing an anonymous caller, all CI-run;
the tabs themselves are prose and a manual address, since they need a layer host and a passkey
session, which no check holds (the reason the Harness filters are addresses, two notes below). The
book has no other page showing the Layers page; its task layers are mounts in "Explain, with a
mounted model" and the lease mirror in Remote workers. Two pages printed something new at the pin
and were re-recorded from a replay: the Dashboard offers an anonymous reader a third tab, Stalled
claims (gonk PR 415, ledger-v0.24.3), which the page now names, and Remote workers no longer says
the Dashboard lists no stalled items; "Scripts and sentences in gonk" counts 275 vocabulary terms
(was 259) and 149 actions offered (was 144), ikigai-vocab 0.4.2 as gonk links it. ⚠ The Queue badge's and the facet's changes
(PRs 427, 428) and the activity graph print nothing a page shows, so no page names them.

⚠ **The book's crates stay on core 0.3** (`ikigai-core` 0.3.5, `ikigai-ledger` 0.23.0) while the
pinned gonk links core 0.4.2 and ledger 0.25.0. The move was tried twice for ledger #4223 and not
committed. Every ikigai crate the workspace pins has a core-0.4 release, and the lock resolves to
one copy of each (core 0.4.2, ledger 0.25.0, the versions gonk af26ff4 locks wherever gonk links
the crate, with `oxigraph` 0.5.13 and `spareval` 0.2.9 as gonk locks them: with 0.5.11 the
lock's `md-5` no longer builds `spareval` 0.2.7). Two crates need code changes (`spreadsheet`:
`Invocation::scope` is crate-private in core 0.4; `two-hosts`: `Error::Denied` takes a `Denial`).
Then `cargo test --workspace` fails twelve targets across The ikigai Book, The ikigai Architecture
and Building ikigai UIs: core 0.4's `urn:kernel:*` listing and the fn crate's new `digest` and
`markdown` endpoints (the Architecture manifold, the grammar-list cell, "A graph face", the
conformance list), `ikigai-ui` 0.6's page head (the scene renderer in place of htmx, in the
inspector's snapshots and the composed page), `ikigai-nl` 0.7's grounding counts, the status
chapter's version claims, and `ikigai-ipc` 0.6 refusing to serve a socket directly in `/tmp`
(owned by root) or under a group-writable directory, which `ttt-host`, `two-hosts` and
`your-endpoints` do in their tests and pages. That is a move of every book's pages, like the
core-0.3 move (`docs/core-0.3-move.md`), and an accessibility review of ui 0.6's page, so it
belongs to its own item. Until then a gonk transcript answers from core 0.4 and ledger 0.25.0
while a cell, a listing or `cargo run` answers from core 0.3 and ledger 0.23.0. The cli stays at
0.5.3 (transports 0.5) although gonk now links transports 0.6.0: the two changed pages replayed
clean with it by hand, and the transcripts job replays every page with it; a page that needs the
0.6 wire moves this pin.

**The move to ledger-v0.24.2** (ledger #3874, 2026-11-20): `gonk.rev` moved from aed0e06 (the tag
`ledger-v0.24.0`) to a818896, the tag `ledger-v0.24.2` (same `ikigai-ledger` 0.24.0). Between them:
gonk PR 398 (`gonk.ui.retry.limit` / `.base`, pages ride out a restart), 401 (the exec split: grants
spell `urn:cap:exec:read:git` / `:gh`, old spellings rewritten once at start with an `-exec-split`
backup and refused afterwards), 405 and 406 (a passkey session's write lapses at 12 h, reads run on to
`gonk.http.session_max_hours`, the same passkey reopens write), 407 (ikigai-ui 0.5.3, `data-ui-write`,
`/auth/session` answering `{}` with no session) and 410 (`grant set`). The new teaching: The ledger
in a browser gains "Write lapses; reading goes on" (prose and an anonymous `/auth/session`
transcript; the session's own answer is a manual block, since no check holds a passkey), "Changing
a grant, and nothing else: `grant set`" (the refusal, `--print`, `--force` and its backup, all
CI-run), and the retry settings under "When gonk restarts" (the book has no configuration chapter
of its own, so they sit where restarts are taught). A QUIC client spells the read scopes and shows
`client refresh --write` rewriting an older grants file; the startup rewrite is said in prose, since
showing it would take a restart of the page's gonk. Review every commit's reviewer grant names
`urn:cap:exec:read:gh`. The install line keeps the full revision (the one CI keys on), which is the
tag's commit. ⚠ The page still says sessions end on restart; gonk's README at a818896 says live
sessions are kept in `sessions.json`. That predates this move and is left for its own item.

**The move to ledger-v0.24.0** (ledger #3807, 2026-11-18): `gonk.rev` moved from 70bc0e9 (the tag
`ledger-v0.23.2`) to aed0e06, the tag `ledger-v0.24.0`, and this note covers ledger-v0.23.3 too,
which the book skipped. ledger-v0.23.3 (gonk PR 391) serves `ikigai-ledger` 0.23.1: `omit=` and
`comments=` on `items` and `next`, and `omitted` on every JSON row. ledger-v0.24.0 (gonk PR 396)
serves `ikigai-ledger` 0.24.0: `match=`, `search=`, `search_mode=` and `whole_word=` on `items`,
`count` and `next`, and `matches` on a JSON row read with a search. Between them are gonk PR 390
(harness packs), 392 (the lapse sweep), 393 (facet counts as JSON), 394 (the sign-in cookie set
`HttpOnly` by the server) and 395 (the Harness page's filters). No grant changed and the cli
stays at 0.5.0. The workspace's crates stay on `ikigai-ledger` 0.23.0: no page's in-page cell
searches or shapes a row, so that gap is open and harmless until one does. The new teaching: A
ledger of your own gains "Finding items", CI-run transcripts of a comment search, a two-word
search with all and any, `whole_word=true` telling `rule` from `ruler`, `matches` under
`omit=body,comments`, and `comments=none` with the plain face's refusal. It adds two comments to
the page's fixture, because no item there held `rule` or `ruler`. Harness engineering gains a
step 7, the Harness page's filters and `gap=`, as addresses and not transcripts, for the reason
the previous note gives (no anonymous browse grant, no passkey in a check); packs are one paragraph
pointing at gonk's README, because the generated repository has none. ⚠ **Not taught here:** the
lapse sweep (gonk PR 392, `gonk.ledger.lapse.every`), which ledger #3728 then taught at the same pin
(Remote workers, "Lapses recorded on gonk's timer", with the feed-waiting pattern beside it; the
Dashboard shows no stalled items at aed0e06, so neither does the page); and the facet counts' JSON
face. The ledger in a browser says the server now sets the session cookie
(`HttpOnly; SameSite=Strict`, gonk PR 394), in prose, since signing in is a manual block; the
cookie keeps its name, so the `-b 'gonk_session=…'` lines of Scripts and sentences in gonk stand.
gonk's own README at aed0e06 still says the page's script sets the cookie, but the code and
tests of gonk PR 394 say the server does, and the book follows them.

**The move to ledger-v0.23.2** (ledger #3784, 2026-11-16): `gonk.rev` moved from 4093c8d (the tag
`ledger-v0.23.1`) to 70bc0e9, the tag `ledger-v0.23.2`: gonk PR 387 (the Harness pages: every
harness resource answers `text/html` to a browser, the index grouped by guide) and gonk PR 388
(library faces, `gonk.face = "<name> <directory> library"`). Both tags take `ikigai-ledger` 0.23.0
and the same crates, so the open ledger gap the previous note records is unchanged, and no grant
changed. The cli stays at 0.5.0. What the move changed on the pages: the refusal of a one-word
`gonk.face` line now shows both forms. Harness engineering's transcripts pass unchanged at this pin. The new teaching:
a library face in Pages of your own. ⚠ The Harness pages are NOT taught yet: the anonymous HTTP
caller holds no browse grant, a signed-in session needs a passkey ceremony no check can run, and
ikigai 0.5.0 over the owner's socket resolves no `urn:iki:harness:*` name, so no CI-run transcript
here can show them; that is left open. ⚠ **The starter stays at a4f6dde**, though
starter PR 95 (2a5f08c) adds checks the harness chapter could show: its move changes what `new.py`,
`harness.py check` and `gonk.py harness` print on every Ways of working page, and is left to a
change of its own.

**The move to ledger-v0.23.1** (ledger #3783, 2026-11-16): `gonk.rev` moved from f03b6b9 (the tag
`ledger-v0.22.2`) to 4093c8d, the tag `ledger-v0.23.1`. Between them are ledger-v0.22.3 (label chips on
an item page link to their ledger listings), ledger-v0.23.0 (8c70fcc, gonk PR 385: `ikigai-ledger` 0.23.0)
and ledger-v0.23.1 (gonk PR 386: `ikigai-gonk client refresh`). It links `ikigai-ledger` 0.23.0 and
otherwise the crates f03b6b9 links; the cli stays at 0.5.0, whose transports it still takes, and the
starter stays at its pin. The workspace's crates moved to `ikigai-ledger` 0.23.0 in a change of their
own (ledger #3789, 2026-11-16, below), so no version gap is open. What the move changed on the pages: every role `grants_for` mints names the new session graph
(`urn:iki:ledger:graph:{ledger}:session`; its store read for every role, its write for worker, write,
delete and purge), so each grant listing and scope count grew; the summaries-only grant pairs with
that graph's read and no longer with the ledger graph's, so Remote workers' `metrics` identity is now
narrow at the store too; and the plain face says priorities in words (`priority 1`, `no priority set`
for `p1`, `p-`), a comment's stamp as `comment by … at …:`, `next`'s exclusions as `1 open item` and
`2 open items`, and the doctor's remedy on a line of its own that names its finding. The manifold and
the grounding gained the new resources (`note`, `item:{id}:notes`, `stalled`, `lapse`, and `sessions` as
a Sink). The new teaching: `client
refresh` (A QUIC client), the session graph and the `sessions` plan/move (Remote workers), and stalled
claims, the lapse sweep and dispatch notes (Remote workers). The Harness page and query sensors are
in this tag but are not taught here: they were reworked after it, and wait for the next pin.

**The move to ledger-v0.22.2** (ledger #3727, which took over #3668, 2026-11-14): `gonk.rev` moved from
dfd985e (ledger-v0.21.8's behavior, tutorial PR 301) to f03b6b9, the tag `ledger-v0.22.2`. It links
`ikigai-core` 0.3.5, `ikigai-ledger` 0.22.0, `ikigai-store` 0.5.0, `ikigai-browse` 0.22.0, `ikigai-script`
0.5.0, `ikigai-nl` 0.6.0 and the door crates at 0.5.0, exactly what the workspace locks since tutorial PR 309
(core 0.3), so no version gap is open and the lock did not move. The cli moved with it, from 0.2.3 to
0.5.0: gonk took the 0.5.0 transports at gonk PR 342 (2026-11-10), and the pin had stayed at 0.2.3 through
PRs 300 and 301, so this move closes that gap too. cli 0.5.0 changed what several pages print: the
version lines, `cap seal`'s floor sentence, a refused client named as `denied … not admitted`, the
socket's own name in a mounted "no endpoint" error, `api_key_secret` in `llm:config`, and `ikigai serve`,
which now requires `clients.json` enrollment and refuses a key under a directory others can write
(A model of your own enrolls gonk's certificate and tightens the directories). The starter stayed at
a4f6dde, its main that day. The new pages and sections are in `changes.toml`; "Backing up and
restoring" is new.

**The eighth move, for faces** (ledger #3219, 2026-11-06): `gonk.rev` moved to e08ac9f (gonk PR
295, ledger #3199), the first gonk that serves `gonk.face`. It links `ikigai-browse` 0.20.8 (one
patch past dce6578's 0.20.7) and otherwise the same crates; the cli stays at 0.2.3, whose transports
it links. The starter moved with it, from 8958273 to 1766b42 (starter PR 78, ledger #3218: `faces/`,
`new.py --face`, `init --face`), so every generated repository now carries `faces/`. What that
changed on the other pages is in `changes.toml`.

**The seventh move, for the Dashboard** (ledger #2973, 2026-11-03): `gonk.rev` moved to dce6578, gonk's main that day, with the Dashboard's polling (#2967), its Ledgers and Agents tabs (#2971) and its Cache and System tabs (#2972). It links `ikigai-ledger` 0.18.1, where the workspace's crates stay at 0.18.0: `cargo update -p ikigai-ledger --precise 0.18.1` also dropped `md-5` and `sha1` 0.11 from the lock, and `spareval` then does not compile, too much to carry for a patch no page shows (0.18.1 makes `counts` faster on a large ledger). Core, store and browse are where the paragraph below leaves them, so three patch differences remain.

**The sixth version gap is CLOSED** (ledger #2956, 2026-11-03): `gonk.rev` moved to 0de36f0, gonk's main that
day and one commit past the tag `ledger-v0.18.0` (d02ac2b; the commit between them is gonk PR 273, the Queue
badge and the other accessibility fixes). It links `ikigai-core` 0.2.11, `ikigai-ledger` 0.18.0, `ikigai-store`
0.3.3, `ikigai-browse` 0.20.7, `ikigai-script` 0.4.0, `ikigai-nl` 0.5.0 and the door crates at 0.2.3, while the
workspace's crates lock core 0.2.12, ledger 0.18.0, store 0.3.3 and browse 0.20.6. The two patch differences
remain, and no page shows either. Browse stays at 0.20.6 because `cargo update -p ikigai-browse --precise 0.20.7`
also re-resolved `oxrdf`, `spareval`, `spargebra` and `sparopt` from `rand` 0.9 to 0.8 and `windows-sys` from 0.61
to 0.52, too much to carry for a patch no page shows. The gap opened at ledger #2830 (2026-11-02), when gonk
linked ledger 0.17.0 and the crates locked 0.13.1, so a cell or a listing showed no committer, no verified or
claimed author and no events. Ledger #2956 moved the crates first, in a change of its own because every book's
crates share them (they were one release AHEAD of the pin for one commit), and then this pin. Replayed against
every cell and listing, no gonk Book page moved on the crates' move; The ikigai Architecture's manifold printed
the new action names and was re-recorded.

**The earlier gap was CLOSED** (ledger #2078, 2026-10-22): at 930ed24 gonk links the releases the
book's crates take, `ikigai-core` 0.1.110 among them. From ledger #2060 (2026-10-21) it was closed
but for one patch: ca0810b linked `ikigai-core` 0.1.108 against the book's 0.1.109, which no page
showed. The fifth gap, recorded next, closed then: **it was OPEN, by decision** (2026-10-14, the update wave). The hub's wave moved every ikigai pin to
its crate's newest release, ahead of gonk's lock, and the evening's wave moved them again, so the
book's crates take `ikigai-core` 0.1.103, `ikigai-ledger` 0.12.0, `ikigai-store` 0.2.23,
`ikigai-browse` 0.18.9, `ikigai-script` 0.3.6 and the cli crates at 0.1.63, while the pinned gonk (3edf830) links core 0.1.99, ledger 0.11.1, store 0.2.21,
browse 0.18.8, script 0.3.3 and cli 0.1.61. Only one page prints differently because of it, checked by
replaying every transcript and running every cell and listing: Two teams, one gonk sends a query
naming a `GRAPH` outside its set (which store 0.2.22 refuses rather than answering empty) and says
so where it shows the empty answer; no console reads a ledger item's
JSON face (where 0.12.0 adds `"children": []`), and no page shows a typed selection or a trace
of a `urn:kernel:*` operation through gonk (core 0.1.102 and 0.1.103). The gap closes when the pin moves to a
gonk that links those releases; until then a page that comes to show one of those differences says
so where it shows it. There were four gaps before this one, all CLOSED by moving the pin; the last
was closed 2026-10-12 (ledger #1365) by moving the pin to 71ca542, which linked core 0.1.99,
ledger 0.11.0, store 0.2.19, browse 0.18.8, script 0.3.3 and nl 0.4.0, as the book's crates then
did.
From tutorial PR 111 and PR 112 (2026-10-12) the book's crates took `ikigai-core` 0.1.98,
`ikigai-ledger` 0.11.0, `ikigai-store` 0.2.19 and `ikigai-nl` 0.4.0 while the pinned gonk (2598192)
linked core 0.1.96, ledger 0.9.0, store 0.2.15 and nl 0.3.0, and the `ikigai` both books replayed
(cli 0.1.55) linked core 0.1.96: "Your own ledger", "Over the socket" and "A QUIC client" showed
gonk refusing `urn:cap:ledger:delete:*` without the clause core 0.1.97 adds (`; any grant under …`)
and said so in prose, and "Scripts and sentences in gonk" printed nl 0.3.0's "no attempt within the
bound of 3 did better" for a draft whose repair repeated attempt 1. Moving the pin also changed what
a mounted peer that cannot be reached says ("the last 1 dial(s) failed; the next is held off for …
more", the cli 0.1.55 transports gonk now links). Before that, from the morning `ikigai-script`
0.3.3 and `ikigai-nl` 0.3.0 were published (2026-10-11, tutorial PR 108) until the pin moved to
2598192 (ledger #1299), the book's crates took them while the pinned gonk (9f2e89e) linked script
0.3.0 and nl 0.2.1, so "Scripts and sentences in gonk" printed the older answers (`graph=`, an empty
preview neither repaired nor marked, a draft's author refused for `urn:cap:lisp`) and said in prose
what the newer releases do. From ledger #1198 (2026-10-11) until the pin moved to 9f2e89e (ledger
#1245) the book's crates took `ikigai-ledger` 0.9.0 while the pinned gonk (9704b54) linked 0.6.2, so
part 5's walk asked `count` and no transcript could; the crates' item-count tests then counted
through `items`' footer (`3 item(s)`), and since the move they ask `urn:iki:ledger:count`, the
figure part 5 cites. Before that, from the morning `ikigai-ledger` 0.4.0 was published until the pin
moved to ad0653b (gonk PR #86, the keyed bridges), the book's crates took 0.4.0 while the pinned
gonk linked 0.3.0, so no transcript could use `key=` against gonk. ⚠ When the book's crates must
move ahead of gonk again, say so here, in the
introduction, and on the page whose transcripts cannot follow.

**`ikigai-markdown`** is taken at 0.1.0 from crates.io. Until it was published (2026-10-06) it was
pinned the way this book pins gonk, to one full git revision of its public repository, never a
path or a branch; that is the rule for any dependency the book needs before it is published.
**`ikigai-ledger` 0.4.0** (the keyed append) arrived the same day. Part 5 was first written on
0.3.0 and made its sync idempotent with a query (`FILTER NOT EXISTS { ?item ledger:about ?task }`),
which two concurrent syncs defeat; it now passes `key=<task IRI>` to `append`, branches on the
`existing` answer, and the chapter says what the key fixed. Its figure for the old way (four syncs,
twelve items for three tasks) is a test, `check_then_append_syncs_file_every_task_once_per_sync`,
with a barrier between each sync's question and its appends, so the number is pinned rather than
remembered from one run.

**No real model, anywhere checked.** A chapter that needs one binds a stub at `urn:llm:` (see
`crates/browse-host`): two names, `urn:llm:stub:ask` and `urn:llm:stub:model`, answering a fixed
explanation or a fixed review by the system prompt. Where the model must be gonk's own MOUNT
(drafting, in "Scripts and sentences in gonk"), the stub is a PROCESS: `crates/model-stub`'s
`model-stub <socket>` serves `urn:llm:ask` and `urn:llm:config` over `ikigai-ipc`, answering by the
ask the prompt carries and logging every ask (and, since "Ways of working", `urn:llm:coder:ask` and
`urn:llm:coder:model` too, answering browse's explain, review and judge asks by their system
prompts, so a scratch gonk with a browse root explains, reviews on a commit and judges through a
real mount), and `scripts/test-transcripts.sh` builds it and puts
it alone on the gonk pages' PATH (`target/model-stub/bin`). browse cannot tell a stub from a mount, so
everything about the archive and the findings is shown for real; what a real model would SAY is
the one thing not shown, and the chapters mark it `manual`.

## Layout of the site

One Pages artifact. `scripts/assemble-site.sh` puts each built book where its `book.toml`'s
`site-url` says, relative to the ikigai book's (`/ikigai-tutorial/` → the root,
`/ikigai-tutorial/gonk/` → `gonk/`), so the layout is stated once per book. The books
cross-link relatively (`../index.html` from here, `gonk/` from the ikigai book's "Where to go
next"), and `a11y/links.mjs` checks every relative link in the ASSEMBLED site, so a cross-book
link that would 404 fails the build.

## Shared assets

`css/a11y.css`, `css/run.css`, `js/a11y.js` and `js/run.js` are symlinks into
`books/ikigai/`. One contrast repair and one cell script; `book-a11y` measures this book's own
cascade, so a repair that does not hold here fails here.
