<div align="center">

<img src="docs/images/banner.svg" alt="CfxLens: the FiveM &amp; RedM server browser that shows you what's behind a server" width="100%">

<br>

Browse every public server with the filters you know from FiveM, plus a deep Cfx.re analysis:
IP & port, owner, server software, detected stack, logos and banners. Copy everything with one click.
Optional IP protection through Tor or your own proxy.

[![Version](https://img.shields.io/badge/version-2.1.1-F26522?style=flat-square)](CHANGELOG.md)
[![Platform](https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square&logo=windows)](#-download)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-DEA584?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![License](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)
[![Languages](https://img.shields.io/badge/languages-7-B48CFF?style=flat-square)](#-languages)
[![Telemetry](https://img.shields.io/badge/telemetry-none-4CC978?style=flat-square)](#-privacy--security)

[Features](#-features) · [Anatomy](#-anatomy-of-an-analysis) · [IP protection](#%EF%B8%8F-ip-protection) · [Download](#-download) · [Search](#-search-syntax) · [Privacy](#-privacy--security) · [Build](#%EF%B8%8F-building-from-source) · [FAQ](#-faq) · 🇩🇪 [Deutsch](README.de.md)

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
- **Server logos** and **country flags** in every row
- Filters: game, country, language, tags (with/without), game build, empty/full, OneSync, pure mode, ScriptHook, min. players & slots
- Powerful search syntax with regex support
- Sort by players, boost, name, slots or resources
- Copy the filtered list as CSV

</td>
<td width="50%" valign="top">

### 🔬 Server analysis
- **Server banner** and logo from the official Cfx image host
- **IP:port** and connection type (direct IP, Cfx proxy or hidden)
- **Owner**: name, ID, forum profile, public forum stats
- **Software**: FXServer build rated against official artifact versions, txAdmin version
- **Stack detection**: framework, inventory, voice, database, phone, anticheat
- All public variables and resources, suspension status

</td>
</tr>
<tr>
<td valign="top">

### 📋 Copy everything
- **Copy all**: a complete, readable text report
- Copy button next to every single value
- Raw JSON, join link, resource and player lists
- Flag emoji in exports (rendered by Discord & co.)

</td>
<td valign="top">

### 🛡️ Lightweight & private
- One portable `.exe`, no installer, no account
- Nothing is stored: no logs, no settings, no cache
- Optional **IP protection** through Tor or your own proxy/VPN
- Direct queries (`info.json`, `dynamic.json`, `players.json`) only on request
- Native, GPU-accelerated UI (Rust + egui)

</td>
</tr>
</table>

</details>

## 🔬 Anatomy of an analysis

Select any server and CfxLens assembles everything that is publicly known about it:

<img src="docs/images/anatomy.svg" alt="Annotated detail panel: banner, status chips, player load, copy all, tabs, IP and port, owner" width="100%">

<details>
<summary><b>📸 More screenshots</b></summary>
<br>

| Country filter with flags | Variables tab |
| --- | --- |
| <img src="docs/screenshots/country-filter.png" alt="Country filter"> | <img src="docs/screenshots/variables.png" alt="Variables tab"> |

</details>

## 🛡️ IP protection

<img src="docs/images/ip-protection.svg" alt="CfxLens routes direct queries through Tor or a proxy; every game server sees a different exit IP" width="100%">

Direct queries contact the game server itself, so its owner could see your IP. With IP protection they go
through **Tor** or your own **proxy/VPN** instead.

<table>
<tr>
<td width="55%" valign="top">

**Set up in four steps**

1. Start the [Tor Browser](https://www.torproject.org/download/) (or the Tor service) and keep it running.
2. Click **🛡 IP visible** in the top bar and choose **Tor**.
3. Click **Detect Tor**, then **Apply**. The button turns green: **IP protected · Tor**.
4. Optional: **Check visible IP** shows which address the outside world sees.

</td>
<td width="45%" valign="top">

<img src="docs/screenshots/ip-protection-window.png" alt="IP protection window" width="100%">

</td>
</tr>
</table>

| Option | What it does |
| --- | --- |
| **New random IP for every server** | Tor stream isolation: each server sees a different Tor exit. On by default. |
| **New identity** | Switches to a fresh Tor circuit right away. |
| **Route all connections** | Sends the Cfx API (list, details, logos) through Tor too. Cloudflare often blocks Tor there, so the list may not load. |
| **Own proxy / VPN** | Uses `socks5://host:port` or `http://host:port` instead of Tor. |

> [!IMPORTANT]
> **Fail-closed:** if Tor or the proxy is unreachable, nothing is sent. There is never a silent fallback to your
> real IP. DNS is resolved by the proxy (SOCKS5h) and reverse DNS is disabled while protection is on.
> Settings are not saved, so enable protection again after each start.

## 📥 Download

1. Grab **`CfxLens.exe`** from the [latest release](../../releases/latest).
2. Double-click it. No installation required.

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

<img src="docs/images/how-it-works.svg" alt="Data flow: CfxLens talks to official Cfx.re hosts over HTTPS; game servers only on opt-in; local network always blocked" width="100%">

<details>
<summary><b>Host list</b></summary>
<br>

| Host | Purpose | When |
| --- | --- | --- |
| `frontend.cfx-services.net` | server list, server details | always |
| `cfx-server-metadata.cfx-services.net` | server logos and banners | when shown |
| `changelogs-live.fivem.net` | official artifact versions | when a server is opened |
| `forum.cfx.re` | owner's public forum profile | when a server is opened |
| the game server itself | `info.json` / `dynamic.json` / `players.json` | **only if you enable "Direct query"** |
| `check.torproject.org` | shows your visible IP | only when you click "Check visible IP" |

</details>

- **Official hosts only.** Images are loaded only from Cfx's own servers, never from third-party links a server owner might set.
- **Opt-in direct queries.** Without IP protection they reveal your IP to the server owner. Private and local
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
│   ├── app/             state, background jobs, image cache, IP protection, views
│   ├── cfx/             Cfx.re API, routing, protobuf, filters, analysis, report
│   ├── i18n/            languages and localized country/language names
│   └── ui/              theme, widgets, flags
└── build.rs             embeds icon and version info into the .exe
```

</details>

## ❓ FAQ

<details>
<summary><b>Why is the IP of some servers not shown?</b></summary>
<br>
Servers behind the Cfx.re proxy (<code>*.users.cfx.re</code>) or with a private listing hide their real address.
CfxLens shows what is publicly listed and marks the connection type. It does not try to uncover hidden addresses.
</details>

<details>
<summary><b>Why does the player list say it is hidden?</b></summary>
<br>
Cfx.re now anonymises player lists: every entry is just "Player". Enable <b>Direct query</b> to read the real
list from the server itself, ideally together with IP protection. Some servers protect their list with
<code>sv_playersToken</code>; then nobody outside can see it.
</details>

<details>
<summary><b>A logo is missing.</b></summary>
<br>
Not every server sets a logo. If logos are missing everywhere, use <b>⚙ → Copy diagnostics</b> and attach the
result to an issue.
</details>

<details>
<summary><b>The server list does not load with IP protection.</b></summary>
<br>
Turn off <b>Route all connections</b>. Cloudflare often blocks the Cfx API over Tor. Direct queries stay protected either way.
</details>

<details>
<summary><b>Do I need Tor?</b></summary>
<br>
Only for IP protection. CfxLens does not bundle Tor; the Tor Browser or the Tor service is detected automatically.
A SOCKS5 or HTTP proxy from your VPN provider works as well.
</details>

## ⚖️ Legal notice

CfxLens is an unofficial tool. It only reads data that is publicly visible in the official server list. Use it
at your own risk, respect the terms of Cfx.re and Rockstar Games, and do not collect or publish personal data of
server owners or players.

## 📜 License & credits

CfxLens is released under the [MIT License](LICENSE).

- Flag images: [lipis/flag-icons](https://github.com/lipis/flag-icons) (MIT), see [license](assets/licenses/flag-icons-MIT.txt)
- Country and language names: [Unicode CLDR](https://cldr.unicode.org) via [Babel](https://babel.pocoo.org), see [license](assets/licenses/unicode-cldr.txt)
- Built with [egui](https://github.com/emilk/egui), [ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls) and [prost](https://github.com/tokio-rs/prost)

<sub>CfxLens is an independent project and is not affiliated with Cfx.re, Rockstar Games or Take-Two Interactive.
FiveM and RedM are trademarks of their respective owners.</sub>
