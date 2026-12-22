// Runnable cells: the book's own kernel, in the page — and nothing runs until you say so.
//
// A chapter writes
//
//     <div class="ikigai-run" data-cmd='source urn:iki:tutorial:title
//     source urn:iki:tutorial:title'>
//     <pre class="ikigai-run-expected">…what the listing produces…</pre>
//     </div>
//
// and this script turns it into an editable command, Run / Reset / Clear buttons, an
// output pane, and a history of runs. Run sends each line of the command to
// `crates/book-wasm` — `book_wasm::page_kernel()` (Part I's space and the tic-tac-toe
// game) under the CLI's engine, compiled to
// WebAssembly by pages.yml — and shows what came back with the engine's cache verdict,
// exactly as `ikigai --plain` prints it.
//
// Four things are deliberate about how it behaves.
//
// NOTHING RUNS ON LOAD except loading the kernel, and NOTHING IS ANSWERED IN ADVANCE: a
// cell shows its command and an empty result until the reader presses Run. The listing's
// own output sits behind a disclosure ("Expected output") for whoever wants to check, and
// it NEVER moves into the result pane — not on load, not on Run, not when the kernel is
// missing. "Cached the second time" is a thing the reader does, twice, and watches change;
// a page that had already shown the answer would have taken the payoff away (Brian, on the
// first version, which did — and again on 2026-09-27, when a drafts server that had lost
// its wasm arrived with every cell answered by the fallback this paragraph used to allow).
//
// WITHOUT THE KERNEL, A CELL IS UNAVAILABLE, NOT ANSWERED. When the wasm cannot load, the
// moment the load fails (on page load, not on a click): the result pane stays empty, Run
// is disabled and described by the caption, which says the kernel did not load and that
// the listing's output is under "Expected output" (still closed). The page's one kernel
// status line announces the failure; the cells' own regions stop being live first, so a
// screen reader hears it once rather than once per cell. `a11y/no-kernel.mjs` pins all of
// this in CI, which otherwise only ever sees the page WITH its kernel.
//
// THE COMMAND IS EDITABLE. It is a real textarea (one row per line, monospace): Enter
// runs it, Shift+Enter adds a line, Run runs it, Reset restores the chapter's original.
// Edits are free-form. A name the kernel does not bind answers the way the CLI answers —
// `error: no endpoint resolved for urn:…` — which is itself a lesson, not a failure of
// the page. The URN gate (`crates/book-urns`) checks the ORIGINAL `data-cmd` only;
// what the reader types is theirs.
//
// EVERY RUN IS KEPT. A short history under the cell — command, output, cache verdict,
// elapsed — newest last, so "run it again" has something to compare against. Clear
// empties it. It is a history, not a REPL.
//
// Two rules the markup relies on. `data-cmd` is delimited by SINGLE quotes, because a
// REPL line can carry double quotes (`in="a b"`). And the expected output is the
// listing's output — the tests in the crate are the source of truth for it — so if the
// wasm does not load, the disclosure still holds it and the caption points there; the
// page is never broken by the kernel being absent, only unable to run.
//
// ⚠ One CommonMark rule bites here: an HTML block that starts with `<div` ENDS at the
// first blank line, and everything after it is ordinary markdown again — so a blank line
// inside the expected `<pre>` closes the cell early and swallows the rest of the chapter
// into it. Write `&#32;` on a line that should read as blank.
//
// One kernel per page, shared by every cell: the cache and its threads live in it,
// and "cached the second time" is only demonstrable against state that persists. So
// the order cells are run in matters, and that is the lesson, not a bug.
//
// A cell may name a GAME: `<div class="ikigai-run" data-game='a' data-cmd='…'>`. Its lines
// then run in that game's resolution chain on the same kernel (`evalLineInChainAsync`; see
// `crates/book-wasm`). The game is markup, not something the reader types, because choosing
// a chain is the host's authority: the REPL grammar has no way to name one, and a line that
// could would let whoever writes it decide what every name in it means. The cell says which
// game it plays in, beside its label.
//
// A cell may name a SCENARIO instead (the spreadsheet's part VI): `data-scenario='alice'` runs
// its lines in alice's scenario, a corridor over the shared sheet (`evalLineInChainAsync`, chain
// `scenario:alice`), and `data-as-of='2026-09-22T18:00Z'` beside it puts her scenario INSIDE the
// sheet as of that instant (chain `scenario:alice@2026-09-22T18:00Z`). Markup, for the same
// reason a game is.
//
// Or a DECLARED game (tic-tac-toe's part VII): `data-declared='a'` runs its lines in game `a`
// built from `tic-tac-toe.arrangement` rather than from Rust (chain `declared:a`), one corridor
// holding the whole declared game ahead of the root's coded one.
//
// Or a LIVE HOST ("A space that changes while it runs"): `data-live='workshop'` runs its lines in
// a host of its own (chain `live:workshop`), a kernel beside the page's one whose dynamic space
// the cell rebuilds by writing its declaration. A stages viewer (`js/stages.js`) in that chain reads
// the host's picture and words after every such cell. Those are READS of the host (through its
// cache), so they must land before the next cell's lines, or a cut in them comes before the read
// and the cell's `trace` says `cached` where the chapter says `computed` (ledger #2191). So a script that
// starts work on a chain when a cell ran there hands it to `ikigai:cell-ran`'s `hold`, and the
// next run in that chain waits for it first.
//
// Or a PREFIX SPACE ("Short names in a space"): `data-prefixed='shop'` runs its lines on the page's
// kernel with that dynamic space carried as a corridor (chain `prefixed:shop`), so the short names
// its prefix table declares resolve in the cell and nowhere else on the page.
//
// Or a RESILIENCE HARNESS (The ikigai Architecture's "Spaces that wrap spaces"):
// `data-harness='overlays'` runs its lines in a harness of its own (chain `harness:overlays`), the
// throttle overlays around a stub the reader controls; `js/harness.js` asks after every such cell
// whether it made a new stage. Every cell that ran says so with an `ikigai:cell-ran` event on the
// document, whose detail names its chain, its game, the cell's element and the lines it ran.
//
// THE CHAPTER ASSUMES THE CELLS ABOVE RAN. A chapter's cells are steps, and its "Expected output"
// for each is what that cell answers when the cells above it on the page have run, once, in order,
// in this page load. A reader who starts at step 3 meets a host (or a game, a sheet) that never saw
// steps 1 and 2, and an answer like `error: no endpoint resolved for …` that read as a broken page
// though the chapter was right (Brian, 2026-10-22, ledger #2109). So every run is COMPARED with the
// cell's expected output and says, in words beside its cache verdict, "as the chapter shows" or
// "differs from the chapter": an expected refusal is then plainly expected, and a real difference
// stands out. A run that differs while cells above it have not run says so, and how many. A cell
// that runs in a chain (a game, a scenario, a declared game, a live host) also carries "Run all
// above", which runs, in page order, every cell above it that has not run yet, as the chapter has
// them; it does not run the cell itself, whose Run is still the reader's to press. The comparison
// ignores blank lines (a cell's markup cannot hold one) and trailing spaces, and reads `…` in the
// expected output as any text on that line (a hash, an id, a time), or zero or more lines
// when `…` is the whole line, just as the native transcript matcher does. Nothing is compared
// after the command was edited, nor on a page that runs on the browser's clock (a bare
// `data-clock`), whose answers are the reader's own time.
// `a11y/cells.mjs` (inside the browser axe run) runs every cell of every page in page order and
// requires "as the chapter shows" of each, so the expected outputs stay what a reader who reads in
// order gets.
//
// A cell may RENDER its view (`data-render='html'`; ledger #2823, the same cell kind in every
// book): its command composes a page or a fragment, and Run shows that HTML as a page, below the
// cell's status region, with the source it was rendered from one click away ("HTML source"). The
// view is put in a shadow root of its own, so the book's styles do not reach in and its markup does
// not reach out, styled by ikigai-ui's token stylesheet (the kernel's `viewStyles`, UI conventions
// D12) in the palette the book's theme reads as (light and rust light; coal, navy and ayu dark).
// The region is SANDBOXED by what is kept, which the vendored DOMPurify decides (HTML only: no
// script, SVG, MathML, frame, object, form, stylesheet, style attribute or event handler), with the
// region's rules on top: no htmx attribute, a link goes only to an absolute http(s) address (in a
// new tab), and an image only from a `data:image/` URL other than SVG. The cell's caption is still the one
// status region (D13): a view's own `role="status"`, `role="alert"` or `aria-live` is dropped, and
// so are its `<main>` (the chapter has one) and its skip link. A view that FAILS is not rendered:
// the refusal is the cell's text, as on any cell (D14), and the region is emptied. The comparison
// with the chapter is the text's, as everywhere. `a11y/cells.mjs` runs each such cell, requires the
// view rendered and axe-clean at 320 px, and requires a refused one to stay text.
//
// A page may keep a STORY CLOCK: `data-clock='2026-09-22T12:00Z'` (an instant, where a plain
// `data-clock` asks for the browser's clock) builds the page's kernel with a clock stopped
// there, and a cell carrying `data-at='…'` moves it before it runs. Every reader's page then
// runs at the instants the chapter shows, which a chapter about "as of last Tuesday" needs.
(function () {
    "use strict";

    // mdbook defines `path_to_root` in every page's head ("" on a page at the root); the wasm
    // lives beside the book's root, in `wasm/`. Resolved against the PAGE, because `import()`
    // resolves a relative path against this script's URL (`js/`), not the page's.
    var root = new URL((typeof path_to_root === "string" && path_to_root) || "./", document.baseURI).href;

    var stoppedMessage = "the page's kernel stopped after an earlier error; reload the page to run this";
    var kernelDead = false;
    var kernelReady = false;
    // Pending calls, including wasm-bindgen callbacks that trap without rejecting.
    var stopWaiters = new Set();
    function stopKernel(err) {
        if (kernelDead || !(err instanceof WebAssembly.RuntimeError)) {
            return;
        }
        kernelDead = true;
        cells.forEach(function (c) { c.stopped(); });
        stopWaiters.forEach(function (reject) { reject(new Error(stoppedMessage)); });
        stopWaiters.clear();
    }
    // wasm-bindgen can throw from a scheduled callback and leave its JS promise pending.
    // Keep that browser error visible in the console while waking the cells waiting on it.
    window.addEventListener("error", function (event) {
        if (kernelReady) {
            stopKernel(event.error);
        }
    });
    window.addEventListener("unhandledrejection", function (event) {
        if (kernelReady) {
            stopKernel(event.reason);
        }
    });
    function alive() {
        if (kernelDead) {
            throw new Error(stoppedMessage);
        }
    }
    function untilStopped(work) {
        return new Promise(function (resolve, reject) {
            if (kernelDead) {
                reject(new Error(stoppedMessage));
            } else {
                stopWaiters.add(reject);
            }
            Promise.resolve(work).then(function (value) {
                stopWaiters.delete(reject);
                resolve(value);
            }, function (err) {
                stopWaiters.delete(reject);
                reject(err);
            });
        });
    }
    // Share guarded exports with all page widgets, preserving synchronous exports' return types.
    function guarded(mod) {
        var exports = {};
        Object.keys(mod).forEach(function (name) {
            exports[name] = typeof mod[name] !== "function" ? mod[name] : function () {
                alive();
                try {
                    var answer = mod[name].apply(mod, arguments);
                    return answer && typeof answer.then === "function"
                        ? untilStopped(answer.catch(function (err) { stopKernel(err); throw err; }))
                        : answer;
                } catch (err) {
                    stopKernel(err);
                    throw err;
                }
            };
        });
        return exports;
    }

    var kernel = null;   // resolves to the wasm module's exports, or rejects once
    function load() {
        if (kernel) {
            return kernel;
        }
        kernel = import(root + "wasm/book_wasm.js").then(function (mod) {
            return mod.default({ module_or_path: root + "wasm/book_wasm_bg.wasm" })
                .then(function () {
                    // A page that carries `data-clock` anywhere gets a kernel with the
                    // browser's clock; every other page's kernel has none, and its traces
                    // say so with a `—`. This runs before anything can resolve, which is
                    // the only moment a kernel's clock can be chosen (`useClock` refuses
                    // later rather than quietly doing nothing).
                    var clocked = document.querySelector("[data-clock]");
                    if (clocked && clocked.getAttribute("data-clock")) {
                        mod.useStoryClock(clocked.getAttribute("data-clock"));
                    } else if (clocked) {
                        mod.useClock();
                    }
                    kernelReady = true;
                    return guarded(mod);
                });
        });
        return kernel;
    }
    // The ONE loader for the page, shared: `js/ttt.js` (the playable board) and `js/view.js`
    // (a polling view) resolve in the same wasm instance, so a click, a poll and a Run in a
    // cell are one kernel.
    window.ikigaiBookKernel = load;

    function el(tag, className, text) {
        var node = document.createElement(tag);
        if (className) {
            node.className = className;
        }
        if (text !== undefined) {
            node.textContent = text;
        }
        return node;
    }

    function now() {
        return (window.performance && performance.now) ? performance.now() : Date.now();
    }

    // What one evaluated line looks like — the text, then the engine's cache verdict in
    // brackets on its own line, the way `ikigai --plain` prints it. An error prints as
    // the CLI prints it: `error: …`.
    function render(reply) {
        var out = "";
        if (reply.kind === "error") {
            out += "error: " + reply.text + "\n";
        } else if (reply.text) {
            out += reply.text;
            if (!/\n$/.test(reply.text)) {
                out += "\n";
            }
        }
        if (reply.cache) {
            out += "[" + reply.cache + "]\n";
        }
        return out;
    }

    function linesOf(text) {
        return text.split("\n").map(function (l) { return l.trim(); })
            .filter(function (l) { return l.length > 0; });
    }

    // Same rule as book_transcripts::matches: ignore blank lines and trailing spaces;
    // a whole-line `…` matches zero or more lines, an inline `…` only text on its line.
    function sameLines(text) {
        return text.split("\n").map(function (l) { return l.replace(/\s+$/, ""); })
            .filter(function (l) { return l.length > 0; });
    }
    function asTheChapterShows(output, expected) {
        var want = sameLines(expected), got = sameLines(output);
        function matches(e, a) {
            if (e === want.length) return a === got.length;
            if (want[e].trim() === "…") {
                for (var skip = a; skip <= got.length; skip++) {
                    if (matches(e + 1, skip)) return true;
                }
                return false;
            }
            if (a === got.length) return false;
            var pattern = want[e].split("…").map(function (part) {
                return part.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
            }).join("[^\\n]*");
            return new RegExp("^" + pattern + "$").test(got[a]) && matches(e + 1, a + 1);
        }
        return matches(0, 0);
    }

    // One status line for the page, before the first cell: loading, ready, or absent.
    // One region rather than one per cell, so a screen reader hears it once (WCAG 2.2
    // SC 4.1.3 Status Messages).
    function announceKernel(firstCell) {
        var status = el("p", "ikigai-run-kernel", "Loading the in-page kernel…");
        status.setAttribute("role", "status");
        status.setAttribute("aria-live", "polite");
        firstCell.parentNode.insertBefore(status, firstCell);
        load().then(function () {
            status.textContent =
                "The in-page kernel is ready: every Run on this page resolves for real, and " +
                "the command beside it can be edited first.";
        }).catch(function (err) {
            status.textContent =
                "The in-page kernel did not load (" + (err && err.message ? err.message : err) +
                "), so Run is unavailable on this page. Each cell's listing output is under " +
                "“Expected output”.";
        });
    }

    var cellCount = 0;
    // Every cell on the page, in page order: what "Run all above" runs, and what a run that differs
    // from the chapter counts when it says how many cells above it have not run.
    var cells = [];
    // What the next run in a chain waits for, by chain: the work scripts held when a cell last ran
    // in it (`ikigai:cell-ran`'s `hold`; `js/stages.js`'s reads). Never rejects.
    var held = {};
    // A page on the browser's clock answers with the reader's own time: nothing to compare.
    var browserClock = false;

    function notRunAbove(index) {
        return cells.slice(0, index).filter(function (c) { return !c.ran; });
    }

    function plural(n, one, many) {
        return n + " " + (n === 1 ? one : many);
    }

    // ── rendered views (`data-render='html'`) ────────────────────────────────
    // ikigai-ui's token stylesheet, for a shadow root: asked of the kernel once per page.
    var stylesFor = null;
    function viewStyles() {
        if (!stylesFor) {
            stylesFor = load().then(function (mod) {
                if (typeof mod.viewStyles !== "function") {
                    throw new Error("this page's kernel has no viewStyles");
                }
                return mod.viewStyles();
            });
        }
        return stylesFor;
    }

    // What is kept of a view (see the comment at the top) is DOMPurify's to decide, not a list
    // of ours: the vendored copy (`src/vendor/purify-3.4.17.min.js`, byte for byte upstream's
    // `dist/purify.min.js`, sha256
    // cd37898f9782adf54820c413191b5691803f0f137c799d6edcfd38523b4c2c31, license Apache-2.0 beside
    // it; `a11y/vendor.test.mjs` holds the bytes to this digest and to PURIFY_INTEGRITY). It is
    // loaded only when a view is first rendered, and the browser refuses it if its bytes differ.
    // HTML only (no SVG or MathML: an animated `href` is never seen by an attribute filter), no
    // form or style; the hooks below add the region's own rules.
    var PURIFY = "vendor/purify-3.4.17.min.js";
    var PURIFY_INTEGRITY = "sha384-P0JNneQf81HOl9VwNXK76cQ9VMD6Nfsnepxb0cCOg8+UzEdzgPHAPV4wVQrvYQSx";
    var PURIFY_CONFIG = {
        USE_PROFILES: { html: true },
        FORBID_TAGS: ["form", "style"],
        // A form goes with what it holds, as a style does: its fields mean nothing without it.
        ADD_FORBID_CONTENTS: ["form"],
        FORBID_ATTR: ["style", "srcset", "ping", "action", "formaction"],
        RETURN_DOM_FRAGMENT: true
    };
    // The attributes that make the browser go somewhere or fetch something.
    var URL_ATTRS = ["href", "xlink:href", "src", "poster", "background", "srcset", "action",
        "formaction", "ping"];
    var purifier = null;
    function purify() {
        if (!purifier) {
            purifier = new Promise(function (resolve, reject) {
                var script = document.createElement("script");
                script.src = root + PURIFY;
                script.integrity = PURIFY_INTEGRITY;
                script.crossOrigin = "anonymous";
                script.onload = function () {
                    if (typeof window.DOMPurify !== "function" || !window.DOMPurify.isSupported) {
                        reject(new Error("the sanitizer did not load"));
                        return;
                    }
                    // An instance of our own, so no other script's hooks or settings reach it.
                    var p = window.DOMPurify(window);
                    p.addHook("afterSanitizeAttributes", regionRules);
                    resolve(p);
                };
                script.onerror = function () {
                    reject(new Error("the sanitizer did not load, or did not match its digest"));
                };
                document.head.appendChild(script);
            });
        }
        return purifier;
    }
    // The region's rules, on each element DOMPurify keeps. The caption is the one status region
    // (D13); a link goes only to an absolute http(s) address, in a new tab; an image comes only
    // from a `data:image/` URL other than SVG; htmx attributes do nothing here.
    function regionRules(n) {
        for (var i = n.attributes.length - 1; i >= 0; i--) {
            var name = n.attributes[i].name.toLowerCase();
            var value = n.attributes[i].value.trim();
            if (name === "aria-live" || /^(hx|data-hx)-/.test(name) ||
                (name === "role" && /^(status|alert|log|main)$/i.test(value))) {
                n.removeAttribute(n.attributes[i].name);
            } else if (URL_ATTRS.indexOf(name) !== -1) {
                var keep = name === "href" ? n.localName === "a" && /^https?:\/\//i.test(value)
                    : name === "src" && n.localName === "img" && /^data:image\//i.test(value) &&
                        !/^data:image\/svg\+xml/i.test(value);
                if (!keep) {
                    n.removeAttribute(n.attributes[i].name);
                }
            }
        }
        if (n.localName === "a" && n.hasAttribute("href")) {
            n.setAttribute("target", "_blank");
            n.setAttribute("rel", "noopener noreferrer");
        }
    }
    function sanitized(html) {
        return purify().then(function (p) {
            var fragment = p.sanitize(html, PURIFY_CONFIG);
            // A view's skip link points at its own <main>, which is not in the chapter's page.
            fragment.querySelectorAll("a.ui-skip").forEach(function (n) { n.remove(); });
            // The chapter's page has its <main>; a view's becomes a plain block.
            fragment.querySelectorAll("main").forEach(function (m) {
                var div = document.createElement("div");
                while (m.firstChild) {
                    div.appendChild(m.firstChild);
                }
                for (var i = 0; i < m.attributes.length; i++) {
                    div.setAttribute(m.attributes[i].name, m.attributes[i].value);
                }
                m.replaceWith(div);
            });
            var body = el("div", "ikigai-run-view-body");
            // Read inertly (DOMParser runs no script and loads nothing), for the view's language.
            var lang = new DOMParser().parseFromString(html, "text/html").documentElement.getAttribute("lang");
            if (lang) {
                body.setAttribute("lang", lang);
            }
            body.appendChild(fragment);
            return body;
        });
    }

    // The sanitizer as a cell's view goes through it, for `a11y/cells.mjs`'s hostile cases.
    window.ikigaiRunViewSanitized = sanitized;

    // The palette the book's theme reads as, on the shadow root's host, kept in step with the
    // theme menu.
    function themed(host) {
        function apply() {
            var dark = /(^|\s)(coal|navy|ayu)(\s|$)/.test(document.documentElement.className);
            host.setAttribute("data-theme", dark ? "dark" : "light");
        }
        apply();
        new MutationObserver(apply).observe(document.documentElement,
            { attributes: true, attributeFilter: ["class"] });
    }

    // A view wider than the column scrolls sideways, and then takes a tab stop and a name, so a
    // keyboard can scroll it too (SC 2.1.1); one that fits takes neither.
    function scrollable(host) {
        function check() {
            if (host.scrollWidth > host.clientWidth + 1) {
                host.tabIndex = 0;
                host.setAttribute("role", "region");
                host.setAttribute("aria-label", "The rendered view, scrolls sideways");
            } else {
                host.removeAttribute("tabindex");
                host.removeAttribute("role");
                host.removeAttribute("aria-label");
            }
        }
        check();
        if (!host.ikigaiWatched && typeof ResizeObserver === "function") {
            host.ikigaiWatched = true;
            new ResizeObserver(check).observe(host);
        }
    }

    function install(cell) {
        var original = cell.getAttribute("data-cmd") || "";
        var game = cell.getAttribute("data-game");
        var scenario = cell.getAttribute("data-scenario");
        var declared = cell.getAttribute("data-declared");
        var live = cell.getAttribute("data-live");
        var prefixed = cell.getAttribute("data-prefixed");
        var harness = cell.getAttribute("data-harness");
        var asOf = cell.getAttribute("data-as-of");
        var at = cell.getAttribute("data-at");
        var renders = cell.getAttribute("data-render") === "html";
        // The chain the cell runs in, spelled as the page's kernel reads it. (Not `chain`: the
        // runner's `reduce` below names its promise that, and would shadow it.)
        var chainSpec = game ||
            (declared ? "declared:" + declared : null) ||
            (live ? "live:" + live : null) ||
            (prefixed ? "prefixed:" + prefixed : null) ||
            (harness ? "harness:" + harness : null) ||
            (scenario ? "scenario:" + scenario + (asOf ? "@" + asOf : "") : null);
        var where = game ? ", in game " + game
            : declared ? ", in game " + declared + " built from the file"
            : live ? ", in the live host (dynamic space " + live + ")"
            : prefixed ? ", in the prefix space " + prefixed
            : harness ? ", in the resilience harness (" + harness + ")"
            : scenario ? ", in " + scenario + "'s scenario" +
                (asOf ? " over the sheet as of " + asOf : "")
            : "";
        if (at) {
            where += ", at " + at;
        }
        var expected = cell.querySelector(".ikigai-run-expected");
        var expectedText = expected ? expected.textContent : "";
        cellCount += 1;
        var id = "ikigai-run-" + cellCount;
        var self = { ran: false, execute: null };
        var index = cells.length;
        cells.push(self);

        cell.textContent = "";

        // ── the command, editable ────────────────────────────────────────────
        // A labeled textarea (SC 3.3.2 Labels or Instructions; SC 4.1.2), one row per
        // line, with the keys explained in a description the field points at.
        var form = el("form", "ikigai-run-head");
        var label = el("label", "ikigai-run-label", "Command" + where);
        label.htmlFor = id + "-cmd";
        var field = el("textarea", "ikigai-run-cmd");
        field.id = id + "-cmd";
        field.value = original;
        field.rows = Math.max(1, linesOf(original).length);
        // Size the box to its content so a wrapped line never hides the lines after it behind
        // a scrollbar (SC 1.4.10 Reflow, SC 1.4.4 Resize Text): on render, on input, and
        // whenever the box's width changes (window resize, zoom, a hidden panel opening).
        function fit() {
            field.style.height = "auto";
            if (field.clientHeight === 0 && field.scrollHeight === 0) {
                field.style.height = "";
                return;
            }
            field.style.height = (field.scrollHeight + field.offsetHeight - field.clientHeight) + "px";
        }
        var fitWidth = -1;
        if (typeof ResizeObserver === "function") {
            new ResizeObserver(function () {
                if (field.offsetWidth !== fitWidth) {
                    fitWidth = field.offsetWidth;
                    fit();
                }
            }).observe(field);
        } else {
            window.addEventListener("resize", fit);
        }
        field.addEventListener("input", fit);
        // A font that arrives changes where lines wrap but not the box's width, so the
        // observer above does not see it: refit whenever a font face finishes loading.
        // `ready` alone is not enough: it can resolve before the monospace face has started.
        if (document.fonts) {
            if (typeof document.fonts.addEventListener === "function") {
                document.fonts.addEventListener("loadingdone", fit);
            }
            if (document.fonts.ready) {
                document.fonts.ready.then(fit);
            }
        }
        field.spellcheck = false;
        field.setAttribute("autocapitalize", "off");
        field.setAttribute("autocomplete", "off");
        field.setAttribute("aria-describedby", id + "-help");
        var help = el("span", "ikigai-run-help",
            "Enter runs it; Shift+Enter adds a line; Reset restores the chapter's command.");
        help.id = id + "-help";

        var buttons = el("div", "ikigai-run-buttons");
        // The visible text IS each button's accessible name (SC 2.5.3 Label in Name).
        var run = el("button", "ikigai-run-button", "Run");
        run.type = "submit";
        var reset = el("button", "ikigai-run-secondary", "Reset");
        reset.type = "button";
        var clear = el("button", "ikigai-run-secondary", "Clear history");
        clear.type = "button";
        clear.hidden = true;
        // Only a cell in a chain, with a cell above it: those are the chapters whose steps build
        // on each other in a state of their own (a game, a scenario, a live host).
        var above = null;
        if (chainSpec && index > 0) {
            above = el("button", "ikigai-run-secondary", "Run all above");
            above.type = "button";
        }
        buttons.appendChild(run);
        if (above) {
            buttons.appendChild(above);
        }
        buttons.appendChild(reset);
        buttons.appendChild(clear);

        form.appendChild(label);
        form.appendChild(field);
        form.appendChild(help);
        form.appendChild(buttons);
        cell.appendChild(form);

        // Only the caption is live: announce completion and the answer's size, leaving
        // potentially long text or raw markup for the reader to visit at their own pace.
        var result = el("div", "ikigai-run-result");
        var caption = el("div", "ikigai-run-caption",
            "press Run to resolve it in this page");
        caption.setAttribute("role", "status");
        caption.setAttribute("aria-live", "polite");
        caption.setAttribute("aria-atomic", "true");
        var pane = el("pre", "ikigai-run-out", "");
        pane.tabIndex = 0;
        pane.setAttribute("role", "region");
        pane.setAttribute("aria-label", "Latest answer");
        result.appendChild(caption);
        result.appendChild(pane);
        cell.appendChild(result);

        caption.id = id + "-caption";

        // A rendered cell's view and its source, below the status region and outside it: the
        // caption says what happened, once. Built on the first view that renders.
        var view = null;
        var viewRoot = null;
        var viewCaption = null;
        var source = null;
        var sourceOut = null;
        function shown(html, n) {
            return Promise.all([viewStyles(), sanitized(html)]).then(function (both) {
                var css = both[0];
                if (!view) {
                    view = el("figure", "ikigai-run-view");
                    viewCaption = el("figcaption", "ikigai-run-view-caption");
                    var host = el("div", "ikigai-run-view-frame");
                    viewRoot = host.attachShadow({ mode: "open" });
                    view.appendChild(viewCaption);
                    view.appendChild(host);
                    source = el("details", "ikigai-run-source");
                    source.appendChild(el("summary", "ikigai-run-source-summary",
                        "HTML source (what the kernel answered)"));
                    sourceOut = el("pre", "ikigai-run-source-out", "");
                    source.appendChild(sourceOut);
                    cell.insertBefore(view, expectedWrap);
                    cell.insertBefore(source, expectedWrap);
                    themed(host);
                }
                viewCaption.textContent = "The view, rendered from run " + n + "'s HTML";
                viewRoot.textContent = "";
                var style = document.createElement("style");
                style.textContent = css;
                viewRoot.appendChild(style);
                viewRoot.appendChild(both[1]);
                sourceOut.textContent = html;
                view.hidden = false;
                source.hidden = false;
                scrollable(view.lastChild);
            });
        }
        function unshown() {
            if (view) {
                viewRoot.textContent = "";
                view.hidden = true;
                source.hidden = true;
                sourceOut.textContent = "";
            }
            pane.hidden = false;
        }

        // The listing's own output stays available — behind a disclosure, so the
        // answer is not on the page before the reader has asked the question. With or
        // without the kernel, this is the ONLY place it appears.
        var expectedWrap = el("details", "ikigai-run-expected-wrap");
        var expectedSummary = el("summary", "ikigai-run-expected-summary",
            "Expected output (what the listing produces)");
        expectedWrap.appendChild(expectedSummary);
        expectedWrap.appendChild(el("pre", "ikigai-run-expected", expectedText));
        cell.appendChild(expectedWrap);

        // No kernel: the cell cannot run, and says so — it does not answer. Called the
        // moment the load fails, so Run is disabled before anyone presses it. The
        // caption stops being live first: nothing can ever happen in it now, and the
        // page's one kernel status line (announceKernel) is what a screen reader should
        // hear, once, rather than this caption once per cell.
        var unavailable = false;
        function markUnavailable(err) {
            if (unavailable) {
                return;
            }
            unavailable = true;
            caption.removeAttribute("role");
            caption.removeAttribute("aria-live");
            caption.removeAttribute("aria-atomic");
            pane.textContent = "";
            caption.textContent =
                "the in-page kernel did not load (" + (err && err.message ? err.message : err) +
                "), so this cell cannot run; the listing's output is under “Expected output” below";
            run.disabled = true;
            // A disabled button with no reason reads as broken; the caption is the reason.
            run.setAttribute("aria-describedby", caption.id);
            if (above) {
                above.disabled = true;
                above.setAttribute("aria-describedby", caption.id);
            }
        }
        self.stopped = function () {
            unavailable = true;
            unshown();
            pane.textContent = "";
            caption.textContent = stoppedMessage;
            run.disabled = true;
            run.setAttribute("aria-describedby", caption.id);
            if (above) {
                above.disabled = true;
                above.setAttribute("aria-describedby", caption.id);
            }
        };
        load().catch(markUnavailable);

        // ── the history ──────────────────────────────────────────────────────
        var history = el("ol", "ikigai-run-history");
        history.hidden = true;
        history.setAttribute("aria-label", "Runs of this cell, oldest first");
        cell.appendChild(history);
        var runs = 0;

        function record(commandText, output, verdict, elapsed, mark) {
            runs += 1;
            var item = el("li", "ikigai-run-entry");
            var head = el("div", "ikigai-run-entry-head");
            head.appendChild(el("span", "ikigai-run-entry-n", "run " + runs));
            // One command per line, as it was typed: joining them with a symbol made a long run unreadable.
            head.appendChild(el("code", "ikigai-run-entry-cmd", commandText));
            head.appendChild(el("span", "ikigai-run-entry-meta",
                (verdict || "no cache verdict") + " · " + mark + " · " + elapsed.toFixed(1) + " ms"));
            item.appendChild(head);
            item.appendChild(el("pre", "ikigai-run-entry-out", output));
            history.appendChild(item);
            history.hidden = false;
            clear.hidden = false;
        }

        // What a run is beside the chapter: the mark in its history entry, and the caption's words.
        function compare(lines, output) {
            if (lines.join("\n") !== linesOf(original).join("\n")) {
                return { mark: "edited, not compared with the chapter", says: "" };
            }
            var behind = notRunAbove(index).length;
            var first = behind === 0 ? "" :
                ", which runs this cell after the cells above it, and " +
                plural(behind, "cell", "cells") + " above " + (behind === 1 ? "has" : "have") +
                " not run in this page yet: " +
                (above ? "press “Run all above”, then run this again"
                    : "run " + (behind === 1 ? "it" : "them") + " first, then run this again");
            if (browserClock) {
                return {
                    mark: "not compared: this page runs on your clock",
                    says: "; this page runs on your browser's clock, so its times are yours, not " +
                        "the chapter's" + first
                };
            }
            if (asTheChapterShows(output, expectedText)) {
                return { mark: "as the chapter shows", says: "; as the chapter shows (under “Expected output”)" };
            }
            var says = "; this differs from the chapter (under “Expected output”)";
            if (behind > 0) {
                says += first;
            } else if (runs > 0) {
                // (Called before this run is recorded: `runs` counts the runs before it.)
                says += ", which shows this cell's first run";
            }
            return { mark: "differs from the chapter", says: says };
        }

        // Runs the command; the promise settles when the run has, whatever it answered.
        function execute() {
            // Enter in the field reaches here without the (disabled) button.
            if (unavailable) {
                return Promise.resolve();
            }
            var lines = linesOf(field.value);
            if (lines.length === 0) {
                caption.textContent = "nothing to run — the command is empty; Reset restores the chapter's";
                return Promise.resolve();
            }
            run.disabled = true;
            caption.textContent = "running…";
            var started;
            var before = (chainSpec && held[chainSpec]) || Promise.resolve();
            return untilStopped(before.then(function () {
                alive();
                started = now();
                return load();
            }).then(function (mod) {
                if (at) {
                    mod.setStoryClock(at);
                }
                var acc = "";
                var verdicts = [];
                var last = null;
                var refused = false;
                // Sequential on purpose: a later line may depend on an earlier one's
                // side effect (a Sink, a cut), so they run in order, one at a time.
                return lines.reduce(function (chain, line) {
                    return chain.then(function () {
                        alive();
                        var reply = chainSpec ? mod.evalLineInChainAsync(chainSpec, line)
                            : mod.evalLineAsync(line);
                        return reply.then(function (json) {
                            var reply = JSON.parse(json);
                            acc += render(reply);
                            last = reply;
                            refused = refused || reply.kind === "error";
                            if (reply.cache) {
                                verdicts.push(reply.cache);
                            } else if (reply.kind === "error") {
                                verdicts.push("error");
                            }
                        });
                    });
                }, Promise.resolve()).then(function () {
                    var elapsed = now() - started;
                    alive();
                    pane.textContent = acc;
                    self.ran = true;
                    var against = compare(lines, acc);
                    record(lines.join("\n"), acc, verdicts.join(" · "), elapsed, against.mark);
                    var html = renders && !refused && last && last.kind === "output" && last.text;
                    var drawn = !renders ? Promise.resolve("") : !html
                        ? Promise.resolve(unshown()).then(function () {
                            return refused ? "; the view was refused, so nothing is rendered: the refusal is above"
                                : "; the view answered no HTML, so nothing is rendered";
                        })
                        : shown(last.text, runs).then(function () {
                            pane.hidden = true;
                            return "; the view is rendered below, its HTML under “HTML source”";
                        }, function (err) {
                            unshown();
                            return "; the view could not be rendered (" +
                                (err && err.message ? err.message : err) + "), so its HTML is shown as text";
                        });
                    return drawn.then(function (rendered) {
                        alive();
                        var lineCount = acc ? acc.replace(/\n$/, "").split("\n").length : 0;
                        caption.textContent = "run " + runs + " — answered, " +
                            plural(lineCount, "line", "lines") + " — from the kernel in this page" +
                            rendered + against.says + (runs > 1 ? "; compare it with the runs below" : "");
                        run.disabled = false;
                        // A cell may have changed a game a board on this page shows; the board
                        // is a copy the kernel cannot cut, so say that something ran (ttt.js).
                        // What a listener holds, the chain's next run waits for (`held`).
                        var holds = [];
                        document.dispatchEvent(new CustomEvent("ikigai:cell-ran", {
                            detail: {
                                game: game,
                                chain: chainSpec,
                                cell: cell,
                                lines: lines,
                                hold: function (work) {
                                    holds.push(Promise.resolve(work).catch(function () {}));
                                }
                            }
                        }));
                        if (chainSpec && holds.length > 0) {
                            held[chainSpec] = Promise.all([held[chainSpec]].concat(holds));
                        }
                    });
                });
            }, markUnavailable)).catch(function (err) {
                stopKernel(err);
                if (kernelDead) {
                    self.stopped();
                    return;
                }
                // The kernel loaded, and something in the page's own path failed while
                // running (a rejected evaluation, a reply that is not JSON). That is not
                // the kernel's answer and not the listing's either: say what happened and
                // leave the pane empty. (This used to be where the expected output was
                // copied in, labeled as a fallback, for a kernel that HAD loaded.)
                pane.textContent = "";
                caption.textContent =
                    "the page failed while running this (" + (err && err.message ? err.message : err) +
                    ") — no result; the listing's output is under “Expected output”";
                run.disabled = false;
            });
        }

        self.execute = execute;

        // "Run all above": every cell above this one that has not run in this page yet, one at a
        // time, in page order, each with its own command as it now stands, and its result in its
        // own pane. Then this cell says what was done; its own Run is still the reader's.
        if (above) {
            above.addEventListener("click", function () {
                var pending = notRunAbove(index);
                if (pending.length === 0) {
                    caption.textContent = "every cell above has already run in this page; press Run";
                    return;
                }
                above.disabled = true;
                caption.textContent = "running the " + plural(pending.length, "cell", "cells") +
                    " above that had not run…";
                pending.reduce(function (chain, c) {
                    return chain.then(function () { return c.execute(); });
                }, Promise.resolve()).then(function () {
                    if (unavailable) {
                        return;
                    }
                    above.disabled = false;
                    var left = notRunAbove(index).length;
                    caption.textContent = "ran the " + plural(pending.length, "cell", "cells") +
                        " above that had not run" +
                        (left > 0 ? " (" + left + " of them did not finish; see each one's result)" : "") +
                        (self.ran
                            ? "; this cell ran before them, and what it did is still in this page's " +
                              "kernel, so its next run may still differ from the chapter (reloading " +
                              "the page starts over)"
                            : "") +
                        "; now press Run";
                });
            });
        }

        form.addEventListener("submit", function (event) {
            event.preventDefault();
            execute();
        });
        field.addEventListener("keydown", function (event) {
            if (event.key === "Enter" && !event.shiftKey) {
                event.preventDefault();
                execute();
            }
        });
        // Reset puts the WHOLE cell back the way the chapter shipped it: the command,
        // the result pane, and the history — not just the text, which read as "nothing
        // happened" when the last run's output stayed on screen.
        reset.addEventListener("click", function () {
            field.value = original;
            field.rows = Math.max(1, linesOf(original).length);
            fit();
            history.textContent = "";
            history.hidden = true;
            clear.hidden = true;
            runs = 0;
            pane.textContent = "";
            unshown();
            if (!unavailable) {
                caption.textContent = "reset — the chapter's command is back; press Run to resolve it in this page";
            }
            field.focus();
        });
        clear.addEventListener("click", function () {
            history.textContent = "";
            history.hidden = true;
            clear.hidden = true;
            runs = 0;
            pane.textContent = "";
            unshown();
            if (!unavailable) {
                caption.textContent = "history cleared — press Run to resolve it in this page";
            }
        });
    }

    function installAll() {
        var found = document.querySelectorAll("div.ikigai-run[data-cmd]");
        if (found.length === 0) {
            return;
        }
        var clocked = document.querySelector("[data-clock]");
        browserClock = !!clocked && !clocked.getAttribute("data-clock");
        for (var i = 0; i < found.length; i++) {
            install(found[i]);
        }
        announceKernel(found[0]);
    }

    if (document.readyState === "loading") {
        document.addEventListener("DOMContentLoaded", installAll);
    } else {
        installAll();
    }
})();
