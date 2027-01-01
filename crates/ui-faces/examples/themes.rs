// Read the palette through the contact desk's kernel and check its contrast floor.
use futures::executor::block_on;
use ikigai_core::{ArgRef, Capability, Iri, Request, Verb};
use ikigai_ui::palette::{Table, LIGHT, PALETTES};
use ikigai_ui::testkit::contrast;

fn main() {
    let kernel = ui_faces::kernel();
    let read = |face: Option<&str>| {
        let mut request = Request::new(
            Verb::Source,
            Iri::parse("urn:iki:ui:palette:light").unwrap(),
        );
        if let Some(face) = face {
            request = request.with_arg("as", ArgRef::Inline(face.as_bytes().to_vec()));
        }
        String::from_utf8(
            block_on(kernel.issue(request, &Capability::root()))
                .unwrap()
                .bytes,
        )
        .unwrap()
    };
    let text = read(None);
    let turtle = read(Some("text/turtle"));
    println!("{}", text.lines().next().unwrap().trim());
    println!("{}", turtle.lines().next().unwrap());
    assert!(contrast::failures(&PALETTES).is_empty());
    println!("All palette pairs pass.");
    let bad = LIGHT
        .declarations()
        .replace("--fg: #1b1f24;", "--fg: #ffffff;");
    println!("{}", Table::parse("light", &bad).unwrap_err());
}
