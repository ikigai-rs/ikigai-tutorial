# The manifold, and the UI that falls out of it

In [Resolve the viewer's authority once](spine.md), you narrowed a capability and saw a write
refused. This chapter asks the kernel a question that authority answers directly: **what can I do
here?** The answer is the **action manifold** — the set of
actions available to the caller *under their capability* — and the quiet claim of this chapter is
that the manifold a safe agent reads and the action list a page draws are **one list**.

## Watch the list narrow

File an item, then ask the kernel for the whole manifold. Under full authority it is long: every
ledger action, every store query, the kernel's own meta endpoints.

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:append Translate the research note'>
<pre class="ikigai-run-expected">#1 urn:iki:ledger:default:item:…
[uncacheable]</pre>
</div>

<div class="ikigai-run" data-cmd='source urn:kernel:actions'>
<pre class="ikigai-run-expected">urn:iki:ledger:lifecycle:{name}
urn:iki:ledger:policy:{name}
urn:iki:store:graph-written:{graph}
urn:iki:store:graphs
urn:kernel:actions
urn:kernel:aliases
urn:kernel:cache
urn:kernel:cached
urn:kernel:catalog
urn:kernel:constraint
urn:kernel:cut
urn:kernel:dependents
urn:kernel:explain
urn:kernel:scheduler
urn:kernel:threads
urn:kernel:topology
urn:kernel:uncached
urn:kernel:validate
urn:iki:ledger:ledgers
urn:iki:ledger:{ledger}:item:{id}
urn:iki:ledger:{ledger}:item:{id}:closed
urn:iki:ledger:{ledger}:item:{id}:holder:{holder}
urn:iki:ledger:{ledger}:item:{id}:sessions
urn:iki:ledger:{ledger}:item:{id}:state:{value}
urn:iki:ledger:{ledger}:sessions
urn:iki:ledger:{ledger}:wait:item:{id}
urn:iki:store:graph-info
urn:iki:store:graph-update
urn:iki:store:info
urn:iki:store:update
urn:iki:ledger:{ledger}:backfill-closed-at
urn:iki:ledger:{ledger}:claim
urn:iki:ledger:{ledger}:history
urn:iki:ledger:{ledger}:item:{id}:about
urn:iki:ledger:{ledger}:item:{id}:history
urn:iki:ledger:{ledger}:item:{id}:state
urn:iki:ledger:{ledger}:label
urn:iki:ledger:{ledger}:lapse
urn:iki:ledger:{ledger}:offers
urn:iki:ledger:{ledger}:stalled
urn:iki:ledger:{ledger}:sweep-replays
urn:iki:store:load
urn:iki:ledger:{ledger}:counts
urn:iki:ledger:{ledger}:doctor
urn:iki:ledger:{ledger}:purge
urn:iki:store:dump
urn:iki:ledger:{ledger}:defer
urn:iki:ledger:{ledger}:item:{id}:notes
urn:iki:ledger:{ledger}:link
urn:iki:ledger:{ledger}:note
urn:iki:ledger:{ledger}:reopen
urn:iki:ledger:{ledger}:transition
urn:iki:store:ask
urn:iki:store:construct
urn:iki:store:describe
urn:iki:store:graph-ask
urn:iki:store:graph-construct
urn:iki:store:graph-describe
urn:iki:store:graph-select
urn:iki:store:select
urn:iki:ledger:{ledger}:decision
urn:iki:ledger:{ledger}:close
urn:iki:ledger:{ledger}:comment
urn:iki:ledger:{ledger}:append
urn:iki:ledger:{ledger}:next
urn:iki:ledger:{ledger}:count
urn:iki:ledger:{ledger}:items
[computed]</pre>
</div>

Now narrow your authority to a **reader's** — the ledger-read family and the store-read family —
and ask again:

<div class="ikigai-run" data-cmd='cap urn:cap:ledger:read:* urn:cap:store:read:graph:*'>
<pre class="ikigai-run-expected">narrowed — capability: urn:cap:ledger:read:*, urn:cap:store:read:graph:*</pre>
</div>

<div class="ikigai-run" data-cmd='source urn:kernel:actions'>
<pre class="ikigai-run-expected">urn:iki:ledger:lifecycle:{name}
urn:iki:ledger:policy:{name}
urn:iki:store:graphs
urn:kernel:actions
urn:kernel:validate
urn:iki:ledger:ledgers
urn:iki:ledger:{ledger}:item:{id}
urn:iki:ledger:{ledger}:item:{id}:closed
urn:iki:ledger:{ledger}:item:{id}:holder:{holder}
urn:iki:ledger:{ledger}:item:{id}:state:{value}
urn:iki:store:graph-info
urn:iki:ledger:{ledger}:claim
urn:iki:ledger:{ledger}:item:{id}:history
urn:iki:ledger:{ledger}:item:{id}:sessions
urn:iki:ledger:{ledger}:item:{id}:state
urn:iki:ledger:{ledger}:stalled
urn:iki:ledger:{ledger}:wait:item:{id}
urn:iki:ledger:{ledger}:counts
urn:iki:ledger:{ledger}:doctor
urn:iki:ledger:{ledger}:item:{id}:notes
urn:iki:ledger:{ledger}:sessions
urn:iki:ledger:{ledger}:transition
urn:iki:store:graph-ask
urn:iki:store:graph-construct
urn:iki:store:graph-describe
urn:iki:store:graph-select
urn:iki:ledger:{ledger}:next
urn:iki:ledger:{ledger}:count
urn:iki:ledger:{ledger}:items
[computed]</pre>
</div>

`append`, `comment`, `close`, `claim`, `link`, `graph-update` are **gone**. Not grayed, not
disabled — absent. The manifold narrowed because it is computed *from your capability*, and a
capability that cannot write has nothing to say about a write action.

## Why this is the user interface, not a report about it

This is the crossover worth stating plainly: **an agent's tool list is the manifold under its
capability, and a page's action list is the manifold under the viewer's capability — one sentence.**

A page built this way draws its buttons from the manifold and its forms from each action's
self-description (its argument names, their types, which are required, which take an enumerated
value). An action outside the viewer's capability families is not rendered, so there is no
disabled button inviting a person to wonder why. An offered action can still be refused for a
particular ledger or graph, as the next section shows. Both the agent's tool list and the human
UI use the same menu; the kernel checks the exact authority when either makes a request.

Put your authority back:

<div class="ikigai-run" data-cmd='cap reset'>
<pre class="ikigai-run-expected">reset to identity — capability: root (full authority)</pre>
</div>

## The manifold over-offers on purpose; the check is exact

There is a subtlety here that is itself a lesson. The manifold matches on a **family**: an action
appears when you hold *some* grant under its declared prefix (`urn:cap:ledger:read:*` means "some
ledger-read grant"). But a ledger grant names **exactly one ledger**, and a store-read grant names
**exactly one graph**. So holding the family wildcard is enough to be *offered* `next`, and not
enough to *resolve* it. Running `source urn:iki:ledger:next` under the reader capability above,
before `cap reset`, gives:

```text
error: denied: this capability does not hold `urn:cap:ledger:read:default`. A ledger grant names exactly one ledger — holding a grant over another ledger satisfies the declared family `urn:cap:ledger:read:*` but not this resource, which is the point of naming them
```

This is deliberate, and it is the right shape. The manifold is a **menu**, and a menu may list a
dish the kitchen then declines to serve you; what it must never do is *omit* a dish you could have
had. Over-offering on the family and enforcing on the exact grant keeps the menu complete while the
kernel's check stays the only authorization. The declaration a UI reads is the wildcard; the
authority the kernel spends is exact.

## The consent screen is the grant, rendered

When a person delegates — to a teammate, to an agent — the screen that asks them to approve it is
not a separate security dialog. It reads the **same grant** the last chapter described and the same
self-description the manifold's forms come from, and it shows the attenuation **as a diff in human
words**: "this delegate gets *read* on *your project's ledger* — a subset of your *read and write*."
The security object (grantee, scope, expiry) and the UX surface (a sentence a person can approve)
are one record read twice. The devices-and-sessions page is the same grant from the other side: a
list with "last used" and a revoke button per row.

## Denied is not NotFound, and the difference is a UX decision

You saw a refusal above that named the missing scope. That is the **non-sensitive** case: the
kernel separates "you may not" (Denied) from "there is nothing here" (NotFound), and where
existence is not a secret it serves the Denied *plus* an explanation — the withheld-notice, which
tells a person (and an agent) exactly which authority would admit the action.

But an explanation is itself a signal that the thing exists. For a **sensitive** resource — one
whose very presence should not leak to someone who may not see it — the kernel collapses Denied
into NotFound: the "you may not" and the "there is nothing here" become the *same* response, so a
probe cannot tell them apart. The one hard rule underneath both cases is security-motivated and
non-negotiable: a refusal is never dressed up as a successful page. Whether a resource explains its
refusal or hides its own existence is a per-resource sensitivity decision — the same mechanism, the
error experience and the confidentiality control, turned to the light twice.
