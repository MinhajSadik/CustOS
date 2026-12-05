# Custos — Product UI Specification

Status: finished product-shell specification (5 December 2026, owner mandate). Implementation-ready. This document specifies the Mac main window and Menu Bar extra as a **designed product** that feels complete the moment `Custos.app` opens — before any folder grant or scan. Scan, cleanup, and move remain real hooks; they must not be required for the UI to look finished. DEC-SAFE-001/002/003 stand: purge and unattended cleanup stay off; a live move of the owner's real `GOCACHE` stays deferred.

Target: macOS 26, SwiftUI + AppKit, Apple silicon and Intel. System typefaces and symbols only.

---

## 0. Mandate (owner, 5 Dec 2026)

The prior shell failed because empty panes were barren dead-ends (`ContentUnavailableView("No folder granted")`), the first viewport felt sparse, and nothing communicated product value without a scan. This build optimizes for **app design**, not demo scans.

Rules:

1. Opening the app must feel like a finished designed product with no grant and no scan.
2. Empty states explain the product and feel designed — never a waiting room for data.
3. Prefer product story, structure, and chrome over raw storage tables as the hero.
4. Keep engine hooks; do not invent purge/delete or require live GOCACHE.
5. Menu Bar must be distinctive and status-clear — not a stub.

---

## 1. Design intent

Custos is a custodian, not a cleaner. It inventories disk, is honest about what it can and cannot free, and never deletes — a Move puts an item into recoverable, same-volume custody that you can restore.

Three principles:

1. **Honesty over flourish.** Never celebrate "space freed". State always has text, not color alone.
2. **Product shell first.** Every pane has a first-viewport composition that works with zero data. Live results replace structural placeholders; they never replace the composition itself.
3. **One job per surface.** Overview = custodian story + inventory readiness. Cleanup = custody model + review surface. Agents = discovery honesty. Activity = local ledger. Settings = grants, exclusions, custody, about.

---

## 2. Brand signal

### 2.1 Name treatment

**Custos** in **New York** (`.system(design: .serif)`), weight `.medium`, tracking −1–2% at display sizes. One expressive type decision; everything else is SF Pro / SF Mono.

- Wordmark locations: Overview brand band (main window once), Menu Bar header, Settings About box.
- Tagline: **"Sees your disk. Deletes nothing."**
- Chip: **Local · Offline** with `lock.shield` — always visible on Overview.

### 2.2 Mark

Metaphor: guardian shield enclosing a drive. Fallback SF Symbol: `externaldrive.badge.checkmark`. Scanning Menu Bar glyph: `magnifyingglass`.

---

## 3. Color, type, atmosphere

Tokens live in `DesignTokens.swift` (`Palette`, `Typeface`). Summary:

| Role | Value |
|---|---|
| Background | warm neutral `#F6F6F3` / dark `#1C1C1E` |
| Accent | Custos Teal `#0F7D87` / `#38C2CD` |
| Hero type | New York serif |
| Body | SF Pro |
| Figures / paths | SF Mono |

Atmosphere (exactly two):

1. Overview brand band: vertical gradient surface → accent wash.
2. Sidebar: system sidebar material; solid sunken fallback when Reduce Transparency is on.

No purple, glow, cream+terracotta brochure, or flat dead gray as the only plane. Teal wash + materials carry presence.

Semantic tints (held / eligible / protected / caution / refused) always pair with glyph + text (`StateBadge`).

---

## 4. Shell layout

`NavigationSplitView` sidebar + detail.

- Sidebar width 180–260; symbols: Overview `square.grid.2x2`, Cleanup `tray.and.arrow.down`, AI Agents `cpu`, Activity `clock`, Settings `gearshape`.
- Detail min width 520; default window 1100×720.
- Pane switch: opacity + 8pt upward settle (180ms); Reduce Motion → opacity only.

---

## 5. Main window — five panes

### 5.1 Overview — first viewport

**Job:** Introduce the custodian and show inventory readiness.

Composition (always, grant or not):

1. **Brand band** — wordmark, tagline, Local · Offline chip, teal wash.
2. **Product hero** — New York display line ("A custodian for your disk") + one supporting sentence + primary CTA **Choose Folder** (and Scan/Cancel when a grant exists).
3. **Three promises** (not decorative cards; horizontal or stacked rows with symbol + title + one line): Inventory · Custody · Honesty.
4. **Reading surface** — when a snapshot exists: Unique allocated hero numeral + coverage badge + supporting GroupBoxes (Coverage, Storage, Volume). When none: a designed **structural preview** of the reading (muted labels for Unique allocated / Coverage / Volume available) explaining what will appear after a scan — never a barren "No folder granted" block as the only content.
5. **This Mac** — host facts GroupBox (always filled from local probes).

Notices sit under the control row when present.

### 5.2 Cleanup — first viewport

**Job:** Explain recoverable custody; host the findings table when data exists.

Composition:

1. Title + plan statement (honest: Move into custody; purge not available).
2. **Custody story band** — three short steps: Review → Move into custody → Restore when needed. Always visible.
3. When a grant exists: path/status band, findings table, action bar, selected detail (existing engine hooks).
4. When no grant / no findings: designed empty surface describing columns and honesty (exclusions hide from preview only; Move is never deletion) with CTA to grant from Overview — not a lone `ContentUnavailableView`.

### 5.3 AI Agents — first viewport

**Job:** Explain metadata-only discovery.

Composition:

1. Title + privacy sentence (names and layout only; contents of transcripts/credentials not read).
2. **Supported agents** panel — Claude Code, Codex, Copilot CLI as designed rows (symbol + title + what is looked for). Always present.
3. Optional hint buttons for `~/.claude`, `~/.codex`, `~/.copilot` when those directories exist.
4. Live agent reports from the last scan replace the "awaiting scan" copy under the supported list — they do not erase the product story.

### 5.4 Activity — first viewport

**Job:** Local ledger of grants and scans.

Composition:

1. Title + one-line purpose.
2. When empty: designed ledger empty state (symbol, explanation of what notes appear, honesty that file contents are never logged) — not a blank clock icon alone.
3. When populated: list of events (existing model).

### 5.5 Settings — first viewport

**Job:** Grants, exclusions, custody, capabilities, about.

Composition unchanged in structure; empty rows use designed copy (not "None." alone). About box keeps the wordmark. Custody empty state restates: held until restore; this build does not expire or purge.

---

## 6. Meaningful empty states (required)

| Surface | Forbidden | Required |
|---|---|---|
| Overview | Lone "No folder granted" unavailable view | Brand + hero + promises + structural reading preview + host |
| Cleanup | Lone tray unavailable view | Custody steps + honesty + grant CTA |
| Agents | One gray sentence | Supported-agent roster + privacy story |
| Activity | Lone "No activity yet" | Ledger explanation + what gets recorded |
| Settings | Bare "None." | Short honesty copy per group |

Empty states may include a primary button; they must never feel like a crash or unfinished screen.

---

## 7. Components

- **StateBadge** — symbol + text + semantic tint capsule (only pill allowed).
- **PromiseRow / PromiseStrip** — symbol, title, one line; used on Overview.
- **ShellHero** — display title, supporting copy, optional actions.
- **StructuralPreview** — muted labeled rows showing future reading layout.
- **CustodySteps** — three-step honesty strip on Cleanup.
- Findings table, Move/Restore, exclusions, custody list — keep existing rules from prior DEC-UX-002; Move never red; no scary alerts; inline outcomes.

---

## 8. Menu Bar extra

Status indicator with brand, not a dashboard.

### 8.1 Icon

Idle: `externaldrive.badge.checkmark`. Scanning: `magnifyingglass`. Accessibility label includes status.

### 8.2 Menu structure

```
Custos                          (New York / bold product header, non-interactive)
{canonical status line}         (secondary)
Sees your disk. Deletes nothing.  (quiet tagline when idle / not scanning)
──────────────────────────
Open Custos
Scan Selected Folder   ⌘R       (or Cancel Scan ⎋)
──────────────────────────
Quit Custos            ⌘Q
```

No byte totals, charts, or folder lists. Reopen preserves shared `AppModel`. Quit waits for workers (REQ-UI-0006).

When no folder is granted, status may still say so, but the header + tagline keep the menu from reading as a dead end.

---

## 9. Motion (exactly three)

1. **Scan presence pulse** — visited-count opacity 0.6↔1.0 at 1.2s while scanning; Reduce Motion → static ProgressView.
2. **Findings settle** — table animates as a whole on findings change (160ms); selected detail opacity cross-fade.
3. **Pane settle** — section switch opacity + 8pt offset (180ms); Reduce Motion → opacity only.

No ambient loops, parallax, or spring bounce on primary actions.

---

## 10. Accessibility

Color + glyph + text for every state. VoiceOver labels for picker, scan progress, Move/Restore, Revoke, exclusions, Menu Bar actions. Dynamic Type via semantic styles. ⌘R Scan, Esc Cancel, ⌘Q Quit.

---

## 11. Anti-patterns

Do not: purple/neon/glow; "space freed" vanity; red Move; scary confirm alerts; Menu Bar dashboard; pill spam; color-only state; emoji; cards for single sentences; downloaded fonts; cream+terracotta brochure; invent treemap/uninstaller/automation/live GOCACHE; leave barren "No folder granted" as the only content of a pane.

---

## 12. Implementation map

| File | Responsibility |
|---|---|
| `DesignTokens.swift` | Palette, Typeface, StateBadge, ScanPulse |
| `ProductChrome.swift` | ShellHero, PromiseStrip, StructuralPreview, CustodySteps, AgentRoster, LedgerEmpty, PaneChrome |
| `RootView.swift` | Split shell + Overview composition |
| `FeaturePanes.swift` | Cleanup, Agents, Activity, Settings |
| `CustosApp.swift` | Window scene + Menu Bar |

Order: chrome components → Overview → Cleanup/Agents/Activity → Menu Bar → package `build/Custos.app` → `swift test`.
