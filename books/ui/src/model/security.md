# Security defaults

**ikigai-ui composes every screen under the caller's own grant.** Three of its defaults follow
from that, and each is a node in a screen's outline:

- a **reference** is read under the caller's capability, and is withheld when the caller may
  not read it;
- a **region** reads only the names it allows;
- a **write-only field** writes its own resource and never reads a value back.

Each section below runs one of them on the contact desk from
[One model, many faces](faces.md), with ikigai-ui 0.7.0. The door's own defaults come after
them.

## A reference is withheld when it cannot be read

A `reference` node names a resource and a fallback text. The face reads the resource with the
caller's capability, in the caller's scope. When the read is denied, the node becomes a `text`
node holding the fallback, and the value never enters the composed screen. The kernel
does not cache an answer that swallowed a denial, so no cache entry a narrow grant can read
holds the value.

The contact screen's reference to the inbox is the example. A visitor sees the fallback text;
staff see the latest message in the same place.

<figure class="gonk-shot">
<a class="gonk-scheme-light" href="../images/contact-visitor-light.webp"><img src="../images/contact-visitor-light.webp" loading="lazy" alt="The contact page under the visitor's grant, in the light theme: the generated form under its heading Contact, with a description that reads: Leave a message. Generated from a model, not written by hand: a resource's contract, or an OpenAPI document (one projection of it); a SHACL shape or a JSON Schema would serve the same way. The form has a name field, a message field and a Submit button. Below it is the withheld rung, one line of text reading Recent messages are withheld: reading them needs the inbox read grant. No sender or message appears."></a><a class="gonk-scheme-dark" href="../images/contact-visitor-dark.webp"><img src="../images/contact-visitor-dark.webp" loading="lazy" alt="The contact page under the visitor's grant, in the dark theme: the generated form under its heading Contact, with a description that reads: Leave a message. Generated from a model, not written by hand: a resource's contract, or an OpenAPI document (one projection of it); a SHACL shape or a JSON Schema would serve the same way. The form has a name field, a message field and a Submit button. Below it is the withheld rung, one line of text reading Recent messages are withheld: reading them needs the inbox read grant. No sender or message appears."></a>
<figcaption>The visitor's contact screen: the inbox reference withheld.</figcaption>
</figure>

<figure class="gonk-shot">
<a class="gonk-scheme-light" href="../images/contact-staff-light.webp"><img src="../images/contact-staff-light.webp" loading="lazy" alt="The same contact page under the staff grant, in the light theme: the same generated form, with the same heading Contact and the same description paragraph that begins Leave a message. Generated from a model, not written by hand. Below the form, where the visitor saw the fallback, the line Latest message from Ada: Is the desk open on Saturday?"></a><a class="gonk-scheme-dark" href="../images/contact-staff-dark.webp"><img src="../images/contact-staff-dark.webp" loading="lazy" alt="The same contact page under the staff grant, in the dark theme: the same generated form, with the same heading Contact and the same description paragraph that begins Leave a message. Generated from a model, not written by hand. Below the form, where the visitor saw the fallback, the line Latest message from Ada: Is the desk open on Saturday?"></a>
<figcaption>The staff contact screen: the inbox reference read.</figcaption>
</figure>

```rust
# extern crate ikigai_core;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{ArgRef, Capability, Iri, Request, Verb};

let kernel = ui_faces::kernel();
let face = |cap: &Capability| {
    let rep = block_on(kernel.issue(
        Request::new(Verb::Source, Iri::parse("urn:iki:ui:html:screen:contact").unwrap()),
        cap,
    ))
    .unwrap();
    String::from_utf8(rep.bytes).unwrap()
};
block_on(kernel.issue(
    Request::new(Verb::Sink, Iri::parse(ui_faces::CONTACT).unwrap())
        .with_arg("name", ArgRef::Inline(b"Ada".to_vec()))
        .with_arg("message", ArgRef::Inline(b"Is the desk open on Saturday?".to_vec())),
    &ui_faces::visitor(),
))
.unwrap();

// Staff may read the inbox: the reference holds its value.
assert!(face(&ui_faces::staff()).contains("<p>Latest message from Ada: Is the desk open on Saturday?</p>"));

// A visitor may not: the fallback, and the value in no byte of the face.
let visitor = face(&ui_faces::visitor());
assert!(visitor.contains(&format!("<p>{}</p>", ui_faces::INBOX_WITHHELD)));
for word in ["Ada", "Saturday"] {
    assert!(!visitor.contains(word));
}
```

## A region reads only what it allows

A `region` groups nodes and confines them. It names, in `allow`, the resources the nodes inside
it may read. Everything inside composes in a narrowed space that binds only those names and
the screen's settings. A reference inside the region to any other name is `Unresolved`, and
the face refuses the whole screen. That holds even for a name the caller may read everywhere
else.

The desk has two screens with the same region, labeled Inbox and allowing only the inbox:

```text
group label="Desk"
  region label="Inbox" allow=urn:iki:tutorial:faces:inbox
    reference resource=urn:iki:tutorial:faces:inbox fallback="The inbox is withheld."
```

In `desk`, the region references the inbox, which it allows. In `nosy`, the region references
the roster instead. Every caller may read the roster, but the region does not allow it, so the
face of `nosy` is refused.

```rust
# extern crate ikigai_core;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{Error, Iri, Request, Verb};

let kernel = ui_faces::kernel();
let staff = ui_faces::staff();
let read = |name: &str| {
    block_on(kernel.issue(Request::new(Verb::Source, Iri::parse(name).unwrap()), &staff))
        .map(|rep| String::from_utf8(rep.bytes).unwrap())
};

// The region allows the inbox: it composes to a labeled group holding the inbox's answer.
let desk = read("urn:iki:ui:html:screen:desk").unwrap();
assert!(desk.contains("<section class=\"ui-group\" aria-label=\"Inbox\"><p>No messages yet.</p></section>"));

// The roster answers anyone outside a region...
assert!(read(ui_faces::ROSTER).unwrap().contains("Messages are answered by the desk's staff."));
// ...but inside one that does not allow it, it does not resolve, and the face is refused.
match read("urn:iki:ui:html:screen:nosy") {
    Err(Error::Unresolved(iri)) => assert_eq!(iri.as_str(), ui_faces::ROSTER),
    other => panic!("expected the roster unresolved, got {other:?}"),
}
```

A region can also name `scopes`. Then what it reads is read under the caller's capability
narrowed to those scopes, so a grant the caller holds but the region does not name is not used
inside it.

## A write-only field never reads a value back

A `field` that names its own `resource` is write-only. The face makes it a form of its own that
writes to that resource (a Sink) with a Save button. Its input is `password` unless the field
names another, and its value is always empty. ikigai-ui refuses a write-only field that holds a
`value` when the model is checked, so a screen cannot carry one in.

The desk's webhook secret is written this way:

```text
group label="Webhook"
  field label="Webhook secret" name=value resource=urn:iki:tutorial:faces:webhook-secret description="Paste a new secret to replace the current one. The current one is never shown."
```

<figure class="gonk-shot">
<a class="gonk-scheme-light" href="../images/secret-staff-light.webp"><img src="../images/secret-staff-light.webp" loading="lazy" alt="The Webhook secret page under the staff grant, in the light theme, after a secret was saved. A form headed Webhook secret says: Paste a new secret to replace the current one. The current one is never shown. It has one empty field labeled Webhook secret, with the same hint under it, and a Save button. The saved secret appears nowhere on the page."></a><a class="gonk-scheme-dark" href="../images/secret-staff-dark.webp"><img src="../images/secret-staff-dark.webp" loading="lazy" alt="The Webhook secret page under the staff grant, in the dark theme, after a secret was saved. A form headed Webhook secret says: Paste a new secret to replace the current one. The current one is never shown. It has one empty field labeled Webhook secret, with the same hint under it, and a Save button. The saved secret appears nowhere on the page."></a>
<figcaption>The write-only field after a secret was saved: an empty field and a Save button.</figcaption>
</figure>

```rust
# extern crate ikigai_core;
# extern crate ikigai_ui;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{ArgRef, Error, Iri, Request, Verb};

let kernel = ui_faces::kernel();
let staff = ui_faces::staff();
let secret = "correct-horse-battery-staple";
block_on(kernel.issue(
    Request::new(Verb::Sink, Iri::parse(ui_faces::SECRET).unwrap())
        .with_arg("value", ArgRef::Inline(secret.as_bytes().to_vec())),
    &staff,
))
.unwrap();

// The face: a form that writes to the secret, an empty password input, and Save.
let face = block_on(kernel.issue(
    Request::new(Verb::Source, Iri::parse("urn:iki:ui:html:screen:secret").unwrap()),
    &staff,
))
.unwrap();
let face = String::from_utf8(face.bytes).unwrap();
assert!(face.contains("action=\"/resolution/iri/urn%3Aiki%3Atutorial%3Afaces%3Awebhook-secret\""));
assert!(face.contains("name=\"value\" type=\"password\" value=\"\""));
assert!(face.contains(">Save</button>"));
assert!(!face.contains(secret));

// The resource itself is written, never read.
let read = block_on(kernel.issue(
    Request::new(Verb::Source, Iri::parse(ui_faces::SECRET).unwrap()),
    &staff,
));
assert!(matches!(read, Err(Error::Unsupported { .. })));

// And a model cannot carry a value into a write-only field.
let carried = br#"{"kind":"field","properties":{"label":"Webhook secret","name":"value",
    "resource":"urn:iki:tutorial:faces:webhook-secret","value":"leaked"}}"#;
assert!(ikigai_ui::model::parse(carried).is_err());
```

## Refusal is at the resource

**A face hides; only the resource refuses.** In ikigai-ui 0.7.0 the write-only field is
rendered for any caller, including one who may not write it: a visitor who opens the webhook
secret page sees the same empty form. Saving it is refused by the secret itself, which declares
the `secret:write` scope. The refusal is the same whichever face sent the write, a form, an
agent or a script. Showing such a control read-only to a caller who cannot write it is the
introduction's second rule, and it is planned, not shipped.

```rust
# extern crate ikigai_core;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{ArgRef, Error, Iri, Request, Verb};

let kernel = ui_faces::kernel();
let write = block_on(kernel.issue(
    Request::new(Verb::Sink, Iri::parse(ui_faces::SECRET).unwrap())
        .with_arg("value", ArgRef::Inline(b"a-visitor-guessing-at-it".to_vec())),
    &ui_faces::visitor(),
));
match write {
    Err(Error::Denied(denial)) => {
        assert_eq!(denial.scopes(), [ui_faces::SECRET_WRITE.to_string()]);
    }
    other => panic!("expected a denial, got {other:?}"),
}
```

## The door's defaults

The door that serves these pages has defaults of its own: the page CSP with no inline script or
style, the Origin check on every unsafe method, cookies that carry authority only for their own
origin, HTML the door did not write served so it cannot run, one escaping rule set and one way
to put a value in a URL. The inspector runs behind these already
([htmx: server-rendered HTML with push](../delivery/htmx.md)).
