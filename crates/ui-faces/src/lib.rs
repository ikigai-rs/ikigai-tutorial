//! The contact desk of Building ikigai UIs: one small model, read by a person through its HTML
//! face and by an agent through its contract and the action manifold (`urn:kernel:actions`).
//!
//! | name | kind | what it is |
//! |---|---|---|
//! | [`CONTACT`] | the service | a Sink: name and message; requires [`CONTACT_WRITE`] |
//! | [`INBOX`] | data | a UI text node naming the latest sender; requires [`INBOX_READ`] |
//! | [`SECRET`] | the webhook secret | a Sink only, never a Source; requires [`SECRET_WRITE`] |
//! | [`ROSTER`] | data | a UI text node every caller may read |
//! | `urn:iki:ui:screen:name:{screen}:source` | resource | the outlines in `screens/` ([`SCREENS`]) |
//! | `{BASE}page:{screen}` | composition | ikigai-ui's page shell over the screen's HTML face |
//! | [`components`] | the desk's own element | `opening-hours`, as data, and what the hours screen reads |
//!
//! Nothing here builds HTML for a screen: ikigai-ui composes each screen under the caller's
//! capability and renders it through its html target. A reference the caller may not read is
//! withheld (its fallback text, never its value); a region reads only what it allows; a field
//! that names its own resource is a write-only form.

#![forbid(unsafe_code)]

pub mod components;

use std::sync::{Arc, Mutex};

use ikigai_core::{
    ActionSpec, ArgSpec, AsyncFnEndpoint, Capability, Description, EndpointSpace, Error, Exact,
    Fallback, FnEndpoint, Invocation, InvokeFuture, Iri, Kernel, ReprType, Representation, Request,
    Space, UriTemplate, Verb,
};

/// Every name this crate binds starts here.
pub const BASE: &str = "urn:iki:tutorial:faces:";
/// The contact desk: its Sink takes a message.
pub const CONTACT: &str = "urn:iki:tutorial:faces:contact";
/// The latest message's sender, as a UI node.
pub const INBOX: &str = "urn:iki:tutorial:faces:inbox";
/// The webhook secret: written, never read.
pub const SECRET: &str = "urn:iki:tutorial:faces:webhook-secret";
/// Who answers messages, as a UI node every caller may read.
pub const ROSTER: &str = "urn:iki:tutorial:faces:roster";
/// What a write to [`CONTACT`] requires.
pub const CONTACT_WRITE: &str = "urn:cap:iki:tutorial:faces:contact:write";
/// What reading [`INBOX`] requires.
pub const INBOX_READ: &str = "urn:cap:iki:tutorial:faces:inbox:read";
/// What a write to [`SECRET`] requires.
pub const SECRET_WRITE: &str = "urn:cap:iki:tutorial:faces:secret:write";
/// What the contact screen shows of [`INBOX`] to a caller who may not read it.
pub const INBOX_WITHHELD: &str =
    "Recent messages are withheld: reading them needs the inbox read grant.";

/// A visitor's grant: they may write to the desk, and nothing else.
pub const VISITOR_SCOPES: [&str; 1] = [CONTACT_WRITE];
/// The desk's staff: they may also read the inbox and replace the webhook secret.
pub const STAFF_SCOPES: [&str; 3] = [CONTACT_WRITE, INBOX_READ, SECRET_WRITE];

/// A visitor's capability ([`VISITOR_SCOPES`]): the same for a person and for an agent.
pub fn visitor() -> Capability {
    Capability::root().attenuate(VISITOR_SCOPES)
}

/// A staff member's capability ([`STAFF_SCOPES`]).
pub fn staff() -> Capability {
    Capability::root().attenuate(STAFF_SCOPES)
}

/// The screens, by name and page title.
pub const PAGES: [(&str, &str); 4] = [
    ("contact", "Contact"),
    ("secret", "Webhook secret"),
    ("desk", "Desk"),
    ("hours", "Opening hours"),
];

/// One accepted message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// Who wrote.
    pub name: String,
    /// What they said.
    pub message: String,
}

/// The desk's state: the messages in order, and the webhook secret.
#[derive(Debug, Default)]
pub struct Desk {
    /// Every accepted message, oldest first.
    pub messages: Vec<Message>,
    /// The current webhook secret, if one was written. Nothing serves it.
    pub secret: Option<String>,
}

/// The desk's state, shared by its endpoints.
pub type Store = Arc<Mutex<Desk>>;

fn invalid(name: &str, detail: impl Into<String>) -> Error {
    Error::InvalidArgument {
        name: name.into(),
        detail: detail.into(),
    }
}

fn held(store: &Store) -> Result<std::sync::MutexGuard<'_, Desk>, Error> {
    store.lock().map_err(|_| Error::Endpoint("poisoned".into()))
}

fn ui_text(content: &str) -> Result<Representation, Error> {
    let node = serde_json::json!({"kind": "text", "properties": {"content": content}});
    Ok(Representation::new(
        ReprType::new(ikigai_ui::model::MEDIA_TYPE),
        serde_json::to_vec(&node).map_err(|e| Error::Endpoint(e.to_string()))?,
    ))
}

const XSD_STRING: &str = "http://www.w3.org/2001/XMLSchema#string";
const HTML: &str = "text/html";

fn contact(store: Store) -> FnEndpoint {
    FnEndpoint::new("faces-contact", move |inv: &Invocation<'_>| {
        let name = inv
            .optional_str("name")?
            .unwrap_or_default()
            .trim()
            .to_string();
        let message = inv
            .optional_str("message")?
            .unwrap_or_default()
            .trim()
            .to_string();
        if name.is_empty() {
            return Err(invalid("name", "say who you are"));
        }
        if message.is_empty() {
            return Err(invalid("message", "say what you want to say"));
        }
        held(&store)?.messages.push(Message { name, message });
        Ok(Representation::new(
            ReprType::new(HTML),
            b"<p role=\"status\">Thank you. Your message is stored.</p>".to_vec(),
        ))
    })
    .with_description(
        Description::new("faces-contact")
            .title("Contact")
            .summary("The contact desk: leave a message.")
            .verb(Verb::Sink)
            .verb(Verb::Meta)
            .action(
                ActionSpec::new(Verb::Sink)
                    .summary("Leave a message.")
                    .requires(CONTACT_WRITE)
                    .input(
                        ArgSpec::new("name")
                            .summary("Who is writing.")
                            .class(XSD_STRING),
                    )
                    .input(
                        ArgSpec::new("message")
                            .summary("What you want to say.")
                            .class(XSD_STRING),
                    )
                    .output(HTML),
            ),
    )
}

fn inbox(store: Store) -> FnEndpoint {
    FnEndpoint::new("faces-inbox", move |_: &Invocation<'_>| {
        let content = match held(&store)?.messages.last() {
            Some(m) => format!("Latest message from {}: {}", m.name, m.message),
            None => "No messages yet.".to_string(),
        };
        ui_text(&content)
    })
    .with_description(
        Description::new("faces-inbox")
            .title("The inbox")
            .summary("The latest message and its sender, as a UI text node.")
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .requires(INBOX_READ)
            .output(ikigai_ui::model::MEDIA_TYPE),
    )
}

fn secret(store: Store) -> FnEndpoint {
    FnEndpoint::new("faces-webhook-secret", move |inv: &Invocation<'_>| {
        // Written, never read: no verb but Sink reaches the stored value.
        if inv.request.verb != Verb::Sink {
            return Err(Error::Unsupported {
                verb: Some(inv.request.verb),
                detail: "the webhook secret is written, never read".into(),
            });
        }
        let value = inv.optional_str("value")?.unwrap_or_default();
        if value.len() < 16 {
            return Err(invalid("value", "at least 16 characters"));
        }
        held(&store)?.secret = Some(value.to_string());
        Ok(Representation::new(
            ReprType::new(HTML),
            b"<p role=\"status\">The webhook secret is replaced.</p>".to_vec(),
        ))
    })
    .with_description(
        Description::new("faces-webhook-secret")
            .title("Webhook secret")
            .summary("Replace the secret the desk signs its webhooks with. It is never read back.")
            .verb(Verb::Sink)
            .verb(Verb::Meta)
            .action(
                ActionSpec::new(Verb::Sink)
                    .summary("Replace the webhook secret.")
                    .requires(SECRET_WRITE)
                    .input(
                        ArgSpec::new("value")
                            .summary("The new secret, at least 16 characters.")
                            .class(XSD_STRING),
                    )
                    .output(HTML),
            ),
    )
}

fn roster() -> FnEndpoint {
    FnEndpoint::new("faces-roster", |_: &Invocation<'_>| {
        Ok(ui_text("Messages are answered by the desk's staff.")?.cacheable())
    })
    .with_description(
        Description::new("faces-roster")
            .title("Roster")
            .summary("Who answers messages, as a UI text node.")
            .verb(Verb::Source)
            .verb(Verb::Meta)
            .output(ikigai_ui::model::MEDIA_TYPE),
    )
}

/// The desk's service: the contact Sink, the inbox, the webhook secret and the roster.
pub fn service(store: Store) -> EndpointSpace {
    EndpointSpace::new()
        .bind(Exact::new(CONTACT), contact(store.clone()))
        .bind(Exact::new(INBOX), inbox(store.clone()))
        .bind(Exact::new(SECRET), secret(store))
        .bind(Exact::new(ROSTER), roster())
}

/// Where a host may override the screens from (nothing is bound here, so the compiled-in
/// outlines answer).
pub const DIR: &str = "urn:iki:tutorial:faces:dir:";

/// The screens' outlines.
pub const SCREENS: [ikigai_ui::Artifact; 5] = [
    ikigai_ui::Artifact {
        iri: "urn:iki:ui:screen:name:contact:source",
        id: "faces-screen-contact-source",
        file: "screens/contact.outline",
        media_type: "text/plain; charset=utf-8",
        bytes: include_bytes!("../screens/contact.outline"),
    },
    ikigai_ui::Artifact {
        iri: "urn:iki:ui:screen:name:secret:source",
        id: "faces-screen-secret-source",
        file: "screens/secret.outline",
        media_type: "text/plain; charset=utf-8",
        bytes: include_bytes!("../screens/secret.outline"),
    },
    ikigai_ui::Artifact {
        iri: "urn:iki:ui:screen:name:desk:source",
        id: "faces-screen-desk-source",
        file: "screens/desk.outline",
        media_type: "text/plain; charset=utf-8",
        bytes: include_bytes!("../screens/desk.outline"),
    },
    ikigai_ui::Artifact {
        iri: "urn:iki:ui:screen:name:nosy:source",
        id: "faces-screen-nosy-source",
        file: "screens/nosy.outline",
        media_type: "text/plain; charset=utf-8",
        bytes: include_bytes!("../screens/nosy.outline"),
    },
    ikigai_ui::Artifact {
        iri: "urn:iki:ui:screen:name:hours:source",
        id: "faces-screen-hours-source",
        file: "screens/hours.outline",
        media_type: "text/plain; charset=utf-8",
        bytes: include_bytes!("../screens/hours.outline"),
    },
];

fn page_name(inv: &Invocation<'_>) -> Result<(&'static str, &'static str), Error> {
    let name = inv.bindings.get("name").unwrap_or_default();
    PAGES
        .iter()
        .copied()
        .find(|(n, _)| *n == name)
        .ok_or_else(|| Error::NotFound(format!("no page `{name}`")))
}

fn by_name(id: &str, summary: &str) -> Description {
    Description::new(id)
        .title(id)
        .summary(summary)
        .verb(Verb::Source)
        .verb(Verb::Meta)
        .input(ArgSpec::new("name").class(XSD_STRING).binding())
        .output(HTML)
}

/// The pages' own names: a header, and a title and a fragment per screen, the fragment a
/// heading over ikigai-ui's HTML face of the screen.
pub fn site() -> EndpointSpace {
    let nav = PAGES
        .iter()
        .map(|(name, title)| format!("<li><a href=\"/page/{name}\">{title}</a></li>"))
        .collect::<String>();
    let header = format!("<nav aria-label=\"Site\"><ul role=\"list\">{nav}</ul></nav>");
    EndpointSpace::new()
        .bind(
            Exact::new(format!("{BASE}header")),
            FnEndpoint::new("faces-header", move |_: &Invocation<'_>| {
                Ok(
                    Representation::new(ReprType::new(HTML), header.clone().into_bytes())
                        .cacheable(),
                )
            })
            .with_description(
                Description::new("faces-header")
                    .title("faces-header")
                    .summary("The desk's header: its pages.")
                    .verb(Verb::Source)
                    .verb(Verb::Meta)
                    .output(HTML),
            ),
        )
        .bind(
            UriTemplate::parse(format!("{BASE}title:{{name}}")).expect("a template"),
            FnEndpoint::new("faces-title", |inv: &Invocation<'_>| {
                Ok(
                    Representation::new(ReprType::new(HTML), page_name(inv)?.1.as_bytes().to_vec())
                        .cacheable(),
                )
            })
            .with_description(by_name("faces-title", "A page's title, as text.")),
        )
        .bind(
            UriTemplate::parse(format!("{BASE}fragment:{{name}}")).expect("a template"),
            AsyncFnEndpoint::new(
                "faces-fragment",
                |inv: &Invocation<'_>| -> InvokeFuture<'_> {
                    Box::pin(async move {
                        let (name, title) = page_name(inv)?;
                        let face = Iri::parse(format!("{}{name}", ikigai_ui::html::SCREEN_PREFIX))
                            .map_err(|e| invalid("name", e.to_string()))?;
                        let inner = inv.issue(Request::new(Verb::Source, face)).await?;
                        let mut bytes = format!("<h1>{title}</h1>\n").into_bytes();
                        bytes.extend_from_slice(&inner.bytes);
                        Ok(Representation::new(ReprType::new(HTML), bytes))
                    })
                },
            )
            .with_description(by_name(
                "faces-fragment",
                "A page's fragment: its heading and the screen's HTML face.",
            )),
        )
}

/// The root space: ikigai-ui, the page family, the site, the service, the screens' sources,
/// and last ikigai-ui's screens, each compiled from its source.
pub fn root(store: Store) -> Arc<dyn Space> {
    let family = ikigai_ui::Pages::new("faces", BASE)
        .stylesheet("/ui/base.css")
        .build()
        .expect("a valid family");
    Arc::new(Fallback::new(vec![
        Arc::new(ikigai_ui::space()),
        Arc::new(family),
        Arc::new(site()),
        Arc::new(service(store)),
        Arc::new(components::space()),
        Arc::new(ikigai_ui::artifacts(&SCREENS, DIR).expect("a valid set of screens")),
        Arc::new(ikigai_ui::screen::screens()),
    ]))
}

/// A kernel over [`root`] with a fresh, empty desk, and the Meta renderer that reads a contract
/// as Turtle.
pub fn kernel() -> Kernel {
    kernel_over(Store::default())
}

/// A kernel over [`root`] on `store`.
pub fn kernel_over(store: Store) -> Kernel {
    Kernel::with_meta_renderer(root(store), Arc::new(ikigai_vocab::TurtleRenderer))
}
