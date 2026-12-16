# One model, many faces

**A face is one way to read a model.** A person reads a contact desk through its HTML page. An
agent reads the same desk through two other faces: the contract of each resource, and the
kernel's action manifold, `urn:kernel:actions`. This chapter puts the agent's faces beside the
HTML face, under one narrow grant, and shows that the same things are present and absent in
both.

## The contact desk

The desk is `crates/ui-faces`, a small crate made for this chapter and
[Security defaults](security.md). It binds four resources and names two grants:

| Resource | What it does | What it requires |
|---|---|---|
| `urn:iki:tutorial:faces:contact` | takes a message (Sink: `name`, `message`) | `contact:write` |
| `urn:iki:tutorial:faces:inbox` | answers the latest message and its sender | `inbox:read` |
| `urn:iki:tutorial:faces:webhook-secret` | replaces the webhook secret (Sink only) | `secret:write` |
| `urn:iki:tutorial:faces:roster` | says who answers messages | nothing |

A **visitor** holds `contact:write` and nothing else. **Staff** also hold `inbox:read` and
`secret:write`. The full scope names start with `urn:cap:iki:tutorial:faces:`.

The contact screen is an outline of two lines under a group: the form ikigai-ui generates from
the contact resource's contract, and a reference to the inbox.

```text
group label="Contact"
  urn:iki:ui:form:resource:urn:iki:tutorial:faces:contact
  reference resource=urn:iki:tutorial:faces:inbox fallback="Recent messages are withheld: reading them needs the inbox read grant."
```

Nothing in the crate writes HTML for that screen, and nothing in it writes a list of tools for
an agent. Both are read from the same resources under the caller's grant.

## The person's face

Under the visitor's grant, the HTML face of the contact screen is the generated form and the
inbox's fallback text. The form has two fields, `name` and `message`, and a Submit button. The
line under it says *Recent messages are withheld: reading them needs the inbox read grant.* No
sender and no message is in the page.

<figure class="gonk-shot">
<a class="gonk-scheme-light" href="../images/contact-visitor-light.webp"><img src="../images/contact-visitor-light.webp" loading="lazy" alt="The contact page as a visitor sees it, in the light theme. Under the heading Contact is a form generated from the contact resource's contract. It shows the form's own heading, Contact, and its description: Leave a message. Generated from a model, not written by hand: a resource's contract, or an OpenAPI document (one projection of it); a SHACL shape or a JSON Schema would serve the same way. Then a field labeled name with the hint Who is writing, a field labeled message with the hint What you want to say, and a Submit button. Below the form, one line of text reads: Recent messages are withheld: reading them needs the inbox read grant. No sender or message appears anywhere on the page."></a><a class="gonk-scheme-dark" href="../images/contact-visitor-dark.webp"><img src="../images/contact-visitor-dark.webp" loading="lazy" alt="The contact page as a visitor sees it, in the dark theme. Under the heading Contact is a form generated from the contact resource's contract. It shows the form's own heading, Contact, and its description: Leave a message. Generated from a model, not written by hand: a resource's contract, or an OpenAPI document (one projection of it); a SHACL shape or a JSON Schema would serve the same way. Then a field labeled name with the hint Who is writing, a field labeled message with the hint What you want to say, and a Submit button. Below the form, one line of text reads: Recent messages are withheld: reading them needs the inbox read grant. No sender or message appears anywhere on the page."></a>
<figcaption>The contact screen's HTML face under the visitor's grant, captured by <code>scripts/capture-ui.sh</code>.</figcaption>
</figure>

## The agent's face

**An agent asks two questions: what may I do, and what does each action take.** The action
manifold answers the first, under the agent's own grant. The contract (`Meta`) of a resource
answers the second.

Under the visitor's grant, the manifold lists the contact resource and the roster, beside the
names the desk's pages are built from. It does not list the inbox or the webhook secret. The
contact resource's contract names the two inputs the form was generated from, `name` and
`message`, and the scope the Sink requires.

An agent can also read the inbox's contract. The contract says what reading the inbox
requires, and it holds no message. Reading the inbox itself is refused.

## The same things, present and absent

Side by side, under the visitor's grant:

| Thing | The agent's faces | The HTML face |
|---|---|---|
| Leaving a message | `…:contact` in the manifold; its contract takes `name` and `message` | a form with `name` and `message` fields |
| The latest message | `…:inbox` absent from the manifold; a read is refused | the fallback text, no sender |
| The webhook secret | `…:webhook-secret` absent from the manifold | not on the contact screen |

**Staff get more in both faces at once.** With `inbox:read`, the manifold lists the inbox and
the page shows the latest message where the visitor saw the fallback. Neither face was changed:
only the grant was.

## In Rust

Both faces, read through one kernel and compiled and run by `mdbook test`. The visitor's
manifold and the visitor's page agree; then a visitor leaves a message, and staff see it in
both faces.

```rust
# extern crate ikigai_core;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{ArgRef, Capability, Error, Iri, Request, Verb};

let kernel = ui_faces::kernel();
let ask = |verb: Verb, name: &str, cap: &Capability| -> Result<String, Error> {
    let rep = block_on(kernel.issue(Request::new(verb, Iri::parse(name).unwrap()), cap))?;
    Ok(String::from_utf8(rep.bytes).unwrap())
};
// The desk's own names in the manifold: one action IRI per line.
let actions = |cap: &Capability| -> Vec<String> {
    ask(Verb::Source, "urn:kernel:actions", cap)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with(ui_faces::BASE))
        .map(str::to_string)
        .collect()
};
let visitor = ui_faces::visitor();

// The agent's faces, under the visitor's grant.
let theirs = actions(&visitor);
assert!(theirs.iter().any(|a| a == ui_faces::CONTACT));
assert!(theirs.iter().any(|a| a == ui_faces::ROSTER));
assert!(!theirs.iter().any(|a| a == ui_faces::INBOX));
assert!(!theirs.iter().any(|a| a == ui_faces::SECRET));
let contract = ask(Verb::Meta, ui_faces::CONTACT, &visitor).unwrap();
assert!(contract.contains("ik:inputName \"name\""));
assert!(contract.contains("ik:inputName \"message\""));
assert!(contract.contains("ik:requires <urn:cap:iki:tutorial:faces:contact:write>"));
assert!(matches!(ask(Verb::Source, ui_faces::INBOX, &visitor), Err(Error::Denied(_))));

// The person's face, under the same grant: the same form, the inbox withheld.
let page = ask(Verb::Source, "urn:iki:ui:html:screen:contact", &visitor).unwrap();
assert!(page.contains("name=\"name\"") && page.contains("name=\"message\""));
assert!(page.contains(ui_faces::INBOX_WITHHELD));
assert!(!page.contains("webhook"));

// A visitor leaves a message; staff see it in both faces.
block_on(kernel.issue(
    Request::new(Verb::Sink, Iri::parse(ui_faces::CONTACT).unwrap())
        .with_arg("name", ArgRef::Inline(b"Ada".to_vec()))
        .with_arg("message", ArgRef::Inline(b"Is the desk open on Saturday?".to_vec())),
    &visitor,
))
.unwrap();
let staff = ui_faces::staff();
assert!(actions(&staff).iter().any(|a| a == ui_faces::INBOX));
let page = ask(Verb::Source, "urn:iki:ui:html:screen:contact", &staff).unwrap();
assert!(page.contains("Latest message from Ada: Is the desk open on Saturday?"));
assert!(!page.contains(ui_faces::INBOX_WITHHELD));
// The visitor's page still holds no sender.
let page = ask(Verb::Source, "urn:iki:ui:html:screen:contact", &visitor).unwrap();
assert!(!page.contains("Ada"));
```

## A composed screen is data

**Before any face renders it, a composed screen is a tree of nodes.** ikigai-ui answers it as
JSON (`application/vnd.ikigai.ui+json`) at `urn:iki:ui:face:target:html:screen:contact`. Under
the visitor's grant, the reference to the inbox is already a `text` node holding the fallback.
The tree holds kinds and properties, and no script: each target's templates decide how a kind
looks.

```rust
# extern crate ikigai_core;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{Iri, Request, Verb};

let kernel = ui_faces::kernel();
let model = block_on(kernel.issue(
    Request::new(
        Verb::Source,
        Iri::parse("urn:iki:ui:face:target:html:screen:contact").unwrap(),
    ),
    &ui_faces::visitor(),
))
.unwrap();
assert_eq!(model.repr_type.media_type, "application/vnd.ikigai.ui+json");
let model = String::from_utf8(model.bytes).unwrap();
assert!(model.contains("\"kind\":\"form\""));
assert!(model.contains(
    "{\"kind\":\"text\",\"properties\":{\"content\":\"Recent messages are withheld: reading them needs the inbox read grant.\"}}"
));
assert!(!model.contains("\"kind\":\"reference\""));
```

## Regenerating the picture

`scripts/capture-ui.sh` writes the desk's pages as the kernel answers them, captures them in a
browser, and runs axe-core on each one. [`books/ui/src/images/README.md`](https://github.com/ikigai-rs/ikigai-tutorial/blob/main/books/ui/src/images/README.md)
says how to run it.

[Security defaults](security.md) shows what those same pages withhold, confine and never read
back.
