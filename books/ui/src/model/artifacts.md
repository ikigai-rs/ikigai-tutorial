# Artifacts: from a directory or compiled in

You can change the heading on the [note page](composed.md) twice without rebuilding the
inspector. Change its style in a CSS file, then change its words in a template. Both files
are **artifacts**, resources the inspector reads by name, just like its XSLT stylesheets
and its script, `live.js`.

## One name, two deliveries

The browser asks for `/inspect/inspector.css` either way. The door maps that URL to
`urn:iki:tutorial:inspect:inspector.css`. To answer that name, the inspector first asks
for `urn:iki:tutorial:inspect:dir:inspector.css`. If that file exists in the directory the
host bound, the file wins. If the file is absent, or the host bound no directory, the inspector
answers with the bytes it compiled in from `crates/inspector/artifacts/inspector.css`.

The choice is **per file**. The inspector's `ARTIFACTS` list pairs each resource name
with its filename. For example, `urn:iki:tutorial:inspect:template:note` looks for
`note.html`.

## Underline the heading

Start with just one file in a new directory. Run these commands from the repository root.

1. Run `mkdir overrides`. Save
   `main h1 { text-decoration: underline; }` as `overrides/inspector.css`.
2. Start the host with `cargo run -p inspector-htmx -- --artifacts overrides`. Once you've built the
   host, you can run `target/debug/inspector-htmx --artifacts overrides` directly.
3. Open `http://127.0.0.1:8071/inspect/note`. The heading **A note to watch** is
   underlined. The template, the script and every other inspector artifact still
   come from the binary.
4. Remove `overrides/inspector.css` and reload. Open `/inspect/inspector.css` on the
   same host to see the compiled stylesheet in place of your one rule.

## Rename the heading

The template supplies the heading itself. Stop the host, copy
`crates/inspector/artifacts/note.html` to `overrides/note.html` and replace
`<h1>A note to watch</h1>` with `<h1>Team note</h1>`. Start the host again with
the same directory and reload the note page. The heading now reads **Team note**.
Keep the host running, edit those words again and reload. The new words appear
without a restart.

## When a file fails

Only a missing file selects the compiled copy in a bound directory. Try each of
these cases on a fresh start so a cached answer cannot hide the change.

- **Unreadable file.** On Unix, if the host lacks permission to read an existing
  `inspector.css`, a request for `/inspect/inspector.css` gets HTTP 500. The error
  names `urn:iki:tutorial:inspect:dir:inspector.css` and says `Permission denied`.
- **Broken CSS.** Put `main h1 { color }` in `inspector.css`. The CSS URL returns
  HTTP 200 and that exact text as `text/css`. The host serves the bytes. The browser
  ignores the invalid declaration.
- **Broken XSLT.** Put just `<broken>` in `cache.xsl`. Open `/` to read the cache
  page. The inspector has to parse the stylesheet to build the page, so the page
  returns HTTP 500 with `stylesheet parse error`.

## Routes, headers and grants

The door sets the routes and response headers, including the Content-Security-Policy.
Adding `extra.html` gives you no route at `/extra.html` (HTTP 404). Append
`<script>document.title = 'Changed'</script>` to your `note.html` and reload the
note page. You can find the script in the page source, but the tab title stays
the same. The policy's `script-src 'self'` blocks inline scripts. Choose a directory
you trust, since it can also replace the same-origin script `live.js`.

The host gives the viewer `urn:cap:fs:read:DIR`, with the directory's canonical path
in place of `DIR`. Without that grant the kernel denies the read. An artifact cannot
give the viewer more authority, and the host gives the viewer no write grant for
the directory.

## Cached answers and fresh reads

An existing override costs a file read each time the host needs that artifact.
The host leaves file reads uncacheable, so the kernel also recomputes the note
page when it uses your `note.html`. The browser fetches CSS separately. Reading
the page itself never requires reading the bytes of `inspector.css`.

A **missing** file can leave a cached answer. With no `note.html`, the kernel can
cache both the compiled template and the page. A writer with a separate file write grant
can create `urn:iki:tutorial:inspect:dir:note.html` through the kernel. That write
cuts the file's thread, even though the earlier read found nothing. The next page
read uses the new template.

## In Rust

The same request gets both answers. Here `dir` is a fresh directory, and the kernel
and viewer use the same directory binding and grants as `inspector-htmx`.

```rust
# extern crate futures;
# extern crate ikigai_core;
# extern crate inspector;
# extern crate inspector_htmx;
# let dir = std::env::temp_dir().join(format!("book-css-{}", std::process::id()));
# std::fs::create_dir(&dir).unwrap();
use futures::executor::block_on;
use ikigai_core::{Capability, Iri, Request, Verb};

let kernel = inspector_htmx::kernel(Some(&dir));
let scopes = inspector_htmx::viewer_scopes(Some(&dir));
let viewer = Capability::root().attenuate(scopes.iter().map(String::as_str));
let name = "urn:iki:tutorial:inspect:inspector.css";
let request = Request::new(Verb::Source, Iri::parse(name).unwrap());
let read = || block_on(kernel.issue(request.clone(), &viewer)).unwrap().bytes;

let file = dir.join("inspector.css");
let rule = b"main h1 { text-decoration: underline; }";
std::fs::write(&file, rule).unwrap();
assert_eq!(read(), rule);
assert!(!kernel.is_cached(&request, &viewer));

std::fs::remove_file(&file).unwrap();
assert_eq!(read(), inspector::artifact(name).unwrap().bytes);
assert!(kernel.is_cached(&request, &viewer));
# std::fs::remove_dir(&dir).unwrap();
```

## Which delivery to use

| Delivery | Use it when |
|---|---|
| Compiled in | You want to ship the inspector as one binary. |
| A few overrides | You want to change one view or try a style and keep the other defaults. |
| A whole directory | You want to edit the full set together. Start with a copy of `crates/inspector/artifacts`. |

## Edits outside the kernel

The host has no watcher for edits outside the kernel. If you add `note.html` in an
editor after reading the compiled template, a reload can still show the old heading.
Restart the host to pick up the new file. That is why you restarted before changing
the words and could then edit them in place.
