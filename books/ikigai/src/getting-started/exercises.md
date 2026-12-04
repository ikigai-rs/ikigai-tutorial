# Exercises: getting started

In [Hello, resource](hello-resource.md) and [What resolution buys you](payoff.md),
you built `camel-case` and a writable `title`. These four exercises extend that work in
a crate of your own. All four use code in this repository.

## First: where your code goes, and how to run it

Run the commands below in the repository root, as you did in [Running it](running-it.md).
The exercises use a separate crate so you can change your code without changing the
examples the book quotes:

**Your endpoints go in `crates/your-endpoints/src/lib.rs`.** Not in `hello-camel` — that
is the file the chapters quote, and editing it would change what the book says. Nothing
quotes `your-endpoints`, and a test makes sure nothing starts to; it exists to be broken.
It starts with one worked endpoint, `word-count`, in the shape the book teaches, and a
`space()` that chains onto Part I's, so `camel-case` and `title` answer from your host
too. An endpoint is a function plus a description, and it reaches a name through one more
line there:

```rust,ignore
pub fn space() -> EndpointSpace {
    hello_camel::space()
        .bind(Exact::new("urn:iki:tutorial:yours:word-count"), word_count())
        .bind(Exact::new("urn:iki:tutorial:yours:your-thing"), your_thing()) // ← yours
}
```

The prefix `urn:iki:tutorial:yours:` is a stand-in for one you own. Rename it the day this
stops being a tutorial, and notice nothing else has to change.

One thing your crate cannot do is run in this page. The kernel the published book carries
includes the tutorial endpoints compiled when the book was built; your code is compiled on your
machine, so the loop for it is `cargo test` and the binary, not a Run button.

**The fastest loop is a test**, because a test needs no wiring at all:

```bash
cargo test -p your-endpoints
```

The test module at the bottom of `crates/your-endpoints/src/lib.rs` has a `text_of` helper.
It builds a kernel, resolves a name and returns a `String`. Copy it, change the IRI,
and you have a way to ask your endpoint a question and assert the answer.

**To see it from a shell**, `crates/your-endpoints/src/bin/yours.rs` resolves one name
and prints the result. Point its `NAME` at yours and run:

<!-- transcript: manual — the reader's crate: what it prints is whatever the reader made it,
     and the page shows no output to check. -->
```bash
cargo run -p your-endpoints -- "a few words here"
```

**To watch the host describe itself**, ask for the catalog:

<!-- transcript: manual — the reader's crate: its catalog is whatever the reader bound. -->
```bash
cargo run -p your-endpoints -- --catalog
```

Your endpoint appears in it the moment it is bound, described exactly as its `Description`
says — because the catalog is assembled from those descriptions rather than maintained
beside them. `urn:kernel:actions` lists the names alone. Both answer here because the
tutorial host was built with a Meta renderer; a bare `Kernel::new` has none, and would
answer `no Meta renderer configured` to either. [Binding, and a host of your
own](binding.md) shows the one line that makes the difference.

> ⚠ The catalog shows what you *declared*. A test that asserts `your_thing().describe()`
> is the same instrument pointed at one endpoint, and it is the one that runs on every
> `cargo test` — [Hello, resource](hello-resource.md) does exactly that with
> `camel_case().describe().id`.

<!-- urn-gate: illustration urn:iki:tutorial:yours:your-thing — a stand-in for whatever
     the reader binds; the point of the line is the shape, not the name. -->
<!-- urn-gate: illustration urn:iki:tutorial:yours:lower-camel-case — exercise 1 asks the
     reader to write this one; nothing in the repository binds it. -->
<!-- urn-gate: illustration urn:iki:tutorial:yours:now — exercise 4's deliberately wrong
     clock, written by the reader. -->

---

## 1. Write a strict lowerCamelCase

`camel-case` never lower-cases anything: `"Hello WORLD"` becomes `"HelloWORLD"`, because it
treats the input's own casing as meaningful. Write `lower-camel-case`, which does not — and
decide what it should do with `"XMLHttpRequest"`. There is no obviously right answer, which
is the point of the exercise.

- **File** — `crates/your-endpoints/src/lib.rs`; bind it at
  `urn:iki:tutorial:yours:lower-camel-case`. `hello_camel::camel` is the pure function
  under `camel-case`, if you want to start from it rather than from scratch.
- **Run** — `cargo test -p your-endpoints`
- **Right when** — your own test asserts the answer you chose for `"XMLHttpRequest"`, *and*
  `cargo test -p hello-camel` still passes untouched. If `camel-case`'s behavior changed,
  you edited the wrong crate.
- **Read again** — [Hello, resource](hello-resource.md) for the shape of an
  implementation, [Binding, and a host of your own](binding.md) for the bind line.

<details>
<summary>Hint</summary>

The mechanical part is small: `char::to_lowercase` returns an iterator for the same reason
`to_uppercase` does, so it composes the same way — `output.extend(first.to_lowercase())`.

The part that is actually the exercise is that `"XMLHttpRequest"` has no correct answer,
only a *stated* one. `"xMLHttpRequest"` (lower-case the first character), `"xmlHttpRequest"`
(treat a run of capitals as one word) and `"xmlhttprequest"` (lower-case everything before
re-humping) are all defensible, and they disagree about what a "word" is.

So write the assertion first, in a test named after the decision:

```rust,ignore
#[test]
fn a_leading_run_of_capitals_is_one_word() {
    assert_eq!(lower_camel("XMLHttpRequest"), /* the answer you are choosing */);
}
```

A test name is where a decision like this survives, because it is the only comment the
compiler reads. Correct output for the easy cases is unambiguous and worth pinning too:
`"resource oriented computing"` → `"resourceOrientedComputing"`, `"Hello WORLD"` →
whatever your rule says, and `"   "` → `""` rather than an error.

</details>

---

## 2. Add a second argument

Add an optional `separator`, so a caller can split on something other than whitespace.
Declare it in the description with `optional()` and a `default_value`.

- **File** — `crates/your-endpoints/src/lib.rs`, in both halves of your `lower-camel-case`
  from exercise 1 (or of `word-count`, if you skipped it — a `separator` makes sense
  there too): the `ArgSpec` list in the description *and* the implementation.
- **Run** — `cargo test -p your-endpoints`
- **Right when** — resolving with no `separator` gives the same answers as before, and
  resolving with `separator=","` turns `"a,b,c"` into `"aBC"` for `lower-camel-case`
  or `"3"` for `word-count`. A test asserting your
  `ArgSpec` is present is worth writing too — `your_thing().describe().inputs` is a list
  you can look at.
- **Read again** — [Why an endpoint describes itself](self-description.md), the ArgSpecs
  section.

<details>
<summary>Hint</summary>

The default lives in one place, the description. Declare
`ArgSpec::new("separator").optional().default_value(" ")` and **the kernel fills it in
before your endpoint runs**: a request that left `separator` out reaches your code as if
the caller had written `separator=" "`, so `inv.inline_str("separator")` answers `" "`. A
caller's own value always wins, an empty one included. The block below runs on every build
of this book, so the sentence cannot drift from the kernel:

<!-- urn-gate: illustration urn:iki:tutorial:separator-echo — bound by the block itself, on a
     kernel of its own, so that it shows the default being filled in and nothing else. -->

```rust
# extern crate ikigai_core;
# extern crate futures;
use std::sync::Arc;
use futures::executor::block_on;
use ikigai_core::{
    ArgRef, ArgSpec, AsyncFnEndpoint, Capability, Description, EndpointSpace, Exact, Iri,
    Kernel, ReprType, Representation, Request, Verb,
};

// An endpoint that answers with the separator it was handed, and nothing else.
let echo = AsyncFnEndpoint::new("separator-echo", |inv| {
    Box::pin(async move {
        let separator = inv.inline_str("separator")?.to_string();
        Ok(Representation::new(ReprType::new("text/plain"), separator.into_bytes()))
    })
})
.with_description(
    Description::new("separator-echo")
        .verb(Verb::Source)
        .input(ArgSpec::new("separator").optional().default_value(" ")),
);
let kernel = Kernel::new(Arc::new(
    EndpointSpace::new().bind(Exact::new("urn:iki:tutorial:separator-echo"), echo),
));
let ask = || Request::new(Verb::Source, Iri::parse("urn:iki:tutorial:separator-echo").unwrap());
let root = Capability::root();

// Left out: the kernel filled in the declared default before dispatch.
let left_out = block_on(kernel.issue(ask(), &root)).unwrap();
assert_eq!(left_out.bytes, b" ");

// Spelled out: the caller's value wins.
let spelled = ask().with_arg("separator", ArgRef::Inline(b",".to_vec()));
assert_eq!(block_on(kernel.issue(spelled, &root)).unwrap().bytes, b",");

// An explicitly empty value also wins over the nonempty default.
let empty = ask().with_arg("separator", ArgRef::Inline(Vec::new()));
assert_eq!(block_on(kernel.issue(empty, &root)).unwrap().bytes, b"");

// A default is what an omitted input assumes, so declaring one makes the input optional...
let separator = ArgSpec::new("separator").default_value(" ");
assert!(!separator.required);

// ...and a description that marks a defaulted input required anyway is refused.
let mut required = separator;
required.required = true;
let contradiction = Description::new("x").verb(Verb::Source).input(required);
assert!(contradiction.validate().is_err());
```

So your implementation reads `separator` like any other argument and does not repeat the
default. (Before `ikigai-core` 0.1.105 the kernel did not fill it in: the read failed with
`MissingArgument`, and every endpoint applied its default a second time, by hand, where it
could disagree with the one it declared.) `default_value` makes the input optional by
itself, and `.optional()` beside it only says so out loud; a description that sets a
defaulted input back to required is refused by `Description::validate`. What is still
yours is the test that resolves without the argument: it is the one that shows your
camel-casing does the right thing with the default the kernel hands it.

(To read the declaration back in that test: the builder is `.default_value(..)`, and the
field it sets on `ArgSpec` is `.default`.)

`urn:kernel:actions` will *not* show your change, by the way: it lists names, and the name
was already there. It is the description that changed, and in this host you read that
through `describe()`.

</details>

---

## 3. Take a resource, not a string

Make your endpoint accept `in` as **a reference to another resource** as well as an inline
value: given `ArgRef::Reference(urn:iki:tutorial:title)`, resolve that name through the
kernel and camel-case whatever it returns.

- **File** — `crates/your-endpoints/src/lib.rs`. `urn:iki:tutorial:title` already
  answers from your host — it is the resource [What resolution buys you](payoff.md) writes
  to, and your `space()` chains onto the one that binds it — so the only new thing is a
  version of `camel-case` that can take a reference to it.
- **Run** — `cargo test -p your-endpoints`
- **Right when** — one test passes the text inline and gets the answer it always got, and
  a second passes `ArgRef::Reference` and gets the camel-cased contents of `title`. Then
  `Sink` a new title and resolve again: the by-reference answer follows the write, the
  inline one cannot.
- **Read again** — [Hello, resource](hello-resource.md) on `inline_str`,
  [What resolution buys you](payoff.md) for `camel-title`, which is this exercise with the
  reference hard-wired, and [The callback](../modules/the-callback.md), which is the same
  move seen from a module.

<details>
<summary>Hint</summary>

This is not free, and finding out why is the exercise. `inv.inline_str("in")` asks for an
*inline* value and refuses anything else — hand it a `Reference` and you get
`invalid argument in: expected an inline value`. An endpoint takes resources only by
opting in:

```rust,ignore
match inv.request.args.get("in") {
    Some(ArgRef::Reference(iri)) => { let repr = inv.source(iri).await?; /* … */ }
    Some(ArgRef::Inline(bytes)) => { /* what you do today */ }
    _ => return Err(Error::MissingArgument("in".into())),
}
```

(The last arm also catches `ArgRef::Content`, a larger value interned in the content
store, so keep a catch-all if you rewrite the match: without one it does not compile.)

Two consequences fall straight out of that shape.

`inv.source(…)` is **async**, so the endpoint is no longer an `FnEndpoint` — it becomes an
`AsyncFnEndpoint`, authored as `|inv| Box::pin(async move { … })`. The type change is the
whole cost, and it is why the book's first endpoint is not written this way.

A `Reference` carries **no arguments of its own** — it is a name, not a call — so the
resource it names has to resolve on its own. `urn:iki:tutorial:title` returning a constant
works. `urn:iki:fn:toUpper` does not: it needs an `in` argument, and there is nowhere in a
reference to put one. (`urn:iki:fn:toUpper?in=hello` does not resolve either; that binding
matches the name exactly, query string included.)

Correct output looks like this: with `title` still at its starting text, resolving your
endpoint with `in` as a reference to it returns `"resourceOrientedComputing"` — the same
bytes the inline call gives, produced without the caller ever holding the text. And
because `inv.source` recorded the dependency, the answer is cached under `title`'s golden
thread: write to `title` and it recomputes, exactly as `camel-title` did.

</details>

---

## 4. Break cacheability on purpose

Write an endpoint that returns the current time, mark the representation `.cacheable()`,
and watch how convincing a wrong answer looks.

- **File** — `crates/your-endpoints/src/lib.rs`; bind it at `urn:iki:tutorial:yours:now`.
- **Run** — `cargo test -p your-endpoints`
- **Right when** — a test resolves it twice through **one** kernel, with a sleep in
  between, and the two answers are byte-identical. Remove `.cacheable()`, run again, and
  they differ. The test that proves the bug is the one that passes.
- **Read again** — [Resolution](resolution.md) on dependencies and golden threads, and
  [Hello, resource](hello-resource.md) on what `.cacheable()` asserts.

<details>
<summary>Hint</summary>

The cache lives in the `Kernel`, keyed on the request, the capability and the resolution
chain — so build the kernel **once** and issue twice against it. Two `Kernel::new` calls give you two empty
caches and a test that passes for the wrong reason.

```rust,ignore
let kernel = kernel();
let first = resolve(&kernel, "urn:iki:tutorial:yours:now");
std::thread::sleep(Duration::from_millis(50));
let second = resolve(&kernel, "urn:iki:tutorial:yours:now");
assert_eq!(first, second); // ← the bug, asserted
```

Sit with what that assertion means for a moment. Nothing failed. No warning was printed,
no type was wrong, the endpoint is three lines of obviously correct code, and the answer is
a perfectly well-formed timestamp — just not the current one. That is the whole reason
`.cacheable()` is a claim you make rather than an optimization the kernel infers: *same
inputs, same answer, forever*. A clock has no inputs and a different answer every time, so
it is the one thing that can never be it.

Two things worth carrying out of the exercise. **When in doubt, do not cache** — an
uncacheable resource is slow, and a wrongly cached one is quietly incorrect, which is much
harder to notice. And in real code the time should come from `inv.now()`, the clock the
kernel injects, rather than `SystemTime::now()` — a kernel does not only run on your
machine, and `std::time` is not available everywhere it goes.

The host has to inject that clock, though. `your_endpoints::kernel()` is built without one,
so `inv.now()` answers `None` there until the kernel is built with
`.with_clock(Arc::new(SystemClock))` (`ikigai_core::SystemClock`): the host hands the kernel
its clock the way [Configuration](configuration.md) hands an endpoint its home.

</details>
