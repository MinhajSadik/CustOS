# Custos master requirements

**Status date:** 5 December 2026  
**Document role:** Single source of truth for product requirements, architecture, architecture decision records, evidence, and roadmap.  
**Supersedes:** The Stage 0 discovery files previously under `docs/stage-0/`. Their valid requirements, measurements, and decisions are retained here. Reproduction sources for the 30 November 2026 probes are in `benchmarks/stage0/` (moved from `Tests/fixtures/stage0/` on 2 December 2026).

## 1. Document purpose and governance

This file is the only active product-requirements document. `README.md` is the introduction and build guide. It does not add requirements.

Normative text uses requirement identifiers and the words **must**, **must not**, or an acceptance check. Historical research, measurements, and recommendations are labeled as evidence, proposal, or decision. A requirement is not verified because source code exists.

| Status | Meaning |
|---|---|
| Planned | Accepted and not started. |
| In progress | Work has started and the acceptance check is not met. |
| Implemented | The behavior exists in the current tree. |
| Verified | The acceptance check was exercised and the result recorded. Unit tests are named separately and are not release verification. |
| Blocked | A named gate or missing capability prevents the work. |
| Deferred | Out of the current release, still required later. |
| Rejected | Will not be built. The reason stays in the history. |
| Superseded | A decision that was valid when made and has been replaced by a later decision. It stays in the record. |

Identifiers `F01`–`F12`, `N01`–`N10`, and `P1`–`P10` remain canonical. Newer identifiers use `REQ-<AREA>-NNNN` and do not restate those IDs. Do not renumber an existing requirement. Record changes in section 38.

Proposal identifiers from the 5 December 2026 expansion (`C01`, `A01`, `D01`, `AI01`, `B01`, `BG01`, `S01`, `ST01`, `H01`, `E01`, and proposal `UI01`–`UI08`) are traceability references. They are not canonical requirement IDs. Proposal `UI01` is not finding `UI-01`. Section 39 maps each proposal identifier to one canonical requirement. An ADD or EXTEND records scope. It does not authorize implementation, mutation, a privileged helper, or a change to real user data.

Architecture decisions use `DEC-<AREA>-NNN` identifiers and are the project's architecture decision records (ADRs). Each record states the decision, the date, the evidence, and the alternatives rejected. They live in section 4 so that this file stays the single source of truth.

Owner approval is required before public distribution, payment, trademark use, Developer ID signing, privileged helpers, live-agent hook installation, or mutation of real user data. Ordinary reversible development of the read-only Mac slice does not require a fresh approval.

## 2. Product vision and objectives

Custos is a commercial, local-first desktop product for macOS, Windows, and Linux. It connects three capabilities:

1. **Clean** — decide what may safely leave the disk, and later remove only what is qualified.
2. **Manage** — know which agent, session, and workspace a resource belongs to, and when that is unknown.
3. **Protect** — understand and, later, constrain supported agent access. This is not part of the first cleanup release.

The first job worth shipping is a truthful inventory: what was seen, what was not seen, why an item is protected or only under review, and a recoverable action only after that action is proven. General cleanup must remain usable by someone who does not run an AI agent.

On 5 December 2026 the owner approved a longer product direction: an intelligent disk cleaner, an AI application and agent manager, a developer cleanup manager, an application manager and uninstaller, a storage analyzer, a background activity manager, a permission and access manager, a system health monitor, and a safe recovery and automation engine. That approval is DEC-01 through DEC-10 in section 4 and the requirements in section 39. The build in this tree remains the read-only Mac inventory. The expansion does not change the Rust core, the native UI stack, or the rule that mutation stays off until P4, P5, and P6 pass for a named class.

Success for the cleanup product is a correct keep-or-review decision under uncertainty, including an honest refusal, and exact recovery when a qualified move is interrupted. Speed and the amount of reported free space are secondary.

## 3. Product positioning and target customers

**First customer to learn from, not yet interviewed:** an individual Mac developer who uses two or more local coding agents, returns to several workspaces, and can tell a rebuild apart from a lost session. The first conversation should start from their last storage incident. A large disk is weak evidence of a buying problem.

| Segment | Job today | Release implication |
|---|---|---|
| Individual developer with several agents | Attribute a worktree or scratch output after switching tasks, using vendor history, Git, a CLI, or another Mac app. | First learning target. Compare task completion with the best free alternative. |
| AI-using professional or general Mac owner | Reclaim space without reading Git or agent internals. Finder and existing cleaners already cover common cases. | Later, after explanations work for developers. |
| Team, IT, or security buyer | Know which devices have which agents and which policy covered an action. MDM and enterprise gateways already exist. | Separate product decision. Not part of the Mac cleanup release. |

No interviews, purchases, or willingness-to-pay measurements exist.

## 4. Established product decisions and architecture decision records

These decisions stand unless marked Superseded. A change needs evidence and a history entry.

| ID | Status | Decision |
|---|---|---|
| DEC-PROD-001 | Active | Name: Custos. Trademark clearance is a public-launch requirement, not an engineering blocker. |
| DEC-PROD-002 | Active | Commercial closed-source desktop application. |
| DEC-PROD-003 | Active | Initial release: macOS. Windows, then a named Linux desktop, come later. |
| DEC-PROD-004 | Active | OS-specific native interfaces. The Mac UI is SwiftUI, with AppKit where SwiftUI cannot meet a qualified interaction. No web dashboard and no WebView shell. |
| DEC-PROD-005 | Active | Local-first. An account is optional and is not required for core use. Core use works offline. |
| DEC-PROD-006 | Active | Audience: general computer users, developers, AI users, professionals, and eventually organizations. Initial learning focus: developers, AI users, and power users. |
| DEC-PROD-007 | Active | Initial capability: intelligent cleanup, plus the minimum agent-lifecycle inventory needed to explain AI artifacts. Access control and advanced governance come after the cleanup MVP. |
| DEC-PROD-008 | Active | Solo development with AI coding agents. Planning budget about $50–100 per month for AI tools. No subscription purchase is assumed. |
| DEC-PROD-009 | Active | Unknown, protected, active, or insufficiently verified data is never deleted automatically. Automatic cleanup requires informed authorization and a qualified class. |
| DEC-PROD-010 | Active | **2 December 2026, owner decision (RA-8).** A class for exclusion is a Finding Kind, identified by its stable serialized name (for example `packageOrBuildDirectory`), never by a display name, a localized title, a reason code, or a rule version. A class exclusion applies to the selected granted folder unless the user explicitly chooses all folders. It removes matching findings from the cleanup preview only: inventory, storage totals, classification, lifecycle state, and protection are unchanged, and it cannot make anything executable. Preview freshness is event-driven. Custos does not watch folders and says so; each time a preview is built it re-reads the granted folder's identity and permissions and the agent process names. A preview never authorizes an action. |
| DEC-ARCH-001 | **Superseded 2 December 2026 by DEC-ARCH-003** | **1 December 2026.** The first Mac implementation is a Swift-only feature-oriented modular monolith. No Rust or Go core, no daemon, and no localhost server. Revisit a shared core only when a second OS client exists (P1, P8). |
| DEC-ARCH-002 | Active | Foreground app only until closed-app scheduling passes P7. |
| DEC-ARCH-003 | Active | **2 December 2026, owner decision.** Custos is a modular monolith with a shared Rust core engine, OS-specific native UIs, platform adapters, and isolated privileged helpers only when a requirement needs one. macOS UI: Swift, SwiftUI, AppKit. Windows UI: C++/WinRT, WinUI 3, XAML. Linux UI: Rust, GTK 4, libadwaita. The core is consumed through a C ABI. The full technology baseline is in section 12. |
| DEC-ARCH-004 | Active | **2 December 2026.** The core exposes one versioned C ABI (`custos_abi_version() == 1`) with an opaque session handle, UTF-8 C strings in, JSON documents out, explicit free functions, status codes, and panic containment at every entry point. Section 23 holds the contract. |
| DEC-ARCH-005 | Active | **2 December 2026.** Local settings live in SQLite through rusqlite with the bundled SQLite build. The version 1 `state.json` is imported once and never modified or deleted. |
| DEC-ARCH-006 | Active | **2 December 2026.** Scan concurrency uses two scoped standard-library worker threads with a bounded job queue. Rayon and Tokio are not used until a CPU-parallel or asynchronous workload needs them. |
| DEC-ARCH-007 | Active | **2 December 2026, owner request.** The Mac app is a regular windowed app with a Menu Bar extra (`MenuBarExtra`). One app delegate owns the single `AppModel`, which both the window and the Menu Bar use, so there is one application state and one scan lifecycle. Closing the window does not quit the app; the Menu Bar, the Window menu, and the Dock reopen the same window. Quitting cancels a running scan through the Rust session and waits for it to end before the process exits. No daemon, login item, helper, IPC, timer, or background scanning was added. The Dock icon and activation policy are unchanged until a UX decision is approved. |
| DEC-SAFE-001 | Active | Mutation, quarantine, purge, and unattended cleanup stay disabled until P4, P5, and P6 pass for a named external class. P7 is additionally required before unattended runs. |
| DEC-OS-001 | Active | Provisional deployment floor: macOS 26 on Apple silicon and Intel. The only executed host is macOS 27.2.1, Darwin arm64, Apple silicon (Mac16,5, 48 GiB). The Intel slice was launched under Rosetta on that host. macOS 26 and a native Intel Mac are not yet tested. |
| DEC-COM-001 | Active | No license check, payment, or account in the engineering builds. Restoration, once it exists, must work without payment. A perpetual license for automation remains a hypothesis, not an implementation. |
| DEC-01 | Active | **5 December 2026, owner decision.** General disk cleanup is in the product direction. See section 39. Approval integrates requirements. It does not enable deletion. |
| DEC-02 | Active | **5 December 2026, owner decision.** Application inventory, ownership evidence, and supported uninstallation are in the product direction. Ownership is not permission to delete. |
| DEC-03 | Active | **5 December 2026, owner decision.** Developer-tool, package-manager, project-artifact, and container cleanup are in the product direction. Producer commands are preferred. A directory name is not proof of disposability. |
| DEC-04 | Active | **5 December 2026, owner decision.** AI application and agent management stays a differentiator. General cleanup must still be usable by someone who does not use an AI tool. Each integration is unverified until its own layout check. |
| DEC-05 | Active | **5 December 2026, owner decision.** Browser and communication-application cleanup is in the product direction. Profiles, credentials, history, recordings, and attachments stay protected. |
| DEC-06 | Active | **5 December 2026, owner decision.** Background activity and startup inventory is in the product direction. Termination, disabling, and service removal stay later. No daemon or privileged helper is added by this decision. |
| DEC-07 | Active | **5 December 2026, owner decision.** Permission and application-reference inventory is in the product direction, inside the mechanisms the OS actually supports. Direct edits to protected security databases are rejected. |
| DEC-08 | Active | **5 December 2026, owner decision.** Storage analysis and system-health reporting are in the product direction. Health reporting is not a one-click optimizer. |
| DEC-09 | Active | **5 December 2026, owner decision.** The Application Resource Graph is a domain model in the existing Rust core and SQLite store. It is not a graph database and not a visual design. |
| DEC-10 | Active | **5 December 2026, owner decision.** The expansion follows the phased roadmap in section 39. Individual ADD, EXTEND, LATER, and REJECT decisions stay in force. Safety exclusions in that section are requirements. |
| DEC-UX-001 | **Superseded 5 December 2026 by DEC-UX-002** | **5 December 2026, owner decision.** No visual design system is approved. The Mac UI keeps the system appearance already shipping: SwiftUI and AppKit, system fonts, system colors, the stock Menu Bar symbol `internaldrive`, and the current layout. Functional requirements may name screens and behavior. They do not select colors, type, logos, tokens, or menu-bar artwork. *Superseded later the same day: the owner requested a visual system (DEC-UX-002, `apps/macos/DESIGN.md`). The body here still describes the shipping build until the restyle lands.* |
| DEC-UX-002 | Active | **5 December 2026, owner decision.** The owner requested a visual design system for the real product, beginning with the Mac main window and the Menu Bar extra. The implementation-ready specification is `apps/macos/DESIGN.md` (brand and name treatment, light and dark color tokens, typography, sidebar-plus-detail layout with first-viewport hierarchy for Overview and Cleanup, component rules for the findings table, Move/Restore, custody, exclusions, and the status line, the Menu Bar extra, three motions, and accessibility including non-color-only state per N08). This supersedes the DEC-UX-001 position that no visual design is approved. It authorizes design only: the SwiftUI/AppKit restyle is a separate implementation pass, and the shipping build keeps the current system appearance until that lands. No functional, safety, or data decision changes — DEC-SAFE-001/002/003 stand, purge and unattended cleanup stay off, a live move of the owner's real `GOCACHE` stays deferred, and the design selects no new capability. |
| DEC-PROD-011 | Active | **5 December 2026, owner decision.** The interactive owner check (`scripts/owner-check.sh`) is not required of the owner. Automation cannot complete the system folder picker, Menu Bar extra click, or VoiceOver walkthrough on this machine, and the owner will not run those steps. RA-3 VoiceOver, the RA-7 `NSOpenPanel` person pass, and the RA-11 Menu Bar click stay **unverified**. They do **not** block further engineering (including P4). Claims that depend on those passes (accessibility walkthrough, open-panel grant/revoke, Menu Bar click) must not be stated as verified or release-ready. The script may remain in the tree for optional later use. |
| DEC-SAFE-002 | Active | **5 December 2026, owner decision.** The Go build-cache trim class (section 34) is accepted as the first external class for P4. Attribution and eligibility in this tree are accepted. Mutation, product cleanup actions, and real-cache moves stay off until P5 and P6 also pass (DEC-SAFE-001). |
| DEC-SAFE-003 | Active | **5 December 2026, owner decision.** After P4–P6 fixture pass and independent safety review, product mutation for the Go build-cache trim class is authorized through the Rust session, CLI, and C ABI under temp-GOCACHE / generated fixture verification. **Mac Move UI and Settings custody/restore were wired later under this same authorization** (Cleanup Move, per-item outcomes, custody inventory/restore, retention location copy without expiry/purge claims). Controlled verification: `scripts/verify-gocache-custody.sh` (default path). Purge and unattended cleanup stay off (DEC-SAFE-001). **Live owner `GOCACHE` move+restore remains unverified.** On 5 December 2026 the owner consented to one trim-eligible live move+restore; the default user cache (`~/Library/Caches/go-build`, ignoring a sandbox `GOCACHE` override) had a verified layout (README, trim.txt, 256 hex dirs), no observed `go` process, and about 65k trim-named single-link regular files, but **zero** age-eligible entries (oldest ~4.06 days; gate is older than five days plus one hour). Ages were not faked; **no live mutation**. This probe is not commercial cleanup-ready evidence. |
| DEC-SAFE-004 | Active | **5 December 2026, owner decision.** The Homebrew download-cache age-prune class (`homebrewCachePruneEntry`, section 34) is accepted as the next external class for P4, parallel to DEC-SAFE-002 for Go. Evidence already in tree: Homebrew 7.0.16 `Cleanup.prune?` dual-timestamp age rule (default 120 days / `HOMEBREW_CLEANUP_MAX_AGE_DAYS`), verified `Homebrew` layout markers, download-named files/symlinks under the cache root or `Cask/`, fixture eligibility parity, and `scripts/verify-homebrew-prune-parity.sh` (disposable `HOMEBREW_CACHE` + producer `prune?`, never the owner's real cache). **Remaining P4 honesty gaps:** no active-use / in-flight gate (a bare `brew` process name is unreliable); full `brew cleanup -n` automation is not CI-stable (Cellar/taps/API/locks outside this class; APFS cannot age `ctime` on synthetic files). Custom `$HOMEBREW_CACHE` paths not named `Homebrew` stay unattributed. |
| DEC-SAFE-005 | Active | **5 December 2026, after P4–P6 fixture pass and independent safety review APPROVE (section 35).** Product mutation for the Homebrew download-cache age-prune class is authorized through the Rust session, CLI, C ABI, and finding-driven Mac Move/custody UI under generated / temp-`HOMEBREW_CACHE` fixture verification (`custos.rules.v7`). Same custody journal and `renameatx_np` path as Go; MUTATION gated to Go + Homebrew only; purge stays off. A live move of the owner's real Homebrew cache stays deferred (policy, not a runtime path refuse). Controlled verification: `scripts/verify-homebrew-prune-parity.sh` plus session fixture move/restore tests. Purge and unattended cleanup stay off (DEC-SAFE-001). |

**DEC-ARCH-001 evidence, historical.** Swift 6.4.2 and the macOS 27.2 SDK were installed. Rust was not installed, and installing a toolchain was not approved at that time. Go 1.27.3 was installed. The 30 November probes showed a Swift/C scalar call and that Swift and Go both counted 5,120 empty files. Go's median was lower on that one warm tree. That did not justify a second language inside the Mac app. P1 said to prefer a shared core only if two clients consume it. There was no second client. The native UI decision already required SwiftUI/AppKit. A Go or Rust core would have added a boundary that had not earned its cost.

**DEC-ARCH-003 evidence and reasoning, 2 December 2026.** The owner selected Rust with OS-specific native UIs as the long-term architecture and authorized the migration. The reasons DEC-ARCH-001 gave for waiting no longer hold: the product commits to three desktop platforms, and the classification, safety policy, scan coordination, settings, and activity rules are platform-independent and would otherwise be written three times. The migration was measured, not assumed (section 29):

- Behavior parity. On a 90,463-entry synthetic tree and on `/System/Library/Frameworks` (42,513 entries), the Rust scanner reported exactly the same visited entries, finding count, agent reports, regular names, and byte totals as the Swift 0.1 scanner.
- Performance on the same host, 10 interleaved process-per-run samples each, warm cache: synthetic tree median 149 ms (Rust) against 725 ms (Swift); frameworks tree 207 ms against 262 ms; peak resident memory 8.4 MiB against 14.4 MiB, and 7.6 MiB against 13.3 MiB. Cancellation was acknowledged in 0.52 ms median against 0.79 ms.
- Startup and idle cost of the app did not change measurably, because the window is SwiftUI in both versions: median launch-to-window 260 ms (Rust core) against 255 ms (Swift 0.1), idle footprint about 27 MiB in both.
- Portability. `custos-core` and `custos-scan` compile for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, and `x86_64-pc-windows-msvc` without changes.
- Memory safety. Only two shipped modules contain `unsafe` code (section 23). The Rust and Swift test suites pass under AddressSanitizer, and the Swift suite also under ThreadSanitizer.

Rejected alternatives for DEC-ARCH-003: keep the Swift-only core (each later platform would reimplement the rules and policy); Go core (garbage-collected runtime inside a native app, larger cross-language runtime boundary); UniFFI or swift-bridge generated bindings (more generated code and a second runtime layer than the seventeen-function surface needs, and the stack names a C ABI); a localhost server or daemon (excluded by section 6 and section 10 exclusions).

Rejected alternatives for DEC-ARCH-004: mirrored C structs for every domain type (a large, brittle surface with many manual frees); exposing Rust types through cbindgen beyond the handle and status enum. JSON costs a serialization step per call. For a scan of 90,000 entries the response is a few hundred KiB and is produced once.

Rejected alternatives for DEC-ARCH-005: keep JSON (the recovery journal in REQ-REC-0001 needs SQLite, so a second migration of user settings would follow); system `libsqlite3` (Windows has no system library to link, and the bundled build gives the same SQLite version, 3.54.1, on every platform).

Rejected alternatives for DEC-ARCH-006: Rayon (work-stealing pool for CPU-bound data parallelism; the scanner is system-call bound and must cap concurrent directory listings at two); Tokio (no asynchronous I/O workload exists).

**DEC-COM-001 disagreement with “implement monetization now.”** Charging before a qualified cleanup class, a seller, a cleared name, and refund terms would sell an unverified safety claim. The simplest commercial shape that still matches the product is: free inventory now; a perpetual license later only for qualified automation, with recovery available in every license state. That license is not built.

## 5. Competitor analysis and differentiation

Checked 30 November 2026. “Available” means the publisher offered a download, source, or a price. Capabilities are publisher descriptions. These products were not installed. Prices are snapshots and can change by tax, region, and channel.

| Product | What was published | Implication |
|---|---|---|
| [Agentinel](https://github.com/0x0funky/Agentinel) | MIT Windows/macOS desktop monitor using Python, psutil, and pywebview. Observes agent process, RAM, and disk use. A Tauri/Rust rewrite was on its checklist. No paid price found. A separate project uses the same name. | Resource monitoring is already available. |
| [Devbroom](https://devbroom.com/) | Apple silicon, macOS 13.3+. Free scans, verdicts, manual cleanup, restoration, CLI, and MCP. Paid rules can move eligible items to Trash. $29 for two Macs and one year of updates, then optional $15/year. Windows planned. | Direct competitor for evidence, automation, and restoration. |
| [Lysosome](https://lysosome.dev/) | MIT Rust CLI for macOS and Linux, plus a Mac desktop beta and Linux desktop builds. Session-associated worktrees, safety tiers, scheduled rules, undo. Desktop free in beta. Announced 1.0 offer $29 once, $19 early. | Native menu bar and attribution are already competitive. |
| [Agentdisk](https://github.com/laaielichter/Agentdisk) | Rust CLI and MCP. Published Windows, macOS, and Linux builds. Worktrees, duplicate outputs, quarantine/undo. MIT or Apache-2.0. No commercial price found. | Reversible cleanup is already available to technical users. |
| [CleanMyMac](https://macpaw.com/store) | General Mac maintenance. Store showed $3.33/month on a one-year subscription when checked. | Established consumer cleaner. That price does not show willingness to pay for agent provenance. |
| [CCleaner Mac](https://www.ccleaner.com/ccleaner-mac/download) | Free and Professional. US Mac comparison showed $44.95 for Professional. | Broad maintenance is a baseline. |
| [Jamf](https://www.jamf.com/pricing/) | Apple device management. $12.50 per macOS device/month billed annually, 25-device minimum, when checked. | Fleet management is a different buyer. |
| [Docker MCP Enterprise Gateway](https://www.docker.com/products/mcp-enterprise-gateway/) | Governs agent calls to enrolled MCP servers. Public SKU price was not established. | MCP authorization already has specialists. It covers traffic through the gateway. |

**Differentiation test, not yet run.** A person returns to a project, sees which session produced an artifact, sees why it can or cannot be reclaimed, and can restore a qualified item after an interruption. Competing products already promise most of the steps. There is no comparative evidence that Custos does this better.

Proposed learning sequence, unstarted: 12 interviews; a counterbalanced comparison with eight people; a $29 or $39 perpetual offer with one year of updates; a stop if the only safely recoverable data is Custos's own output or a free tool matches the task. Proposed continuation numbers in the 30 November notes are hypotheses, not gates that have been met.

**Brand evidence, 30 November 2026.** Keep the project name. Do not buy a domain or ship a paid build under it until launch markets are chosen and qualified counsel has searched them.

- [getcustos.app](https://www.getcustos.app/) markets governance for AI agents and MCP tools.
- [custoss.dev](https://custoss.dev/) uses the name for agent trust infrastructure.
- [Apache Airavata Custos](https://airavata.apache.org/custos/) is an identity and secret-management framework.
- custos.com redirected to Custos Capital. custos.dev served an existing software page. custos.app redirected toward an aftermarket page. Availability and price were not established. Nothing was purchased.
- USPTO serial [99922754](https://tsdr.uspto.gov/#caseNumber=99922754&caseSearchType=US_APPLICATION&caseType=DEFAULT&searchType=statusSearch) was a live class 42 application for fragrance-collection software. Serial [88607063](https://tsdr.uspto.gov/#caseNumber=88607063&caseSearchType=US_APPLICATION&caseType=DEFAULT&searchType=statusSearch), registration 6105679, covered measuring instruments and showed cancellation on 16 April 2026. Neither answers whether a desktop or agent product can use the name. EU, Bangladesh, and other registers were not searched.

## 6. Product scope and exclusions

In scope over the life of the product: the Clean, Manage, and Protect capabilities in sections 15–17, the 5 December 2026 expansion in section 39, on macOS first and later Windows and Linux, with local-only core behavior. The current tree implements the Mac inventory slice in section 35, plus DEC-SAFE-003 gated Go build-cache trim move, custody, and restore on generated/temp-GOCACHE fixtures through session, CLI, C ABI, and Mac Cleanup/Settings UI. Purge, unattended cleanup, broader cleanup classes, and a live move of the owner's real `GOCACHE` are not in this build.

Out of scope unless a later requirement says otherwise:

- A generic task manager, project manager, AI chat app, or extension marketplace.
- Cloud IAM, CI credential issuance, antivirus, VPN, or a full endpoint-detection product.
- Managing cloud roles or external credentials without an explicit, authorized integration.
- LLM authority over deletion, grants, or policy.
- Unattended permanent deletion in the first cleanup release.
- A daemon, root helper, or localhost server for the read-only Mac slice.
- Removing resources from signed application bundles, bulk Keychain deletion, bulk removal of quarantine attributes, OCSP cache deletion as cleanup, automatic visual-effect changes, RAM purge, CoreDuet deletion, and swap or sleep-image deletion (section 39).
- Writing to the TCC database, Gatekeeper bypass, SIP changes, or any other security-control bypass.
- Web technology in the desktop frontend or core runtime: React, TypeScript, JavaScript, HTML, CSS, Node.js, Electron, Tauri, Chromium, WebView, or any web-based desktop UI framework. Also unnecessary cloud infrastructure, unnecessary microservices, and external AI or LLM dependencies for core cleanup operations.

Cleaning only files that Custos created does not qualify the cleanup feature. A read-only build must not be described as a finished cleanup product.

## 7. Core product capabilities

| Capability | Responsibility | First Mac slice |
|---|---|---|
| Clean | Classify resources and, when qualified, clean eligible ones. | Read-only classification and preview. No mutation. |
| Manage | Discover agents, sessions, workspaces, and resource relationships. | Passive, version-unknown inventory of Claude Code and Codex layouts inside a granted folder. |
| Protect | Inventory and later govern supported access. | Not implemented. Requirements remain. Section 39 adds permission inventory and rejects direct security-database edits. |
| Applications | Inventory installed applications and, when qualified, uninstall through a supported mechanism. | Not implemented. DEC-02. Ownership is not disposability. |
| Storage | Explain where bytes are, without calling them reclaimable until a class is qualified. | Labels in F09 are implemented. Ranking, treemap behavior, duplicates, and growth history are not. No visual design is selected. |
| Health | Report CPU, memory, disk, battery, and thermal conditions. | Host memory and volume capacity are shown. Monitoring and alerts are not implemented. |

General cleanup categories are shown only when a rule can explain them. `node_modules`, `__pycache__`, `.build`, `DerivedData`, `.next`, and `go-build` are review-only. They are not disposable. Ambiguous names such as `dist`, `build`, `target`, and `vendor` are not classified as caches.

The technology baseline in section 12 lists the full set of capabilities the shared core is meant to carry over time (disk scanning, storage analysis, application inventory and uninstallation, leftover detection, AI application and agent cleanup, model storage, developer tools, caches, duplicates, large files, usage analysis, permissions, background processes and tasks, startup items, scheduled tasks, services, shortcuts, filesystem monitoring, ownership detection, rules, risk classification, cleanup authorization, quarantine and recovery, and audit logging). Each one needs its own requirement and qualification before it is built. Listing it there does not make it available.

## 8. End-to-end resource and access lifecycle

Intended lifecycle: Discover → Identify → Authorize → Observe → Attribute → Reconcile → Retain or Revoke → Clean → Verify → Recover or Audit.

The current slice implements Discover, a limited Identify, Observe, and a read-only Attribute. Authorize is the user's folder grant. Clean, Revoke-access, Verify-mutation, and Recover are not implemented.

Rules that stay normative even when later stages exist:

- Ownership does not prove that a resource is disposable.
- Session completion does not prove that every resource is unused.
- Permission expiry does not erase copies already made.
- A missing process does not prove that resources were released.
- An access relationship is not revoked without a supported enforcement boundary.
- Cleanup authorization and agent-access authorization are separate decisions.
- Resource leftovers (files, caches, worktrees, processes, session artifacts) and access leftovers (expired grants, unused permissions, ownerless access) are different findings.
- One module does not receive another module's mutation authority.

## 9. Functional requirements

Numbers below are the release contract. The current slice meets the subset marked in section 35. It does not meet the full acceptance checks. Test names refer to the Rust workspace (`cargo nextest run --workspace`) and the Swift package in `apps/macos` (`swift test`).

| ID | Requirement | Acceptance check | Implementation | Verification |
|---|---|---|---|---|
| F01 | The user chooses roots and supported detectors, sees omissions, and can revoke a root. The default scan is metadata-only and works offline. | Clean account, no network, no license server. Grant one synthetic root, deny another, revoke the first during a scan. Show partial coverage and stop new work for both denied roots. | In progress. Grants, revoke, metadata scan, and denial are implemented in `custos-session` and `custos-scan`. Revoking during a scan discards its result and exclusions. | Unit and integration tests: `denied_directory_and_budgets_stay_partial`, `revoking_during_a_scan_discards_the_result_and_exclusions`, `cancelled_scan_is_not_kept`. The acceptance scenario runs in the app model as `testRevokingDuringALiveScanAndTwoDeniedRootsKeepCoverageHonest`: one root that cannot be opened (gap `rootUnavailable`), one with a locked subfolder (gap `accessDenied`, partial), and a third root revoked after its scan has started and before its worker runs. Afterwards no snapshot, plan, exclusion, or later activity remains for the revoked root, the other two results are unchanged, and a reopened model has the same two grants. `scripts/verify-offline.sh` checks that neither binary imports networking symbols and that a scan completes with IP networking denied. On 2 December the packaged app, under a sandbox profile that kills the process on its first IP connection, bind, or DNS lookup, scanned a granted folder, applied a class exclusion, scanned a mode-000 folder (Partial, “could not be opened (system code 13)”), revoked it, and quit, and exited with status 0 (section 28). Not done: revoking while a worker is part-way through listing in the app (covered only at the session level), a grant and revoke through `NSOpenPanel`, and a clean account. The panel runs in a separate system process (`com.apple.appkit.xpc.openAndSavePanelService`) that the desktop automation could neither be granted nor send keys to; `scripts/owner-check.sh` prepares that pass for the owner and checks the result. Not release-verified. |
| F02 | Findings show identity, owner/session evidence, state, last observation, storage units, confidence gaps, and action availability. | Two agents share a workspace, one resumes, and a third resource lacks evidence. The first two keep separate relationships. The third says owner unknown. | In progress. Separate Claude and Codex reports exist, including when both live in one workspace. An observed agent process name puts that agent's findings on hold. Unknown is explicit. Which session owns a file and whether a session was resumed cannot be derived from names and metadata, so those parts of the acceptance check stay open; they are inputs to P4. | Tested on synthetic layouts: `agent_layouts_are_metadata_only_and_caches_stay_inactionable` (Claude and Codex state in one workspace keep separate reports), `observed_agent_process_puts_agent_findings_on_hold`. Checked on the owner's real `~/.claude` and `~/.codex` with the owner's consent, metadata only (RA-5, section 34): both layouts recognized, counts matched an independent `find` and `stat` count, and no file contents were opened. |
| F03 | Preview is read-only. Rows carry rule version, scope, reason, count, estimated bytes, and restore terms. The user can exclude an item, class, or root. | Identical evidence repeats. The preview changes nothing. It goes stale when evidence, policy, or authorization changes. | Implemented for item, prefix, root (`.`), and class exclusion (DEC-PROD-010). Path exclusions are applied first, then class exclusions, and the preview counts them separately (`excludedByPath`, `excludedByClass`). A stored class identifier that this build does not know is kept and listed as unrecognized, and it hides nothing. Every preview carries a status: snapshot coverage (`none`, `complete`, `partial`), validity (`noScan`, `current`, `outdated`) with reason codes, a revision number, and `executionEligible: false` with `execution.revalidation-required`. A preview is outdated when the rule version differs (`freshness.rules-changed`), the granted folder's identity differs (`freshness.root-changed`), its permissions, owner, group, or Custos's effective read, write, or search access to it differ, which also catches an access control list entry that changes no mode bit (`freshness.root-permissions-changed`), it became unavailable or available again (`freshness.root-unavailable`, `freshness.root-available`), or the observed Claude or Codex processes changed for an agent present in the snapshot (`freshness.activity-changed`). A cancelled or partial scan is labeled `freshness.cancelled` or `freshness.partial` and never shown as complete. When the preview is outdated, the Overview coverage box and the Menu Bar status line say so instead of complete or partial. Grants, revokes, item and class exclusion changes, and accepted scans raise the revision, so the app rebuilds the preview from the kept snapshot without rescanning; selecting a section or a row does not. A new completed scan replaces the snapshot. `freshness.not-watched` is always present, and the app says that changes after the scan are not reflected until the next scan. The preview plan never authorizes mutation by itself (`executionEligible: false`); Go trim-eligible rows may carry `PlannedAction::Move`, and an explicit Mac Move, session, CLI, or C ABI call after a fresh identity bind is required (DEC-SAFE-003). Purge and other classes have no product execution path. | Tested: `plan_never_enables_mutation_and_honors_exclusions`, `class_exclusion_hides_only_matching_kinds_and_paths_win_over_classes`, `exclusions_only_remove_findings_and_never_change_the_ones_kept`, `serialized_plan_reports_null_reclaimable_bytes_and_preview_status`, `root_exclusion_uses_dot_and_empty_prefix_hides_everything_else`, `scan_prints_a_read_only_preview_and_never_changes_files` (file tree compared before and after), the six tests in `preview.rs`, `class_exclusions_are_scoped_persistent_and_reversible`, `exclusion_changes_recalculate_from_the_kept_snapshot_without_rescanning`, `preview_is_outdated_when_the_root_is_locked_replaced_or_removed`, `an_acl_that_changes_access_to_the_root_changes_its_state`, `agent_activity_changes_outdate_previews_that_hold_agent_files`, `revoking_invalidates_the_preview_at_once`, `a_scan_that_hits_its_budget_is_partial_not_complete`, `class_exclusions_follow_their_grant_when_it_is_removed`, `a_stored_class_this_build_does_not_know_is_kept_and_hides_nothing`, `class_names_are_parsed_by_stable_identifier_only`, `testClassExclusionHidesOnlyThePreviewAndSurvivesRelaunch`, `testPreviewFreshnessFollowsTheFolderAndExclusionsWithoutRescanning`, and the `reducers` fuzz target, which draws class exclusions from its input and asserts that kept findings are unchanged and nothing becomes executable. Checked live in the packaged app (section 28). |
| F04 | A supported action moves only a currently eligible identity into recoverable custody. A changed selection is skipped and explained. | Identity, root, and activity changes invalidate the item. Record per-item outcomes, including mixed success. | Implemented for Go under DEC-SAFE-003 on the session, CLI, C ABI, and Mac Cleanup Move path (fixture verification). Outdated root/activity/identity preview blocks Move until scan again; identity mismatch at action time returns skipped with detail. Live owner `GOCACHE` move remains unverified (5 December 2026 consented probe: no trim-eligible entry; no mutation). | Fixture product path under DEC-SAFE-003; Mac UI tests `testGoTrimEntryMovesRestoresAndListsCustody`, `testMoveRestoreAndOccupiedDestinationThroughTheAppModel`, `testOutdatedPreviewBlocksMoveUntilScanAgain`; live owner cache move not exercised. |
| F05 | Restore works offline, without payment, and never overwrites an existing file. Retention is visible. Expiry is a separate authorization. | Occupied name, missing root, permission loss, expired license, and restart leave an intelligible recovery path. | Implemented for Go custody on session/CLI/FFI and Mac Settings custody list/restore under DEC-SAFE-003. Settings shows custody path and update time without claiming expiry or purge. Occupied identical destination keeps custody and reports that. Live owner-cache restore remains unverified (no live move to restore). | Fixture product path under DEC-SAFE-003; Mac UI custody/restore tests above; live owner cache restore not exercised. |
| F06 | Standing consent names roots, rules, window, caps, action, and revocation. A broader rule needs new consent. | Enable a rule, restart, revoke between plan and action, and simulate a more permissive rule. No new item starts under stale consent. | **Blocked (Wave F / milestone 4).** Not started. Prerequisites before any implementation: (1) at least one external class with product mutation under DEC-SAFE-001/003 that the standing rule would cover; (2) P7 pass answering whether closed-app scheduling needs IPC; (3) DEC-ARCH-002 remains in force until that P7 pass, so the product stays foreground-only; (4) unattended permanent purge stays off under DEC-SAFE-001 and REQ-AUTO-0003 even after F06 exists. No scheduler, login item, LaunchAgent, or standing-consent store is in this tree. | Not verified. |
| F07 | Scheduling coalesces missed or overlapping triggers, respects pause, and resumes from checked state. An idle app does not scan continuously. | Manual and scheduled triggers overlap. Sleep across three deadlines. One job owns the scope. At most one catch-up run is due. | **Blocked (Wave F / milestone 4).** Not started. Same prerequisites as F06. N06 (one mutation job per root, coalescing, catch-up after sleep) is the companion non-functional gate and is also unimplemented. Closing the window must not install a scan timer; today REQ-AUTO-0001 holds (Menu Bar process with no background scan). | Not verified. |
| F08 | Local history records what evidence authorized or denied an action and how to recover. Raw sensitive input is excluded. | Trace each operation by ID through cancellation or restart. Exports contain no paths that are unnecessary, transcripts, commands, user names, or tokens. | In progress. Grant, scan, cancel, revoke, and settings-import events are stored in SQLite with stable IDs. They are not an operation journal. | Tested: `activity_log_drops_oldest_past_capacity`, `legacy_settings_are_imported_once_and_left_unchanged`. Export not implemented. |
| F09 | The UI distinguishes logical, unique allocated, potentially reclaimable, quarantined, and observed free-space change. | Hard links, sparse files, shared extents, and same-volume moves are labeled or marked unknown. A move alone earns zero reclaimed-byte credit. | Implemented for labels. Reclaimable is “none qualified” and `null` in the plan. Quarantine is “not enabled.” Free-space change is “not measured.” Byte totals saturate instead of wrapping. Shared extents are reported, not resolved: for each unique non-empty regular file, `getattrlistat` reads the bytes APFS says belong to that file alone (`ATTR_CMNEXT_PRIVATESIZE`) and whether it may share blocks with a clone or snapshot (`EF_MAY_SHARE_BLOCKS`), and uses the reply only if its file ID matches the inode already listed. The Storage section shows “Unshared allocated bytes” and “Files that may share blocks”, each followed by the number of files the volume did not report; neither is presented as reclaimable. | Tested: `unique_bytes_ignore_extra_hard_link_names`, `scan_accounts_for_links_sparse_files_and_refuses_symlink_descent`, `byte_totals_saturate_instead_of_wrapping`, `private_bytes_and_shared_files_are_counted_once_per_identity`, the reply-parser tests in `attributes.rs`, and `clones_compression_and_empty_files_are_accounted_per_file`. That test makes an APFS clone with `cp -c`, a compressed file with `ditto --noclone --hfsCompression`, an unshared file, and an empty file on the temp volume, and checks that the original and the clone may share blocks with private bytes below their allocation, that the unshared file's private bytes equal its allocation, and that compression keeps allocation below logical size. Which other files hold the shared blocks, snapshot usage, and the free-space change are not measured. The labels were rendered in the app-model render test. |
| F10 | Protected resources include source, worktrees, conversations, credentials, private data, live sessions, configuration, databases, backups, sync roots, and system-managed paths. | Each protected class, an unsupported agent version, and an incomplete tree stay non-executable. A grant, old timestamp, or low disk space cannot upgrade them. | In progress. Name and layout rules cover source control, credential names, database names, Claude/Codex state, and scratchpads. Rule set `custos.rules.v2` adds these protected places, each with a reason code: a `.git` regular file, which marks a linked Git worktree or submodule checkout (`protected.git-worktree`); Time Machine `Backups.backupdb` stores and `YYYY-MM-DD-HHMMSS.backup` folders (`protected.backup.time-machine`); `*.bak` copies (`protected.backup.copy`); `Library/CloudStorage` (`protected.sync-root.file-provider`) and `Library/Mobile Documents` (`protected.sync-root.icloud`); `.dropbox` and `.dropbox.cache` (`protected.sync-root.dropbox`); and `.ODContainer*` folders (`protected.sync-root.onedrive`). For a `.git` file or a `.dropbox` record, only the marker is protected by name; other items in that folder get their own findings. Classes without a specific rule stay non-executable because unknown is not actionable. | Tested on representative fixtures: `worktrees_backups_and_sync_roots_are_protected_with_a_reason` and six rule tests in `rules.rs`. Fuzzed (`reducers` target: no executable action and no disposable state across 702,501 generated trees with the v1 names, and again in a 30-second run with the v2 names, section 28). Not every class. |
| F11 | The user can disable a detector, pause automation, cancel a scan, and continue recovery after a detector disappears. | Disable the originating module after quarantine. Recovery still restores from an independent manifest. | In progress for cancel. A cancel issued before the scan thread starts still wins (`begin_scan` registers the scan first). Recovery manifest does not exist. | Tested: `cancellation_during_listing_is_acknowledged_quickly`, `cancel_between_begin_and_run_always_wins`, `testCancellationFromAnotherThreadDiscardsTheResult`, `testCancellingFromTheModelLeavesNoResult`. Recovery blocked. |
| F12 | Each platform advertises the capabilities it can deliver for the volume and OS version. Core use needs neither registration nor connectivity. | Denied permissions, a missing service, an unknown format, and an unsupported volume downgrade visibly. A fresh offline install can scan and recover authorized fixtures. | In progress. Gaps are visible. `custos-platform` refuses to compile for targets without an adapter. `custos_capabilities_json` reports, each time the app asks, whether folder listing, symbolic-link containment, process names, and volume capacity work on this Mac, and that Cleanup actions are available for Go build-cache trim move/custody/restore under DEC-SAFE-003 (purge stays disabled in the capability detail); Settings shows each with its explanation. Before each scan the adapter tries a `..` escape from the granted folder and scans only if the kernel refuses it with `ENOTCAPABLE`; otherwise the scan stops with the gap `containmentUnavailable`, and the CLI exits with failure. An offline signed install is not done. | Gap tests pass, plus `containment_requires_the_kernel_to_refuse_an_escape`, `reports_version_build_info_and_host_facts` in the C ABI tests, `testInterfaceVersionAndBuildInfo` (capabilities through the Swift bridge), and `a_refused_root_fails_the_command`. Install not verified. |

## 10. Non-functional requirements

The reference machine is a proposal: an Apple silicon Mac with 8 GiB of RAM and an internal SSD, on the oldest supported macOS, plus a current macOS machine. Record hardware, OS build, disk format, free-space band, power mode, app version, and fixture hash. The runs so far do not meet that protocol. They used one 48 GiB Mac16,5 on macOS 27.2.1, warm caches, and AC power. Thresholds are proposals until P10.

| ID | Proposed threshold | Qualification | Implementation | Verification |
|---|---|---|---|---|
| N01 | Usable window p95 ≤2 s warm and ≤4 s first launch after login. No mandatory startup scan. | 30 release-build launches per condition. Gatekeeper first open recorded separately. | No startup scan. 2 December 2026, 30 launches of the universal release bundle, time from process start to the first on-screen window: median 260 ms, p95 305 ms, first launch 302 ms. Swift 0.1 on the same host: median 255 ms, p95 292 ms. Repeated later the same day on the hardened code through the isolated probe, 30 launches: median 264.1 ms, p95 281.6 ms, first launch 740.3 ms, no window failures. | Measured on one host only, with window appearance used as the proxy for “usable.” Not on reference hardware, not after login, no Gatekeeper first open. Not verified. |
| N02 | Visible app ≤100 MiB resident after settling. Combined idle CPU ≤0.5% of one core over 10 minutes. No resident worker when the app is closed and scheduling is off. | Three 10-minute traces. | No daemon is installed. One 60-second trace after 10 s settling: physical footprint 26.4–27.3 MiB, resident 103.7–109.5 MiB, idle CPU 0.24% of one core. Swift 0.1: footprint 25.5–28.5 MiB, resident 98.4–105.0 MiB, idle CPU 0.57%. Hardened code, one 60-second trace: footprint 26.72 → 26.66 MiB, resident 106.16 → 106.19 MiB, idle CPU 0.036% of one core. Investigated on 2 December (finding MEM-01, section 36): a minimal SwiftUI app with the same two scenes (one `Window` and one `MenuBarExtra`) and no Custos code settled at 87.5–101.1 MiB resident and 17–22 MB footprint over three launches, against 105.6–106.5 MiB and 26–27 MB for Custos. Most of the resident size is clean, shared system-framework pages. | Resident size already exceeds the proposed 100 MiB in both versions; physical footprint does not. A bare SwiftUI window app is already at 88–101 MiB on this host. One short trace is not the protocol. Not verified. The threshold is unchanged. |
| N03 | Metadata-only 100k-entry tree p95 ≤30 s warm and ≤60 s cold on minimum hardware. No payload reads. At most two directory workers. | 20 runs on a disposable disk. | Two listing workers. Warm 90,463-entry synthetic tree: median 149 ms, p95 171 ms over 10 runs. On the hardened code, which also reads APFS sharing attributes for each non-empty regular file, 20 runs: median 184.0 ms, p95 200.4 ms; `/System/Library/Frameworks` (42,513 entries) median 294.4 ms, p95 315.4 ms. The scanner does not read file contents. | Worker cap tested (`cancellation_and_worker_cap`). Cold cache and minimum hardware not measured. Not verified. |
| N04 | p95 ≤100 ms input-to-feedback during scans. Cancellation acknowledged ≤250 ms. Worker quiet ≤2 s p95. | 30 runs, including a delayed filesystem response. | Cancellation is checked before each listing, every 256 directory entries inside a listing, and every 1,024 observed entries. Harness latency from cancel request to scan return: median 0.52 ms, p95 0.61 ms (10 runs). With a 40 ms injected listing delay the test bound is 250 ms. Hardened code, 20 runs: median 0.41 ms, p95 0.52 ms. | Core cancellation tested. UI input-to-feedback not measured. Not verified. |
| N05 | One million entries within 256 MiB combined scanner peak. Page enumeration, 64 handles, queue depth 256, resumable progress. | Wide, deep, and Unicode trees. | Entry cap is 100,000. Results above the cap are partial. Scanner process peak resident size 8.4 MiB at 90,463 entries. At most one root descriptor plus two directory descriptors are open per scan. | Cap tested. One million entries are not supported in this slice. Not verified. |
| N06 | One mutation job per root, one journal writer, 60 s per wake, one catch-up after sleep. | Injected triggers, clock shifts, and wakes. | Not implemented. One scan per session at a time; starting a second scan supersedes the first. | Not verified. |
| N07 | No protected changes, no silent losses, no duplicate receipts. Every interrupted intent ends in a proven state or visible manual recovery. | Interrupt around each durable transition. | Fixture interruption reconcile implemented for custody moves (P6). Product Go mutation is on under DEC-SAFE-003 (session/CLI/FFI/Mac UI, fixture verification). Settings writes are single SQLite transactions; a failed save leaves the previous settings. Live owner `GOCACHE` recovery stays unverified (consented probe found no eligible entry; cache left untouched). | Fixture: `p6_reconcile` tests. Settings: `failed_save_leaves_previous_settings`, `failed_save_switches_to_memory_and_says_so`. Product fixture path: session/CLI/FFI/Mac UI move-restore tests. Live owner cache move/restore not exercised. |
| N08 | Complete scan, denial, authorize, cancel, and restore with keyboard and VoiceOver. Risk states are not distinguished by color alone. | Scripted and human walkthrough. Later Narrator and Orca. | Buttons use text labels. Every control reached in the window's sidebar and five sections has an accessibility name. The findings table is named “Findings”, and each Revoke, Remove, Move, and Restore button names the folder, exclusion, finding, or custody item it acts on, while Voice Control still answers to the visible titles. Lifecycle states are words (“Protected”, “Review only”, and so on), not colors. A VoiceOver walkthrough was not done. | Partly checked on 2 December by reading the accessibility tree of an isolated packaged instance: names present and correct, and arrow keys move through the sidebar. Tab traversal depends on the system Keyboard Navigation setting, which was not changed. The controls added for RA-8 were checked the same way: “Check Again” (button), “Exclude Class” (menu button), and “Remove class exclusion <class>, <folder>”. VoiceOver was not run, and the Menu Bar menu could not be reached by the tooling; `scripts/owner-check.sh` step 8 is the owner's VoiceOver pass. Not verified. |
| N09 | No outbound app requests during offline core flows. Default diagnostics exclude secrets, raw paths where not required, transcripts, and command lines. | Network observer and canaries. | Neither the core nor the app constructs network requests. `cargo deny` bans `reqwest`, `hyper`, `openssl-sys`, and `tokio`. Scan results include the granted root path and counts, not file contents. | Canary tests in the core, the C ABI, the Swift bridge, and the CLI. `scripts/verify-offline.sh` checks every architecture of the app and the CLI for networking imports and the app for linked network frameworks, fails if any inspection tool fails, confirms that the no-network sandbox profile is enforced on this Mac, and, given a folder, runs a scan under that profile. That shows the scan works without the network, not that it never tries. Since 2 December the script also runs the scan under an attempt-detection profile that kills the process with `SIGKILL` on its first IP connection, IP bind, or DNS lookup through `mDNSResponder`, after confirming that the profile kills `nc` and a `getaddrinfo` control; exit status 0 then means no such attempt was made. Under the same profile both XCTest bundles passed, and the packaged app ran three live sessions, none of which was killed for a network attempt (status 137). Two covered scan, class exclusion, a denied folder, revoke, and quit, including a quit during a scan, and exited with status 0. The first, in which the open panel was opened and cancelled, was ended with `SIGTERM` (status 143). Since 5 December, `verify-offline.sh --guide` and `scripts/verify-offline-ui.sh` document and seed UI flows under the kill profile without `NSOpenPanel`. Later the same day, non-interactive `--observe` paths add per-process observation during seeded CLI scans under the kill profile: `nettop` (fixed sample count, connection detail, not `-P`) plus tight `lsof -iTCP/-iUDP` polling; on this Mac the CLI was seen repeatedly with no IP sockets and nettop showed only CSV headers (no `tcp`/`udp` rows). Limits: XPC services the app uses, such as the open panel, run outside the profile; packet capture (`tcpdump`/BPF) was not run (needs elevated privileges); a clean account with networking disabled was not run; interactive packaged-app `--launch --observe` was not driven; VoiceOver, Menu Bar click, and live `NSOpenPanel` stay unverified (DEC-PROD-011). Not verified. |
| N10 | 72-hour soak. After settling, resident memory within 10% of the post-warmup baseline. No orphan jobs, monotonic FD growth, or unbounded journal. | One-minute samples. | Not run. | Not verified. |

## 11. Platform architecture

Custos is a modular monolith in the user process: a shared Rust core linked as a static library into each native app, with no daemon, helper, or IPC in this slice.

```text
SwiftUI/AppKit app (apps/macos, Swift)
  └─ CustosBridge (Swift)  ── C ABI (custos.h, ABI 1) ──┐
                                                       custos-ffi (Rust, staticlib)
                                                         └─ custos-session
                                                              ├─ custos-scan ─ custos-core
                                                              ├─ custos-store ─ SQLite 3.54.1 (bundled)
                                                              └─ custos-platform (macOS adapter)
custos-cli (Rust) ─ custos-session / custos-scan / custos-platform
```

| Module | Language | May do | Must not do |
|---|---|---|---|
| `custos-core` | Rust, `forbid(unsafe_code)` | Identifiers, totals, coverage gaps, reason codes, budgets, the name and layout rules, the finding and agent reducers, the non-executable cleanup plan, and the activity hold policy. | Perform I/O, spawn threads, or emit an executable action. |
| `custos-scan` | Rust, `forbid(unsafe_code)` | Coordinate a bounded, cancellable scan over a `ScanPlatform`: two worker threads, entry and depth budgets, identity de-duplication, progress, panic isolation per listing. | Call the operating system directly. |
| `custos-platform` | Rust; `unsafe` only in `macos::sysctl` | macOS adapter: `openat` relative to the root descriptor, `fstat`, `readdir`, `fstatat`, `statfs`, `sysctl` host facts and executable names. | Read file bytes, follow nested symlinks, cross a volume, or use private `libproc` task information as proof. Compile for a target without an adapter. |
| `custos-store` | Rust, `forbid(unsafe_code)` | Own the SQLite settings database and the one-time import of the version 1 `state.json`. | Write or delete `state.json`, follow a symlinked settings folder or database, or overwrite a database it cannot identify. |
| `custos-session` | Rust, `forbid(unsafe_code)` | Grants, exclusions, activity, scan generations and tickets, cancellation, snapshots, and plans. The shared application service for every shell. | Mutate user files. |
| `custos-ffi` | Rust; `unsafe` at the C boundary | Translate C calls into session calls and JSON responses, contain panics, validate pointers and UTF-8. | Expose any mutation, raw path action, or callback after a call has returned. |
| `custos-cli` | Rust | Read-only `custos info` and `custos scan` for headless use, scripts, and future agent integrations. | Mutate files. |
| `CustosBridge` | Swift | Own the session handle, decode responses, relay progress, reject strings containing NUL. | Interpret or bypass safety policy. |
| `Custos` app | Swift, SwiftUI, AppKit | Present grants, scans, findings, agents, activity, and settings in one window and a Menu Bar extra that share one `AppModel`. Show `NSOpenPanel`. Handle window close, reopen, and quit (REQ-UI-0006). | Read or mutate the filesystem except through the core, apart from checking whether `~/.claude` and `~/.codex` exist to offer a starting folder (REQ-MANAGE-0005). |

Disabling a future detector must cancel its jobs and must not delete recovery data. Quarantine restore, once it exists, must work after the detector that created the item is removed (F11).

Native authority stays in the platform adapter. Future privileged operations, if a requirement ever needs them, go to a separate, minimal helper process with an authenticated per-user channel (REQ-SEC-0004). None exists.

**Previous Swift-only modules, historical (commit `006f3c1`).** The 1 December 2026 Swift package had `CustosCore`, `CustosPlatformMac`, `CustosInventory`, `CustosCleanup`, `CustosSession`, and `CustosApp`. Their behavior now lives in `custos-core` (core, inventory, cleanup), `custos-platform` (platform probes and listing), `custos-scan` and `custos-session` (scanner and app state), `custos-store` (persistence), and `apps/macos` (app). The Swift package and its 12 XCTest cases were removed after their intent was ported (section 28).

## 12. Technology stack and architectural decisions

This is the approved baseline from DEC-ARCH-003. A listed technology is introduced only when a requirement needs it. “In use” means it is in the current tree and exercised by tests.

**Shared Rust core**

| Component | Technology | State on 2 December 2026 |
|---|---|---|
| Language and toolchain | Rust stable, pinned to 1.100.1 in `rust-toolchain.toml`, edition 2024 | In use. |
| Build and workspace | Cargo workspace (`Cargo.toml`, resolver 3) | In use. Seven product crates plus `benchmarks/rust-harness`. |
| Native interoperability | C ABI, header generated by cbindgen 0.29.4 (`crates/custos-ffi/include/custos.h`) | In use. `cbindgen --verify` runs in `scripts/build-core-macos.sh`. |
| Local database | SQLite 3.54.1 through rusqlite 0.43.0, `bundled` feature | In use for settings (DEC-ARCH-005). |
| Serialization | serde 1.0.229, serde_json 1.0.154 | In use for the C ABI and the legacy import. |
| Error handling | thiserror 2.0.21 | In use. anyhow is not needed yet. |
| Operating-system bindings | rustix 1.1.6 (file system), libc 0.2.191 (`sysctl`) | In use on macOS. rustix is also the planned Linux binding. |
| Command line | clap 4.6.10 | In use in `custos-cli`. |
| Testing | `cargo test`, cargo-nextest 0.9.152 | In use. |
| Benchmarking | Criterion 0.8.2 (`cargo bench -p custos-core -p custos-scan`) plus process-per-run harnesses in `benchmarks/` | In use. |
| Fuzzing | cargo-fuzz 0.13.2, libfuzzer-sys 0.4.13, nightly toolchain | In use, four targets in `fuzz/`. |
| Quality gates | rustfmt, Clippy with `-D warnings` and `unwrap_used`, `expect_used`, `panic` denied outside tests | In use. |
| Dependency security and licences | cargo-audit 0.23.0, cargo-deny 0.22.2 with `deny.toml` | In use. |
| Parallel processing | Rayon | Deferred (DEC-ARCH-006). |
| Asynchronous runtime | Tokio | Deferred; banned in `deny.toml` until a requirement needs it. |
| Hashing | BLAKE3 | Deferred until duplicate detection (REQ-CLEAN-0103). |
| Logging and diagnostics | tracing | Deferred until diagnostics are specified under N09. |
| Configuration files | TOML | Deferred; there is no configuration file. |

**macOS application**

| Component | Technology | State |
|---|---|---|
| UI | Swift 6.4.2, SwiftUI, AppKit (`NSOpenPanel`) | In use. |
| Package | Swift Package Manager in `apps/macos`, opened directly by Xcode 27.2 | In use. An Xcode project may replace it when entitlements and signing are qualified (P9). |
| Core linkage | XCFramework `CustosCoreFFI` with a universal static library and module map, built by `scripts/build-core-macos.sh` | In use. |
| Architectures | arm64 and x86_64, deployment target macOS 26.0 | Built. The x86_64 slice was launched under Rosetta only. |
| Apple framework bindings from Rust (objc2) | — | Not needed yet; the Swift layer calls Apple frameworks. |
| IOKit, Security framework, NSWorkspace, launchd/ServiceManagement, SMAppService, XPC, FSEvents | — | Not used. Each waits for its own requirement (REQ-AUTO-0001, REQ-SEC-0004, section 20). |
| Code signing, hardened runtime, notarization, DMG/PKG | — | Ad-hoc signature only. Developer ID, notarization, DMG/PKG, and update story wait for the P9 exit checklist in section 32, owner approval, and certificates. See `packaging/macos/DISTRIBUTE.md`. |

**Windows application (not started, REQ-OS-0100):** C++/WinRT, WinUI 3, XAML, Windows App SDK, windows-rs for adapters, Named Pipes with access control if IPC is ever needed, ReadDirectoryChangesW, MSVC plus Cargo, x86-64 and ARM64, Authenticode, signed MSI or EXE. A C++ consumer wraps `#include "custos.h"` in `extern "C"`.

**Linux application (not started, REQ-OS-0200):** Rust with GTK 4 and libadwaita (gtk4-rs, libadwaita-rs), rustix, D-Bus through zbus, systemd and polkit only if required, inotify, XDG specifications, Wayland and X11, DEB and RPM, AppImage where appropriate.

**Engineering tooling:** Git; GitHub once the owner creates the remote; GitHub Actions only after a billing cap is set (section 32); Instruments, Windows Performance Recorder, and perf or Valgrind for platform profiling (`sample` was used on 2 December); SBOM and signed release artifacts at P9; Markdown and rustdoc for documentation; Semantic Versioning (this tree is 0.2.0).

**Excluded:** see section 6.

Repository layout:

```text
Cargo.toml, Cargo.lock, rust-toolchain.toml, deny.toml, clippy.toml, rustfmt.toml
crates/custos-core
crates/custos-scan
crates/custos-platform
crates/custos-store
crates/custos-session
crates/custos-ffi            (include/custos.h, include/module.modulemap, cbindgen.toml)
crates/custos-cli
apps/macos                   (Package.swift, Sources/CustosBridge, Sources/Custos, Tests)
benchmarks                   (make_tree.py, run_scan_bench.py, app_probe.swift, swift-baseline, rust-harness, stage0)
fuzz                         (cargo-fuzz targets; excluded from the workspace)
scripts/build-core-macos.sh
packaging/macos              (Info.plist, package-app.sh, DISTRIBUTE.md)
docs/requirements.md
docs/platforms.md            (Windows then Linux port checklist; no adapters yet)
```

## 13. Shared platform services and module boundaries

Implemented shared behavior: file identity `(device, inode)`, storage totals, coverage gaps with machine fields and explanations, reason codes, rule version `custos.rules.v7`, scan budgets, scan tickets and generations, grant and exclusion records, a capped activity log, a SQLite settings store, the legacy import, and a plan that enables Move only for qualified Go and Homebrew fixture classes.

Not implemented, and not stubbed: policy engine for access control, job coordinator for mutation, scheduler, audit journal, recovery manifest, capability plugins, privileged helper, and background IPC.

A scan-completed result cannot cause a mutation by itself. Under DEC-SAFE-003, Go build-cache moves require an explicit Mac Move, session, CLI, or C ABI call after a fresh identity bind. Preview `executionEligible` stays false.

## 14. Resource identity, ownership, provenance, and relationships

A regular file's identity is the volume device and inode from `fstatat` with `AT_SYMLINK_NOFOLLOW`. Hard links share that identity. Unique logical and unique allocated totals count it once. Named logical totals count each directory entry.

The granted root is canonicalized once and opened with `O_DIRECTORY | O_NOFOLLOW_ANY`, so an ancestor replaced by a symlink between canonicalization and open is refused (`swapped_ancestor_of_the_canonical_root_is_refused`; review advisory A5). That descriptor is held for the whole scan. Every directory, including the root's own listing, is then opened with `openat(root, relative_path, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW_ANY | O_RESOLVE_BENEATH)`, and the opened descriptor must still have the identity recorded when its parent was listed.

- `O_NOFOLLOW_ANY` (macOS 11 and later) fails with `ELOOP` if any path component is a symbolic link.
- `O_RESOLVE_BENEATH` is enforced by the macOS 26.0 kernel (xnu-12377.1.9). It fails with `ENOTCAPABLE` if resolution would leave the root.
- The kernel rejects `O_NOFOLLOW` combined with `O_NOFOLLOW_ANY` (`EINVAL`), so only the latter is used for descent.
- An identity mismatch, an `ELOOP`, or an `ENOTCAPABLE` is a coverage gap, not a descent.

Three deterministic tests replace a listed directory, swap an intermediate component for a symlink to another folder, and craft a `..` job (`replaced_directory_is_reported_as_identity_change`, `intermediate_symlink_swap_is_refused`, `crafted_parent_traversal_cannot_escape_the_root`). This is still a read-only scope guarantee. It is not yet a mutation primitive and does not satisfy P5.

Provenance in this slice is layout evidence only: a path matched a documented Claude Code or Codex shape, or it did not. Version is unknown. Activity is one of: a matching executable name was visible, no such name was visible, or process names could not be read. “No such name” is not evidence that the files are unused.

REQ-OWN-0001, approved 5 December 2026 and not implemented, adds ownership grades for later modules: confirmed, probable, shared, unknown, and system-managed. Confirmed ownership may use a bundle identifier, publisher, code signature, team identifier, installer receipt, package-manager record, a prior observation, or supported native metadata. A folder name, a substring, a fuzzy application name, or the absence of an installed application is not confirmed ownership. None of the grades authorizes deletion. The relationships live in the Rust core and, when stored, in SQLite. They do not require a graph database. The grade model is specified in section 39. No code assigns those grades today.

## 15. Clean module requirements

| ID | Title | Behavior | Release | Status |
|---|---|---|---|---|
| REQ-CLEAN-0001 | Versioned non-destructive rules | Rules carry `custos.rules.v7` (`v1` until protected places in `v2` on 2 December 2026; `v3` on 5 December 2026 adds the Go build-cache trim detector; `v4` on 5 December 2026 adds further review-only developer directory names and Copilot CLI protected layout inventory; `v5` on 5 December 2026 adds review-only `Library/Caches` child discovery for REQ-CLEAN-0100; `v6` on 5 December 2026 adds Homebrew download-cache age-prune attribution; `v7` on 5 December 2026 enables fixture-qualified Move for Homebrew age-prune under DEC-SAFE-004/005 alongside Go). Missing evidence produces no executable action. Age, size, duplicate content, Git ignore state, and directory names cannot by themselves authorize removal. | Mac read-only alpha | Implemented in `custos-core`. Unit-tested and fuzzed. Not release-verified. |
| REQ-CLEAN-0002 | Preview honesty | Non-qualified classes stay non-executable and disposable labels are downgraded. Under DEC-SAFE-003 and DEC-SAFE-005, Go build-cache trim entries and Homebrew download-cache age-prune entries may be `verifiedDisposable` with an executable move action; `potentiallyReclaimableBytes` stays null because a move does not free space. A preview never authorizes execution by itself (`executionEligible` stays false). | Mac product path | Implemented for Go and Homebrew on fixtures; other classes unchanged. |
| REQ-CLEAN-0003 | Exclusions | The user can hide a finding path, or a prefix, from the preview. Hidden items remain in storage totals and on disk. Revoking a grant removes its exclusions. | Mac read-only alpha | Implemented. Tested for prefix and root matches, and through the app model. |
| REQ-CLEAN-0004 | Qualified external class | At least one externally produced class must pass attribution, disposal eligibility, identity-bound mutation, and recovery before any cleanup execution is enabled. | Recoverable cleanup beta | Satisfied for Go on fixtures (P4–P6 + DEC-SAFE-003), including Mac Move/custody UI. Live owner `GOCACHE` move+restore still unverified (5 December 2026 probe: no age-eligible entry). |
| REQ-CLEAN-0005 | Producer-owned retention | Where a producer already deletes its own caches, Custos does not add a second unattended purge. Claude Code's retention sweep and `claude purge`, Go's cache cleaner, and Homebrew's `brew cleanup` age prune remain the producer's own tools until a finer contract exists. Under DEC-SAFE-005, Homebrew age-prune entries may use identity-bound Move into recoverable custody (not purge) on fixtures; unattended purge stays off. | Cleanup MVP | Partial: fixture Move for Go and Homebrew; purge and live owner caches deferred. |

Protected name rules, case-insensitive with Unicode lowercasing: `.env` and `.env.*`, `credentials`, `credentials.json`, `id_rsa`, `id_ed25519`, `secrets.json`, `*.pem`, `*.p12`, plus regular files ending in `.sqlite`, `.sqlite3`, `.sqlite-wal`, `.sqlite-shm`, or `.db`. `*.key` is intentionally not a rule because it collides with unrelated files.

Protected directory names: `.git`, `.svn`, `.hg`, `.claude`, `.codex`, `.copilot`.

Review directory names: `node_modules`, `__pycache__`, `.build`, `DerivedData`, `.next`, `go-build`, `.turbo`, `.parcel-cache`, `.angular`, `.nuxt`, `.output`, `.svelte-kit`, `.pytest_cache`, `.venv`, `venv`. Ambiguous names such as `dist`, `build`, `target`, and `vendor` stay unclassified. A protected file inside a review directory is listed separately and stays protected.

Review place rule (`custos.rules.v5` onward): a directory that is an immediate child of `Library/Caches` (case-insensitive path components) is `applicationCacheDirectory`, review-only. Nested contents are absorbed into that finding except protected leaves. Name-based review directories such as `go-build` keep their existing kind when both rules could apply. Sitting under `Library/Caches` is inventory evidence only; it is not a publisher disposal contract and does not authorize move or delete.

Homebrew download-cache age-prune rule (`custos.rules.v7`, attribution from `v6`): a directory named `Homebrew` whose layout is verified (`downloads/`, `Cask/`, or a `prefix--version` child) may yield `homebrewCachePruneEntry` findings for download-named regular files or symlinks directly under that root or under `Cask/` when both mtime and ctime are older than 120 days, matching Homebrew's documented default `HOMEBREW_CLEANUP_MAX_AGE_DAYS` / `brew cleanup` age prune (pinned to Homebrew 7.0.16). Under DEC-SAFE-005, eligible findings are `verifiedDisposable` with `PlannedAction::Move` on fixtures. When eligible prune entries exist, the parent `applicationCacheDirectory` row for that Homebrew root is suppressed so the generic “no disposable subset” claim is not shown beside a producer-backed subset. `stale?` removals, unreferenced `downloads/` blobs, bootsnap, incomplete downloads, Cellar kegs, and `brew cleanup --scrub` are outside this class.

## 16. Manage module requirements

| ID | Title | Behavior | Release | Status |
|---|---|---|---|---|
| REQ-MANAGE-0001 | Claude Code passive discovery | Inside a granted folder, recognize `.claude` as project configuration or as a state home when `projects/`, `history.jsonl`, or `.credentials.json` is present. Count project directories, transcript-like `.jsonl` files, superseded names, `file-history` children, and `memory` directories. Do not open those files. | Mac read-only alpha | Implemented. Tested on synthetic trees. Not checked against a live Claude home. |
| REQ-MANAGE-0002 | Codex passive discovery | Recognize `.codex` as project configuration or as a state home when `auth.json`, `history.jsonl`, `sessions`, or `archived_sessions` is present. Do not open files. A `sessions` directory is reported as an unconfirmed layout. | Mac read-only alpha | Implemented. Tested. |
| REQ-MANAGE-0003 | Unknown activity | Absence of a process named `claude`, `codex`, or `copilot` does not mark resources abandoned. Presence of that executable name marks matching findings as an active hold and still does not identify a session. Command-line arguments are not collected. | Mac read-only alpha | Implemented. The policy is tested with an injected observation. The live probe found this test process and `launchd`, and on 2 December it observed the running `claude` executable during the app render test. |
| REQ-MANAGE-0004 | Scratchpads stay | A directory is treated as a Claude scratchpad only when the path matches `claude-<numeric uid>/<project>/<session>/scratchpad` with at least one component between the uid component and `scratchpad`. It is retained. A folder merely named `scratchpad` is not. | Mac read-only alpha | Implemented. Tested. |
| REQ-MANAGE-0005 | Grant separation | A workspace grant does not include `~/.claude`, `~/.codex`, or `~/.copilot`. The UI may offer to open a panel there if the directory exists. The user still confirms. Existence is checked. Contents are not listed until the grant. | Mac read-only alpha | Implemented in the Swift app. Not UI-tested. |
| REQ-MANAGE-0009 | Copilot CLI passive discovery | Inside a granted folder, recognize `.copilot` as Copilot CLI configuration or as a state home when `config.json`, `settings.json`, `session-store.db`, or `session-state/` is present. Count session directories under `session-state/`, `events.jsonl` files, and `checkpoints` directories by name. Do not open those files. A CLI finding does not extend to the editor or a cloud agent. | Mac read-only alpha | Implemented. Tested on synthetic trees. Grounded in the GitHub Copilot CLI configuration directory reference (read 5 December 2026). |
| REQ-MANAGE-0006 | Session lifecycle | Active, completed, resumed, forked, interrupted, and unknown sessions with stable identities. | Advanced lifecycle | Planned. |
| REQ-MANAGE-0007 | Worktrees and processes | Git worktree links, child processes, ports, and resource use, without becoming a task manager. A missing or private API yields unknown. | Advanced lifecycle | Planned. |
| REQ-MANAGE-0008 | MCP inventory | Inventory local MCP configuration without reading secrets and without claiming enforcement. | Access control | Planned. |

**Claude Code evidence read 1 December 2026** from [Claude Code directory documentation](https://code.claude.com/docs/en/claude-directory). `CLAUDE_CONFIG_DIR` relocates `~/.claude`. Transcripts live at `projects/<project>/<session>.jsonl` and can contain tool output. `file-history/` holds checkpoint snapshots. `projects/<project>/memory/` is auto memory and is not part of the ordinary age sweep. Session files under `sessions/` track running sessions. Scratchpads are not under `~/.claude`. On macOS the documented path is `/private/tmp/claude-<uid>/<project>/<session-id>/scratchpad/`, or under `CLAUDE_CODE_TMPDIR` when set. Scratchpads can hold drafts, last as long as the transcript, are not removed by `claude purge`, and the OS may clear temp files. This corrects the 30 November note that treated a scratchpad under the Claude directory as the attribution example. Scratchpads are a retained class, not a disposable class.

**Codex evidence read 1 December 2026** from [Codex advanced configuration](https://developers.openai.com/codex/config-file/config-advanced). `CODEX_HOME` defaults to `~/.codex` and commonly contains `config.toml`, `auth.json` or keychain credentials, `history.jsonl`, logs, and caches. That page does not document `sessions` or `archived_sessions`. The 30 November notes recorded those names from then-current app-server and state docs. The adapter may count them and must label the layout unconfirmed.

**Copilot CLI evidence read 5 December 2026** from [GitHub Copilot CLI configuration directory](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-config-dir-reference). `COPILOT_HOME` relocates `~/.copilot`. Documented top-level names include `config.json`, `settings.json`, `session-store.db`, and `session-state/`. Session history lives under `session-state/<session-id>/` with `events.jsonl` and workspace artifacts such as checkpoints. Contents are not read. Deleting local session-state removes resume history; synced cloud session data is separate and out of scope for this inventory.

Hooks, if added later, are untrusted observations. They are not a deletion signal. Prompt, transcript, command, environment, and MCP argument fields are dropped if a future hook is ever accepted.

## 17. Protect module requirements

Protect is deferred. It must not ship as a cloud IAM, antivirus, VPN, or EDR product.

| ID | Title | Behavior | Release |
|---|---|---|---|
| REQ-PROTECT-0001 | Access inventory | Distinguish configured, effective, and observed access for a supported client. Unknown stays unknown. | Access control |
| REQ-PROTECT-0002 | Separate authorization | An access grant never authorizes cleanup, and a cleanup grant never changes agent permissions. | Access control |
| REQ-PROTECT-0003 | Managed grants | Session-scoped, time-bounded grants that Custos created can expire and be revoked through a verified mechanism. Expiry does not claim that copied data disappeared. | Access control |
| REQ-PROTECT-0004 | Enforcement boundary | A control may be claimed only for the client, API, and failure mode that were tested. Logs and hooks alone cannot support a platform-wide block. | Managed execution |
| REQ-PROTECT-0005 | No external credentials | Cloud roles and foreign credentials are out of scope until an authorized integration exists. | Future, only with a specific design |

Possible later boundaries, none qualified: a managed child with OS restrictions, an authenticated MCP gateway for enrolled connections, Endpoint Security or a Windows minifilter or Linux Landlock for a named event set. Each needs its own entitlement, privilege, and failure evidence.

## 18. AI agent integration requirements

Initial adapters were Claude Code and Codex. Copilot CLI was added as a third passive, metadata-only layout inventory (REQ-MANAGE-0001, REQ-MANAGE-0002, REQ-MANAGE-0009). On 5 December 2026 the owner added further integration targets to the roadmap. Each remaining target stays unimplemented until its own layout, version, and capability check: Claude Desktop, ChatGPT Desktop, Cursor, Gemini CLI, Windsurf, OpenCode, Cline and Roo Code, Ollama, LM Studio, Hugging Face, MCP servers, and Docker Model Runner. Cursor, Gemini CLI, and OpenCode remain unimplemented. Agent Completion Reconciliation (REQ-AI-0016) is a rule: session completion, an old timestamp, a missing process, or a disconnected client does not authorize deletion.

| Tool | What discovery may use | What stays protected |
|---|---|---|
| Claude Code | Directory names under a granted `.claude` or Claude state root. | Transcripts, memory, credentials, settings, checkpoints, plans, history, scratchpads. |
| Codex | Directory names under a granted `.codex` or Codex home. | `auth.json`, `history.jsonl`, `config.toml`, and any session-like JSONL. |
| Copilot CLI | Directory names under a granted `.copilot` or Copilot CLI home (`COPILOT_HOME`). | `config.json`, `settings.json`, `session-store.db`, `session-state/`, checkpoints, MCP secrets, and related state. A CLI finding does not extend to the editor or cloud agent. |
| Cursor | Not in this slice. Worktrees, checkpoints, and conversations would be protected. A worktree membership would not make every file disposable. | — |
| Gemini CLI | Not in this slice. `~/.gemini/tmp` holds conversations despite the name. Chats, checkpoints, settings, and credentials would be protected. | — |
| OpenCode | Not in this slice. The database, snapshots, settings, and plugin state would be protected. A running service can outlive one client. | — |

Unsupported agents and unknown versions produce inventory gaps, not cleanup actions. The read-only `custos` CLI with `--json` output is the integration surface for scripts and agents. It cannot mutate files.

## 19. General device and operating system cleanup requirements

| ID | Requirement | Status |
|---|---|---|
| REQ-CLEAN-0100 | Application caches are review-only until a publisher contract names the disposable subset and the recovery behavior. **Extended 5 December 2026 (C01).** Discovery, classification, retention, and qualified cleanup are in scope for phase 4. Qualification still requires that contract, P4–P6, and REQ-CLEAN-0005. The current review-only developer directory names are not this cleanup. **Wave D start (5 December 2026):** metadata-only discovery classifies immediate children of `Library/Caches` as `applicationCacheDirectory` under `custos.rules.v5` (review-only, non-executable). **Wave D next (5 December 2026):** Homebrew download-cache age-prune is the first grounded publisher subset (`homebrewCachePruneEntry`). **5 December 2026 continuation:** DEC-SAFE-004 accepts P4; DEC-SAFE-005 authorizes fixture Move/restore after P5/P6 and independent review (`custos.rules.v7`). Bare `Library/Caches` children remain without a disposable contract. Live owner Homebrew cache moves stay deferred. | Partial |
| REQ-CLEAN-0101 | Uninstall leftovers require a supported owner and an install record. A leftover directory after uninstall is weak evidence. **Extended 5 December 2026 (A07, A08).** Supported uninstallation prefers an official uninstaller, then a package manager, then qualified native removal, then reconciliation. The product must not claim that every trace is gone. | Planned |
| REQ-CLEAN-0102 | Operating-system cleanup is in scope only where the OS documents the files as disposable and recovery is defined. | Deferred |
| REQ-CLEAN-0103 | Duplicate and large-file discovery may rank review items. It must not authorize deletion. **Extended 5 December 2026 (ST04, ST05).** Duplicate ranking, when built, uses metadata grouping, hard-link awareness, then an explicitly authorized BLAKE3 content hash. That hash is a separate operation from the metadata-only scan (REQ-SEC-0001, REQ-SCAN-0002). | Deferred |
| REQ-CLEAN-0104 | Local model weights are regenerable only when the rebuild cost is shown and a per-item recovery path exists. A whole-cache purge is out of the first release. **Extended 5 December 2026 (AI17–AI20, E17).** Model manifests, shared blobs, active use, and download or rebuild cost stay distinct. Prefer the producer's own model-management mechanism. | Deferred |

## 20. Native macOS, Windows, and Linux requirements

| ID | Requirement | Status |
|---|---|---|
| REQ-OS-0001 | macOS scans are metadata-first, cancellable, and bounded. Permission failure, budget, depth, identity change, and cancellation become partial coverage. | Implemented in `custos-platform` and `custos-scan`. Tested. |
| REQ-OS-0002 | Nested symlinks are not followed. A granted root that is itself a symlink may be followed once and must be labeled. Volume boundaries are not crossed. | Implemented. Tested, including intermediate symlink swaps. |
| REQ-OS-0003 | The Mac UI uses SwiftUI and system appearance, including light and dark. Empty, scanning, partial, denied, and unavailable states use text, not color alone. | Implemented. All five panes were rendered offscreen with live core data in `testModelScansThroughTheRustCoreAndEveryPaneRenders`; the release bundle's window appeared in 30 of 30 launches. Not inspected with an accessibility client. |
| REQ-OS-0004 | The shared core is portable: platform-independent crates compile for every planned desktop target, and a target without an adapter fails at build time rather than with stubbed behavior. | Implemented. `cargo check -p custos-core -p custos-scan` passes for x86_64 and aarch64 Linux and x86_64 Windows. `custos-platform` stops with a `compile_error!` on those targets. |
| REQ-OS-0100 | Windows uses a separate native shell (C++/WinRT, WinUI 3). NTFS identity, reparse points, and Cloud Files placeholders are read-only until P8. | **Deferred (Wave G / phase 9).** Order is Windows first, then Linux (DEC-PROD-003). `custos-platform` is macOS-only today and fails the build on other targets with `compile_error!` (REQ-OS-0004). No WinUI shell, Windows adapter module, or stub app is in this tree. Port checklist: [docs/platforms.md](platforms.md). |
| REQ-OS-0200 | Linux uses one named desktop and filesystem first (Rust, GTK 4, libadwaita). Bind mounts, inode identity, and Trash or same-filesystem custody are qualified before any claim of parity. The adapter should use `openat2` with `RESOLVE_NO_SYMLINKS` and `RESOLVE_BENEATH`. | **Deferred (Wave G / phase 9).** Starts after Windows lessons and P8 honesty for that OS. No GTK shell or Linux adapter is in this tree. Port checklist: [docs/platforms.md](platforms.md). |

macOS mechanisms for later work, not used now: security-scoped bookmarks if the app becomes sandboxed, FSEvents as a dirty hint plus rescan, `SMAppService` only after P7, and Endpoint Security only for a separately approved Protect release.

Windows and Linux ports follow the adapter contract in [docs/platforms.md](platforms.md). The 30 November platform matrix remains historical starting material. It is not an implementation in this tree. Do not add empty adapter modules that pretend to list directories or move files.

## 21. UI and information architecture

REQ-UI-0001. The production UI is a native Mac window. This build's sections are Overview, Cleanup, AI Agents, Activity, and Settings.

REQ-UI-0002. Recovery and Automation are omitted until they work. The cleanup screen says that no action is available.

REQ-UI-0003. Storage labels use the words logical, unique allocated, potentially reclaimable, quarantine, and observed free-space change, with the meanings in section 22.

REQ-UI-0004. A selected finding shows reason codes and an action explanation.

REQ-UI-0005. Future agent detail, when Protect exists, connects Overview → Access → Activity → Resources → Cleanup. It is not a screen now.

DEC-UX-002 records the approved visual system (`apps/macos/DESIGN.md`); DEC-UX-001 is superseded. Storage ranking, a treemap capability, application management, and Menu Bar behavior in section 39 name functions only. They do not select colors, type, logos, layout, or a menu-bar mark; the design system does. The Menu Bar label remains the stock symbol `internaldrive` in the shipping build until the DEC-UX-002 restyle lands. Finding UI-01 is the fixed Cleanup window-sizing defect. Proposal identifiers UI01–UI08 are Dock and shortcut requirements (REQ-REF-0001 and following) and are a different namespace.

REQ-UI-0006. Menu Bar lifecycle. Closing the main window leaves Custos running and reachable from its Menu Bar extra. The Menu Bar shows one status line from the shared model and offers Open Custos, Scan Selected Folder or Cancel Scan, and Quit Custos. Reopening the window from the Menu Bar, the Window menu, or the Dock shows the same model, so the selected section, grants, and scan results are preserved. Quitting while a scan runs, or while a just-cancelled scan is still finishing, cancels it through the Rust session, waits on the serial scan queue until every queued scan and its scoped worker threads have ended (at most 3 seconds), and then lets the process exit. A quit with no scan work outstanding exits at once. New scans cannot start once quitting has begun. The model records whether the scan work finished first (`workersFinished`) or the 3 seconds ran out first (`timedOut`). A time-out is never treated as proof that the workers ended; the process exits either way, and a scan that finishes after the time-out does not change the recorded outcome. Since 2 December the app delegate also writes the lifecycle to the unified log (subsystem `local.custos.macos`, category `lifecycle`, no paths): `quit requested scanning=… outstandingScanJobs=… reply=terminateLater|terminateNow`, then `quit outcome=workersFinished|timedOutWithWorkersStillRunning outstandingScanJobs=…`, then `will terminate outstandingScanJobs=…`. Read it with `log show --predicate 'subsystem == "local.custos.macos"' --start "<time>"`. **Implemented. Tested by `testQuittingDuringAScanCancelsItAndWaitsForTheWorkers`, `testQuittingRightAfterCancelStillWaitsForTheCancelledScan`, `testQuittingRightAfterRevokeStillWaitsForTheScan`, `testQuitTimeoutIsReportedAsUnconfirmedNotAsFinished` (the scan queue is held busy past a 0.3-second grace period, the reply is `timedOut`, one scan job is still outstanding, and the later completion leaves `timedOut` in place), `testQuittingWhileIdleTerminatesImmediately`, and `testStatusLineFollowsTheSharedScanLifecycle`. These tests call the same `prepareForTermination` that `applicationShouldTerminate` calls. Quitting through the real AppKit delegate while a scan was running was verified end to end on 2 December: a generated tree of 2,000 chains of 50 nested folders (100,000 entries, about 1.9 s to scan) was granted to an isolated packaged instance, Scan was pressed, and Custos › Quit Custos was chosen while it ran. The log showed `quit requested scanning=true outstandingScanJobs=1 reply=terminateLater`, then 4 ms later `quit outcome=workersFinished outstandingScanJobs=0` and `will terminate outstandingScanJobs=0`; the settings recorded `scanCancelled`, no Custos process remained, and the run exited with status 0 under the attempt-detection profile. Verified end to end on isolated packaged instances driven through their menus: closing the window kept the process alive; Window › Custos and a Dock-equivalent reopen event each reopened it with the same pane and results; Custos › Quit Custos ended the process with exit status 0; the real settings folder was unchanged. Clicking the Menu Bar item itself was not verified, because the tooling cannot see or click the system menu bar; `scripts/owner-check.sh` steps 6, 7, and 9 are the owner's pass (section 34, RA-11).** The Menu Bar label is the stock SF Symbol `internaldrive` until a visual design is approved.

The build shows host memory, model identifier, architecture, and OS version from `sysctl` when those calls succeed. Volume availability comes from `statfs` and is labeled as availability, not reclaimable space. The Settings pane shows the product version, rule set, and core interface version. A one-time settings-import notice appears in Overview.

## 22. Security, privacy, and data loss prevention

Observation, ownership, classification, activity, disposal eligibility, user authorization, native mutation capability, and the actual outcome are different facts. The UI and the plan must not collapse them.

Before any future mutation, the adapter must re-check current identity, authorized root, rule revision, user authorization, classification, provenance, activity, native capability, recovery, destination, conflicts, and limits. A path check followed by a later path-based rename does not satisfy this. If the platform cannot bind the operation to the identity, or cannot show exclusive authority over that namespace, the item stays read-only, including for a manual action. `volumesSupportsExclusiveRenaming` is a destination capability, not a source-object conditional move. Same-UID writability, a unique name, or mode `0700` is not enough.

Forbidden when a safer operation fails: generic recursive deletion, shell execution, cross-volume copy-and-delete, and unlink fallback.

A same-volume quarantine move must not be displayed as freed space.

| Display | Meaning in this product |
|---|---|
| Logical bytes | Sum of regular-file lengths. Names can count one inode twice. |
| Unique logical bytes | One length per observed device/inode. |
| Unique allocated bytes | Sum of `st_blocks * 512` for those identities. Clones, snapshots, and compression can still share physical blocks. |
| Potentially reclaimable | Null until a class is qualified. The UI says none qualified. |
| In quarantine | Not enabled. A future same-volume relocation does not by itself free payload blocks. |
| Observed free-space change | Not measured. A future value is the same `statfs` field before and after a purge, with other processes able to dominate it. |

**30 November accounting probe.** Three regular names, two unique regular identities, one symlink. By-name logical 8,421,376 bytes. Unique logical 8,404,992 bytes. Unique allocated 16,384 bytes. No files were removed. The Rust test `scan_accounts_for_links_sparse_files_and_refuses_symlink_descent` repeats the hard-link and sparse-file distinction on a smaller fixture.

Default processing is local. The app must not upload file contents, conversations, credentials, command arguments, or private paths. Optional telemetry is off and is not implemented.

Do not bypass TCC, Full Disk Access, or the App Sandbox. This build is not sandboxed. It still scans only folders the user grants, plus the host facts above. Sandbox versus unsandboxed direct distribution is undecided until P9.

The 5 December expansion adds these prohibitions, including where `mac-cleanup.sh` does otherwise. Do not write the TCC database. Do not treat `tccutil` as a bulk revoker of another application's permissions. Do not delete Keychain items in bulk, remove `com.apple.quarantine` in bulk, delete the OCSP cache as cleanup, or remove files from a signed application bundle. Do not change SIP, Gatekeeper, or transparency, motion, or Dock animation preferences as a cleanup action. Apple documents `tccutil reset` as a development reset of the calling context's privacy prompts, not as a third-party product API for editing other applications' grants (`https://developer.apple.com/documentation/xcode/resetting-access-to-protected-resources-in-macos`, read 5 December 2026). Technical Note TN2206 says a signed bundle should be treated as read-only once signed (`https://developer.apple.com/library/archive/technotes/tn2206/_index.html`, read 5 December 2026). The same note says removing files from `.lproj` directories does not by itself invalidate the signature. That narrow statement does not change the rejection of proposal C16. Custos does not remove localizations or other bundle resources.

LLM output must not approve an action, change a grant, or override a denial. No model is called.

Threats that remain even after later controls: a same-user process can alter files the user can alter; a journal is not tamper-proof against an equal user; signing does not defeat a determined same-user peer, disk corruption, or an administrator.

## 23. Permissions, authorization, and enforcement boundaries

REQ-SEC-0001. The scanner does not read file contents. Directory listing uses `openat` relative to the held root descriptor, `fstat`, `fdopendir`, `readdir`, and `fstatat`, as section 14 describes.

REQ-SEC-0002. The settings store refuses a symlinked settings folder, a symlinked or non-regular database file, and, through `SQLITE_OPEN_NOFOLLOW`, a symlink in any database path component. It refuses to open a database whose SQLite `application_id` is not `0x43757374`, whose `user_version` is newer than its schema, or that SQLite cannot read, and it leaves such a file unchanged. The legacy `state.json` is never written, and it is not imported when it is a symlink, not a regular file, larger than 16 MiB, replaced while being read, or not schema 1. Tested in `custos-store` and `custos-session`.

REQ-SEC-0003. Process discovery uses `sysctl` `KERN_PROC_ALL` and keeps only whether the executable name equals `claude` or `codex`, case-insensitively. Arguments are not stored. Because the `libc` crate has no Apple `kinfo_proc` binding, the adapter reads `p_pid` at offset 40 and `p_comm` at offset 243 of each 648-byte record. Those values were measured from the macOS 27.2 SDK headers for arm64 and x86_64. Every observation must find this process's own record with its own executable name, or the result is reported as “process names could not be read.”

REQ-SEC-0004. Future IPC, if P7 or a privileged helper requires it, uses a per-user authenticated channel, typed commands, and peer checks. It exposes no shell and no arbitrary path action.

REQ-SEC-0005. The C ABI contract (ABI 1, `crates/custos-ffi/include/custos.h`). Native shells must follow it, and the core enforces the parts it can check:

- Every string argument is a NUL-terminated UTF-8 C string. Invalid UTF-8 and missing pointers return `CUSTOS_STATUS_INVALID_ARGUMENT`. The Swift bridge rejects Swift strings that contain NUL before calling C, because C would silently truncate them.
- Every `char **out_json` receives a newly allocated string on every return path except a null `out_json`. The caller frees it exactly once with `custos_string_free`. A non-OK status carries `{"status": ..., "message": ...}`.
- `custos_session_open` returns a handle that the caller frees exactly once with `custos_session_free`. A null settings folder opens an in-memory session.
- A session may be used from several threads at once. The caller must not free it while another call on it is running.
- `custos_session_begin_scan` registers the scan and its cancel token on the calling thread. `custos_session_run_scan` performs it and calls the optional progress callback only on its own calling thread, never after it returns. `custos_session_cancel_scan` may be called from any thread.
- A Rust panic inside any entry point is caught with `catch_unwind` and returned as `CUSTOS_STATUS_PANIC` without its message. A panic inside one directory listing becomes a `workerFailed` coverage gap. The release profile keeps `panic = "unwind"` so this containment works.
- Builds must link `libiconv` and `libSystem`. The XCFramework does this through the `CustosBridge` linker settings.

REQ-SEC-0006. Unsafe code inventory. `custos-core`, `custos-scan`, `custos-store`, and `custos-session` use `#![forbid(unsafe_code)]`. The workspace denies `unsafe_code` and `unsafe_op_in_unsafe_fn` elsewhere. The only `unsafe` blocks are in three places:

- `custos-platform/src/macos/sysctl.rs`: three `sysctlbyname` and two `sysctl` calls with stack or `Vec` buffers sized by the call itself.
- `custos-platform/src/macos/attributes.rs`: one `getattrlistat` call relative to a held directory descriptor, with `FSOPT_NOFOLLOW` and a fixed 64-byte reply buffer whose length is passed to the call; the reply is parsed with bounds checks and used only if its file ID matches the listed inode. Added with F09 in `009b4bd` and covered by the third independent review; this inventory listed only two places until 2 December.
- `custos-ffi/src/lib.rs`: pointer reads and writes, `CStr::from_ptr`, `CString::from_raw`, and `Box::from_raw` on handles the core created.

Outside the shipped code, the benchmark harness (`benchmarks/rust-harness`) calls `getrusage`, and the C ABI test module (`crates/custos-ffi/src/tests.rs`) calls the exported functions. Neither is shipped. All three product modules are covered by tests run under AddressSanitizer. Any new `unsafe` needs an independent review.

There is no root helper and no Full Disk Access prompt in this build.

## 24. Background execution, scheduling, and automation

REQ-AUTO-0001. This slice has no login item, LaunchAgent, scheduled job, or timer. Closing the window leaves the app process running with no scan unless the user starts one from the Menu Bar; quitting leaves no Custos process or worker. **Implemented. Quit behavior tested (REQ-UI-0006). Not soak-tested.**

REQ-AUTO-0002. Standing consent, retention windows, pause, resume, and revocation are required before any automatic cleanup. A broader rule invalidates old consent. **Blocked (Wave F).** Depends on F06, F07, P7, and DEC-SAFE-001. Foreground-only remains (DEC-ARCH-002) until P7 passes.

REQ-AUTO-0003. The first automatic action, if the owner later approves one, is a reversible same-volume move of a qualified class. Unattended permanent purge is a separate consent and is not part of the proposed first automation release.

### Wave F / P7 gate (honest status)

Automation is documentation-gated only in this tree. No scheduler implementation is started.

| Prerequisite | Current state |
|---|---|
| DEC-ARCH-002 (foreground only) | Active. Closing the window must not start scans. Menu Bar may start a user-initiated scan while the process is still open. |
| F06 standing consent | Not implemented. No consent record names roots, rules, window, caps, action, or revocation for unattended work. |
| F07 scheduling | Not implemented. No coalescing, pause, catch-up, or idle-scan policy beyond “do not scan continuously.” |
| N06 job bounds | Not implemented. |
| P7 (does closed-app scheduling need IPC?) | Not run. Until it passes, do not add `SMAppService`, LaunchAgent, XPC helper, or any closed-app wake path. |
| DEC-SAFE-001 | Active. Purge and unattended cleanup stay off even after a class has recoverable product mutation. P7 is additionally required before unattended runs. |
| REQ-AUTO-0003 | First automation release, if ever approved, is reversible same-volume move only. Unattended permanent deletion is a separate later consent. |
| Milestone 4 | Blocked. |

Owner-blocked before Wave F can leave documentation: P7 design/run decision, standing-consent UX approval, and an explicit owner decision that unattended recoverable moves for a named class are in scope (purge still separate under DEC-SAFE-001).

Proposed trial limits from 30 November, not implemented: one producer, one rule version, regular single-link local files, at least seven days after a proven release, at most 25 items and 1 GiB of estimated unique allocation per run, then at least 30 days of recovery before a separate purge. Caps are risk limits, not proof of safety. Clock rollback defers eligibility.

## 25. Recovery, auditing, and operational reliability

REQ-REC-0001. Before the first external move, use a local SQLite journal and a per-item manifest. States: planned → intent recorded → custody confirmed → restored or separately purged, plus a visible unresolved state. The database transaction and the filesystem rename are not atomic. Reconciliation must handle both copies, neither copy, and an identity mismatch. **Fixture-complete (5 December 2026).** Disposable journal plus `reconcile_interrupted_move` cover the crash table on generated fixtures, including unresolved for both/neither copies. Not yet merged into the settings database. Product session/CLI/FFI path opens the disposable journal under `{CUSTOS_STATE_DIR}/custody-journal/` (DEC-SAFE-003).

REQ-REC-0002. Restore never overwrites. A missing original root, occupied name, or offline volume keeps custody and asks for a new empty destination. **Implemented for Go custody on session/CLI/FFI and Mac Settings restore under DEC-SAFE-003 (fixture verification). Occupied identical destination keeps custody and reports that. Live owner-cache restore not exercised (5 December 2026 probe had no eligible move).**

REQ-REC-0003. Recovery works offline and without a license. **Implemented for Go custody restore on the product fixture path under DEC-SAFE-003; works offline and without a license check. Not release-verified; live owner `GOCACHE` restore still unverified.**

REQ-REC-0004. Activity history is capped at 100 events. Clearing activity must not delete a future custody manifest. **Cap implemented and tested. No custody manifest exists.**

The 30 November crash table remains the contract for P6. **Executed on generated fixtures (5 December 2026):** interrupt after planned, after intent (before and after rename), and after custody confirmed; reconcile both copies, neither copy, and identity mismatch without losing the only remaining copy.

## 26. Performance and resource efficiency

REQ-PERF-0001. Concurrent directory listing is clamped to 2 even if a caller asks for more. The coordinator may queue up to four jobs per worker so that a worker does not idle between directories. Queued jobs are not listed concurrently, and once the scan halts for any reason (entry limit, cancellation, worker failure) a shared stop flag makes the workers skip every queued job. **Implemented. Tested with an instrumented platform that delays listing: `cancellation_and_worker_cap` (peak 2) and `queued_directories_are_not_listed_after_the_entry_limit` (at most 5 listings where the version without the stop flag listed 10; review advisory A4).**

REQ-PERF-0002. A scan stops at 100,000 recorded entries or depth 256, whichever limit is configured, and marks the result partial. The default depth is 64. **Implemented. Tested at 1 entry and depth 0.**

REQ-PERF-0003. Do not claim N01–N05 until the reference-machine protocol has raw samples. The timings in section 29 are not those claims.

REQ-PERF-0004. A performance change is accepted only with a before-and-after measurement from the process-per-run harnesses in `benchmarks/`, and both implementations must report identical counts on the same tree. **Implemented as practice on 2 December (queue depth change, section 29).**

## 27. Configuration, persistence, migration, and compatibility

`~/Library/Application Support/Custos/custos.sqlite3` stores grants, exclusions, class exclusions, activity, and a metadata table. Since 2 December 2026 the schema is version 2, which adds `class_exclusions` (`id`, `grant_id` referring to `grants` with `ON DELETE CASCADE`, or null for all folders, and the Finding Kind identifier as text). Each class is stored at most once per folder and once for all folders (`UNIQUE (grant_id, kind)` plus a partial unique index on `kind` where `grant_id` is null), and revoking a folder removes its scoped class exclusions. The folder is mode 0700 and the database 0600. SQLite creates its rollback journal with the database file's permissions, which `journal_inherits_restricted_permissions` checks at runtime. The database stores paths the user granted. It does not store file contents. The connection uses `foreign_keys`, `secure_delete`, `synchronous = FULL`, and `fullfsync`. `CUSTOS_STATE_DIR` (an absolute path) overrides the folder for tests.

| Store state | Reader behavior |
|---|---|
| No database, no `state.json` | Create an empty schema 2 database. |
| No database, valid schema 1 `state.json` | Create the database and import grants, exclusions (dropping any that refer to missing grants), and the newest 100 activity events in one transaction. Record a `settingsImported` event and show a notice once. `state.json` is left byte-for-byte unchanged. |
| No database, unusable `state.json` | Create an empty database, record `settingsImportSkipped` with the reason, show a notice once, and leave the file unchanged. |
| Schema 1 database | Upgrade in place before loading, in one exclusive transaction: create `class_exclusions` and its index, set `user_version` to 2, and record `upgraded_from_schema = 1` in `meta`. Grants, exclusions, and activity are kept (`schema_1_settings_are_upgraded_in_place_and_keep_their_data`). If the upgrade fails, the transaction rolls back, the file stays at schema 1 with its data, and the session runs in memory with the message “Custos could not upgrade its settings database from schema 1. It was left unchanged.” (`failed_upgrade_rolls_back_and_leaves_schema_1`). A Custos build that knows only schema 1 refuses a schema 2 file under the newer-schema rule below and leaves it unchanged, so going back to such a build means running it without these settings. |
| Schema 2 database | Load and save. Each save replaces the settings tables in one transaction. A class identifier this build does not recognize is kept, shown as unrecognized, and hides nothing (`a_stored_class_this_build_does_not_know_is_kept_and_hides_nothing`). |
| Newer schema, foreign `application_id`, unreadable or symlinked database or folder | Do not open it for writing and do not change it. The store checks the folder without following symlinks, opens its parent with `O_NOFOLLOW_ANY` and the folder itself with `openat(…, O_DIRECTORY | O_NOFOLLOW)`, and refuses it if its device and inode differ from the first check. It opens the database through that folder descriptor with `O_NOFOLLOW` and reads the 100-byte SQLite header from that descriptor (`application_id` at offset 68, `user_version` at offset 60). Folder and file identity are compared again after SQLite opens the file and after loading; a change refuses the database (`settings_folder_swapped_before_it_is_opened_is_refused`, `symlink_planted_before_the_header_read_is_refused`, `database_replaced_after_validation_is_refused`, `settings_folder_replaced_after_validation_is_refused`). A file without an `application_id` is examined only through a read-only connection, so SQLite never rolls back a foreign hot journal or checkpoints a foreign WAL (`foreign_database_with_a_hot_journal_is_not_touched`). The session runs in memory and says that nothing will be saved. |
| Save fails mid-session | The transaction rolls back, the previous settings stay, and the session continues in memory with a visible message. |

Migration guarantees, each tested: the import runs only when the database is new, so it is idempotent (`legacy_settings_are_imported_once_and_left_unchanged`); it is one transaction, so a failed first attempt leaves an empty database and the next launch imports again; deleting the database later makes the next launch import the untouched `state.json` again (`import_recovers_after_a_failed_attempt_and_after_database_loss`); `state.json` is opened read-only, compared by device and inode while reading, and never written, renamed, or deleted. A Swift-written schema 1 file is imported by `testVersionOneSettingsWrittenBySwiftAreImportedAndLeftUnchanged`. On the packaged app, a seeded 0.1 file in an isolated folder was imported on first launch (1 folder, 1 exclusion, 1 note), not imported again on relaunch, and kept its SHA-256.

**Status of the owner's real settings (finding MIGR-01), re-checked 2 December 2026.** The new app has not migrated the real settings: every launch of the new app used an isolated folder, and `~/Library/Application Support/Custos` contains no `custos.sqlite3`. During the baseline measurement the 0.1 Swift app was launched 31 times against the real settings location, and `state.json` was replaced at 00:34:23, during that measurement, by a 94-byte schema 1 file that holds no folders, exclusions, or activity notes. The earlier file was not backed up. Time Machine has no destination configured (`tmutil destinationinfo` reports none; the earlier note that a destination was not mounted was wrong), and there are no local snapshots (`tmutil listlocalsnapshots /`). The earlier contents therefore cannot be recovered from this Mac, and they were not reconstructed.

What the 0.1 code (`006f3c1`) shows: launch never saves. A save happens only after an action in that window, and it writes the window's whole in-memory state; it refuses to overwrite a file it could not read. Adding a folder, revoking, accepting a scan, and cancelling a scan each record an activity note; excluding, removing an exclusion, and Clear Activity do not. An empty file therefore means the last save came from Clear Activity, or from removing the last exclusion, in a window that held no folders at that moment. A window that had loaded folders could reach zero folders only through Revoke, and the notes Revoke records would then have had to be cleared. So it cannot be ruled out that folders, exclusions, and activity notes were lost; the earlier statement that only activity notes could have been lost was too strong. Which launch made the change, how, and what the file held before are unknown.

Since then, each measurement and app launch has gone through `scripts/isolated-run.sh` (section 28), which fails if the real settings folder changes. The real folder and `state.json` had the same inode, size, mode, modification time, and SHA-256 (`e29638dca683890940148faf3ddff1e03870d3230a5758fc820794775b56e673`) at the start and at the end of the hardening work. The investigation did not modify them. The first launch of the new app outside isolation will import the current empty file.

The version 1 JSON format remains documented for import only: `schemaVersion`, `grants` (`id`, `path`, `createdAt` ISO 8601), `exclusions` (`id`, `grantID`, `relativePath`), and `activity` (`id`, `at`, `kind`, `rootPath`, `summary`).

Grants are not security-scoped bookmarks. If the app is later sandboxed, bookmarks become a migration, not a silent behavior change.

Rule version is `custos.rules.v7` since 5 December 2026 (Homebrew download-cache age-prune Move enabled under DEC-SAFE-004/005 alongside Go). Version `v6` (5 December 2026) added Homebrew age-prune attribution. Version `v5` (5 December 2026) added review-only `Library/Caches` child discovery. Version `v4` (5 December 2026) added developer review-name expansion and Copilot CLI inventory. Version `v3` (5 December 2026) added the Go build-cache trim detector. Version `v2` (2 December 2026) added worktree, backup, and sync-root protections (F10). Executable classes remain Go build-cache trim and Homebrew age-prune only. A rule change that broadens cleanup invalidates future standing consent. There is no standing consent yet.

## 28. Testing and verification requirements

Tests use synthetic directories under the system temp directory. They must not read or modify the user's home, agent state, or keychain. The app and bridge tests open settings only in temp folders.

REQ-TEST-0001. Automated tests, benchmarks, launch checks, migration checks, and development experiments must not be able to change the real settings. Added after MIGR-01 and implemented on 2 December 2026:

- `.cargo/config.toml` sets `CUSTOS_TEST_ISOLATION=1` for every `cargo` test, bench, and run. With it set, the store refuses a settings folder whose path, compared without regard to letter case, contains `Library/Application Support/Custos`, after making it absolute, resolving symlinks in the part that exists, and applying `..` to the rest. The check runs before the folder is created and again on the opened folder (`isolated_runs_refuse_production_settings_folders`, `isolation_guard_resolves_case_dot_dot_and_symlinked_paths`).
- The Swift tests check that the default settings folder is never the real one while tests run (`testDefaultSettingsFolderIsNeverTheRealOneUnderTest`).
- A built app, benchmark, or migration check is launched through `scripts/isolated-run.sh COMMAND [ARGUMENTS...]`. It creates a disposable home and settings folder, sets `HOME`, `CFFIXED_USER_HOME`, `CUSTOS_STATE_DIR`, and `CUSTOS_TEST_ISOLATION`, fingerprints the real settings folder (inode, modification time, size, mode, and SHA-256 of each file) before and after, exits with status 3 if it changed, and deletes the sandbox unless `CUSTOS_KEEP_SANDBOX=1`. `HOME` alone does not move a Mac app's Application Support folder; `CFFIXED_USER_HOME` does, which was confirmed on this host.
- `benchmarks/app_probe.swift` gives every launch the same isolation and reports `realSettingsUnchanged`.

All 12 Swift test cases from 1 December 2026 were ported with the same intent:

| Swift 0.1 test | Rust or Swift test now |
|---|---|
| `testPathScopeDoesNotConfusePrefixes` | `path_scope_does_not_confuse_prefixes` |
| `testBudgetClampsWorkersAndEntries` | `budget_clamps_workers_and_entries` |
| `testUniqueBytesIgnoreExtraHardLinkNames` | `unique_bytes_ignore_extra_hard_link_names` |
| `testScratchpadShapeRequiresDocumentedAncestors` | `scratchpad_shape_requires_documented_ancestors` |
| `testPlanNeverEnablesMutationAndHonorsExclusions` | `plan_never_enables_mutation_and_honors_exclusions` |
| `testScanAccountsForLinksSparseFilesAndRefusesSymlinkDescent` | `scan_accounts_for_links_sparse_files_and_refuses_symlink_descent` |
| `testAgentLayoutsAreMetadataOnlyAndCachesStayInactionable` | `agent_layouts_are_metadata_only_and_caches_stay_inactionable` |
| `testDeniedDirectoryAndBudgetsStayPartial` | `denied_directory_and_budgets_stay_partial` |
| `testCancellationAndWorkerCap` | `cancellation_and_worker_cap` |
| `testRootSymlinkIsFollowedOnce` | `root_symlink_is_followed_once` |
| `testSettingsFilePermissionsSchemaAndSymlinkRefusal` | `settings_permissions_schema_and_symlink_refusal` (SQLite store) |
| `testActivityLogDropsOldestPastCapacity` | `activity_log_drops_oldest_past_capacity` |

Commands and results on 2 December 2026, host in section 35. The results are for the RA-8 and alpha follow-up code (commits `554f2eb` to `af2e6a8`) unless a row says otherwise. The results for the hardening code before it are kept in section 38:

| Check | Command | Result |
|---|---|---|
| Rust tests | `cargo nextest run --workspace` (also `cargo test --workspace`) | 120 passed, 0 failed (core 37, platform 15, scan 14, store 25, session 19, ffi 6, cli 4). |
| Rust tests under AddressSanitizer | `RUSTFLAGS=-Zsanitizer=address cargo +nightly test -Zbuild-std --target aarch64-apple-darwin -p custos-core -p custos-scan -p custos-platform -p custos-store -p custos-session -p custos-ffi -p custos-cli` | 118 passed across all seven product crates, then the session crate again with the 119th test (19 passed); no sanitizer report. The earlier result of 95 had three tests fewer than the 98 of that day because the command never named `-p custos-cli`; the same six-package list goes back to the first ASan run, and the CLI tests pass under ASan. After the fourth review's fixes (`e240e44`), the changed crates were run again: core 37, platform 15, and scan 14 passed, no sanitizer report. |
| Swift bridge and app tests | `swift test` in `apps/macos` | 20 passed (7 bridge; 13 app: the 11 listed in section 38 for the hardening code, plus `testClassExclusionHidesOnlyThePreviewAndSurvivesRelaunch` and `testPreviewFreshnessFollowsTheFolderAndExclusionsWithoutRescanning`). |
| Swift tests under sanitizers | `swift test --sanitize=address`, `swift test --sanitize=thread` | 20 passed in each on `842e647`, no sanitizer report. Not repeated after `d64735d`, which changes only the status-line text and its test. |
| Fuzzing | `cargo +nightly fuzz run -O <target> -- -max_total_time=<s>` in `fuzz/` | After RA-8, `reducers` (class exclusions drawn from the input; asserts kept findings unchanged and nothing executable) ran 130,477 inputs in 45 s with no crash or artifact. The other targets' inputs did not change; their earlier results are in section 38. The root-access change (`1b45836`) does not reach this target, which passes no root state. |
| App checks end to end, RA-8 and RA-11 | Packaged app started through `scripts/isolated-run.sh` with `CUSTOS_STATE_DIR` pointing at a disposable settings folder seeded with grants, under the attempt-detection profile, driven through its window, app menu, and accessibility interface | Cleanup showed “Matches the scan from …” with the not-watched disclosure; Exclude Class › Package and build folders in This Folder removed `node_modules` from the preview without a rescan (“3 shown, 0 excluded by item, 1 by class”) while Overview still reported 99,069 visited entries; a mode-000 folder showed Partial with system code 13 in Overview and “Partial … which did not cover everything” in Cleanup; Revoke removed it and kept the folder-scoped class exclusion of the other folder; a quit during a 100,000-entry scan logged `terminateLater`, `workersFinished`, then `will terminate` with zero scan jobs (REQ-UI-0006). The settings afterwards held one grant, one class exclusion (`packageOrBuildDirectory` for that grant), and matching activity. Each run exited with status 0; the real settings fingerprint was unchanged. The system menu bar and the open panel were not reachable by the tooling. |
| Live agent folders (RA-5) | `custos scan ~/.claude --json` and `custos scan ~/.codex --json` (release CLI) under a profile that kills the process on any regular-file content read, any write, or any network use inside those folders, with isolated settings; output reduced to aggregates in the session scratchpad (mode 0600) | Both exited 0 (0.20 s and 0.27 s). The same profile killed a content read, a write, and a network attempt in controls, and allowed listing and `stat`. Results in section 34. |
| Owner check | `./scripts/owner-check.sh` | Before launching, it runs the two network controls of the offline check under the kill profile and reports a clean exit as no IP connection, IP bind, or DNS lookup by the Custos process only if both were killed; it says that the folder picker's separate process is not covered (fourth review, A3). The controls were killed on this Mac (status 137 each; `/usr/bin/true` exited 0). The owner's first three runs on 2 December were stopped with Ctrl-C before any step was recorded (no grants, scans, or activity; the folder picker never opened in the third), and Ctrl-C had also skipped the evidence and left the test folder locked. Since `Keep owner check evidence after Ctrl-C`, a SIGINT sent to the script's process group still prints the evidence, checks the real settings, reports the early stop as FAIL, skips the questions, and unlocks the folder; a normal quit still passes the network, settings, and lifecycle checks. Run again without an owner on the package built from `af2e6a8`: both controls killed, the real settings unchanged, exit 0 reported as no IP connection, bind, or DNS lookup by the Custos process, both lifecycle lines found with zero outstanding scan workers, the five step checks reported as FAIL, exit 1. Earlier, also without an owner: with no steps done it reports each step as FAIL and exits 1; its queries return the expected values on a settings copy seeded with the outcome the steps should produce. In the owner's fourth run the open panel never appeared after Choose Folder: a sample showed the main thread waiting in `-[NSSavePanel _initBridgeAndStuff]`. It hung the same way without the kill profile, and the panel opened (`-[NSSavePanel runModal]`) when Custos was started from a terminal with only `CUSTOS_STATE_DIR` set, so the home redirect (`HOME` and `CFFIXED_USER_HOME`) in `isolated-run.sh` causes it. The check now runs `isolated-run.sh` with `CUSTOS_KEEP_HOME=1`, which keeps the throwaway settings folder, `CUSTOS_TEST_ISOLATION`, and the before-and-after check of the real settings folder but drops the home redirect. It refuses to start while another Custos runs and points the owner to the Menu Bar item instead of the Dock, because opening Custos from the Dock after the hang started a copy that used the real settings. Its DNS control is now an `nc` lookup of a `.invalid` name instead of Python, whose kill opened a crash dialog: status 137 under the full profile, 1 with only the IP rules or without a sandbox. The owner's fifth run, the first with this launch, started Custos with empty settings that recorded `legacy_import` as `absent`, so the real `state.json` was not read, and the app stayed responsive (main thread idle in its event loop, no hang report). The owner could not do the steps and left the check on 2 December, so no step was recorded and no person has opened the panel under this launch. RA-3, the person-driven open panel pass of RA-7, and the Menu Bar click of RA-11 remain unverified; on 5 December 2026 the owner waived further personal runs (DEC-PROD-011). |
| App lifecycle end to end (hardening code) | Packaged app started through `scripts/isolated-run.sh`, seeded with a 0.1 `state.json`, driven through its window and app menus | Settings imported once and not again on relaunch; `state.json` SHA-256 unchanged; scan of 90,463 entries; window size stayed within the display on the Cleanup pane; window close kept the process alive; Window › Custos and a Dock-equivalent reopen event restored the same pane and results; Custos › Quit Custos ended the process with status 0; real settings unchanged. The Menu Bar item itself was not clicked. |
| Offline check | `./scripts/verify-offline.sh <tree>` after `./packaging/macos/package-app.sh` and `cargo build --release -p custos-cli`; `./scripts/verify-offline.sh --observe <tree>`; `./scripts/verify-offline.sh --guide`; `./scripts/verify-offline-ui.sh [--observe]` | No networking imports in the app (arm64, x86_64) or the CLI (arm64); no network framework linked; the no-network sandbox profile is enforced; a scan of the given tree completed under it; the attempt-detection profile killed both controls (`nc` to 127.0.0.1 port 9 and a `getaddrinfo` lookup), and the scan under it exited 0. With stand-in failing `nm`, `otool`, or `lipo`, and when run inside the sandbox, the script reports FAIL (hardening code). On 5 December 2026, `--observe` on a disposable tree and `verify-offline-ui.sh --observe` under the kill profile recorded concurrent `nettop` (fixed `-L` samples, connection detail, not `-P`) and `lsof -iTCP/-iUDP` polls: CLI pids were seen (32 and 4 samples) with empty IP-socket logs and nettop headers only (no `tcp`/`udp` rows). Evidence under `build/offline-ui/`. `--guide` and the UI script still cover seeded UI-flow guidance without `NSOpenPanel` and list DEC-PROD-011 gaps. Not run: packet capture (`tcpdump` needs BPF/`sudo`), clean account with networking disabled, interactive `--launch --observe` app session. |
| Real settings fingerprint | `stat` and `shasum -a 256` of `~/Library/Application Support/Custos` | Identical at the start and end of the hardening work and after every RA-8, RA-5, and memory run (`e29638dc…`, section 27). |
| Lint and format | `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `shellcheck scripts/owner-check.sh` | Clean. |
| Header drift | `cbindgen --config cbindgen.toml --crate custos-ffi --output include/custos.h --verify` in `crates/custos-ffi` | Up to date. The header also compiles, included from a C file, with `clang -std=c11 -Wall -Wextra -Werror -pedantic`. |
| Dependencies | `cargo deny --all-features check`, `cargo audit` | Advisories, bans, licences, and sources pass. No RustSec advisory among 94 locked crates. Run on the hardening code; `Cargo.lock` and every `Cargo.toml` are unchanged since, and the checks were not repeated because `cargo audit` downloads the advisory database. |
| Portability | `cargo check -p custos-core -p custos-scan --target <t>` for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | Pass, including the RA-8 code. |

Still required before the corresponding claim: packet capture, cold-cache runs (needs `sudo purge`), N01–N10 on reference hardware, P2 load protocol, P3 shared-block peers / snapshots / placeholders, P7–P10, a native Intel Mac, macOS 26.0, and a clean-machine install. P4–P6 passed for Go on fixtures (DEC-SAFE-002/003); Mac Move and Settings custody/restore UI are implemented under DEC-SAFE-003 with fixture verification. A live move+restore of the owner's real `GOCACHE` stays unverified (5 December 2026 consented probe: layout OK, no `go` process, zero age-eligible entries, no mutation); purge and unattended cleanup stay off. VoiceOver, a live `NSOpenPanel` grant/revoke, and a Menu Bar item click stay unverified and are not demanded of the owner (DEC-PROD-011); they must not be claimed as verified.

## 29. Technical feasibility, PoC results, and outstanding validation

### Executed probes, 30 November 2026 (historical)

Host reported macOS 27.2 (26B123), Darwin arm64, Swift 6.4.2, Clang 21.0.0, Go 1.27.3. The temp root was APFS. Hardware model and RAM were not available to that runner. Rust was not on `PATH`. No toolchain was installed. The fixture and build caches were about 106 MiB outside the project directory. No customer data, privileged operation, or deletion was used.

| Probe | Result | Limit of the claim |
|---|---|---|
| Swift/C boundary | Optimized Swift binary linked a C object, printed `C ABI sum 13`, and instantiated a SwiftUI view type. | A scalar call compiles. Rendering, accessibility, cancellation, and packaging were not tested. |
| Metadata walk | Both walkers printed `5120 0` on all 22 invocations including warmups. Median 19.44 ms Swift/Foundation and 13.97 ms Go/WalkDir. | One warm empty tree. No language ranking. |
| Accounting | 8,421,376 logical bytes by name, 8,404,992 unique logical, 16,384 unique allocated. | No clones, snapshots, or free-space delta. |

Swift timings in milliseconds, sample order: 29.36, 22.00, 21.67, 19.45, 19.16, 19.50, 19.14, 19.43, 18.84, 19.23.

Go timings: 18.14, 16.74, 15.78, 14.78, 13.76, 12.51, 14.19, 13.51, 13.75, 13.29.

Darwin peak RSS, five short-lived processes, bytes. Swift median 7,815,168. Go median 7,553,024. These are not idle UI measurements.

Reproduce from `benchmarks/stage0/` with a new directory `mktemp -d /private/tmp/custos-discovery.XXXXXXXX`, using the installed Swift and Go toolchains and no network module downloads. The measurement driver refuses to run unless its working directory is that temp folder.

### Migration measurements, 2 December 2026

Host: Mac16,5, 48 GiB, macOS 27.2.1 (26B131), arm64, APFS internal SSD, warm caches, AC power. Rust 1.100.1, Swift 6.4.2, Xcode 27.2. The Swift baseline is commit `006f3c1`, built with `benchmarks/swift-baseline/build.sh` (`-O -wmo`). The Rust side is `benchmarks/rust-harness` in release mode with fat LTO. Each sample is a separate process that runs the full scan pipeline (root preparation, listing, reducers, process probe, volume reading). The driver is `benchmarks/run_scan_bench.py`, with 1 warm-up and 10 measured runs per implementation in alternating order. The synthetic tree comes from `python3 benchmarks/make_tree.py <new folder>` (70 projects, 90,463 entries including hard links, a sparse file, a symlink, and agent layouts).

| Tree | Metric | Swift 0.1 | Rust 0.2 |
|---|---|---|---|
| Synthetic, 90,463 entries | Wall median / p95 | 724.6 / 770.8 ms | 149.0 / 170.6 ms |
| | CPU median (user + system) | 1,017 ms | 341 ms |
| | Peak resident median | 14.35 MiB | 8.39 MiB |
| | Results | 90,463 visited, 283 findings | identical |
| `/System/Library/Frameworks`, 42,513 entries | Wall median / p95 | 262.0 / 280.3 ms | 207.3 / 225.0 ms |
| | CPU median | 556 ms | 452 ms |
| | Peak resident median | 13.29 MiB | 7.57 MiB |
| | Results | 42,513 visited, 18 findings | identical |
| Synthetic, cancel after 20 ms | Cancel-to-return median / p95 | 0.79 / 0.97 ms | 0.52 / 0.61 ms |
| | Peak resident median | 9.95 MiB | 5.09 MiB |

Profiling note. The first Rust version, without a job queue, took 251 ms median against Swift's 229 ms on the frameworks tree in an earlier run of the same session. That tree is directory-heavy, with 15,716 directories. A C timing test showed that opening those directories costs the same with `O_NOFOLLOW`, `O_NOFOLLOW_ANY`, or `O_NOFOLLOW_ANY | O_RESOLVE_BENEATH`: about 113 ms in every case. So the stricter flags are not the cost. A `sample` profile of 40 repeated scans showed the time in `openat`, `fstatat`, `getdirentries64`, and threads waiting on semaphores, with Custos code in about 29 samples. Queueing up to four jobs per worker removed the idle gaps; listing concurrency stays at two. The table above is after that change. Absolute times varied between runs in the same session; the frameworks Swift median was 229 ms in one run and 262 ms in another.

App launch and idle, measured with `benchmarks/app_probe.swift`. The probe starts the binary and polls the public window list until the app's first on-screen window appears; it needs no screen-recording permission. It reads footprint and CPU with `proc_pid_rusage`. Each app had 30 launches, then 10 s of settling and a 60 s idle window.

| Metric | Swift 0.1 (arm64) | Rust core 0.2 (universal) |
|---|---|---|
| Launch-to-window median / p95 | 254.7 / 291.8 ms | 260.3 / 304.7 ms |
| First launch in the series | 651 ms | 302 ms |
| Physical footprint during idle | 25.5 → 28.5 MiB | 26.4 → 27.3 MiB |
| Resident size during idle | 98.4 → 105.0 MiB | 103.7 → 109.5 MiB |
| Idle CPU over 60 s | 0.57% of one core | 0.24% of one core |
| Executable size | 1.27 MB (arm64 only) | 8.35 MB (arm64 and x86_64) |

Criterion micro-benchmarks (`cargo bench -p custos-core -p custos-scan`): the finding and agent reducers plus the plan take 6.82 ms for 87,900 synthetic entries, and a full metadata scan of a generated 20,000-file tree takes 16.55 ms (mean estimates).

The launch and idle difference is within what one host and one trace can show; the window is SwiftUI in both. The x86_64 slice launched under Rosetta in 3 of 3 attempts. These results are not the reference-machine protocol (REQ-PERF-0003).

### Read-only alpha measurements, 2 December 2026 (RA-10)

Same host and harnesses as above, on the hardened code (after the APFS sharing read was added), with 1 warm-up and 20 measured runs per tree. Each launch and scan ran with an isolated home and settings folder. The raw samples were kept outside the repository and are not part of this record.

| Tree | Wall median / p95 | CPU median | Peak resident median | Results |
|---|---|---|---|---|
| Synthetic, 90,463 entries | 183.95 / 200.41 ms | 410 ms | 8.36 MiB | 90,463 visited, 283 findings, all 20 complete |
| `/System/Library/Frameworks`, 42,513 entries | 294.36 / 315.36 ms | 625 ms | 7.52 MiB | 42,513 visited, 18 findings, all 20 complete |
| Synthetic, cancel after 20 ms | Cancel-to-return 0.41 / 0.52 ms | 50 ms | 4.91 MiB | All 20 cancelled |

Each non-empty regular file now gets one `getattrlistat` call for APFS sharing (F09). An interleaved comparison of the same code with and without that call, with identical counts on each tree, gave 296.5 against 240.7 ms wall and 629 against 515 ms CPU on the frameworks tree (25,559 regular files), and 160.5 against 144.9 ms wall and 365 against 332 ms CPU on the synthetic tree (6,515 non-empty regular files). That is about 2.2–2.4 µs of wall time per file. Absolute times again varied between series with the same code: the synthetic tree took 160.5 ms median in the comparison and 184.0 ms in the 20-run series.

App launch and idle, 30 launches through `benchmarks/app_probe.swift`: launch-to-window median 264.1 ms, p95 281.6 ms, first launch 740.3 ms, no window failures. Idle after 10 s of settling, over 60 s: physical footprint 26.72 → 26.66 MiB, resident 106.16 → 106.19 MiB, CPU 0.036% of one core. The probe reported `realSettingsUnchanged: true`.

Resident memory investigation (finding MEM-01), same host, no elevated privileges, each app launched with isolated settings and sampled after 12 s of settling with `ps -o rss`, `footprint`, `vmmap --summary`, and `heap`:

| Sample | Resident (`ps`) | Footprint | Notes |
|---|---|---|---|
| Custos, empty settings, 3 launches | 105.7, 106.5, 105.6 MiB | 26, 27, 27 MB | |
| Minimal SwiftUI app (`Window` plus `MenuBarExtra`, no Custos code), 3 launches | 87.5, 101.1, 89.5 MiB | 17, 22, 17 MB | Built in the session scratchpad with `swiftc -O`, ad-hoc signed. |
| Custos with one granted folder, before a scan | 109.5 MiB | 29 MB | |
| The same instance 14 s after a 99,069-entry scan | 117.9 MiB | 31 MB | The kept result holds findings and totals, not the entry catalog. |

`vmmap` put the dirty part of Custos at about 31 MB and the rest of the resident size in clean pages of system frameworks from the dyld shared cache (`__TEXT` 651.9 MB resident across the cache, `__LINKEDIT`, `__OBJC_RO`, `__AUTH_CONST`, `__DATA_CONST`); `ps` counts only the pages mapped into this process, but those pages are shared with other apps and reclaimable. Custos's own executable has 2.9 MB of `__TEXT` per architecture, including the statically linked Rust core. Its default malloc zone held 15.9 MB in 102,791 allocations against 8.9 MB in 58,966 for the minimal app; the difference is spread over SF Symbol path data (2,505 `SVGPathCommand` against 1,063), Objective-C method caches for the AppKit table and outline classes (1.41 MB against 0.86 MB), SwiftUI property lists, and about 2.4 MB more non-object allocations, which include the Rust core's. Conclusion: about 88–101 MiB of the resident size is the floor of a SwiftUI window app with a menu bar extra on this macOS, and Custos adds roughly 5–18 MiB resident and 5–10 MB of footprint. The minimal app itself exceeded 100 MiB in one of its three launches, so trimming Custos's own code and data cannot by itself make the 100 MiB resident limit reliable. The finding stays open and N02 is unchanged; whether N02 should be measured as footprint instead is an owner decision.

Not run: 20 cold-cache runs, because flushing the cache needs `sudo purge`, which only the owner can run; the reference machine (8 GiB Apple silicon, macOS 26.0), which is not available; and a fresh Swift 0.1 comparison, because rebuilding the baseline needs a second copy of the repository history, which the standing rules do not allow. These results are not the reference-machine protocol (REQ-PERF-0003).

Warm-only re-runs without elevated privileges use `benchmarks/run_scan_bench.py --rust` and the protocol in `benchmarks/README.md`. That harness labels its output as warm and refuses to imply cold-cache or reference-hardware compliance. Cold samples stay blocked on owner `sudo purge`; RA-10 and P10 stay incomplete until reference hardware is available.

### Validation map

| ID | Question | Status | Gates |
|---|---|---|---|
| P1 | Does the shared Rust core keep behavior parity, safety, performance, and portability behind the native Mac UI? | **Partially run, 2 December 2026.** Parity: identical results with Swift 0.1 on two trees. Safety: the tests, sanitizer runs, fuzzing, and C ABI contract in sections 23 and 28. Performance: section 29 tables. Portability: compile checks for Linux and Windows targets. Not run: a Windows or Linux adapter and shell, reference hardware, a native Intel Mac, macOS 26.0. Superseded wording (1 December): “Does a shared core earn its cost? Not run. DEC-ARCH-001 accepts Swift for the Mac slice without it.” | Windows and Linux shells consume the same core before release (P8). |
| P2 | Can the native UI and boundary stay usable under load? | **Not run as a load protocol.** The window appeared in 30 of 30 launches, all panes rendered offscreen with live data, and scans run off the main thread. Large finding-table interaction, cancel/quit under load, VoiceOver under load, and input latency were not measured. No claim that the native UI stays usable under load. | Read-only alpha UX. |
| P3 | Which bytes can be accounted for? | **Partial; gaps unchanged.** Hard-link, sparse-file, APFS clone (`cp -c`), and transparent-compression tests; APFS private size and the may-share-blocks flag per file (F09). Which files share the blocks, snapshot usage, and online-only placeholders were not tested. Do not claim reclaimable bytes or peer shared-block attribution. | Any reclaimable-byte claim. |
| P4 | Can an external class be attributed and shown to be disposable? | **Passed for Go (DEC-SAFE-002) and Homebrew age-prune (DEC-SAFE-004, 5 December 2026).** Homebrew: publisher contract, metadata detector, fixture + `prune?` parity script in tree; active-use gate and full `brew cleanup -n` automation remain honesty gaps (section 34). Bare `Library/Caches` children still have no disposable contract. Product execution: Go under DEC-SAFE-003; Homebrew under DEC-SAFE-005 after independent review. | Any cleanup execution. |
| P5 | Can a move and restore bind to the intended item? | **Passed on generated fixtures for Go and Homebrew (5 December 2026).** Shared `renameatx_np` custody primitives and disposable journal. Go product path under DEC-SAFE-003; Homebrew fixture session move/restore/identity-skip under the DEC-SAFE-005 path. Live owner caches deferred. | F04 product mutation and any live cleanup. |
| P6 | Can interruption be reconciled without losing the only copy? | **Passed on generated fixtures (5 December 2026).** Crash-table reconcile shared by Go and Homebrew custody moves. Product session open reconciles the disposable journal. | F04/F05 product mutation; live cleanup. |
| P7 | Does closed-app scheduling need IPC? | **Not run (Wave F).** Foreground-only (DEC-ARCH-002) until it passes. F06/F07/REQ-AUTO-0002/N06 are blocked; no scheduler code. | F06, F07, automation, milestone 4. |
| P8 | Are platform fallbacks honest? | **Not run (Wave G).** `custos-platform` is macOS-only and `compile_error!`s elsewhere. No Windows or Linux adapter or shell. Checklist in `docs/platforms.md`. | Windows then Linux releases (REQ-OS-0100, REQ-OS-0200). |
| P9 | Can the exact release be installed and updated? | **Not run (Wave E).** Local ad-hoc signature only (`packaging/macos/package-app.sh`). Not Developer ID signed, not notarized, no DMG/PKG, no update channel. Exit checklist in section 32; blockers in `packaging/macos/DISTRIBUTE.md`. | Public or paid distribution, milestone 5. |
| P10 | Can the product stay inside N01–N10? | Not run on reference hardware. | Performance claims and commercial Mac release. |

P5 and P6 may be run later on generated fixtures only. They do not authorize permanent deletion, live hooks, service registration, elevated privileges, signing-account access, or host configuration changes.

## 30. MVP scope and release acceptance criteria

The Mac cleanup MVP is not this build. This build continues milestone 1 on the new architecture.

| Milestone | Exit criteria | State on 5 December 2026 |
|---|---|---|
| 1. Read-only alpha | Two versioned discovery adapters, chosen roots, explanations, cancellation, storage labels, offline launch, F01–F03, F09, F10, and F12 on the tested Macs, plus a human accessibility pass. | In progress. Adapters, labels, cancellation, and explanations exist in the Rust core with tests, and the Swift app uses them. F03 class exclusion and preview freshness are done, and the live agent-folder check passed. Open: F02 ownership and resume evidence (moved to P4), offline packet capture / clean account, RA-10 cold/reference runs, and a second Mac. VoiceOver, open panel, and Menu Bar click remain unverified under DEC-PROD-011 and are not an engineering blocker. Seeded UI flows under network-kill without `NSOpenPanel` are documented in `scripts/verify-offline.sh --guide` and `scripts/verify-offline-ui.sh`. Non-interactive CLI `nettop`+`lsof` observation under the kill profile was recorded on 5 December 2026; it does not replace packet capture or a clean account. |
| 2. Classification and planning | Ownership relationships, protected/active/retained/disposable/unknown states, versioned rules, exclusions, and at least one external class with a documented disposal contract. | Passed for the Go build-cache trim class on fixtures (DEC-SAFE-002 / DEC-SAFE-003). Rules, exclusions, and disposable labeling for that class are in tree. Other classes remain non-executable. Purge stays off. |
| 3. Recoverable cleanup beta | P5 and P6, one-time authorization, quarantine, non-overwriting restore, interruption recovery, and an independent safety review. | Fixture-complete for Go (P5/P6 + independent review + DEC-SAFE-003), including Mac Move UI and Settings custody/restore. Live owner `GOCACHE` move+restore still unverified (5 December 2026 consented probe: no age-eligible entry; no mutation); purge/unattended still off (DEC-SAFE-001). |
| 4. Smart automation | Standing authorization, retention, bounded scheduling, pause, and revocation. Automatic cleanup only for classes that passed milestone 3. | **Blocked (Wave F).** Needs F06, F07, P7, N06, and DEC-SAFE-001. Foreground-only remains (DEC-ARCH-002). No scheduler implementation. Purge/unattended permanent deletion stay off. |
| 5. Commercial Mac MVP | The qualified subset in section 39 under "First commercial macOS MVP", plus native UX for that subset, N01–N10, a signed and notarized artifact, license and privacy materials, install/uninstall/update, recovery across license states, and owner approval of the exact bytes. Advanced automation, comprehensive service management, advanced permission governance, and Windows or Linux applications are not required for this milestone. | **Blocked (Wave E).** Fixture Go path and Mac Move UI exist. P9 exit checklist is documented in section 32; current packaging is ad-hoc only. Blocked on owner approval, Apple Developer Program / Developer ID certificates, notarization credentials, DMG/PKG and update-story decisions, license/privacy materials, N01–N10 on reference hardware, and live owner `GOCACHE` verification (still unverified after the 5 December 2026 no-eligible probe). |

A public announcement, a price, or a download site must not describe mutation, automation, multi-OS support, uninstallation, duplicate cleanup, or permission management as available.

The 5 December commercial direction is recorded in section 39. Milestone 1 remains open for RA-1 packet capture / clean account and RA-10 cold/reference runs. Milestones 2 and 3 match DEC-SAFE-002/003 (fixture Go path authorized; live owner `GOCACHE` move+restore still unverified after the no-eligible probe; purge off).

## 31. Post-MVP and future release requirements

Practical order, based on dependencies rather than a fixed calendar:

1. Finish the read-only Mac alpha and run P3 gaps that affect labels.
2. Run P4 against a synthetic external class. If none qualifies, keep the product read-only and reopen the commercial case.
3. Run P5 and P6, then the recoverable beta.
4. Only then automation (P7) and commercial distribution (P9, P10).
5. Advanced lifecycle: sessions, worktrees, processes, models, application leftovers.
6. Protect: access inventory, managed grants, then managed execution as separate qualified controls.
7. Windows, then one Linux desktop, each with P8, on the same Rust core.
8. Optional account or team features only after a separate demand test. Signing out must leave scan and restore working.

| ID | Future requirement | Depends on | Phase |
|---|---|---|---|
| REQ-MANAGE-0006 | Session lifecycle | P4 | Advanced lifecycle |
| REQ-MANAGE-0007 | Worktrees, processes, ports | Supported APIs only | Advanced lifecycle |
| REQ-MANAGE-0008 | MCP inventory | Secret-free parser | Access control |
| REQ-PROTECT-0001 | Access inventory | A named client contract | Access control |
| REQ-PROTECT-0003 | Expiring managed grants | A real revocation mechanism | Access control |
| REQ-PROTECT-0004 | Tested enforcement claims | Entitlements and failure tests | Managed execution |
| REQ-CLEAN-0102 | OS cleanup | An OS disposal contract | Later cleanup |
| REQ-OS-0100 | Windows native app | P8 and Mac retention | Windows |
| REQ-OS-0200 | Linux native app | P8 and a named distro | Linux |
| REQ-COM-0002 | Optional account | Separate privacy decision. Offline restore remains. | Future |

## 32. Development, build, packaging, CI/CD, and distribution

Toolchains: Rust from rustup, pinned to 1.100.1 by `rust-toolchain.toml` (installed per user under `~/.cargo` and `~/.rustup`; the shell profile was not changed), a nightly toolchain only for fuzzing and sanitizers, Xcode 27.2 with Swift 6.4.2, and cbindgen, cargo-nextest, cargo-deny, cargo-audit, and cargo-fuzz installed with `cargo install --locked`.

Local commands run on 2 December 2026:

- `cargo nextest run --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check` — results in section 28.
- `./scripts/build-core-macos.sh [release|debug] [host|universal]` — builds `custos-ffi` with `MACOSX_DEPLOYMENT_TARGET=26.0`, checks the header with cbindgen, creates a universal static library with `lipo`, and writes `apps/macos/Frameworks/CustosCoreFFI.xcframework`.
- `swift test` in `apps/macos` (after the script).
- `./packaging/macos/package-app.sh` — universal release core and app, bundle ID `local.custos.macos`, version 0.2.0, minimum OS 26.0, ad-hoc signature. `codesign --verify --strict` passes. Not notarized. `TeamIdentifier` is unset. The binary links only system libraries and frameworks (SwiftUI, AppKit, Foundation, libSystem, libiconv, libobjc, Swift runtime libraries) and exports the 17 `custos_*` functions declared in `custos.h`. See `packaging/macos/DISTRIBUTE.md` for what that script does and does not claim.

CI is not configured. The owner created the local Git repository with the 0.1 baseline commit `006f3c1`; no remote exists. When a remote and billing cap exist, CI should run, on macOS with pinned tools: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo nextest run`, `cargo deny check`, `cargo audit`, `cbindgen --verify`, `scripts/build-core-macos.sh release universal`, and `swift test`. A Linux job can check the portable crates cheaply. Keep signing secrets out of pull requests and treat a safety-test failure as a release block. GitHub-hosted macOS minutes were listed at $0.062 per minute on 30 November 2026. Do not enable hosted jobs until a billing cap is set.

### P9 exit checklist (Wave E / commercial Mac distribution)

P9 asks whether the exact release can be installed and updated. **Current state: not run.** Packaging is local ad-hoc only. No Developer ID secrets, notarization credentials, or pretend-success signing scripts are in this repository.

| Exit item | Required for P9 | Current state |
|---|---|---|
| Developer ID Application signing | Yes | Blocked. Needs owner approval and Apple Developer Program / Developer ID certificate material. Not stored in this tree. |
| Hardened runtime entitlements as required for the chosen distribution shape | Yes | Not configured for distribution. Ad-hoc local open only. |
| Notarization and staple of the exact bytes | Yes | Not done. Blocked on signing identity and owner approval. |
| Distributable DMG and/or PKG of the notarized artifact | Yes | Not built. `package-app.sh` writes `build/Custos.app` only. |
| Update story | Yes | Undecided. Sparkle 2 is a candidate only after signed updates and key storage are approved. Manual signed builds may serve a private trial; that is not a public update channel. |
| License and privacy materials | Yes (with DEC-COM-001) | Not written. Restore must keep working without payment when a license exists. Engineering builds have no license check. |
| Install / uninstall / update on a clean machine of the exact release bytes | Yes | Not run. |
| N01–N10 on reference hardware (with P10) | Yes for commercial claims | Not verified on reference hardware. Host timings in section 29 are not those claims. |
| Public messaging matches gated mutation | Yes | README and this file must not claim notarized distribution, Windows/Linux apps, purge, or unattended cleanup. |
| Owner approval of the exact bytes | Yes | Not given. |

Distribution target after every row above is green: Developer ID, hardened runtime, notarization, staple, clean-machine install of those bytes, and an approved update path. A signed manual build may be enough for a private trial once the owner supplies certificates; it still is not public distribution. No public post, domain, or installer publication without approval. Do not commit signing secrets.

Recovery format, once it exists, must remain readable across supported upgrades. An older binary must not be allowed to rewrite a newer journal; the store already refuses a newer `user_version`.

## 33. Commercial readiness, licensing, updates, and support

Do not charge, advertise a paid feature, or require an account for this build.

Planning figures from 30 November, not commitments: a $29 license at a 5% plus $0.50 merchant fee leaves about $27.05 before tax, refunds, and support. At $39, about $36.55. Apple Developer Program was listed at $99 per year. At $50–100 per month of AI tools plus that fee, the narrow annual cash example was $699–1,299, or roughly 26–49 sales at $29 before the developer's time. A 20-minute support assumption at $30 per hour dropped the $29 contribution to about $17.05. These are sensitivity checks, not a forecast.

Third-party code shipped in the app: the Apple SDK, the Swift standard library, the Rust standard library, and 31 crates in the `custos-ffi` dependency graph. These include SQLite 3.54.1 (public domain) through `libsqlite3-sys` 0.40.0 (MIT), rusqlite 0.43.0 (MIT), serde and serde_json (MIT or Apache-2.0), thiserror (MIT or Apache-2.0), rustix 1.1.6 (Apache-2.0 WITH LLVM-exception, Apache-2.0, or MIT), and libc 0.2.191 (MIT or Apache-2.0). `deny.toml` allows only MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, Unicode-3.0, and Zlib, plus the project's own proprietary licence reference, and `cargo deny` passes. Closed-source distribution must not add a GPL-only component without a review. A competitor's public rules may not be copied. The fuzzing dependency libfuzzer-sys includes NCSA-licensed libFuzzer code; it is a development tool and is not shipped.

Before any sale: privacy notice, support and recovery policy, supported OS list, license terms, third-party notices for the components above, refund path, and a cleared name in the launch jurisdictions. These materials are part of the P9 / milestone 5 exit checklist in section 32 and are not present in this tree yet.

## 34. Implementation roadmap and dependencies

The long pole is: a real disposable class → identity-bound move → restart-safe restore → user trust in automation. More detectors, a domain, or an account do not shorten it.

### Read-only alpha: what to build next, in priority order (2 December 2026)

The architecture baseline (shared Rust core, macOS shell, SQLite settings, C ABI, Menu Bar lifecycle) is in place. Milestone 1 still needs the items below. None of them enables mutation.

| Priority | Item | Requirements | Depends on | Acceptance criteria | Blockers |
|---|---|---|---|---|---|
| RA-1 | Offline verification | F01, N09, DEC-PROD-005 | None | On an account with networking disabled, grant, scan, exclude, revoke, and relaunch all work; a per-process network observation (`nettop` / `lsof` or a packet filter log) records no outbound connection from Custos during those flows; canary tests stay green. Engineering path without `NSOpenPanel`: `scripts/verify-offline.sh` (`--observe TREE`), `--guide`, and `scripts/verify-offline-ui.sh` (`--observe`; optional `--launch --observe` for the packaged app). Packet capture and clean account remain open; person passes stay waived (DEC-PROD-011). | Clean account and packet capture need owner/hardware steps (`tcpdump` needs BPF/`sudo`). |
| RA-2 | Fix the Cleanup window sizing (UI-01) | REQ-OS-0003, N08 | None | With 90,000 findings and after a close and reopen on the Cleanup pane, the window stays within the display and every control is reachable; the visual appearance is otherwise unchanged. | Any visible layout change beyond sizing needs the owner's design approval. |
| RA-3 | Accessibility pass | N08, REQ-OS-0003 | RA-2 | Keyboard-only and VoiceOver walkthroughs of grant, scan, cancel, exclusion, revoke, Menu Bar open and quit; every state readable as text; findings recorded per screen. | Needs a human operator, or the owner's grant of Accessibility access for scripted checks. |
| RA-4 | Storage accounting gaps | F09, P3 | None | Generated fixtures with APFS clones (`cp -c`), sparse files, transparent compression, and hard links show labels that never overstate unique or reclaimable bytes; shared extents are labeled unknown. | None. |
| RA-5 | Live agent discovery check | REQ-MANAGE-0001, REQ-MANAGE-0002, F02 | None | A read-only scan of the owner's real `~/.claude` and `~/.codex`, granted explicitly, reports plausible counts, opens no file contents (verified with `fs_usage` or the scanner's own system-call set), and reports unknown layouts as gaps. | The owner's explicit consent, because these folders hold personal conversation data. |
| RA-6 | Runtime capability reporting | F12 | None | The core reports which platform capabilities worked (directory listing, process names, volume reading) and the UI shows a downgraded state for a denied folder, an unreadable process table, or an unsupported volume. | None. |
| RA-7 | Finish F01 | F01 | RA-1 | The F01 acceptance scenario, including revoking a root during a live UI scan and two denied roots, runs as an automated app-model test, plus one manual pass through `NSOpenPanel`. | `NSOpenPanel` cannot be driven without Accessibility access. |
| RA-8 | F02 and F03 gaps | F02, F03 | RA-6 | Shared-workspace relationships stay separate; class exclusion exists; a preview is marked stale when evidence, rules, or grants change. | Product decision on what “class” means for exclusion. |
| RA-9 | Protected-class extensions | F10 | RA-5 | Git worktrees, backups (Time Machine, `.bak`), and sync roots (iCloud Drive, Dropbox, OneDrive) are detected and stay non-executable with a reason. | Vendor layout evidence for each sync client. |
| RA-10 | Representative benchmarks | N01–N05, P10 | RA-2 | 20 cold and 20 warm runs on the reference machine (8 GiB Apple silicon, macOS 26.0) and on a current Mac, with raw samples, using the harnesses in `benchmarks/`. | Reference hardware; cold-cache runs need `sudo purge`, which only the owner can run. |
| RA-11 | Menu Bar click verification | REQ-UI-0006 | None | A person (or a scripted run with Accessibility access) closes the window, opens Custos from the Menu Bar item, starts and cancels a scan there, and quits from it. | Needs a human operator or Accessibility access. |

Status after the hardening work of 2 December 2026:

| Item | Status | Evidence or blocker |
|---|---|---|
| RA-1 | Partly done. | `scripts/verify-offline.sh`: no networking imports in any architecture of the app or the CLI, no network framework linked, the no-network sandbox profile enforced on this Mac, and a scan of the 90,463-entry tree completed under it (N09). Not done: an account with networking disabled, a per-process network log, and the app's UI flows under the profile. |
| RA-2 | Done. | UI-01 fixed (section 36). `testNoPaneRequiresAWindowTallerThanASmallScreen`. Checked on an isolated packaged instance after a 90,463-entry scan, including closing and reopening the window on the Cleanup pane. |
| RA-3 | Partly done. | Accessibility names checked and two gaps fixed (N08). VoiceOver and keyboard-only Tab traversal need a person, or a change to system settings that was not made. |
| RA-4 | Done for reporting. | F09. Costs about 2.3 µs per file (section 29). Shared blocks are flagged, not attributed to other files. |
| RA-5 | Blocked. | Needs the owner's consent to scan the real `~/.claude` and `~/.codex`. Not attempted. |
| RA-6 | Done. | F12. |
| RA-7 | Done except the manual pass. | F01. The grant and revoke through `NSOpenPanel` is manual. |
| RA-8 | Needs a decision. | What a “class” is for exclusion (a finding kind, a reason code, or a rule), and which changes make a preview stale (a new scan, a rule version change, a grant change, or a file change). |
| RA-9 | Done. | F10. Sources in section 37. |
| RA-10 | Partly done. | Section 29: 20 warm runs per tree and 30 launches on the development Mac. Cold runs need `sudo purge`; the reference machine is not available. |
| RA-11 | Partly done. | Closing the window, reopening from the Window menu, and quitting from the app menu verified on isolated instances. Quitting during a scan, right after Cancel or Revoke, and on time-out covered by app-model tests (REQ-UI-0006). The Menu Bar item and an AppKit quit during a live scan need a person; steps below. |

Status after the RA-8 and alpha follow-up work of 2 December 2026 (commits `554f2eb` to `842e647`). Items not listed keep the status above; RA-2, RA-4, RA-6, and RA-9 were preserved and their tests still pass.

| Item | Status | Evidence or blocker |
|---|---|---|
| RA-1 | Done except a packet capture and a clean account. | The offline script now also proves the absence of attempts: under a profile that kills the process on its first IP connection, IP bind, or DNS lookup, the CLI scan, both XCTest bundles, and three live app sessions (grant, scan, class exclusion, a denied folder, revoke, quit during a scan) ran without being killed (N09). XPC services such as the open panel run outside the profile. |
| RA-3 | Partly done; remaining person pass waived (DEC-PROD-011). | Names of the new controls checked (N08). VoiceOver walkthrough unverified; owner will not run the owner check. |
| RA-5 | Done. | Results below. The owner authorized metadata-only discovery of the real `~/.claude` and `~/.codex` on 2 December 2026. |
| RA-7 | Done except the open panel pass; person pass waived (DEC-PROD-011). | Automated F01 app-model coverage stands. Live `NSOpenPanel` grant/revoke unverified; owner will not run the owner check. |
| RA-8 | Done. | DEC-PROD-010, F03, and section 28. F02's resume and per-file owner evidence are not derivable from metadata and move to P4. |
| RA-10 | Partly done. | Unchanged, plus the resident memory investigation (section 29, MEM-01). Cold-cache runs and the reference machine stay deferred; RA-10 and P10 are not complete. |
| RA-11 | Done except the Menu Bar click; person pass waived (DEC-PROD-011). | Quit during a live scan through AppKit is verified (REQ-UI-0006). Menu Bar item click unverified; owner will not run the owner check. |

Status after the Wave B alpha/validation gap work of 5 December 2026. Items not listed keep the status above.

| Item | Status | Evidence or blocker |
|---|---|---|
| RA-1 | Done except packet capture and a clean account with networking disabled. | `scripts/verify-offline.sh` still covers symbols, frameworks, no-network and attempt-detection profiles, and CLI scans. `--guide` documents UI flows under network-kill without `NSOpenPanel` and the DEC-PROD-011 gaps. `scripts/verify-offline-ui.sh` seeds grants via CLI under the kill profile and prints window/app-menu steps; optional `--launch` / `--observe` starts the packaged app and samples `nettop -P -p <pid>`. Earlier seeded app sessions under the kill profile (section 28) stand. Not claimed: packet capture, clean account, `NSOpenPanel`, Menu Bar click, VoiceOver. |
| RA-10 | Partly done; cold and reference still blocked. | Warm development-Mac series in section 29 unchanged. `benchmarks/README.md` and `run_scan_bench.py --rust` document a warm-only protocol that does not claim cold-cache or reference-hardware results. Cold runs still need owner `sudo purge`; the 8 GiB reference machine is not available. RA-10 and P10 are not complete. |
| P2 | Not run as a load protocol. | Launch and offscreen pane render only. Large finding tables, cancel/quit under load, and input latency were not measured. |
| P3 | Partial; honest gaps recorded. | May-share-blocks flag and private size per file (F09). Peer shared-block attribution, snapshot usage, and online-only placeholders remain untested. No reclaimable-byte claim. |

Status after the RA-1 leftover pass of 5 December 2026 (non-interactive observe; no owner networking disable, no `NSOpenPanel`). Items not listed keep the status above.

| Item | Status | Evidence or blocker |
|---|---|---|
| RA-1 | Done except packet capture and a clean account with networking disabled. | Added non-interactive per-process observation: `verify-offline.sh --observe TREE` and `verify-offline-ui.sh --observe` under the kill profile. On this Mac, concurrent `nettop` (fixed `-L` samples, no `-P`) and `lsof` polls during seeded CLI scans saw the `custos` process repeatedly with no IP sockets; nettop wrote headers only (no `tcp`/`udp` rows). Evidence kept under `build/offline-ui/`. Fixed earlier `--observe` use of `nettop -P`, which hid connection rows. Still blocked / not claimed: `tcpdump` packet capture (BPF permission denied without `sudo`), clean account with networking disabled, interactive packaged-app UI observe (`--launch` needs a person Quit), DEC-PROD-011 person passes, cold RA-10 / reference hardware. |

RA-5 results. Both scans ran with the release CLI, isolated settings, and a sandbox profile that killed the process on any regular-file content read, any write, or any network use under the scanned folder; controls showed the profile killing each of those and allowing listing and `stat`. Counts are aggregates, and no names below the top folder are recorded here.

| | `~/.claude` | `~/.codex` |
|---|---|---|
| Coverage | Complete, no gaps, 16,344 entries in 0.20 s | Complete, no gaps, 12,685 entries in 0.27 s |
| Entries | 10,392 regular names (10,315 unique files), 5,871 folders, 81 symlinks | 8,601 regular files, 4,077 folders, 5 symlinks, 2 other |
| Bytes | 833,033,886 logical by name, 832,159,973 unique logical, 860,491,776 unique allocated; 7 files may share blocks | 464,444,567 logical, 488,574,976 unique allocated; 1,271 files may share blocks |
| Findings | 1: the folder itself, `claudeDirectory`, Active hold (`protected.claude-state`, `activity.process-name-observed`) | 1: the folder itself, `codexDirectory`, Protected (`protected.codex-state`) |
| Layout | Claude Code state home at the top (`agent.claude.layout`, `agent.claude.settings-present`): 135 project folders, 227 top-level transcripts, 0 superseded, 135 memory folders, 81 checkpoint folders; one nested project configuration with zero counts | Codex state home (`agent.codex.layout`, `agent.codex.session-directory-unconfirmed`): 2 JSONL files under `sessions`, 0 under `archived_sessions`; no `codex` process seen, so activity is unknown |
| Preview | 1 shown, nothing executable, `current` with `freshness.not-watched` | The same |

An independent count with `find` and `stat` under the same profile matched every entry count exactly and the `~/.codex` bytes to the byte. The `~/.claude` byte totals differed only while a transcript was being appended during the run; once it was quiet, Custos and `stat` both read 833,151,747 bytes. Gaps and limits: 103 transcripts nested below project folders are not counted as top-level transcripts, by definition; the Claude Code version is unknown; Claude Code's own retention sweep remains authoritative; process evidence is names only; the Data volume does not use `noatime`, so listing may update folder access times; both folders are mode 0755. No file contents were read and nothing in either folder was changed.

Owner check for RA-3, RA-7, and RA-11. **Waived for the owner on 5 December 2026 (DEC-PROD-011).** The script `scripts/owner-check.sh` remains available but is not an engineering gate. It would create disposable folders under `build/owner-check/`, start Custos with empty isolated settings under the attempt-detection profile, and walk a person through open panel, Menu Bar, and VoiceOver steps. Those person-driven passes stay unverified. Automated coverage that already exists for F01, accessibility names, and Menu Bar lifecycle (without clicking the Menu Bar item) is unchanged.

After milestone 1: P4 against a synthetic external class, then P5 and P6 on generated fixtures using descriptor-relative operations in `custos-platform` and the SQLite journal in `custos-store`, then quarantine and restore, automation, signed release, and the Windows and Linux shells, as below.

| Order | Work | Advance only when |
|---|---|---|
| Now | Read-only alpha items above | Rust and Swift tests stay green. Do not enable mutation. |
| Then | P4, then P5/P6 on generated files if a class exists | Independent review of the artifacts. |
| Then | Quarantine and restore UI | F04, F05, F08, F11, N07. |
| Then | Automation and signed release | F06, F07, N01–N10, P7, P9, P10, commercial approvals. |
| Later | Windows adapter and WinUI 3 shell, then Linux adapter and GTK 4 shell, on the same core and C ABI | Demand and P8. |

Effort guesses from 30 November (2–4 weeks for a read-only alpha, 3–6 for a recoverable beta) are planning allowances, not schedule commitments.

The 5 December expansion uses phases 0–9 in section 39. Those phases do not replace RA-1–RA-11 or P1–P10. Phase 1 is still this read-only alpha. Phase 2 has P4, P5, and P6 passed for the Go build-cache trim class on generated fixtures. DEC-SAFE-003 enables the product Go move/restore path for session/CLI/FFI and Mac Move/custody UI under fixture verification; live owner `GOCACHE` move+restore remains unverified (5 December 2026 consented probe found no age-eligible entry). Read-only inventory from later phases may be designed beside phase 2. No new destructive class starts before P4, P5, and P6 pass for that class.

### P4 candidate and the P4–P6 plan

Researched on 2 December 2026. The read-only detector for step 1 is present in this tree as of 5 December 2026 (`custos.rules.v3`); P4 attribution, P5, and P6 passed on generated fixtures. DEC-SAFE-003 authorizes product Go move/restore through session, CLI, C ABI, and Mac Move/custody UI under fixture verification. Purge and unattended cleanup stay off. Live owner `GOCACHE` move+restore remains unverified after the 5 December 2026 consented no-eligible probe.

Recommended first external class: Go build-cache entries that Go's own trimmer would delete. Precisely: regular files with one link, named 64 hexadecimal digits followed by `-a` or `-d`, directly inside one of the 256 two-digit hexadecimal subdirectories of a Go build cache, whose modification time is at least 5 days and 1 hour old, checked with a clock that has not moved backwards since the scan, while no `go` process is observed. Everything else in the cache is out of the class: the top-level `README`, `trim.txt`, `testexpire.txt`, and `log.txt`; the `fuzz` directory, whose removal Go says may make fuzzing less effective until new inputs are found; `-d` entries that are directories (cached executables); symlinks and multi-link files; caches served through `GOCACHEPROG`; and any cache whose layout does not match.

Why this class:

| Question | Evidence |
|---|---|
| Producer and ownership | `go help cache` (Go 1.27.3): the go command owns the cache, it is safe for concurrent go commands, the default location is `go-build` in the user cache directory (`~/Library/Caches/go-build` on macOS), and `GOCACHE` overrides it. |
| Retention and disposal | Go deletes unused data itself: `cmd/go/internal/cache/cache.go` lines 337–350 set a 1-hour last-use update interval, a daily trim, and a 5-day limit, and `trimSubdir` (lines 438–465) removes only `-a` and `-d` names older than 5 days plus 1 hour. `go clean -cache` removes the 256 subdirectories and `log.txt` and keeps the top directory, `README`, `trim.txt`, and `fuzz` (`cmd/go/internal/clean/clean.go` lines 159–184). The class boundary is exactly Go's own trim rule, so Custos would only touch what Go deletes at its next trim, with the same exposure to a concurrent build that Go's trim already accepts. |
| Activity | Last use is the modification time, which Go refreshes at most once an hour on use. Custos already reads the process list for agent activity; the class would also treat any running `go` process as activity and make nothing eligible in that pass. |
| Recovery | A fixture run on 2 December with a temporary `GOCACHE`, `GOENV=off`, and `GOPROXY=off`: the first build left `README`, `trim.txt`, 256 subdirectories, 232 `-a` and 174 `-d` regular files, none with more than one link. All 176 outputs then present were moved to a custody folder on the same volume; the next `go build` recompiled 58 packages offline and produced a byte-identical binary. |
| Attribution without reading contents | Layout and names only: a `go-build` directory with `README` and `trim.txt` regular files and 256 two-digit hexadecimal subdirectories, entries matching the name pattern. The layout is internal to `cmd/go`, not a public contract, so the rule is versioned against Go 1.27.3 and an unknown layout yields no candidate. |

The same fixture run found a recovery problem P5 must solve: after the rebuild, all 176 original names were occupied again by byte-identical files, because the cache is content-addressed. A restore that never overwrites (REQ-REC-0002) would find every name taken. The restore outcome for an occupied name with identical content must be explicit: report that the producer regenerated it, keep custody, and leave disposal of the custody copy to a separate, later consent.

Limits of the recommendation. Go already trims this cache, so under REQ-CLEAN-0005 Custos must not add an unattended purge. The first action would be a user-started, reversible same-volume move (REQ-AUTO-0003). Its space value is small: only entries Go would delete at its next trim, which matter mainly when `go` has not run for days. The class is chosen to prove the attribution, custody, and recovery machinery safely, not to carry the commercial case.

Classes compared and rejected for the first trial:

| Class | Reason |
|---|---|
| Cargo global cache (`~/.cargo/registry`, git checkouts) | Cargo deletes it itself since Rust 1.88 (3 months for downloaded files, 1 month for locally recreatable ones), so REQ-CLEAN-0005 applies; downloaded files need the network to recover. |
| Cargo `target` folders and other Git-ignored build folders | Owned by each project, may hold outputs that cannot be recreated (benchmark history, coverage reports), and are written during builds. Git-ignored is not evidence of disposability (REQ-CLEAN-0001). |
| Xcode DerivedData | Apple's Xcode help says it holds indexes, logs, and build products and can be re-created from source, but logs cannot, resolved Swift packages need the network (secondary sources only), there is no published retention rule, and Xcode may be writing to it. |
| npm, pip, and Homebrew caches | Each producer has its own cleanup (`npm cache verify` and a self-healing cache, `pip cache purge`, `brew cleanup` removing downloads older than 120 days, from the installed tools' help), and recovery needs the network. |
| Go module cache | Recovery needs the network; Go provides `go clean -modcache`. |
| Go fuzz cache | Go says removing it may make fuzzing less effective until new inputs are found; the inputs cannot be recreated on demand. |
| Claude Code and Codex state | Protected user data and producer-owned retention. Never a cleanup class. |

Plan, in order. Each step advances only when the previous one passes, and none touches a real cache:

1. P4, read-only. **Passed for attribution (5 December 2026, DEC-SAFE-002).** Owner accepted the Go build-cache trim class after detector, Medium fixes, Go trim side-by-side tests, real GOCACHE recognition, and review follow-ups. Product mutation remains off until P5 and P6 pass.

2. P5, generated fixtures only. **Passed (5 December 2026).** Move/restore bind with `renameatx_np` (`RENAME_EXCL` after `VOL_CAP_INT_RENAME_EXCL`, `RENAME_NOFOLLOW_ANY`, `RENAME_RESOLVE_BENEATH`), fingerprint compare, disposable custody journal, same-volume custody, no purge. Covered: replaced entry skipped, symlink swap refused, cross-volume refused, occupied-identical restore, `go build` after move. Product mutation stays off pending independent safety review and owner authorization.
3. P6, generated fixtures only. **Passed (5 December 2026).** Reconcile at each move journal state (planned, intent recorded, custody confirmed): both copies and neither copy become visible unresolved without deleting; identity mismatch after intent is skipped; a completed rename whose confirm was interrupted advances to custody confirmed. Product mutation stays off pending independent safety review and owner authorization for a real class move.
4. Only then, with an independent safety review and the owner's separate authorization, a first user-started move of real trim-eligible entries. Purge stays out of scope.

### REQ-CLEAN-0100 application-cache P4 attribution checklist

Wave D start, 5 December 2026. Next cleanup class after Go in the commercial subset order (qualified application caches → temps → selected AI regenerable caches → selected developer producer-backed caches). This subsection is inventory and attribution groundwork only.

#### Bare `Library/Caches` children (`applicationCacheDirectory`)

| Question | Status |
|---|---|
| Discovery without reading contents | **Present.** Immediate children of `Library/Caches` are classified as `applicationCacheDirectory` (`ApplicationCacheRule`, `custos.rules.v5` onward). Fixture-covered: home-relative `Library/Caches/<name>`, grant rooted at `Library/Caches`, nested absorption, credential break-out, and precedence of `go-build` as `packageOrBuildDirectory`. |
| Review-only honesty | **Present.** Findings are `reviewRequired` with `review.application-cache-directory`. `PlannedAction::Move` is not enabled for this kind. |
| Publisher and ownership | **Missing.** A folder name under `Library/Caches` is not confirmed ownership of an installed application. No Launch Services / bundle / signature / receipt join exists. |
| Disposable subset named by a publisher contract | **Missing.** Apple’s general “Caches may be purged by the system” guidance is not a per-publisher disposal contract for Custos custody. |
| Recovery behavior | **Missing.** |
| Side-by-side eligibility with a producer tool | **Missing.** |
| Active-use / in-flight exclusion | **Missing.** |

#### Homebrew download-cache age-prune (`homebrewCachePruneEntry`) — chosen next class

Researched 5 December 2026 against official Homebrew docs and the installed Homebrew 7.0.16 `cleanup.rb`. npm and pip were compared and rejected for this wave: npm documents a self-healing whole-cache `clean --force` with no age retention; pip documents `cache purge` / `remove` with no age retention. Apple temporary/caches directories may be purged by the system with no guaranteed timing and no third-party disposal command. Homebrew alone publishes an age-based disposable subset via `brew cleanup` and `$HOMEBREW_CLEANUP_MAX_AGE_DAYS` (default 120).

| Question | Status |
|---|---|
| Discovery without reading contents | **Present.** Directory named `Homebrew` with verified layout (`downloads/`, `Cask/`, or a `prefix--version` child). Catalog carries `changed_at` (ctime) alongside `modified_at` so the producer’s dual-timestamp prune can be evaluated without reading file contents. |
| Review-only honesty | **Superseded for this class under DEC-SAFE-005 path.** Eligible findings are `verifiedDisposable` with `PlannedAction::Move` under `custos.rules.v7` on fixtures. Bare `Library/Caches` children stay review-only. |
| Publisher and ownership | **Partial.** Producer is Homebrew; default location is `~/Library/Caches/Homebrew` ([brew(1) manpage](https://docs.brew.sh/Manpage), `$HOMEBREW_CACHE`). Layout markers verify the cache without treating every `Library/Caches` child as owned. Custom `$HOMEBREW_CACHE` paths that are not named `Homebrew` are not attributed yet. REQ-OWN-0001 grades are not assigned. |
| Disposable subset named by a publisher contract | **Present for the age-prune slice.** [brew cleanup](https://docs.brew.sh/Manpage): “Removes all downloads more than 120 days old,” adjustable with `$HOMEBREW_CLEANUP_MAX_AGE_DAYS` (default 120). Implementation pin: Homebrew 7.0.16 `Cleanup.prune?` requires both mtime and ctime older than that threshold; Custos mirrors that for download-named files/symlinks under the cache root or `Cask/`. Explicitly **out of class:** `stale?` (needs formula/cask version knowledge), unreferenced `downloads/` blobs, `.incomplete` always-delete, bootsnap key retention, logs, Cellar kegs, `--scrub`. |
| Recovery behavior | **Present on fixtures (P5).** Identity-bound Move into recoverable same-volume custody and non-overwriting restore reuse the Go custody journal / `renameatx_np` path. Downloads remain regenerable only with network access to Homebrew bottles/casks. Live owner-cache restore deferred. Unattended purge stays off (REQ-CLEAN-0005). |
| Side-by-side eligibility with a producer tool | **Present for the age-prune slice via `prune?`.** Unit + scan fixtures mirror Homebrew 7.0.16 `Cleanup.prune?`. `scripts/verify-homebrew-prune-parity.sh` runs producer `Homebrew::Cleanup.prune?` against a disposable `HOMEBREW_CACHE` with stubbed path timestamps (APFS cannot age `ctime` on synthetic files). Full `brew cleanup -n` is **not** automated: it walks Cellar, taps, API, and locks outside this class and is not CI-stable. |
| Active-use / in-flight exclusion | **Missing (accepted residual risk under DEC-SAFE-004).** `brew` is typically a Ruby wrapper; process-name observation is unreliable. No lock / open-file gate is defined. Fixture Move does not refuse on a visible `brew` process. |

**P4 status for Homebrew age-prune: Passed for attribution (DEC-SAFE-004), with honesty gaps recorded above.** Owner acceptance recorded; producer `prune?` parity script in tree; active-use gate and full `brew cleanup -n` automation remain open gaps and do not invent a fake gate.

**P5/P6 for Homebrew age-prune:** Fixture-complete on generated trees (session move/restore + identity skip; shared `p5_custody` / `p6_reconcile` primitives). Product `PlannedAction::Move` is wired finding-driven (session/CLI/FFI/Mac UI) under `custos.rules.v7`. Independent safety review **APPROVE** and DEC-SAFE-005 activation are recorded in section 35. Live owner Homebrew cache moves and any purge stay deferred.

## 35. Requirement implementation and verification status

Host for the 2 December work: Mac16,5, 48 GiB, macOS 27.2.1 (26B131), Darwin arm64, Xcode 27.2 (27B52), Swift 6.4.2, Rust 1.100.1. Apple Events, Accessibility, and screen recording were not granted to the shell, so the shell captured window pixels only through the offscreen render test. Later that day the owner allowed the desktop computer-use tool to control Custos. It drove isolated packaged instances through their window and app menus and read their accessibility names. It cannot reach the system menu bar, and VoiceOver was not used.

| Area | Implemented | Tested | Release-verified |
|---|---|---|---|
| Shared Rust core: rules, reducers, plan, scan coordinator | Yes | Unit, integration, fuzz, AddressSanitizer | No |
| macOS adapter: descriptor-relative listing, probes | Yes | Yes, including race and traversal tests | No |
| SQLite settings store and legacy import | Yes | Yes, including Swift-written legacy files | No |
| C ABI and Swift bridge | Yes | Rust and Swift tests, both sanitizers on the Swift side | No |
| SwiftUI app shell and five sections on the core | Yes | App-model tests, offscreen render, 30 launches | No |
| Granted roots, revoke, exclusions, activity cap | Yes | Yes | No |
| Storage labels | Yes | Yes | No |
| Claude Code, Codex, and Copilot CLI layout inventory | Yes | Synthetic fixtures | No |
| CLI (scan; Go move/restore/custody under DEC-SAFE-003 on fixtures) | Yes | Yes | No |
| Go trim move/custody/restore (fixtures; session/CLI/FFI/Mac UI) | Yes | Yes (fixture path; `scripts/verify-gocache-custody.sh`) | No |
| Homebrew age-prune move/custody/restore (fixtures; session/CLI/FFI/Mac UI finding-driven) | Yes | Yes (fixture path; `scripts/verify-homebrew-prune-parity.sh`; session move/restore tests) | No |
| Quarantine, schedule, purge, other cleanup classes | No | No | No |
| Windows, Linux, Protect, account, payments, and the 5 December expansion | No | Portable crates compile for Windows and Linux. Expansion requirements are specified in section 39 and are not implemented. | No |

One independent, read-only review (the `reviewer` agent) was run against the 2 December change set. After one resumption to cover files it had not been given, its verdict was APPROVE with no blocking findings and five advisories. A1 (open the settings database read-write only after identifying it), A2 (a stale scan result could overwrite the app's view), and A3 (two documentation statements) were fixed afterwards and covered by tests. A4 (queued listings after the entry limit) and A5 (stricter root open) were fixed after the owner approved them (sections 26 and 14). All five fixes were then covered by the focused review below. A second, focused independent review of the final change set (the A1–A5 fixes, the C ABI scan entry points, the settings protection, containment, cancellation, concurrency, and the Menu Bar lifecycle) also returned APPROVE with no blocking findings. Its advisory 1 (a quit right after Cancel or Revoke did not wait for the cancelled scan) and advisory 3 (no test of the recovery path for Custos's own database with a hot journal) were fixed and tested; advisories 2 and 4 were fixed and advisory 5 was tested afterwards (section 36).

A third independent review covered the hardening commits `9a42837` to `7db15c9`: test isolation, the settings open, the deterministic entry-limit test, the quit outcome, UI-01, the offline script, capabilities and containment, APFS sharing, protected places, the F01 test, and the accessibility names. Its verdict was CHANGES_REQUIRED with four blocking findings, all confirmed and fixed with regression tests that failed before the fix:

- R1: the CLI exited 0 when the containment check refused the root, so the offline script could report a scan that never ran.
- R2: `scripts/verify-offline.sh` treated failures of `lipo`, `nm`, or `otool` as passes, and could accept sandbox-exec's own error as proof of enforcement.
- R3: the test-isolation guard could be bypassed with a different letter case, `..`, a relative path, or a symlinked parent while the folder did not yet exist.
- R4: a settings folder replaced by a symlink between the check and the open would have been followed.

Advisories A2 (an unreported share flag counted as zero), A3 (two app-test checks that passed trivially), A4 (the quit reply relied on a serial queue), and A5 (two reason texts and one error message overstated what happened) were also fixed. A1, a residual risk, is in section 36. On its one resumption the reviewer checked the fixes and returned APPROVE with no new issues. No review replaces the independent review required before the first mutation of an external file.

A fourth independent review covered the RA-8 and alpha follow-up commits `554f2eb` to `49834cd`: class exclusion, preview freshness, settings schema 2 and its upgrade, the lifecycle log, network attempt detection, and the owner check. Its verdict was APPROVE with no blocking findings and five advisories. Three of them failed an explicit owner criterion and were fixed, each with a test: A3, the owner check reported a clean exit as proof of no network attempt without first checking that the kill profile works (`e240e44`); A4, an access control list entry on the granted folder could change what Custos may do there without changing the recorded root state, so the preview stayed current (`1b45836`, whose test failed before the fix); and A5, the Menu Bar status line said complete for an outdated preview (`d64735d`). A1 and A2 are open in section 36. On its one resumption the reviewer checked those three fixes and the test-only commit `842e647` and returned APPROVE. It also found that the Overview Coverage box still said Complete for an outdated preview; this was fixed afterwards in `af2e6a8` with test assertions, and no review has covered that commit. Its remaining notes are recorded as limits: any `faccessat` error clears an access bit, so a transient error on a network volume can mark a preview outdated when nothing changed; and on a Mac without the Command Line Tools `/usr/bin/python3` is a stub, so the owner check's DNS control fails the run safely but may show an install prompt.

A fifth independent safety review (5 December 2026) covered the Homebrew download-cache age-prune Move path under DEC-SAFE-004/005: `custos.rules.v7` eligibility, plan/session kind allowlist (Go + Homebrew only), shared custody journal / `renameatx_np` move-restore, fixture P5 tests, `scripts/verify-homebrew-prune-parity.sh` on disposable `HOMEBREW_CACHE`, and honesty gaps (no active-use gate; full `brew cleanup -n` not automated). Verdict: **APPROVE** with no blocking findings. Advisories recorded and addressed or left as residuals in section 36: (A1) DEC-SAFE-005 activated after this APPROVE and wording that claimed activation before the review was corrected; (A2) CLI `about` copy updated to mention Homebrew custody; (A3) fixed 120-day pin vs elevated `HOMEBREW_CLEANUP_MAX_AGE_DAYS` kept as intentional producer-default pin (safer if env is lower; recoverable Move if env is higher); (A4) no Homebrew-specific P6 or Mac UI fixture beyond shared primitives and finding-driven Move; (A5) “live deferred” is policy, not a runtime refuse on a granted real Homebrew cache path.

## 36. Known limitations, risks, and deferred decisions

- The descriptor-relative opens close the 1 December race in which a directory was replaced after listing (section 14), for listing. A file can still change between `readdir` and `fstatat`; that only affects metadata accuracy, not scope.
- Unique allocated bytes are not exclusive physical bytes on APFS.
- A directory listing is not proof of which agent wrote a file.
- Process names collide with unrelated programs that use the same executable name. The result is an active hold, which is the conservative direction. The process-record offsets are fixed constants verified against the SDK; the runtime self-check fails closed if they ever stop matching.
- Settings paths are stored in the clear under the user account. A same-user process can read them.
- macOS 26.0 and a native Intel Mac are untested. The binary's minimum version is 26.0, and `O_RESOLVE_BENEATH` support depends on the macOS 26.0 kernel (xnu-12377.1.9 source).
- The C ABI moves scan results as JSON. A full 100,000-entry scan produces one response of a few hundred KiB; this was not profiled separately.
- The universal executable is 8.35 MB, up from 1.27 MB for the arm64-only Swift build, because it carries two architectures and the Rust standard library and SQLite.
- Resident size of the idle app is about 104–110 MiB, above the proposed N02 threshold; physical footprint is about 27 MiB. Both versions behave the same. Finding MEM-01, open: investigated on 2 December (section 29). A minimal SwiftUI app with the same scenes settles at 88–101 MiB resident on the same host, so most of the resident size is shared system-framework pages; Custos adds roughly 5–18 MiB resident and 5–10 MB of footprint, mostly UI framework state. The threshold is unchanged.
- Custos does not watch folders. A preview reflects the last scan plus the folder identity, permissions, and agent processes re-read when the preview is built; files added, changed, or removed inside the folder are not reflected until the next scan, and the app says so (`freshness.not-watched`).
- The root-state check compares Custos's own effective read, write, and search access to the granted folder, so an access control list entry for another user, which does not change what Custos may do, does not outdate the preview. When search is denied, read and write cannot be checked through the folder's descriptor and are recorded as not granted. Any `faccessat` error clears the bit it was checking, which errs toward outdated.
- Fourth review advisory A1, open: the app builds a preview on the main thread (`AppModel.plan(for:)` and `recheckPreview`, which call `CustosSession::plan`), and building it re-reads the granted folder's state and the agent process list. On a slow or unresponsive volume this can stall the window. Moving the call off the main actor, or reading the process list once per refresh, would address it. Not changed, because no stated requirement fails today; the cost on a local disk was not measured.
- Fourth review advisory A2, open: when two processes open the same schema 1 settings file at once and the second reads schema 1 before the first one's upgrade commits, the second upgrade fails (`class_exclusions` already exists, or the file is busy), rolls back, and reports that the database could not be upgraded and was left unchanged, although the file is then at schema 2. No settings are lost, and the next open succeeds. Re-reading `user_version` inside the exclusive upgrade transaction would fix it.
- A settings file written by this build (schema 2) cannot be opened by an earlier build, which refuses newer schemas and leaves the file unchanged.
- Commercial name, price, seller, and jurisdictions are open.
- Unattended purge remains unspecified. Recommendation: do not offer it in the first automation release.
- Sandbox versus unsandboxed direct distribution is open.
- P4–P6 passed on generated fixtures for the Go build-cache class and the Homebrew download-cache age-prune class. DEC-SAFE-003 / DEC-SAFE-005 authorize product move/restore for those classes through session/CLI/FFI/Mac UI under fixture verification. Live owner `GOCACHE` and live owner Homebrew cache moves stay deferred (policy). Homebrew has no active-use gate; a bare `brew` process name is not used as a refuse. `PRUNE_AGE_SECONDS` is pinned to Homebrew’s default 120 days, not a live `$HOMEBREW_CLEANUP_MAX_AGE_DAYS` read.
- The 5 December expansion (section 39) is requirements only. No new detector, cleanup class, uninstaller, permission probe, or storage view was added to the code. DEC-UX-001 leaves the current visual appearance in place.
- UI-01, fixed on 2 December (`41801ed`). Root cause: the split view measured the detail column at almost zero width, so text with a fixed vertical size wrapped one word per line and pushed the window's minimum height to about 2,400–2,600 points. A minimum detail width of 520 points fixed it. The fixed table height, ideal height, and `.contentMinSize` tried earlier did not address that cause. `testNoPaneRequiresAWindowTallerThanASmallScreen` lays out the real `RootView` with 400 findings for every pane. No colors, fonts, or layout other than that minimum width changed.
- Clicking the Menu Bar item stays unverified (RA-11); the owner check for it is waived (DEC-PROD-011). Quitting through the real AppKit path while a scan runs was verified on 2 December with the lifecycle log (REQ-UI-0006). The quit paths are also covered by app-model tests that call the same `prepareForTermination` as `applicationShouldTerminate`. A quit that reaches the 3-second limit is recorded and logged as a time-out with workers still running, never as a finished scan.
- Focused review advisory 2, fixed (`dff506d`, then review finding R4): the store opens the settings folder and the database through descriptors without following symlinks, reads the header from the opened file, and compares identities again after SQLite opens the file (section 27). Residual risks: SQLite still opens the database by path, so a file swapped in and swapped back between the identity checks would not be detected (third review, A1); and a read-only probe of a foreign WAL-mode file that has no `application_id` could still create `-shm` files in the settings folder. Both need a process that can already write the 0700 settings folder.
- Focused review advisory 4, fixed (`a5fc0c9`): the scan engine tells the platform once when a scan halts, and the test platform holds listings at a gate until then, so `queued_directories_are_not_listed_after_the_entry_limit` no longer depends on timing.
- Focused review advisory 5, kept as intended and now tested: after an entry-limit halt, queued directories that were never listed do not report their own gaps. `entry_limit_reports_partial_coverage_accurately` checks that the result has exactly one `entryBudget` gap, is partial and not cancelled, and visited 45 entries, and that a rescan with a larger budget is complete with 311 entries.
- MIGR-01: see section 27. Loss of data from the real `state.json` cannot be ruled out.

### Findings recorded for the Swift 0.1 slice and their status in 0.2

No independent review of the Swift 0.1 slice was ever run (its section 35 said so). The findings it recorded were its known limitations (section 36), the checks it listed as still required (section 28), and the gaps noted in its requirement tables. Each is listed here with its status after the Rust migration.

| Swift 0.1 finding | Status on 2 December 2026 | Evidence |
|---|---|---|
| A directory replaced after listing could be followed before the identity check; no deterministic race test. | Resolved for listing. | Descriptor-relative `O_NOFOLLOW_ANY | O_RESOLVE_BENEATH` opens and the root open with `O_NOFOLLOW_ANY`; tests `replaced_directory_is_reported_as_identity_change`, `intermediate_symlink_swap_is_refused`, `crafted_parent_traversal_cannot_escape_the_root`, `swapped_ancestor_of_the_canonical_root_is_refused`. |
| Unique allocated bytes are not exclusive physical bytes on APFS. | Partly addressed: APFS private size and the may-share-blocks flag are reported per file; which other files share the blocks is not. | F09; roadmap item RA-4. |
| A directory listing is not proof of which agent wrote a file. | Open by design. | Section 14. |
| Process names collide with unrelated programs. | Open, conservative direction kept; layout self-check added. | REQ-SEC-0003; `unverifiable_layout_fails_closed`. |
| Settings paths are stored in the clear under the user account. | Open, unchanged (SQLite file, mode 0600). | Section 27. |
| macOS 26 and Intel untested. | Partly addressed: universal build, Intel slice launched under Rosetta. macOS 26.0 and a native Intel Mac still untested. | Section 29. |
| Commercial name, price, seller, jurisdictions open. | Open, not engineering work. | Sections 5 and 33. |
| Unattended purge unspecified. | Open; recommendation unchanged. | Section 36. |
| Sandbox versus unsandboxed distribution open. | Open until P9. | Section 22. |
| P4–P6 fixture-passed; product Go move authorized for session/CLI/FFI and Mac Move/custody UI under fixture verification. | Live owner `GOCACHE` move+restore still open (5 December 2026 probe: no age-eligible entry; no mutation). | DEC-SAFE-003; purge/unattended still off (DEC-SAFE-001). |
| No independent reviewer had run. | Resolved. | Two independent reviews on 2 December (sections 35 and 38). |
| UI revoke during a scan not exercised (F01). | Resolved in the app model, with a revoke after the scan started and two denied roots; the `NSOpenPanel` grant is still manual. | `revoking_during_a_scan_discards_the_result_and_exclusions`, `testRevokingDuringALiveScanAndTwoDeniedRootsKeepCoverageHonest`. |
| Launch time not instrumented (N01); idle memory not measured (N02); 100k timing not measured (N03); cancellation latency not measured (N04). | Measured on one host, not the reference protocol. | Section 29. |
| The process probe was not asserted against a live process (REQ-MANAGE-0003). | Resolved. | `live_process_table_contains_this_test_process`; the running `claude` executable was observed. |
| Live Claude and Codex homes, VoiceOver, packet capture, NSOpenPanel automation, clean-machine install still required. | Live homes checked, metadata only, with the owner's consent; network attempts now detected, not only blocked. VoiceOver, open panel, and Menu Bar click stay unverified under DEC-PROD-011 (not demanded of the owner). Packet capture and a clean-machine install are open. | Roadmap items RA-1, RA-3, RA-5 (done), RA-7, and P9. |
| Class exclusion and live preview invalidation not implemented (F03); shared extents not measured (F09). | Class exclusion and event-driven preview invalidation implemented (DEC-PROD-010, F03); shared extents flagged per file. | Roadmap items RA-4 (done for reporting) and RA-8 (done). |

## 37. Research evidence and references

Primary pages used for the 1 December adapter behavior:

- [Claude Code directory layout](https://code.claude.com/docs/en/claude-directory), read 1 December 2026. Transcripts, checkpoints, memory, purge, and scratchpad paths.
- [Codex advanced configuration](https://developers.openai.com/codex/config-file/config-advanced), read 1 December 2026. `CODEX_HOME` and common files.
- [GitHub Copilot CLI configuration directory](https://docs.github.com/en/copilot/reference/copilot-cli-reference/cli-config-dir-reference), read 5 December 2026. `COPILOT_HOME`, `session-state/`, and related files.

Sources used for the 2 December architecture work:

- Apple `open(2)` manual page on the host, and the macOS 27.2 SDK `sys/fcntl.h`, `sys/errno.h`, and `sys/sysctl.h`: `O_NOFOLLOW_ANY` (`0x20000000`), `O_RESOLVE_BENEATH` (`0x1000`), `ENOTCAPABLE` (107), and the `kinfo_proc` layout measured with `clang -arch arm64` and `-arch x86_64`.
- [apple-oss-distributions/xnu](https://github.com/apple-oss-distributions/xnu) tags, read through the GitHub API: `O_NOFOLLOW_ANY` present from xnu-7195.50.7.100.1 (macOS 11); `O_RESOLVE_BENEATH` defined from xnu-11417 and enforced by `NAMEI_RESOLVE_BENEATH` in `bsd/vfs/vfs_lookup.c` at xnu-12377.1.9 (macOS 26.0).
- [Rust 1.81 release notes](https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/) and the [Rust reference on unwinding](https://doc.rust-lang.org/reference/items/functions.html#unwinding): a panic leaving an `extern "C"` function aborts. [`std::panic::catch_unwind`](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html) for graceful errors. [`CString::into_raw` and `from_raw`](https://doc.rust-lang.org/std/ffi/struct.CString.html#method.from_raw) ownership rules.
- [SQLite open flags](https://www.sqlite.org/c3ref/open.html) (`SQLITE_OPEN_NOFOLLOW`, 3.31.0), [pragmas](https://www.sqlite.org/pragma.html) (`application_id`, `user_version`, `synchronous`, `fullfsync`), and `findCreateFileMode` in the bundled `sqlite3.c` 3.54.1 (journal files take the database file's permissions).
- [SwiftPM `binaryTarget`](https://docs.swift.org/latest/documentation/packagedescription/target/binarytarget(name:path:)), [creating a multi-platform binary framework bundle](https://developer.apple.com/documentation/xcode/creating-a-multi-platform-binary-framework-bundle), and [SwiftPM module maps](https://docs.swift.org/latest/documentation/packagemanagerdocs/modulemaps/).
- [Swift `@convention(c)`](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/attributes/#convention) and [`Unmanaged`](https://developer.apple.com/documentation/swift/unmanaged).
- [cargo-fuzz setup](https://rust-fuzz.github.io/book/cargo-fuzz/setup.html) and [libFuzzer options](https://llvm.org/docs/LibFuzzer.html).
- Crate sources at the locked versions in `Cargo.lock`, read from the local registry: rustix 1.1.6 (`OFlags::NOFOLLOW_ANY` on Apple; `RESOLVE_BENEATH` only on FreeBSD), libc 0.2.191 (no Apple `kinfo_proc`), rusqlite 0.43.0, libsqlite3-sys 0.40.0.

30 November research that remains part of the record, and was not re-fetched page by page on 1 December except where a path decision depended on it:

- Competitor and brand pages linked in section 5.
- [Claude hooks](https://code.claude.com/docs/en/hooks), [sessions](https://code.claude.com/docs/en/sessions), [settings](https://code.claude.com/docs/en/settings), and [permissions](https://code.claude.com/docs/en/permissions).
- [Codex app server](https://developers.openai.com/codex/app-server/) and [configuration reference](https://developers.openai.com/codex/config-reference/).
- [Apple file protection and APFS space sharing](https://support.apple.com/en-asia/guide/security/seca6147599e/web).
- [Apple exclusive rename capability](https://developer.apple.com/documentation/foundation/urlresourcevalues/volumesupportsexclusiverenaming).
- [SQLite atomic commit](https://sqlite.org/atomiccommit.html).
- [Go build cache](https://pkg.go.dev/cmd/go#hdr-Build_and_test_caching).
- Platform notes for Windows and Linux in the 30 November matrix: file IDs, reparse points, Cloud Files, `statx`, `openat2`, inotify, Trash specifications, Landlock, WinUI, GTK, and Flatpak. They are background for future ports.

Sources used for the hardening work of 2 December:

- The macOS 27.2 SDK `sys/attr.h` and `sys/stat.h`, and the `getattrlist(2)` manual page on the host: `ATTR_CMN_RETURNED_ATTRS`, `ATTR_CMN_FILEID`, `ATTR_CMNEXT_PRIVATESIZE`, `ATTR_CMNEXT_EXT_FLAGS`, `FSOPT_ATTR_CMN_EXTENDED`, `EF_MAY_SHARE_BLOCKS`, and the order of attributes in a reply.
- `tmutil(8)` on the host: `Backups.backupdb` stores and `YYYY-MM-DD-HHMMSS.backup` folders, and `destinationinfo` and `listlocalsnapshots` for MIGR-01.
- Apple [Synchronizing files using file provider extensions](https://developer.apple.com/documentation/fileprovider/synchronizing-files-using-file-provider-extensions) and WWDC21 [Sync files to the cloud with FileProvider on macOS](https://developer.apple.com/videos/play/wwdc2021/10182/): replicated sync folders under `~/Library/CloudStorage`.
- Dropbox Help [Expected changes with Dropbox for macOS on File Provider](https://help.dropbox.com/installs/macos-support-for-expected-changes) and [How to clear the Dropbox cache folder](https://help.dropbox.com/delete-restore/cache-folder).
- Microsoft [Inside the new Files On-Demand experience on macOS](https://techcommunity.microsoft.com/blog/onedriveblog/inside-the-new-files-on-demand-experience-on-macos/3058922): the hidden `.ODContainer` folder beside the chosen OneDrive location.
- Apple Support [Add your Desktop and Documents files to iCloud Drive](https://support.apple.com/en-us/109344), for iCloud Drive under `~/Library/Mobile Documents`.
- Apple [`MenuBarExtra`](https://developer.apple.com/documentation/swiftui/menubarextra), [`Window`](https://developer.apple.com/documentation/swiftui/window), [`applicationShouldTerminate(_:)`](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/applicationshouldterminate(_:)), and [`applicationShouldTerminateAfterLastWindowClosed(_:)`](https://developer.apple.com/documentation/appkit/nsapplicationdelegate/applicationshouldterminateafterlastwindowclosed(_:)).
- The behaviour of `CFFIXED_USER_HOME` and of `O_DIRECTORY | O_NOFOLLOW` on a symlink (`ENOTDIR` on macOS) was confirmed on the host, not taken from documentation.

Sources used for the P4 research on 2 December 2026:

- Go 1.27.3 on the host: `go help cache`, and the sources `cmd/go/internal/cache/cache.go` (expiry constants, `Trim`, `trimSubdir`), `cmd/go/internal/cache/default.go` (`README` text), and `cmd/go/internal/clean/clean.go` (`-cache`, `-testcache`, `-fuzzcache`).
- [Announcing Rust 1.88.0](https://blog.rust-lang.org/2025/06/26/Rust-1.88.0/) and [rust-lang/cargo#14287](https://github.com/rust-lang/cargo/pull/14287): Cargo's automatic cache cleaning and its thresholds.
- [Manage the locations of project-generated files](https://help.apple.com/xcode/mac/current/en.lproj/deva52afe8a4.html) (Xcode help): what DerivedData holds.
- The installed tools' own help: `brew cleanup --help` (Homebrew 7.0.16), `npm help cache` (npm 11.19.1), and the host's `rename(2)` manual (`renameatx_np` flags).

Sources used for the Wave D next Homebrew P4 research on 5 December 2026:

- [brew(1) Manpage](https://docs.brew.sh/Manpage): `cleanup` age rule, `$HOMEBREW_CACHE`, `$HOMEBREW_CLEANUP_MAX_AGE_DAYS` default 120.
- Installed Homebrew 7.0.16 (`92a04e2811`): `Library/Homebrew/cleanup.rb` (`prune?`, `cleanup_cache`, `stale?`) and `Library/Homebrew/env_config.rb`.
- [npm-cache docs](https://docs.npmjs.com/cli/v11/commands/npm-cache) and host `npm help cache` (npm 11.19.1): self-healing cache; `clean` requires `--force`; no age retention.
- Host `pip3 cache --help` (pip 26.2.1): `purge` / `remove` only; no age retention.
- Apple [Using the file system effectively](https://developer.apple.com/documentation/foundation/using-the-file-system-effectively): temporary and caches directories may be purged by the system with no guaranteed timing.

Bright Data was not available in the 1 December session because the API token was rejected. Context7 required authorization in the 2 December session and was not used; the sources above were read directly. Prices and trademark status were not rechecked after 30 November 2026.

## 38. Decision and requirement change history

| Date | Change |
|---|---|
| 30 November 2026 | Stage 0 discovery recorded F01–F12, N01–N10, P1–P10, competitor and brand notes, and three local probes. No production code. |
| 1 December 2026 | Those documents were consolidated into this file. The Stage 0 markdown files were removed after their requirements and measurements were copied here. Probe sources moved to `tests/fixtures/stage0/`. |
| 1 December 2026 | DEC-ARCH-001, DEC-ARCH-002, DEC-SAFE-001, DEC-OS-001, and DEC-COM-001 recorded. Swift-only read-only Mac app started. |
| 1 December 2026 | Claude scratchpad location corrected from the current directory documentation. Scratchpads are retained. They are not the disposable-class candidate. |
| 1 December 2026 | Codex `sessions` layout marked unconfirmed against the current advanced-configuration page. |
| 2 December 2026 | Owner selected Rust with OS-specific native UIs (DEC-ARCH-003). DEC-ARCH-001 superseded and kept as history. DEC-ARCH-004 (C ABI), DEC-ARCH-005 (SQLite settings), and DEC-ARCH-006 (scan concurrency) recorded. DEC-OS-001 widened to name Intel. P1 redefined to validate the shared core. |
| 2 December 2026 | The Swift-only core (six Swift modules, root `Package.swift`, 12 XCTest cases) was replaced by the Rust workspace and the `apps/macos` Swift package after a backup (`~/.claude/backups/custos-pre-rust-migration-20261201T182738Z`, with checksums) and with the owner's baseline commit `006f3c1` in place. All 12 test intents were ported. Probe sources moved from `Tests/fixtures/stage0/` to `benchmarks/stage0/`. |
| 2 December 2026 | Directory opens changed to descriptor-relative `O_NOFOLLOW_ANY | O_RESOLVE_BENEATH`; section 14 and section 36 updated. Settings moved from `state.json` to SQLite with a one-time import; section 27 rewritten. New REQ-OS-0004, REQ-SEC-0005, REQ-SEC-0006, and REQ-PERF-0004. REQ-PERF-0001 now allows a bounded job queue while keeping two listing workers. |
| 2 December 2026 | Defects found and fixed during migration verification: a cancel issued before the scan thread started was ignored (fixed by `begin_scan`/`run_scan`); Swift strings containing NUL would have been truncated at the C boundary (fixed in the bridge); `O_NOFOLLOW` with `O_NOFOLLOW_ANY` returned `EINVAL` (descent uses only the latter). |
| 2 December 2026 | Independent review: APPROVE, no blocking findings. Fixed afterwards: the settings store now reads the SQLite header and uses a read-only probe before any read-write open (A1, with a hot-journal regression test that fails without the fix); the app applies a finished scan's view only for the current scan (A2); documentation counts corrected (A3). A4 and A5 recorded as open in section 36. |
| 2 December 2026 | Owner approved fixing A4 and A5 and adding the Menu Bar lifecycle. A4 fixed with a shared stop flag and A5 with `O_NOFOLLOW_ANY` on the root, each with a regression test that fails without the fix. Menu Bar lifecycle added (DEC-ARCH-007, REQ-UI-0006). Migration recoverability tested. Finding MIGR-01 recorded (section 27). Pre-existing layout defect UI-01 recorded. Swift 0.1 findings reconciled (section 36). Focused independent review: APPROVE; advisories 1 and 3 fixed. Read-only alpha roadmap added (section 34). |
| 2 December 2026 | Owner approved the hardening work and the read-only alpha items (RA-1 to RA-11). MIGR-01 re-checked: loss of data from the real `state.json` cannot be ruled out, no backup or snapshot exists, and nothing was reconstructed or changed. REQ-TEST-0001 test isolation added. Focused review advisories 2 and 4 fixed and 5 tested. Quit now records whether workers finished or the grace period ran out. UI-01 fixed. Added: the offline check script, runtime capability reporting with a containment check (F12), APFS private size and shared-block flags (F09), protected worktrees, backups, and sync roots with rule version `custos.rules.v2` (F10), accessibility names, and the F01 app-model scenario. Third independent review: CHANGES_REQUIRED with four blocking findings, all fixed, then APPROVE (section 35). Roadmap status in section 34. |
| 2 December 2026 | Product version 0.2.0, C ABI version 1, settings schema 1. |
| 2 December 2026 | Owner authorized RA-8 (class exclusion and preview freshness), metadata-only discovery of the real `~/.claude` and `~/.codex` (RA-5), and the remaining read-only alpha work. DEC-PROD-010 recorded; F03 implemented for classes with freshness status (`554f2eb`). Settings schema 2 adds `class_exclusions`; a schema 1 file is upgraded in place on first open, and earlier builds refuse schema 2. Added: quit and worker outcomes in the unified log (`9ec774b`), network attempt detection in the offline check (`1930c86`), the owner check (`49834cd`), and the unknown-class test (`842e647`). |
| 2 December 2026 | Fourth independent review: APPROVE with five advisories. A3, A4, and A5 fixed (`e240e44`, `1b45836`, `d64735d`); A1 and A2 are open in section 36. |
| 2 December 2026 | Product version 0.2.0, C ABI version 1, settings schema 2. |
| 2 December 2026 | Owner check: the open panel hang under the home redirect diagnosed; the check keeps the home folder, refuses to start beside another Custos, and uses `nc` for the DNS control in both network checks. |
| 2 December 2026 | The owner could not complete the owner check and left it; RA-3, the open panel pass of RA-7, and the Menu Bar click of RA-11 remain unverified. |
| 2 December 2026 | P4 researched: Go build-cache entries that Go's own trimmer would delete recommended as the first external class, with the P4–P6 plan in section 34. P4 not passed; nothing enabled. |
| 5 December 2026 | Owner approved product expansion DEC-01 through DEC-10 and preserved each ADD, EXTEND, LATER, and REJECT. Section 39 is the integrated scope. DEC-UX-001 records that no visual design is approved. No application code, settings, or user data changed. `mac-cleanup.sh` was read and was not executed. |
| 5 December 2026 | P4 step 1 (read-only) implemented in code: catalog `modified_at`, Go process name observation, verified `go-build` layout detector, `goBuildCacheEntry` finding kind under `custos.rules.v3`, eligibility reasons, plan downgrade to non-executable. Tests for exclusions and a generated-cache scan. P4 not passed (independent review and owner acceptance still required). Mutation remains off. |
| 5 December 2026 | DEC-PROD-011: owner will not run the interactive owner check; automation cannot complete Menu Bar extras, `NSOpenPanel`, or VoiceOver here. Those RA-3 / RA-7 / RA-11 person passes stay unverified and no longer block engineering. Script kept optional. |
| 5 December 2026 | P4 Medium review fixes landed: verified go-build roots no longer also appear as packageOrBuildDirectory; preview outdates when go exits after a scan that observed go; age matches Go's strict older-than rule; nested-root attribution. Acceptance tests: eligible set equals Go trim on fixtures; real go1.27.3 GOCACHE layout recognized. P4 still needs independent review and owner class acceptance before P5. |
| 5 December 2026 | P4 acceptance follow-up: real GOCACHE test points at a directory named go-build and ages a real cache file; packageOrBuildDirectory is kept when a verified cache has no eligible entries; goBuildCacheEntry findings are suppressed under protected owners. |
| 5 December 2026 | DEC-SAFE-002: owner accepted the Go build-cache trim class for P4 attribution. P5/P6 and product mutation remain gated by DEC-SAFE-001. |
| 5 December 2026 | P5 passed on generated fixtures: `renameatx_np` custody move/restore, disposable SQLite journal, fingerprint bind, replaced/symlink/cross-volume/occupied-identical/`go build` tests. Product mutation stays off pending review and owner authorization. |
| 5 December 2026 | P6 passed on generated fixtures: crash-table reconcile for planned/intent/confirmed, both-copies and neither-copy unresolved, identity mismatch skipped, rename-before-confirm advanced. Product mutation stays off. |
| 5 December 2026 | Independent safety review of P5/P6: reviewer APPROVE; security review Medium on disposable journal open fixed (exclusive create, NOFOLLOW, 0600, schema before application_id). Post-rename fingerprint mismatch rolls back. Product mutation still off. |
| 5 December 2026 | DEC-SAFE-003: owner authorized product Go build-cache move/restore through session, CLI, and C ABI under temp-GOCACHE fixture verification. Live owner `GOCACHE` move and Mac Move UI deferred at that decision. Purge and unattended stay off. |
| 5 December 2026 | Product path completion: custody list API (`list_custody` / `custos_session_list_custody` / `custos custody`), Swift bridge move/restore/list decode, CLI and FFI fixture tests, honest Mac copy and README for gated Go custody without a Move button. |
| 5 December 2026 | Wave A Mac UI: Cleanup Move wired to `CustosEngine.moveFinding` with per-item outcomes; Settings custody inventory/restore and retention location copy without expiry/purge claims; outdated root/activity conflict blocks Move; controlled `scripts/verify-gocache-custody.sh` added. Live owner `GOCACHE` remains deferred under DEC-SAFE-003 (no new DEC; no live verification claimed). |
| 5 December 2026 | Wave B alpha/validation gaps: `verify-offline.sh --guide` and `scripts/verify-offline-ui.sh` for seeded UI flows under network-kill without `NSOpenPanel`; DEC-PROD-011 gaps documented; §30 milestones synced to DEC-SAFE-002/003; P2/P3/RA-10 recorded as honest gaps; `benchmarks/README.md` and `run_scan_bench.py --rust` for warm-only RA-10 without `sudo purge`. Packet capture, clean account, cold/reference hardware, and person passes stay open or waived. |
| 5 December 2026 | Waves E/F/G gate documentation only: P9 exit checklist in section 32 and `packaging/macos/DISTRIBUTE.md` (ad-hoc only; no Developer ID secrets or pretend notarization); F06/F07/P7/REQ-AUTO automation prerequisites and foreground-only (DEC-ARCH-002) until P7; `docs/platforms.md` Windows-then-Linux adapter contract checklist with macOS-only `custos-platform`; README synced so it does not claim Win/Linux shells or notarized distribution. No scheduler, WinUI/GTK app, or signing script that claims success. Purge/unattended stay off; live owner `GOCACHE` stays deferred. |
| 5 December 2026 | Wave D start (REQ-CLEAN-0100): review-only `applicationCacheDirectory` for immediate `Library/Caches` children under `custos.rules.v5`; fixture tests; section 34 P4 attribution checklist. No publisher disposal contract grounded; P4 not passed; P5/P6/`PlannedAction::Move` stay off for this class. Live owner `GOCACHE` and purge remain deferred. |
| 5 December 2026 | Wave D next (REQ-CLEAN-0100 / REQ-CLEAN-0005): Homebrew download-cache age-prune chosen as next class (strongest public producer contract vs npm/pip/Apple temps). Review-only `homebrewCachePruneEntry` under `custos.rules.v6`; catalog `changed_at` (ctime); fixture parity with Homebrew 7.0.16 `prune?` for the 120-day download-named slice; `PlannedAction::Move` off. P4 partial (owner acceptance + independent review + brew dry-run / active-use still Missing). Bare `Library/Caches` children still lack a disposable contract. |
| 5 December 2026 | Wave D continuation: DEC-SAFE-004 accepts Homebrew age-prune for P4; `custos.rules.v7` enables fixture `verifiedDisposable` + `PlannedAction::Move`; session/CLI/FFI/Mac finding-driven Move reuses Go custody path; P5/P6 fixture tests for Homebrew; `scripts/verify-homebrew-prune-parity.sh` (disposable cache + producer `prune?`, not full `brew cleanup -n`). Active-use gate still Missing. Independent safety review and DEC-SAFE-005 recorded in section 35. Live owner Homebrew cache and purge stay deferred. Owner real Homebrew cache and live `GOCACHE` were not mutated. |
| 5 December 2026 | Owner asked to continue remaining work. Waves E (P9), F (P7), and G (platforms) stay **blocked on owner materials/decisions**: Developer ID / signing certificates, standing-consent / P7 design go-ahead, and Windows port start. Gate docs already exist (section 32 / `packaging/macos/DISTRIBUTE.md`, Wave F / P7 notes, `docs/platforms.md`). No product implementation in this step; notarization, scheduler, and Win/Linux adapters not started. |
| 5 December 2026 | Live owner `GOCACHE` verification attempt under DEC-SAFE-003 with owner consent for one trim-eligible move+restore. Default cache `~/Library/Caches/go-build` (sandbox `GOCACHE` override ignored): verified layout, no `go` process, ~65k trim-named single-link files, **zero** age-eligible (oldest ~4.06 days vs five days plus one hour). Ages not faked; **no mutation**; file count unchanged. Live move+restore still unverified. Not commercial cleanup-ready. |
| 2 December 2026 | Test results for the hardening code (after the third review's fixes), moved here from section 28 when the RA-8 results replaced them: `cargo nextest run --workspace` 98 passed (core 27, platform 15, scan 13, store 22, session 12, ffi 6, cli 3); AddressSanitizer 95 passed (the command omitted `-p custos-cli`); `swift test` 18 passed (7 bridge; 11 app: model and render, cancellation, quit during a scan, quit right after Cancel, quit right after Revoke, quit time-out recorded as unconfirmed, quit while idle, Menu Bar status line, no pane needs a window taller than a small screen, F01 revoke with two denied roots, default settings folder isolation); Swift under AddressSanitizer and ThreadSanitizer 18 passed in each; fuzzing for 60 s: `rules` 15,393,214 runs, `reducers` 702,501, `legacy_settings` 9,942,205, `grant_path` 8,230,384; 30 s after the A1–A5 fixes: 7,211,689; 124,421; 5,216,290; 3,528,588; 30 s on the final hardening code with the v2 rule names: 7,200,426; 104,906; 4,508,826; 3,209,949. No crash, no artifact, no sanitizer report. |

## 39. Approved product expansion, 5 December 2026

This section is the requirements baseline for DEC-01 through DEC-10. It does not describe the behavior of the current build. Section 35 still says what is implemented. No requirement below is implemented merely because it is approved.

The source reviewed for feature discovery was `/Users/minhaj/CleanMyMac/mac-cleanup.sh` (4,501 lines, read on 5 December 2026, not executed). It is a historical workflow. It is not a specification, and its Bash actions are not ported.

### 39.1 How to read an ADD, EXTEND, LATER, or REJECT

| Decision | Meaning here |
|---|---|
| ADD | The capability enters the requirements and a phase. Work has not started. |
| EXTEND | An existing canonical requirement grows. The previous text remains. The new part is not implemented unless the status says Partial and names the older slice. |
| LATER | The capability stays required and stays deferred until its dependencies, a supported mechanism, and a separate qualification exist. |
| REJECT | The capability or the unsafe method is out of the product. The reason stays in this section. |

### 39.2 Shared contract

These fields apply to every requirement in this section.

| Field | Contract |
|---|---|
| Operating systems | macOS first. Windows and Linux wait for phase 9 and a real adapter. `custos-platform` still fails the build on a target with no adapter (REQ-OS-0004). |
| Authorization | Recording the requirement does not authorize coding it, mutating files, adding a privileged helper, or touching real user data. |
| Safety | Sections 8 and 22 still apply. Unknown stays non-actionable. Ownership, age, size, extension, location, session completion, a missing process, and a user grant do not each authorize deletion. |
| Recovery | Where recovery is promised, the action is a same-volume identity-bound move into custody after P5 and P6. A producer-managed cleanup command is a different operation type. It is not described as recoverable unless recovery was actually shown. |
| Quarantine | A same-volume move is not freed space (F09). |
| Acceptance | The negative cases named in the requirement, on generated fixtures, with no change to protected bytes. Those tests do not exist yet. |
| Verification | Not verified, except where a Partial row names tests that already cover the older slice. |
| Privacy | Default scan remains metadata-only (REQ-SEC-0001). Reading file contents, hashing, or opening a database is a separate authorized operation. |
| Appearance | The visual system is DEC-UX-002 / `apps/macos/DESIGN.md`. The functional rows below select no color, type, logo, or layout. |

A destructive operation for a new class also needs, before it can be enabled: eligibility conditions, an identity check, an authorization boundary, failure modes, a recovery guarantee, and acceptance tests. That is the same gate as DEC-SAFE-001.

### 39.3 Phases and the existing milestones

Phases 0–9 are a dependency order. They do not replace RA-1–RA-11 or P1–P10, and they do not all have to finish before the first commercial Mac release.

| Phase | Work | Existing gate | Parallel work that stays safe |
|---|---|---|---|
| 0 | Keep the Rust core, macOS shell, C ABI, SQLite settings, scan coordinator, Menu Bar lifecycle, and test isolation. | Done as architecture. Do not rebuild it. | None required. |
| 1 | Finish the read-only alpha where still open: RA-1 packet capture and RA-10 reference/cold runs. Person-driven RA-3 / RA-7 / RA-11 owner-check steps are waived (DEC-PROD-011) and stay unverified. | Milestone 1 (partial; person passes not claimed). | No expansion feature. |
| 2 | P4, P5, and P6 passed for the Go build-cache trim class on generated fixtures (DEC-SAFE-002). Product Go move/restore is authorized for session/CLI/FFI and Mac Move/custody UI under fixture verification (DEC-SAFE-003). Live owner `GOCACHE` move+restore still unverified (5 December 2026 no-eligible probe); purge/unattended still off. | Milestones 2 and 3. | Read-only detectors that do not read file contents and do not weaken REQ-SEC-0001. |
| 3 | AI-agent, developer-tool, project-artifact, package-manager, container, and local-model capabilities. Cleanup only per qualified class. | After phase 2 for any removal. | Metadata inventory of a verified layout. |
| 4 | General caches, temporary files, logs, installers, downloads, large files, duplicates, directory ranking, and storage growth. | After phase 2 for any removal. Useful without an AI tool. | Metadata ranking inside an already granted folder. |
| 5 | Application inventory, ownership evidence, supported uninstall, leftovers, and shortcuts. | After phase 2 for any removal. | Read-only inventory from supported metadata. |
| 6 | Process, startup, background-task, service, extension, and permission inventory. Control stays LATER. | Supported APIs only. | Reporting the current app's own observable permissions. |
| 7 | P7 scheduling, retention, budgets, and user-authorized rules. | Milestone 4. F06, F07, REQ-AUTO-0002. | None until P7. |
| 8 | Commercial Mac release of the qualified MVP subset below. P9 and P10. | Milestone 5. | Signing and the reference-machine runs. |
| 9 | Windows, then one Linux desktop, on this core. | P8. REQ-OS-0100, REQ-OS-0200. | Compile checks of the portable crates, which already pass. |

Practical overlap: after phase 1, a read-only inventory can be designed while phase 2 is in progress. Content hashing, uninstallation, emptying Trash, detaching disk images, and any producer cleanup command wait for their own qualification. They are not part of that overlap.

### 39.4 First commercial macOS MVP

Included, once each one is qualified. None of these is commercially ready now.

- Intelligent disk scanning, which the read-only scanner begins.
- Storage analyzer (REQ-STOR-0001 and the F09 labels).
- Qualified application-cache cleanup (REQ-CLEAN-0100).
- Qualified temporary-file cleanup (REQ-DISK-0002).
- AI-agent discovery and storage analysis (REQ-MANAGE-0001, REQ-MANAGE-0002, REQ-AI-0002).
- Qualified AI-agent cleanup (REQ-AI-0011), only for a class that passed P4–P6.
- Supported developer cleanup (REQ-DEV-0001), only per qualified class.
- Application inventory (REQ-APP-0001).
- Leftover detection (REQ-CLEAN-0101).
- Cleanup preview and exclusions (F03, already implemented for the read-only preview).
- Quarantine and recovery (F04, F05, REQ-REC-0001).
- Cleanup history and verified receipts (F08, E22).
- Menu Bar behavior (REQ-UI-0006). The visual mark is not approved.
- Basic background resource reporting (REQ-BG-0001, REQ-HEALTH-0001).
- Supported permission inventory (REQ-PERM-0001).

Conditional, and only if feasibility and safety qualification succeed:

- Basic supported application uninstallation (REQ-CLEAN-0101, REQ-APP-0007).
- Local AI model management (REQ-AI-0010).

Later than this MVP:

- Advanced automation (phase 7).
- Comprehensive system-service management (REQ-BG-0007).
- Advanced permission and AI access governance (REQ-PERM-0004, REQ-AI-0015, Protect).
- Windows and Linux applications (phase 9).

A public page must not describe an unimplemented or unverified item as available.

### 39.5 Module boundaries

No new crate is justified yet. The expansion uses the modules that already exist.

| Module | New responsibility, when a requirement is built | Stays out |
|---|---|---|
| `custos-core` | Ownership grades, versioned rules, eligibility, the read-only plan. | Filesystem and process I/O. |
| `custos-scan` | Metadata walks. A future authorized hash is a separate entry point and is off by default. | Reading contents during an ordinary scan. |
| `custos-platform` | macOS metadata: bundles, signatures, receipts, processes, volumes, disk images, Trash listing. | Another operating system's adapter. Stub success. |
| `custos-store` | Later journal and observation tables in the same SQLite file. A newer `user_version` still refuses an older binary. | A second database product. |
| `custos-session` | One application service for every shell. | A daemon. |
| `custos-ffi`, `custos-cli`, `apps/macos` | Expose a capability only after the core has it. | A visual redesign (DEC-UX-001). |

REQ-OWN-0001. The Application Resource Graph relates application identities, bundles, executables, processes, install records, receipts, Application Support, caches, logs, preferences, containers, group containers, background helpers, startup items, scheduled tasks, supported permission references, shared dependencies, agent sessions, workspaces, local models, Dock items, shortcuts, historical observations, and cleanup or recovery records. An edge stores the evidence that created it. An observed association is not confirmed ownership. **Planned. Phase 5. Not implemented.**

### 39.6 General disk cleanup (DEC-01)

User-created files are not disposable because they are old, large, have a given extension, or sit in Downloads or on the Desktop. Trash, disk images, and temporary files also require an in-use check, an authorization, a recovery story, and a native mechanism.

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-DISK-0001 | C02 ADD | Discover user logs under a granted home Library Logs location and apply an explicit retention rule. Recent diagnostics stay. System logs are not this requirement. | 4 | Not implemented |
| REQ-DISK-0002 | C04 ADD | Discover temporary files. Skip files in use and files newer than the qualified retention. Cleanup waits for P4–P6. | 4 | Not implemented |
| REQ-DISK-0003 | C05 ADD | Discover user crash reports and diagnostic files. Keep a stated recent window. System diagnostic reports are not included. | 4 | Not implemented |
| REQ-DISK-0004 | C06, C07, C10 ADD | Discover old DMG, PKG, and ZIP files, incomplete downloads, and old macOS installer files. Discovery is not eligibility. | 4 | Not implemented |
| REQ-DISK-0005 | C08, C09 ADD | Discover old screenshots and old downloads. Age, size, and folder do not make them disposable. | 4 | Not implemented |
| REQ-DISK-0006 | C11 ADD | Discover application update caches, including Sparkle caches, and clean only a publisher-qualified subset. | 4 | Not implemented |
| REQ-DISK-0007 | C12 ADD | List Trash through the platform Trash facility. Emptying Trash is a purge and needs a separate consent from a recoverable move. Items in use stay. | 4 | Not implemented |
| REQ-DISK-0008 | C13, C14 ADD | Discover broken symbolic links and empty directories inside a granted root. Do not follow links (REQ-OS-0002). Removal of an empty directory waits for qualification and must not delete a directory that is a package, a mount, or a protected marker. | 4 | Not implemented |
| REQ-DISK-0009 | C15 ADD | List mounted disk images. Detach only with explicit authorization, and never with a force flag while the image is busy. | 4 | Not implemented |
| REQ-DISK-0010 | C03 LATER | System log management. Deferred until an OS disposal contract and the needed privilege exist (REQ-CLEAN-0102). | Later | Not implemented |
| REQ-DISK-0011 | C17 LATER | System software update file management. Same gate as REQ-DISK-0010. | Later | Not implemented |
| REQ-DISK-0012 | C18 LATER | Rosetta translation cache management. Deferred. No evidence yet that a supported reset exists which Custos can reverse. | Later | Not implemented |
| REQ-DISK-0013 | C16 REJECT | Do not remove language packs or any other resource from a signed application bundle. TN2206 tells developers to treat a signed bundle as read-only. Its note that deleting files inside `.lproj` may leave the signature valid does not make that a cleanup operation. | — | Rejected |

### 39.7 Applications (DEC-02, DEC-09)

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-APP-0001 | A01, A03, A04 ADD | Inventory installed applications from supported bundle and Launch Services metadata. Record bundle identifier, publisher, and signature team identifier when the platform reports them. Missing metadata stays unknown. | 5 | Not implemented |
| REQ-APP-0002 | A02 ADD | Report application size from bundle and related confirmed resources. Shared and unknown resources are not added into one application's private size. | 5 | Not implemented |
| REQ-APP-0003 | A05 ADD, E21 EXTEND | Show last-used or usage only when a supported metadata source provides it. Otherwise say unknown. Absence of a date is not "unused". | 5 | Not implemented |
| REQ-APP-0004 | A06 ADD | An unused-application recommendation is a review finding. It does not authorize uninstall. | 5 | Not implemented |
| REQ-APP-0005 | A09–A16, E05 ADD | Inventory Application Support, Containers, Group Containers, preferences, ByHost preferences, Saved Application State, autosave, HTTP storage, WebKit data, cookies, application logs, crash reports, hidden application directories, and XDG data and config directories. Classify each as confirmed, probable, shared, unknown, or system-managed. | 5 | Not implemented |
| REQ-APP-0006 | A18, S12 ADD | Inventory installer receipts and package-manager records. A receipt is evidence of installation, not proof that every related folder is disposable. | 5 | Not implemented |
| REQ-APP-0007 | A19 ADD | Prefer an official publisher uninstaller when one is identified. Record its result. Do not claim the publisher's uninstaller is recoverable. | 5 | Not implemented |
| REQ-APP-0008 | A21 ADD, E06 EXTEND | Reinstallation readiness says whether a supported source, receipt, or package-manager record is known. It does not download anything. | 5 | Not implemented |
| REQ-APP-0009 | A17 LATER | Plugins, frameworks, and extensions. Deferred until ownership evidence is reliable. | Later | Not implemented |
| REQ-APP-0010 | A20 LATER | Application reset. Deferred. Resetting preferences and containers is user-data deletion and needs its own recovery contract. | Later | Not implemented |
| REQ-APP-0011 | S13 LATER | Supported package-receipt removal. Deferred. Inventory is REQ-APP-0006. Removing a receipt is not part of ordinary leftover cleanup. | Later | Not implemented |

REQ-CLEAN-0101 carries A07 and A08. Uninstall order is: official uninstaller, then supported package-manager uninstall, then qualified native removal, then reconciliation. A missing application is weak evidence that a folder is an orphan.

### 39.8 Developer cleanup (DEC-03)

REQ-DEV-0001. Phase 3. Not implemented. Inventory and classify the following ecosystems. A cache path is a discovery signal. Cleanup uses the producer's own command when one exists, and only after that class is qualified. Generic recursive deletion is not the implementation.

| Proposal | Ecosystem | What may be classified |
|---|---|---|
| D01 | Node.js | npm, Yarn, pnpm, and Bun caches |
| D02 | Python | pip, uv, Poetry, Hatch, and Conda |
| D03 | Go | Build caches and module caches |
| D04 | Rust | Cargo registry and build artifacts |
| D05 | Swift | SwiftPM, CocoaPods, and Carthage |
| D06 | Java and Kotlin | Maven and Gradle caches |
| D07 | Scala | Ivy2, SBT, and Coursier |
| D08 | Dart and Flutter | Pub caches and generated artifacts |
| D09 | Deno | Dependency and module caches |
| D10 | Ruby | Package caches and old gems |
| D11 | PHP | Composer caches |
| D12 | Homebrew | Download caches, old versions, and unused dependencies |
| D13 | Nix | Store inventory and supported garbage collection |
| D14 | Xcode | DerivedData, build products, and Device Support |
| D15 | Android SDK | System images, build tools, and emulator resources |
| D16 | iOS Simulator | Devices, runtimes, caches, and logs |
| D17 | VS Code | Extension inventory and obsolete extension versions |
| D18 | JetBrains | IDE caches and obsolete versions |
| D19 | Docker | Images, containers, volumes, and build caches |
| D20 | Project artifacts | The directory names listed in REQ-DEV-0002 |

D03 does not widen the section 34 P4 candidate. That candidate is still only the Go build-cache files Go 1.27.3 would trim. The Go module cache stays out of that candidate because recovery needs the network. D04 stays under REQ-CLEAN-0005: Cargo already cleans its own cache. D12, D13, and D19 are producer-owned operations. Docker volumes, Xcode Archives, and dSYM files are protected, not cleanup classes. A Nix garbage collection or a `docker system prune` is not a Custos restore.

REQ-DEV-0002. Phase 3. Partial. Discovery signals include `node_modules`, `.next`, `.turbo`, `.parcel-cache`, `.angular`, `.nuxt`, `.output`, `.svelte-kit`, `__pycache__`, `.pytest_cache`, `target`, `.venv`, `venv`, `.build`, and `DerivedData`. Rules now treat `node_modules`, `__pycache__`, `.build`, `DerivedData`, `.next`, `go-build`, `.turbo`, `.parcel-cache`, `.angular`, `.nuxt`, `.output`, `.svelte-kit`, `.pytest_cache`, `.venv`, and `venv` as review-only (REQ-CLEAN-0001). `target` stays unclassified because ambiguous names such as `dist`, `build`, `target`, and `vendor` are not treated as caches. None of these names proves disposability. Also weigh manifests, lockfiles, producer version, workspace state, current activity, whether the project can be rebuilt, shared ownership, and recovery. Source, Git worktrees, and uncommitted work stay protected (F10).

### 39.9 AI applications and agents (DEC-04)

High-priority work is phase 3 and stays non-destructive until that class passes phase 2. Medium-priority work follows the high-priority inventory in the same phase. Later items stay deferred.

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-AI-0001 | AI01 ADD | Inventory supported AI applications. A target with no verified layout produces a gap, not a cleanup action. | 3 | Partial: Claude Code, Codex, and Copilot CLI layouts are inventoried; other targets remain gaps |
| REQ-AI-0002 | AI03, ST08 EXTEND | Break down storage for an agent layout that was actually recognized. Claude Code, Codex, and Copilot CLI reports today carry layout counts, not a full storage breakdown. | 3 | Partial |
| REQ-AI-0003 | AI04 ADD | Discover temporary agent artifacts by a verified layout. A directory named like a cache is not disposable. | 3 | Not implemented |
| REQ-AI-0004 | AI06 ADD | Abandoned-workspace detection requires positive lifecycle evidence. A missing process is not that evidence. | 3 | Not implemented |
| REQ-AI-0005 | AI07 ADD | Agent-generated build artifacts stay project artifacts (REQ-DEV-0002) unless a verified rule says the agent produced them and they can be rebuilt. | 3 | Not implemented |
| REQ-AI-0006 | AI11 ADD | Checkpoints and file history stay protected by default. Claude state directories are already protected as a class. Per-checkpoint management is not implemented. | 3 | Partial |
| REQ-AI-0007 | AI12 ADD | Agent caches and debug logs are review items until a producer retention rule qualifies a subset. | 3 | Not implemented |
| REQ-AI-0008 | AI15, AI14 ADD | Inventory agent and MCP background tasks. Do not terminate them based on name or CPU. | 3 | Not implemented |
| REQ-AI-0009 | AI16 ADD | Report resource use of a process only after it is attributed to an agent with evidence. Name collision stays an active hold, as REQ-MANAGE-0003 already does for `claude` and `codex`. | 3 | Not implemented |
| REQ-AI-0010 | AI17, AI18, AI19 ADD; E17 EXTEND | Inventory local models. Separate manifests, shared blobs, active models, dependencies, and allocation. An unused-model line is a recommendation. Prefer the producer's model tool over deleting a model directory. Conditional for the commercial MVP. | 3 | Not implemented |
| REQ-AI-0011 | AI22, AI23 ADD | Eligibility uses lifecycle evidence. Removal of a qualified artifact still waits for P4–P6 and stays off in this tree. | 3, after phase 2 | Not implemented |
| REQ-AI-0012 | AI20 ADD, E15 EXTEND | Show download or rebuild cost when a supported source can state it. An unknown cost stays unknown. | 3 | Not implemented |
| REQ-AI-0013 | AI25 ADD | Inventory agent-related containers and sandboxes. Persistent volumes stay protected (REQ-DEV-0001). | 3 | Not implemented |
| REQ-AI-0014 | AI21 LATER | Agent session retention policies. Deferred to phase 7. | 7 | Not implemented |
| REQ-AI-0015 | AI24 LATER | AI application permission inventory. Deferred to phase 6, under the same limits as REQ-PERM-0001. | 6 | Not implemented |
| REQ-AI-0016 | E07, E08 ADD | Agent Completion Reconciliation. A completed, interrupted, resumed, forked, or abandoned session is judged only from evidence the adapter actually has. None of those states, alone, authorizes deletion. Conversations, memories, checkpoints, credentials, source, configuration, and active workspaces stay protected. | 3 | Not implemented |

REQ-MANAGE-0004 already implements Claude scratchpad recognition and retains those directories (AI05 EXTEND). Other agents are not included. REQ-MANAGE-0006 carries AI02, AI08, and AI09 and is still planned. REQ-MANAGE-0007 carries AI10. A `.git` file is already protected as a linked worktree marker (F10). Worktree management is not implemented. REQ-MANAGE-0008 carries AI13 and is still planned. Secrets in MCP configuration stay unread.

### 39.10 Browsers and communication applications (DEC-05)

Supported browsers, when a layout is verified: Safari, Chrome, Brave, Firefox, Edge, and Arc. Supported communication and productivity applications, when a layout is verified: Slack, Discord, Teams, Zoom, Telegram, WhatsApp, Signal, Notion, and Spotify. Profiles, authentication state, saved passwords, local documents, communication history, offline media, user recordings, and attachments are protected. A folder named cache is not enough. Do not modify a third-party database with undocumented SQL.

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-BROWSER-0001 | B01, B02 ADD | Inventory browser caches, including GPU and shader caches, per verified profile. | 4 | Not implemented |
| REQ-BROWSER-0002 | B03 ADD, E18 EXTEND | Profile-aware cleanup never treats the profile root as a cache. Authentication and stored passwords stay protected. | 4 | Not implemented |
| REQ-BROWSER-0003 | B04 ADD | Leftovers of an uninstalled browser require the ownership evidence in REQ-OWN-0001. | 4 | Not implemented |
| REQ-BROWSER-0004 | B05 ADD | Obsolete extension data is a review finding until the extension identity is confirmed unused. | 4 | Not implemented |
| REQ-BROWSER-0005 | B08 ADD | Inventory messaging-application caches and clean only a qualified subset. | 4 | Not implemented |
| REQ-BROWSER-0006 | B11 ADD | Discover Zoom recordings and label them as user recordings. Discovery does not authorize deletion. | 4 | Not implemented |
| REQ-BROWSER-0007 | B06 LATER | Browser download-history management. Deferred. | Later | Not implemented |
| REQ-BROWSER-0008 | B07 LATER | Cookies and website-storage management. Deferred. Privacy cleanup needs its own authorization and an audit record. | Later | Not implemented |
| REQ-BROWSER-0009 | B09 LATER | Local mail attachment management. Deferred. | Later | Not implemented |
| REQ-BROWSER-0010 | B10 LATER | Mail index rebuilding. Deferred. It is maintenance, not storage recovery. | Later | Not implemented |
| REQ-BROWSER-0011 | B12 LATER | iMessage attachment analysis. Deferred. | Later | Not implemented |
| REQ-BROWSER-0012 | B13 LATER | Offline media storage management. Deferred. | Later | Not implemented |

### 39.11 Background activity (DEC-06)

States that must stay distinct: installed, loaded, running, disabled, missing, inactive, shared, system-managed, and unknown. Do not terminate a process or disable a helper because of its name, its CPU, or an application that appears to be missing. Where the OS has no management API, report the capability as unavailable and point to the system setting. Do not add a daemon, a privileged helper, or a continuous scanner (REQ-AUTO-0001).

`SMAppService` registers helpers inside the calling application's own bundle. It does not manage another vendor's login items or launch agents (`https://developer.apple.com/documentation/servicemanagement/smappservice`, read 5 December 2026).

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-BG-0001 | BG01, BG02, BG11, BG15 ADD | Inventory running applications and background processes, with CPU and memory when the platform reports them, and attribute a process to an application only with evidence. The current probe answers only whether a process is named `claude` or `codex` (REQ-SEC-0003). That probe is not this inventory. | 6 | Not implemented |
| REQ-BG-0002 | BG03, BG04, BG05 ADD | Inventory login items, LaunchAgents, and LaunchDaemons from supported metadata. Listing is not disabling. | 6 | Not implemented |
| REQ-BG-0003 | BG06 ADD | Discover helpers whose owning application is confirmed absent. A name mismatch is not confirmation. | 6 | Not implemented |
| REQ-BG-0004 | BG07 ADD | Background Task Management inventory only where a supported API exists. Otherwise report unavailable. Do not call `sfltool`. | 6 | Not implemented |
| REQ-BG-0005 | BG08, BG09 ADD | Inventory scheduled tasks and detect application updaters. Detection is not termination. | 6 | Not implemented |
| REQ-BG-0006 | BG10 ADD | Inventory system extensions through a supported API. A missing API yields unknown. | 6 | Not implemented |
| REQ-BG-0007 | BG12, BG13, BG14 LATER | Supported termination, disabling, and orphaned-service removal. Deferred until a documented mechanism and a separate authorization exist. | Later | Not implemented |

### 39.12 Permissions and references (DEC-07)

Custos must not claim it can list or revoke every third-party permission. An unobservable state is unavailable or unknown. Direct management that the OS does not offer becomes a user-guided System Settings handoff. Do not edit the TCC database, weaken SIP, or bypass Full Disk Access.

Apple documents `tccutil reset` for making the system prompt again during development of the caller's own access (`https://developer.apple.com/documentation/xcode/resetting-access-to-protected-resources-in-macos`, read 5 December 2026). That command is not this product's revocation feature. S09 stays LATER and, if it is ever built, has to use a supported mechanism and must not SQL-write `TCC.db`.

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-PERM-0001 | S01–S07 ADD | Inventory Full Disk Access, Accessibility, camera, microphone, screen recording, Files and Folders, and Automation only inside a supported boundary. Per-application enumeration that the OS does not allow stays unknown. | 6 | Not implemented |
| REQ-PERM-0002 | S14 ADD | Report SIP status and other security posture the OS exposes for reading. Reporting does not change the setting. | 6 | Not implemented |
| REQ-PERM-0003 | S08 LATER | Orphaned permission-reference management. Deferred. | Later | Not implemented |
| REQ-PERM-0004 | S09 LATER | Supported permission revocation. Deferred. | Later | Not implemented |
| REQ-PERM-0005 | S10 LATER | Firewall application-rule management. Deferred. | Later | Not implemented |
| REQ-PERM-0006 | S11 REJECT | Do not bulk-delete Keychain credentials. | — | Rejected |
| REQ-PERM-0007 | S15 REJECT | Do not bulk-remove `com.apple.quarantine` or other Gatekeeper attributes. | — | Rejected |
| REQ-PERM-0008 | S16 REJECT | Do not delete the OCSP cache as a cleanup operation. | — | Rejected |

Dock and shortcut proposal identifiers UI01–UI08 are not finding UI-01.

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-REF-0001 | UI01, UI02 ADD | Detect a Dock item whose application is confirmed missing, and remove it only by a supported user-guided action. Removing a shortcut is not uninstalling the application. | 5 | Not implemented |
| REQ-REF-0002 | UI05 ADD | Discover stale shortcuts the same way. Do not edit an undocumented Dock or recent-items database. | 5 | Not implemented |
| REQ-REF-0003 | UI03, UI04 LATER | Notification preference inventory and orphaned notification settings. Deferred. | Later | Not implemented |
| REQ-REF-0004 | UI06, UI07 LATER | Recent-application and Finder recent-history management. Deferred. | Later | Not implemented |
| REQ-REF-0005 | UI08 LATER | Open With duplicate references. Deferred. Rebuilding the Launch Services database is not approved as the implementation. | Later | Not implemented |

### 39.13 Storage and health (DEC-08)

F09 remains the byte vocabulary: logical, unique logical, unique allocated, potentially reclaimable, quarantined, and observed free-space change. ST10, ST11, and ST12 extend that vocabulary. They do not replace it. A treemap, if built, is a function. DEC-UX-001 leaves its appearance unselected.

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-STOR-0001 | ST02, ST03, ST09 ADD | Rank directories inside a granted root, including a project breakdown, and support a treemap interaction without prescribing its pixels. | 4 | Not implemented |
| REQ-STOR-0002 | ST06 ADD | Discover old files as a review ranking. Age is not eligibility. | 4 | Not implemented |
| REQ-STOR-0003 | ST13 ADD, E09 EXTEND | Storage growth history compares completed scans of the same root identity. A missing prior scan is unknown, not zero growth. | 4 | Not implemented |
| REQ-STOR-0004 | ST14 ADD | A low-space or growth alert uses the volume figure already labeled as not reclaimable, plus the granted-root totals. It does not start a cleanup. | 4 | Not implemented |
| REQ-STOR-0005 | ST15 ADD | An external disk is scanned only when the user grants it, with the same containment rules. | 4 | Not implemented |
| REQ-STOR-0006 | ST16 ADD | Report Time Machine local snapshots when the OS provides a supported read. Do not delete snapshots. | 4 | Not implemented |
| REQ-STOR-0007 | ST17 ADD | Report swap and other system-managed storage the OS exposes. Deletion is REQ-HEALTH-0004. | 4 | Not implemented |
| REQ-STOR-0008 | ST18 ADD, E19 EXTEND | Report a cloud-sync footprint. Evicting a local copy is not deletion, and it must be labeled as such, because the server copy and other devices may remain. Sync roots stay protected (F10). | 4 | Not implemented |
| REQ-STOR-0009 | E16 ADD | Container and virtual-machine storage analysis. Volumes and images that hold user data stay protected until a producer contract says otherwise. | 4 | Not implemented |
| REQ-SCAN-0001 | E10 ADD | Incremental scanning may use a filesystem event as a dirty hint and then rescan. It does not authorize a background scanner (REQ-AUTO-0001). The current product does not watch folders. | 4 | Not implemented |
| REQ-SCAN-0002 | ST05 EXTEND | Authorized content identity uses metadata grouping, hard-link awareness, then BLAKE3 of the bytes the user allowed, then an equality check and an identity re-check before any cleanup authorization. This mode is off in the default scan. | 4 | Not implemented |

REQ-CLEAN-0103 carries ST04 and ST05. F09 already carries ST01, ST10, ST11, and ST12 for the labels and the APFS fields the scanner reads. Which other files share blocks, snapshot usage, and online-only placeholders remain unmeasured (P3).

| ID | Proposal | Behavior | Phase | Status |
|---|---|---|---|---|
| REQ-HEALTH-0001 | H01–H07 ADD | Report CPU, memory, disk capacity, supported disk health, battery, and thermal conditions, warn on low space, and list applications that are consuming resources. Keep this separate from cleanup. Do not claim a speedup the measurement did not show. Host memory, model, and volume availability are already shown and are not this monitor. | 4 | Not implemented |
| REQ-HEALTH-0002 | E25 ADD | Custos reports its own resident memory, file descriptors, and scan activity, and does not hide its own files from the inventory. | 8 | Not implemented |
| REQ-HEALTH-0003 | H08–H11 LATER | Supported DNS-cache maintenance, Spotlight reindex assistance, font troubleshooting, and other supported maintenance. Deferred. Each one is maintenance, not a reclaimable-byte claim. | Later | Not implemented |
| REQ-HEALTH-0004 | H12–H15 REJECT | Do not change system visual effects, purge RAM or offer a memory booster, delete CoreDuet databases, or delete swap and sleep-image files. | — | Rejected |

### 39.14 Cross-cutting enhancements

| ID | Proposal | Where it lives | Phase | Status |
|---|---|---|---|---|
| REQ-CLEAN-0006 | E20 ADD | Before a move, detect a conflict: file in use, identity changed, shared ownership, protected class, or a producer command already responsible. A conflict skips the item and explains why. | 2 | Not implemented |
| REQ-CLEAN-0007 | E23 ADD | Import of an existing exclusion list is a reviewed mapping onto Custos path and class exclusions. A blind load of `~/.mac-cleanup-exclude` is not accepted. The import must not widen what may be deleted. | 4 | Not implemented |
| REQ-AUTO-0004 | E14 ADD | A storage budget names a root, a class, a cap, and a window. It is standing consent and waits for phase 7 (REQ-AUTO-0002). | 7 | Not implemented |

E11 extends REQ-CLEAN-0001: rules stay versioned, and a rule names the producer version it was checked against. An unknown version yields no executable action. The current rule set is `custos.rules.v7`; the Go build-cache detector is pinned to Go 1.27.3 and the Homebrew age-prune detector to Homebrew 7.0.16 in their eligibility reasons. Bare `Library/Caches` inventory under REQ-CLEAN-0100 still has no per-app producer pin.

E12 and E13 extend REQ-REC-0001. The disposable journal and interruption reconcile are fixture-complete under P5/P6; they are not yet merged into the settings database or exposed as product mutation.

E22 extends F08. A verified cleanup receipt records the evidence, the identity, the outcome, and how to recover. The current activity log is not that receipt. Grant, scan, cancel, revoke, and import events remain what they are.

E24 extends REQ-AUTO-0002. Automation carries a resource budget: item count, byte cap, and a pause. Those caps are still not implemented.

E01 through E04 are REQ-OWN-0001. Install lifecycle, a per-application manifest, historical ownership, and shared-dependency edges are stored as evidence, not as permission to delete.

### 39.15 What the script does that Custos will not copy

Read-only review of `mac-cleanup.sh` on 5 December 2026. The script was not run.

The script's removal core (`safe_remove`) refuses an empty path, `/`, and the home directory. Its dry-run branch returns before `mv` or `rm` in that function. It still adds the measured size to a freed-byte total during dry-run, which is the wrong reclaim claim even when no byte was moved (F09). Quarantine is `mv` into `~/.mac-cleanup-staging`, and on failure it copies and then `rm -rf`. Paths under `/Library`, `/private`, and `/var` are removed with `sudo`. Aged cleanup deletes empty directories afterward. Failures are often discarded with `2>/dev/null || true`. `-y` skips ordinary confirmations. `-p` writes no log and is described as leaving no trace of the script.

Those mechanisms are prohibited for Custos: a dry-run that is accounted as reclaimed space, quarantine by copy-and-delete, generic recursive deletion, suppressed failures, unrestricted automatic confirmation, privileged recursive removal, and deleting history to conceal the operation.

The script also performs operations outside the approved decisions, or performs an approved area in a rejected way. They are unapproved observations. They are not requirements.

| Script behavior | Lines observed | Disposition |
|---|---|---|
| Deletes Xcode Archives and the whole Maven local repository, pnpm store, and Go module cache | about 1479–1497 | Not adopted. Archives are protected. Those stores are producer-managed and are not generic delete targets. |
| Ejects every mounted disk image with `hdiutil detach -force` | about 1189–1227 | Not adopted. REQ-DISK-0009 refuses a force detach of a busy image. |
| Removes `.lproj` directories from signed applications | about 2045–2094 | Rejected. REQ-DISK-0013. |
| Reads and resets TCC clients with `sqlite3` and `tccutil reset All` | about 2684–2723 | Not adopted. REQ-PERM-0004 stays later. SQL against `TCC.db` is prohibited. |
| Deletes orphaned Keychain items | about 3271 | Rejected. REQ-PERM-0006. |
| Removes `com.apple.quarantine` under Applications and Downloads | about 3581–3598 | Rejected. REQ-PERM-0007. |
| Deletes OCSP cache data | about 3382 | Rejected. REQ-PERM-0008. |
| Resets CoreDuet databases with `sudo rm` | about 3524–3541 | Rejected. REQ-HEALTH-0004. |
| Flushes DNS, font caches, and rebuilds Launch Services with `lsregister -kill` | about 3544–3574 | Not adopted. Related proposals are LATER and do not name these commands. |
| Writes Dock and accessibility animation defaults | about 4313–4322 | Rejected. REQ-HEALTH-0004. |
| Spotlight reindex with `mdutil -E` | about 4342 | Not adopted. REQ-HEALTH-0003 stays later. |
| Adobe caches, Quick Look thumbnails, and Dropbox or Google Drive caches as delete targets | about 1542, 1678, 2010 | Not adopted. Sync roots stay protected. |
| Privacy mode that suppresses logs | about 31–36 and 117–124 | Not adopted. F08 requires a local history. Concealing it is prohibited. |

Sleep-image and swap handling in the script is a report, and the script comments say they are not auto-removed (about 4260–4278). Reporting is REQ-STOR-0007. Deletion remains rejected.

### 39.16 Feasibility limits recorded with this approval

Checked 5 December 2026.

- Signed bundles: Apple Technical Note TN2206, archived, says bundles should be treated as read-only after signing, and also says removing files from `.lproj` does not invalidate the signature. C16 stays rejected. Source: `https://developer.apple.com/library/archive/technotes/tn2206/_index.html`.
- Login items and launch agents: `SMAppService` controls helpers inside the caller's bundle. Other vendors' items are a user or device-management concern. Source: `https://developer.apple.com/documentation/servicemanagement/smappservice`.
- Privacy grants: `tccutil reset` is documented for development resets. It is not a documented inventory API, and it cannot grant access. Direct use of `TCC.db` is not a Custos contract. Source: `https://developer.apple.com/documentation/xcode/resetting-access-to-protected-resources-in-macos`.
- Background Task Management: no public application API was found that lists every other application's background items. REQ-BG-0004 therefore allows "unavailable".
- APFS sharing: the current scanner already reads private size and the may-share flag (F09). It still does not attribute which files share blocks, and a quarantine move still must not be shown as freed space.
- Default scan: REQ-SEC-0001 remains. BLAKE3 runs only in the separate mode REQ-SCAN-0002.
- Each AI, browser, and developer layout named above is unverified against a current publisher document. Implementing one requires that check first. Section 18's Claude Code and Codex evidence is not evidence for the other targets.

No approved ADD, EXTEND, LATER, or REJECT was changed to fit these limits. Where a mechanism is missing, the requirement stays and the status is unknown or unavailable.

### 39.17 Traceability

Every proposal identifier from the 5 December approval is in this table. Implementation "Partial" names an older slice only. The expansion itself is not verified.

| Proposal | Decision | Canonical | Phase | Implementation | Verification |
|---|---|---|---|---|---|

| C01 | EXTEND | REQ-CLEAN-0100 | 4 | Partial: review-only `Library/Caches` children; Homebrew age-prune P4 accepted (DEC-SAFE-004) with fixture Move under `custos.rules.v7` / DEC-SAFE-005 path; live owner Homebrew cache deferred | Library/Caches fixtures; Homebrew prune/move fixtures; section 34 checklist |
| C02 | ADD | REQ-DISK-0001 | 4 | Not implemented | Not verified |
| C03 | LATER | REQ-DISK-0010 | Later | Not implemented | Not verified |
| C04 | ADD | REQ-DISK-0002 | 4 | Not implemented | Not verified |
| C05 | ADD | REQ-DISK-0003 | 4 | Not implemented | Not verified |
| C06 | ADD | REQ-DISK-0004 | 4 | Not implemented | Not verified |
| C07 | ADD | REQ-DISK-0004 | 4 | Not implemented | Not verified |
| C08 | ADD | REQ-DISK-0005 | 4 | Not implemented | Not verified |
| C09 | ADD | REQ-DISK-0005 | 4 | Not implemented | Not verified |
| C10 | ADD | REQ-DISK-0004 | 4 | Not implemented | Not verified |
| C11 | ADD | REQ-DISK-0006 | 4 | Not implemented | Not verified |
| C12 | ADD | REQ-DISK-0007 | 4 | Not implemented | Not verified |
| C13 | ADD | REQ-DISK-0008 | 4 | Not implemented | Not verified |
| C14 | ADD | REQ-DISK-0008 | 4 | Not implemented | Not verified |
| C15 | ADD | REQ-DISK-0009 | 4 | Not implemented | Not verified |
| C16 | REJECT | REQ-DISK-0013 | — | Rejected | Not verified |
| C17 | LATER | REQ-DISK-0011 | Later | Not implemented | Not verified |
| C18 | LATER | REQ-DISK-0012 | Later | Not implemented | Not verified |
| A01 | ADD | REQ-APP-0001 | 5 | Not implemented | Not verified |
| A02 | ADD | REQ-APP-0002 | 5 | Not implemented | Not verified |
| A03 | ADD | REQ-APP-0001 | 5 | Not implemented | Not verified |
| A04 | ADD | REQ-APP-0001 | 5 | Not implemented | Not verified |
| A05 | ADD | REQ-APP-0003 | 5 | Not implemented | Not verified |
| A06 | ADD | REQ-APP-0004 | 5 | Not implemented | Not verified |
| A07 | EXTEND | REQ-CLEAN-0101 | 5 | Not implemented | Not verified |
| A08 | EXTEND | REQ-CLEAN-0101 | 5 | Not implemented | Not verified |
| A09 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| A10 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| A11 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| A12 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| A13 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| A14 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| A15 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| A16 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| A17 | LATER | REQ-APP-0009 | Later | Not implemented | Not verified |
| A18 | ADD | REQ-APP-0006 | 5 | Not implemented | Not verified |
| A19 | ADD | REQ-APP-0007 | 5 | Not implemented | Not verified |
| A20 | LATER | REQ-APP-0010 | Later | Not implemented | Not verified |
| A21 | ADD | REQ-APP-0008 | 5 | Not implemented | Not verified |
| D01 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D02 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D03 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D04 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D05 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D06 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D07 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D08 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D09 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D10 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D11 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D12 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D13 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D14 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D15 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D16 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D17 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D18 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D19 | ADD | REQ-DEV-0001 | 3 | Not implemented | Not verified |
| D20 | ADD | REQ-DEV-0002 | 3 | Partial: six review-only directory names are classified; the rest of the list is not | Existing review-only rules tested; new names not verified |
| AI01 | ADD | REQ-AI-0001 | 3 | Not implemented | Not verified |
| AI02 | EXTEND | REQ-MANAGE-0006 | 3 | Not implemented | Not verified |
| AI03 | EXTEND | REQ-AI-0002 | 3 | Partial: Claude and Codex layout counts exist; a size breakdown does not | Layout tests exist; breakdown not verified |
| AI04 | ADD | REQ-AI-0003 | 3 | Not implemented | Not verified |
| AI05 | EXTEND | REQ-MANAGE-0004 | 3 | Partial: the Claude scratchpad shape is retained; other agents are not classified | Scratchpad shape test exists; other agents not verified |
| AI06 | ADD | REQ-AI-0004 | 3 | Not implemented | Not verified |
| AI07 | ADD | REQ-AI-0005 | 3 | Not implemented | Not verified |
| AI08 | EXTEND | REQ-MANAGE-0006 | 3 | Not implemented | Not verified |
| AI09 | EXTEND | REQ-MANAGE-0006 | 3 | Not implemented | Not verified |
| AI10 | EXTEND | REQ-MANAGE-0007 | 3 | Partial: a .git file is protected as a worktree marker; worktree management is not implemented | Worktree protection test exists; management not verified |
| AI11 | ADD | REQ-AI-0006 | 3 | Partial: Claude state directories are protected; checkpoint management is not implemented | Claude protection tests exist; checkpoint management not verified |
| AI12 | ADD | REQ-AI-0007 | 3 | Not implemented | Not verified |
| AI13 | EXTEND | REQ-MANAGE-0008 | 3 | Not implemented | Not verified |
| AI14 | ADD | REQ-AI-0008 | 3 | Not implemented | Not verified |
| AI15 | ADD | REQ-AI-0008 | 3 | Not implemented | Not verified |
| AI16 | ADD | REQ-AI-0009 | 3 | Not implemented | Not verified |
| AI17 | ADD | REQ-AI-0010 | 3 | Not implemented | Not verified |
| AI18 | ADD | REQ-AI-0010 | 3 | Not implemented | Not verified |
| AI19 | ADD | REQ-AI-0010 | 3 | Not implemented | Not verified |
| AI20 | ADD | REQ-AI-0012 | 3 | Not implemented | Not verified |
| AI21 | LATER | REQ-AI-0014 | 7 | Not implemented | Not verified |
| AI22 | ADD | REQ-AI-0011 | 3, after phase 2 | Not implemented | Not verified |
| AI23 | ADD | REQ-AI-0011 | 3, after phase 2 | Not implemented | Not verified |
| AI24 | LATER | REQ-AI-0015 | 6 | Not implemented | Not verified |
| AI25 | ADD | REQ-AI-0013 | 3 | Not implemented | Not verified |
| B01 | ADD | REQ-BROWSER-0001 | 4 | Not implemented | Not verified |
| B02 | ADD | REQ-BROWSER-0001 | 4 | Not implemented | Not verified |
| B03 | ADD | REQ-BROWSER-0002 | 4 | Not implemented | Not verified |
| B04 | ADD | REQ-BROWSER-0003 | 4 | Not implemented | Not verified |
| B05 | ADD | REQ-BROWSER-0004 | 4 | Not implemented | Not verified |
| B06 | LATER | REQ-BROWSER-0007 | Later | Not implemented | Not verified |
| B07 | LATER | REQ-BROWSER-0008 | Later | Not implemented | Not verified |
| B08 | ADD | REQ-BROWSER-0005 | 4 | Not implemented | Not verified |
| B09 | LATER | REQ-BROWSER-0009 | Later | Not implemented | Not verified |
| B10 | LATER | REQ-BROWSER-0010 | Later | Not implemented | Not verified |
| B11 | ADD | REQ-BROWSER-0006 | 4 | Not implemented | Not verified |
| B12 | LATER | REQ-BROWSER-0011 | Later | Not implemented | Not verified |
| B13 | LATER | REQ-BROWSER-0012 | Later | Not implemented | Not verified |
| BG01 | ADD | REQ-BG-0001 | 6 | Not implemented | Not verified |
| BG02 | ADD | REQ-BG-0001 | 6 | Not implemented | Not verified |
| BG03 | ADD | REQ-BG-0002 | 6 | Not implemented | Not verified |
| BG04 | ADD | REQ-BG-0002 | 6 | Not implemented | Not verified |
| BG05 | ADD | REQ-BG-0002 | 6 | Not implemented | Not verified |
| BG06 | ADD | REQ-BG-0003 | 6 | Not implemented | Not verified |
| BG07 | ADD | REQ-BG-0004 | 6 | Not implemented | Not verified |
| BG08 | ADD | REQ-BG-0005 | 6 | Not implemented | Not verified |
| BG09 | ADD | REQ-BG-0005 | 6 | Not implemented | Not verified |
| BG10 | ADD | REQ-BG-0006 | 6 | Not implemented | Not verified |
| BG11 | ADD | REQ-BG-0001 | 6 | Not implemented | Not verified |
| BG12 | LATER | REQ-BG-0007 | Later | Not implemented | Not verified |
| BG13 | LATER | REQ-BG-0007 | Later | Not implemented | Not verified |
| BG14 | LATER | REQ-BG-0007 | Later | Not implemented | Not verified |
| BG15 | ADD | REQ-BG-0001 | 6 | Not implemented | Not verified |
| S01 | ADD | REQ-PERM-0001 | 6 | Not implemented | Not verified |
| S02 | ADD | REQ-PERM-0001 | 6 | Not implemented | Not verified |
| S03 | ADD | REQ-PERM-0001 | 6 | Not implemented | Not verified |
| S04 | ADD | REQ-PERM-0001 | 6 | Not implemented | Not verified |
| S05 | ADD | REQ-PERM-0001 | 6 | Not implemented | Not verified |
| S06 | ADD | REQ-PERM-0001 | 6 | Not implemented | Not verified |
| S07 | ADD | REQ-PERM-0001 | 6 | Not implemented | Not verified |
| S08 | LATER | REQ-PERM-0003 | Later | Not implemented | Not verified |
| S09 | LATER | REQ-PERM-0004 | Later | Not implemented | Not verified |
| S10 | LATER | REQ-PERM-0005 | Later | Not implemented | Not verified |
| S11 | REJECT | REQ-PERM-0006 | — | Rejected | Not verified |
| S12 | ADD | REQ-APP-0006 | 5 | Not implemented | Not verified |
| S13 | LATER | REQ-APP-0011 | Later | Not implemented | Not verified |
| S14 | ADD | REQ-PERM-0002 | 6 | Not implemented | Not verified |
| S15 | REJECT | REQ-PERM-0007 | — | Rejected | Not verified |
| S16 | REJECT | REQ-PERM-0008 | — | Rejected | Not verified |
| UI01 (proposal) | ADD | REQ-REF-0001 | 5 | Not implemented | Not verified |
| UI02 (proposal) | ADD | REQ-REF-0001 | 5 | Not implemented | Not verified |
| UI03 (proposal) | LATER | REQ-REF-0003 | Later | Not implemented | Not verified |
| UI04 (proposal) | LATER | REQ-REF-0003 | Later | Not implemented | Not verified |
| UI05 (proposal) | ADD | REQ-REF-0002 | 5 | Not implemented | Not verified |
| UI06 (proposal) | LATER | REQ-REF-0004 | Later | Not implemented | Not verified |
| UI07 (proposal) | LATER | REQ-REF-0004 | Later | Not implemented | Not verified |
| UI08 (proposal) | LATER | REQ-REF-0005 | Later | Not implemented | Not verified |
| ST01 | EXTEND | F09 | 4 | Partial: logical, unique, allocated, unshared, and may-share labels exist; a directory breakdown does not | F09 label tests exist; breakdown not verified |
| ST02 | ADD | REQ-STOR-0001 | 4 | Not implemented | Not verified |
| ST03 | ADD | REQ-STOR-0001 | 4 | Not implemented | Not verified |
| ST04 | EXTEND | REQ-CLEAN-0103 | 4 | Not implemented | Not verified |
| ST05 | EXTEND | REQ-CLEAN-0103 | 4 | Not implemented | Not verified |
| ST06 | ADD | REQ-STOR-0002 | 4 | Not implemented | Not verified |
| ST07 | ADD | REQ-APP-0002 | 5 | Not implemented | Not verified |
| ST08 | EXTEND | REQ-AI-0002 | 3 | Partial: Claude and Codex layout counts exist; agent storage breakdown does not | Layout tests exist; breakdown not verified |
| ST09 | ADD | REQ-STOR-0001 | 4 | Not implemented | Not verified |
| ST10 | EXTEND | F09 | 4 | Partial: APFS private size and the may-share flag are reported per file; which files share blocks is not | F09 attribute tests exist; full clone attribution not verified |
| ST11 | EXTEND | F09 | 4 | Partial: hard links and sparse files are accounted; this is not a general large-file or duplicate finder | Link and sparse-file tests exist; expansion not verified |
| ST12 | EXTEND | F09 | 4 | Partial: the scanned volume's statfs availability is shown and labeled as not reclaimable | Volume label is rendered in the app-model test; multi-volume accounting not verified |
| ST13 | ADD | REQ-STOR-0003 | 4 | Not implemented | Not verified |
| ST14 | ADD | REQ-STOR-0004 | 4 | Not implemented | Not verified |
| ST15 | ADD | REQ-STOR-0005 | 4 | Not implemented | Not verified |
| ST16 | ADD | REQ-STOR-0006 | 4 | Not implemented | Not verified |
| ST17 | ADD | REQ-STOR-0007 | 4 | Not implemented | Not verified |
| ST18 | ADD | REQ-STOR-0008 | 4 | Not implemented | Not verified |
| H01 | ADD | REQ-HEALTH-0001 | 4 | Not implemented | Not verified |
| H02 | ADD | REQ-HEALTH-0001 | 4 | Not implemented | Not verified |
| H03 | ADD | REQ-HEALTH-0001 | 4 | Not implemented | Not verified |
| H04 | ADD | REQ-HEALTH-0001 | 4 | Not implemented | Not verified |
| H05 | ADD | REQ-HEALTH-0001 | 4 | Not implemented | Not verified |
| H06 | ADD | REQ-HEALTH-0001 | 4 | Not implemented | Not verified |
| H07 | ADD | REQ-HEALTH-0001 | 4 | Not implemented | Not verified |
| H08 | LATER | REQ-HEALTH-0003 | Later | Not implemented | Not verified |
| H09 | LATER | REQ-HEALTH-0003 | Later | Not implemented | Not verified |
| H10 | LATER | REQ-HEALTH-0003 | Later | Not implemented | Not verified |
| H11 | LATER | REQ-HEALTH-0003 | Later | Not implemented | Not verified |
| H12 | REJECT | REQ-HEALTH-0004 | — | Rejected | Not verified |
| H13 | REJECT | REQ-HEALTH-0004 | — | Rejected | Not verified |
| H14 | REJECT | REQ-HEALTH-0004 | — | Rejected | Not verified |
| H15 | REJECT | REQ-HEALTH-0004 | — | Rejected | Not verified |
| E01 | ADD | REQ-OWN-0001 | 5 | Not implemented | Not verified |
| E02 | ADD | REQ-OWN-0001 | 5 | Not implemented | Not verified |
| E03 | ADD | REQ-OWN-0001 | 5 | Not implemented | Not verified |
| E04 | ADD | REQ-OWN-0001 | 5 | Not implemented | Not verified |
| E05 | ADD | REQ-APP-0005 | 5 | Not implemented | Not verified |
| E06 | EXTEND | REQ-APP-0008 | 5 | Not implemented | Not verified |
| E07 | ADD | REQ-AI-0016 | 3 | Not implemented | Not verified |
| E08 | ADD | REQ-AI-0016 | 3 | Not implemented | Not verified |
| E09 | EXTEND | REQ-STOR-0003 | 4 | Not implemented | Not verified |
| E10 | ADD | REQ-SCAN-0001 | 4 | Not implemented | Not verified |
| E11 | EXTEND | REQ-CLEAN-0001 | 2 | Partial: rules are versioned as custos.rules.v7; Go pinned to go-1.27.3; Homebrew age-prune pinned to homebrew-7.0.16; bare Library/Caches inventory has no per-app producer pin | Go and Homebrew rule tests exist; Library/Caches review-only tests exist |
| E12 | EXTEND | REQ-REC-0001 | 2 | Partial: disposable custody journal exists for fixtures; not merged into settings | P5/P6 fixture tests |
| E13 | EXTEND | REQ-REC-0001 | 2 | Fixture interruption reconcile implemented | P6 `p6_reconcile` tests |
| E14 | ADD | REQ-AUTO-0004 | 7 | Not implemented | Not verified |
| E15 | EXTEND | REQ-AI-0012 | 3 | Not implemented | Not verified |
| E16 | ADD | REQ-STOR-0009 | 4 | Not implemented | Not verified |
| E17 | EXTEND | REQ-AI-0010 | 3 | Not implemented | Not verified |
| E18 | EXTEND | REQ-BROWSER-0002 | 4 | Not implemented | Not verified |
| E19 | EXTEND | REQ-STOR-0008 | 4 | Not implemented | Not verified |
| E20 | ADD | REQ-CLEAN-0006 | 2 | Not implemented | Not verified |
| E21 | EXTEND | REQ-APP-0003 | 5 | Not implemented | Not verified |
| E22 | EXTEND | F08 | 2 | Partial: grant, scan, cancel, revoke, and import events are stored; a cleanup receipt is not | Activity-log tests exist; receipts not verified |
| E23 | ADD | REQ-CLEAN-0007 | 4 | Not implemented | Not verified |
| E24 | EXTEND | REQ-AUTO-0002 | 7 | Not implemented | Not verified |
| E25 | ADD | REQ-HEALTH-0002 | 8 | Not implemented | Not verified |


Rejected rows stay rejected. Later rows are not scheduled into phase 1 or phase 2. Partial rows do not make the new behavior available. No row in this table was release-verified on 5 December 2026.

## Appendix A. Stage 0 probe sources

The files under `benchmarks/stage0/` are the 30 November reproduction inputs: `probe.h`, `probe.c`, `bridge.swift`, `walk.swift`, `walk.go`, `measure.py`, `peak.py`, and `build.sh`. Copy them into a fresh `/private/tmp/custos-discovery.*` directory, run `build.sh`, then `python3 measure.py` and `python3 peak.py`. They do not scan the home folder and do not delete files.

## Appendix B. Build identity on 2 December 2026

- Product version `0.2.0` (Cargo workspace and `Info.plist`).
- Rule version `custos.rules.v7`.
- C ABI version `1` (`CUSTOS_ABI_VERSION`).
- Settings store schema `2` since 2 December 2026 (schema `1` before RA-8), SQLite `application_id` `0x43757374`.
- Bundle identifier `local.custos.macos` (provisional).
- Ad-hoc code signature on a universal (arm64, x86_64) bundle. Not Developer ID.
- `custos_core::MUTATION_ENABLED` is `true` for the Go build-cache trim class (DEC-SAFE-003) and the Homebrew download-cache age-prune class (DEC-SAFE-005 path). The C ABI exposes `custos_session_move` and `custos_session_restore`. The Mac Cleanup Move button and Settings custody/restore UI are finding-driven. Live owner `GOCACHE` and live owner Homebrew cache moves remain deferred/unverified.
