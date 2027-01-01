// The images of Building ikigai UIs' "One model, many faces" and "Security defaults" (ledger
// #4994), from a real browser over the pages the chapters' own crate writes (`crates/ui-faces`,
// example `site`): each page is the kernel's answer under a visitor's or a staff member's grant,
// the bytes a door would serve. `scripts/capture-ui.sh` runs this; see it for the arguments.
//
// Every page is checked for the words its chapter says it shows (and for the words it must not
// hold) before it is captured, so a release of ikigai-ui that words a face differently stops here,
// not in a picture that no longer matches its alt text. Then axe-core runs on it, in the theme it
// was captured in, with the WCAG 2.0, 2.1 and 2.2 A and AA rules the books' own browser run uses.
import { createServer } from "node:http";
import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { extname, join, normalize } from "node:path";
import { launch, Shots } from "./capture.mjs";

const args = process.argv.slice(2);
const named = (flag) => (args.includes(flag) ? args[args.indexOf(flag) + 1] : null);
const [site, out] = ["--site", "--out"].map((flag) => {
  const value = named(flag);
  if (!value) {
    console.error("usage: node capture-ui.mjs --site <dir> --out <dir> [--chrome <path>]");
    process.exit(2);
  }
  return value;
});

const WITHHELD = "Recent messages are withheld: reading them needs the inbox read grant.";
const MESSAGE = "Latest message from Ada: Is the desk open on Saturday?";
const SECRET = "correct-horse-battery-staple";
const THEMES = ["light", "dark"];
const TAGS = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

// The pages each chapter shows: the file, the image's name, what it must say and must not.
const SCENES = [
  { page: "contact-visitor", shot: "contact-visitor", says: [WITHHELD, "Leave a message."], never: ["Ada"] },
  { page: "contact-staff", shot: "contact-staff", says: [MESSAGE], never: [WITHHELD] },
  { page: "secret-staff", shot: "secret-staff", says: ["Webhook secret", "Save"], never: [SECRET] },
  { page: "hours-visitor", shot: "hours-visitor", says: ["When the desk is open", "Who is on the desk today is shown to staff.", "Closed on 25 December", "The desk is closed on public holidays."], never: ["Grace"] },
];

const TYPES = { ".html": "text/html; charset=utf-8", ".css": "text/css", ".js": "text/javascript", "": "text/javascript" };
const server = createServer(async (request, response) => {
  const path = normalize(decodeURIComponent(new URL(request.url, "http://x").pathname)).replace(/^\/+/, "");
  try {
    const body = await readFile(join(site, path));
    response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream" });
    response.end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((listening) => server.listen(0, "127.0.0.1", listening));
const base = `http://127.0.0.1:${server.address().port}`;

const axeSource = await readFile(createRequire(import.meta.url).resolve("axe-core/axe.min.js"), "utf8");
const browser = await launch(named("--chrome"));
let failed = false;
try {
  const context = await browser.newContext({ viewport: { width: 1280, height: 720 }, deviceScaleFactor: 1 });
  const page = await context.newPage();
  const shots = new Shots(context, out);
  for (const scene of SCENES) {
    for (const theme of THEMES) {
      await page.goto(`${base}/page/${scene.page}-${theme}.html`);
      await page.waitForLoadState("load");
      const html = await page.content();
      const text = (await page.locator("main").innerText()).replace(/\s+/g, " ");
      for (const words of scene.says) {
        if (!text.includes(words)) throw new Error(`${scene.page}-${theme}: expected "${words}" in: ${text}`);
      }
      for (const words of scene.never) {
        if (html.includes(words)) throw new Error(`${scene.page}-${theme}: "${words}" is in the page`);
      }
      await shots.take(page, `${scene.shot}-${theme}`);

      await page.addScriptTag({ content: axeSource });
      const result = await page.evaluate(
        (tags) => window.axe.run(document, { runOnly: { type: "tag", values: tags } }),
        TAGS,
      );
      const violations = result.violations.map((v) => `${v.id} (${v.nodes.length})`);
      console.log(
        `  axe ${result.testEngine.version} ${scene.page}-${theme}: ${result.passes.length} rules passed, ` +
          `${result.incomplete.length} need review, violations: ${violations.join(", ") || "none"}`,
      );
      for (const v of result.incomplete) console.log(`    needs review: ${v.id} (${v.nodes.length})`);
      if (violations.length) failed = true;
    }
  }
} finally {
  await browser.close();
  server.close();
}
if (failed) {
  console.error("capture-ui: axe found violations (above)");
  process.exit(1);
}
