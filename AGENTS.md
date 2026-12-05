# Working on giants-rs

The owner authorized public source publication on 3 November 2026 after a technical
review, and the reviewed repository is now public.
This repository is the primary runtime authority after that cutover. Source
publication does not clear binary distribution or establish third-party rights.
The previous private repository is a research archive, not a competing runtime branch.

Owner priority, 10 November 2026: deliver the most obvious and important playable
experiences before niche reconstruction. Read docs/GOAL_GAMEPLAY_FIRST.md first
when selecting or resuming work. Prioritize the ordinary menu, real controls,
movement/camera/basic actions and visible feedback, then mission/NPC/progression
and campaign coverage, then finer fidelity and rare variants. A dependency takes
the priority of the player experience it blocks. CPU controls are intermediate
evidence, not a delivered feature. Lead handoffs with what the owner can actually
launch/test, the exact build and controls, or the first remaining runtime blocker.
The complete game remains the goal; never fake missing services to claim playability.

Owner consolidation direction, 11 November 2026: the main lane works alone to
harmonize all available Mecc, Delphi, NPC, Kabuto and Flick work in one main/build
milestone. Follow the consolidation inventory and acceptance in BACKLOG.md;
do not close that objective after another isolated Mecc preview or CPU-only merge.
That consolidation shipped in preview .11.1; the reliable ordinary Mecc/living
interaction was extended through .11.4. Retain the full game scope and follow
the current delivery at the top of BACKLOG.md. Do not close an active gameplay
objective on dependency tests alone.

Current owner objective, 5 December 2026: make ordinary Mecc weapon shops,
purchases, useful additional weapons, inventory slots/ammunition HUD and the
source crosshair work before extending the next mission. The targeted/in-range
reticle must follow actual acquired eligibility, range and occlusion, not a
constant red color. Use the player's supplied resources. See
[SHOPS_AND_ARSENAL.md](docs/SHOPS_AND_ARSENAL.md) for the modular integration
method and the active BACKLOG.md acceptance. Keep shop catalog/eligibility,
purchase, inventory/equipment, firing/projectiles/damage and UI owners separate
and reusable for Delphi. Examine throwable/backpack extensions without delaying
the complete ordinary weapon-shop path. Preserve the delivered mission/building
services and exact preview receipts; CPU-only services do not finish this goal.

Starving's twenty-meat return shipped in .12.1. Preview .12.2 extends The Wife
through its real rescue condition, natural completion cinematic and the following
ordinary mission with its declared wife picked up. This is a bounded mission
milestone, not the complete campaign or native fidelity. Follow
docs/MISSION_PROGRESSION.md for the central mission method and BACKLOG.md for
acceptance. Future missions must use their authored records and independently
verified producers; never infer completion from a name, a capture or a test flag.

Work alone. Do not move other discussions' worktrees. Use codex/ branches for new
work unless the owner requests main. Read PROGRESS.json, BACKLOG.md and docs/RELEASES.md.
Keep README in English. Preserve the owner's approximate 99% AI-generated estimate
and the absence of comprehensive human review; never call it a completion metric.

The main integration lane connects the Flick, Mecc, Delphi, Kabuto and NPC contributions
to the common menu-to-game runtime, validates combined regressions and publishes
coherent main/Windows-preview/dashboard milestones. Follow
docs/INTEGRATION.md; BACKLOG.md remains the detailed
task authority. Preserve each lane's worktree and evidence boundaries. A merged
CPU service or scripted capture does not establish ordinary gameplay availability.

Before native-function analysis or implementation, including resumed work, follow
docs/RECONSTRUCTION_METHOD.md: search prototype PS2 names, pin both binary
identities and preserve raw symbols, demangling uncertainty, PC aliases, Rust
relationships and independent evidence. Scores/generated names never confirm an
attribution. Keep corpus inputs and detailed records private; publish only reviewed
minimal summaries. Use only the neutral designation "prototype PS2" and never
disclose personal provenance. Context handoffs must retain this lookup step.

Prefer background work. The owner subsequently authorized manual tests in this
chat, including necessary test windows and interactions, and reaffirmed full-screen
computer use for this objective on 11 November 2026; avoid unrelated focus
changes and sound. Original installations and research corpora
are read-only. No original data, screenshots, dumps, decompilations, native byte
signatures, secrets, personal paths or executables in Git. Private research stays
in the private archive. Evidence does not establish redistribution rights.
On 4 November 2026 the owner explicitly authorized restoring all historical
original / Bevy screenshot comparisons to the public dashboard. This exception
covers the display copies pinned in docs/gallery/manifest.json, not private
reports, research inputs or executable distribution.

Use Rust + Bevy and MinGW, with configurable paths and a user-supplied game folder.
Run the synthetic commands in docs/BUILD.md. Distinguish observed, inferred,
hypothetical, unknown and implemented-unverified behavior. CPU proof is not runtime
integration or visual fidelity. BACKLOG.md is the single detailed backlog.

At each significant milestone integrate coherent validated features into the one
menu-first main build, update remaining prerequisites, roadmap and draft release
manifest/notices/checksums. On 4 November 2026 the owner authorized downloadable
Windows previews and removed the mandatory human release-review gate. Complete
technical notice collection and receipt-bound package validation, then publish;
do not require another human approval for each preview. This does not establish
third-party rights. Linux and macOS downloads are future work.
