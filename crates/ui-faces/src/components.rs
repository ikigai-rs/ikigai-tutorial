//! The desk's own component (Building ikigai UIs, "Components across targets"): a custom element
//! defined as data in the desk's namespace, and what the opening-hours screen reads with it.
//!
//! | name | kind | what it is |
//! |---|---|---|
//! | [`OPENING_HOURS`] | element definition | `elements/opening-hours.json`: its arguments and its expansion over core kinds |
//! | `{BASE}ui:element:name:{name}` | the desk's elements | a definition for each of [`ELEMENTS`], `NotFound` for any other name |
//! | [`ROTA`] | data | who is on the desk today, a UI text node; requires [`INBOX_READ`](crate::INBOX_READ) |
//! | [`WEEK`] | data | a [`HOLIDAY_CALENDAR`] node with a replacement subtree |
//!
//! Nothing here renders the element: ikigai-ui takes each element node down its ladder for the
//! target a face names (native, expansion, replacement, fallback text).

use ikigai_core::{
    Description, EndpointSpace, Error, Exact, FnEndpoint, Invocation, ReprType, Representation,
    UriTemplate, Verb,
};

use crate::{ui_text, BASE, INBOX_READ};

/// The desk's opening-hours card, a custom element in the desk's own namespace.
pub const OPENING_HOURS: &str = "urn:iki:tutorial:faces:ui:element:name:opening-hours";
/// A holiday calendar: an element the desk names but does not define.
pub const HOLIDAY_CALENDAR: &str = "urn:iki:tutorial:faces:ui:element:name:holiday-calendar";
/// Who is on the desk today, for staff.
pub const ROTA: &str = "urn:iki:tutorial:faces:rota";
/// The week's closures: a [`HOLIDAY_CALENDAR`] node that carries its own replacement.
pub const WEEK: &str = "urn:iki:tutorial:faces:week";
/// What the opening-hours card shows of [`ROTA`] to a caller who may not read it.
pub const ROTA_WITHHELD: &str = "Who is on the desk today is shown to staff.";
/// What [`ROTA`] says.
pub const ROTA_TODAY: &str = "Grace is on the desk today.";

/// The elements the desk defines, by name, each a JSON definition.
pub const ELEMENTS: [(&str, &[u8]); 1] = [(
    "opening-hours",
    include_bytes!("../elements/opening-hours.json"),
)];

/// The week's closures, as a UI node: the calendar element, which nobody defines, with a
/// replacement subtree a target walks when it cannot draw or expand the calendar.
pub const WEEK_NODE: &str = r#"{
  "kind": "urn:iki:tutorial:faces:ui:element:name:holiday-calendar",
  "properties": { "fallback": "The desk is closed on public holidays." },
  "replacement": {
    "kind": "list",
    "properties": { "label": "Closed" },
    "children": [
      { "kind": "text", "properties": { "content": "Closed on 25 December" } },
      { "kind": "text", "properties": { "content": "Closed on 1 January" } }
    ]
  }
}"#;

const JSON: &str = "application/json";

fn definitions() -> FnEndpoint {
    FnEndpoint::new("faces-element", |inv: &Invocation<'_>| {
        let name = inv.bindings.get("name").unwrap_or_default();
        let (_, bytes) = ELEMENTS
            .iter()
            .find(|(n, _)| *n == name)
            .ok_or_else(|| Error::NotFound(format!("{BASE}ui:element:name:{name}: no such element")))?;
        Ok(Representation::new(ReprType::new(JSON), bytes.to_vec()).cacheable())
    })
    .with_description(
        Description::new("faces-element")
            .title("The desk's custom elements")
            .summary("An element's definition, as data: its arguments and its expansion over core kinds.")
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .output(JSON),
    )
}

fn rota() -> FnEndpoint {
    FnEndpoint::new("faces-rota", |_: &Invocation<'_>| ui_text(ROTA_TODAY)).with_description(
        Description::new("faces-rota")
            .title("Rota")
            .summary("Who is on the desk today, as a UI text node.")
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .requires(INBOX_READ)
            .output(ikigai_ui::model::MEDIA_TYPE),
    )
}

fn week() -> FnEndpoint {
    FnEndpoint::new("faces-week", |_: &Invocation<'_>| {
        Ok(Representation::new(
            ReprType::new(ikigai_ui::model::MEDIA_TYPE),
            WEEK_NODE.as_bytes().to_vec(),
        )
        .cacheable())
    })
    .with_description(
        Description::new("faces-week")
            .title("The week's closures")
            .summary("A holiday-calendar element with a replacement subtree, as a UI node.")
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .output(ikigai_ui::model::MEDIA_TYPE),
    )
}

/// The desk's element definitions, the rota and the week.
pub fn space() -> EndpointSpace {
    EndpointSpace::new()
        .bind(
            UriTemplate::parse(format!("{BASE}ui:element:name:{{name}}")).expect("a template"),
            definitions(),
        )
        .bind(Exact::new(ROTA), rota())
        .bind(Exact::new(WEEK), week())
}
