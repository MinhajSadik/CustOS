# Custos master requirements

**Status date:** 2 December 2026  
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

Architecture decisions use `DEC-<AREA>-NNN` identifiers and are the project's architecture decision records (ADRs). Each record states the decision, the date, the evidence, and the alternatives rejected. They live in section 4 so that this file stays the single source of truth.

Owner approval is required before public distribution, payment, trademark use, Developer ID signing, privileged helpers, live-agent hook installation, or mutation of real user data. Ordinary reversible development of the read-only Mac slice does not require a fresh approval.

## 2. Product vision and objectives

Custos is a commercial, local-first desktop product for macOS, Windows, and Linux. It connects three capabilities:

1. **Clean** — decide what may safely leave the disk, and later remove only what is qualified.
2. **Manage** — know which agent, session, and workspace a resource belongs to, and when that is unknown.
3. **Protect** — understand and, later, constrain supported agent access. This is not part of the first cleanup release.

The first job worth shipping is a truthful inventory: what was seen, what was not seen, why an item is protected or only under review, and a recoverable action only after that action is proven. General cleanup must remain usable by someone who does not run an AI agent.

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

In scope over the life of the product: the Clean, Manage, and Protect capabilities in sections 15–17, on macOS first and later Windows and Linux, with local-only core behavior.

Out of scope unless a later requirement says otherwise:

- A generic task manager, project manager, AI chat app, or extension marketplace.
- Cloud IAM, CI credential issuance, antivirus, VPN, or a full endpoint-detection product.
- Managing cloud roles or external credentials without an explicit, authorized integration.
- LLM authority over deletion, grants, or policy.
- Unattended permanent deletion in the first cleanup release.
- A daemon, root helper, or localhost server for the read-only Mac slice.
- Web technology in the desktop frontend or core runtime: React, TypeScript, JavaScript, HTML, CSS, Node.js, Electron, Tauri, Chromium, WebView, or any web-based desktop UI framework. Also unnecessary cloud infrastructure, unnecessary microservices, and external AI or LLM dependencies for core cleanup operations.

Cleaning only files that Custos created does not qualify the cleanup feature. A read-only build must not be described as a finished cleanup product.

## 7. Core product capabilities

| Capability | Responsibility | First Mac slice |
|---|---|---|
| Clean | Classify resources and, when qualified, clean eligible ones. | Read-only classification and preview. No mutation. |
| Manage | Discover agents, sessions, workspaces, and resource relationships. | Passive, version-unknown inventory of Claude Code and Codex layouts inside a granted folder. |
| Protect | Inventory and later govern supported access. | Not implemented. Requirements remain. |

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
| F03 | Preview is read-only. Rows carry rule version, scope, reason, count, estimated bytes, and restore terms. The user can exclude an item, class, or root. | Identical evidence repeats. The preview changes nothing. It goes stale when evidence, policy, or authorization changes. | Implemented for item, prefix, root (`.`), and class exclusion (DEC-PROD-010). Path exclusions are applied first, then class exclusions, and the preview counts them separately (`excludedByPath`, `excludedByClass`). A stored class identifier that this build does not know is kept and listed as unrecognized, and it hides nothing. Every preview carries a status: snapshot coverage (`none`, `complete`, `partial`), validity (`noScan`, `current`, `outdated`) with reason codes, a revision number, and `executionEligible: false` with `execution.revalidation-required`. A preview is outdated when the rule version differs (`freshness.rules-changed`), the granted folder's identity differs (`freshness.root-changed`), its permissions, owner, group, or Custos's effective read, write, or search access to it differ, which also catches an access control list entry that changes no mode bit (`freshness.root-permissions-changed`), it became unavailable or available again (`freshness.root-unavailable`, `freshness.root-available`), or the observed Claude or Codex processes changed for an agent present in the snapshot (`freshness.activity-changed`). A cancelled or partial scan is labeled `freshness.cancelled` or `freshness.partial` and never shown as complete. When the preview is outdated, the Overview coverage box and the Menu Bar status line say so instead of complete or partial. Grants, revokes, item and class exclusion changes, and accepted scans raise the revision, so the app rebuilds the preview from the kept snapshot without rescanning; selecting a section or a row does not. A new completed scan replaces the snapshot. `freshness.not-watched` is always present, and the app says that changes after the scan are not reflected until the next scan. There is still no executable plan. | Tested: `plan_never_enables_mutation_and_honors_exclusions`, `class_exclusion_hides_only_matching_kinds_and_paths_win_over_classes`, `exclusions_only_remove_findings_and_never_change_the_ones_kept`, `serialized_plan_reports_null_reclaimable_bytes_and_preview_status`, `root_exclusion_uses_dot_and_empty_prefix_hides_everything_else`, `scan_prints_a_read_only_preview_and_never_changes_files` (file tree compared before and after), the six tests in `preview.rs`, `class_exclusions_are_scoped_persistent_and_reversible`, `exclusion_changes_recalculate_from_the_kept_snapshot_without_rescanning`, `preview_is_outdated_when_the_root_is_locked_replaced_or_removed`, `an_acl_that_changes_access_to_the_root_changes_its_state`, `agent_activity_changes_outdate_previews_that_hold_agent_files`, `revoking_invalidates_the_preview_at_once`, `a_scan_that_hits_its_budget_is_partial_not_complete`, `class_exclusions_follow_their_grant_when_it_is_removed`, `a_stored_class_this_build_does_not_know_is_kept_and_hides_nothing`, `class_names_are_parsed_by_stable_identifier_only`, `testClassExclusionHidesOnlyThePreviewAndSurvivesRelaunch`, `testPreviewFreshnessFollowsTheFolderAndExclusionsWithoutRescanning`, and the `reducers` fuzz target, which draws class exclusions from its input and asserts that kept findings are unchanged and nothing becomes executable. Checked live in the packaged app (section 28). |
| F04 | A supported action moves only a currently eligible identity into recoverable custody. A changed selection is skipped and explained. | Identity, root, and activity changes invalidate the item. Record per-item outcomes, including mixed success. | Blocked by DEC-SAFE-001 and P5. There is no mutation API in the core or the C ABI. | Not verified. |
| F05 | Restore works offline, without payment, and never overwrites an existing file. Retention is visible. Expiry is a separate authorization. | Occupied name, missing root, permission loss, expired license, and restart leave an intelligible recovery path. | Blocked. No custody store exists. | Not verified. |
| F06 | Standing consent names roots, rules, window, caps, action, and revocation. A broader rule needs new consent. | Enable a rule, restart, revoke between plan and action, and simulate a more permissive rule. No new item starts under stale consent. | Deferred until automation. | Not verified. |
| F07 | Scheduling coalesces missed or overlapping triggers, respects pause, and resumes from checked state. An idle app does not scan continuously. | Manual and scheduled triggers overlap. Sleep across three deadlines. One job owns the scope. At most one catch-up run is due. | Deferred until P7. | Not verified. |
| F08 | Local history records what evidence authorized or denied an action and how to recover. Raw sensitive input is excluded. | Trace each operation by ID through cancellation or restart. Exports contain no paths that are unnecessary, transcripts, commands, user names, or tokens. | In progress. Grant, scan, cancel, revoke, and settings-import events are stored in SQLite with stable IDs. They are not an operation journal. | Tested: `activity_log_drops_oldest_past_capacity`, `legacy_settings_are_imported_once_and_left_unchanged`. Export not implemented. |
| F09 | The UI distinguishes logical, unique allocated, potentially reclaimable, quarantined, and observed free-space change. | Hard links, sparse files, shared extents, and same-volume moves are labeled or marked unknown. A move alone earns zero reclaimed-byte credit. | Implemented for labels. Reclaimable is “none qualified” and `null` in the plan. Quarantine is “not enabled.” Free-space change is “not measured.” Byte totals saturate instead of wrapping. Shared extents are reported, not resolved: for each unique non-empty regular file, `getattrlistat` reads the bytes APFS says belong to that file alone (`ATTR_CMNEXT_PRIVATESIZE`) and whether it may share blocks with a clone or snapshot (`EF_MAY_SHARE_BLOCKS`), and uses the reply only if its file ID matches the inode already listed. The Storage section shows “Unshared allocated bytes” and “Files that may share blocks”, each followed by the number of files the volume did not report; neither is presented as reclaimable. | Tested: `unique_bytes_ignore_extra_hard_link_names`, `scan_accounts_for_links_sparse_files_and_refuses_symlink_descent`, `byte_totals_saturate_instead_of_wrapping`, `private_bytes_and_shared_files_are_counted_once_per_identity`, the reply-parser tests in `attributes.rs`, and `clones_compression_and_empty_files_are_accounted_per_file`. That test makes an APFS clone with `cp -c`, a compressed file with `ditto --noclone --hfsCompression`, an unshared file, and an empty file on the temp volume, and checks that the original and the clone may share blocks with private bytes below their allocation, that the unshared file's private bytes equal its allocation, and that compression keeps allocation below logical size. Which other files hold the shared blocks, snapshot usage, and the free-space change are not measured. The labels were rendered in the app-model render test. |
| F10 | Protected resources include source, worktrees, conversations, credentials, private data, live sessions, configuration, databases, backups, sync roots, and system-managed paths. | Each protected class, an unsupported agent version, and an incomplete tree stay non-executable. A grant, old timestamp, or low disk space cannot upgrade them. | In progress. Name and layout rules cover source control, credential names, database names, Claude/Codex state, and scratchpads. Rule set `custos.rules.v2` adds these protected places, each with a reason code: a `.git` regular file, which marks a linked Git worktree or submodule checkout (`protected.git-worktree`); Time Machine `Backups.backupdb` stores and `YYYY-MM-DD-HHMMSS.backup` folders (`protected.backup.time-machine`); `*.bak` copies (`protected.backup.copy`); `Library/CloudStorage` (`protected.sync-root.file-provider`) and `Library/Mobile Documents` (`protected.sync-root.icloud`); `.dropbox` and `.dropbox.cache` (`protected.sync-root.dropbox`); and `.ODContainer*` folders (`protected.sync-root.onedrive`). For a `.git` file or a `.dropbox` record, only the marker is protected by name; other items in that folder get their own findings. Classes without a specific rule stay non-executable because unknown is not actionable. | Tested on representative fixtures: `worktrees_backups_and_sync_roots_are_protected_with_a_reason` and six rule tests in `rules.rs`. Fuzzed (`reducers` target: no executable action and no disposable state across 702,501 generated trees with the v1 names, and again in a 30-second run with the v2 names, section 28). Not every class. |
| F11 | The user can disable a detector, pause automation, cancel a scan, and continue recovery after a detector disappears. | Disable the originating module after quarantine. Recovery still restores from an independent manifest. | In progress for cancel. A cancel issued before the scan thread starts still wins (`begin_scan` registers the scan first). Recovery manifest does not exist. | Tested: `cancellation_during_listing_is_acknowledged_quickly`, `cancel_between_begin_and_run_always_wins`, `testCancellationFromAnotherThreadDiscardsTheResult`, `testCancellingFromTheModelLeavesNoResult`. Recovery blocked. |
| F12 | Each platform advertises the capabilities it can deliver for the volume and OS version. Core use needs neither registration nor connectivity. | Denied permissions, a missing service, an unknown format, and an unsupported volume downgrade visibly. A fresh offline install can scan and recover authorized fixtures. | In progress. Gaps are visible. `custos-platform` refuses to compile for targets without an adapter. `custos_capabilities_json` reports, each time the app asks, whether folder listing, symbolic-link containment, process names, and volume capacity work on this Mac, and that cleanup actions are unavailable; Settings shows each with its explanation. Before each scan the adapter tries a `..` escape from the granted folder and scans only if the kernel refuses it with `ENOTCAPABLE`; otherwise the scan stops with the gap `containmentUnavailable`, and the CLI exits with failure. An offline signed install is not done. | Gap tests pass, plus `containment_requires_the_kernel_to_refuse_an_escape`, `reports_version_build_info_and_host_facts` in the C ABI tests, `testInterfaceVersionAndBuildInfo` (capabilities through the Swift bridge), and `a_refused_root_fails_the_command`. Install not verified. |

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
| N07 | No protected changes, no silent losses, no duplicate receipts. Every interrupted intent ends in a proven state or visible manual recovery. | Interrupt around each durable transition. | No mutation, so no protected bytes are changed by Custos. Settings writes are single SQLite transactions; a failed save leaves the previous settings. The crash-recovery contract for mutation is not implemented. | `failed_save_leaves_previous_settings`, `failed_save_switches_to_memory_and_says_so`. Mutation recovery not verified. |
| N08 | Complete scan, denial, authorize, cancel, and restore with keyboard and VoiceOver. Risk states are not distinguished by color alone. | Scripted and human walkthrough. Later Narrator and Orca. | Buttons use text labels. Every control reached in the window's sidebar and five sections has an accessibility name. The findings table is named “Findings”, and each Revoke and Remove button names the folder or exclusion it acts on, while Voice Control still answers to the visible titles. Lifecycle states are words (“Protected”, “Review only”, and so on), not colors. A VoiceOver walkthrough was not done. Restore does not exist. | Partly checked on 2 December by reading the accessibility tree of an isolated packaged instance: names present and correct, and arrow keys move through the sidebar. Tab traversal depends on the system Keyboard Navigation setting, which was not changed. The controls added for RA-8 were checked the same way: “Check Again” (button), “Exclude Class” (menu button), and “Remove class exclusion <class>, <folder>”. VoiceOver was not run, and the Menu Bar menu could not be reached by the tooling; `scripts/owner-check.sh` step 8 is the owner's VoiceOver pass. Not verified. |
| N09 | No outbound app requests during offline core flows. Default diagnostics exclude secrets, raw paths where not required, transcripts, and command lines. | Network observer and canaries. | Neither the core nor the app constructs network requests. `cargo deny` bans `reqwest`, `hyper`, `openssl-sys`, and `tokio`. Scan results include the granted root path and counts, not file contents. | Canary tests in the core, the C ABI, the Swift bridge, and the CLI. `scripts/verify-offline.sh` checks every architecture of the app and the CLI for networking imports and the app for linked network frameworks, fails if any inspection tool fails, confirms that the no-network sandbox profile is enforced on this Mac, and, given a folder, runs a scan under that profile. That shows the scan works without the network, not that it never tries. Since 2 December the script also runs the scan under an attempt-detection profile that kills the process with `SIGKILL` on its first IP connection, IP bind, or DNS lookup through `mDNSResponder`, after confirming that the profile kills `nc` and a `getaddrinfo` control; exit status 0 then means no such attempt was made. Under the same profile both XCTest bundles passed, and the packaged app ran three live sessions, none of which was killed for a network attempt (status 137). Two covered scan, class exclusion, a denied folder, revoke, and quit, including a quit during a scan, and exited with status 0. The first, in which the open panel was opened and cancelled, was ended with `SIGTERM` (status 143). Limits: XPC services the app uses, such as the open panel, run outside the profile, and a packet capture was not run. Not verified. |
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
| Code signing, hardened runtime, notarization, DMG/PKG | — | Ad-hoc signature only. Developer ID and distribution wait for P9 and owner approval. |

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
packaging/macos              (Info.plist, package-app.sh)
docs/requirements.md
```

## 13. Shared platform services and module boundaries

Implemented shared behavior: file identity `(device, inode)`, storage totals, coverage gaps with machine fields and explanations, reason codes, rule version `custos.rules.v2`, scan budgets, scan tickets and generations, grant and exclusion records, a capped activity log, a SQLite settings store, the legacy import, and a non-executable plan.

Not implemented, and not stubbed: policy engine for access control, job coordinator for mutation, scheduler, audit journal, recovery manifest, capability plugins, privileged helper, and background IPC.

A scan-completed result cannot cause a mutation. There is no mutation API in any crate or in the C ABI.

## 14. Resource identity, ownership, provenance, and relationships

A regular file's identity is the volume device and inode from `fstatat` with `AT_SYMLINK_NOFOLLOW`. Hard links share that identity. Unique logical and unique allocated totals count it once. Named logical totals count each directory entry.

The granted root is canonicalized once and opened with `O_DIRECTORY | O_NOFOLLOW_ANY`, so an ancestor replaced by a symlink between canonicalization and open is refused (`swapped_ancestor_of_the_canonical_root_is_refused`; review advisory A5). That descriptor is held for the whole scan. Every directory, including the root's own listing, is then opened with `openat(root, relative_path, O_RDONLY | O_DIRECTORY | O_CLOEXEC | O_NOFOLLOW_ANY | O_RESOLVE_BENEATH)`, and the opened descriptor must still have the identity recorded when its parent was listed.

- `O_NOFOLLOW_ANY` (macOS 11 and later) fails with `ELOOP` if any path component is a symbolic link.
- `O_RESOLVE_BENEATH` is enforced by the macOS 26.0 kernel (xnu-12377.1.9). It fails with `ENOTCAPABLE` if resolution would leave the root.
- The kernel rejects `O_NOFOLLOW` combined with `O_NOFOLLOW_ANY` (`EINVAL`), so only the latter is used for descent.
- An identity mismatch, an `ELOOP`, or an `ENOTCAPABLE` is a coverage gap, not a descent.

Three deterministic tests replace a listed directory, swap an intermediate component for a symlink to another folder, and craft a `..` job (`replaced_directory_is_reported_as_identity_change`, `intermediate_symlink_swap_is_refused`, `crafted_parent_traversal_cannot_escape_the_root`). This is still a read-only scope guarantee. It is not yet a mutation primitive and does not satisfy P5.

Provenance in this slice is layout evidence only: a path matched a documented Claude Code or Codex shape, or it did not. Version is unknown. Activity is one of: a matching executable name was visible, no such name was visible, or process names could not be read. “No such name” is not evidence that the files are unused.

## 15. Clean module requirements

| ID | Title | Behavior | Release | Status |
|---|---|---|---|---|
| REQ-CLEAN-0001 | Versioned non-destructive rules | Rules carry `custos.rules.v2` (`v1` until 2 December 2026, when protected places were added). Missing evidence produces no executable action. Age, size, duplicate content, Git ignore state, and directory names cannot by themselves authorize removal. | Mac read-only alpha | Implemented in `custos-core`. Unit-tested and fuzzed. Not release-verified. |
| REQ-CLEAN-0002 | Read-only preview | The plan states that it does not change files. `executableCount` is 0. A `verifiedDisposable` state is downgraded to review. Potentially reclaimable bytes are null, not zero. | Mac read-only alpha | Implemented. Unit-tested through the core, the C ABI, the Swift bridge, and the CLI. |
| REQ-CLEAN-0003 | Exclusions | The user can hide a finding path, or a prefix, from the preview. Hidden items remain in storage totals and on disk. Revoking a grant removes its exclusions. | Mac read-only alpha | Implemented. Tested for prefix and root matches, and through the app model. |
| REQ-CLEAN-0004 | Qualified external class | At least one externally produced class must pass attribution, disposal eligibility, identity-bound mutation, and recovery before any cleanup execution is enabled. | Recoverable cleanup beta | Blocked on P4–P6. |
| REQ-CLEAN-0005 | Producer-owned retention | Where a producer already deletes its own caches, Custos does not add a second unattended purge. Claude Code's retention sweep and `claude purge`, and Go's cache cleaner, remain the producer's own tools until a finer contract exists. | Cleanup MVP | Planned. |

Protected name rules, case-insensitive with Unicode lowercasing: `.env` and `.env.*`, `credentials`, `credentials.json`, `id_rsa`, `id_ed25519`, `secrets.json`, `*.pem`, `*.p12`, plus regular files ending in `.sqlite`, `.sqlite3`, `.sqlite-wal`, `.sqlite-shm`, or `.db`. `*.key` is intentionally not a rule because it collides with unrelated files.

Protected directory names: `.git`, `.svn`, `.hg`, `.claude`, `.codex`.

Review directory names: `node_modules`, `__pycache__`, `.build`, `DerivedData`, `.next`, `go-build`. A protected file inside a review directory is listed separately and stays protected.

## 16. Manage module requirements

| ID | Title | Behavior | Release | Status |
|---|---|---|---|---|
| REQ-MANAGE-0001 | Claude Code passive discovery | Inside a granted folder, recognize `.claude` as project configuration or as a state home when `projects/`, `history.jsonl`, or `.credentials.json` is present. Count project directories, transcript-like `.jsonl` files, superseded names, `file-history` children, and `memory` directories. Do not open those files. | Mac read-only alpha | Implemented. Tested on synthetic trees. Not checked against a live Claude home. |
| REQ-MANAGE-0002 | Codex passive discovery | Recognize `.codex` as project configuration or as a state home when `auth.json`, `history.jsonl`, `sessions`, or `archived_sessions` is present. Do not open files. A `sessions` directory is reported as an unconfirmed layout. | Mac read-only alpha | Implemented. Tested. |
| REQ-MANAGE-0003 | Unknown activity | Absence of a process named `claude` or `codex` does not mark resources abandoned. Presence of that executable name marks matching findings as an active hold and still does not identify a session. Command-line arguments are not collected. | Mac read-only alpha | Implemented. The policy is tested with an injected observation. The live probe found this test process and `launchd`, and on 2 December it observed the running `claude` executable during the app render test. |
| REQ-MANAGE-0004 | Scratchpads stay | A directory is treated as a Claude scratchpad only when the path matches `claude-<numeric uid>/<project>/<session>/scratchpad` with at least one component between the uid component and `scratchpad`. It is retained. A folder merely named `scratchpad` is not. | Mac read-only alpha | Implemented. Tested. |
| REQ-MANAGE-0005 | Grant separation | A workspace grant does not include `~/.claude` or `~/.codex`. The UI may offer to open a panel there if the directory exists. The user still confirms. Existence is checked. Contents are not listed until the grant. | Mac read-only alpha | Implemented in the Swift app. Not UI-tested. |
| REQ-MANAGE-0006 | Session lifecycle | Active, completed, resumed, forked, interrupted, and unknown sessions with stable identities. | Advanced lifecycle | Planned. |
| REQ-MANAGE-0007 | Worktrees and processes | Git worktree links, child processes, ports, and resource use, without becoming a task manager. A missing or private API yields unknown. | Advanced lifecycle | Planned. |
| REQ-MANAGE-0008 | MCP inventory | Inventory local MCP configuration without reading secrets and without claiming enforcement. | Access control | Planned. |

**Claude Code evidence read 1 December 2026** from [Claude Code directory documentation](https://code.claude.com/docs/en/claude-directory). `CLAUDE_CONFIG_DIR` relocates `~/.claude`. Transcripts live at `projects/<project>/<session>.jsonl` and can contain tool output. `file-history/` holds checkpoint snapshots. `projects/<project>/memory/` is auto memory and is not part of the ordinary age sweep. Session files under `sessions/` track running sessions. Scratchpads are not under `~/.claude`. On macOS the documented path is `/private/tmp/claude-<uid>/<project>/<session-id>/scratchpad/`, or under `CLAUDE_CODE_TMPDIR` when set. Scratchpads can hold drafts, last as long as the transcript, are not removed by `claude purge`, and the OS may clear temp files. This corrects the 30 November note that treated a scratchpad under the Claude directory as the attribution example. Scratchpads are a retained class, not a disposable class.

**Codex evidence read 1 December 2026** from [Codex advanced configuration](https://developers.openai.com/codex/config-file/config-advanced). `CODEX_HOME` defaults to `~/.codex` and commonly contains `config.toml`, `auth.json` or keychain credentials, `history.jsonl`, logs, and caches. That page does not document `sessions` or `archived_sessions`. The 30 November notes recorded those names from then-current app-server and state docs. The adapter may count them and must label the layout unconfirmed.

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

Initial adapters are Claude Code and Codex only. Cursor, Gemini CLI, GitHub Copilot CLI, and OpenCode stay documented and unimplemented.

| Tool | What discovery may use | What stays protected |
|---|---|---|
| Claude Code | Directory names under a granted `.claude` or Claude state root. | Transcripts, memory, credentials, settings, checkpoints, plans, history, scratchpads. |
| Codex | Directory names under a granted `.codex` or Codex home. | `auth.json`, `history.jsonl`, `config.toml`, and any session-like JSONL. |
| Cursor | Not in this slice. Worktrees, checkpoints, and conversations would be protected. A worktree membership would not make every file disposable. | — |
| Gemini CLI | Not in this slice. `~/.gemini/tmp` holds conversations despite the name. Chats, checkpoints, settings, and credentials would be protected. | — |
| Copilot CLI | Not in this slice. `session-state/` would be protected. A CLI finding would not extend to the editor or cloud agent. | — |
| OpenCode | Not in this slice. The database, snapshots, settings, and plugin state would be protected. A running service can outlive one client. | — |

Unsupported agents and unknown versions produce inventory gaps, not cleanup actions. The read-only `custos` CLI with `--json` output is the integration surface for scripts and agents. It cannot mutate files.

## 19. General device and operating system cleanup requirements

| ID | Requirement | Status |
|---|---|---|
| REQ-CLEAN-0100 | Application caches are review-only until a publisher contract names the disposable subset and the recovery behavior. | Planned |
| REQ-CLEAN-0101 | Uninstall leftovers require a supported owner and an install record. A leftover directory after uninstall is weak evidence. | Planned |
| REQ-CLEAN-0102 | Operating-system cleanup is in scope only where the OS documents the files as disposable and recovery is defined. | Deferred |
| REQ-CLEAN-0103 | Duplicate and large-file discovery may rank review items. It must not authorize deletion. | Deferred |
| REQ-CLEAN-0104 | Local model weights are regenerable only when the rebuild cost is shown and a per-item recovery path exists. A whole-cache purge is out of the first release. | Deferred |

## 20. Native macOS, Windows, and Linux requirements

| ID | Requirement | Status |
|---|---|---|
| REQ-OS-0001 | macOS scans are metadata-first, cancellable, and bounded. Permission failure, budget, depth, identity change, and cancellation become partial coverage. | Implemented in `custos-platform` and `custos-scan`. Tested. |
| REQ-OS-0002 | Nested symlinks are not followed. A granted root that is itself a symlink may be followed once and must be labeled. Volume boundaries are not crossed. | Implemented. Tested, including intermediate symlink swaps. |
| REQ-OS-0003 | The Mac UI uses SwiftUI and system appearance, including light and dark. Empty, scanning, partial, denied, and unavailable states use text, not color alone. | Implemented. All five panes were rendered offscreen with live core data in `testModelScansThroughTheRustCoreAndEveryPaneRenders`; the release bundle's window appeared in 30 of 30 launches. Not inspected with an accessibility client. |
| REQ-OS-0004 | The shared core is portable: platform-independent crates compile for every planned desktop target, and a target without an adapter fails at build time rather than with stubbed behavior. | Implemented. `cargo check -p custos-core -p custos-scan` passes for x86_64 and aarch64 Linux and x86_64 Windows. `custos-platform` stops with a `compile_error!` on those targets. |
| REQ-OS-0100 | Windows uses a separate native shell (C++/WinRT, WinUI 3). NTFS identity, reparse points, and Cloud Files placeholders are read-only until P8. | Deferred |
| REQ-OS-0200 | Linux uses one named desktop and filesystem first (Rust, GTK 4, libadwaita). Bind mounts, inode identity, and Trash or same-filesystem custody are qualified before any claim of parity. The adapter should use `openat2` with `RESOLVE_NO_SYMLINKS` and `RESOLVE_BENEATH`. | Deferred |

macOS mechanisms for later work, not used now: security-scoped bookmarks if the app becomes sandboxed, FSEvents as a dirty hint plus rescan, `SMAppService` only after P7, and Endpoint Security only for a separately approved Protect release.

Windows and Linux notes in the 30 November platform matrix remain the starting point for those ports. They are not implementation requirements for this tree.

## 21. UI and information architecture

REQ-UI-0001. The production UI is a native Mac window. This build's sections are Overview, Cleanup, AI Agents, Activity, and Settings.

REQ-UI-0002. Recovery and Automation are omitted until they work. The cleanup screen says that no action is available.

REQ-UI-0003. Storage labels use the words logical, unique allocated, potentially reclaimable, quarantine, and observed free-space change, with the meanings in section 22.

REQ-UI-0004. A selected finding shows reason codes and an action explanation.

REQ-UI-0005. Future agent detail, when Protect exists, connects Overview → Access → Activity → Resources → Cleanup. It is not a screen now.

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

REQ-AUTO-0002. Standing consent, retention windows, pause, resume, and revocation are required before any automatic cleanup. A broader rule invalidates old consent. **Planned. Depends on F06, F07, P7, and DEC-SAFE-001.**

REQ-AUTO-0003. The first automatic action, if the owner later approves one, is a reversible same-volume move of a qualified class. Unattended permanent purge is a separate consent and is not part of the proposed first automation release.

Proposed trial limits from 30 November, not implemented: one producer, one rule version, regular single-link local files, at least seven days after a proven release, at most 25 items and 1 GiB of estimated unique allocation per run, then at least 30 days of recovery before a separate purge. Caps are risk limits, not proof of safety. Clock rollback defers eligibility.

## 25. Recovery, auditing, and operational reliability

REQ-REC-0001. Before the first external move, use a local SQLite journal and a per-item manifest. States: planned → intent recorded → custody confirmed → restored or separately purged, plus a visible unresolved state. The database transaction and the filesystem rename are not atomic. Reconciliation must handle both copies, neither copy, and an identity mismatch. **Planned. Blocked on P5 and P6. SQLite is now linked and owns the settings tables, so the journal can be added as new tables in the same store.**

REQ-REC-0002. Restore never overwrites. A missing original root, occupied name, or offline volume keeps custody and asks for a new empty destination. **Planned.**

REQ-REC-0003. Recovery works offline and without a license. **Planned. The license part is already true because there is no license check.**

REQ-REC-0004. Activity history is capped at 100 events. Clearing activity must not delete a future custody manifest. **Cap implemented and tested. No custody manifest exists.**

The 30 November crash table remains the contract for P6. It has not been executed.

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

Rule version is `custos.rules.v2` since 2 December 2026, when the worktree, backup, and sync-root rules were added (F10). Version 2 only adds protections; it makes nothing executable. A rule change that broadens cleanup invalidates future standing consent. There is no standing consent yet.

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
| Owner check | `./scripts/owner-check.sh` | Before launching, it runs the two network controls of the offline check under the kill profile and reports a clean exit as no IP connection, IP bind, or DNS lookup by the Custos process only if both were killed; it says that the folder picker's separate process is not covered (fourth review, A3). The controls were killed on this Mac (status 137 each; `/usr/bin/true` exited 0). The owner's first three runs on 2 December were stopped with Ctrl-C before any step was recorded (no grants, scans, or activity; the folder picker never opened in the third), and Ctrl-C had also skipped the evidence and left the test folder locked. Since `Keep owner check evidence after Ctrl-C`, a SIGINT sent to the script's process group still prints the evidence, checks the real settings, reports the early stop as FAIL, skips the questions, and unlocks the folder; a normal quit still passes the network, settings, and lifecycle checks. Run again without an owner on the package built from `af2e6a8`: both controls killed, the real settings unchanged, exit 0 reported as no IP connection, bind, or DNS lookup by the Custos process, both lifecycle lines found with zero outstanding scan workers, the five step checks reported as FAIL, exit 1. Earlier, also without an owner: with no steps done it reports each step as FAIL and exits 1; its queries return the expected values on a settings copy seeded with the outcome the steps should produce. In the owner's fourth run the open panel never appeared after Choose Folder: a sample showed the main thread waiting in `-[NSSavePanel _initBridgeAndStuff]`. It hung the same way without the kill profile, and the panel opened (`-[NSSavePanel runModal]`) when Custos was started from a terminal with only `CUSTOS_STATE_DIR` set, so the home redirect (`HOME` and `CFFIXED_USER_HOME`) in `isolated-run.sh` causes it. The check now runs `isolated-run.sh` with `CUSTOS_KEEP_HOME=1`, which keeps the throwaway settings folder, `CUSTOS_TEST_ISOLATION`, and the before-and-after check of the real settings folder but drops the home redirect. It refuses to start while another Custos runs and points the owner to the Menu Bar item instead of the Dock, because opening Custos from the Dock after the hang started a copy that used the real settings. Its DNS control is now an `nc` lookup of a `.invalid` name instead of Python, whose kill opened a crash dialog: status 137 under the full profile, 1 with only the IP rules or without a sandbox. The owner's fifth run, the first with this launch, started Custos with empty settings that recorded `legacy_import` as `absent`, so the real `state.json` was not read, and the app stayed responsive (main thread idle in its event loop, no hang report). The owner could not do the steps and left the check on 2 December, so no step was recorded and no person has opened the panel under this launch. RA-3, the person-driven open panel pass of RA-7, and the Menu Bar click of RA-11 remain unverified. |
| App lifecycle end to end (hardening code) | Packaged app started through `scripts/isolated-run.sh`, seeded with a 0.1 `state.json`, driven through its window and app menus | Settings imported once and not again on relaunch; `state.json` SHA-256 unchanged; scan of 90,463 entries; window size stayed within the display on the Cleanup pane; window close kept the process alive; Window › Custos and a Dock-equivalent reopen event restored the same pane and results; Custos › Quit Custos ended the process with status 0; real settings unchanged. The Menu Bar item itself was not clicked. |
| Offline check | `./scripts/verify-offline.sh <tree>` after `./packaging/macos/package-app.sh` and `cargo build --release -p custos-cli` | No networking imports in the app (arm64, x86_64) or the CLI (arm64); no network framework linked; the no-network sandbox profile is enforced; a scan of the given tree completed under it; the attempt-detection profile killed both controls (`nc` to 127.0.0.1 port 9 and a `getaddrinfo` lookup), and the scan under it exited 0. With stand-in failing `nm`, `otool`, or `lipo`, and when run inside the sandbox, the script reports FAIL (hardening code). |
| Real settings fingerprint | `stat` and `shasum -a 256` of `~/Library/Application Support/Custos` | Identical at the start and end of the hardening work and after every RA-8, RA-5, and memory run (`e29638dc…`, section 27). |
| Lint and format | `cargo clippy --workspace --all-targets -- -D warnings`, `cargo fmt --all --check`, `shellcheck scripts/owner-check.sh` | Clean. |
| Header drift | `cbindgen --config cbindgen.toml --crate custos-ffi --output include/custos.h --verify` in `crates/custos-ffi` | Up to date. The header also compiles, included from a C file, with `clang -std=c11 -Wall -Wextra -Werror -pedantic`. |
| Dependencies | `cargo deny --all-features check`, `cargo audit` | Advisories, bans, licences, and sources pass. No RustSec advisory among 94 locked crates. Run on the hardening code; `Cargo.lock` and every `Cargo.toml` are unchanged since, and the checks were not repeated because `cargo audit` downloads the advisory database. |
| Portability | `cargo check -p custos-core -p custos-scan --target <t>` for `x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | Pass, including the RA-8 code. |

Still required before the corresponding claim: VoiceOver, packet capture, cold-cache runs (needs `sudo purge`), N01–N10 on reference hardware, P4–P10, a person clicking the Menu Bar item (section 34, RA-11), a grant and revoke through `NSOpenPanel`, a native Intel Mac, macOS 26.0, and a clean-machine install. `scripts/owner-check.sh` covers the Menu Bar, the open panel, and VoiceOver in one isolated session.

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

### Validation map

| ID | Question | Status | Gates |
|---|---|---|---|
| P1 | Does the shared Rust core keep behavior parity, safety, performance, and portability behind the native Mac UI? | **Partially run, 2 December 2026.** Parity: identical results with Swift 0.1 on two trees. Safety: the tests, sanitizer runs, fuzzing, and C ABI contract in sections 23 and 28. Performance: section 29 tables. Portability: compile checks for Linux and Windows targets. Not run: a Windows or Linux adapter and shell, reference hardware, a native Intel Mac, macOS 26.0. Superseded wording (1 December): “Does a shared core earn its cost? Not run. DEC-ARCH-001 accepts Swift for the Mac slice without it.” | Windows and Linux shells consume the same core before release (P8). |
| P2 | Can the native UI and boundary stay usable under load? | Not run. The window appeared in 30 of 30 launches, all panes rendered offscreen with live data, and scans run off the main thread. Load, VoiceOver, and input latency were not measured. | Read-only alpha UX. |
| P3 | Which bytes can be accounted for? | Partial. 30 November probe; hard-link, sparse-file, APFS clone (`cp -c`), and transparent-compression tests; APFS private size and the may-share-blocks flag per file (F09). Which files share the blocks, snapshot usage, and online-only placeholders were not tested. | Any reclaimable-byte claim. |
| P4 | Can an external class be attributed and shown to be disposable? | Researched, not passed (2 December 2026). Candidate: Go build-cache entries that Go 1.27.3's own trimmer would delete (section 34), with a fixture run showing offline regeneration and a content-addressed restore collision. Attribution in a scan, the eligibility rule, and an independent review are still missing. Scratchpads are retained, not a candidate. No class is disposable. | Any cleanup execution. |
| P5 | Can a move and restore bind to the intended item? | Not run. Authorized shape: generated files, ≤32 MiB, disposable journal, same-volume custody, no purge. The descriptor-relative `O_NOFOLLOW_ANY | O_RESOLVE_BENEATH` opens are a candidate building block. | F04 and any mutation. |
| P6 | Can interruption be reconciled without losing the only copy? | Not run. Same fixture limits as P5. | F05, F11, REQ-REC-0001. |
| P7 | Does closed-app scheduling need IPC? | Not run. Foreground-only until it passes. | F06, F07, automation. |
| P8 | Are platform fallbacks honest? | Not run. The platform crate refuses to build for targets without an adapter. | Windows and Linux releases. |
| P9 | Can the exact release be installed and updated? | Not run. Local ad-hoc signature only. | Public or paid distribution. |
| P10 | Can the product stay inside N01–N10? | Not run on reference hardware. | Performance claims and commercial Mac release. |

P5 and P6 may be run later on generated fixtures only. They do not authorize permanent deletion, live hooks, service registration, elevated privileges, signing-account access, or host configuration changes.

## 30. MVP scope and release acceptance criteria

The Mac cleanup MVP is not this build. This build continues milestone 1 on the new architecture.

| Milestone | Exit criteria | State on 2 December 2026 |
|---|---|---|
| 1. Read-only alpha | Two versioned discovery adapters, chosen roots, explanations, cancellation, storage labels, offline launch, F01–F03, F09, F10, and F12 on the tested Macs, plus a human accessibility pass. | In progress. Adapters, labels, cancellation, and explanations exist in the Rust core with tests, and the Swift app uses them. F03 class exclusion and preview freshness are done, and the live agent-folder check passed. Open: the owner's VoiceOver, open panel, and Menu Bar pass, F02 ownership and resume evidence (moved to P4), offline packet capture, and a second Mac. |
| 2. Classification and planning | Ownership relationships, protected/active/retained/disposable/unknown states, versioned rules, exclusions, and at least one external class with a documented disposal contract. | In progress for rules and exclusions. Disposable state is forcibly disabled. No external class is qualified. |
| 3. Recoverable cleanup beta | P5 and P6, one-time authorization, quarantine, non-overwriting restore, interruption recovery, and an independent safety review. | Blocked. |
| 4. Smart automation | Standing authorization, retention, bounded scheduling, pause, and revocation. Automatic cleanup only for classes that passed milestone 3. | Blocked. |
| 5. Commercial Mac MVP | Native UX complete, N01–N10, signed and notarized artifact, license and privacy materials, install/uninstall/update, recovery across license states, owner approval of the exact bytes. | Blocked. |

A public announcement, a price, or a download site must not describe mutation, automation, or multi-OS support as available.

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
- `./packaging/macos/package-app.sh` — universal release core and app, bundle ID `local.custos.macos`, version 0.2.0, minimum OS 26.0, ad-hoc signature. `codesign --verify --strict` passes. Not notarized. `TeamIdentifier` is unset. The binary links only system libraries and frameworks (SwiftUI, AppKit, Foundation, libSystem, libiconv, libobjc, Swift runtime libraries) and exports the 17 `custos_*` functions declared in `custos.h`.

CI is not configured. The owner created the local Git repository with the 0.1 baseline commit `006f3c1`; no remote exists. When a remote and billing cap exist, CI should run, on macOS with pinned tools: `cargo fmt --check`, `cargo clippy -D warnings`, `cargo nextest run`, `cargo deny check`, `cargo audit`, `cbindgen --verify`, `scripts/build-core-macos.sh release universal`, and `swift test`. A Linux job can check the portable crates cheaply. Keep signing secrets out of pull requests and treat a safety-test failure as a release block. GitHub-hosted macOS minutes were listed at $0.062 per minute on 30 November 2026. Do not enable hosted jobs until a billing cap is set.

Distribution target, after P9: Developer ID, hardened runtime, notarization, staple, and a test of the exact bytes on a clean machine. Sparkle 2 is a candidate only after signed updates and key storage are approved. A signed manual build is enough for a private trial. No public post, domain, or installer publication without approval.

Recovery format, once it exists, must remain readable across supported upgrades. An older binary must not be allowed to rewrite a newer journal; the store already refuses a newer `user_version`.

## 33. Commercial readiness, licensing, updates, and support

Do not charge, advertise a paid feature, or require an account for this build.

Planning figures from 30 November, not commitments: a $29 license at a 5% plus $0.50 merchant fee leaves about $27.05 before tax, refunds, and support. At $39, about $36.55. Apple Developer Program was listed at $99 per year. At $50–100 per month of AI tools plus that fee, the narrow annual cash example was $699–1,299, or roughly 26–49 sales at $29 before the developer's time. A 20-minute support assumption at $30 per hour dropped the $29 contribution to about $17.05. These are sensitivity checks, not a forecast.

Third-party code shipped in the app: the Apple SDK, the Swift standard library, the Rust standard library, and 31 crates in the `custos-ffi` dependency graph. These include SQLite 3.54.1 (public domain) through `libsqlite3-sys` 0.40.0 (MIT), rusqlite 0.43.0 (MIT), serde and serde_json (MIT or Apache-2.0), thiserror (MIT or Apache-2.0), rustix 1.1.6 (Apache-2.0 WITH LLVM-exception, Apache-2.0, or MIT), and libc 0.2.191 (MIT or Apache-2.0). `deny.toml` allows only MIT, Apache-2.0, Apache-2.0 WITH LLVM-exception, Unicode-3.0, and Zlib, plus the project's own proprietary licence reference, and `cargo deny` passes. Closed-source distribution must not add a GPL-only component without a review. A competitor's public rules may not be copied. The fuzzing dependency libfuzzer-sys includes NCSA-licensed libFuzzer code; it is a development tool and is not shipped.

Before any sale: privacy notice, support and recovery policy, supported OS list, license terms, third-party notices for the components above, refund path, and a cleared name in the launch jurisdictions.

## 34. Implementation roadmap and dependencies

The long pole is: a real disposable class → identity-bound move → restart-safe restore → user trust in automation. More detectors, a domain, or an account do not shorten it.

### Read-only alpha: what to build next, in priority order (2 December 2026)

The architecture baseline (shared Rust core, macOS shell, SQLite settings, C ABI, Menu Bar lifecycle) is in place. Milestone 1 still needs the items below. None of them enables mutation.

| Priority | Item | Requirements | Depends on | Acceptance criteria | Blockers |
|---|---|---|---|---|---|
| RA-1 | Offline verification | F01, N09, DEC-PROD-005 | None | On an account with networking disabled, grant, scan, exclude, revoke, and relaunch all work; a per-process network observation (`nettop -P -p <pid>` or a packet filter log) records no outbound connection from Custos during those flows; canary tests stay green. | None. |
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
| RA-3 | Partly done. | Names of the new controls checked (N08). VoiceOver needs the owner: `scripts/owner-check.sh` step 8. |
| RA-5 | Done. | Results below. The owner authorized metadata-only discovery of the real `~/.claude` and `~/.codex` on 2 December 2026. |
| RA-7 | Done except the open panel pass. | The open panel runs in `com.apple.appkit.xpc.openAndSavePanelService`, which the desktop automation could neither be granted nor send keys to (it was opened and dismissed, and once had to be ended by its exact process ID). `scripts/owner-check.sh` steps 1, 2, 4, and 5 cover cancel, grant, an OS-denied folder, and revoke, and the script checks the outcome from the saved settings. |
| RA-8 | Done. | DEC-PROD-010, F03, and section 28. F02's resume and per-file owner evidence are not derivable from metadata and move to P4. |
| RA-10 | Partly done. | Unchanged, plus the resident memory investigation (section 29, MEM-01). Cold-cache runs and the reference machine stay deferred; RA-10 and P10 are not complete. |
| RA-11 | Done except clicking the Menu Bar item. | A quit during a live scan through the real AppKit path is verified (REQ-UI-0006). The Menu Bar item needs the owner: `scripts/owner-check.sh` steps 6, 7, and 9. |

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

Owner check for RA-3, RA-7, and RA-11. Run `./scripts/owner-check.sh` in Terminal after `./packaging/macos/package-app.sh`. It creates disposable folders under `build/owner-check/`, starts Custos with empty isolated settings under the attempt-detection profile, prints nine numbered steps (open panel cancel and grant, scan, an OS-denied folder, revoke, closing the window, the Menu Bar item, a VoiceOver pass, and quitting from the Menu Bar), and, when Custos quits, prints the exit status, the lifecycle log lines, the saved grants, class exclusions, and activity with an ok or FAIL line for each step, and asks yes-or-no questions for what only the owner can see. The results are saved in `results.txt` in that run's folder. The check does not redirect the home folder, because the open panel does not start in an app whose home is redirected, so macOS can save the window position and the picker's last folder in Custos's own preferences; the settings folder is still isolated and checked.

After milestone 1: P4 against a synthetic external class, then P5 and P6 on generated fixtures using descriptor-relative operations in `custos-platform` and the SQLite journal in `custos-store`, then quarantine and restore, automation, signed release, and the Windows and Linux shells, as below.

| Order | Work | Advance only when |
|---|---|---|
| Now | Read-only alpha items above | Rust and Swift tests stay green. Do not enable mutation. |
| Then | P4, then P5/P6 on generated files if a class exists | Independent review of the artifacts. |
| Then | Quarantine and restore UI | F04, F05, F08, F11, N07. |
| Then | Automation and signed release | F06, F07, N01–N10, P7, P9, P10, commercial approvals. |
| Later | Windows adapter and WinUI 3 shell, then Linux adapter and GTK 4 shell, on the same core and C ABI | Demand and P8. |

Effort guesses from 30 November (2–4 weeks for a read-only alpha, 3–6 for a recoverable beta) are planning allowances, not schedule commitments.

### P4 candidate and the P4–P6 plan

Researched on 2 December 2026. Nothing below is implemented, and no cleanup, move, quarantine, or purge is enabled. DEC-SAFE-001 and REQ-CLEAN-0004 still apply.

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

1. P4, read-only. Record modification time in the catalog (the scan does not keep it today). Add a versioned Go build-cache layout detector and a finding kind whose eligibility is computed but never executable, with a reason code for every exclusion above. Test on generated caches: mismatched layouts, the `fuzz` directory, directory entries, multi-link files, recent entries, a clock moved backwards, and an observed `go` process. P4 passes when the computed set matches what Go's own trim would delete on the same fixtures, no entry outside the class is ever listed as eligible, an independent review agrees, and the owner accepts the class.
2. P5, generated fixtures only (at most 32 MiB, disposable journal, same-volume custody, no purge). Move with `renameatx_np` from the parent directory's descriptor using `RENAME_EXCL` (after checking `VOL_CAP_INT_RENAME_EXCL`), `RENAME_NOFOLLOW_ANY`, and `RENAME_RESOLVE_BENEATH`, all present in the host's `rename(2)` manual; compare device, inode, size, and modification time before and after; record each step in the REQ-REC-0001 journal; restore with `RENAME_EXCL`, including the occupied-by-identical-content outcome. Tests: an entry replaced between plan and move is skipped and explained; a symlink swap is refused; a cross-volume custody target is refused; `go build` succeeds after a move.
3. P6, generated fixtures only. Stop the mover at each journal state of the 30 November crash table and reconcile both copies, neither copy, and an identity mismatch without losing the only copy.
4. Only then, with an independent safety review and the owner's separate authorization, a first user-started move of real trim-eligible entries. Purge stays out of scope.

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
| Claude Code and Codex layout inventory | Yes | Synthetic fixtures | No |
| Read-only CLI | Yes | Yes | No |
| Executable cleanup, quarantine, restore, schedule | No | No | No |
| Windows, Linux, Protect, account, payments | No | Portable crates compile for Windows and Linux | No |

One independent, read-only review (the `reviewer` agent) was run against the 2 December change set. After one resumption to cover files it had not been given, its verdict was APPROVE with no blocking findings and five advisories. A1 (open the settings database read-write only after identifying it), A2 (a stale scan result could overwrite the app's view), and A3 (two documentation statements) were fixed afterwards and covered by tests. A4 (queued listings after the entry limit) and A5 (stricter root open) were fixed after the owner approved them (sections 26 and 14). All five fixes were then covered by the focused review below. A second, focused independent review of the final change set (the A1–A5 fixes, the C ABI scan entry points, the settings protection, containment, cancellation, concurrency, and the Menu Bar lifecycle) also returned APPROVE with no blocking findings. Its advisory 1 (a quit right after Cancel or Revoke did not wait for the cancelled scan) and advisory 3 (no test of the recovery path for Custos's own database with a hot journal) were fixed and tested; advisories 2 and 4 were fixed and advisory 5 was tested afterwards (section 36).

A third independent review covered the hardening commits `9a42837` to `7db15c9`: test isolation, the settings open, the deterministic entry-limit test, the quit outcome, UI-01, the offline script, capabilities and containment, APFS sharing, protected places, the F01 test, and the accessibility names. Its verdict was CHANGES_REQUIRED with four blocking findings, all confirmed and fixed with regression tests that failed before the fix:

- R1: the CLI exited 0 when the containment check refused the root, so the offline script could report a scan that never ran.
- R2: `scripts/verify-offline.sh` treated failures of `lipo`, `nm`, or `otool` as passes, and could accept sandbox-exec's own error as proof of enforcement.
- R3: the test-isolation guard could be bypassed with a different letter case, `..`, a relative path, or a symlinked parent while the folder did not yet exist.
- R4: a settings folder replaced by a symlink between the check and the open would have been followed.

Advisories A2 (an unreported share flag counted as zero), A3 (two app-test checks that passed trivially), A4 (the quit reply relied on a serial queue), and A5 (two reason texts and one error message overstated what happened) were also fixed. A1, a residual risk, is in section 36. On its one resumption the reviewer checked the fixes and returned APPROVE with no new issues. No review replaces the independent review required before the first mutation of an external file.

A fourth independent review covered the RA-8 and alpha follow-up commits `554f2eb` to `49834cd`: class exclusion, preview freshness, settings schema 2 and its upgrade, the lifecycle log, network attempt detection, and the owner check. Its verdict was APPROVE with no blocking findings and five advisories. Three of them failed an explicit owner criterion and were fixed, each with a test: A3, the owner check reported a clean exit as proof of no network attempt without first checking that the kill profile works (`e240e44`); A4, an access control list entry on the granted folder could change what Custos may do there without changing the recorded root state, so the preview stayed current (`1b45836`, whose test failed before the fix); and A5, the Menu Bar status line said complete for an outdated preview (`d64735d`). A1 and A2 are open in section 36. On its one resumption the reviewer checked those three fixes and the test-only commit `842e647` and returned APPROVE. It also found that the Overview Coverage box still said Complete for an outdated preview; this was fixed afterwards in `af2e6a8` with test assertions, and no review has covered that commit. Its remaining notes are recorded as limits: any `faccessat` error clears an access bit, so a transient error on a network volume can mark a preview outdated when nothing changed; and on a Mac without the Command Line Tools `/usr/bin/python3` is a stub, so the owner check's DNS control fails the run safely but may show an install prompt.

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
- P5/P6 have not been run. Mutation stays off.
- UI-01, fixed on 2 December (`41801ed`). Root cause: the split view measured the detail column at almost zero width, so text with a fixed vertical size wrapped one word per line and pushed the window's minimum height to about 2,400–2,600 points. A minimum detail width of 520 points fixed it. The fixed table height, ideal height, and `.contentMinSize` tried earlier did not address that cause. `testNoPaneRequiresAWindowTallerThanASmallScreen` lays out the real `RootView` with 400 findings for every pane. No colors, fonts, or layout other than that minimum width changed.
- Clicking the Menu Bar item still needs a person (roadmap RA-11, `scripts/owner-check.sh`). Quitting through the real AppKit path while a scan runs was verified on 2 December with the lifecycle log (REQ-UI-0006). The quit paths are also covered by app-model tests that call the same `prepareForTermination` as `applicationShouldTerminate`. A quit that reaches the 3-second limit is recorded and logged as a time-out with workers still running, never as a finished scan.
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
| P5/P6 not run; mutation off. | Open; mutation still impossible. | DEC-SAFE-001; no mutation API. |
| No independent reviewer had run. | Resolved. | Two independent reviews on 2 December (sections 35 and 38). |
| UI revoke during a scan not exercised (F01). | Resolved in the app model, with a revoke after the scan started and two denied roots; the `NSOpenPanel` grant is still manual. | `revoking_during_a_scan_discards_the_result_and_exclusions`, `testRevokingDuringALiveScanAndTwoDeniedRootsKeepCoverageHonest`. |
| Launch time not instrumented (N01); idle memory not measured (N02); 100k timing not measured (N03); cancellation latency not measured (N04). | Measured on one host, not the reference protocol. | Section 29. |
| The process probe was not asserted against a live process (REQ-MANAGE-0003). | Resolved. | `live_process_table_contains_this_test_process`; the running `claude` executable was observed. |
| Live Claude and Codex homes, VoiceOver, packet capture, NSOpenPanel automation, clean-machine install still required. | Live homes checked, metadata only, with the owner's consent; network attempts now detected, not only blocked. VoiceOver and the open panel need the owner (`scripts/owner-check.sh`); packet capture and a clean-machine install are open. | Roadmap items RA-1, RA-3, RA-5 (done), RA-7, and P9. |
| Class exclusion and live preview invalidation not implemented (F03); shared extents not measured (F09). | Class exclusion and event-driven preview invalidation implemented (DEC-PROD-010, F03); shared extents flagged per file. | Roadmap items RA-4 (done for reporting) and RA-8 (done). |

## 37. Research evidence and references

Primary pages used for the 1 December adapter behavior:

- [Claude Code directory layout](https://code.claude.com/docs/en/claude-directory), read 1 December 2026. Transcripts, checkpoints, memory, purge, and scratchpad paths.
- [Codex advanced configuration](https://developers.openai.com/codex/config-file/config-advanced), read 1 December 2026. `CODEX_HOME` and common files.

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
| 2 December 2026 | Test results for the hardening code (after the third review's fixes), moved here from section 28 when the RA-8 results replaced them: `cargo nextest run --workspace` 98 passed (core 27, platform 15, scan 13, store 22, session 12, ffi 6, cli 3); AddressSanitizer 95 passed (the command omitted `-p custos-cli`); `swift test` 18 passed (7 bridge; 11 app: model and render, cancellation, quit during a scan, quit right after Cancel, quit right after Revoke, quit time-out recorded as unconfirmed, quit while idle, Menu Bar status line, no pane needs a window taller than a small screen, F01 revoke with two denied roots, default settings folder isolation); Swift under AddressSanitizer and ThreadSanitizer 18 passed in each; fuzzing for 60 s: `rules` 15,393,214 runs, `reducers` 702,501, `legacy_settings` 9,942,205, `grant_path` 8,230,384; 30 s after the A1–A5 fixes: 7,211,689; 124,421; 5,216,290; 3,528,588; 30 s on the final hardening code with the v2 rule names: 7,200,426; 104,906; 4,508,826; 3,209,949. No crash, no artifact, no sanitizer report. |

## Appendix A. Stage 0 probe sources

The files under `benchmarks/stage0/` are the 30 November reproduction inputs: `probe.h`, `probe.c`, `bridge.swift`, `walk.swift`, `walk.go`, `measure.py`, `peak.py`, and `build.sh`. Copy them into a fresh `/private/tmp/custos-discovery.*` directory, run `build.sh`, then `python3 measure.py` and `python3 peak.py`. They do not scan the home folder and do not delete files.

## Appendix B. Build identity on 2 December 2026

- Product version `0.2.0` (Cargo workspace and `Info.plist`).
- Rule version `custos.rules.v2`.
- C ABI version `1` (`CUSTOS_ABI_VERSION`).
- Settings store schema `2` since 2 December 2026 (schema `1` before RA-8), SQLite `application_id` `0x43757374`.
- Bundle identifier `local.custos.macos` (provisional).
- Ad-hoc code signature on a universal (arm64, x86_64) bundle. Not Developer ID.
- `custos_core::MUTATION_ENABLED` is `false`, and the C ABI has no mutation function.
