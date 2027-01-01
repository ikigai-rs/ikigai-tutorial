// A host binds one palette ahead of the UI space.
use std::sync::Arc;

use futures::executor::block_on;
use ikigai_core::{
    Capability, EndpointSpace, Exact, Fallback, FnEndpoint, Invocation, Iri, Kernel, ReprType,
    Representation, Request, Verb,
};
use ikigai_ui::palette::{Table, LIGHT};

fn main() {
    let replacement = LIGHT
        .declarations()
        .replace("--fg: #1b1f24;", "--fg: #000000;");
    let override_space = EndpointSpace::new().bind(
        Exact::new("urn:iki:ui:palette:light"),
        FnEndpoint::new("host-light-palette", move |_: &Invocation<'_>| {
            Ok(Representation::new(
                ReprType::new("text/plain"),
                replacement.clone().into_bytes(),
            ))
        }),
    );
    let root = Fallback::new(vec![
        Arc::new(override_space),
        ui_faces::root(Default::default()),
    ]);
    let kernel = Kernel::with_meta_renderer(Arc::new(root), Arc::new(ikigai_vocab::TurtleRenderer));
    let read = |name: &str| {
        String::from_utf8(
            block_on(kernel.issue(
                Request::new(Verb::Source, Iri::parse(name).unwrap()),
                &Capability::root(),
            ))
            .unwrap()
            .bytes,
        )
        .unwrap()
    };
    let palette = read("urn:iki:ui:palette:light");
    let table = Table::parse("light", &palette).unwrap();
    assert_eq!(table.get("fg"), Some(0));
    let stylesheet = read(ikigai_ui::TOKENS_CSS);
    assert!(stylesheet.contains("--fg: #000000;"));
    let page = read("urn:iki:tutorial:faces:page:contact");
    assert!(page.contains("/ui/tokens.css"));
}
