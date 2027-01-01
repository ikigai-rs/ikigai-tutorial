# Building ikigai UIs: screenshots

The images in this folder are captures of real pages, never mockups. Each is the contact desk's
page (`crates/ui-faces`) as the kernel answers it under one grant, captured in Google Chrome at
1280 by 720 CSS pixels, in the light and the dark theme, and stored as WebP.

| Image | Page | Shown in |
|---|---|---|
| `contact-visitor-{light,dark}.webp` | the contact screen under the visitor's grant: the inbox reference withheld | One model, many faces; Security defaults |
| `contact-staff-{light,dark}.webp` | the contact screen under the staff grant: the inbox reference read | Security defaults |
| `secret-staff-{light,dark}.webp` | the webhook secret's write-only field after a secret was saved | Security defaults |
| `hours-visitor-{light,dark}.webp` | the opening-hours screen under the visitor's grant: the desk's own element expanded, the rota withheld | Components across targets |

## Regenerating them

From the repository root, with Node 22 or newer:

```sh
./scripts/capture-ui.sh                          # the machine's Google Chrome
./scripts/capture-ui.sh --chrome /path/to/chrome # another Chrome or Chromium
./scripts/capture-ui.sh --out /tmp/shots         # somewhere else, to compare
```

The script writes the pages with `cargo run -p ui-faces --example site`, serves them on a
loopback port, and runs `a11y/capture-ui.mjs`. That checks each page for the words its chapter
says it shows, and for the words it must never hold (the sender for a visitor, the saved
secret), before it captures the page. Then it runs axe-core's WCAG 2.0, 2.1 and 2.2 A and AA
rules on the page in the theme it was captured in, and exits non-zero on any violation.

Commit what it writes. The alt text in the chapters is written by hand: when a page changes,
read the new image and update the alt text and the text beside it.
