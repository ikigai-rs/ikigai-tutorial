//! The door, for real: the binary on port 0, spoken to over TCP.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

struct Host {
    child: Child,
    addr: String,
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Start the binary on port 0 and read the address it bound from its banner (field guide 9h:
/// never pick a port by bind-and-release).
fn start(args: &[&str]) -> Host {
    let mut child = Command::new(env!("CARGO_BIN_EXE_inspector-htmx"))
        .args(["--http", "127.0.0.1:0"])
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the binary starts");
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let addr = line
        .trim()
        .strip_prefix("inspector: http://")
        .and_then(|a| a.strip_suffix('/'))
        .unwrap_or_else(|| panic!("a banner, not {line:?}"))
        .to_string();
    Host { child, addr }
}

fn send(host: &Host, raw: &str) -> String {
    let mut c = TcpStream::connect(&host.addr).unwrap();
    c.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    c.write_all(raw.as_bytes()).unwrap();
    let mut out = Vec::new();
    let _ = c.read_to_end(&mut out);
    String::from_utf8_lossy(&out).into_owned()
}

fn get(host: &Host, path: &str) -> String {
    send(
        host,
        &format!("GET {path} HTTP/1.1\r\nHost: {}\r\n\r\n", host.addr),
    )
}

fn post(host: &Host, path: &str, origin: &str, body: &str) -> String {
    send(
        host,
        &format!(
            "POST {path} HTTP/1.1\r\nHost: {}\r\nOrigin: {origin}\r\n\
             Content-Type: application/x-www-form-urlencoded\r\nContent-Length: {}\r\n\r\n{body}",
            host.addr,
            body.len()
        ),
    )
}

#[test]
fn every_page_and_fragment_answers_under_the_html_door_defaults() {
    let host = start(&[]);
    for path in [
        "/",
        "/inspect/cache",
        "/inspect/threads",
        "/inspect/topology",
        "/inspect/catalog",
        "/inspect/scheduler",
        "/inspect/note",
        "/inspect/fragment/cache",
        "/inspect/fragment/scheduler",
        "/ui/tokens.css",
        "/ui/shell.js",
        "/ui/htmx",
        "/inspect/live.js",
        "/inspect/inspector.css",
    ] {
        let answer = get(&host, path);
        assert!(answer.starts_with("HTTP/1.1 200"), "{path}: {answer}");
        assert!(
            answer.contains("\r\nX-Content-Type-Options: nosniff\r\n"),
            "{path}"
        );
        assert!(
            answer.contains("script-src 'self'; style-src 'self'"),
            "{path}: the page CSP"
        );
    }
    // Only the routes are public: the kernel's own names are not reachable by the mechanical rule.
    assert!(get(&host, "/kernel/cache").starts_with("HTTP/1.1 404"));
}

#[test]
fn a_detail_page_is_reached_by_the_link_the_cache_view_prints() {
    let host = start(&[]);
    get(&host, "/inspect/card");
    let cache = get(&host, "/inspect/fragment/cache");
    let at = cache
        .find(">urn:iki:tutorial:inspect:demo:card</a>")
        .expect("the card is listed");
    let href = &cache[cache[..at].rfind("href='").unwrap() + 6..];
    let href = &href[..href.find('\'').unwrap()];
    let page = get(&host, href);
    assert!(page.starts_with("HTTP/1.1 200"), "{href}: {page}");
    assert!(
        page.contains("<h1>Cache entry for <code>urn:iki:tutorial:inspect:demo:card</code></h1>"),
        "{page}"
    );
    let thread = get(
        &host,
        "/inspect/thread/urn%3Aiki%3Atutorial%3Ainspect%3Ademo%3Anote",
    );
    assert!(thread.starts_with("HTTP/1.1 200"), "{thread}");
    assert!(thread
        .contains("<title>Golden thread urn:iki:tutorial:inspect:demo:note · Inspector</title>"));
}

#[test]
fn a_write_from_another_origin_is_refused_and_one_from_this_origin_is_heard_on_the_push_stream() {
    let host = start(&[]);
    let origin = format!("http://{}", host.addr);
    get(&host, "/inspect/card");
    let refused = post(
        &host,
        "/inspect/note/write",
        "https://evil.example",
        "content=x",
    );
    assert!(refused.starts_with("HTTP/1.1 403"), "{refused}");

    // Listen, then write: the stream names the cut and the card it invalidated.
    let mut stream = TcpStream::connect(&host.addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(10)))
        .unwrap();
    write!(
        stream,
        "GET /_ikigai/push HTTP/1.1\r\nHost: {}\r\n\r\n",
        host.addr
    )
    .unwrap();
    let mut reader = BufReader::new(stream);
    let mut seen = String::new();
    while !seen.contains("event: ready") {
        reader.read_line(&mut seen).unwrap();
    }
    let ok = post(&host, "/inspect/note/write", &origin, "content=hello+there");
    assert!(
        ok.starts_with("HTTP/1.1 200") && ok.ends_with("written"),
        "{ok}"
    );
    while !seen.contains("event: cut") {
        assert!(
            reader.read_line(&mut seen).unwrap() > 0,
            "the stream ended: {seen}"
        );
    }
    reader.read_line(&mut seen).unwrap();
    reader.read_line(&mut seen).unwrap();
    assert!(
        seen.contains("urn:iki:tutorial:inspect:demo:card"),
        "{seen}"
    );
    let card = get(&host, "/inspect/card");
    assert!(card.contains("<p>hello there</p>"), "{card}");
}

#[test]
fn the_artifacts_can_come_from_a_directory() {
    let dir = std::env::temp_dir().join(format!("inspector-htmx-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("header.html"),
        "<nav aria-label=\"Inspector\">from the directory</nav>",
    )
    .unwrap();
    let host = start(&["--artifacts", dir.to_str().unwrap()]);
    let page = get(&host, "/inspect/scheduler");
    assert!(page.contains(">from the directory</nav>"), "{page}");
    assert!(
        page.contains("<h1>Scheduler</h1>"),
        "the rest stays compiled in: {page}"
    );
    drop(host);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_same_css_url_serves_an_override_then_caches_the_fallback() {
    let dir = std::env::temp_dir().join(format!("inspector-css-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let css = dir.join("inspector.css");
    let rule = "main h1 { text-decoration: underline; }";
    std::fs::write(&css, rule).unwrap();
    let host = start(&["--artifacts", dir.to_str().unwrap()]);
    let stylesheet = || {
        let answer = get(&host, "/inspect/inspector.css");
        assert!(answer.starts_with("HTTP/1.1 200"), "{answer}");
        assert!(answer.contains("\r\nContent-Type: text/css\r\n"));
        answer.split_once("\r\n\r\n").unwrap().1.to_string()
    };
    assert_eq!(stylesheet(), rule);
    let page = get(&host, "/inspect/note");
    assert!(page.contains(r#"<link rel="stylesheet" href="/inspect/inspector.css">"#));
    assert!(page.contains("<h1>A note to watch</h1>"));

    // The door serves even malformed CSS verbatim. Removing it selects the built-in copy.
    std::fs::write(&css, "main h1 { color }").unwrap();
    assert_eq!(stylesheet(), "main h1 { color }");
    std::fs::remove_file(&css).unwrap();
    let compiled = include_str!("../../inspector/artifacts/inspector.css");
    assert_eq!(stylesheet(), compiled);
    std::fs::write(&css, rule).unwrap();
    assert_eq!(stylesheet(), compiled);
    drop(host);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn an_override_changes_the_heading_but_the_door_still_sets_policy_and_routes() {
    let dir = std::env::temp_dir().join(format!("inspector-policy-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let note = include_str!("../../inspector/artifacts/note.html")
        .replace("<h1>A note to watch</h1>", "<h1>Team note</h1>");
    let script = "<script>document.title = 'Changed'</script>";
    std::fs::write(dir.join("note.html"), format!("{note}{script}")).unwrap();
    std::fs::write(dir.join("extra.html"), "extra").unwrap();
    let host = start(&["--artifacts", dir.to_str().unwrap()]);
    let page = get(&host, "/inspect/note");
    let (headers, body) = page.split_once("\r\n\r\n").unwrap();
    assert!(body.contains("<h1>Team note</h1>"));
    assert!(body.contains(script));
    fn policy(answer: &str) -> &str {
        answer
            .lines()
            .find(|line| line.starts_with("Content-Security-Policy: "))
            .unwrap()
    }
    let original = get(&start(&[]), "/inspect/note");
    assert_eq!(policy(headers), policy(&original));
    assert!(policy(headers).contains("script-src 'self';"));
    assert!(headers.contains("X-Content-Type-Options: nosniff"));
    assert!(get(&host, "/extra.html").starts_with("HTTP/1.1 404"));
    drop(host);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn malformed_xslt_fails_the_page_that_uses_it() {
    let dir = std::env::temp_dir().join(format!("inspector-xsl-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(dir.join("cache.xsl"), "<broken>").unwrap();
    let host = start(&["--artifacts", dir.to_str().unwrap()]);
    let answer = get(&host, "/");
    assert!(answer.starts_with("HTTP/1.1 500"), "{answer}");
    assert!(
        answer.contains("endpoint error: stylesheet parse error:"),
        "{answer}"
    );
    drop(host);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[cfg(unix)]
#[test]
fn unreadable_css_returns_a_read_error() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("inspector-read-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let css = dir.join("inspector.css");
    std::fs::write(&css, "main {}").unwrap();
    std::fs::set_permissions(&css, std::fs::Permissions::from_mode(0o000)).unwrap();
    // A privileged process can still read a mode-000 file.
    if std::fs::File::open(&css).is_err() {
        let host = start(&["--artifacts", dir.to_str().unwrap()]);
        // The page only links to the stylesheet. The separate CSS request fails.
        assert!(get(&host, "/inspect/note").starts_with("HTTP/1.1 200"));
        let answer = get(&host, "/inspect/inspector.css");
        assert!(answer.starts_with("HTTP/1.1 500"), "{answer}");
        assert!(
            answer.contains("endpoint error: read `urn:iki:tutorial:inspect:dir:inspector.css`"),
            "{answer}"
        );
        assert!(answer.contains("Permission denied"), "{answer}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn binding_a_directory_adds_only_its_read_grant() {
    let dir = std::env::temp_dir();
    let mut expected = inspector_htmx::viewer_scopes(None);
    expected.push(format!(
        "urn:cap:fs:read:{}",
        dir.canonicalize().unwrap().display()
    ));
    assert_eq!(inspector_htmx::viewer_scopes(Some(&dir)), expected);
}
