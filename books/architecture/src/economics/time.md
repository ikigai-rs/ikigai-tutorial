# Time and the lifetime of an answer

In [Dependencies and the cost of a read](economics.md), closing a ledger item made a cached
answer stale. Suppose the view also says “updated a minute ago.” Leave the item alone and
that line will still go stale. Who writes to the ledger when the minute turns?

Nobody. The answer can say when it expires. But which clock decides? If you ask how old the
item was yesterday, you want yesterday's answer. If you give the request a second to finish,
you want that second measured today.

## World time sets the instant

A **temporal corridor** is a space you put in the request's scope with a clock.
`Scope::with_named_at` takes one reading as you put it there. The corridor's name and that
**pinned instant** both go into the scope's fingerprint, part of the cache key. Asking as of
yesterday and asking as of today can then give two answers to the same name without either
displacing the other.

An endpoint calls `inv.pinned_now()` for the innermost temporal corridor's instant. It gets
`None` outside one. The pin fixes the time used in a calculation. To recover yesterday's
ledger facts you still need a source that can answer for yesterday.

`inv.now()` reads **world time** afresh. It tries a clock attached to the invocation first,
then the corridor's clock, then the issuer's. A moving corridor clock can therefore give a
different reading from the one in the key. In core 0.5.7, leave an answer that depends on a
live reading uncached. Newer core on main records live clock reads automatically.

## Operational time measures the deadline

The host gives the kernel its **operational clock** with `Kernel::with_clock`. For a request
the kernel issues, `inv.operational_now()` reads that clock even inside a corridor. Without
one it returns `None`. The host can choose `SystemClock` for wall time or supply a clock it
controls for a test.

A deadline and the reading you subtract from it are both in milliseconds since the Unix
epoch. `inv.time_left_checked()` uses operational time for that subtraction. At the deadline
it gives you zero time left. With no deadline it gives you `Ok(None)`. With a deadline and
no clock it gives you an error. Pinning the question to yesterday buys the request no extra
time.

## Live answers expire

The kernel records a **dependency** for a name it reads. An application or host declares a
**golden thread** for state it knows about. An answer carries both in its **dependency set**.
A cut can make the answer stale at any time. Expiry puts a second limit on reuse, even if
every thread still stands.

Take the minute on a UTC clock. The book's `time_resource` endpoint reads operational time
outside a corridor and calls `cacheable_until` with the start of the next minute. Ask one
millisecond before the turn. The host can move its clock that last millisecond without
making the test sleep.

```rust
# extern crate futures;
# extern crate ikigai_core;
# extern crate time_resource;
use futures::executor::block_on;
use ikigai_core::{Capability, Iri, Request, Verb};
use std::sync::Arc;
use time_resource::{kernel_with_clock, ManualClock, NOW};

let clock = Arc::new(ManualClock::at(59_999));
let kernel = kernel_with_clock(clock.clone());
let cap = Capability::root();
let minute = || Request::new(Verb::Source, Iri::parse(NOW).unwrap());
let read = || block_on(kernel.issue(minute(), &cap)).unwrap().bytes;

assert_eq!(read(), b"00:00");
assert!(kernel.is_cached(&minute(), &cap));
clock.advance(1);
assert!(!kernel.is_cached(&minute(), &cap));
assert_eq!(read(), b"00:01");
```

The old answer is already stale **at** the boundary. The next read does the work.
A view that reads the minute inherits its expiry, or an earlier one if another input
expires sooner. The view can keep the expensive ledger query separate and redo just the
line that tells you how long ago the item changed.

## Pinned answers keep their minute

Ask the same endpoint for the minute as of 00:00 UTC. This time it computes from
`pinned_now()` and calls `cacheable()`. The end of that minute has already passed on the
host's clock. The question still asks for midnight.

```rust
# extern crate futures;
# extern crate ikigai_core;
# extern crate time_resource;
use futures::executor::block_on;
use ikigai_core::{Capability, EndpointSpace, FixedClock, Iri, Request, Scope, Verb};
use std::sync::Arc;
use time_resource::{kernel_with_clock, ManualClock, NOW};

let clock = Arc::new(ManualClock::at(60_000));
let kernel = kernel_with_clock(clock.clone());
let cap = Capability::root();
let minute = || Request::new(Verb::Source, Iri::parse(NOW).unwrap());
let then = Scope::empty().with_named_at(
    Iri::parse("urn:example:midnight").unwrap(),
    Arc::new(EndpointSpace::new()),
    Arc::new(FixedClock::at(0)),
);
let read = || block_on(kernel.issue_in(minute(), &cap, then.clone())).unwrap().bytes;

assert_eq!(read(), b"00:00");
clock.advance(60_000);
assert!(kernel.is_cached_in(&minute(), &cap, &then));
assert_eq!(read(), b"00:00");
assert_eq!(block_on(kernel.issue(minute(), &cap)).unwrap().bytes, b"00:02");
```

The last read drops the corridor. The host has reached 00:02, and the cached answer for
midnight cannot answer that request.

## SPARQL reads an instant

A SPARQL query such as `SELECT (NOW() AS ?when) WHERE {}` asks for the instant of execution.
At `urn:iki:store:select`, a live `NOW()` answer is **never cached**. Even two calls in the
same minute can differ. When the invocation's reading matches its pinned instant, the store
can substitute that instant and apply its usual cache rules.

For the hands-on version, [Spreadsheet, IV: cells that read the clock](../../applied/spreadsheet-4.html)
in The ikigai Book lets you follow a minute's expiry through the cells that read it.

## Elapsed time measures a wait

A wall clock can jump backward. A cooldown of ten seconds needs a clock that cannot.
Core's `MonotonicClock` measures elapsed time from a local origin. Compare readings from
the same source. A host can use `MonotonicClock::native()` on a native target or supply
a nondecreasing duration with `from_host`. Those readings have no Unix timestamp to put
in an answer's expiry.

## Timers wake the work

Reading a clock tells you whether ten seconds have passed. If the work is asleep, who
gets it polled again? The [Retry and Timeout overlays](../overlays/overlays.md) take a
timer through `with_timer`. The host implements `ikigai_throttle::Timer::sleep` with a
future that completes after the requested duration. Retry can wait before trying again.
Timeout races the work against the wait.

Native hosts get a default timer. On WebAssembly the host must supply one or the overlays
refuse the work. A browser host can have a `setTimeout` callback send on a one-shot channel.
The send wakes the waiting task so the executor can poll it again. Expiry needs none of that machinery.
If nobody asks for the minute again, there is nothing to wake.
