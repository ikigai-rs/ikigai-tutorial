//! Write the contact desk's pages as a static site, for the UI Book's screenshots and their axe
//! run: `cargo run -p ui-faces --example site -- <dir>`. `scripts/capture-ui.sh` runs it.
//!
//! Every page in light, dark and high contrast themes, under each grant, at
//! `/page/{screen}-{grant}-{theme}.html`, and ikigai-ui's assets at the paths the shell links them
//! by. The desk is in a known state first: a visitor left one message, and the staff replaced the
//! webhook secret. Each page is the kernel's own answer, the same bytes a door would serve.

use std::path::PathBuf;

use futures::executor::block_on;
use ikigai_core::{ArgRef, Capability, Iri, Kernel, Request, Verb};

fn issue(kernel: &Kernel, cap: &Capability, request: Request) -> Result<Vec<u8>, String> {
    block_on(kernel.issue(request, cap))
        .map(|rep| rep.bytes)
        .map_err(|e| e.to_string())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("usage: cargo run -p ui-faces --example site -- <dir>")?,
    );
    let kernel = ui_faces::kernel();
    let sink = |iri: &str, args: &[(&str, &str)], cap: &Capability| {
        let mut request = Request::new(Verb::Sink, Iri::parse(iri).expect("an IRI"));
        for (name, value) in args {
            request = request.with_arg(*name, ArgRef::Inline(value.as_bytes().to_vec()));
        }
        issue(&kernel, cap, request)
    };
    sink(
        ui_faces::CONTACT,
        &[
            ("name", "Ada"),
            ("message", "Is the desk open on Saturday?"),
        ],
        &ui_faces::visitor(),
    )?;
    sink(
        ui_faces::SECRET,
        &[("value", "correct-horse-battery-staple")],
        &ui_faces::staff(),
    )?;

    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for (path, iri) in [
        ("ui/htmx", "urn:iki:ui:htmx"),
        ("ui/shell.js", "urn:iki:ui:shell.js"),
        ("ui/scene-renderer.js", "urn:iki:ui:scene-renderer.js"),
        ("ui/tokens.css", ikigai_ui::TOKENS_CSS),
        ("ui/base.css", "urn:iki:ui:base.css"),
    ] {
        let bytes = issue(
            &kernel,
            &ui_faces::visitor(),
            Request::new(Verb::Source, Iri::parse(iri)?),
        )?;
        files.push((path.to_string(), bytes));
    }
    for (grant, cap) in [
        ("visitor", ui_faces::visitor()),
        ("staff", ui_faces::staff()),
    ] {
        for (screen, _) in ui_faces::PAGES {
            for theme in ["light", "dark", "high-contrast"] {
                let page = issue(
                    &kernel,
                    &cap,
                    Request::new(
                        Verb::Source,
                        Iri::parse(format!("{}page:{screen}", ui_faces::BASE))?,
                    )
                    .with_arg("theme", ArgRef::Inline(theme.as_bytes().to_vec())),
                )?;
                files.push((format!("page/{screen}-{grant}-{theme}.html"), page));
            }
        }
    }
    for (path, bytes) in &files {
        let at = dir.join(path);
        std::fs::create_dir_all(at.parent().expect("a file in a directory"))?;
        std::fs::write(&at, bytes)?;
    }
    println!("{} files in {}", files.len(), dir.display());
    Ok(())
}
