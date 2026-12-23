<h1 align="center">HumaiPsy</h1>

<p align="center">
  <a href="https://www.rust-lang.org"><img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=flat&logo=rust&logoColor=white"></a>
  <a href="https://osf.io/85vgm/overview"><img alt="OSF" src="https://img.shields.io/badge/OSF-osf.io%2F85vgm-blue"></a>
  <a href="LICENSE"><img alt="License: AGPL v3" src="https://img.shields.io/badge/License-AGPLv3-blue.svg"></a>
  <a href="https://github.com/humaipsy/humaipsy/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/humaipsy/humaipsy/actions/workflows/ci.yml/badge.svg"></a>
  <img alt="Platform: Windows, macOS, Linux" src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-blue">
  <a href="https://humaipsy.github.io/humaipsy/"><img alt="Website" src="https://img.shields.io/badge/Website-humaipsy.github.io%2Fhumaipsy-blue"></a>
</p>

🤖 HumaiPsy 🤖 application for running Scientific Human-AI-agent Interaction experimentation for Experimental Psychology, Cognitive Sciences and HCI research. 

<p align="center">
  <table width="80%">
    <tr>
      <td colspan="2"><img src="./assets/img1.png" alt="HumaiPsy Overview: the vn-core left rail, a running experiment timer, room list and chat transcript" width="100%"></td>
    </tr>
    <tr>
      <td width="50%"><img src="./assets/img2.png" alt="HumaiPsy Design: experiment fields, the three-column design panel and the agent prompts" width="100%"></td>
      <td width="50%"><img src="./assets/img3.png" alt="HumaiPsy Settings: Ollama host, model and connection tests, experiment recording, the web dashboard and appearance" width="100%"></td>
    </tr>
  </table>
</p>

Features:

- Cross-platform desktop application (Windows, Linux, macOS) for Human - Social AI Interaction research
- Runs a multi-condition trials-based (e.g., Cooperative versus Argumentative) Human -AI chat experiments, with local or remote [Ollama](https://ollama.com) model, enabling researcher-configurable number of trials per condition
- Local and offline-first: no telemetry, no required network dependency beyond the Ollama host you point it at. An optional local read-only web dashboard (loopback-only by default) can be viewed in a browser while the app is running
- Every trial is recorded to CSV, a mirrored JSONL audit-trail ledger, and a local SQLite chat log

For how the app is put together (process model, module layout, storage formats, known limitations, and what's planned next) see [ARCHITECTURE.md](ARCHITECTURE.md). For contributor rules (build/run/test commands, cross-platform gotchas, release process) see [AGENTS.md](AGENTS.md). For what's actually protected (and what isn't) if you're handling real participant data, see [SECURITY.md](SECURITY.md).


## Components

- [humaipsy](./humaipsy/)
- [humaipsy-web](./crates/humaipsy-web/)
- [humaipsy-core](./crates/humaipsy-core/)

The desktop interface uses [vn-core](https://github.com/vecnode/vn-core) v0.5.9's
`vn-ui` design kit for the palette, fonts, icons and widgets. The top bar and
collapsible left rail are drawn by HumaiPsy in `humaipsy/src/ui/shell.rs`.


## Dependencies

- Git (>= 2.30)
- Rust toolchain (stable with Edition 2024 support; rustc >= 1.95)
- Cargo (bundled with Rust toolchain)
- **Linux**: build-essential (or equivalent), pkg-config, and the X11/Wayland/audio
  dev headers eframe's windowing backend links against: `libxkbcommon-dev`,
  `libwayland-dev`, `wayland-protocols`, `libx11-dev`, `libxrandr-dev`, `libxi-dev`,
  `libxcursor-dev`, `libasound2-dev`, `libegl1-mesa-dev`, `libgl1-mesa-dev` (Debian/Ubuntu
  package names — see `.github/workflows/ci.yml` for the exact `apt-get install` list)
- **Windows**: Microsoft C++ Build Tools (the MSVC linker `link.exe`), via the
  [Visual Studio Build Tools installer](https://visualstudio.microsoft.com/visual-cpp-build-tools/) —
  required by the default `x86_64-pc-windows-msvc` Rust target
- **macOS**: Xcode Command Line Tools (`xcode-select --install`) for the system linker/toolchain


## Development


```sh
cd humaipsy

cargo run --release                                     # run the app
cargo build --release                                   # binary → target/release/humaipsy
cargo test --workspace                                  # tests, all three crates
cargo clippy --workspace --all-targets -- -D warnings   # the CI gate
```

The three screenshots above are rendered from the self-contained HTML mockup in
[`mockups/humaipsy/`](mockups/humaipsy/). After an interface change, regenerate
all three with `node scripts/readme-images.mjs` (needs Node 18+ and Chrome/Edge;
the default is the light palette; pass `--theme dark` for dark).


## Citation

<details>
<summary>Latex</summary>
<br>

```latex
@inproceedings{sutskova2026humai,
  author       = {Sutskova, Olga and Arandas, Lu{\'i}s},
  title        = {Developing a {GDPR} Compliant Locally Deployable Experimentation Toolkit for Human to {AI}-Agent Interaction Testing},
  booktitle    = {Cyberpsychology Section Annual Conference},
  organization = {The British Psychological Association (BPS)},
  address      = {York St John University},
  year         = {2026}
}
```

</details>


## License

Copyright (C) 2026 Luís Arandas and Olga Sutskova

Licensed under the GNU Affero General Public License v3.0 (AGPL-3.0) — see [LICENSE](LICENSE) for the full text. 
