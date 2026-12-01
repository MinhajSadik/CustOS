# Custos master requirements

**Status date:** 1 December 2026  
**Document role:** Single source of truth for product requirements, architecture, evidence, and roadmap.  
**Supersedes:** The Stage 0 discovery files previously under `docs/stage-0/`. Their valid requirements, measurements, and decisions are retained here. Reproduction sources for the 30 November 2026 probes are in `tests/fixtures/stage0/`.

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

Identifiers `F01`–`F12`, `N01`–`N10`, and `P1`–`P10` remain canonical. Newer identifiers use `REQ-<AREA>-NNNN` and do not restate those IDs. Do not renumber an existing requirement. Record changes in section 38.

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

## 4. Established product decisions

These decisions stand. A change needs evidence and a history entry.

| ID | Decision |
|---|---|
| DEC-PROD-001 | Name: Custos. Trademark clearance is a public-launch requirement, not an engineering blocker. |
| DEC-PROD-002 | Commercial closed-source desktop application. |
| DEC-PROD-003 | Initial release: macOS. Windows, then a named Linux desktop, come later. |
| DEC-PROD-004 | OS-specific native interfaces. The Mac UI is SwiftUI, with AppKit where SwiftUI cannot meet a qualified interaction. No web dashboard and no WebView shell. |
| DEC-PROD-005 | Local-first. An account is optional and is not required for core use. Core use works offline. |
| DEC-PROD-006 | Audience: general computer users, developers, AI users, professionals, and eventually organizations. Initial learning focus: developers, AI users, and power users. |
| DEC-PROD-007 | Initial capability: intelligent cleanup, plus the minimum agent-lifecycle inventory needed to explain AI artifacts. Access control and advanced governance come after the cleanup MVP. |
| DEC-PROD-008 | Solo development with AI coding agents. Planning budget about $50–100 per month for AI tools. No subscription purchase is assumed. |
| DEC-PROD-009 | Unknown, protected, active, or insufficiently verified data is never deleted automatically. Automatic cleanup requires informed authorization and a qualified class. |
| DEC-ARCH-001 | **1 December 2026.** The first Mac implementation is a Swift-only feature-oriented modular monolith. No Rust or Go core, no daemon, and no localhost server. Revisit a shared core only when a second OS client exists (P1, P8). |
| DEC-ARCH-002 | Foreground app only until closed-app scheduling passes P7. |
| DEC-SAFE-001 | Mutation, quarantine, purge, and unattended cleanup stay disabled until P4, P5, and P6 pass for a named external class. P7 is additionally required before unattended runs. |
| DEC-OS-001 | Provisional deployment floor: macOS 26, Apple silicon. The only executed host is macOS 27.2.1, Darwin arm64, Apple silicon. Intel and macOS 26 are not yet tested. |
| DEC-COM-001 | No license check, payment, or account in the engineering builds. Restoration, once it exists, must work without payment. A perpetual license for automation remains a hypothesis, not an implementation. |

**DEC-ARCH-001 evidence.** Swift 6.4.2 and the macOS 27.2 SDK are installed. Rust is not installed, and installing a toolchain was not approved. Go 1.27.3 is installed. The 30 November probes showed a Swift/C scalar call and that Swift and Go both counted 5,120 empty files. Go's median was lower on that one warm tree. That does not justify a second language inside the Mac app. P1 says to prefer a shared core only if two clients consume it. There is no second client. The native UI decision already requires SwiftUI/AppKit. A Go or Rust core would add a boundary that has not earned its cost.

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

Cleaning only files that Custos created does not qualify the cleanup feature. A read-only build must not be described as a finished cleanup product.

## 7. Core product capabilities

| Capability | Responsibility | First Mac slice |
|---|---|---|
| Clean | Classify resources and, when qualified, clean eligible ones. | Read-only classification and preview. No mutation. |
| Manage | Discover agents, sessions, workspaces, and resource relationships. | Passive, version-unknown inventory of Claude Code and Codex layouts inside a granted folder. |
| Protect | Inventory and later govern supported access. | Not implemented. Requirements remain. |

General cleanup categories are shown only when a rule can explain them. `node_modules`, `__pycache__`, `.build`, `DerivedData`, `.next`, and `go-build` are review-only. They are not disposable. Ambiguous names such as `dist`, `build`, `target`, and `vendor` are not classified as caches.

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

Numbers below are the release contract. The current slice meets the subset marked in section 35. It does not meet the full acceptance checks.

| ID | Requirement | Acceptance check | Implementation | Verification |
|---|---|---|---|---|
| F01 | The user chooses roots and supported detectors, sees omissions, and can revoke a root. The default scan is metadata-only and works offline. | Clean account, no network, no license server. Grant one synthetic root, deny another, revoke the first during a scan. Show partial coverage and stop new work for both denied roots. | In progress. Grants, revoke, metadata scan, and denial are implemented. UI revoke-during-scan was not exercised. | Unit-tested denial, cancellation, and budgets. Not release-verified. |
| F02 | Findings show identity, owner/session evidence, state, last observation, storage units, confidence gaps, and action availability. | Two agents share a workspace, one resumes, and a third resource lacks evidence. The first two keep separate relationships. The third says owner unknown. | In progress. Separate Claude and Codex reports exist. Resume and shared-workspace cases are not implemented. Unknown is explicit. | Unit-tested on synthetic layouts. |
| F03 | Preview is read-only. Rows carry rule version, scope, reason, count, estimated bytes, and restore terms. The user can exclude an item, class, or root. | Identical evidence repeats. The preview changes nothing. It goes stale when evidence, policy, or authorization changes. | Implemented for item and prefix exclusion. Class exclusion and live invalidation are not implemented. There is no executable plan to go stale. A new scan replaces the snapshot. | Unit-tested exclusion and zero executable actions. |
| F04 | A supported action moves only a currently eligible identity into recoverable custody. A changed selection is skipped and explained. | Identity, root, and activity changes invalidate the item. Record per-item outcomes, including mixed success. | Blocked by DEC-SAFE-001 and P5. | Not verified. |
| F05 | Restore works offline, without payment, and never overwrites an existing file. Retention is visible. Expiry is a separate authorization. | Occupied name, missing root, permission loss, expired license, and restart leave an intelligible recovery path. | Blocked. No custody store exists. | Not verified. |
| F06 | Standing consent names roots, rules, window, caps, action, and revocation. A broader rule needs new consent. | Enable a rule, restart, revoke between plan and action, and simulate a more permissive rule. No new item starts under stale consent. | Deferred until automation. | Not verified. |
| F07 | Scheduling coalesces missed or overlapping triggers, respects pause, and resumes from checked state. An idle app does not scan continuously. | Manual and scheduled triggers overlap. Sleep across three deadlines. One job owns the scope. At most one catch-up run is due. | Deferred until P7. | Not verified. |
| F08 | Local history records what evidence authorized or denied an action and how to recover. Raw sensitive input is excluded. | Trace each operation by ID through cancellation or restart. Exports contain no paths that are unnecessary, transcripts, commands, user names, or tokens. | In progress. Grant and scan summaries are stored. They are not an operation journal. | Unit-tested capacity. Export not implemented. |
| F09 | The UI distinguishes logical, unique allocated, potentially reclaimable, quarantined, and observed free-space change. | Hard links, sparse files, shared extents, and same-volume moves are labeled or marked unknown. A move alone earns zero reclaimed-byte credit. | Implemented for labels. Reclaimable is “none qualified.” Quarantine is “not enabled.” Free-space change is “not measured.” | Unit-tested hard link, sparse file, and symlink. Shared extents not measured. |
| F10 | Protected resources include source, worktrees, conversations, credentials, private data, live sessions, configuration, databases, backups, sync roots, and system-managed paths. | Each protected class, an unsupported agent version, and an incomplete tree stay non-executable. A grant, old timestamp, or low disk space cannot upgrade them. | In progress. Name and layout rules cover source control, credential names, database names, Claude/Codex state, and scratchpads. Worktrees, backups, and sync roots are not special-cased beyond “unknown is not actionable.” | Unit-tested representative fixtures. Not every class. |
| F11 | The user can disable a detector, pause automation, cancel a scan, and continue recovery after a detector disappears. | Disable the originating module after quarantine. Recovery still restores from an independent manifest. | In progress for cancel. Recovery manifest does not exist. | Cancellation unit-tested. Recovery blocked. |
| F12 | Each platform advertises the capabilities it can deliver for the volume and OS version. Core use needs neither registration nor connectivity. | Denied permissions, a missing service, an unknown format, and an unsupported volume downgrade visibly. A fresh offline install can scan and recover authorized fixtures. | In progress. Gaps are visible. Recovery and offline install of a signed build are not done. | Unit-tested gaps. Install not verified. |

## 10. Non-functional requirements

The reference machine is a proposal: an Apple silicon Mac with 8 GiB of RAM and an internal SSD, on the oldest supported macOS, plus a current macOS machine. Record hardware, OS build, disk format, free-space band, power mode, app version, and fixture hash. The 30 November and 1 December runs do not meet that protocol. Thresholds are proposals until P10.

| ID | Proposed threshold | Qualification | Implementation | Verification |
|---|---|---|---|---|
| N01 | Usable window p95 ≤2 s warm and ≤4 s first launch after login. No mandatory startup scan. | 30 release-build launches per condition. Gatekeeper first open recorded separately. | Not measured. The 1 December process started and was still running after 23 seconds. Launch time was not instrumented. | Not verified. |
| N02 | Visible app ≤100 MiB resident after settling. Combined idle CPU ≤0.5% of one core over 10 minutes. No resident worker when the app is closed and scheduling is off. | Three 10-minute traces. | No daemon is installed. Idle memory was not measured. | Not verified. |
| N03 | Metadata-only 100k-entry tree p95 ≤30 s warm and ≤60 s cold on minimum hardware. No payload reads. At most two directory workers. | 20 runs on a disposable disk. | Two-worker cap is enforced and unit-tested. 100k timing is not measured. Payload reads are not used by the scanner. | Worker cap unit-tested. Timing not verified. |
| N04 | p95 ≤100 ms input-to-feedback during scans. Cancellation acknowledged ≤250 ms. Worker quiet ≤2 s p95. | 30 runs, including a delayed filesystem response. | Cancellation is cooperative. Latency was not measured. | Not verified. |
| N05 | One million entries within 256 MiB combined scanner peak. Page enumeration, 64 handles, queue depth 256, resumable progress. | Wide, deep, and Unicode trees. | Entry cap is 100,000. Results above the cap are partial. One million entries are not supported in this slice. | Cap unit-tested. Memory not verified. |
| N06 | One mutation job per root, one journal writer, 60 s per wake, one catch-up after sleep. | Injected triggers, clock shifts, and wakes. | Not implemented. | Not verified. |
| N07 | No protected changes, no silent losses, no duplicate receipts. Every interrupted intent ends in a proven state or visible manual recovery. | Interrupt around each durable transition. | No mutation, so no protected bytes are changed by Custos. The crash-recovery contract is not implemented. | Not verified. |
| N08 | Complete scan, denial, authorize, cancel, and restore with keyboard and VoiceOver. Risk states are not distinguished by color alone. | Scripted and human walkthrough. Later Narrator and Orca. | Buttons use text labels. A VoiceOver walkthrough was not done. Restore does not exist. | Not verified. |
| N09 | No outbound app requests during offline core flows. Default diagnostics exclude secrets, raw paths where not required, transcripts, and command lines. | Network observer and canaries. | The app code does not construct network requests. A packet capture was not run. Scan summaries include the granted root path and counts, not file contents. | Canary unit-tested in scan results. Network not verified. |
| N10 | 72-hour soak. After settling, resident memory within 10% of the post-warmup baseline. No orphan jobs, monotonic FD growth, or unbounded journal. | One-minute samples. | Not run. | Not verified. |

## 11. Platform architecture

Custos is a feature-oriented modular monolith in the user process.

| Module | May do | Must not do |
|---|---|---|
| `CustosApp` | Present grants, scans, findings, and settings. | Read or mutate the filesystem except through session APIs. Persist only through `GrantStore`. |
| `CustosSession` | Walk a granted root, apply budgets, persist grants and exclusions. | Delete user files. Cross a volume. Follow a nested symlink. |
| `CustosPlatformMac` | `lstat` / `fstatat` / `readdir`, `statfs`, process names, host facts. | Read file bytes. Use private `libproc` task info as proof. |
| `CustosInventory` | Count Claude Code and Codex layouts from names. | Open transcripts, `auth.json`, `history.jsonl`, or settings. |
| `CustosCleanup` | Classify and build a non-executable plan. | Emit an executable action. |
| `CustosCore` | Identifiers, totals, reason codes, budgets. | Perform I/O. |

Disabling a future detector must cancel its jobs and must not delete recovery data. Quarantine restore, once it exists, must work after the detector that created the item is removed (F11).

Native authority stays in the platform adapter. A second language requires a versioned C ABI with explicit free and cancel, no cross-runtime panics, and a second real client. That ABI is not introduced now.

## 12. Technology stack and architectural decisions

| Area | Choice | Not chosen, and why |
|---|---|---|
| Language | Swift 6. | Rust and Go stay candidates for a later shared core or worker. The 5,120-file probe is not a language ranking. |
| UI | SwiftUI on macOS 26+. | WinUI and GTK are future shells. Tauri, Flutter, and a shared web UI contradict DEC-PROD-004. |
| Persistence now | JSON settings in Application Support, mode 0600, directory 0700. | SQLite is required before the first external move, not before read-only inventory. |
| Scan | POSIX directory listing, at most two workers, 100,000 entries, depth 64 by default. | FSEvents is not used. A change invalidates nothing automatically; the user rescans. |
| Signing now | Ad-hoc signature so a local bundle opens. | Developer ID, notarization, and Sparkle wait for P9 and owner approval. |
| Distribution identity | Provisional bundle ID `local.custos.macos`. | The owner sets the final identifier before any public build. |

Package layout:

```text
Sources/CustosCore
Sources/CustosPlatformMac
Sources/CustosInventory
Sources/CustosCleanup
Sources/CustosSession
Sources/CustosApp
Tests/CustosTests
Tests/fixtures/stage0
packaging/macos
```

Future Windows and Linux apps consume the same reason codes and policy decisions. They are not started.

## 13. Shared platform services and module boundaries

Implemented shared behavior: file identity `(device, inode)`, storage totals, coverage gaps, reason codes, rule version `custos.rules.v1`, scan budgets, grant records, and a non-executable plan.

Not implemented, and not stubbed: policy engine for access control, job coordinator for mutation, scheduler, audit journal, recovery manifest, capability plugins, and background IPC.

A scan-completed result cannot cause a mutation. There is no mutation API.

## 14. Resource identity, ownership, provenance, and relationships

A regular file's identity is the volume device and inode from `fstatat` with `AT_SYMLINK_NOFOLLOW`. Hard links share that identity. Unique logical and unique allocated totals count it once. Named logical totals count each directory entry.

Before a directory is listed, the scanner opens it with `O_NOFOLLOW` and checks that the opened descriptor still has the listed identity. A mismatch is a gap, not a descent. This is necessary for a read-only scope promise. It is not yet a mutation primitive and does not satisfy P5.

Provenance in this slice is layout evidence only: a path matched a documented Claude Code or Codex shape, or it did not. Version is unknown. Activity is one of: a matching executable name was visible, no such name was visible, or process names could not be read. “No such name” is not evidence that the files are unused.

## 15. Clean module requirements

| ID | Title | Behavior | Release | Status |
|---|---|---|---|---|
| REQ-CLEAN-0001 | Versioned non-destructive rules | Rules carry `custos.rules.v1`. Missing evidence produces no executable action. Age, size, duplicate content, Git ignore state, and directory names cannot by themselves authorize removal. | Mac read-only alpha | Implemented. Unit-tested. Not release-verified. |
| REQ-CLEAN-0002 | Read-only preview | The plan states that it does not change files. `executableCount` is 0. A `verifiedDisposable` state is downgraded to review. Potentially reclaimable bytes are null, not zero. | Mac read-only alpha | Implemented. Unit-tested. |
| REQ-CLEAN-0003 | Exclusions | The user can hide a finding path, or a prefix, from the preview. Hidden items remain in storage totals and on disk. Revoking a grant removes its exclusions. | Mac read-only alpha | Implemented. Unit-tested for prefix match. UI path not instrumented. |
| REQ-CLEAN-0004 | Qualified external class | At least one externally produced class must pass attribution, disposal eligibility, identity-bound mutation, and recovery before any cleanup execution is enabled. | Recoverable cleanup beta | Blocked on P4–P6. |
| REQ-CLEAN-0005 | Producer-owned retention | Where a producer already deletes its own caches, Custos does not add a second unattended purge. Claude Code's retention sweep and `claude purge`, and Go's cache cleaner, remain the producer's own tools until a finer contract exists. | Cleanup MVP | Planned. |

Protected name rules, case-insensitive: `.env` and `.env.*`, `credentials`, `credentials.json`, `id_rsa`, `id_ed25519`, `secrets.json`, `*.pem`, `*.p12`, plus regular files ending in `.sqlite`, `.sqlite3`, `.sqlite-wal`, `.sqlite-shm`, or `.db`. `*.key` is intentionally not a rule because it collides with unrelated files.

Protected directory names: `.git`, `.svn`, `.hg`, `.claude`, `.codex`.

Review directory names: `node_modules`, `__pycache__`, `.build`, `DerivedData`, `.next`, `go-build`. A protected file inside a review directory is listed separately and stays protected.

## 16. Manage module requirements

| ID | Title | Behavior | Release | Status |
|---|---|---|---|---|
| REQ-MANAGE-0001 | Claude Code passive discovery | Inside a granted folder, recognize `.claude` as project configuration or as a state home when `projects/`, `history.jsonl`, or `.credentials.json` is present. Count project directories, transcript-like `.jsonl` files, superseded names, `file-history` children, and `memory` directories. Do not open those files. | Mac read-only alpha | Implemented. Unit-tested on a synthetic tree. Not checked against a live Claude home. |
| REQ-MANAGE-0002 | Codex passive discovery | Recognize `.codex` as project configuration or as a state home when `auth.json`, `history.jsonl`, `sessions`, or `archived_sessions` is present. Do not open files. A `sessions` directory is reported as an unconfirmed layout. | Mac read-only alpha | Implemented. Unit-tested. |
| REQ-MANAGE-0003 | Unknown activity | Absence of a process named `claude` or `codex` does not mark resources abandoned. Presence of that executable name marks matching findings as an active hold and still does not identify a session. Command-line arguments are not collected. | Mac read-only alpha | Implemented. The probe was not asserted against a live process in the unit tests. |
| REQ-MANAGE-0004 | Scratchpads stay | A directory is treated as a Claude scratchpad only when the path matches `claude-<numeric uid>/<project>/<session>/scratchpad` with at least one component between the uid component and `scratchpad`. It is retained. A folder merely named `scratchpad` is not. | Mac read-only alpha | Implemented. Unit-tested. |
| REQ-MANAGE-0005 | Grant separation | A workspace grant does not include `~/.claude` or `~/.codex`. The UI may offer to open a panel there if the directory exists. The user still confirms. Existence is checked. Contents are not listed until the grant. | Mac read-only alpha | Implemented. Not UI-tested. |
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

Unsupported agents and unknown versions produce inventory gaps, not cleanup actions.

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
| REQ-OS-0001 | macOS scans are metadata-first, cancellable, and bounded. Permission failure, budget, depth, identity change, and cancellation become partial coverage. | Implemented. Unit-tested. |
| REQ-OS-0002 | Nested symlinks are not followed. A granted root that is itself a symlink may be followed once and must be labeled. Volume boundaries are not crossed. | Implemented. Unit-tested. |
| REQ-OS-0003 | The Mac UI uses SwiftUI and system appearance, including light and dark. Empty, scanning, partial, denied, and unavailable states use text, not color alone. | Implemented. Not inspected with an accessibility client. The process launched; the window image was not captured. |
| REQ-OS-0100 | Windows uses a separate native shell. NTFS identity, reparse points, and Cloud Files placeholders are read-only until P8. | Deferred |
| REQ-OS-0200 | Linux uses one named desktop and filesystem first. Bind mounts, inode identity, and Trash or same-filesystem custody are qualified before any claim of parity. | Deferred |

macOS mechanisms for later work, not used now: security-scoped bookmarks if the app becomes sandboxed, FSEvents as a dirty hint plus rescan, `SMAppService` only after P7, and Endpoint Security only for a separately approved Protect release.

Windows and Linux notes in the 30 November platform matrix remain the starting point for those ports. They are not implementation requirements for this tree.

## 21. UI and information architecture

REQ-UI-0001. The production UI is a native Mac window. This build's sections are Overview, Cleanup, AI Agents, Activity, and Settings.

REQ-UI-0002. Recovery and Automation are omitted until they work. The cleanup screen says that no action is available.

REQ-UI-0003. Storage labels use the words logical, unique allocated, potentially reclaimable, quarantine, and observed free-space change, with the meanings in section 22.

REQ-UI-0004. A selected finding shows reason codes and an action explanation.

REQ-UI-0005. Future agent detail, when Protect exists, connects Overview → Access → Activity → Resources → Cleanup. It is not a screen now.

The 1 December build shows host memory, model identifier, and OS version from `sysctl` and `uname` when those calls succeed. Volume availability comes from `statfs` and is labeled as availability, not reclaimable space.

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

**30 November accounting probe.** Three regular names, two unique regular identities, one symlink. By-name logical 8,421,376 bytes. Unique logical 8,404,992 bytes. Unique allocated 16,384 bytes. No files were removed. The 1 December unit test repeats the hard-link and sparse-file distinction on a smaller fixture.

Default processing is local. The app must not upload file contents, conversations, credentials, command arguments, or private paths. Optional telemetry is off and is not implemented.

Do not bypass TCC, Full Disk Access, or the App Sandbox. This build is not sandboxed. It still scans only folders the user grants, plus the host facts above. Sandbox versus unsandboxed direct distribution is undecided until P9.

LLM output must not approve an action, change a grant, or override a denial. No model is called.

Threats that remain even after later controls: a same-user process can alter files the user can alter; a journal is not tamper-proof against an equal user; signing does not defeat a determined same-user peer, disk corruption, or an administrator.

## 23. Permissions, authorization, and enforcement boundaries

REQ-SEC-0001. The scanner does not read file contents. Directory listing uses `open`, `fdopendir`, `readdir`, and `fstatat`.

REQ-SEC-0002. Settings writes refuse a symlink at the settings directory or `state.json`, and refuse to overwrite an unreadable file or a file whose `schemaVersion` is not 1.

REQ-SEC-0003. Process discovery uses `sysctl` `KERN_PROC_ALL` and keeps only whether the executable name equals `claude` or `codex`, case-insensitively. Arguments are not stored.

REQ-SEC-0004. Future IPC, if P7 requires it, uses a per-user authenticated channel, typed commands, and peer checks. It exposes no shell and no arbitrary path action.

There is no root helper and no Full Disk Access prompt in this build.

## 24. Background execution, scheduling, and automation

REQ-AUTO-0001. This slice has no login item, LaunchAgent, scheduled job, or timer. Closing the app leaves no Custos worker. **Implemented by absence. Not soak-tested.**

REQ-AUTO-0002. Standing consent, retention windows, pause, resume, and revocation are required before any automatic cleanup. A broader rule invalidates old consent. **Planned. Depends on F06, F07, P7, and DEC-SAFE-001.**

REQ-AUTO-0003. The first automatic action, if the owner later approves one, is a reversible same-volume move of a qualified class. Unattended permanent purge is a separate consent and is not part of the proposed first automation release.

Proposed trial limits from 30 November, not implemented: one producer, one rule version, regular single-link local files, at least seven days after a proven release, at most 25 items and 1 GiB of estimated unique allocation per run, then at least 30 days of recovery before a separate purge. Caps are risk limits, not proof of safety. Clock rollback defers eligibility.

## 25. Recovery, auditing, and operational reliability

REQ-REC-0001. Before the first external move, use a local SQLite journal and a per-item manifest. States: planned → intent recorded → custody confirmed → restored or separately purged, plus a visible unresolved state. The database transaction and the filesystem rename are not atomic. Reconciliation must handle both copies, neither copy, and an identity mismatch. **Planned. Blocked on P5 and P6.**

REQ-REC-0002. Restore never overwrites. A missing original root, occupied name, or offline volume keeps custody and asks for a new empty destination. **Planned.**

REQ-REC-0003. Recovery works offline and without a license. **Planned. The license part is already true because there is no license check.**

REQ-REC-0004. Activity history is capped at 100 events. Clearing activity must not delete a future custody manifest. **Cap implemented for scan notes. No custody manifest exists.**

The 30 November crash table remains the contract for P6. It has not been executed.

## 26. Performance and resource efficiency

REQ-PERF-0001. Directory listing concurrency is clamped to 2 even if a caller asks for more. **Implemented. Unit-tested with a hook that delays listing.**

REQ-PERF-0002. A scan stops at 100,000 recorded entries or depth 256, whichever limit is configured, and marks the result partial. The default depth is 64. **Implemented. Unit-tested at 1 entry and depth 0.**

REQ-PERF-0003. Do not claim N01–N05 until the reference-machine protocol has raw samples. The 5,120-file timings in section 29 are not those claims.

## 27. Configuration, persistence, migration, and compatibility

`~/Library/Application Support/Custos/state.json` stores schema version, grants, exclusions, and activity. It stores paths the user granted. It does not store file contents.

| Schema | Reader behavior |
|---|---|
| Missing file | Empty state. A save may create it. |
| Version 1 | Load and save. |
| Any other version | Do not load it into the editor and do not overwrite it. |
| Unreadable or symlink | Do not overwrite it. |

Grants are not security-scoped bookmarks. If the app is later sandboxed, bookmarks become a migration, not a silent behavior change.

Rule version is `custos.rules.v1`. A rule change that broadens cleanup invalidates future standing consent. There is no standing consent yet.

## 28. Testing and verification requirements

Unit tests live in `Tests/CustosTests` and use synthetic directories under the system temp directory. They must not read or modify the user's home, agent state, or keychain.

Required cases already covered by tests on 1 December 2026: hard-link and sparse-file accounting, symlink non-descent, root symlink followed once, permission denial, entry and depth budgets, cancellation, two-worker cap, Claude and Codex counts without leaking file-body canaries, scratchpad shape, plan downgrade, exclusions, settings permissions, schema refusal, and settings symlink refusal.

Still required before the corresponding claim: live Claude and Codex homes, VoiceOver, packet capture, N01–N10, P4–P10, UI automation of grant and revoke, and a clean-machine install.

`swift test` on 1 December 2026 ran 12 tests, 0 failures, on the host below. That command is the verification record for those tests. It is not release qualification.

## 29. Technical feasibility, PoC results, and outstanding validation

### Executed probes, 30 November 2026

Host reported macOS 27.2 (26B123), Darwin arm64, Swift 6.4.2, Clang 21.0.0, Go 1.27.3. The temp root was APFS. Hardware model and RAM were not available to that runner. Rust was not on `PATH`. No toolchain was installed. The fixture and build caches were about 106 MiB outside the project directory. No customer data, privileged operation, or deletion was used.

| Probe | Result | Limit of the claim |
|---|---|---|
| Swift/C boundary | Optimized Swift binary linked a C object, printed `C ABI sum 13`, and instantiated a SwiftUI view type. | A scalar call compiles. Rendering, accessibility, cancellation, and packaging were not tested. |
| Metadata walk | Both walkers printed `5120 0` on all 22 invocations including warmups. Median 19.44 ms Swift/Foundation and 13.97 ms Go/WalkDir. | One warm empty tree. No language ranking. |
| Accounting | 8,421,376 logical bytes by name, 8,404,992 unique logical, 16,384 unique allocated. | No clones, snapshots, or free-space delta. |

Swift timings in milliseconds, sample order: 29.36, 22.00, 21.67, 19.45, 19.16, 19.50, 19.14, 19.43, 18.84, 19.23.

Go timings: 18.14, 16.74, 15.78, 14.78, 13.76, 12.51, 14.19, 13.51, 13.75, 13.29.

Darwin peak RSS, five short-lived processes, bytes. Swift median 7,815,168. Go median 7,553,024. These are not idle UI measurements.

Reproduce from `tests/fixtures/stage0/` with a new directory `mktemp -d /private/tmp/custos-discovery.XXXXXXXX`, using the installed Swift and Go toolchains and no network module downloads. The measurement driver refuses to run unless its working directory is that temp folder.

### Validation map

| ID | Question | Status | Gates |
|---|---|---|---|
| P1 | Does a shared core earn its cost? | Not run. DEC-ARCH-001 accepts Swift for the Mac slice without it. | Revisit before Windows. |
| P2 | Can the native UI and boundary stay usable under load? | Not run. A SwiftUI window process launched on 1 December. Load, VoiceOver, and cancellation latency were not measured. | Read-only alpha UX. |
| P3 | Which bytes can be accounted for? | Partial. 30 November probe and 1 December hard-link/sparse test. No APFS clone, snapshot, or placeholder test. | Any reclaimable-byte claim. |
| P4 | Can an external class be attributed and shown to be disposable? | Not run. Scratchpads are retained, not a candidate. No class is disposable. | Any cleanup execution. |
| P5 | Can a move and restore bind to the intended item? | Not run. Authorized shape: generated files, ≤32 MiB, disposable journal, same-volume custody, no purge. | F04 and any mutation. |
| P6 | Can interruption be reconciled without losing the only copy? | Not run. Same fixture limits as P5. | F05, F11, REQ-REC-0001. |
| P7 | Does closed-app scheduling need IPC? | Not run. Foreground-only until it passes. | F06, F07, automation. |
| P8 | Are platform fallbacks honest? | Not run. | Windows and Linux releases. |
| P9 | Can the exact release be installed and updated? | Not run. Local ad-hoc signature only. | Public or paid distribution. |
| P10 | Can the product stay inside N01–N10? | Not run. | Performance claims and commercial Mac release. |

P5 and P6 may be run later on generated fixtures only. They do not authorize permanent deletion, live hooks, service registration, elevated privileges, signing-account access, or host configuration changes.

## 30. MVP scope and release acceptance criteria

The Mac cleanup MVP is not this build. This build is the start of milestone 1.

| Milestone | Exit criteria | State on 1 December 2026 |
|---|---|---|
| 1. Read-only alpha | Two versioned discovery adapters, chosen roots, explanations, cancellation, storage labels, offline launch, F01–F03, F09, F10, and F12 on the tested Macs, plus a human accessibility pass. | In progress. Adapters, labels, cancellation, and explanations exist and have unit tests. Accessibility, offline packet capture, and a second Mac are open. |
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
7. Windows, then one Linux desktop, each with P8.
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

Local commands that have been run:

- `swift test` — 12 tests, 0 failures, 1 December 2026.
- `./packaging/macos/package-app.sh` — release binary, ad-hoc signature, bundle ID `local.custos.macos`, minimum OS 26.0. Not notarized. `TeamIdentifier` is unset.

CI is not configured. The owner has not created the Git repository. When they do, CI should run `swift test` on macOS with pinned tools, keep signing secrets out of pull requests, and treat a safety-test failure as a release block. GitHub-hosted macOS minutes were listed at $0.062 per minute on 30 November 2026. Do not enable hosted jobs until a billing cap is set.

Distribution target, after P9: Developer ID, hardened runtime, notarization, staple, and a test of the exact bytes on a clean machine. Sparkle 2 is a candidate only after signed updates and key storage are approved. A signed manual build is enough for a private trial. No public post, domain, or installer publication without approval.

Recovery format, once it exists, must remain readable across supported upgrades. An older binary must not be allowed to rewrite a newer journal.

## 33. Commercial readiness, licensing, updates, and support

Do not charge, advertise a paid feature, or require an account for this build.

Planning figures from 30 November, not commitments: a $29 license at a 5% plus $0.50 merchant fee leaves about $27.05 before tax, refunds, and support. At $39, about $36.55. Apple Developer Program was listed at $99 per year. At $50–100 per month of AI tools plus that fee, the narrow annual cash example was $699–1,299, or roughly 26–49 sales at $29 before the developer's time. A 20-minute support assumption at $30 per hour dropped the $29 contribution to about $17.05. These are sensitivity checks, not a forecast.

Third-party code in this build is the Apple SDK and the Swift standard library. SQLite is not linked yet. Closed-source distribution must not add a GPL-only component without a review. A competitor's public rules may not be copied.

Before any sale: privacy notice, support and recovery policy, supported OS list, license terms, refund path, and a cleared name in the launch jurisdictions.

## 34. Implementation roadmap and dependencies

The long pole is: a real disposable class → identity-bound move → restart-safe restore → user trust in automation. More detectors, a domain, or an account do not shorten it.

| Order | Work | Advance only when |
|---|---|---|
| Now | Read-only Mac slice in this tree | Unit tests stay green. Do not enable mutation. |
| Next | Close F01 UI and accessibility gaps. Decide whether any external class is even a P4 candidate. | Owner agrees the candidate is worth a fixture test. |
| Then | P5/P6 on generated files if a class exists | Independent review of the artifacts. |
| Then | Quarantine and restore UI | F04, F05, F08, F11, N07. |
| Then | Automation and signed release | F06, F07, N01–N10, P7, P9, P10, commercial approvals. |
| Later | Windows, then Linux | Demand and P8. |

Effort guesses from 30 November (2–4 weeks for a read-only alpha, 3–6 for a recoverable beta) are planning allowances, not schedule commitments.

## 35. Requirement implementation and verification status

Host for the 1 December work: macOS 27.2.1 (26B131), Darwin arm64, Xcode 27.2 (27B52), Swift 6.4.2. Model identifier and RAM were not recorded in the test log. The packaged process PID 63019 was still running 23 seconds after launch. Apple Events access was not granted, so the window title and pixels were not read. Screen recording for automated capture was not available.

| Area | Implemented | Unit-tested | Release-verified |
|---|---|---|---|
| SwiftUI app shell and five sections | Yes | Build and process launch only | No |
| Granted roots, revoke, exclusions, activity cap | Yes | Store and plan tests | No |
| Metadata scan, budgets, cancel, symlink and volume rules | Yes | Yes | No |
| Storage labels | Yes | Yes | No |
| Claude Code and Codex layout inventory | Yes | Synthetic fixtures | No |
| Executable cleanup, quarantine, restore, schedule | No | No | No |
| Windows, Linux, Protect, account, payments | No | No | No |

No independent reviewer ran against this diff. One is required before the first mutation of an external file. This read-only slice does not meet that trigger. The absence of a review is not a verification of the scanner.

## 36. Known limitations, risks, and deferred decisions

- The scan can still miss a race in which a directory is replaced after listing and before a later open. The open uses `O_NOFOLLOW` and rechecks identity. That reduces the chance of leaving the root. It was not proven with a deterministic race test.
- Unique allocated bytes are not exclusive physical bytes on APFS.
- A directory listing is not proof of which agent wrote a file.
- Process names collide with unrelated programs that use the same executable name. The result is an active hold, which is the conservative direction.
- Settings paths are stored in the clear under the user account. A same-user process can read them.
- macOS 26 and Intel are untested. The binary's minimum version is 26.0.
- Commercial name, price, seller, and jurisdictions are open.
- Unattended purge remains unspecified. Recommendation: do not offer it in the first automation release.
- Sandbox versus unsandboxed direct distribution is open.
- P5/P6 have not been run. Mutation stays off.

## 37. Research evidence and references

Primary pages used for the 1 December adapter behavior:

- [Claude Code directory layout](https://code.claude.com/docs/en/claude-directory), read 1 December 2026. Transcripts, checkpoints, memory, purge, and scratchpad paths.
- [Codex advanced configuration](https://developers.openai.com/codex/config-file/config-advanced), read 1 December 2026. `CODEX_HOME` and common files.

30 November research that remains part of the record, and was not re-fetched page by page on 1 December except where a path decision depended on it:

- Competitor and brand pages linked in section 5.
- [Claude hooks](https://code.claude.com/docs/en/hooks), [sessions](https://code.claude.com/docs/en/sessions), [settings](https://code.claude.com/docs/en/settings), and [permissions](https://code.claude.com/docs/en/permissions).
- [Codex app server](https://developers.openai.com/codex/app-server/) and [configuration reference](https://developers.openai.com/codex/config-reference/).
- [Apple file protection and APFS space sharing](https://support.apple.com/en-asia/guide/security/seca6147599e/web).
- [Apple exclusive rename capability](https://developer.apple.com/documentation/foundation/urlresourcevalues/volumesupportsexclusiverenaming).
- [SQLite atomic commit](https://sqlite.org/atomiccommit.html).
- [Go build cache](https://pkg.go.dev/cmd/go#hdr-Build_and_test_caching).
- Platform notes for Windows and Linux in the 30 November matrix: file IDs, reparse points, Cloud Files, `statx`, `openat2`, inotify, Trash specifications, Landlock, WinUI, GTK, and Flatpak. They are background for future ports.

Bright Data was not available in this session because the API token was rejected. The 1 December page reads used another fetch path against the official URLs above. Prices and trademark status were not rechecked on 1 December and stay dated 30 November 2026.

## 38. Decision and requirement change history

| Date | Change |
|---|---|
| 30 November 2026 | Stage 0 discovery recorded F01–F12, N01–N10, P1–P10, competitor and brand notes, and three local probes. No production code. |
| 1 December 2026 | Those documents were consolidated into this file. The Stage 0 markdown files were removed after their requirements and measurements were copied here. Probe sources moved to `tests/fixtures/stage0/`. |
| 1 December 2026 | DEC-ARCH-001, DEC-ARCH-002, DEC-SAFE-001, DEC-OS-001, and DEC-COM-001 recorded. Swift-only read-only Mac app started. |
| 1 December 2026 | Claude scratchpad location corrected from the current directory documentation. Scratchpads are retained. They are not the disposable-class candidate. |
| 1 December 2026 | Codex `sessions` layout marked unconfirmed against the current advanced-configuration page. |

## Appendix A. Stage 0 probe sources

The files under `tests/fixtures/stage0/` are the 30 November reproduction inputs: `probe.h`, `probe.c`, `bridge.swift`, `walk.swift`, `walk.go`, `measure.py`, `peak.py`, and `build.sh`. Copy them into a fresh `/private/tmp/custos-discovery.*` directory, run `build.sh`, then `python3 measure.py` and `python3 peak.py`. They do not scan the home folder and do not delete files.

## Appendix B. Build identity on 1 December 2026

- Product version `0.1.0`.
- Rule version `custos.rules.v1`.
- Bundle identifier `local.custos.macos` (provisional).
- Ad-hoc code signature. CDHash recorded locally after `codesign --sign -` and not a Developer ID.
- Mutation flag `CustosContract.mutationEnabled` is false.
