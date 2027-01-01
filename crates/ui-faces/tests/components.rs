//! What the UI Book's "Components across targets" says of the desk's opening-hours element,
//! held here too, so `cargo test` fails before the book's own `mdbook test` does.

use std::collections::BTreeMap;

use futures::executor::block_on;
use ikigai_core::{Capability, Error, Iri, Kernel, Request, Verb};
use ikigai_ui::element::{expand_with, Definition};
use ikigai_ui::model::Node;
use ikigai_ui::target::Descriptor;
use ui_faces::components::{
    HOLIDAY_CALENDAR, OPENING_HOURS, ROTA, ROTA_TODAY, ROTA_WITHHELD, WEEK,
};

fn ask(kernel: &Kernel, name: &str, cap: &Capability) -> Result<String, Error> {
    let rep = block_on(kernel.issue(Request::new(Verb::Source, Iri::parse(name).unwrap()), cap))?;
    Ok(String::from_utf8(rep.bytes).unwrap())
}

fn face(kernel: &Kernel, target: &str, cap: &Capability) -> String {
    ask(
        kernel,
        &format!("urn:iki:ui:face:target:{target}:screen:hours"),
        cap,
    )
    .unwrap()
}

const TABLE: &str = r#"{"kind":"table","properties":{"caption":"When the desk is open"}"#;
const LIST: &str = r#"{"kind":"list","properties":{"label":"When the desk is open"}"#;
const METER: &str = r#"{"kind":"urn:iki:ui:element:name:meter","properties":{"fallback":"Messages answered within a day: 92 of 100.""#;
const REPLACED: &str = r#"{"kind":"list","properties":{"label":"Closed"},"children":[{"kind":"text","properties":{"content":"Closed on 25 December"}},{"kind":"text","properties":{"content":"Closed on 1 January"}}]}"#;
const FALLBACK: &str =
    r#"{"kind":"text","properties":{"content":"The desk is closed on public holidays."}}"#;

#[test]
fn the_definition_is_data_in_the_desks_namespace() {
    let kernel = ui_faces::kernel();
    assert!(OPENING_HOURS.starts_with(ui_faces::BASE));
    assert!(ikigai_ui::model::is_element(OPENING_HOURS));
    let definition = ask(&kernel, OPENING_HOURS, &ui_faces::visitor()).unwrap();
    let parsed = Definition::parse(definition.as_bytes(), OPENING_HOURS).unwrap();
    let names: Vec<_> = parsed.arguments.iter().map(|a| a.name.as_str()).collect();
    assert_eq!(names, ["title", "weekdays", "saturday"]);
    assert!(!definition.contains('<'));
    // Nobody defines the calendar: its definition is not found, and the screen still composes.
    assert!(matches!(
        ask(&kernel, HOLIDAY_CALENDAR, &ui_faces::visitor()),
        Err(Error::NotFound(_))
    ));
}

#[test]
fn two_targets_read_one_definition() {
    let kernel = ui_faces::kernel();
    let visitor = ui_faces::visitor();
    let html = face(&kernel, "html", &visitor);
    let gpui = face(&kernel, "gpui", &visitor);
    for face in [&html, &gpui] {
        // Expanded: no element node of the desk's is left in either tree.
        assert!(!face.contains("opening-hours"));
        assert!(!face.contains("holiday-calendar"));
        assert!(face
            .contains(r#"{"kind":"heading","properties":{"content":"Opening hours","level":2}}"#));
        // Native in both, the ladder's first rung.
        assert!(face.contains(METER));
        // The replacement, the third; the fallback text, the fourth.
        assert!(face.contains(REPLACED));
        assert!(face.contains(FALLBACK));
    }
    assert!(html.contains(TABLE) && !html.contains(LIST));
    assert!(gpui.contains(LIST) && !gpui.contains(TABLE));
    // The rows themselves are the same in both trees.
    let row = r#"{"kind":"text","properties":{"content":"Monday to Friday"}},{"kind":"text","properties":{"content":"9:00 to 17:00"}}"#;
    assert!(html.contains(row) && gpui.contains(row));
    // The default argument.
    assert!(html.contains(r#"{"kind":"text","properties":{"content":"Closed"}}"#));
}

#[test]
fn the_support_matrix_says_what_each_target_does_with_a_kind() {
    let kernel = ui_faces::kernel();
    let support = ask(&kernel, "urn:iki:ui:support", &ui_faces::visitor()).unwrap();
    let matrix: serde_json::Value = serde_json::from_str(&support).unwrap();
    assert_eq!(
        matrix["gpui"]["kind"]["table"],
        serde_json::json!({"renders": false, "fallback": "list"})
    );
    assert_eq!(
        matrix["html"]["kind"]["table"],
        serde_json::json!({"renders": true, "fallback": null})
    );
    for target in ["html", "gpui"] {
        assert_eq!(
            matrix[target]["element"]["urn:iki:ui:element:name:meter"],
            true
        );
        assert_eq!(matrix[target]["kind"]["heading"]["renders"], true);
        assert_eq!(matrix[target]["kind"]["group"]["renders"], true);
        assert_eq!(matrix[target]["kind"]["text"]["renders"], true);
        assert_eq!(matrix[target]["kind"]["list"]["renders"], true);
    }
    // It lists ikigai-ui's own elements, not the desk's.
    assert!(!support.contains("opening-hours"));
}

#[test]
fn the_component_keeps_the_callers_authority() {
    let kernel = ui_faces::kernel();
    assert!(matches!(
        ask(&kernel, ROTA, &ui_faces::visitor()),
        Err(Error::Denied(_))
    ));
    for target in ["html", "gpui"] {
        let visitor = face(&kernel, target, &ui_faces::visitor());
        assert!(visitor.contains(ROTA_WITHHELD));
        assert!(!visitor.contains("Grace"));
        let staff = face(&kernel, target, &ui_faces::staff());
        assert!(staff.contains(ROTA_TODAY));
        assert!(!staff.contains(ROTA_WITHHELD));
    }
    let page = ask(
        &kernel,
        "urn:iki:ui:html:screen:hours",
        &ui_faces::visitor(),
    )
    .unwrap();
    assert!(page.contains("<caption>When the desk is open</caption>"));
    assert!(page.contains(&format!("<p>{ROTA_WITHHELD}</p>")));
    // The week's node carries its own replacement.
    assert!(ask(&kernel, WEEK, &ui_faces::visitor())
        .unwrap()
        .contains("replacement"));
}

const BANNER: &str = "urn:iki:tutorial:faces:ui:element:name:banner";

fn expand(definition: &str) -> Result<Node, Error> {
    let kernel = ui_faces::kernel();
    let html = ask(&kernel, "urn:iki:ui:target:name:html", &ui_faces::visitor()).unwrap();
    let descriptor = Descriptor::parse(html.as_bytes(), "html").unwrap();
    let definitions: BTreeMap<_, _> = [(
        BANNER.to_string(),
        Definition::parse(definition.as_bytes(), BANNER)?,
    )]
    .into();
    let node: Node = serde_json::from_value(serde_json::json!({
        "kind": BANNER, "properties": {"fallback": "The desk is open."}
    }))
    .unwrap();
    expand_with(&node, &descriptor, &definitions)
}

#[test]
fn what_a_component_cannot_do() {
    let unknown = expand(
        r#"{"arguments":[],"expansion":{"kind":"marquee","properties":{"content":"Open!"}}}"#,
    );
    assert_eq!(
        unknown.unwrap_err().to_string(),
        "invalid argument `model`: /: `marquee` is not a kind"
    );
    let script = expand(
        r#"{"arguments":[],"expansion":{"kind":"text","properties":{"content":"Open"}},"script":"alert(1)"}"#,
    );
    assert!(script.unwrap_err().to_string().contains(
        "not an element definition: unknown field `script`, expected one of `arguments`, `requires`, `expansion`"
    ));
    let cycle = expand(&format!(
        r#"{{"arguments":[],"expansion":{{"kind":"{BANNER}","properties":{{"fallback":"Again"}}}}}}"#
    ));
    assert_eq!(
        cycle.unwrap_err().to_string(),
        format!(
            "invalid argument `element`: {BANNER}: its expansion is a cycle: {BANNER} → {BANNER}"
        )
    );
    // Markup in a value stays text in a text node.
    let text = expand(
        r#"{"arguments":[],"expansion":{"kind":"text","properties":{"content":"<b>Open</b>"}}}"#,
    )
    .unwrap();
    assert_eq!(text.kind, "text");
}

#[test]
fn the_chapter_quotes_the_definition_and_the_outline_as_they_are() {
    let chapter = include_str!("../../../books/ui/src/components/index.md");
    let definition = include_str!("../elements/opening-hours.json");
    let outline = include_str!("../screens/hours.outline");
    assert!(chapter.contains(&format!("```json\n{definition}```\n")));
    assert!(chapter.contains(&format!("```text\n{outline}```\n")));
}
