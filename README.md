# giants-rs

Experimental independent Rust + Bevy reconstruction of Giants: Citizen Kabuto.
The goal is the complete game. The current menu-first Windows preview is incomplete.

The owner estimates approximately **99% of the current project content is AI-generated**.
This is an estimate, not a measured authorship statistic or a completion percentage.
There has been no comprehensive human review. Automated tests do not establish
gameplay fidelity, security, authorship or clearance of third-party rights.

Unofficial project, unaffiliated with the original developers or rights holders.
Supply your own legally obtained PC game installation. No original game assets,
binaries or extracted game data are bundled. The historical screenshot gallery
described below is published under the owner's explicit authorization.

[Quick start](docs/QUICK_START.md) · [Build](docs/BUILD.md) · [Release policy](docs/RELEASES.md)

Current Windows download: [preview-2026.12.04.1](https://github.com/YYoudi/giants-rs/releases/tag/preview-2026.12.04.1).
Open **Preview tools -> Browse all missions -> Mecc Story 4 -> Gordon & Bennett's Dilemma**
to test the guard barracks. Normal player contact and pistol hits drive source
health poses, sounds, explosion, removal and cleanup. Returning to the menu and
entering again restores a fresh owner. The pub, admitted palms/stumps and selected
Starving, The Wife and RoadHome paths are also rechecked on this executable.

WASD/mouse move and aim, left mouse fires, hold right mouse for jet thrust,
Space adds nitro, R changes view and Escape returns to the menu or skips a film.
Validation uses rendered supplied ordinary commands. Sustained Windows controls,
complete combat/campaigns and native fidelity remain open. See
[preview notes](docs/PREVIEW_NOTES.md) for precise coverage and prerequisites.

Engine contributors can use the reviewed [original symbol navigation](docs/SYMBOL_NAVIGATION.md)
to find related Rust code from prototype PS2 names. Confirmed, probable and unknown
attributions are labeled separately.

The [main integration process](docs/INTEGRATION.md) connects the cinematic and
character work to the shared application and validated Windows previews. CPU
services, diagnostic captures and ordinary gameplay availability are tracked
separately; a source merge alone does not make a feature playable.

Development now follows a [gameplay-first objective](docs/GOAL_GAMEPLAY_FIRST.md):
ordinary menu/input, movement, camera and basic actions first; mission interactions
and campaign coverage next; specialized fidelity cases afterward. Each delivery
must identify what can actually be tested, its controls and the exact build.
Necessary CPU dependencies keep their evidence scope until the interaction is
connected and verified. The goal remains the complete game.

The [roadmap dashboard](https://yyoudi.github.io/giants-rs/) is generated from this
repository's `PROGRESS.json` and updates through GitHub Pages on main-branch pushes.
It separates the [published Windows build snapshot](https://yyoudi.github.io/giants-rs/#current-preview)
from searchable source-status tables and the owner-authorized historical comparison
gallery. Captures with matching source, tag and executable receipts are labeled as
current-download captures; older diagnostics remain explicitly archived. Neither
label certifies native fidelity; game artwork remains outside the project MIT license.
[Automatic Windows build checks](https://github.com/YYoudi/giants-rs/actions) are
active. See [automation and activation](docs/AUTOMATION.md)
and the [publication review status](docs/PUBLICATION_REVIEW.md).

Native-function research now systematically checks names from the **prototype PS2**
before analysis or implementation. The [reconstruction method](docs/RECONSTRUCTION_METHOD.md)
separates literal ELF symbols, uncertain demangling, proposed PC correspondences
and independently reviewed attributions. Private metadata stays outside the
repository. Recovered names do not measure implementation or gameplay fidelity.

Project source is under the [MIT license](LICENSE), within the scope described in
[NOTICE.md](NOTICE.md). Public source publication follows the owner's approval and
an AI-assisted technical review; it is not legal clearance or comprehensive human
review. Download the experimental [Windows preview](https://github.com/YYoudi/giants-rs/releases)
and follow the [quick start](docs/QUICK_START.md). The ZIP includes the executable,
launcher and notices. Place `giants-rs.exe` beside the original `Giants.exe` and
double-click it to open the menu; no command line is required. From another folder,
it offers an installation picker. The default Preview All profile
unlocks mission selection. Your own game installation is required. Linux and macOS
downloads are planned for later. See the [distribution review](docs/DISTRIBUTION_REVIEW.md).

## Whole-game roadmap

![Whole-game feature-family status](docs/roadmap.svg)

Generated from `PROGRESS.json` by `python -m tools.update_roadmap`.
CPU acquisition, runtime integration and fidelity are separate. Partial does not
mean a complete playable feature. No global completion percentage is claimed.

<!-- progress:start -->

### Campaigns and progression

- [ ] **Complete Mecc campaign** — partial; Runtime integration. Preview .12.04.1 rechecks Starving twenty-meat return, The Wife rescue and carried RoadHome return through natural source films and following ordinary Mecc entry on the common guard-barracks executable. High Village completion, remaining missions and complete native campaign fidelity remain unverified.
- [ ] **Complete Delphi campaign** — todo; Runtime integration. All missions and character-specific objectives and encounters.
- [ ] **Complete Kabuto campaign** — todo; Runtime integration. All missions, growth stages, encounters and ending.
- [ ] **Mission objectives and scripts** — partial; Runtime integration. Preview .14.2 checks admitted source collection/stationary proximity producers, Starving twenty-meat quota, The Wife rescue and the RoadHome carried-wife return, with real counters/notices and source-film/next-ticket continuation. Moving, death, equipment and other predicates still need their actual owners; no general mission VM or complete campaign claim.
- [ ] **Chapter and mission continuity** — partial; Runtime integration. Preview .21.1 rechecks the actual carried RoadHome return, natural completion film and next ordinary Mecc. Native equipment, generic footprints, named construction, persistent world and full saves remain incomplete.
- [ ] **Complete cinematic playback** — partial; Runtime integration. Preview .12.2 validates the six The Wife completion directors through their natural source end, with drained real muted voices, canonical Session effects, source support poses/contact children and actual declared collision inputs. Reached source requests are acknowledged by director/offset; future declarations do not extend the animation. Native clock/RNG interleaving, raster platform footprints, animation blending and complete visual/audio fidelity remain unverified. See BACKLOG.md and MISSION_PROGRESSION.md. Preview .14.1 connects RoadHome completion, including the reached canonical detached splash and its source-duration fade boundary.
- [ ] **Ending and credits flow** — todo; Runtime integration. Final sequence, credits presentation and return to menus.

### Meccs

- [ ] **Mecc movement and jetpack** — partial; Runtime integration. Preview .11.4 exposes normal WASD/mouse, right-mouse thrust, Space nitro and R view through the shared partial controller. Pending fire/nitro cancel on focus/menu loss. Three supplied-command GPU entry/flight/release/return cycles and actual terrain landing/dust/audio pass. Real OS-held flight on this exact executable, slide, carried/special profiles, native primary/damage and complete world scheduling remain unverified or missing. See BACKLOG.md.
- [ ] **Mecc squad and orders** — todo; Runtime integration. Following, moving to a location, attacking, jet use, incapacitation, recovery and repair.
- [ ] **Complete Mecc weapon arsenal** — partial; Runtime integration. Preview .11.4 connects ordinary partial-pistol hits to actual Vimp collision meshes, damage/recoil, blood, hurt/recovery and death owners. Supplied-command GPU hunt and real muted injury/death sinks pass. The complete arsenal, canonical burst/weapon primary, other damage families and OS gameplay remain unverified or unavailable.
- [ ] **Mecc inventory and ammunition** — partial; Runtime integration. Carry limits, weapon selection, ammunition, reload/cadence, pickups, drops and resupply.
- [ ] **Mecc packs and upgrades** — partial; Runtime integration. Jetpack upgrade, repair, shield and bush camouflage, with their energy costs and restrictions.
- [ ] **Mecc items and deployables** — todo; Runtime integration. Mines, grenades, health syringes, flares, deployable turrets and pop-up bombs.
- [ ] **Gyrocopter** — todo; Runtime integration. Access, piloting, passengers, machine gun, bombs, landing, repair, resupply and destruction.
- [ ] **Mecc carrying and interaction rules** — partial; Runtime integration. Carry/rescue Smarties, collect meat and use shops, platforms, vehicles and mission objects.

### Sea Reapers / Delphi

- [ ] **Delphi movement and water** — partial; Runtime integration. Source candidate 9f4aa31 keeps the same owned Delphi through the common menu, ground/jump controls, sword swimming, water jump, normal camera/body, held reset, splash and swimming boost. Preview tools -> Browse all missions -> Delphi first world -> Yan, the Samurai Smartie; Escape skips the opening. Physical WASD maps to ZQSD on AZERTY; Alt jumps, mouse looks and configurable right-mouse Turbo boosts while wet. The physical tail now processes typed copy/held actors in actual list order before post/secondary, replacing its final blanket hide. Its inactive consumer is connected; a separate two-owner CPU control uses supplied history/display for active sampling, late refusal and cleanup. The target-movement animation selector now has CPU controls for clip retention and completed-strike bookkeeping, using external definitions; it does not execute a strike body. Immutable terrestrial movement constants now read from checked external debug-reference read-only data; a fresh complete native/Rust movement comparison agrees on 512 cases / 623,104 words without supplied immutable constants. Other constant layouts remain unacquired. An explicit source component now binds typed target/sequence ownership to active physical/copy/post/reserve/item/secondary phases, with three native/source owner frames (2,781 selected words) and 80 isolated recovery cases (97,800 words). The acquired pre-world display producer now borrows the actual owned alternate specification and retains preceding animation channels. Four independent PC/source steps agree on 172 selected values; the new installed display control and three movement controls pass. These controls now consume the actual display producer, while camera lifecycle, geometry/query, notification and audio boundaries remain supplied. The common App now prepares the display state before physical/copy work from its actual preceding camera owner and mode, and passes it to the water/landing copy-history entry. Three installed App entry/water/cancellation/re-entry controls pass with current-frame and fresh-lifecycle checks. Runtime 07e935a also passes the receipt-bound full-slide route and two rendered cancellation/fresh-entry cycles with both descendants/render owners live, releasing old draw/audio owners with no missing assets. The ordinary inactive entry view is preserved; channel startup remains explicit preview policy. Actual post-world display animation/placement/rendering, target/readiness, notification and sequence transport are still required. Ordinary active terrestrial movement still refuses in the App. A receipt-bound Windows rendered route passes 54 boost frames and 32 consecutive dry frames while the request remains held, with restored held visibility and actual muted voice stop. The same executable passes water-jump/re-entry and two active-boost menu cancellation/fresh-entry cycles with no remaining mission/audio owners. Three 256-frame and one 128-frame independent owned trajectories retain native cohort/RNG/request/stop agreement. Native outcomes remain expected outputs only. Existing public captures retain older build receipts. Explicit landing selection now agrees with the PC on 160 cases / 196,000 words, including 20 prefixes stopped at the required damage body. The common App owns actual landing contexts and positional-impact consumers; six installed App entry/water/cancellation/re-entry controls pass. The retained slide context, two-channel emitter, actual muted local loop and dust/rubble world consumers are connected. The effect consumes its own sampled reference after animation, with the actual parent affine and scale. A live-owner control exposed premature generic voice retirement; transport now recognizes the actual canonical emitter. One receipt-bound executable passes natural slide/voice/particle retirement, two active-emitter cancellation/fresh-entry cycles, two additional cycles with both descendants/render owners live, and water-jump/re-entry. Old mission/draw/audio owners release with no missing assets. The earlier side capture shows a small rubble fragment and is not sustained-audio evidence. Clear dust feedback remains visually unverified. Next: clear dust and earned hard-landing feedback, actual fall-damage and App target/post-world display/authority producers, combined water scheduling and HUD, then ordinary input/render/audio/cleanup acceptance, combat and spells. The wet timer is distinct from energy. OS input, held attachment pose, materials, complete initialization/scheduling/campaign and native fidelity remain unverified. No new public download accompanies this source follow-up.
- [ ] **Sword combat and combinations** — todo; Runtime integration. Melee attacks, combinations, targeting, contact and damage.
- [ ] **Complete Sea Reaper bow arsenal** — todo; Runtime integration. Regular, Lightning, Hellfire, Screamer and Power-Up bows; charging, lock-on and multiple targets.
- [ ] **Offensive spells** — todo; Runtime integration. Cluster, Cluster Mine, Firewall, Fire Circle, Hail and Tornado, including their targeting and duration rules.
- [ ] **Time and target-control spells** — todo; Runtime integration. Slow Time, Shrink and Follow; area effects, exclusions and restoration.
- [ ] **Utility spells and spell inventory** — todo; Runtime integration. Smartie Grab/Bubble, Cloak, Teleport and Repair; spell slots, charges and replenishment.
- [ ] **Reaper Ski** — todo; Runtime integration. Mounting, water/land handling, turbo and missile pickups, vehicle health and destruction.

### Kabuto

- [ ] **Kabuto movement and growth** — todo; Runtime integration. Not playable. The ordinary App entry now owns Kabuto geometry registration and generated CPU texture on the mission random stream, prepares its external-profile camera over actual terrain and the shared declared static mesh cohort, and releases cold resources on exit/re-entry. Unknown mesh families remain explicit omissions. Camera mode and motion now share the current look-angle producer. The completed component-frame/ANM/tail chain remains a dependency: continuous App input/physical scheduling and device material routing are not connected. All four native initializer requirements remain pending; no new gameplay, full collision or fidelity claim. F7 remains a separate static initial-body inspection; current preview .21.1 is unchanged.
- [ ] **Grabbing, storing and eating creatures** — todo; Runtime integration. Grab creatures, store them on horns, eat them and restore health.
- [ ] **Kabuto attacks and adrenaline** — todo; Runtime integration. Hand and foot attacks, adrenaline levels, combinations and area damage.
- [ ] **Throwing and environmental attacks** — todo; Runtime integration. Throw creatures and boulders; collisions, fragments, damage and replenishing rock columns.
- [ ] **Kabuto offspring** — todo; Runtime integration. Lay eggs, hatch and grow offspring; command them to defend, attack, eat or fetch creatures.
- [ ] **Kabuto weak spot and gemstone attack** — todo; Runtime integration. Weak-spot exposure, lethal hits and the controllable gemstone beam.

### Bases, Smarties and resources

- [ ] **Base-building interface** — todo; Runtime integration. Access platforms, overhead camera, placement, build choices, prerequisites, upgrades and indicators.
- [ ] **Smarties and worker behaviour** — partial; Runtime integration. Capture/rescue, faction ownership, transport, work orders, hunger, rest, departure and hostile variants.
- [ ] **Resource economy** — partial; Runtime integration. Vimp meat and souls, expiry, carrying limits, deposits, consumption and worker upkeep.
- [ ] **Mecc base development** — todo; Runtime integration. Pit/pub, build platform, workshop/generator, wood/stone walls and command centre.
- [ ] **Mecc shops and advanced projects** — todo; Runtime integration. Gift-shop tiers, party house, research/access requirements, healing and equipment supply.
- [ ] **Sea Reaper base development** — todo; Runtime integration. Persuader, build platform, spell school/shield generator, spell shops, force fields, command centre and party house.
- [ ] **Base defence, repair and destruction** — todo; Runtime integration. Bulldog and Hellfire turrets, SAM and Screamer SAM; targeting, player control, shields, building damage, repairs and loss of services.
- [ ] **Remote structures and faction projects** — todo; Runtime integration. Tower and cloaked tower, mini-shop and mini-spell shop, mine shaft and portal, gyrocopter pad and pier; access, travel and services.
- [ ] **Sea Monster attack** — todo; Runtime integration. Summoning cinematic, countdown, targeted fireball and resulting damage.

### Actors and shared combat

- [ ] **Complete mission actor population** — partial; Runtime integration. Spawn, activation, update order, attachments, lifecycle and removal for the required actors.
- [ ] **Enemy and boss behaviour** — partial; Runtime integration. Preview .12.04.1 includes PR #37 Ripper movement/attacks, bounded reciprocal damage and acquired death/cleanup. Main PR #38 (1ea84a4) rebuilds the identical combined-source8481363 executable, which separately renders four real melee hits, Mecc health0 and its completed bounded death callback/pose; this does not update the download. Failure/restart, excess-damage fragments, hot death relationships, Ripper death FX, health-item presentation and Windows-aimed encounters remain incomplete. See OWNED_NPCS.md and BACKLOG.md for exact receipts and separate cleanup/re-entry results.
- [ ] **Wildlife and non-player inhabitants** — partial; Runtime integration. Preview .12.1 retains ordinary Vimp contacts/hurt/death/blood/ghosts/meat and connects twenty-meat Starving collection/return. Authored herd admission replaces the Story2 guard; Story2 and Story5 actual GPU populations are checked. General economy, other AI, non-Mecc gameplay and full native-world/FX fidelity remain open.
- [ ] **Complete projectile and damage rules** — partial; Runtime integration. Complete native damage, hit reactions, death, targeting and weapon interactions remain open. Download .11.1 has the ordinary partial Mecc pistol, source projectile presentation and acquired landing feedback. Short OS fire presses work; this does not establish native impact/damage behavior. Ordered burst and immediate-child services cannot run live until their canonical construction/command/contact/audio consumers exist.
- [ ] **Injury, death and respawning** — partial; Runtime integration. Reactions, incapacitation, corpses/drops, recovery, player death and mode-specific respawn rules.

### Interface, worlds and audio

- [ ] **Complete game menus and profiles** — partial; Runtime integration. Start, mission selection, loading, pause, inventory/shop screens, errors and returns to menus. Desktop entry detects adjacent game data, with a folder picker fallback, a Preview tools overlay and default independent unlocked mission catalog.
- [ ] **Controls and settings** — partial; Runtime integration. Keyboard/mouse bindings, sensitivity, display and audio settings, persistence and focus handling.
- [ ] **All gameplay camera modes** — partial; Runtime integration. Complete source-driven player/cinematic cameras and projection across characters remain the scope. Download .11.1 retains the ordinary Mecc R view toggle and offers F7 initial Delphi/Kabuto body inspection from the normal mission browser. Kabuto reads actual owned look/size with a compatible external profile; free navigation/R reset retain inspection projection. Two OS entries per character pass. Native projection reset, same-identity player entry, startup gates and other playable controllers remain unfinished.
- [ ] **Character HUDs, maps and objectives** — partial; Runtime integration. Health, fuel, magic, adrenaline, weapons, items, resources, targeting, map, notifications and score.
- [ ] **Complete world and actor rendering** — partial; Runtime integration. Owned mission inspection now uploads camera-selected body models from the Session shared pose bank. Native controls match 1,280 selections and 256 complete model snapshots; six recorded Bevy endpoints cover automatic, forced and absent models. Full world visibility, part/material admission, subjective drawing, lighting, scenery and fidelity remain incomplete. See docs/OWNED_MODEL_DRAW.md.
- [ ] **Scenery collisions and destruction** — partial; Runtime integration. Preview .12.04.1 adds declared guard-barracks player/projectile geometry, normal pistol health stages, source effects/audio and retirement, with complete expiry and two live-effect cleanup/re-entry cycles. Earlier pub, palm/stump and miniature/Ripper barracks pass on the same receipt. Other families, later spawning/AI, NPC projectile impacts, generic footprints, restricted callbacks, objective credit and full native fidelity remain open.
- [ ] **Water and environmental presentation** — partial; Runtime integration. Waves, reflections, sky, fog, vegetation and environment interactions.
- [ ] **Animations and active effects** — partial; Runtime integration. Preview .11.4 retains normal Mecc jet/projectile/landing feedback and adds actual Vimp hurt, blood, death FX, animated ghost and meat to the common renderer. Exact-build supplied-command GPU passages pass with real muted sinks. Death FX retain explicit host-frame/terrain/splat preview policies. Other AI, full native material/timing fidelity and cinematic world producers remain open.
- [ ] **Music, voices and gameplay audio** — partial; Runtime integration. Music, dialogue/subtitles, footsteps, weapons, spells, ambience, spatial mixing and stopping/releasing sounds.
- [ ] **Saving and restoring a game** — todo; Runtime integration. Restore progression and the required mission/player state reliably, including restart and profile selection.

### Multiplayer

- [ ] **Networked game simulation** — todo; Runtime integration. Hosting/joining, state replication, ownership, latency, disconnects and game transitions.
- [ ] **Lobby, teams and communication** — todo; Runtime integration. Map/race/team choice, match options, readiness, chat, scores and server controls.
- [ ] **Deathmatch and faction matchups** — todo; Runtime integration. Mecc/Reaper/Kabuto combinations, with or without full bases, scoring, friendly fire and respawning.
- [ ] **Capture the Smartie** — todo; Runtime integration. Capture, carrying, stealing, returning, scoring and victory, including the base-building variant.
- [ ] **Multiplayer base-building rules** — todo; Runtime integration. Resource competition, faction construction, victory options and timed protection/detente rules.

### Whole-game validation

- [ ] **Complete content coverage** — partial; Runtime integration. Audit every required mission, actor, weapon, spell, building, vehicle and presentation variant.
- [ ] **Text and language coverage** — todo; Runtime integration. Menus, objectives, subtitles, fonts and available dialogue/audio variants.
- [ ] **Playable Windows build stability** — partial; Runtime integration. The exact common .11.1 executable passes combined GPU/runtime/cinematic cleanup and actual OS menu/re-entry/exit: six manual mission tickets release with zero entities. 960 portable Rust controls, 60 installed controls, 44 Python checks, formatting and strict Clippy pass; 159 optional controls remain ignored in the portable run. Receipt-bound package notices/checksums and independent downloads are reviewed separately. These bounded controls do not establish whole-game stability, security or fidelity.
- [ ] **Complete gameplay and presentation fidelity** — partial; Fidelity. Compare complete scenes and mission outcomes, timing and behaviour across all three characters and game modes.

### Technical foundations

- [x] **Reproducible Windows MinGW build** — done; Build. 
- [x] **Test-build menus and mission selection** — done; Runtime. 
- [x] **Controlled normal Mecc cycle, orientation and complete payload** — done; CPU only. 
- [ ] **Controlled Kabuto construction, growth and physical subphases** — partial; CPU phases + body inspection; gameplay pending. Acquired cold owner, shared profile-camera kernel, current body references and size/look providers are retained. Download .11.1 exposes normal F7 static inspection and R reset, verified across two actual OS mission entries. Four native startup requirements remain pending; live primary/input and growth/gameplay are not admitted. CPU construction is an intermediate dependency. See OWNED_KABUTO.md and BACKLOG.md for preserved evidence and actual missing contracts.
- [x] **Controlled herd and Vimp kernels** — done; CPU only. 
- [x] **Controlled actor callback policy and acquired owned adapters** — done; CPU only. 
- [x] **Approved reference and Bevy comparison gallery** — done; Historical public gallery. Owner-authorized original / Bevy comparisons are available in the dashboard; historical captures do not certify the current build or full-game fidelity.
- [x] **Controlled offline normal Mecc header and primary contract** — done; CPU only. 

### Research and validation

- [ ] **Reviewed prototype PS2 function attribution** — partial; Research method; separate from runtime and fidelity. Mandatory name lookup with pinned PC/prototype identities, literal symbols, uncertain demangling, retained aliases and independent evidence. Initial read-only audit verifies 4,769 function symbols; six reviewed services include three confirmed identities, two probable candidates and one unassigned. Seven current primary/subjective lookups remain explicitly unassigned, with retained PC aliases and owned Rust relationships. Broader mapping and type recovery remain incomplete. Method: docs/RECONSTRUCTION_METHOD.md.
<!-- progress:end -->
