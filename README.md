<div align="center">

<img src="docs/images/banner.svg" alt="CfxLens – the FiveM &amp; RedM server browser that shows you what's behind a server" width="100%">

<br>

Browse every public server with the filters you know from FiveM – plus a deep Cfx.re analysis:
IP & port, owner, server software, detected stack and more. Copy everything with one click.

[![Platform](https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square&logo=windows)](#-download)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-DEA584?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)
[![Languages](https://img.shields.io/badge/languages-7-F26522?style=flat-square)](#-languages)
[![Telemetry](https://img.shields.io/badge/telemetry-none-4CC978?style=flat-square)](#-privacy--security)

[Features](#-features) · [Anatomy](#-anatomy-of-an-analysis) · [Download](#-download) · [Search syntax](#-search-syntax) · [Privacy](#-privacy--security) · [Build](#-building-from-source) · [FAQ](#-faq) · 🇩🇪 [Deutsch](README.de.md)

<br>

<img src="docs/images/hero.svg" alt="CfxLens main window" width="100%">

<sub>Screenshots show demo data</sub>

</div>

---

## ✨ Features

<img src="docs/images/features.svg" alt="Server browser, deep analysis, one-click copy, flags and logos, 7 languages, private by design" width="100%">

<details>
<summary><b>Full feature list</b></summary>
<br>

<table>
<tr>
<td width="50%" valign="top">

### 🧭 Server browser
- The complete public server list (official Cfx.re stream)
- **Server logos** and **country flags** in every row, server banner in the detail view
- Filters: game, country, language, tags (with/without), game build, empty/full, OneSync, pure mode, ScriptHook, min. players & slots
- Powerful search syntax with regex support
- Sort by players, boost, name, slots or resources
- Copy the filtered list as CSV

</td>
<td width="50%" valign="top">

### 🔬 Server analysis
- **IP:port** and connection type (direct IP or Cfx proxy)
- **Owner**: name, ID, forum profile, public forum stats
- **Software**: FXServer build rated against official artifact versions, txAdmin version
- **Stack detection**: framework, inventory, voice, database, phone, anticheat
- All public variables, resources and the player list
- Optional direct query (`info.json`, `dynamic.json`, `players.json`) and reverse DNS

</td>
</tr>
<tr>
<td valign="top">

### 📋 Copy everything
- **Copy all** – a complete, readable text report
- Copy button next to every single value
- Raw JSON, join link, resource and player lists
- Flag emoji in exports (rendered by Discord & co.)

</td>
<td valign="top">

### 🪶 Lightweight & private
- One portable `.exe`, no installer, no account
- Talks to official Cfx.re services only
- Nothing is stored – no logs, no settings, no cache
- Native, GPU-accelerated UI (Rust + egui)

</td>
</tr>
</table>

</details>

## 🔬 Anatomy of an analysis

Select any server and CfxLens assembles everything that is publicly known about it:

<img src="docs/images/anatomy.svg" alt="Annotated detail panel: status chips, player load, copy all, tabs, IP and port, owner" width="100%">

<details>
<summary><b>📸 More screenshots</b></summary>
<br>

| Country filter with flags | Variables tab |
| --- | --- |
| <img src="docs/screenshots/country-filter.png" alt="Country filter"> | <img src="docs/screenshots/variables.png" alt="Variables tab"> |

</details>

## 📥 Download

1. Grab **`CfxLens.exe`** from the [latest release](../../releases/latest).
2. Double-click it – done. No installation required.

> [!NOTE]
> The executable is not code-signed, so Windows SmartScreen may warn on first launch
> (**More info → Run anyway**). Verify the file against the published checksum:
> ```powershell
> Get-FileHash .\CfxLens.exe -Algorithm SHA256
> ```

## 🔎 Search syntax

| Query | Meaning |
| --- | --- |
| `rp esx` | all words must match |
| `"los santos"` | exact phrase |
| `-whitelist` | exclude a word |
| `~^(la\|ls)` | regular expression |
| `res:qb-core` | uses a resource |
| `tag:drift` | has a tag |
| `land:de` / `country:de` | server country |
| `lang:de` | server language |
| `ip:51.75` | IP / endpoint contains |

Terms can be combined, e.g. `land:de res:ox_inventory -whitelist`.

## ⌨️ Shortcuts

| Key | Action |
| --- | --- |
| <kbd>Ctrl</kbd> + <kbd>F</kbd> | Focus search |
| <kbd>F5</kbd> | Reload server list |
| <kbd>Esc</kbd> | Clear selection |

## 🌍 Languages

<img src="docs/images/languages.svg" alt="English, Deutsch, Español, Français, Русский, Português, Polski" width="100%">

Want to add yours? See [CONTRIBUTING.md](CONTRIBUTING.md#adding-a-language).

## 🔒 Privacy & security

<img src="docs/images/how-it-works.svg" alt="Data flow: CfxLens talks to frontend.cfx-services.net, changelogs-live.fivem.net and forum.cfx.re over HTTPS; game servers only on opt-in; local network always blocked" width="100%">

<details>
<summary><b>Host list</b></summary>
<br>

| Host | Purpose | When |
| --- | --- | --- |
| `frontend.cfx-services.net` | server list, server details, logos | always |
| `changelogs-live.fivem.net` | official artifact versions | when a server is opened |
| `forum.cfx.re` | owner's public forum profile | when a server is opened |
| the game server itself | `info.json` / `dynamic.json` / `players.json` | **only if you enable "Direct query"** |

</details>

- **Opt-in direct queries.** Enabling them reveals your IP to the server owner. Private and local
  addresses are always blocked, so a malicious listing cannot make CfxLens probe your own network.
- **No persistence.** No logs, settings or caches are written to disk.
- **No player data.** Player identifiers (license, Steam, Discord …) are never read, shown or exported.
- **Hardened parsing.** HTTPS-only allowlist, validated redirects, size and time limits, sanitized text,
  CSV formula-injection protection, `unsafe` code forbidden.

Details: [SECURITY.md](SECURITY.md)

## 🛠️ Building from source

Requires [Rust](https://rustup.rs) **1.95+**.

```bash
# Windows
cargo build --release              # -> target/release/cfxlens.exe

# Cross-compile from Linux
rustup target add x86_64-pc-windows-gnu
sudo apt install mingw-w64
./scripts/build-windows.sh         # -> dist/CfxLens.exe + SHA256

# Offline UI with synthetic data
cargo run --features demo

# Checks
cargo test && cargo clippy --all-targets -- -D warnings
```

<details>
<summary><b>🗂️ Project structure</b></summary>

```
cfxlens/
├── assets/              logo, icon, flag atlas, third-party licenses
├── docs/                README screenshots and graphics
├── scripts/             build and asset generators
├── src/
│   ├── main.rs          entry point, window setup
│   ├── sanitize.rs      cleaning of untrusted text
│   ├── app/             state, background jobs, logo cache, views
│   ├── cfx/             Cfx.re API, protobuf, filters, analysis, report
│   ├── i18n/            languages and localized country/language names
│   └── ui/              theme, widgets, flags
└── build.rs             embeds icon and version info into the .exe
```

</details>

## ❓ FAQ

<details>
<summary><b>Why is the IP of some servers not shown?</b></summary>
<br>
Servers behind the Cfx.re proxy (<code>*.users.cfx.re</code>) hide their real address. CfxLens shows what is
publicly listed and marks the connection type – it does not try to uncover hidden addresses.
</details>

<details>
<summary><b>Why are there no player identifiers?</b></summary>
<br>
They are personal data of players. CfxLens is about servers, so player identifiers are deliberately never read.
</details>

<details>
<summary><b>A logo or the player list is missing.</b></summary>
<br>
Not every server sets a logo, and Cfx.re anonymises player lists (every entry shows as "Player"). Enable
<b>Direct query</b> to read both from the server itself (this reveals your IP to its owner). Some servers protect
their player list with <code>sv_playersToken</code> – then it cannot be shown. If logos are missing everywhere,
use <b>⚙ → Copy diagnostics</b> and attach the result to an issue.
</details>

<details>
<summary><b>The server list does not load.</b></summary>
<br>
The Cfx.re endpoints are not officially documented and may change. Check your connection, try
<kbd>F5</kbd>, and open an issue if it persists. You can still analyze a server by entering its join code.
</details>

## 🤝 Contributing

Issues and pull requests are welcome – please read [CONTRIBUTING.md](CONTRIBUTING.md) first.

## 📜 License & credits

CfxLens is released under the [MIT License](LICENSE).

- Flag images: [lipis/flag-icons](https://github.com/lipis/flag-icons) (MIT) – [license](assets/licenses/flag-icons-MIT.txt)
- Country and language names: [Unicode CLDR](https://cldr.unicode.org) via [Babel](https://babel.pocoo.org) – [license](assets/licenses/unicode-cldr.txt)
- Built with [egui](https://github.com/emilk/egui), [ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls) and [prost](https://github.com/tokio-rs/prost)

<sub>CfxLens is an independent project and is not affiliated with Cfx.re, Rockstar Games or Take-Two Interactive.
FiveM and RedM are trademarks of their respective owners.</sub>
