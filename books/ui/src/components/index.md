# Components across targets

**A component is defined once, as data, and every target reads the same definition.** This
chapter defines one for the contact desk of [One model, many faces](../model/faces.md), an
opening-hours card, and reads one screen that uses it as two targets would. It then shows what
a target does with something it cannot draw, and why nothing the reader needs is lost. Everything
here is ikigai-ui 0.7.0, the release this workspace links.

## A component is a resource

**A custom element is a name whose Source is its definition.** Its name has the form
`urn:{ns}:ui:element:name:{name}`, in its author's own namespace. Its definition is JSON with
three fields:

- `arguments`: the properties a node of this element takes, each with a `summary`, and
  `required` or a `default`;
- `expansion`: a tree over kinds every target knows, where `{title}` stands for an argument's
  value;
- `requires` (optional): a capability and version the target must offer for the expansion.

The desk's card is `urn:iki:tutorial:faces:ui:element:name:opening-hours`, a file in
`crates/ui-faces/elements/`. It is data the desk serves, not HTML:

```json
{
  "arguments": [
    { "name": "title", "summary": "the card's heading and its group's name", "required": true },
    { "name": "weekdays", "summary": "the hours Monday to Friday", "required": true },
    { "name": "saturday", "summary": "the hours on Saturday", "default": "Closed" }
  ],
  "expansion": {
    "kind": "group",
    "properties": { "label": "{title}" },
    "children": [
      { "kind": "heading", "properties": { "content": "{title}", "level": 2 } },
      {
        "kind": "table",
        "properties": { "caption": "When the desk is open" },
        "children": [
          {
            "kind": "group",
            "properties": { "label": "Monday to Friday", "header": "row" },
            "children": [
              { "kind": "text", "properties": { "content": "Monday to Friday" } },
              { "kind": "text", "properties": { "content": "{weekdays}" } }
            ]
          },
          {
            "kind": "group",
            "properties": { "label": "Saturday", "header": "row" },
            "children": [
              { "kind": "text", "properties": { "content": "Saturday" } },
              { "kind": "text", "properties": { "content": "{saturday}" } }
            ]
          }
        ]
      },
      {
        "kind": "reference",
        "properties": {
          "resource": "urn:iki:tutorial:faces:rota",
          "fallback": "Who is on the desk today is shown to staff."
        }
      }
    ]
  }
}
```

The desk's `hours` screen uses the card as one outline line, and every element node
carries a `fallback`, the text a target shows when nothing else works:

```text
# The opening hours: the desk's own element, a meter every target draws natively, a calendar
# element nobody defines (once with a replacement, from the week resource, and once without).
group label="Opening hours"
  urn:iki:tutorial:faces:ui:element:name:opening-hours title="Opening hours" weekdays="9:00 to 17:00" fallback="The desk is open Monday to Friday, 9:00 to 17:00, and closed on Saturday."
  urn:iki:ui:element:name:meter label="Messages answered within a day (%)" value=92 max=100 optimum=100 fallback="Messages answered within a day: 92 of 100."
  urn:iki:tutorial:faces:week
  urn:iki:tutorial:faces:ui:element:name:holiday-calendar fallback="The desk is closed on public holidays."
```

The other three lines are there for the ladder below: a meter, ikigai-ui's own element; the
week, a resource that answers a node; and a holiday calendar nobody defines.

```rust
# extern crate ikigai_core;
# extern crate ikigai_ui;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{Iri, Request, Verb};
use ui_faces::components::OPENING_HOURS;

let kernel = ui_faces::kernel();
let definition = block_on(kernel.issue(
    Request::new(Verb::Source, Iri::parse(OPENING_HOURS).unwrap()),
    &ui_faces::visitor(),
))
.unwrap();
// A custom element's name, in the desk's own namespace.
assert!(ikigai_ui::model::is_element(OPENING_HOURS));
assert!(OPENING_HOURS.starts_with(ui_faces::BASE));
// Its definition parses, and its arguments are the three above.
let parsed = ikigai_ui::element::Definition::parse(&definition.bytes, OPENING_HOURS).unwrap();
let names: Vec<_> = parsed.arguments.iter().map(|a| a.name.as_str()).collect();
assert_eq!(names, ["title", "weekdays", "saturday"]);
```

## Two targets, one definition

**A face is a screen read for one target:** `urn:iki:ui:face:target:{target}:screen:{screen}`.
ikigai-ui 0.7.0 has two targets, `html` and `gpui`, and each answers a tree of nodes
(`application/vnd.ikigai.ui+json`). The `html` face is the tree the HTML renderer draws. The
`gpui` face is the tree a native window would draw. ikigai-ui 0.7.0 has no GPUI renderer, so
this chapter reads the tree and opens no window.

Both faces expand the card into a group, a heading and the rota's line, and neither tree holds
the element's name any more. They differ at the table:

- the `html` face keeps it: `{"kind":"table","properties":{"caption":"When the desk is open"}…`;
- the `gpui` face makes it a list, its caption the list's label:
  `{"kind":"list","properties":{"label":"When the desk is open"}…`.

The rows under it, *Monday to Friday, 9:00 to 17:00* and *Saturday, Closed*, are the same in
both. *Closed* is the `saturday` argument's default.

```rust
# extern crate ikigai_core;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{Iri, Request, Verb};

let kernel = ui_faces::kernel();
let face = |target: &str| {
    let name = format!("urn:iki:ui:face:target:{target}:screen:hours");
    let rep = block_on(kernel.issue(
        Request::new(Verb::Source, Iri::parse(name).unwrap()),
        &ui_faces::visitor(),
    ))
    .unwrap();
    assert_eq!(rep.repr_type.media_type, "application/vnd.ikigai.ui+json");
    String::from_utf8(rep.bytes).unwrap()
};
let (html, gpui) = (face("html"), face("gpui"));
let table = r#"{"kind":"table","properties":{"caption":"When the desk is open"}"#;
let list = r#"{"kind":"list","properties":{"label":"When the desk is open"}"#;
assert!(html.contains(table) && !html.contains(list));
assert!(gpui.contains(list) && !gpui.contains(table));
let rows = [
    r#"{"kind":"text","properties":{"content":"Monday to Friday"}},{"kind":"text","properties":{"content":"9:00 to 17:00"}}"#,
    r#"{"kind":"text","properties":{"content":"Saturday"}},{"kind":"text","properties":{"content":"Closed"}}"#,
];
for face in [&html, &gpui] {
    assert!(!face.contains("opening-hours"));
    assert!(face.contains(r#"{"kind":"heading","properties":{"content":"Opening hours","level":2}}"#));
    assert!(rows.iter().all(|row| face.contains(row)));
}
```

<figure class="gonk-shot">
<a class="gonk-scheme-light" href="../images/hours-visitor-light.webp"><img src="../images/hours-visitor-light.webp" loading="lazy" alt="The opening-hours page as a visitor sees it, in the light theme. Along the top, the site's links: Contact, Webhook secret, Desk and Opening hours, and a Theme chooser set to Light. Under the page heading Opening hours is the desk's opening-hours card, a bordered box with its own heading, Opening hours, and a table captioned When the desk is open: Monday to Friday, 9:00 to 17:00; Saturday, Closed. Under the table, still inside the card, one line reads: Who is on the desk today is shown to staff. Below the card is a meter bar, mostly full, labeled Messages answered within a day (%), with the text: Messages answered within a day (%): 92 of 100 (minimum 0; low 0; high 100; optimum 100; in optimum region). Then a bulleted list: Closed on 25 December, Closed on 1 January. The last line reads: The desk is closed on public holidays. No staff member's name appears on the page."></a><a class="gonk-scheme-dark" href="../images/hours-visitor-dark.webp"><img src="../images/hours-visitor-dark.webp" loading="lazy" alt="The opening-hours page as a visitor sees it, in the dark theme. Along the top, the site's links: Contact, Webhook secret, Desk and Opening hours, and a Theme chooser set to Dark. Under the page heading Opening hours is the desk's opening-hours card, a bordered box with its own heading, Opening hours, and a table captioned When the desk is open: Monday to Friday, 9:00 to 17:00; Saturday, Closed. Under the table, still inside the card, one line reads: Who is on the desk today is shown to staff. Below the card is a meter bar, mostly full, labeled Messages answered within a day (%), with the text: Messages answered within a day (%): 92 of 100 (minimum 0; low 0; high 100; optimum 100; in optimum region). Then a bulleted list: Closed on 25 December, Closed on 1 January. The last line reads: The desk is closed on public holidays. No staff member's name appears on the page."></a>
<figcaption>The hours screen's HTML face under the visitor's grant, captured by <code>scripts/capture-ui.sh</code>.</figcaption>
</figure>

## What happens when a target cannot draw it

**Every element node walks one ladder, per target, and stops at the first rung that works.**
The hours screen has a node on each rung, and both targets stop at the same rung for each:

| Rung | What the target does | The node on the hours screen | What both faces hold |
|---|---|---|---|
| 1. Native | draws the element itself: the target lists it in its `elements` | the meter, `urn:iki:ui:element:name:meter` | the meter node, unchanged |
| 2. Expansion | reads the definition and walks its expansion down this same ladder | the opening-hours card | a group, a heading, a table or list, a line of text |
| 3. Replacement | walks the node's own `replacement` subtree, down this same ladder | the week's holiday calendar | a list labeled *Closed*: *Closed on 25 December*, *Closed on 1 January* |
| 4. Fallback text | shows the node's `fallback` as a text node | the holiday calendar on its own | *The desk is closed on public holidays.* |

An outline cannot spell a replacement, so the week is a resource the desk serves: it answers
the calendar node as JSON, with its replacement inside. Nobody defines the calendar, so its
definition read is not found, and the ladder goes on to rung 3 or 4 instead of refusing the
screen. **Nothing is lost** because every rung ends in something the target draws: the fallback
text is required on every element node, so rung 4 always has words to show.

**The support matrix, `urn:iki:ui:support`, is where to look up what a target draws.** It
answers JSON. For each target it lists every kind, whether the
target renders it, and the kind it falls back to; and, for ikigai-ui's own elements, whether the
target draws them natively. It does not list the desk's element: look up the kinds its
expansion uses. There, `gpui`'s table is `{"renders":false,"fallback":"list"}`, which is why
the card's table became a list.

```rust
# extern crate ikigai_core;
# extern crate ui_faces;
# extern crate futures;
# extern crate serde_json;
use futures::executor::block_on;
use ikigai_core::{Iri, Request, Verb};
use serde_json::json;

let kernel = ui_faces::kernel();
let read = |name: &str| {
    let rep = block_on(kernel.issue(
        Request::new(Verb::Source, Iri::parse(name).unwrap()),
        &ui_faces::visitor(),
    ))
    .unwrap();
    String::from_utf8(rep.bytes).unwrap()
};
let matrix: serde_json::Value = serde_json::from_str(&read("urn:iki:ui:support")).unwrap();
assert_eq!(matrix["gpui"]["kind"]["table"], json!({"renders": false, "fallback": "list"}));
assert_eq!(matrix["html"]["kind"]["table"], json!({"renders": true, "fallback": null}));
assert_eq!(matrix["gpui"]["element"]["urn:iki:ui:element:name:meter"], json!(true));
assert_eq!(matrix["html"]["element"]["urn:iki:ui:element:name:meter"], json!(true));
assert!(matrix["gpui"]["element"].get(ui_faces::components::OPENING_HOURS).is_none());

for target in ["html", "gpui"] {
    let face = read(&format!("urn:iki:ui:face:target:{target}:screen:hours"));
    // 1. Native: the meter node stays a meter.
    assert!(face.contains(r#"{"kind":"urn:iki:ui:element:name:meter","properties":{"fallback":"Messages answered within a day: 92 of 100.""#));
    // 3. Replacement: the week's calendar becomes its replacement list.
    assert!(face.contains(r#"{"kind":"list","properties":{"label":"Closed"},"children":[{"kind":"text","properties":{"content":"Closed on 25 December"}},{"kind":"text","properties":{"content":"Closed on 1 January"}}]}"#));
    // 4. Fallback text: the calendar on its own becomes its fallback.
    assert!(face.contains(r#"{"kind":"text","properties":{"content":"The desk is closed on public holidays."}}"#));
    assert!(!face.contains("holiday-calendar"));
}
```

## A component keeps the caller's authority

**An expansion is read under the caller's grant, like the rest of the screen.** The card's
expansion holds a `reference` to the rota, `urn:iki:tutorial:faces:rota`, which requires the
inbox read grant. A visitor does not hold it: their card shows the reference's fallback, *Who
is on the desk today is shown to staff.* Staff hold it: their card shows *Grace is on the desk
today.* The definition is the same for both, and so is the outline; only the grant differs.

```rust
# extern crate ikigai_core;
# extern crate ui_faces;
# extern crate futures;
use futures::executor::block_on;
use ikigai_core::{Capability, Iri, Request, Verb};
use ui_faces::components::{ROTA_TODAY, ROTA_WITHHELD};

let kernel = ui_faces::kernel();
let face = |target: &str, cap: &Capability| {
    let name = format!("urn:iki:ui:face:target:{target}:screen:hours");
    let rep = block_on(kernel.issue(Request::new(Verb::Source, Iri::parse(name).unwrap()), cap));
    String::from_utf8(rep.unwrap().bytes).unwrap()
};
for target in ["html", "gpui"] {
    let visitor = face(target, &ui_faces::visitor());
    assert!(visitor.contains(ROTA_WITHHELD));
    assert!(!visitor.contains("Grace"));
    let staff = face(target, &ui_faces::staff());
    assert!(staff.contains(ROTA_TODAY));
    assert!(!staff.contains(ROTA_WITHHELD));
}
assert_eq!(ROTA_WITHHELD, "Who is on the desk today is shown to staff.");
assert_eq!(ROTA_TODAY, "Grace is on the desk today.");
```

## What a component cannot do

**A definition composes kinds the model knows, and nothing else.** ikigai-ui refuses three
things:

- **Markup or script.** A definition has only its three fields; any other, a `script` field
  say, is refused. An argument's value is text in a text node, never markup.
- **A kind the model does not know.** The expansion is checked against the model's closed list
  of kinds.
- **Expanding without end.** An element whose expansion reaches itself is a cycle. Nesting past
  32 expansions, or producing more than 10,000 nodes, is refused too.

A desk that defines a `banner` whose expansion is a `marquee` gets this refusal, in ikigai-ui's
words:

```text
invalid argument `model`: /: `marquee` is not a kind
```

```rust
# extern crate ikigai_core;
# extern crate ikigai_ui;
# extern crate ui_faces;
# extern crate futures;
# extern crate serde_json;
use std::collections::BTreeMap;
use futures::executor::block_on;
use ikigai_core::{Iri, Request, Verb};
use ikigai_ui::element::{expand_with, Definition};
use ikigai_ui::target::Descriptor;

// The html target's descriptor, as the face reads it.
let kernel = ui_faces::kernel();
let html = block_on(kernel.issue(
    Request::new(Verb::Source, Iri::parse("urn:iki:ui:target:name:html").unwrap()),
    &ui_faces::visitor(),
))
.unwrap();
let descriptor = Descriptor::parse(&html.bytes, "html").unwrap();

// The face's own expansion step, over one banner node.
let banner = "urn:iki:tutorial:faces:ui:element:name:banner";
let expand = |definition: &str| {
    let definitions: BTreeMap<_, _> =
        [(banner.to_string(), Definition::parse(definition.as_bytes(), banner)?)].into();
    let node = serde_json::from_value(serde_json::json!({
        "kind": banner, "properties": {"fallback": "The desk is open."}
    }))
    .unwrap();
    expand_with(&node, &descriptor, &definitions)
};
let refused = expand(r#"{"arguments":[],"expansion":{"kind":"marquee","properties":{"content":"Open!"}}}"#);
assert_eq!(
    refused.unwrap_err().to_string(),
    "invalid argument `model`: /: `marquee` is not a kind"
);
let script = expand(r#"{"arguments":[],"expansion":{"kind":"text","properties":{"content":"Open"}},"script":"alert(1)"}"#);
assert!(script.unwrap_err().to_string().contains("unknown field `script`"));
let cycle = expand(&format!(
    r#"{{"arguments":[],"expansion":{{"kind":"{banner}","properties":{{"fallback":"Again"}}}}}}"#
));
assert_eq!((ikigai_ui::element::MAX_DEPTH, ikigai_ui::element::MAX_NODES), (32, 10_000));
assert!(cycle.unwrap_err().to_string().ends_with("its expansion is a cycle: urn:iki:tutorial:faces:ui:element:name:banner → urn:iki:tutorial:faces:ui:element:name:banner"));
```

## What is not there yet

**Components you embed in a page you did not write are not built.** This part was planned to
cover them: a ledger, an item or a resource card placed in someone else's page, rendered with a
scoped, read-only token instead of the page's authority. ikigai-ui 0.7.0 has neither, so this
chapter does not teach them. A component here is read by a face on the desk's own kernel, under
the caller's own grant.

## Regenerating the pictures

`scripts/capture-ui.sh` writes the desk's pages, the hours screen among them, captures them in a
browser, and runs axe-core on each one. [`books/ui/src/images/README.md`](https://github.com/ikigai-rs/ikigai-tutorial/blob/main/books/ui/src/images/README.md)
says how to run it.
