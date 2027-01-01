# Themes and the contrast floor

The [artifact directory](artifacts.md) lets a host replace resources. A palette is one such
resource: it names the colors used by the shared token set. The same names reach the page and
the native face. The host can change colors without changing the model's content or controls.

## One token set

`urn:iki:ui:palette:light`, `:dark` and `:high-contrast` each answer a table of the same 15
color tokens. For example, `bg` is a ground, `fg` is text, and `focus` is a focus ring. The
plain-text face writes CSS custom-property declarations; asking for `as=text/turtle` gives one
triple per token. These are two representations of the palette, not two independent sets of
colors. The token stylesheet also defines layout tokens, such as radius and gap.

This example is `crates/ui-faces/examples/themes.rs`. It reads both faces through the contact
desk's kernel, checks the compiled palettes, and tries a bad replacement. Run it from the
repository root with `cargo run -p ui-faces --example themes`. The listing also runs in
`mdbook test`.

```rust
# extern crate futures;
# extern crate ikigai_core;
# extern crate ikigai_ui;
# extern crate ui_faces;
{{#include ../../../../crates/ui-faces/examples/themes.rs}}
```

The run prints the first line of each face, then the check and refusal:

```text
--bg: #ffffff;
<urn:iki:ui:palette:light> <urn:iki:ui:token:bg> "#ffffff" .
All palette pairs pass.
urn:iki:ui:palette:light: --fg on --bg is 1.00:1, below its 4.5:1 floor
```

## The contrast floor

The 19 foreground and ground pairs are data in `palette::PAIRS`. The test kit measures each
pair in every compiled palette. Text must reach 4.5:1, component borders and focus rings 3:1,
and decorative rules 1.3:1. That last floor is the library's own minimum, not a WCAG
requirement for decorative lines. High contrast holds every listed pair to 7:1. The check is
not a claim about colors or combinations outside that list.

The example first checks `contrast::failures(&PALETTES)` is empty. It then changes the light
palette's `fg` to the same white as `bg` and asks `Table::parse` to accept it. A host's
replacement goes through this same parser before the token stylesheet uses it. The parser
also requires exactly the known tokens and color values; a failed parse refuses the palette.

## Choose a theme

The shell places a labeled Theme select and Apply button in the header. With scripts off, the
form submits a GET with `theme=` and the server renders the selected theme. The choice is in
that URL; without a script, the browser does not remember it across unrelated URLs. With the
shell script, changing the select applies immediately. A valid URL choice wins and is saved
in the browser's local storage under `ikigai-ui:theme`; otherwise a saved choice replaces the
server's auto setting. Selecting auto removes the saved choice. If storage is unavailable,
the URL can still carry a choice.

Auto follows the system's light or dark color scheme. A system request for more contrast
selects high contrast; an explicit light, dark or high-contrast choice overrides those media
preferences. The three pictures show the same contact page under the visitor's grant, with
the Theme chooser in its header and the inbox withheld below the form.

<figure class="gonk-shot">
<img src="../images/contact-visitor-light.webp" loading="lazy" alt="The contact page in light theme: the Theme selector in the header, the Contact form with name and message fields, and the notice that recent messages are withheld.">
<figcaption>The contact page in light theme.</figcaption>
</figure>

<figure class="gonk-shot">
<img src="../images/contact-visitor-dark.webp" loading="lazy" alt="The contact page in dark theme: the Theme selector in the header, the Contact form with name and message fields, and the notice that recent messages are withheld.">
<figcaption>The contact page in dark theme.</figcaption>
</figure>

<figure class="gonk-shot">
<img src="../images/contact-visitor-high-contrast.webp" loading="lazy" alt="The contact page in high contrast theme: the Theme selector in the header, the Contact form with name and message fields, and the notice that recent messages are withheld.">
<figcaption>The contact page in high contrast theme. All three captures come from <code>scripts/capture-ui.sh</code>.</figcaption>
</figure>

## Replace a palette

A host can bind a replacement at the same palette name ahead of ikigai-ui's binding. The token
stylesheet reads each named palette through the kernel, parses and checks it, then generates
its own declarations from the colors. The HTML page loads that stylesheet. The native face
reads the palette as a parsed table of color values, rather than reading the stylesheet.
A replacement must supply all tokens and pass the floor; merely choosing a theme does not
change the palette's name or the screen's content.

This host puts a light palette with black text ahead of the desk's usual bindings. It reads
the replacement back as a table, checks that the token stylesheet contains the new value,
and checks that the page links that stylesheet. This is
`crates/ui-faces/examples/theme_override.rs`, also run by `mdbook test`:

```rust
# extern crate futures;
# extern crate ikigai_core;
# extern crate ikigai_ui;
# extern crate ikigai_vocab;
# extern crate ui_faces;
{{#include ../../../../crates/ui-faces/examples/theme_override.rs}}
```

This replacement supplies the plain-text face consumed by the stylesheet and native table
reader. A host that also wants to serve Turtle at the overridden name must provide that
representation itself.

A theme supplies color values, not arbitrary CSS or executable behavior. The parser rejects
extra declarations and stylesheet syntax, so an untrusted palette cannot break out of its
slot into a rule. The floor checks only the pairs the shared CSS declares; a host that draws
other pairs must check those too. Color alone cannot make a control accessible, and a passing
floor does not establish that a page is accessible.

Next, [Accessibility, done and not bolted on](accessibility.md) considers the rest of the
interface and the evidence for its checks.
