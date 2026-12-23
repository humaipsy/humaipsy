# HumaiPsy — vn-ui interface mockup

A self-contained, clickable mockup of the HumaiPsy desktop interface after the
[vn-core](https://github.com/vecnode/vn-core) port. It is the design reference
for the three pictures at the top of the repository README and the place to try
a layout change before translating it into egui. The running software is still
`humaipsy/src/ui`; this folder is not compiled into the app.

Open [`index.html`](index.html) in a browser. No server, build step or network
access is required.

- The **left rail** carries the three pages: Overview, Design and Settings
  (`Ctrl/Cmd+1..3` in the real app). The `<<` button next to Lock hides the
  rail (then reads `>>`) and the top bar stays put.
- The **top bar** shows the HumaiPsy logo. There is no theme chip: the theme is
  chosen on Settings — **Light**, **Dark** or **System** (follow the OS).
- Query parameters pin a view for a screenshot:
  `?page=overview|design|settings&theme=dark|light&capture=1`, plus
  `?rail=hidden` for the collapsed-rail state.
- Every control the app had before the interface change is present: the timer,
  participant and room controls, chat mode, transcript, experiment transport
  controls, composer and Copy on Overview; the summary, design fields, agent
  prompts and counterbalancing on Design; and the Ollama, recording, dashboard
  and theme sections on Settings.

The visual values mirror [`vn-ui`](https://github.com/vecnode/vn-core) 0.5.9:
`Theme::new(Brand { accent: Accent::AZURE, geometry: Geometry::SPACIOUS, .. })`,
the Inter and JetBrains Mono typefaces, the 264 px rail, the 58 px top bar, and
the same widget fills the egui pages receive from the shared theme.

## Refreshing the README pictures

From the repository root:

```sh
node scripts/readme-images.mjs                # dark captures → assets/img1..3.png
node scripts/readme-images.mjs --theme light  # light palette instead
```

The script finds Chrome or Edge in its standard location (set `CHROME_PATH` to
point at another Chromium-family browser), opens each page headlessly at
1600×1000, checks the PNG dimensions and overwrites the three README files. It
uses only Node built-ins, so there is no package install to keep current.

## Files

- [`index.html`](index.html) — the mockup: layout, vn-ui palette, egui-like
  widget styling and the small tab/theme script.
- [`assets/humaipsy-logo.png`](assets/humaipsy-logo.png) — the HumaiPsy
  application logo used in the top bar (copied from `assets/logo/`).
- [`fonts/`](fonts/) — Inter (regular and semibold) and JetBrains Mono, from
  vn-core's embedded fonts, with their SIL OFL 1.1 licence texts.
