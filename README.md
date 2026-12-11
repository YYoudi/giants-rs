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

Current Windows download: [preview-2026.12.11.1](https://github.com/YYoudi/giants-rs/releases/tag/preview-2026.12.11.1).
This is the first download combining the Mecc, Kabuto, Delphi and Ripper lanes.
Open **Preview tools -> Browse all missions -> Mecc Story 2 -> High Village**.
Walk into the shop, buy the Machine Gun or RPG through its overlay, switch with Q
and Tab and fire: the crosshair uses the game's own art in three states and a
bought RPG destroys a marked barracks. The whole route on foot and the relocated
shop, lock and destruction runs pass on this executable with supplied commands.
F1, F2 and F3 are development teleport shortcuts, not original controls. Shop
refusals, repeated purchases, ammunition limits and the remaining arsenal are
still incomplete; sustained Windows keyboard input has not been accepted.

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

- [ ] **Complete Mecc campaign** — partial; Runtime integration. High Village joins the playable Starving / The Wife / The Road Home chain in preview .12.05.1: five actual marked barracks deaths, source notice and ordinary Grandpa Borjoyzee entry. Remaining missions and complete native campaign fidelity remain unverified; the published download identity is tracked separately.
- [ ] **Complete Delphi campaign** — todo; Runtime integration. All missions and character-specific objectives and encounters.
- [ ] **Complete Kabuto campaign** — todo; Runtime integration. All missions, growth stages, encounters and ending.
- [ ] **Mission objectives and scripts** — partial; Runtime integration. Shared source declarations, live producers, one-shot counters/notices and completion transport cover collection/quota, stationary proximity and marked barracks deaths. High Village reaches five unique credits and the actual next record on the rendered preview executable. Canonical NPC-death and eventless-proximity owners have separate source/CPU evidence; moving, child, equipment and other producer families remain open. No general mission VM or complete campaign claim.
- [ ] **Chapter and mission continuity** — partial; Runtime integration. The same-world no-film continuation binds the actual outgoing Mecc pose to the exact next request; fresh no-marker entry requires an explicit authored world pose. Rendered High Village enters Grandpa Borjoyzee. New scenes still construct fresh owners: native health/inventory, persistent world, post-film no-marker starts, checkpoints and full save-game behavior remain incomplete.
- [ ] **Complete cinematic playback** — partial; Runtime integration. Preview .12.2 validates the six The Wife completion directors through their natural source end, with drained real muted voices, canonical Session effects, source support poses/contact children and actual declared collision inputs. Reached source requests are acknowledged by director/offset; future declarations do not extend the animation. Native clock/RNG interleaving, raster platform footprints, animation blending and complete visual/audio fidelity remain unverified. See BACKLOG.md and MISSION_PROGRESSION.md. Preview .14.1 connects RoadHome completion, including the reached canonical detached splash and its source-duration fade boundary.
- [ ] **Ending and credits flow** — todo; Runtime integration. Final sequence, credits presentation and return to menus.

### Meccs

- [ ] **Mecc movement and jetpack** — partial; Runtime integration. Preview .11.4 exposes normal WASD/mouse, right-mouse thrust, Space nitro and R view through the shared partial controller. Pending fire/nitro cancel on focus/menu loss. Three supplied-command GPU entry/flight/release/return cycles and actual terrain landing/dust/audio pass. Real OS-held flight on this exact executable, slide, carried/special profiles, native primary/damage and complete world scheduling remain unverified or missing. See BACKLOG.md.
- [ ] **Mecc squad and orders** — todo; Runtime integration. Following, moving to a location, attacking, jet use, incapacitation, recovery and repair.
- [ ] **Complete Mecc weapon arsenal** — partial; Runtime integration. Preview .11.4 connects ordinary partial-pistol Vimp contacts and damage/death owners. Later local Windows controls purchase and fire the Machine Gun (800 to 795 ammo) and RPG. A combined RPG shop-to-barracks route destroys an actual marked High Village barracks in ten direct shots, leaving 15 ammunition and objective1/5, with source model/muzzle/impact/destruction effects. This development checkpoint leaves the public download unchanged. Configured Q/Tab source selection now uses canonical slots and source feedback; Windows keyboard acceptance is deferred. RPG radial/deflection/trail/splash, combined selection/equipment acceptance, remaining arsenal, machinegun nozzle/audio, canonical projectile scheduling and eligible red targeting remain open.
- [ ] **Mecc inventory and ammunition** — partial; Runtime integration. Local Windows development controls reach the actual High Village mini-shop with ordinary movement, buy the Machine Gun or RPG through pointer UI and display the same Session inventory used by actual partial shots. Source-art slots, selected ammunition and neutral reticle are rendered. Entry refill/placement, repeated/refused purchases, cancellation/re-entry, native wield, weapon selection and eligible red targeting remain open; the published preview is unchanged. Carry limits, pickups, drops and full resupply fidelity remain incomplete.
- [ ] **Mecc packs and upgrades** — partial; Runtime integration. Jetpack upgrade, repair, shield and bush camouflage, with their energy costs and restrictions.
- [ ] **Mecc items and deployables** — todo; Runtime integration. Mines, grenades, health syringes, flares, deployable turrets and pop-up bombs.
- [ ] **Gyrocopter** — todo; Runtime integration. Access, piloting, passengers, machine gun, bombs, landing, repair, resupply and destruction.
- [ ] **Mecc carrying and interaction rules** — partial; Runtime integration. Carry/rescue Smarties, collect meat and use shops, platforms, vehicles and mission objects.

### Sea Reapers / Delphi

- [ ] **Delphi movement and water** — partial; Runtime integration. The partial common controller supports menu entry, ground movement/jump, swimming, water jump/splash, held reset and swimming boost. Preview tools -> Browse all missions -> Delphi first world -> Yan, the Samurai Smartie; Escape skips the partial opening. Physical WASD maps to ZQSD on AZERTY; Alt jumps, mouse looks and configured right-mouse Turbo boosts while wet. Rendered source 1e6372e0 (GNU executable 70da5b8bd087f55fadd2ee164c38e35f70ff1c98e075e35072600b761631fe9c) passes the slide and two live-descendant cancellation/re-entry controls under supplied commands, retaining one actual clock source through frontend gate transitions and clean menu returns. Earlier be347370 and other receipts remain separately identified in OWNED_DELPHI.md. Inspected endpoints remain partial water/back and menu views, not clear dust/target pixels or complete Windows-input acceptance. Separate Windows menu/opening-skip events were observed on this new build, but physical Escape interrupted the movement attempt. Unexpected earlier jump input is unattributed; sustained controls remain unverified. Other graphical controls retain their separate receipts in OWNED_DELPHI.md. Source targeting now reads actual common-list eligibility, Ripper primary scalar, retained bounds and direct proxy flags/manual matrices, with bounded original-PC comparisons and failure/no-replay controls. The shared world context supplies distinct offline authority/notification guards while preserving Kabuto's API. New source composition joins swimming/turbo and targeted movement in one owner frame with one post callback before reserve/items. Its installed dry/wet/boost/dry/targeted and splash-failure control uses supplied terrain, inventory/perception and request sinks; it is not the ordinary targeted App controller. Ordinary App motion now reads actual selected identity and preceding successful normal-camera publication, with separate physical/camera clocks and current/viewport owners. Entry/water/re-entry controls check buffer correspondence, stale refusal and clean entry. The source camera-point provider also reads the external distance and combines the actual camera position/published axis; bounded original dispatcher/fallback controls match 384 samples. A separate process-owned item-access reader now moves once from actual launch and retains its word/uncertainty across menu retirement; 576 original command/eligibility cases cover its bounded producer. Missing or unknown ownership refuses before physical advance. The authored camera now has dialog-stack operators and a selected-owner Session reader; its legacy mode means dialog level, with required clock/context consumers. The actual App now shares one canonical override/owner/status state, retaining raw status and failed prefixes through temporary normal-camera borrows. Its explicit partial lifecycle executes the acquired clear operator and reads actual force/reference fields; forced/reference view consumers and native startup remain unbound. The 96-program original writer/selection-prefix comparison records required reference calls and stops before lens. The App now borrows the actual frontend dialog owner at the pre-heading phase, before rotation, sharing water/turbo/landing services and writing the canonical override with the real viewport aspect. Its no-button clear route is connected; missing, failed or retired UI refuses with retained physical failure and no replay. Held authored-view input/renderer and target producers remained unbound at that step. The forced renderer is now connected: once the callback selects an authored matrix, the acquired forced branch of the camera dispatcher publishes it with its lens through the acquired view conversion into the common view/projection upload resources, leaving the ordinary pose history untouched until the input is released; holding that input no longer refuses and quarantines motion. A 256-program original-PC dispatcher control covers the reached routes and the admitted publication. The forced owner/vector route, target production under a forced view, native startup, device publication and rendering remain unbound. Its context consumer now owns actual launch-persistent character history and receives ASCII/Backspace Bevy messages. The 96-program / 1,536-operation original leaf comparison has no substituted consumer. Context reset preserves held controls and the pending word, and fully overwrites unknown character translation. The common launch-owned clock now runs through menus and gameplay with real Windows counter reads, and identified receipts feed world signals plus ordinary Mecc/Delphi timing. Actual frontend-camera visibility pushes/pops one process-owned gate; pop resets this same clock and persistent character history. Absent/ambiguous UI or failed consumers cannot supply a valid empty gate. Original nested UI/cinematic owners, pre-heading camera binding and target/dash consumers remain required before targeted admission. This supplies input data, not a target result or dash admission. Next: forced owner/vector route and local-target providers, proxy drawing, linked physical and override/sequence/post-world consumers, broader target-family owners and NPC scheduling. Damage/owner sound, hard landings, HUD, clear dust, held/material fidelity, full initialization, Windows input, combat, spells and the full campaign remain unfinished or unverified. Wet time is distinct from energy. The current rendered receipt includes main 3de136fe; Current clock/UI follow-up passes 1,202 portable Rust tests, three installed Delphi App controls, owned Delphi composition and separate Mecc/NPC/building regressions; earlier specialized counts retain their original receipts. The gallery pins its partial source-render endpoint. Older receipts retain their separate scopes. The forced-view follow-up passes 1,204 portable Rust tests, the original dispatcher control, the installed forced-view control and the same three installed Delphi App controls with the held authored-view input. BACKLOG.md and OWNED_DELPHI.md retain detailed evidence. No new public download accompanies these follow-ups. Screen-side input: side actions resolve left/right and the horizontal device counter enters the heading channel negated (portable control at five headings, failing on the previous mapping); real-input acceptance on an identified build is still open.
- [ ] **Sword combat and combinations** — todo; Runtime integration. Melee attacks, combinations, targeting, contact and damage.
- [ ] **Complete Sea Reaper bow arsenal** — todo; Runtime integration. Regular, Lightning, Hellfire, Screamer and Power-Up bows; charging, lock-on and multiple targets.
- [ ] **Offensive spells** — todo; Runtime integration. Cluster, Cluster Mine, Firewall, Fire Circle, Hail and Tornado, including their targeting and duration rules.
- [ ] **Time and target-control spells** — todo; Runtime integration. Slow Time, Shrink and Follow; area effects, exclusions and restoration.
- [ ] **Utility spells and spell inventory** — todo; Runtime integration. Smartie Grab/Bubble, Cloak, Teleport and Repair; spell slots, charges and replenishment.
- [ ] **Reaper Ski** — todo; Runtime integration. Mounting, water/land handling, turbo and missile pickups, vehicle health and destruction.

### Kabuto

- [ ] **Kabuto movement and growth** — todo; Runtime integration. Growth is not playable. Combined source b21a505 connects normal menu-owned Kabuto movement, mouse camera and configured jump (default Left Alt) over installed terrain/static collision. Two exact-build rendered key/mouse-resource sessions pass standing/running jump, natural landing/recovery, release and intervening menu cleanup/re-entry. Windows events remain unverified after the automation helper failed before input. Native initialization/campaign admission, ordinary attack input, feeding, growth and fidelity remain open. No new downloadable preview.
- [ ] **Grabbing, storing and eating creatures** — todo; Runtime integration. Grab creatures, store them on horns, eat them and restore health.
- [ ] **Kabuto attacks and adrenaline** — todo; Runtime integration. Hand and foot attacks, adrenaline levels, combinations and area damage remain open. A supplied-command graphical pilot earns the first real Ripper death in the common engine on two menu entries (source b1b0bd46): actual contact, death pieces and blood submitted to the common effect renderer, real muted death sounds. Source 4ffc6622 opens the ordinary configured attack input: the installed selector without an adrenaline signal reaches only owned attack definitions, the early-held pilot attack keeps the same contact without refusal, and the supplied-input fixture holds the ordinary left mouse button without refusal, though no hit through ordinary input is observed yet. Adrenaline, combinations and area damage remain open; the remaining relation/transfer and paired-capture consumers still refuse. Source d538d257 requires the debug-reference metadata executable in the launcher and shows an unavailable preview's actual cause; the owner's first windowed launch had reached an unexplained unavailable preview with the installed executable of another layout.
- [ ] **Throwing and environmental attacks** — todo; Runtime integration. Throw creatures and boulders; collisions, fragments, damage and replenishing rock columns.
- [ ] **Kabuto offspring** — todo; Runtime integration. Lay eggs, hatch and grow offspring; command them to defend, attack, eat or fetch creatures.
- [ ] **Kabuto weak spot and gemstone attack** — todo; Runtime integration. Weak-spot exposure, lethal hits and the controllable gemstone beam.

### Bases, Smarties and resources

- [ ] **Base-building interface** — todo; Runtime integration. Access platforms, overhead camera, placement, build choices, prerequisites, upgrades and indicators.
- [ ] **Smarties and worker behaviour** — partial; Runtime integration. Capture/rescue, faction ownership, transport, work orders, hunger, rest, departure and hostile variants.
- [ ] **Resource economy** — partial; Runtime integration. Vimp meat and souls, expiry, carrying limits, deposits, consumption and worker upkeep.
- [ ] **Mecc base development** — todo; Runtime integration. Pit/pub, build platform, workshop/generator, wood/stone walls and command centre.
- [ ] **Mecc shops and advanced projects** — partial; Runtime integration. Local rendered High Village mini-shop paths reach its authored anchor, purchase a Machine Gun or RPG through pointer UI and share their inventory with HUD/firing. Complete access/refusal/re-entry, gift-shop tiers, research, healing and equipment supply remain open; the public download is unchanged.
- [ ] **Sea Reaper base development** — todo; Runtime integration. Persuader, build platform, spell school/shield generator, spell shops, force fields, command centre and party house.
- [ ] **Base defence, repair and destruction** — todo; Runtime integration. Bulldog and Hellfire turrets, SAM and Screamer SAM; targeting, player control, shields, building damage, repairs and loss of services.
- [ ] **Remote structures and faction projects** — todo; Runtime integration. Tower and cloaked tower, mini-shop and mini-spell shop, mine shaft and portal, gyrocopter pad and pier; access, travel and services.
- [ ] **Sea Monster attack** — todo; Runtime integration. Summoning cinematic, countdown, targeted fireball and resulting damage.

### Actors and shared combat

- [ ] **Complete mission actor population** — partial; Runtime integration. Spawn, activation, update order, attachments, lifecycle and removal for the required actors.
- [ ] **Enemy and boss behaviour** — partial; Runtime integration. Main connects Ripper movement, attacks, Mecc death/retry, grab/throw and the stationary guard. A separate identified local build 8201ae34 verifies an actual classic body attack against a free Mecc in The Wife: 25 damage and canonical/controller health 75, with an inspected close-contact frame; no velocity delta or lifecycle endpoint is inferred from that sample. Runtime 9b6f0201 connects ordinary death pieces, blood trails, shared world callbacks and FX retirement. Its inspected The Wife death frame and two death/core-FX-retirement/menu/reentry controls pass; blood trails are visible, while corpse overlap and shading/deformation remain incomplete. Both menu returns clear entity/audio owners. A separate The Wife control confirms actual large/classic horizontal movement, two classic pistol deaths/core retirements, enemy projectile damage/recoil and clean menu reentry on the same executable; a separate inspected frame confirms a classic projectile hit with Mecc damage/recoil followed by its death and visible pieces/blood. Commands are supplied, not Windows events. The held-player scene-parent correction is retained, but positive held-melee rendering, health items, other maps/recipients, Windows input and full native fidelity remain open. The .12.05.1 download is older and separately identified; see OWNED_NPCS.md. A 6 December lane build connects the ordinary Ripper health pickup: the dropped item's terrain fall, obstruction and expiry, its three attached glow children in the shared draw view, and collection through the Mecc controller with a drawn localized notice (observed once in The Wife: damage 20 to 10); audible cue, reviewed glow image, large-Ripper kit and other maps remain open.
- [ ] **Wildlife and non-player inhabitants** — partial; Runtime integration. Preview .12.1 retains ordinary Vimp contacts/hurt/death/blood/ghosts/meat and connects twenty-meat Starving collection/return. Authored herd admission replaces the Story2 guard; Story2 and Story5 actual GPU populations are checked. General economy, other AI, non-Mecc gameplay and full native-world/FX fidelity remain open.
- [ ] **Complete projectile and damage rules** — partial; Runtime integration. Complete native damage, hit reactions, death, targeting and weapon interactions remain open. Download .11.1 has the ordinary partial Mecc pistol, source projectile presentation and acquired landing feedback. Short OS fire presses work; this does not establish native impact/damage behavior. Ordered burst and immediate-child services cannot run live until their canonical construction/command/contact/audio consumers exist.
- [ ] **Injury, death and respawning** — partial; Runtime integration. Reactions, incapacitation, corpses/drops, recovery, player death and mode-specific respawn rules.

### Interface, worlds and audio

- [ ] **Complete game menus and profiles** — partial; Runtime integration. Start, mission selection, loading, pause, inventory/shop screens, errors and returns to menus. Desktop entry detects adjacent game data, with a folder picker fallback, a Preview tools overlay and default independent unlocked mission catalog.
- [ ] **Controls and settings** — partial; Runtime integration. Keyboard/mouse bindings, sensitivity, display and audio settings, persistence and focus handling.
- [ ] **All gameplay camera modes** — partial; Runtime integration. Complete source-driven player/cinematic cameras and projection across characters remain the scope. Download .11.1 retains the ordinary Mecc R view toggle and offers F7 initial Delphi/Kabuto body inspection from the normal mission browser. Kabuto reads actual owned look/size with a compatible external profile; free navigation/R reset retain inspection projection. Two OS entries per character pass. Native projection reset, same-identity player entry, startup gates and other playable controllers remain unfinished.
- [ ] **Character HUDs, maps and objectives** — partial; Runtime integration. Local source-art weapon slots read actual Session selection/ammunition, including a purchased Machine Gun decreasing from 800 to 795 after five partial emissions. The supplied neutral, red lock and red in-range crosshairs now follow the acquired local reticle prepass; a muted supplied-command High Village route records the red lock on the aimed barracks at zero shots, after the acquired game-team player context. Actor occlusion and the complete arsenal remain open. Other character HUDs, map, resources, score and complete layout/fidelity remain open; no new public preview is claimed.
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
- [ ] **Controlled Kabuto construction, growth and physical subphases** — partial; Common menu movement/camera/jump; native admission incomplete. The common menu connects the installed Kabuto body, configured movement, mouse camera, jump/landing/recovery and menu re-entry. Source 6f60783a corrects the host left/right direction at five tested headings and publishes camera changes to terrain clip/UV, sky, underside and water materials alongside the object view. The exact replacement build has separate rendered acceptance in OWNED_KABUTO.md. Brief jump presses survive zero-step updates and cancel on focus/menu loss. Newer source-only contacts complete the first actual Ripper death with shared impact/death-context/audio consumers, world score40 and objective counter0. The branch includes main 3c8d51ec shared death pieces, spray, emission and geometry cleanup. Two installed CPU entries retain 241 post-hit samples with real corpse callbacks until expiry, plus actual death-child geometry; GPU combat feedback and individual corpse retirement remain open. Newer source-only normal hits use the actual retained definition and base/alternate strength instead of a clip114-only gate; a late-approach pilot naturally selects animation205 and completes contact/death-child geometry in two entries. A supplied-command graphical pilot in the common engine now earns that same first Ripper death on two menu entries; death pieces and blood reach the common effect renderer and are visible on the inspected capture once Kabuto turns aside, and attached attack cries reach real muted sinks through the acquired owned-start restart bit. The ordinary wrapped pending caller now rejoins idle after a real command-only retreat/miss, retaining its target without damage or credit through sixty released cycles on both entries. Joined native controls retain supplied boundaries; remaining relationship/capture and combo/recipient services plus broader rendered/input acceptance stay open. Ordinary attack input remains disabled pending remaining wrapped-target/combo and recipient services plus broader rendered/input acceptance. Sustained Windows controls, full native initialization/campaign, combat, capture, feeding, growth and fidelity remain open. The existing Windows download is unchanged; source captures have their own receipts. Historical evidence and remaining prerequisites are in OWNED_KABUTO.md and BACKLOG.md.
- [x] **Controlled herd and Vimp kernels** — done; CPU only. 
- [x] **Controlled actor callback policy and acquired owned adapters** — done; CPU only. 
- [x] **Approved reference and Bevy comparison gallery** — done; Historical public gallery. Owner-authorized original / Bevy comparisons are available in the dashboard; historical captures do not certify the current build or full-game fidelity.
- [x] **Controlled offline normal Mecc header and primary contract** — done; CPU only. 

### Research and validation

- [ ] **Reviewed prototype PS2 function attribution** — partial; Research method; separate from runtime and fidelity. Mandatory name lookup with pinned PC/prototype identities, literal symbols, uncertain demangling, retained aliases and independent evidence. Initial read-only audit verifies 4,769 function symbols; six reviewed services include three confirmed identities, two probable candidates and one unassigned. Seven current primary/subjective lookups remain explicitly unassigned, with retained PC aliases and owned Rust relationships. Broader mapping and type recovery remain incomplete. Method: docs/RECONSTRUCTION_METHOD.md.
<!-- progress:end -->
