<div align="center">

<img src="docs/images/banner.svg" alt="CfxLens – der FiveM- &amp; RedM-Serverbrowser, der zeigt, was hinter einem Server steckt" width="100%">

<br>

Alle öffentlichen Server mit den Filtern, die du aus FiveM kennst – plus eine tiefe Cfx.re-Analyse:
IP & Port, Besitzer, Server-Software, erkannter Stack und mehr. Alles mit einem Klick kopierbar.

[![Plattform](https://img.shields.io/badge/platform-Windows-0078D6?style=flat-square&logo=windows)](#-download)
[![Rust](https://img.shields.io/badge/rust-1.95%2B-DEA584?style=flat-square&logo=rust)](https://www.rust-lang.org)
[![Lizenz](https://img.shields.io/badge/license-MIT-2EA44F?style=flat-square)](LICENSE)
[![Sprachen](https://img.shields.io/badge/languages-7-F26522?style=flat-square)](#-sprachen)
[![Telemetrie](https://img.shields.io/badge/telemetry-none-4CC978?style=flat-square)](#-datenschutz--sicherheit)

[Funktionen](#-funktionen) · [Analyse im Detail](#-analyse-im-detail) · [Download](#-download) · [Suchsyntax](#-suchsyntax) · [Datenschutz](#-datenschutz--sicherheit) · [Bauen](#-selbst-bauen) · [FAQ](#-faq) · 🇬🇧 [English](README.md)

<br>

<img src="docs/images/hero-de.svg" alt="CfxLens Hauptfenster" width="100%">

<sub>Screenshots mit Demo-Daten</sub>

</div>

---

## ✨ Funktionen

<img src="docs/images/features.svg" alt="Serverbrowser, Analyse, Kopieren mit einem Klick, Flaggen und Logos, 7 Sprachen, Datenschutz" width="100%">

<details>
<summary><b>Alle Funktionen im Detail</b></summary>
<br>

<table>
<tr>
<td width="50%" valign="top">

### 🧭 Serverbrowser
- Komplette öffentliche Serverliste (offizieller Cfx.re-Stream)
- **Server-Logos** und **Länderflaggen** in jeder Zeile, Server-Banner in der Detailansicht
- Filter: Spiel, Land, Sprache, Tags (mit/ohne), Gamebuild, leer/voll, OneSync, Pure-Mode, ScriptHook, Mindestspieler & -slots
- Mächtige Suchsyntax inkl. Regex
- Sortierung nach Spielern, Boost, Name, Slots oder Ressourcen
- Gefilterte Liste als CSV kopieren

</td>
<td width="50%" valign="top">

### 🔬 Server-Analyse
- **IP:Port** und Verbindungsart (direkte IP oder Cfx-Proxy)
- **Besitzer**: Name, ID, Forum-Profil, öffentliche Forum-Daten
- **Software**: FXServer-Build mit Bewertung gegen die offiziellen Versionen, txAdmin-Version
- **Stack-Erkennung**: Framework, Inventar, Voice, Datenbank, Handy, Anticheat
- Alle öffentlichen Variablen, Ressourcen und die Spielerliste
- Optional: Direktabfrage (`info.json`, `dynamic.json`, `players.json`) und Reverse-DNS

</td>
</tr>
<tr>
<td valign="top">

### 📋 Alles kopieren
- **Alles kopieren** – kompletter, lesbarer Text-Bericht
- Kopier-Button neben jedem einzelnen Wert
- Roh-JSON, Join-Link, Ressourcen- und Spielerliste
- Flaggen-Emojis im Export (werden z. B. in Discord angezeigt)

</td>
<td valign="top">

### 🪶 Leicht & privat
- Eine portable `.exe`, kein Installer, kein Account
- Spricht nur mit offiziellen Cfx.re-Diensten
- Speichert nichts – keine Logs, keine Einstellungen, kein Cache
- Native, GPU-beschleunigte Oberfläche (Rust + egui)

</td>
</tr>
</table>

</details>

## 🔬 Analyse im Detail

Wähle einen Server aus – CfxLens trägt alles zusammen, was öffentlich über ihn bekannt ist:

<img src="docs/images/anatomy.svg" alt="Beschriftete Detailansicht: Status-Chips, Auslastung, Alles kopieren, Tabs, IP und Port, Besitzer" width="100%">

## 📥 Download

1. **`CfxLens.exe`** aus dem [neuesten Release](../../releases/latest) laden.
2. Doppelklick – fertig. Keine Installation nötig.

> [!NOTE]
> Die EXE ist nicht signiert, daher kann Windows SmartScreen beim ersten Start warnen
> (**Weitere Informationen → Trotzdem ausführen**). Prüfsumme vergleichen:
> ```powershell
> Get-FileHash .\CfxLens.exe -Algorithm SHA256
> ```

## 🔎 Suchsyntax

| Eingabe | Bedeutung |
| --- | --- |
| `rp esx` | alle Wörter müssen passen |
| `"los santos"` | exakte Phrase |
| `-whitelist` | Wort ausschließen |
| `~^(la\|ls)` | regulärer Ausdruck |
| `res:qb-core` | nutzt eine Ressource |
| `tag:drift` | hat einen Tag |
| `land:de` | Land des Servers |
| `lang:de` | Sprache des Servers |
| `ip:51.75` | IP / Endpunkt enthält |

Kombinierbar, z. B. `land:de res:ox_inventory -whitelist`.

## ⌨️ Tastenkürzel

| Taste | Aktion |
| --- | --- |
| <kbd>Strg</kbd> + <kbd>F</kbd> | Suche fokussieren |
| <kbd>F5</kbd> | Serverliste neu laden |
| <kbd>Esc</kbd> | Auswahl aufheben |

## 🌍 Sprachen

<img src="docs/images/languages.svg" alt="English, Deutsch, Español, Français, Русский, Português, Polski" width="100%">

Die Sprache richtet sich nach Windows und lässt sich oben jederzeit umstellen.

## 🔒 Datenschutz & Sicherheit

<img src="docs/images/how-it-works.svg" alt="Datenfluss: nur offizielle Cfx.re-Hosts per HTTPS, Spielserver nur per Opt-in, lokales Netzwerk immer blockiert" width="100%">

<details>
<summary><b>Liste der Hosts</b></summary>
<br>

| Host | Zweck | Wann |
| --- | --- | --- |
| `frontend.cfx-services.net` | Serverliste, Details, Logos | immer |
| `changelogs-live.fivem.net` | offizielle Artifact-Versionen | beim Öffnen eines Servers |
| `forum.cfx.re` | öffentliches Forum-Profil des Besitzers | beim Öffnen eines Servers |
| der Spielserver selbst | `info.json` / `dynamic.json` / `players.json` | **nur mit aktivierter Direktabfrage** |

</details>

- **Direktabfrage nur per Opt-in.** Der Server-Betreiber sieht dabei deine IP. Private und lokale Adressen
  werden immer blockiert – ein manipulierter Eintrag kann CfxLens nicht auf dein eigenes Netzwerk lenken.
- **Keine Speicherung.** Es werden keine Logs, Einstellungen oder Caches geschrieben.
- **Keine Spielerdaten.** Spieler-Identifier (license, Steam, Discord …) werden nie gelesen, angezeigt oder exportiert.
- **Abgesichertes Parsing.** HTTPS-Allowlist, geprüfte Redirects, Größen- und Zeitlimits, bereinigte Texte,
  Schutz vor CSV-Formel-Injection, `unsafe`-Code verboten.

Details: [SECURITY.md](SECURITY.md)

## 🛠️ Selbst bauen

Benötigt [Rust](https://rustup.rs) **1.95+**.

```bash
cargo build --release              # Windows -> target/release/cfxlens.exe
./scripts/build-windows.sh         # Cross-Build unter Linux -> dist/CfxLens.exe
cargo run --features demo          # Oberfläche offline mit Demo-Daten
cargo test                         # Tests
```

## ❓ FAQ

<details>
<summary><b>Warum wird bei manchen Servern keine IP angezeigt?</b></summary>
<br>
Server hinter dem Cfx.re-Proxy (<code>*.users.cfx.re</code>) verbergen ihre echte Adresse. CfxLens zeigt, was
öffentlich gelistet ist, und markiert die Verbindungsart – versteckte Adressen werden nicht aufgedeckt.
</details>

<details>
<summary><b>Warum gibt es keine Spieler-Identifier?</b></summary>
<br>
Das sind personenbezogene Daten der Spieler. CfxLens analysiert Server, deshalb werden Identifier bewusst nie gelesen.
</details>

<details>
<summary><b>Ein Logo oder die Spielerliste fehlt.</b></summary>
<br>
Nicht jeder Server hat ein Logo, und Cfx.re anonymisiert Spielerlisten (jeder Eintrag heißt nur „Player“). Mit der
<b>Direktabfrage</b> liest CfxLens beides direkt vom Server (dabei sieht der Betreiber deine IP). Manche Server
schützen ihre Spielerliste mit <code>sv_playersToken</code> – dann kann sie nicht angezeigt werden. Fehlen Logos
überall, über <b>⚙ → Diagnose kopieren</b> die Fehler kopieren und einem Issue anhängen.
</details>

<details>
<summary><b>Die Serverliste lädt nicht.</b></summary>
<br>
Die Cfx.re-Endpunkte sind nicht offiziell dokumentiert und können sich ändern. Verbindung prüfen, <kbd>F5</kbd>
drücken und ggf. ein Issue öffnen. Einzelne Server lassen sich trotzdem per Join-Code analysieren.
</details>

## 📜 Lizenz & Credits

[MIT-Lizenz](LICENSE) · Flaggen: [lipis/flag-icons](https://github.com/lipis/flag-icons) (MIT) ·
Länder-/Sprachnamen: [Unicode CLDR](https://cldr.unicode.org) · Gebaut mit [egui](https://github.com/emilk/egui),
[ureq](https://github.com/algesten/ureq), [rustls](https://github.com/rustls/rustls) und [prost](https://github.com/tokio-rs/prost).

<sub>CfxLens ist ein unabhängiges Projekt und steht in keiner Verbindung zu Cfx.re, Rockstar Games oder Take-Two Interactive.</sub>
