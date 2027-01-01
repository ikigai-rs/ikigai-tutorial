# Dependencies and the cost of a read

In [Spaces that wrap spaces](../overlays/overlays.md), you saw governors bound a request's
work. This chapter turns to the cost of repeating that work.

The Web caches by URL: a resource carries a time-to-live or a validator, and a client re-fetches
when the clock says so or the validator changes. That is a guess about staleness, made per
resource, in advance. ikigai does something exact instead. The kernel tracks **what each answer was
made from** — its **dependencies** — and when something an answer depended on changes, it cuts
precisely the threads that lead to it, and nothing else. (A **golden thread** is the declared
kind: a name an application chooses for state the kernel cannot see, which its answers declare and
its writer cuts. Both are threads, and an answer carries both in its dependency set.) This chapter
is the system's accounting: caching, dependencies, and why "add a source to this resource" is a line in the ledger, not a
free gesture.

## Watch a thread cut and a view recompute

File two items, then read the second item:

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:append priority=0 Translate the research note'>
<pre class="ikigai-run-expected">#1 urn:iki:ledger:default:item:…
[uncacheable]</pre>
</div>

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:append priority=1 Wire the live cells'>
<pre class="ikigai-run-expected">#2 urn:iki:ledger:default:item:…
[uncacheable]</pre>
</div>

The first read is **computed** — the kernel did the work:

<div class="ikigai-run" data-cmd='source urn:iki:ledger:item:2'>
<pre class="ikigai-run-expected">   #2  open    priority 1  Wire the live cells
  iri:      urn:iki:ledger:default:item:…
  filed:    …
  updated:  …
[computed]</pre>
</div>

Ask again, unchanged. The second read is **cached** because its dependencies have not moved:

<div class="ikigai-run" data-cmd='source urn:iki:ledger:item:2'>
<pre class="ikigai-run-expected">   #2  open    priority 1  Wire the live cells
  iri:      urn:iki:ledger:default:item:…
  filed:    …
  updated:  …
[cached]</pre>
</div>

Now **close** item #2. The write cuts the threads that the item's answer depends on:

<div class="ikigai-run" data-cmd='sink urn:iki:ledger:close item=2 Wired.'>
<pre class="ikigai-run-expected">closed #2 (done)
[uncacheable]</pre>
</div>

Read the item again. Its answer is **computed** again and shows it closed:

<div class="ikigai-run" data-cmd='source urn:iki:ledger:item:2'>
<pre class="ikigai-run-expected">   #2  closed  priority 1  Wire the live cells  (done)
  iri:      urn:iki:ledger:default:item:…
  filed:    …
  updated:  …
1 comment(s):
  comment by (unattributed) at …:
    Wired.
[computed]</pre>
</div>

That is the mechanism in six cells. The item depends on the graph because its answer was
computed from it: the kernel recorded what it read, and the store's answers declare golden
threads for the graph. Closing the item wrote the graph and cut those threads, so the item
recomputes on the next read. A cached answer whose dependencies the close did not touch stays
cached. This is cache invalidation that follows from naming dependencies honestly.

The ranked `next` view reads the live clock, so since ikigai-core 0.5.9 its answer is
uncacheable: it can change with time even when the graph does not.

## A swap, and what it recomputes

A write changes what a name answers. A **swap** changes which doors answer at all, while the
kernel runs. Two kinds of space do it, and *The ikigai Book* teaches both in [A space that
changes while it runs](../../applied/live-space.html#a-swappable-space-doors-built-in-rust):

- **A swappable space** (`Swappable`, `SpaceKind::Swappable`): a space with a fixed name whose
  doors a host builds in Rust and replaces in one call. The topology graph shows it as
  `ik:SwappableSpace`, with `ik:space` pointing at the arrangement in force.
- **A dynamic space** (`DynamicSpace`, `ik:DynamicSpace`): a swappable space whose new arrangement
  comes from a declaration, a resource someone writes.

For the accounting, a swap is two operations the kernel already has:

- **A cut of the space's own thread.** When resolution reaches the space, the kernel records that
  thread as a dependency of the answer. Nobody declares it. This holds for a hit, and for a miss that
  a later space answered. The cut invalidates all of those answers, including the answers of doors
  the swap kept: the cut is coarse. One case needs care. An answer resolved inside a named level or
  confinement carries the thread only if that frame was wrapped with it. A dynamic space wraps the
  frames it builds. A host that swaps in its own must wrap them with `Swappable::frame`.
- **A bindings change.** It cuts `urn:kernel:bindings`, so the catalog, the manifold and every
  description recompute.

A swap invalidates the answers the space served and the faces derived from the bindings; each
recomputes when next read. A cached answer that neither reached the space nor depended on the
bindings stays cached.

## Cacheability is only as good as the least-cacheable dependency

Here is the trap, and it is the one thing from this chapter to carry away. Effective cacheability
**propagates from dependencies**. A resource is cacheable only if everything it is made from is;
join one uncacheable source into an otherwise-cached resource and the cached resource **silently
stops being cached** — every read recomputes, forever. Nothing in the types changes and every test
can still pass even though reads got slower.

So **adding a source to a cached resource is a performance change even when it is a correctness
no-op.** The remedy is twofold: the kernel will *tell* you why an answer was not cached (it names
the uncacheable dependency rather than leaving you to guess), and the discipline is to join mutable
data into a resource that is *already* uncacheable, not into the expensive cached one. Measure a
hot read before and after you add a source to it to see what the change costs.

Relatedly: a **refusal** is never cached. A resource that refuses bad input by erroring makes
everything that reads it recompute on every read. Where "this input is wrong" is a legitimate
answer, return it as a *value* the caller can see, not as an error — so the cache can keep it.

## The cache is also a confidentiality boundary

The quietest crossover in the whole book is here. The cache keys on the **capability fingerprint** —
the principal the answer was computed for. So the index that makes repetition cheap is *the same
index* that keeps one person's answer from ever being served to another: there is no cache entry
reachable across principals. Performance and isolation are one mechanism. You cannot accidentally
leak a cached answer across a tenancy boundary, because a cached answer computed under one authority
is not addressable under a different one.

## The throughput reading of the governors

[Spaces that wrap spaces](../overlays/overlays.md) framed the overlays as *governance* —
constraints made explicit and enforceable.
Caching and dependency tracking are the **throughput** half of the same theory-of-constraints picture.
The bottleneck in a resolution is the expensive computation; the cache **exploits** it by reclaiming
a prior result at near-zero cost, the cut keeps that exploitation honest by cutting the
cache exactly when it must, and the scheduler **subordinates** everything else to the constraint by
parking work rather than blocking on it. One drum-buffer-rope picture, drawn once: the governors
make the constraint explicit, and the cache spends it wisely.
