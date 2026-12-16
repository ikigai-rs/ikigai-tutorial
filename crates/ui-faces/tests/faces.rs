//! What the UI Book's "One model, many faces" and "Security defaults" say of the contact desk,
//! held here too, so `cargo test` fails before the book's own `mdbook test` does.

use futures::executor::block_on;
use ikigai_core::{ArgRef, Capability, Error, Iri, Kernel, Request, Verb};

fn ask(kernel: &Kernel, verb: Verb, name: &str, cap: &Capability) -> Result<String, Error> {
    let rep = block_on(kernel.issue(Request::new(verb, Iri::parse(name).unwrap()), cap))?;
    Ok(String::from_utf8(rep.bytes).unwrap())
}

fn actions(kernel: &Kernel, cap: &Capability) -> Vec<String> {
    ask(kernel, Verb::Source, "urn:kernel:actions", cap)
        .unwrap()
        .lines()
        .filter(|l| l.starts_with(ui_faces::BASE))
        .map(str::to_string)
        .collect()
}

#[test]
fn the_manifold_and_the_page_agree_under_each_grant() {
    let kernel = ui_faces::kernel();
    block_on(
        kernel.issue(
            Request::new(Verb::Sink, Iri::parse(ui_faces::CONTACT).unwrap())
                .with_arg("name", ArgRef::Inline(b"Ada".to_vec()))
                .with_arg("message", ArgRef::Inline(b"Hello".to_vec())),
            &ui_faces::visitor(),
        ),
    )
    .unwrap();
    for (cap, reads) in [(ui_faces::visitor(), false), (ui_faces::staff(), true)] {
        let listed = actions(&kernel, &cap);
        assert!(listed.iter().any(|a| a == ui_faces::CONTACT));
        assert!(listed.iter().any(|a| a == ui_faces::ROSTER));
        assert_eq!(listed.iter().any(|a| a == ui_faces::INBOX), reads);
        assert_eq!(listed.iter().any(|a| a == ui_faces::SECRET), reads);
        let page = ask(
            &kernel,
            Verb::Source,
            "urn:iki:ui:html:screen:contact",
            &cap,
        )
        .unwrap();
        assert_eq!(page.contains("Latest message from Ada: Hello"), reads);
        assert_eq!(page.contains(ui_faces::INBOX_WITHHELD), !reads);
    }
}

#[test]
fn every_page_composes_under_both_grants() {
    let kernel = ui_faces::kernel();
    for cap in [ui_faces::visitor(), ui_faces::staff()] {
        for (screen, title) in ui_faces::PAGES {
            let page = ask(
                &kernel,
                Verb::Source,
                &format!("{}page:{screen}", ui_faces::BASE),
                &cap,
            )
            .unwrap();
            assert!(page.contains(&format!("<h1>{title}</h1>")), "{screen}");
        }
    }
}

#[test]
fn a_region_refuses_what_it_does_not_allow() {
    let kernel = ui_faces::kernel();
    let staff = ui_faces::staff();
    assert!(ask(&kernel, Verb::Source, "urn:iki:ui:html:screen:desk", &staff).is_ok());
    assert!(matches!(
        ask(&kernel, Verb::Source, "urn:iki:ui:html:screen:nosy", &staff),
        Err(Error::Unresolved(_))
    ));
}

#[test]
fn the_secret_is_written_never_read() {
    let kernel = ui_faces::kernel();
    let staff = ui_faces::staff();
    block_on(
        kernel.issue(
            Request::new(Verb::Sink, Iri::parse(ui_faces::SECRET).unwrap())
                .with_arg("value", ArgRef::Inline(b"0123456789abcdef".to_vec())),
            &staff,
        ),
    )
    .unwrap();
    let face = ask(
        &kernel,
        Verb::Source,
        "urn:iki:ui:html:screen:secret",
        &staff,
    )
    .unwrap();
    assert!(!face.contains("0123456789abcdef"));
    assert!(matches!(
        ask(&kernel, Verb::Source, ui_faces::SECRET, &staff),
        Err(Error::Unsupported { .. })
    ));
    let refused = block_on(
        kernel.issue(
            Request::new(Verb::Sink, Iri::parse(ui_faces::SECRET).unwrap())
                .with_arg("value", ArgRef::Inline(b"0123456789abcdef".to_vec())),
            &ui_faces::visitor(),
        ),
    );
    assert!(matches!(refused, Err(Error::Denied(_))));
}
