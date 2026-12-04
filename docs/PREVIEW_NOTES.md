# Windows preview — guard barracks

Preview tag: `preview-2026.12.04.1`.
Runtime source: `012bd7ebeead04050822d0e0debe7f696543aff0`.
Executable SHA256: `f3d8d41da08a4b8ea4fcf1d0b511c860ace338a3824b5902f02c551f492005d4`.

Supply your own compatible PC installation. The package contains the independent
Rust + Bevy runtime, its receipt and technical notices.

## Try the guard barracks

Supply a compatible PC installation and open Preview tools → Browse all missions
→ Mecc Story 4 → Gordon & Bennett's Dilemma. Approach the declared guard barracks
and shoot with the normal pistol. Its current health pose feeds the visible body
and collision geometry. Normal damage drives the source health poses, hit sounds,
terminal explosion, removal and effect cleanup. Leaving and entering the mission
again creates a fresh declaration owner. Gameplay uses the normal application
and controls.

WASD and mouse move and aim. Left mouse fires, right mouse holds jet thrust,
Space adds nitro, R changes view and Escape returns to the menu or skips a film.

## Current validation

The receipt-bound settled control observes actual player floor support, 84 pistol
hits and all five source health fractions. The building's 46 draw parts retire
and all 60 emitted effects expire. Audio uses real muted sinks. The two-entry
live-effect cancellation control also passes, with fresh tickets and zero
remaining entities/draw owners after each cancellation. The same executable passes pub contact/unchanged-hit cycles, palm/stump damage
and cleanup, the miniature and Ripper barracks, Starving, The Wife and the carried
RoadHome return. Offscreen menu cycles and selected cinematic transport are
checked in their separately stated scopes.

Combined source checks pass 1,124 portable Rust tests with 298 ignored controls,
strict Clippy and 45 Python tests. The dependency review accounts for 338 packages,
11 toolchain notice entries and 29 imported DLLs.

## Remaining work

Validation supplies ordinary gameplay commands with rendering and audio sinks.
Sustained Windows keyboard/mouse acceptance remains open. Complete encounters,
the player's lethal continuation, NPC projectile impact/retirement consumers,
later barracks spawning/AI, restricted building
callbacks, objective credit, generic platform footprints, other building/tree
families and complete native visual/audio fidelity remain open. The initial
state98 branch and damage service have bounded acquired contracts. A health pose
does not certify full native primary/secondary/world scheduling.

Prototype PS2 names remain navigation aids with unknown attribution for these
PC functions. No new confirmed attribution is claimed. Private research inputs
and original game data stay outside the package.

The owner's approximate 99% AI-generated estimate is retained. Comprehensive
human review has not taken place. This estimate is separate from feature progress.
