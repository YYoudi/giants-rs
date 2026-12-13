# Detailed backlog

## Delphi source lane - screen-side input, 6 December 2026

The Delphi driver's side keys and horizontal mouse rotation were mirrored on
screen in ordinary play. Its host boundary now resolves side actions left/right
and negates the horizontal device counter; a portable control covers five
headings and fails on the previous mapping. Still open: an in-play check on an
identified build, the same check for the Mecc driver and Kabuto heading in their
lanes, Delphi's crosshair and right-mouse Turbo toward a surface, then the sword.

The complete scope is retained in PROGRESS.json and the generated README checklist.
No complete game feature is currently marked done. Acquired CPU services are not
automatically wired into the main menu-to-mission build.

## Active main objective - Mecc shops, arsenal and HUD, 5 December 2026

Source checkpoint, 6 December: configured Q/Tab selection now traverses the actual
Session slots and queues acquired audio requests. Original-PC slot/feedback
comparisons pass; Windows keyboard acceptance is explicitly deferred by the owner.
A subsequent graphical supplied-command purchase/RPG-to-pistol-to-RPG/fire path
passes on one development executable; menu/lifecycle and real input remain open.
Finish selection/equipment/fire/lifecycle in the combined graphical path, then
eligible target/weapon-range/occlusion and red source-art presentation. The HUD
consumer has a separately retained original control; it does not supply scene
targets. See SHOPS_AND_ARSENAL.md for the failed input-handoff run and its diagnostic
timeout fix. This remains unreleased and does not finish the active objective.

Source checkpoint, 6 December (later): the acquired reticle prepass and the three
supplied crosshair states run in the ordinary mission; a supplied-command window
records the red lock on the aimed High Village barracks at zero shots, with no lock
during the approach. The acquired game-team player context (team byte plus one)
and the ordinary affine writer on target candidates are owned producers. Remaining
for this objective: actor occlusion control, shop refusals/repeated purchases,
limits and consumption, overlay cancel/exit/re-entry, grenades/mines/backpack
items, then the origin/main merge, preview and dashboard.

Checkpoint, 11-12 December: preview 2026.12.11.1 is published with the four lanes
merged. Relocated window controls now pass for a repeated RPG purchase (refused,
no inventory change), a repeated Machine Gun purchase at full ammunition (refused),
ammunition consumption (800 to 795 after five shots), and overlay cancel followed
by walking re-entry and purchase. The acquired shop kernel knows stock, inventory
capacity and the ammunition maximum; it has no money or price field, so "not
enough money" is not an existing rule to control and no currency may be invented.
The crosshair query selects the nearer admissible actor along the view ray and an
excluded near actor does not hide the one behind it (CPU control); a window
control with a live actor between the Mecc and a building is still open. Observed,
unexplained against the original: the crosshair stays neutral on a barracks roof
top, where the collision-mesh test returns no point. Still open here: grenades,
mines and backpack equipment, other weapons' limits, and the whole-road
control on a quiet machine.
Declared stock, 12 December (read-only, `weapon_catalog_icons` example and the
`mission_shop_stock` log; observation of the supplied debug profile, same menu
sections in the other profile): the High Village shop stock for a Mecc is
shotgun (3) and Machine Gun (5) in the weapons section, grenade (8) in menu
section 2, health syringe (0) and flare (64) in section 5, and the bush
camouflage item (20) in section 3. The catalog declares mine (9) in section 2,
jetpack upgrade, repair and shield in section 3, pop-up bomb and turrets in
section 3, ammunition pickups in section 4 and base structures in section 6; it
declares no icon named backpack. The overlay offers only the section 1 icons
and the acquired click kernel refuses every other section, so grenade, bush,
syringe and flare are declared in the stock but neither displayed nor
purchasable here. Open: acquire the click rule of menu sections 2, 3 and 5
(including the store and the effect on use) before offering them; a mine is
not in this shop's stock, so it needs a shop that declares one; the meaning of
section 2 as opposed to 1 is not acquired.
Checkpoint, 12 December (later): the click rules of menu sections 2 and 5 are
read on the exact PC reference (navigation from the prototype PS2 click) and
ported; the overlay lists the grenade, syringe and flare rows and the
`shop-grenade` window control passes on a development build. Observed and
unexplained on that reference: the ammunition getter disagrees with the award
stores for the grenade, the mine, the syringe and icons 40 to 43; the existing
`mecc_ammunition::available` table follows the award stores and must be
reconciled before missile and mortar ammunition work. Open: using a bought
grenade, syringe or flare and their HUD; the special-item award of the bush
(section 3) and its effect; a shop that declares a mine; the second award path
selected by two session globals of the reference.
Checkpoint, 12 December (throw): the click and the throw follow the award,
pickup admission and use stores, which agree with each other and with the
prototype; only the reference ammunition getter disagrees for the grenade, the
mine and icons 40 to 43. The throw request, wind-up decision and use store are
ported as CPU kernels; the declared grenade binding, the per-step call and the
four reference globals are wired on development builds only. Resolved: the
normal primary of the reference restores the saved wind-up timer after its
call, so the timer advances only during a throw under way; `shop-grenade-throw`
passes with one accepted request and one decided throw 23 steps later. Open
for a real throw: the aim and launch of projectile 2, its flight, bounce, explosion and
damage, and its presentation.
Grenade projectile family, opened 13 December (observation only, nothing
ported). The supplied catalog declares projectile 2: model class 301, lifetime
1.5 s, mass 10, gravity mass 20, direct damage 80, an explosion and a splash
effect; its declared launch speed is 60 while the use routine of the reference
launches at its own global of 100, which difference is unexplained. The mine
(projectile 13, class 805) declares 4 s, no direct damage and a bounce effect.
On the prototype PS2 the flight is a dedicated logic: while held it does not
move; once released it decreases a stored value at a declared rate, applies a
vertical acceleration, moves along its heading by half of a sum scaled by the
frame time, tests its path against nearby objects, stops on contact, counts a
life down and destroys itself at zero, and otherwise halves one of its stored
speeds and caps a coordinate when its flags allow. The meaning of each stored
field, the exact PC counterpart of this logic, the creation of the class 301
object and the explosion damage are not acquired. Order of work: PC
counterpart and field meanings, creation at the decided throw, flight and
contact against the existing projectile world queries, then destruction and
damage through the existing building damage path, presentation last.


Before further mission completion, deliver an ordinary menu-to-mission path:
enter a declared Mecc shop, obtain an available weapon through its real purchase
rules, see owned weapon slots and ammunition, select the weapon and damage an
actual barracks. Recover the game's HUD/crosshair resources. Red targeting must
require the acquired target/weapon-range predicate and actual visibility rather
than an arbitrary UI hover or distance. Keep version differences and uncertainty
explicit; consult prototype PS2 names first and independently acquire PC behavior.

The central feature method is docs/SHOPS_AND_ARSENAL.md; native research remains
in docs/RECONSTRUCTION_METHOD.md. Separate catalog/access/transaction,
inventory/equipment, firing/projectile/damage and presentation services so Delphi
can reuse the shop framework with its own acquired rules. Do not copy Mecc ammo,
signatures, menu layout or item restrictions into Delphi by analogy.

Initial intermediate dependency: the shared menu-art adapter decodes sixteen
actual Mecc/Delphi crosshair/weapon/slot/equipment textures in an installed control.
The resource inventory stays private. This is not shop, weapon or HUD gameplay
acceptance and does not change the .12.05.1 download.

Further acquired components now cover explicit source item metadata, offline
mini-shop availability/use notices, the dedicated base plus three additional
weapon slots, capacity/refill admission and ammunition-backed grant stores.
The admission result preserves conversion of an owned weapon into its ammunition
icon. Private original-PC comparisons pass; no prototype correspondence is newly
confirmed. The full bounded weapons click now also has independent PC comparisons,
including feedback without a grant. Weapon FX/audio and alternate-weapon cleanup
are separate entry consumers; the acquired helpers do not establish a carried-person
drop requirement. The ordinary GUI adapter is in development; its entry pose,
entry refill, wield consumers and one inventory shared by purchases and shots
still need complete integration/graphical acceptance. The new
HUD reads the canonical Session slots/selection/ammunition and draws supplied
interface artwork in a local rendered control. Its reticle stays neutral pending
the actual targeting producer. Class1092 shops have separately controlled cold
declaration ownership and controlled first-primary/animation/reference components.
Ordinary entry and portable purchase UI are connected in source but not yet
accepted as the complete shop/weapon path. One window-rendered positive purchase
now reaches the actual High Village shop using movement commands and shows the
Machine Gun in the canonical HUD slot with 800 ammunition. Wield/firing, negative
and lifecycle controls remain open; no new public preview is claimed. Detailed
component scope and counts are in SHOPS_AND_ARSENAL.md; they do not finish the
ordinary gameplay acceptance or alter the published preview.

The same purchase now also has a later window-rendered development control with
the actual selected Machine Gun geometry/materials attached to the current body
pose. Seven additional weapon resource/initial-attachment profiles prepare from
the installation. Native wield timing, additional FPS presentation, selection
commands, complete projectile/nozzle/audio execution and native wield timing remain
open. The selected Machine Gun now emits actual partial class38 projectiles with
its acquired spread and canonical inventory consumption in a window-rendered
purchase/fire/release control; the HUD changes from 800 to 795. Older shots retain
their own contact profile and one serial namespace across selection changes.
This does not establish a barracks hit or canonical projectile world scheduling.
Prioritize real barracks damage and persistent nozzle/audio, then RPG/the remaining
arsenal, selection, negative/lifecycle controls, targeting and final release
acceptance. SHOPS_AND_ARSENAL.md records the exact executable, failed predecessor,
constructor controls and remaining scope.

RPG dependency: the actual class1114/state0 to state77 constructor now matches
original-PC payload and all fifteen list memberships in an installed control.
One cold launch context also matches matrix/velocity and actual resource bounds,
preserving inactive channel254. Its live launch/muzzle, contact/radial/audio owners and ordinary purchase-to-barracks
route are still unbound. Retain the source contact-actor/list-order semantics and
per-projectile birth identity when integrating it. This CPU/resource checkpoint
is not an available RPG or a new downloadable build.

Scope order: a complete usable weapons shop and a useful acquired weapon against
barracks first; inventory HUD and source range-sensitive reticle are part of that
path. Inspect mines/grenades and shield/bush/repair/healing/pop-up-bomb equipment;
integrate independently acquired profiles when feasible and retain the rest here.
No free ownership, fabricated currency, damage multiplier or test-only grant may
stand in for ordinary purchasing and consumption.

Acceptance: real authored shop access, availability and transaction/refusal rules;
actual inventory/capacity/ammo/selection/use; normal fire and source hit/damage
consumers; rendered HUD/icons and eligible/ineligible/out-of-range/occluded target
feedback; repeated input, interruption, cancellation and re-entry. Run the normal
menu-first rendered path and relevant campaign/building/NPC regressions on the
same Windows GNU executable. Publish validated main, receipt/notices/checksums,
independently verified preview and matching dashboard captures with CI/site checks.
Keep the rest of the Mecc arsenal and Delphi campaign scope open. No original
assets or private native corpus enter Git or the preview package.

Local RPG extension, 6 December: the same ordinary shop/HUD inventory now drives
one acquired-profile RPG emission, its source model, fixed fire sound, muzzle and
above-zero impact graph in a visible Windows development control. Canonical ammo
falls from 25 to 24 and release emits no further shot; capture inspected. A later real-window
combined route purchases the RPG,
contacts a declared High Village class1226 barracks and destroys it with ten
actual direct shots, leaving 15 ammunition and objective1/5. Radial/deflection/trail/splash,
selection, remaining arsenal, eligible red targeting, negative/re-entry controls
and main/public package/dashboard acceptance remain open. See SHOPS_AND_ARSENAL.md
for the exact development executable, failed predecessors and proof boundaries.

## Previous mission milestone - High Village and shared Mecc progression

Further mission acquisition, including Grandpa completion, follows this shop /
weapon delivery. Preserve the achieved mission services and their evidence.
## Delphi source lane - forced-view publication, 6 December 2026

The common Delphi motion path now publishes the override's selected authored
matrix through the acquired forced branch of the camera dispatcher, with its
lens, into the same view/projection upload resources as the ordinary camera.
Holding the authored-view input no longer refuses and quarantines motion;
releasing it resumes the ordinary pose history. A 256-program original-PC
dispatcher control covers the reached routes and the admitted publication.
Still open: the forced owner/vector route, target production under a forced
view, the remaining primary/dash services, a new executable and rendered
receipt, and ordinary Windows movement acceptance. The existing rendered
executable receipt remains separately pinned in OWNED_DELPHI.md. No new preview
follows from these source controls.

## Delphi source lane - pre-heading camera, 6 December 2026

The common water/turbo/landing motion path now borrows the real launch dialog
reader at its pre-heading phase and writes the shared camera override using the
actual selected identity and viewport. Missing/failed/retired UI refuses with
retained failure and no replay. The ordinary no-button clear route is connected;
held authored-view controls, forced-view rendering, target production and the
remaining primary/dash services stay open. The existing rendered executable
receipt remains separately pinned in OWNED_DELPHI.md. No new preview or ordinary
Windows movement acceptance follows from these source controls.

## Active main objective - modular Mecc mission progression, 5 December 2026

Continue the ordinary Mecc campaign after Starving, The Wife and The Road Home.
The selected delivered-rule milestone is High Village. Its five marked placements are
class1226/selector4 barracks, not five directly declared Ripper actors. The
acquired barracks hit callback excludes selectors4/5 from its stock-credit loop.
Do not count mesh removal, an arbitrary actor death or an initial placement as
the missing producer. The runtime connects the separate common death
predicate to live selector4/5 owners and retains command8 marks on constructed
actors. The real-owner CPU control checks five credits, suppression, one-shot
consumption, foreign tickets and fresh entry. The same-executable rendered
control reaches five unique credits, drawn source notice, the next ordinary
Grandpa Borjoyzee record and a real profile write. Its actual outgoing Mecc pose
is bound to the exact next request; no marker is fabricated. Ordinary player
queries and Ripper effects now share the canonical Session current-pub platform
producer from main. The combined installed platform control passes.

Preview .12.05.1 is bound to source `dfda8d9` / executable
`b2251112f8a8be12359a7b52f285d9495d6b762acfc186ab95411efa92e933e8`.
Starving, The Wife, RoadHome and High Village pass rendered supplied-command
controls on this executable. Separate 1/5 incomplete, two live-effect cancellation /
fresh-target re-entry and cold Borjoyzee entry controls also pass. No process exit
alone grants acceptance. The tested download snapshot stays distinct from newer
main-only
services, including later Ripper action2 work, until separately exercised.

Failed earlier runs remain private failed evidence. The final pilot changes only
supplied movement/look/fire/jet commands, with real positions, velocity and
collision queries; it does not change health, actor poses, damage or mission state.
The real Starving house-health geometry failure is fixed by sharing the acquired
Bounds1/Pair2-versus-Raster3 dependency criterion between platform preparation
and the cache guard. Actual solid collision still consumes current health
geometry. Installed controls reject newly raster-capable cohorts and preserve
unknown footprint barriers. Fresh prototype PS2 collgrid lookup remains unknown;
this correction establishes no new confirmed native attribution.

Next mission acquisition: Grandpa Borjoyzee's objective completion remains open.
Inspect its actual scenario count, marked owners and live producers before
implementing a rule; begin native work with the prototype PS2 lookup, then the
exact PC contract. Do not equate its now-working player entry with mission
completion. Moving/child/equipment owners and the other Mecc missions retain
the complete campaign scope below.

Use the central method in docs/MISSION_PROGRESSION.md. Separate authored rules,
live producers, one-shot credit/notices and completion transport. Acquire each
missing producer from prototype PS2 navigation and the exact PC reference, then
connect it to normal controls. Reuse shared services across missions rather than
mission-name branches or a speculative general script VM.

Remaining continuity owners include post-film no-marker placement, cross-world
entry, actual checkpoint/retry restoration, health/inventory and persistent
world state. An owned outgoing pose is not a native save-game implementation.
Do not silently expand the admitted same-world no-film transport to these cases.

Acceptance: complete the selected source objective, source notice and actual
following record; play only films actually declared by those records. Check
incomplete/unrelated/repeated events, cancellation, retry and fresh entry. Run
the relevant existing campaign/building/NPC regressions on the same Windows GNU
executable as the rendered path. Publish coherent main, preview notices/receipt/
checksums and dashboard captures only after runtime acceptance. Keep the full
Mecc campaign, moving/child/equipment predicates and native fidelity open.

The following NPC lane status and blockers remain preserved contributions; they
do not replace this owner-selected main objective.

## Ripper delivery priority - common runtime integration, 21 November

Ordinary classic melee now has a separate rendered The Wife witness on local
runtime `8201ae34` / GNU executable
`592e41e74faa928c623bc844bc3e79655c7a7319ac88b7152c47c27be9f2efed`:
an actual class73 body attack applies 25 damage to a free Mecc, with canonical/
controller health 75 and an inspected close-contact frame. This sample has no
velocity delta or death/menu endpoint. The observation and supplied grounded
approach do not change ordinary attacks or require gameplay activation flags.
All 1,174 portable tests and strict Clippy pass. Keep held-parent melee, health
pickup and the complete source/world/fidelity scope open; preserve the distinct
main/preview and lifecycle receipts in OWNED_NPCS.md.

The 6 December local main rebuild now uses combined source `a668fd21` / GNU
executable `dd5334b344b337e8324db351bfc8ff9429c05c7e6e8916aed54098ad3d34d274`.
Two rendered The Wife entries pass actual large/classic movement, eleven enemy
shots, classic projectile damage/recoil, two pistol deaths and core/effect
retirement with empty entity/audio-asset scopes on both menu returns. The final
menu is inspected. Commands are supplied, not Windows input; the second audio
owner has a pending request immediately before its destruction. OWNED_NPCS.md
records that boundary. The installed common launcher uses this exact executable;
the older public preview is unchanged. Keep ordinary main delivery ahead of the
separate unfinished health-effect acquisition; no health pickup availability is
claimed. Full Ripper and campaign acceptance below remains open.

Local death runtime now connects the canonical piece/emission/geometry/retirement
owners. The installed 400-sample source-world composition passes for both death
graphs, retaining only their source untimed carrier. Twelve original kernel
request/clock-prefix controls pass; those native collectors do not construct
children. Runtime `9b6f0201` / GNU executable `9b2f52b3a0569765a1ba806f70722b157ac0a16fc5632a312794eae8c8245646`
now passes an inspected large-Ripper death frame and two The Wife death/effect-
retirement/menu/reentry cycles. Blood trails are visible; pieces still overlap
the corpse and shading/deformation remain incomplete. Each entry retires 125
finite FX bodies and both menu returns have zero entities/audio assets with no
pending audio. The untimed carrier is released by cancellation. OWNED_NPCS.md
retains exact receipts and the supplied-command/Windows-input distinction.
The same executable now passes a separate 254.000-second The Wife control with
class73 as the selected actor: both entries observe real class73 and class230
horizontal movement, class73 pistol death/core retirement, 94 finite FX-body
retirements and clean entity/audio menu releases. Ten enemy shots launch; one
large-Ripper projectile inflicts twenty damage and controller recoil. The final
mission menu was inspected. This supplies the previously missing The Wife
movement evidence, but is not a class73 attack-hit or visible medium death-frame
witness. A separate 132.078-second inspected capture on the same executable
observes the actual class73 projectile hit (12.319277 damage plus controller
recoil), then its pistol death and visible scattered pieces/blood. That capture
is not a second menu/reentry control and does not establish melee or full visual
fidelity. See OWNED_NPCS.md for source/build and command/input boundaries.
Health-item source correction: the collection tail resolves a localized text
key and submits a route1 message, rather than incrementing a statistic. The
new `PickupNotice` contract reuses the actual Session queue and keeps historical
`Statistic`/`statistic` aliases. Eight complete original-PC primary/getter/writer
controls now match full queue snapshots; this is a CPU dependency, not ordinary
pickup availability. Next bind the real world/expiry services and attached
health/glow/emission population, then verify visible collection, healing and
retirement in the same menu-first build. Never display the hidden constructor's
generic weapon model or supply a fake counter/provider to bypass those owners.

Health FX now has typed mode4 guide / persistent paired-glow constructor stages
and its three owned source56 channels. Eight exact-PC constructor snapshots and
sixteen intercepted-request RNG/clock-prefix controls pass; the real context
consumer precedes the next channel's selection and failures cannot replay.
Next connect this bank to the canonical Session callback boundary and actual
paired-context factory, then actual parent/reference preparation, geometry and
retirement with the health item's world/collection owners. Staging and a passing
CPU bank are not an ordinary health effect. Preserve the existing playable build.

Ordinary health pickup now runs in the Ripper component (6 December). The dropped
class785 item executes its state37 primary against the static terrain query, the
projectile obstruction scene and single-player expiry; its attached guide emits
three persistent paired glow children that reach the shared mixed draw view, and
collection, expiry and mission release retire children, guide and item core. An
identified local The Wife run observed damage 20 to 10 through the Mecc
controller, a drawn localized notice, menu return and fresh entry; other entries
reached the clean 30-second expiry, and a diagnostic offscreen frame shows the
kit's glow on the terrain; the pickup cue 1596 is routed to its Mecc recipient
and started on the real sink (muted capture). Still open: a large-Ripper kit,
collection outside The Wife, held-parent melee and native queue/pixel fidelity.
This is a lane build, not a published preview.

Keep health-item primary/rendering, held-melee evidence, other maps/recipients,
medium-Ripper melee and full native fidelity open. No competing
preview download is introduced; .12.05.1 remains a separately identified build.


Earlier constructor acquisition `d90ccf64` compared twenty-eight selected
head/arm field/channel/RNG snapshots and eight spray constructors. The preceding
`ca54b3c5` null-pass milestone passed two Wife death/core-retirement/menu cycles
but still stopped at the head's active constructor. Keep these older receipts
separate from the local runtime connection above and its pending rendered build.

Local NPC work-in-progress: the acquired held-parent kind3 receiver is connected
on `codex/npc-ripper-held-melee`, with twenty exact-PC controls and the combined
1,168-test workspace passing. The new held-melee branch remains rendered-
unverified. Preserve the failed/non-covering attempts and obtain a real positive
controller response with its actual parent before claiming this path delivered.
The ordinary-input held-hit endpoint is a measurement only; never supply damage,
pose, actor mode, clock, RNG or availability to make it pass. Keep the existing
main build/captures and full NPC/FX/item/map scope authoritative below.
Candidate `779b9800` separately passes two The Wife death/core-retirement/menu
cycles in rendered supplied-input testing; it observes no horizontal Ripper
movement or held-melee injury. This regression does not close the pending case.

Current NPC delivery `c60f7d9` retains the actual held Mecc parent and current
world-lock pose in ordinary enemy projectile scenes. Eight supplied native
candidate-branch controls and 1,163 synthetic checks pass; exact GNU and rendered
receipts are in OWNED_NPCS.md. Story1 observes projectiles advancing during a real
hold, same-large-Ripper throw injury25, pistol death, core retirement and one clean
entity menu return. Its full verdict is false: another classic Ripper's held-Mecc
kind3 adapter and one actual NPC target ownership profile remain refused. Acquire
the actual parent/field/receiver contracts before relaxing either guard. The Wife
passes two deaths/core retirements/menu cycles without actor quarantine on the
same executable; no Mecc injury is observed in this particular regression. Its
audio assets reach zero, but both releases report pending=true. Preserve these
limits and the older reciprocal-injury receipts separately. Full death FX skip,
health-item primary/rendering, other maps/recipients, Windows input and native
fidelity remain open. No mission flow or competing preview download is introduced.

Earlier candidate `50fe19e` connects the actual state0 no-shot surface owner
to the same positive enemy-shot contact path, with no invented health/FX. Exact
GNU receipt and failed rendered controls are in OWNED_NPCS.md. Story1 observes
four previously refused state0 contacts, zero projectile quarantines and actual
20-point large-Ripper projectile injury. The complete combat verdict remains
false at the real fragmented Mecc death consumer, not at a missing static owner.
A separate held-combat run has one reciprocal large-Ripper death/core retirement
and clean menu cycle, then actual player death during the second entry. Preserve
both failures; do not broaden NPC work into unrelated dependencies to claim a
pass. The same executable passes two reciprocal The Wife death/core-retirement/menu
cycles with clean entity/audio retirement. Full death
FX/items, other maps/recipients, Windows input and native fidelity remain open.
Keep collision declaration indices distinct from drawing byte offsets, retain
the existing main mission flow and publish no competing preview download.

Earlier delivered NPC build `3698af3` connects enemy declared-house impacts to the
existing house damage/FX/audio and common projectile retirement. The exact
GNU receipt is in OWNED_NPCS.md. Story1 now observes 41 completed house contacts,
source health geometry/effect retirement, two moving large-Ripper deaths/core
retirements and clean menu/re-entry. Its strict full verdict remains false:
player injuries observed there come from class90, with no class230/232 injury.
Five shots remain refused on the actual class509/state0 declaration outside the
house owner. Reuse its existing source no-shot owner/descriptor after a fresh
prototype PS2 lookup; do not invent house health or a successful callback.
The same binary passes two The Wife free-large reciprocal damage/death/menu
encounters, and a separate inspected Story1 pistol/blood capture. Full death
FX/items, other maps/recipients, Windows input and native fidelity remain open.
The collision declaration indices remain distinct from drawing byte offsets;
the installed real-owner/collider census checks this. Preserve the failed first
candidate. No mission flow is replaced and no competing preview is published.

The following earlier receipts remain historical, separately identified evidence.

Current concrete delivery: runtime `9fbc24b` includes current main `04292648` and
connects authored large-Ripper path movement and attack selection in ordinary
A Boy Called Timmy. The exact GNU build and menu/controls are pinned in
OWNED_NPCS.md. Its 87.813-second rendered chase control passes with 142.10260 units
of completed post-alignment movement and ten class232 launches; no living actor
is quarantined. The inspected capture shows the normal village/player, with the
NPC occluded by buildings. Nine declared-contact shots remain failed; this is
not a full reciprocal encounter, death or re-entry receipt. Integrate the working
ordinary path now; do not wait on unrelated services or claim complete action1.
A separate same-binary Story1 pistol control passes actual class230 injury
(12 damage/38 blood births); its inspected gallery frame visibly shows the large
and classic Rippers. It does not establish reciprocal action1 combat/death.
The same binary passes two The Wife free-large deaths/core retirements and
menu/re-entry, three launches and an actual 20-point class232 Mecc injury/recoil.
Its final image is the menu; second audio release reports pending=true with zero
remaining assets. Preserve these limits and the distinct action1 receipt.
The next concrete NPC blocker is the real declared-contact reaction through the
existing house owner, followed by reciprocal encounter/death/menu acceptance.
The .12.05.1 download remains separate; no competing preview is published.

The acquisition and failed-predecessor record follows; its older pending states
are historical and do not supersede this current bounded receipt.

Action1 runtime connection is **implemented, encounter unverified**. The
ordinary driver consumes actual class1052 source curves, modes0/20..22,
ground/secondary/ANM/affine ordering, distinct pursuit/house-attack transitions
and borrowed-root cleanup. Exact-PC private controls match two curves and192
full mode0/21/22 primary cases; the installed source owner control checks nine
route9 points, missing-point refusal and ticket cleanup. Build `0ad6d88` now
records74.73748 horizontal units of completed path movement after alignment in
a GPU run, but fails at step725 with no saved image/encounter acceptance: state61
house recipients are owned by the existing `mission_buildings::World`, outside
the Session NPC target census. The source house owner now publishes current
read-only target receipts with stable ticket identities, retaining its sole
damage authority and supplying no invented Resident/list/world readiness. The
installed real-house hit/publication/stale/cancellation control passes. This
connection still needs rendered acceptance; missing receipts remain refusals.
Build `52f108b` now reaches authored path salves, normal combat and the real
large-Ripper pistol lethal callback with no living-actor quarantine. Its full
control still fails: retained declared-contact shots keep incoming source links,
blocking corpse cleanup/menu/re-entry; no class230/232 player injury or saved
image is proved. Canonical component failure latching now preserves those
reactions as failed while enabling the acquired marked-source reference pass.
Keep actual declared-impact consumers open; do not label them completed by
reference cleanup. Repeat the encounter and remaining reciprocal-injury check.
Do not invent an empty population or start unrelated building research. Keep
body2c path progress distinct from body40 group index. Then render
sustained movement, attack, reciprocal injury, death
and menu/re-entry on the identified combined executable. Keep gameplay status
partial until that actual encounter passes. Preserve working NPCs and mission
rules; do not detour into unrelated services. OWNED_NPCS.md records evidence,
aliases, unconfirmed prototype PS2 candidates and limits.

Runtime `78c69d7`, 5 December: the free large Ripper in The Wife now dies through
its ordinary pistol callback, including its real class219 marker mark and common
reference/external-asset retirement. The exact combined-main executable passes
two rendered encounters, two corpse retirements and menu/re-entry with no actor
quarantine; four enemy projectiles and actual reciprocal player damage/recoil
are observed. OWNED_NPCS.md pins the receipt, failed predecessors and limits.
The same-build Story1 control observes three moving classic actors on both
entries, twelve launches, reciprocal injury, two NPC deaths/retirements and clean
menu returns. Its overall/legacy bounded verdict remains false: action1 refuses
and its specific objective-credit endpoint is not met. Do not alter the mission
rules or infer credit from an unrelated retired guard. The Wife control observes
ranged attacks, not horizontal NPC displacement. Keep the
source action1, other active radial/peer-hit recipients, declared-object impacts,
full effects/items, other maps, Windows input and native fidelity open. No
competing preview is published; the .12.05.1 download has its own older receipt.

Runtime `4e287ef`, 5 December: ordinary Mecc radial injury/recoil now passes in
rendered Story1. All six observed ground blasts complete their actual traversal,
effect/audio submission and projectile retirement without projectile quarantine.
One11.0416765 radial hit and three 25-point melee hits leave HUD health14; three
classic actors move. Class53/state7 pub header health is now source-owned, with
no invented pub damage or body readiness. OWNED_NPCS.md pins the build and image.
This bounded control does not validate NPC death/menu/re-entry or Windows input.
Next: retain this normal-menu interaction while completing action1, other active
radial/peer-hit recipients and declared-object impacts. Keep full death FX/items,
remaining maps and native fidelity open. No competing preview is published.

Runtime `136ce69`, 5 December: Story1 now passes two bounded action3 movement/
enemy-launch/pistol-death/core-retirement/menu-re-entry encounters, with an
actual fresh1/4 objective credit after each kill. Both returns release every
entity/audio asset with no pending audio. The same binary passes The Wife's
actual hold/throw/release with25-point player damage. OWNED_NPCS.md pins the
source, executable, supplied-input scope, inspected images and earlier failures.
Canonical objective owners, the no-Vimp objective tick and cold-peer retaliation
publication remove concrete encounter blockers. No new preview is published.

**Next NPC acceptance:** retain this testable common build while connecting the
distinct authored actions1/2 and active radial/peer-hit consumers. Story1 still
refuses two authored actors per entry and19 radial attempts on the pinned
two-session receipt; do not label it whole-map combat or mission completion.
Story4 still requires its real building health owner and Grandpa retains its
player-entry prerequisite. These remain separate from this delivered encounter.
Keep full death FX/items, native fidelity and actual Windows combat open.

Action2 runtime follow-up, source `56d84d8`: the declared stationary class73
Story1 guard now selects targets, faces and fires through canonical Session and
the existing projectile factory, preserving actual secondary-before-ANM order.
The combined rendered build observes its own projectile, three moving classic
actors and actual player injury; only action1 remains quarantined. The player
dies before the required two-cycle endpoint, so this control is FAILED, not
whole-map acceptance. The Wife regression also ends in player death. Earlier
`f59bbcb` observes one guard death/credit/retirement/menu/re-entry but fails its
second encounter. OWNED_NPCS.md retains exact receipts and evidence boundaries.
Strict workspace Clippy and1,140 synthetic tests pass;323 controls are ignored.
No new prototype PS2 attribution is confirmed. Next: retain working normal-menu
movement/attacks, complete guard encounter survival/re-entry acceptance, then
connect action1 and active radial/peer-hit consumers. Do not reopen unrelated
CPU dependencies or claim that refused radial blasts inflict damage.

Runtime `33d6c83`, 5 December: the ordinary positive class230 hold/throw is now
connected to the real partial Mecc controller, current references, canonical
parent/step/epoch checks, source impulse and existing kind3 hurt/death guards.
An exact-build rendered The Wife hold/throw passes with actual25-point damage;
a separate two-session hold/throw/menu cancellation/re-entry control also passes,
both returns leaving zero entities/audio assets and no pending audio.
OWNED_NPCS.md pins the receipt, controls and observed boundaries. The common
marked-parent release is connected. Observation revision `d4761ce` now passes a
rendered pistol kill while held: four actually emitted held shots hit the same
source actor, followed by its death, controller release and corpse retirement.
The same build also passes two actual held kills, releases, corpse retirements
and menu/re-entry cycles. Both returns release all entities/audio assets; the
first retains pending audio. Existing hierarchy/group/protected-target lethal
refusals remain explicit, with no affected actor quarantine. OWNED_NPCS.md pins
the exact build and boundaries. Keep this delivery independent of rare FX.
No new preview is published and the existing download remains a separate receipt.

The same executable also passes two actual pistol/NPC-death/core-retirement/
menu re-entry cycles. Both returns leave zero entities/audio assets; the second
audio snapshot retains a pending request. Keep this explicit cleanup boundary.

PR #41 integrates this delivery into main `fe77645`. Its exact main rebuild is
byte-identical to the rendered runtime above; the main Windows workflow and
Pages deployment both pass. A further two-session rendered control cancels
while actually held, before either throw, and re-enters successfully. Both
returns release all entities/assets; both audio snapshots retain a pending
request. This does not claim Windows-input gameplay or a new preview download.

Story2 coverage: revision `6b4aba5` verifies two actual Starving! NPC-death/
retirement/menu-re-entry cycles, moving class73 owners and enemy projectile
launches, with zero quarantined Rippers and zero remaining entities/audio assets
or pending audio on both returns. A separate inspected encounter image shows
the living Ripper, real pistol injury/blood and Mecc health100. All five Story2
scenario declaration/binding controls pass; this is not all-world live coverage.
OWNED_NPCS.md pins the exact build and supplied-command boundaries.

RoadHome coverage `2ed71b8`: a source-destination departure pilot traverses the
actual starting support without changing collision or carried-wife ownership.
Two complete encounters now pass movement, four enemy launches, reciprocal
player/NPC damage, two deaths/core retirements and menu/re-entry, with zero
entities/audio assets or pending audio at both returns and no actor quarantine.
The supplementary inspected encounter shows the carried wife and an injured
Mecc outside the structure. Earlier terrain-only/collision-bound pilots remain
failed navigation controls. OWNED_NPCS.md pins receipts and boundaries.

High Village runtime `560782a` now passes two rendered movement/enemy-launch/
expiry/pistol-death/core-retirement/menu-re-entry sessions on its exact GNU build.
Both returns leave zero entities/audio assets or pending audio; neither actor
is quarantined. The real campaign death-objective producer is reused from
`4b9ea00`, and effects consume the ordinary current canonical pub footprint
projection. No default counter, empty geometry or readiness is supplied.
Earlier failed High Village receipts remain failed. OWNED_NPCS.md records
the exact build, controls and full death-FX/native scheduling boundaries.
This verifies an NPC encounter, not High Village mission completion.

**Next ordinary acceptance:** verify Grandpa Borjoyzee and the remaining authored
Ripper maps in the ordinary runtime. Resolve a missing platform/collision owner
only when the actual encounter requires it; do not return to rare fragments or
replace a provider with empty geometry. Keep carried-wife/collision owners and
the source mission flow intact. No forced player/NPC pose or collider removal.

Runtime `823aed7` admits source action3 through the acquired ordinary
Ripper continuation while retaining that action and canonical snapshot checks.
Its native prefix controls are intermediate evidence. A bounded actual Story1
chase/own-projectile observation succeeds with both action3 owners moving;
three other actor quarantines and projectile-contact refusals remain. This is
not whole-map combat acceptance. The same build passes two High Village death/
retirement/menu-re-entry sessions, with zero entities/audio assets but pending
audio at both returns. OWNED_NPCS.md pins exact receipts and observed limits.
Earlier Story1/Story4 encounter controls remain failed at distinct authored
actions and the real unbound objective-owner combat guard. Grandpa's ordinary
entry remains refused at command11 relocation. Connect the actual NPC death/
proximity owners and other authored action continuations progressively, while
the mission lane owns player-entry/progression. No default counter or marker.

Retain the held-camera
occlusion, partial native parented physics/blending, hot/linked-kill variants,
active radial/peer hits, death FX and health-item presentation as open work.
Do not invent a linked-kill Mecc death consumer or infer it from parent removal.

Integrated into main by PR #39 at `50e6af0`, 5 December: runtime `c399276`
and the exact main rebuild have byte-identical executables (receipt and SHA256
in OWNED_NPCS.md). The main Windows build workflow completed successfully.
Ordinary class230 mode69 uses
the actual Session reference point, ordered actors and current partial-controller
contact geometry/radius. A rendered The Wife encounter passes through missed
grabs and three actual35-point melee hits to Mecc death and the sourced failure
menu. A separate complete rendered death/retry/death/quit cycle passes, with
both session returns releasing audio assets and the endpoint idle with zero
entities. OWNED_NPCS.md pins the exact executable and supplied-input boundaries.
The reciprocal NPC-death/menu re-entry regression also passes twice on this
same binary, with zero remaining entities/audio assets and no pending audio.
These validated bounded paths are on main independently of positive hold/throw;
no new preview has been published. The .12.04.1 download is a separate, older
receipt; do not identify it as the main rebuild or require the new hold consumer
before delivering the already accepted movement/attacks.

Earlier candidate `90a57b5` failed the selected graphical controls (navigation
bound for class73; unacquired mode69 for class230). Retain those receipts as
history; they do not describe the later c399276 result. Portable checks and
original-PC controls remain dependencies, not replacements for rendered evidence.

**Historical main50e blocker, addressed by the continuation above:** positive
class230 grab ownership, held-player pose/controller and mode70 throw continuation.
At main50e the selector/wind-up are acquired and a positive hold still refuses
its missing consumer before creating a parent relationship. Do not substitute
empty contacts, force mode68, alter RNG or acknowledge a missing grab/throw
consumer. Keep this ahead of failure-menu refinements and fragment work. Class73 close
encounter/retreat reliability and active radial/peer-hit consumers also remain
open. Finish that playable interaction before returning to fragment refinements.

PR #38 merged the current-main combination at `1ea84a4`; its exact main rebuild
has the same executable SHA256 as rendered runtime `8481363`. It retains the guard-barracks delivery and
passes a new rendered actual Ripper melee/player-death encounter: four 25-point
hits, health 0, completed callback and drawn clip 144. OWNED_NPCS.md pins the
executable and graphical/Windows boundaries. This supported callback is now on
main independently of death fragments. The .12.04.1 download already contains
PR #37 movement/attacks; this later correction needs the next common package.
The identical executable also passes two rendered Ripper death/cleanup/menu/
fresh-entry cycles, both returns leaving zero entities/assets and no pending
audio. This remains separate from retry after Mecc death.
Next player-visible work remains the actual failure/countdown/menu/retry path.

Local follow-up `6c5085e`: bounded ordinary Mecc death is connected and observed
in rendered The Wife gameplay after four real25-point Ripper melee hits, with
health0, callback receipt, dead clip144 and real muted death voices. The same
executable passes the existing two Ripper death/cleanup/menu/re-entry cycles,
with zero remaining entities/assets and no pending audio. OWNED_NPCS.md pins
the exact build and supplied-input/Windows limits. This branch is not main or
a new preview. Next connect the actual failure counter/clock/menu/reset owners;
do not clear process failure merely on cancellation or fresh scenario entry.
Excess damage still requires the source Mecc fragment/body-retirement consumer,
and hot relationships/large pointed impacts retain their explicit requirements.

4 December main delivery: PR #37 is merged at `0a9cde5`. Its exact local
MinGW executable passes two rendered The Wife death/cleanup/menu/re-entry cycles:
both classes move, ten enemy shots launch, six pistol injuries and two deaths
occur, and both returns leave zero Session storage/registrations/ECS entities.
OWNED_NPCS.md records its build identity, ordinary menu/controls and evidence
limits. The second audio snapshot retains a pending request. This is now main
source, not a new downloadable preview. Keep death-fragment research separate;
the next combat blocker is the real lethal Mecc continuation, which can suspend
an attacker. Main retains common package/dashboard delivery.
The same build's separate rendered enemy-hit control passes with health100 ->90
and actual recoil; inspected image shows the encounter. Radial-hit consumers
remain incomplete. Its Windows menu is observed, but input activation fails
twice; no new OS-input acceptance is claimed. Resume with the lethal Mecc or
reproduced ordinary combat blocker, after the required prototype PS2 lookup.
The current lethal follow-up preserves uncapped callback health separately from
final capped health, checked against three complete original-PC death calls.
The bounded death-service/controller consumer is now connected in the local
follow-up above; failure-menu/reset and broader death consumers remain required.

4 December follow-up: the reproduced corpse hold comes from a retained failed
enemy projectile's source-owner link. The bounded common reference pass now
clears that live link when its source is marked, preserving failed impact and
launch history. Original launch/reference controls and the regression pass.
The new local receipt passes two rendered death/cleanup/menu/fresh-entry cycles.
That run did not need the failed-shot reference clearing branch. A later supplied
input run observes a real failed shot, clears three owner links after its source
dies, releases the corpse and re-enters. Its second cycle times out; retain the
separate general two-cycle receipt. Active-shot nullable owners remain required.

Keep movement and attacks in the ordinary Mecc path deliverable independently of
unfinished death fragments/trails and health-item presentation. The NPC/main
source merge is built at `94ad75de5209953130277a967eeef5103fb85123`, executable
SHA256 `fdcad28cc4bf39fd89498eac51564e0d8486c29ac836f8266832cb454444ab41`.
Its rendered supplied-command The Wife run exits0: both classes move, twelve
enemy shots launch, reciprocal damage occurs, two Rippers die and retire, and
both real cancellation/re-entry cycles release all residents/registrations/ECS
entities. The inspected endpoint is the normal mission-selection menu.

This is bounded acceptance: one attacker is quarantined when the missing lethal
Mecc continuation is reached; independent AI continues. Both death graphs hold
their unsupported child initializer and health items remain unrendered. The
first audio-release snapshot has a pending request. No complete encounter,
all-queues-empty, audible or OS-aimed combat claim follows. Actual Windows input
only confirms the start menu and F10 exit on this executable. Unfinished FX work
is preserved privately and excluded from this merge. Main owns the next common
preview/dashboard; the fixed .14.2 download is unchanged. Prioritize its actual
delivery or a reproduced ordinary movement/attack blocker before effect research.

The owner's active main-lane objective remains ordinary building collision and
damage below. Concurrent Kabuto dependency notes retain their separate source
and acceptance scope; they do not replace that objective or update the download.

## Kabuto source integration in progress - 5 December 2026

The command-only graphical contact pilot now earns the first real Ripper death
in the common engine on two menu entries (source `b1b0bd46`, receipt and scope
in OWNED_KABUTO.md). It exposed and closed three runtime gaps: the pilot's own
admission order, acceptance read before the first source step, and attached
attack cries carrying the owned-start restart bit, which the mission audio
transport now consumes per the acquired caller policy. Death pieces and blood
reach the common effect renderer and are visible on the inspected capture once
Kabuto turns aside, because the following camera otherwise hides the ground
ahead of him. This is supplied-command graphical evidence, not Windows input or
ordinary attack availability.

Update 6 December (source `4ffc6622`): the ordinary configured attack input is
open. The installed definition table and selector were read: without an
adrenaline signal only owned base/alternate definitions are reachable, so no
ordinary click reaches the remaining consumers. The pilot with an early held
attack keeps the same contact without refusal on two entries; the supplied-input
fixture holds the ordinary left mouse button without refusal or quarantine, but
retains no attack definition on that route. A hit through ordinary mouse input
is not yet observed by an automated control. Source `d538d257` makes the launcher
require the debug-reference metadata executable (the owner's first windowed launch
of `4ffc6622` reached an unexplained unavailable preview because the installed
executable has another layout) and shows an unavailable preview's actual cause on
screen. A windowed launch with the debug-reference executable remains the pending
confirmation of the ordinary menu route. Next: capture, horn storage and feeding
by feature cluster (prototype symbols for navigation, pinned debug PC for offsets
and values), then growth. The launcher and download receipts are otherwise
unchanged.

The newer source-only pending contact uses the retained animation definition and
its acquired base/alternate strength selection, preserving the paired-capture
refusal. A command-only late-approach control naturally selects animation205 and
earns the real Ripper contact/death-child geometry in two entries. The ordinary
wrapped pending caller now rejoins the existing idle policy without clearing a
missed target. A command-only turn/retreat pilot crosses a real miss and sixty
released cycles on both entries with no hit, score or objective credit. Separate
208 original-PC joined controls retain supplied sampler/hit boundaries; the
earlier 1,024 idle comparisons remain separate. Further relationship/capture,
combo/recipient services, actual rendered attack feedback and ordinary
input remain required. This does not change the separately receipted launcher or
preview download.

Owner-reported ordinary input/rendering defects take priority: the Kabuto host
now resolves left/right to their actual screen directions and publishes the
camera to terrain clip/UV, sky, underside and water materials, alongside the
existing object view. The directional regression covers saved bindings and five
headings; the graphical control checks actual terrain uploads. Exact replacement
build and rendered acceptance are recorded in OWNED_KABUTO.md.

The earned first Ripper hit now completes its bounded CPU/runtime path: actual
strength50/limit40, death mode94, shared impact/death-context/audio requests,
independent one-shot world score40 and unchanged objective counter0. Two fresh
menu-owned entries pass the contact, 241 post-hit samples, real corpse callbacks until expiry, released continuation and clean
retirement/re-entry. The callback reuses common Ripper services with the actual
state1 source, not a Mecc projectile or supplied completed AI. Native controls
retain their supplied effect/callback boundaries; see OWNED_KABUTO.md.
Corpse perception, animation and world finalization now use the shared services;
the native hidden-body flag remains intact. The branch now includes main 3c8d51ec
shared pieces, spray, emission and geometry cleanup; the installed two-entry
contact requires actual child geometry. GPU combat feedback, further ordinary
attack profiles and individual corpse retirement remain open.
Next connect and inspect the actual death-effect feedback and remaining
ordinary attack profiles, then validate real controls before enabling combat.
Marked mission completion, capture, feeding and growth remain open. The existing
graphical movement build and download receipt are unchanged.

The earlier source checkpoint retains the parsed mission counter independently of an
unavailable predicate program, then obtains the actual persistent process
guards and shared owned-actor hit route. Missing/foreign counter and configuration
owners refuse lazily at the reached contact. The source declaration's marked
class1207/state61 owner is distinct from the real unmarked Ripper struck by the
pilot; neither a Ripper hit nor mesh removal supplies its mission credit.
That checkpoint preceded actual Ripper damage/blood/audio/death and the
wrapper accounting described above. Ordinary attack remains disabled; this does not
replace the graphical movement build or published preview receipt.

The earlier basic-action dependency targeted the ordinary mission's
real Ripper. Its source-only CPU wiring advanced the retained contact
through the hit helper and three actual shared impact families, then refuses
the missing common wrapper/recipient. Two fresh entries preserve the real target,
all completed effects and replay quarantine with clean whole-scope retirement.
The helper has a 140-case original offline comparison. Its material dependency
is a descriptor lookup without playback in this acquired PC profile, not a
missing positional-audio acknowledgment. Bind the real wrapper context, Ripper
health/blood/audio/death and accounting before enabling ordinary attacks; reuse
the common services rather than the Mecc pistol owner. See OWNED_KABUTO.md for
the CPU boundaries. The graphical movement receipt/download below is unchanged.

Latest combined source `697fd8bc` also retains main `7784017c` state0 projectile
contacts. Its exact build repeats both graphical Kabuto movement/camera/jump/
recovery/release entries with clean intervening retirement. Seven normal-menu
Kabuto controls and six shared installed checks pass alongside 1,166 portable
tests and strict Clippy. The preceding full seventeen-Kabuto receipt below is
kept separate from this NPC-only update. OWNED_KABUTO.md pins both builds and
the current inspected source capture; sustained Windows input and full native
admission remain unverified, ordinary attack remains disabled.

Combined source `0035ccd9` includes current main `81f8040c`, preserving its NPC
path and declared-house-contact services. Exact-build supplied-input graphical
Kabuto movement/mouse-camera/standing-and-running-jump/recovery/release and fresh
entry pass twice. Seventeen installed Kabuto and four shared Mecc/Delphi/NPC/
house controls pass, alongside 1,165 portable tests, strict Clippy and 45 Python
checks. OWNED_KABUTO.md pins the receipt and inspected recovery capture. Keep
sustained Windows input, native initialization, combat/feed/growth and the
existing separate download boundaries explicit. The first-hit and unsupported
wrapped-caller refusals remain required; no attack is enabled by this merge.

Current owner-facing delivery remains Kabuto movement/camera/jump through the
common menu with the supplied installation. The source adapter now retains a
brief configured jump press across zero-step updates, without repeating it on
substeps; focus/menu loss cancels it. A rebound-key regression covers this host
input gap. Fresh real Windows menu selection, opening skip, visible Kabuto,
mouse-camera interaction and menu return succeed on movement build `866f4ccd`.
Short key taps do not establish sustained Windows walking or jump/landing.
Retain the separate supplied-input graphical evidence and slow-opening/scenery/
body-framing limitations. Do not divert this delivery into unrelated native work.

The receipt-checked `tools/play_kabuto.ps1` source launcher takes a build folder,
user-supplied installation and separate profile. It opens the common menu with
muted audio and no inherited diagnostic input/replay flags. BUILD.md documents
the exact Kabuto mission route and configured movement/mouse/jump controls.
This launch aid does not upgrade the existing rendered supplied-input evidence
to Windows-device acceptance or change the published preview.

Earlier attack frontier, before the range-decision extension: after actual
menu-owned navigation accepts its real
Ripper, a button4 request at source frame1856 reaches the required Flag8 action
continuation. Two fresh entries preserve that refusal, completed prefix effects,
quarantined replay and full scope retirement without inventing a completed frame.
The flagged policy now correctly consumes the raw query identity, separately
from visual acceptance. A second two-entry control reaches the same explicit
requirement at frame823 with a genuine raw target and no accepted target or
selection indication; the former accepted-only adapter incorrectly suppressed it.
The ordered attack-range selector and sample arithmetic are now ported as CPU
dependencies, reusing the shared matrix transform: 256 complete original-PC
sample comparisons and 32 full selectors agree, including 2,144 ordered sample
inputs. These controls supply already-retained nodes, affine/motion/bounds fields
and math context; they do not prove ANM cache production or delivered attacks.

The actual Flag8 prefix now draws its side mask from the existing executable
gameplay stream and invokes that selector with the source actor's shared retained
ANM cache/epoch, current affine/velocity, target finalization/model rates and the
common current-pose bounds producer. The raw-only and accepted-target controls
each pass both fresh entries through this prefix without supplied masks, targets,
poses or rates. That prefix's former `Flag8RangeDecision` boundary is now
extended through the actual local-resource dimensions, wide threshold and typed
target/action stores. Raw-only and visually accepted requests outside melee
range complete normally, then release ten frames and retire cleanly. A held
request with closer movement selects its real definition39/clip114 at frame2052
on both fresh entries, commits the ANM and retains the actual target. The next
tick explicitly refuses the still-unported following caller with target
relationships; replay preserves its completed effects and stays quarantined.
Three supplied-command CPU/ECS controls establish these paths, not GPU pixels,
Windows input, a successful hit or delivered combat. The parent threshold and
side flags separately agree with 384 original-PC contexts on supplied bounds,
selector outputs and scratch, including primary/animation resource selection.
The installed ANM control checks 61 nodes, unchanged epochs and 55 changed-epoch
matrices; 1,024 varied-seed original-PC mask-prefix contexts match. TLS state is
supplied in that native control; complete CRT startup is not established.

The reached following caller's pending-target sampler is now connected to the
actual retained target, ANM clocks, shared cache/epoch, fields and world bounds.
Both fresh close-attack controls reach the explicit missing hit-consumer boundary
at frame2123, after the real frame2052 selection. One hundred complete original-PC
calls agree with 881 ordered samples and 33 triggers on supplied retained cache-
hit nodes/fields. This is a CPU/ECS dependency, not ordinary attack availability.

The normal selected-animation hit consumer and ordinary wrapped idle join above
supersede those earlier first-hit/refusal endpoints. Next connect and validate
rendered attack feedback and the remaining ordinary combo/recipient consumers
before enabling the mouse action. The existing typed charge target remains
authoritative, including its reaction-class reader; normalized pointer storage
must not make it appear absent. Keep remaining relationship/capture refusals
until their actual consumers are acquired. Local resource dimensions stay separate from
world sample bounds. Preserve same-epoch cache reuse; never
substitute missing nodes, fresh poses or default actor velocities. Other target
families without owned finalization/motion remain explicit boundaries. Ordinary
attack input remains disabled and the full gameplay objective stays open.

Current movement dependency: actual menu-owned Rippers exposed an incorrect
target adapter (actor class/personality were used in place of state/category).
The adapter now shares the existing acquired predicate and consumes the actual
state and category fields. Two fresh entries each check 268 roster decisions;
twelve eligible actors distinguish the corrected mapping. The raw-target
feedback transform uses the shared matrix product and agrees with eighteen
complete original-PC calls. The actual selection-indication store and the
constructor-owned final-effect scalar restart are connected in source order.

Two installed menu-owned controls now complete 3,600 source-command navigation
frames each, including 2,779 raw-target frames and 1,746 accepted-target frames,
with current body/camera, clean resource release and fresh re-entry. No target,
pose, hit or action is supplied. This is CPU/ECS integration, not a rendered
encounter, Windows-device or combat result. Physical target flags and target
families without acquired common environment geometry remain explicit barriers;
native indication-reset/widget rendering is separate from the acquired store.

Current intermediate attack dependency: the Kabuto branch now consumes the
actual read-only target-eligibility predicate and the unmatched flagged path.
Twenty-six complete original-PC predicate calls agree with Rust; eight original
caller paths reach the common animation policy through the actual null-target
callee. These controls supply headers/relationships/metadata and establish no
live hit or native initialization. Attribution remains unknown. The later
menu-owned navigation control above separately exercises actual query targets.

The installed source driver now completes 360 held/released/repeated attack
request frames without inventing a target. The former frame21 Flag8 refusal is
superseded for this unmatched path. Eligible targets and nonzero special links
still refuse their actual missing action/range/relationship consumers. Ordinary
attack input stays disabled: this is not delivered combat or a new preview.
Next connect positive target selection to its real animation/range producer,
then impacts/damage in the common menu runtime; keep the existing main movement,
camera and jump delivery usable independently. No selected target, action or hit
may be supplied merely to claim ordinary availability.

Current combined runtime `b21a505` connects configured movement (default WASD),
mouse camera and `InpKbJump` (default Left Alt) through the normal partial-opening
menu path. Two exact-build rendered sessions pass standing then running jump,
physical airborne motion, natural ground return, landing impact creation,
recovery and released movement. Intervening menu cleanup leaves zero entities,
zero audio assets and no pending audio; the second ticket re-enters successfully.
OWNED_KABUTO.md pins the build and scope. The diagnostic supplies key/mouse
resources and offscreen focus. Windows input remains unverified after the fresh
automation helper again failed twice before input; do not promote that boundary.
No new downloadable preview is implied by the source milestone.

Next ordinary acceptance: real Windows movement/camera/jump, release, menu and
re-entry on the identified build, followed by attack/capture/feeding/growth in
player-visible order. Preserve actual terrain/collision and shared providers,
native/campaign admission refusals and the remaining initialization/fidelity work.
Keep the rendered source controller available independently of those open tasks.

The request reuses the actual common terrain owner and preceding camera;
selection and frame receipts preserve the real directed route without inventing
charge/policy/selector completion. Original-PC controls separately cover request
order, destination decisions, animation crossing, physical launch and recovery.
Prototype PS2 attribution remains unknown. No forced clip, upward impulse,
default ground plane or synthetic readiness substitutes for these producers.

Current combined source includes main `a6cb658`, preserving its Ripper objective
and combat work. The exact `2763ed5` build now passes two menu-owned input-
resource movement/camera sessions, cancellation and fresh entry, with a final
inspected common-renderer image. See OWNED_KABUTO.md for the receipt and controls.
The source controller is reached from the existing partial opening path; native
Ready and campaign admission are not supplied. Windows device interaction is
still unverified after the activation helper failed twice. Keep that next check
explicit, alongside native initialization and the remaining basic character
actions. The full Kabuto goal stays active; no new downloadable preview is made.

Combined validation: 1,139 portable Rust tests, 321 external controls ignored,
nine installed Kabuto App controls, four component-frame controls and the four
shared NPC-render/Delphi-entry/Mecc-pub regressions pass. Strict Clippy and the
45 Python/dashboard checks pass; source tests do not establish native fidelity.

Earlier source movement checkpoint `432890d` passes 900 supplied idle/walk-turn/
released cycles in the real common renderer. Inspected cold/moved images show
Kabuto and its following source camera; 16 real muted sinks start with no false
owner cancellation or audio backlog failure. The gallery pins those display
copies. This is supplied-input graphical evidence, not Windows input acceptance.

Correct actual per-frame position history supersedes the earlier inflated walk
cadence: 900 flat forward cycles now produce 15 foot projections and no positive
impact family. Positive renderer-family checks use an explicit CPU birth fixture
through the same actual mission factory, then real callbacks and retirement.
Earlier counts are retained only as a diagnosed failure, not live cadence proof.

Historical source `c4c7d8f` first connected the menu's saved-map movement and
camera separately from native/campaign admission. The current validated combined
jump delivery above supersedes its pending integration status. All four native
Pending requirements remain, with attack/feeding/growth and full fidelity open.

An earlier combined checkpoint used main `50e6af0` on its own branch, preserving the current
Ripper/building work and the pinned .12.04.1 preview. The bounded Kabuto controls
and Mecc pub/Delphi entry regressions pass again on that combined source; this is
not a merge back to main, a new preview or ordinary input/GPU acceptance.

Combined validation passes 1,133 portable Rust tests (313 ignored), strict
workspace Clippy, 45 Python tests, eight installed Kabuto App controls and the
ordinary Mecc pub/Delphi entry regressions. Retain the main failure/retry work;
this Kabuto checkpoint does not replace its graphical acceptance or build.


The mission owner now retains the ordered source driver, real slow-area inputs,
shared mission RNG/animation epochs and current body/camera results. Ordinary
keyboard/mouse scheduling reads the saved Kabuto movement map and mouse settings;
it remains behind the actual gameplay/film/menu gates and supplies no Ready event.
The common snapshot renderer refreshes deformation and the current entry camera;
this new dynamic rendering path has not yet been visually validated.

Bounded installed controls run twenty supplied forward-input source cycles on
the common menu-owned actor, retire its registration/material at a completed
frame, and enter a fresh mission owner. They also retain the first step sound
request before refusing an unavailable footprint renderer. The original-PC step
frame builder agrees with 256 finite supplied matrix cases; its graphics endpoints
are recording providers, not device/world-rendering proof. The actual registered
footprint image decodes and projects through the shared static terrain consumer.

The following no-target caller policy now resolves the real held-reference exit
before selection/commit and frame completion. It matches 1,024 bounded original-PC
controls, including unchanged caller words and direct-commit versus gate exits.
The common menu owner completes twenty idle cycles, four supplied turn/look/walk
cycles and twenty released-input cycles, then retires and enters a fresh owner;
this bounded 44-cycle sequence passes on both tickets. The replay guard preserves
the earned idle-frame receipt. These are source controls, not OS input or GPU proof.

The current source checkpoint resolves actual contact-impact creation through
the owning Session during ANM, without a deferred-success queue. One center and
six children use their registered state63 resources and typed parent links;
their bounded source birth agrees with the complete original resource-backed
caller. The growth-fit kernel matches 64 original controls and the callback's
scalar/mark decisions match 96 controls with supplied clock/mark endpoints.

Historical superseded control: the earlier 900-cycle walk used stale spawn
position history, inflating model rates, projections and impact births. Its old
counts are not valid ordinary-walk cadence evidence. Common list-order callbacks, real source-area
clocks, ANM/shared epoch and guarded children-first retirement are connected.
A fifty-frame original-PC control agrees on callback/ANM/affine state and expiry;
its host traversal/history and no-area clock are supplied. A separate source
negative control protects the whole family while an outside owner refers to it.
The earlier frame275 creation refusal is resolved; its failed receipt is retained.
These are source actors and CPU assets, not an ordinary input/rendered session.

The former idle refusal at cycle 237 is resolved through the actual following
caller and mission-owned random, sound and static-terrain services. Sixteen PC
caller controls match local state and ordered service requests with supplied
endpoints; five actual post-orientation prefix controls match the retained
forward vector. No helper-name, native RNG/audio interleaving or readiness follows.
The installed driver completes 1,200 idle cycles. The common menu owner completes
400 idle/400 turn-look-walk/400 released cycles, retires, and repeats on a fresh
ticket. Both source sequences pass with current body/camera and released draw
assets; these are supplied CPU controls, not graphical/hardware acceptance.

The earlier source checkpoint connects actual installed footprint texture, Bevy
mesh/material assets and static terrain projection to the existing owner. The
contact continuation reads current animation model rates, reference matrices and
the owner's size gain instead of a supplied constant. Its positive-mode kernel
matches 256 original-PC controls with supplied ground/impact endpoints.

A longer installed source control completes 274 supplied forward-input cycles
with current body/camera and 121 projection submissions. Cycle 275 requires real
contact impact creation and is refused, retaining its prefix and quarantining
replay. Owned projection assets are released after the control. This is CPU asset
evidence only: the current-frame diagnostic batch does not establish the native
retained queue, fading, device output or ordinary controls. The failed initial
600-cycle attempt remains private evidence of this boundary.

The source body consumer now reuses immutable model/texture assets instead of
reparsing them each fixed step. It remains scoped to the real actor/class/spec
and resource context; foreign/replaced ownership refuses, while pose/normal/
matrix outputs agree with fresh source loads. This addresses a frame-budget
dependency for the common renderer, not hardware acceptance or initializer
readiness. Actual current deformation and camera ownership are unchanged.

The current impact draw consumer now connects class671/672 to the common mission
renderer using current source ANM vertices, affine, camera personality and fade.
It requires the finished current callback and rejects foreign/stale contexts;
its cached geometry retains exact specification ownership. The 900-cycle source
walk checks current draws and camera-facing separation. Two menu-owned tickets
each pass 1,200 supplied cycles plus ten further released cycles through actual
shared renderer assets, including current mesh/material updates, expiry and
complete asset release. This is CPU/ECS integration, not GPU/input acceptance.
The child specification modifier remains retained with its native meaning open.

**Next ordinary blocker:** actual projection submission/material/device and
initializer consumers plus graphical validation. Submission lifetime remains
unverified; a retained queue is a hypothesis, not an established requirement.
Reuse the common current ANM/model/camera and renderer services; do not make a
separate character executable or force Ready. Then validate menu -> mission,
hardware walk/look/release, pause, return
and re-entry on an exact common build. Unsupported special-action/target paths
remain open. All four native initializer requirements stay pending; no new
playable preview or fidelity is claimed.

## Kabuto ordinary entry ownership - 4 December 2026

The common mission completion path now gives its actual Kabuto owner a scoped
geometry registry and generated CPU texture using the mission random stream.
Entry polling cannot replay draws or failed setup. Cold cancellation executes
its registered cleanup before the shared Session release; a new ticket receives
fresh resources. This does not acknowledge GPU material routing or native reset.

Ordinary entry also requests its external Kabuto camera profile, retains the
shared camera lifecycle and runs the existing floor/chase/mesh kernel against
the loaded terrain and common declared static mesh cohort. Unknown mesh families
are reported as omissions; complete native/live camera collision is unverified.
The camera command and motion prefix now read and publish the same owned look
angle, so the first input cannot replace the view command with a cold snapshot.
F7 keeps its separate diagnostic context. No new prototype identity is confirmed.

**First remaining playable blocker:** connect the actual ordinary Kabuto input,
physical/animation frame driver and its required world services to the common
player schedule, then publish current body/camera results through the renderer.
Device material routing and initializer consumers remain open. Admission still
refuses; no movement preview, gameplay, native fidelity or new download is claimed.
Validate continuous held controls, release, camera, contact, cancellation and fresh
entry before declaring this owner request delivered. Attack/feed/growth follow.

## Kabuto startup dependency - 21 November 2026

Kabuto lane follow-up, 21 November 2026: common mission preparation now supplies
the acquired external animation definitions to its cold factory. The actual
menu/spawn control checks 62 entries/61 resolved nodes, exact specification
ownership, release and a fresh cache on re-entry. Missing metadata retains the
actor identity and an explicit blocker. This is an intermediate startup
dependency, not new playable controls. Next on Kabuto's ordinary path: live
animation/input/physical frame ownership and camera/startup admission; all four
initializer requirements remain pending. Attack/feed/growth follow basic movement.

The body-buffer dependency now consumes Kabuto's completed ANM epoch into shared
body position/normal buffers, with explicit stale/failure/retirement guards and
separate Delphi provenance. Installed independent-context controls are CPU
evidence; the common App does not yet call this path. Ordinary App frame scheduling
and real world/camera/context producers remain required.
Do not transplant fixture marker resets into the controller. A continuous native
control retained its first graphics-resource refusal before a grounded walking
loop was established; no procedural-material identity is assigned from that
failure alone.

The completed resource phase now owns its caller-local checkpoint, and the
retained-reference filter can return the actual consumed clock word for that
same owner's handoff. Separate native/source controls cover these components;
the enclosing frame and ordinary App producer/consumer order remain unfinished.
The checkpoint now feeds the acquired query/reaction/action chain below; it
must not be passed directly to the selector to bypass those ordered phases.

The owned query stage now composes ordered Session candidates, the retained-target
filter and the actual consumed caller clock. Target identities and scalar storage
have one canonical owner, with current factory/frame/lifetime guards and retained
prefix effects on refusal. Five installed controls cover success, late failure,
removal, replacement Session and callback mutation; the refactored filter retains
its separate 512-case native comparison. Ray/bounds/clock/geometry and publication
services are still required producers, supplied explicitly by these CPU controls.
The final-effect feedback now consumes the completed owned query and its retained
clock, updating the real final effect's scalar, flags and transform/position.
Its transform producer is required, not a successful default. A separate native
control covers the caller arithmetic and supplied transform boundary; it does
not acquire that transform helper's body or a live renderer.
The owned query continuation now binds scalar/mode publication, the existing
animation/effect transition and geometry-header projection on that same frame.
It consumes the actual command packet, raw global interval, current contacts,
model/affine state and existing ANM contexts/RNG/stamp. Cold header state has its
acquired constructor producer. Notifications observe published actor state;
projection inputs remain required and lazy. A nonzero resulting mode requests
the primary tail instead of admitting ordinary reaction/locomotion work.
Three installed supplied-context controls cover the ordinary mode, selected
camera projection and late refusal; separate native mode/header comparisons
remain component evidence. The common reaction caller now consumes those real
owner/frame outputs and retained resource decision/caller values. It preserves
flag-history stores, directed queued-selection/tail exits, sound/notification
alias ordering and the conditional object-clock cooldown/rate update. Held,
global-request, special action/clip/definition-event and flagged-target bodies
remain explicit required continuations; missing producers are never defaults.
The resource-driven action prefix now consumes that completed reaction and the
retained resource charge/previous selection. The previous selection is distinct
from the earlier animation clip. Required status/RNG/target-marker providers
observe published caller/actor state; missing providers or cold definitions
refuse, retain prefix effects and quarantine replay. Owned action stores refresh
the physical cache; the selected-target relationship stays typed. Flagged-policy,
animation-policy and check-selection results still require actual consumers.
The bounded following policy now consumes actual motion/contact scalars and
retained original flags/clip/selection, with required sound/notification ordering.
It admits the existing locomotion selector or resolves a real directed selection
through the shared gate without marking an unexecuted selector complete. Installed
controls connect both admitted locomotion and resource-action selection to the
existing zero-second ANM commit; late refusal preserves provider effects.
Special flagged/clip/recovery/action/definition-event bodies remain explicit
requirements. `Factory::complete_frame` now requires the actual same-frame
ordinary admission, selector-or-directed-gate and ANM receipts, runs the required
tail services and seals the actual animation epoch. A later history entry is
earned by that completed component frame. Frame-number guards retain previous
receipts, query targets, geometry, payload, motion/contact and links; no fixture
marker resets are transplanted. Installed controls cover the two admitted routes,
late tail refusal and the next real motion/contact entry with retained state.
These are not a complete second frame or ordinary gameplay controls.
Next: bind actual App world/input/camera services, initializer/startup consumers
and complete continuous frame scheduling. Stable supplied contexts are
not real-input availability. No complete reaction/primary is claimed.
This does not advance startup gates or make Kabuto playable.

## Source naming and continuation requirement

Owner clarification, 11 November 2026: contributors familiar with prototype PS2
symbols must be able to find related work in this project. The central method's
source-name rule and `docs/SYMBOL_NAVIGATION.md` now apply to new work and services
revisited on touch. Keep recovered names searchable in source, retain old aliases
and distinguish confirmed identities from probable/unknown navigation candidates.
Initial coverage includes seven Vimp names and the two previously confirmed
camera service identities; .11.4 adds the selected meat-collection search routes. Naming does not establish gameplay delivery; the
separately validated ordinary integration and publication are recorded below.

## Active objective - ordinary buildings, collision and damage reactions

Preview .14.2 delivers class101 palm destruction and checks the complete admitted
Starving/The Wife/RoadHome chains, including actual carried-wife return, natural
completion film and next ordinary Mecc. Normal weapon/physical/effect/audio owners
need no feature script. Its strict rendered class101 route observes fourteen
retired static parts, complete source wood expiry and fresh independent stump
contacts; two live-effect cancellation/fresh-entry cycles pass cleanup. Both
barracks and selected menu/cinematic regressions pass on the same receipt.
Separate Windows menu/entry/skip/view/fire/return/fresh-entry checks are bounded;
sustained held input and aimed tree destruction remain separate acceptance.

Earlier supplied-pilot cliff overshoot was intentionally interrupted after twenty
actual meat pickups, with its failing report retained. The fixture releases escape
boost when movement resumes; normal fuel, physics and mission predicates are
unchanged. Earlier failed routes and source-world refusals remain documented in
BUILDINGS.md/private evidence. Read PREVIEW_NOTES.md for exact source/hash/scopes.

Remaining requirements include eleven unresolved class101 auxiliary links, live
tree wind/collision alignment, state27 canopy/other vegetation, generic platform
footprints, full named actor initialization, restricted weapon/callback variants,
building objective death-credit and full campaign/native fidelity. The acquired
collision-only projection retains real bridge meshes and unresolved candidates;
it grants no fabricated actor constructor or successful empty footprint query.
Continue native work from prototype PS2 names under RECONSTRUCTION_METHOD.md.

The next source continuation retains both class usage words in the actor
configuration and collision projection through one shared reader. The newly
acquired class686 record changes only its secondary mask. Seven original-PC
preservation/cursor controls and the actual class686 cold constructor expose and
then resolve the earlier lost scalar; the corrected projected comparison matches
73 words. This is a source-only dependency, not another preview or ordinary
class686 admission. Its constructor/frame guards remain intact. Story4 mission2
declares this barracks; its projectile mesh now prepares while its player mesh
and canonical damage/effect owner still require integration.

Preview .21.1 delivers the early-map pub53 current body/player/projectile/render
consumers. Ordinary contact and three callbackless pistol hits pass on its common
executable, followed by two distinct-ticket contact/hit/cancel/fresh-entry cycles.
The same receipt rechecks admitted palms/stumps, both barracks, their effects and
cleanup, Starving/The Wife/RoadHome natural progression and selected menu/film
regressions. These use supplied ordinary commands; interrupted Windows inspection
provides no completed held-input or OS-aimed destruction acceptance for this build.

The original pub constructor/primary controls, dirty fresh histories, current
mesh selector and platform-query role findings remain acquisition evidence in
BUILDINGS.md. A new ELF lookup rechecks literal barracks names directly against
all 4,769 prototype PS2 functions; names and CSV demangling remain separate,
unknown navigation routes. No new PC/prototype PS2 attribution is confirmed.

Preview .12.04.1 delivers the declared class686 Story4 mission2 barracks.
The same receipt passes ordinary floor support, 84 pistol hits, source health
stages, actual muted audio, retirement and all 60 effects expired. Two live-effect
cancellation/fresh-entry cycles release all old entities and draw owners.
Preserve the independent PC/prototype PS2 lookup, aliases and unknown attribution.

Remaining ordinary building work includes class834 and other excluded families,
generic platform footprints, restricted callbacks and objective credit. Barracks
later spawning/AI and NPC projectile impacts require their actual producers and
consumers. The state27 canopy has no declared player/projectile role; configured
health alone never establishes destructibility. Follow RECONSTRUCTION_METHOD.md
before further native analysis and keep detailed corpus evidence private.

Owner feedback delivered in preview .14.1: normal pistol hits destroy admitted
class102 palms, hide their exact foliage owner, play the source wood burst/sound
and leave a separately colliding/projectile/damageable class664 stump. Rendered
supplied ordinary commands observe seventeen births/seventeen retirements and
fresh stump contacts after expiry; installed controls separately cover nine
further accepted damage12 hits retiring its health100 without a second burst.
Collision uses the acquired initial idle pose; live wind/collision alignment,
other tree families and heavy-actor felling remain open. Do not declare all
vegetation destructible or assign house health-animation stages to a palm.

In preview .14.1 the carried RoadHome return satisfied its real counter, played
its source film to its natural end and entered High Village with the ordinary Mecc. Fresh
empty-opening admission, canonical detached splash/fade and exact opaque
barracks command7 metadata were connected. That strict combined report remained
failed on High Village Ripper AI's unacquired platform cold command46; separate
core-chain acceptance did not waive that dependency or certify the next mission.
Preview .14.2's strict selected return/next-player report passes after the bounded
collision acquisition. Generic footprints and full named construction remain open;
High Village mission completion is still uncertified.
Acquired barracks damage/effects are included in this same build. Ripper effects bind the current ordinary solid
meshes after canonical initialization/damage while cached platforms keep exact
guards. Unsupported declared projectile hits retain only that shot and do not
acknowledge damage or stop independent AI. Preserve the
previous failed receipts and distinct .13.3 NPC delivery. See BUILDINGS.md,
MISSION_PROGRESSION.md and PREVIEW_NOTES.md for evidence and remaining limits.

Owner direction, 12 November 2026: connect the buildings already drawn on maps
to player/projectile collisions, hitboxes and source damage reactions. Preserve
indestructible cases, successive damage states, disappearance/replacement,
explosions, particles and sounds according to each acquired family. Work alone
in the integration worktree, starting native work from prototype PS2 names.
First bounded delivery: preview .12.3 connects ordinary state61 houses/walls
and admitted unrestricted, nonreplacement state101 scenery to normal pistol hits,
source health stages, individual GPU meshes, independent collision roles,
captured bursts/positional sounds and terminal retirement. Projectile-only
eligibility does not imply a physical player footprint. The exact executable
passes house contact/28-shot/124-body expiry, small-tower contact/five-shot/29-body
expiry, fence three-shot/17-body expiry, two live-effect cancellation/fresh-entry
cycles, both mission chains and common Mecc/landing regressions. Actual Windows
checks cover entry/skip/view/brief mapped-key and default-mouse fire, clean returns
and re-entry; full OS-aimed destruction remains unverified. See BUILDINGS.md and
PREVIEW_NOTES.md for receipts, partial FX policy and exact limits.

Second bounded delivery: preview .13.1 adds independently acquired physical-player
mesh admission for entrances, columns and fences, retaining separate generic
actor and projectile roles. The static-shadow header dependency preserves the
entrance's registered texture identity and shared copies. Story2 prepares 64
player / 31 generic environment / 65 projectile meshes and 57 damage owners
across 16 classes. Actual narrow contact, source damage, draw, muted sinks and
expiry pass on entrance, house, fence and small tower, with both mission chains,
common Mecc/landing, two live-effect cleanup cycles and separate short Windows
input acceptance. No shadow drawing, generic platform or native fidelity follows.

Third bounded delivery: preview .13.2 adds the ordinary guard tower's source
mixed effect graph and independent replacement. RoadHome's actual authored start
reaches class1050 using normal movement/look/jet/fire: seven shots reach its first
stage; thirty destroy it. Five rigid debris pieces render, source descendants
total 85 births/85 retirements, positional audio uses the actual muted sink and
the replacement base1127 retains its own player mesh with 24 fresh contacts after
effect expiry. It inherits no old projectile/generic role. Two live destruction/
cancellation/fresh-entry cycles release ticket/effect/GPU owners. Story2 prepares
65 player /31 environment /65 projectile meshes and 59 damage owners/18 classes.
The source state0 table also keeps unchanged geometry after three actual hits.

The same executable passes previous entrance/house/fence/small-tower reactions,
both mission chains, common Mecc/landing and menu/cinematic regressions. Actual
Windows checks are separately scoped in PREVIEW_NOTES.md; supplied ordinary
commands do not establish OS-aimed destruction or native visual/audio fidelity.
Earlier blocked direct routes and missing-camera attempts remain failed history.
The shared rigid draw now uses the actual ordinary mission environment eye/LOD.

Remaining work, in player-impact order:

1. Extend player collision/damage coverage beyond the admitted building profiles;
   acquire missing live pose/cache/state providers without inventing footprints.
   The read-only catalogue audit now covers all 56 nonempty contexts of the
   inspected installation (246 classes including nonbuildings), beyond the
   original five-scene sample. Selected cold declaration gaps are pub53/state7,
   drop-off834/state74 projectile admission and barracks686/state98. These are
   acquisition candidates, not verified runtime behavior. Keep raw tables private
   and the distinction between declared/prepared/rendered/damage-admitted in
   BUILDINGS.md; no initial state83 declaration was found in this sample, which
   says nothing about dynamic creation or other installations.
2. Extend replacement and nested effects beyond the acquired 1127/1129 constructor
   profiles and rendered 1050 ->1127 acceptance. Preserve actual role/health/
   history ownership, complete cleanup and distinct source programs.
3. Acquire restricted/special scenery and remaining base-building callbacks
   beyond the admitted state98 barracks, preserving weapon gates and authored
   indestructible cases, including the separate states74/83 profiles.
   The next visible state98 family is The Wife's two barracks. Their source
   shot path wakes the building, alerts nearby actors, selects its own hit/death
   sounds and explosion family, then performs its conditional mission requests
   and retirement. Preserve the source selector's initialization/remapping.
   Its immediate debris variant now retains its context mode and literal zero
   positional frame in the shared consumer. Original full-graph births/RNG and
   the selected ground-retirement/rebound trajectories match Rust; all three
   installed graphs pass supplied-flat-terrain preparation. Descendant activation
   and fading submissions now pass the three complete app graphs (60/60/123
   births and retirements); shader uniforms/blend updates have separate asset
   controls. The hit/alert decision kernels match 69 original contexts, including
   actual horizontal distance and distinct Reaperman/Ripper edge/target rules.
   The Wife's six declared class215/state51 actors and both barracks now have
   acquired cold constructors/identities/list membership; the cursor-only class
   record and native copy/payload controls precede this admission. Their typed
   alert consumers preserve separate AI/frame readiness and actual list order.
   Complete named quality/distance selection, graphical/audio acceptance
   and ordinary alert admission before admitting
   ordinary damage. Existing tower geometry or the Vimp-specific effect route
   does not establish whole barracks acceptance. See BUILDINGS.md.
   Typed alert consumers now retain targets over the actual constructor list,
   preserve existing Ripper targets and replace eligible team targets. Installed
   The Wife supplied-request controls pass without modifying pointer bytes or
   acknowledging AI frames. Bind the real shooter/player, radius globals and
   complete source-eligible admission at the ordinary shot owner; the current
   continuation now binds these through canonical mission identities.
   Initial source selector/stock/channel setup now belongs to each canonical
   barracks owner and runs at ordinary-control entry, with its object-owned
   audio request routed through the common actor backend. Seventy-two original
   initial controls include the real final health-animation helper. This is
   implemented but awaits ordinary rendered/device acceptance; later spawning/AI
   remains separate. The ordinary shot/health/geometry/alert/effect/retirement
   adapters now compose in an installed normal-runtime control with supplied
   impacts: twenty mini /sixteen Ripper hits at 25 damage, source Lite/full
   selection, real audio resource presence/absence and 127 effect births/retirements.
   The first rendered ordinary Ripper-barracks controls now pass real player
   contact, nine-shot first stage and 34-shot destruction, hidden old parts,
   independent debris/smoke drawing and the declared muted audio sink on one
   executable. See BUILDINGS.md for the exact source/hash and retained failed
   routes. Separate rendered expiry controls now observe 123/123 Ripper and
   60/60 mini-barracks effect births/retirements, with zero active effects. The
   mini barracks passes contact, eleven-shot first stage and 42-shot destruction,
   hidden old parts, distinct debris/smoke and declared muted sound sinks. All
   six phase captures were inspected. Complete combined regressions, live
   cancellation/fresh-entry cleanup and separate Windows acceptance before
   publication; later spawning/AI and mission-death credit remain unbound.
   Source-marked mission-death credit remains unbound and is not fabricated.
4. Bind actual building mission-death producers with their native global mode,
   counter and response rules; do not infer credit from a model or health word.
5. Acquire generic radial/Raster3 platform owners and broader effects-world
   scheduling, contacts and audio; retain the explicit partial preview policies.
6. Extend exact-executable graphical and Windows acceptance to each new family
   and publish coherent main/preview/dashboard milestones with precise limits.

Every native continuation starts with literal prototype PS2 lookup and pinned
binary identities. New guard allocation/copy/placement/bounds/effect names remain
unknown PC-to-PS2 attributions. Independent original-PC comparisons cover bounded
source decisions, callbacks and explicitly supplied services, not complete native
world execution. See BUILDINGS.md for acquisition history and failed controls.
The buried class511 door remains a failed shooting diagnostic, not a palisade
acceptance. The complete building objective and whole-game scope remain active.

## Delivered milestone - The Wife rescue and completion-film continuation

Owner direction, 12 November 2026: make the ordinary The Wife rescue playable
through its source completion cinematic and the next mission, then publish
matching main, Windows preview and dashboard. Work alone in the integration
worktree. The .12.2 acceptance below extends the .12.1 Starving baseline; the
earlier preview's next-entry acceptance alone did not complete The Wife.

1. Begin native work with prototype PS2 lookups and exact PC/prototype identities.
   Independently verify the authored proximity condition and completion lifecycle.
   The selected record declares one stationary mark1 destination and a separate
   completion film; a moving rescue actor must not be invented from that mark.
2. Acquire the cinematic's actual rescue/attachment and continuation effects.
   The next source mission is The Road Home (`2b_2_returnwife`). It declares
   a class216/state18/selector3 wife close to the selected player start, rather
   than a PlayerChild12 passenger. Connect the real proximity/pickup path for
   this actor; do not fabricate a passenger or transfer the cinematic clone.
3. Extend the common campaign film/condition/transition owner using source records.
   Require real rendering/audio/source end, cancellation and retirement. Preserve
   the .12.1 Starving chain and unsupported predicates as explicit prerequisites.
4. Validate the complete normal-menu rescue/film/next-player path on one receipt,
   plus cleanup/re-entry, common regressions and separate Windows input checks.
   Publish only the technically reviewed package and matching captures; verify
   anonymous downloads, main CI and actual served Pages. Follow the central
   method in docs/MISSION_PROGRESSION.md rather than duplicating its contracts.

Private native research and raw mission/film inputs remain outside Git. A symbol
name, CPU result or replay-only completion-film capture is not mission delivery.

Earlier dependency evidence, distinct from the later whole-chain acceptance: the common completion-film owner now
prepares asynchronously and keeps the original gameplay admission. A receipt
distinguishes a natural source end from a real user skip, and cannot reuse the
opening film's terminal or bare cleanup. The installed six-director completion
preparation now admits all six directors through complete canonical effect
profiles, actual class-zero cinematic supports, prepared root/descendant geometry
and the real declared collision world. Missing world or geometry still refuses
admission. Supplied source-event controls cover the mixed blood/shotgun family;
two earlier offscreen completion replays reached the final animation end with
drained voices, visible canonical draws and scope/GPU-asset cleanup. Their
inspection fallback did not establish whole-film effect settlement. The later
ordinary candidate exposed the fifty-reached/fifty-one-declared barrier resolved
by the common source-prefix contract. These earlier controls remain separate
from the later .12.2 ordinary rescue/pickup and Windows acceptance below.

Delivered in preview .12.2, runtime source `fccb0fb`: the actual rescue reaches
1/1, all six completion directors reach their natural source terminal with fifty
acknowledged reached requests and drained voices, then RoadHome's ordinary entry
picks up its own declared wife with rendering, carrying load, audio and notice
delivery. Old ticket/film/GPU scopes are cleared. Actual Windows checks separately
cover entry, skip, view/fire and two ordinary RoadHome pickups with clean returns.
Starving's complete twenty-meat return/next-film/player regression, Mecc cycles,
landing, Vimp contact/death/collection-cancel, menu lifecycle and selected film
transport pass on this executable. The package, checksums and current-build
captures are pinned in RELEASES.md, PREVIEW_NOTES.md and the gallery manifest.
The common source-prefix fix retains complete capability checks and native
cursor/clock/retirement ordering; it adds no final effect or film extension.

Remaining campaign work includes RoadHome's own completion, further authored
conditions, failure/restart, other actor AI and native continuity. Waiting Smartie
locomotion, carry blending, native RNG/clock interleaving, complete collision
coverage and visual/audio fidelity remain open. This milestone does not enable
Delphi/Kabuto gameplay or close the complete-game objective.

The selector3 proximity-selection dependency is implemented in `smartie_follow`
with the probable prototype search route `smartie_check_follow__FP6OBJECTf`.
A private comparison passes 1,794 supplied PC contexts, executing the acquired
selection body and XYZ distance helper; timestep, classification and inventory
services are supplied. This does not execute pickup or establish live gameplay.
The unpublished runtime now constructs the authored selector3 actor with its
source placement/writes and identity. Its ordinary proximity callback uses the
actual player list, health, local-time sample and retained cooldown; the selected
player's current animated reference supplies pickup. The common carry renderer,
load, actual audio sinks and real mission-notice queue are connected. A direct
RoadHome graphical entry shows the declared wife carried, with load and pickup
sounds; it does not prove the preceding rescue/film transition or OS interaction.
The ordinary whole-chain probe and release checks remain required. General
Smartie AI, waiting locomotion, animation blending and native clock/RNG phase
remain unverified. No class-name passenger or cinematic clone is transferred.

The timed-parent dependency now has a canonical `cinematic_timed` queue: actual
FLK39 events construct Session bodies, reused slots retain their current source
support, and expiration constructs the authored positional retirement child.
Installed controls on the two source shotgun directors pass parent callbacks,
real class828 child birth, duplicate/foreign-owner rejection and scoped cleanup.
A separate unprovided-child control retains a real callback failure rather than
acknowledging it. The common film now prepares the timed family's declared world
and routes its actual events through this queue using the mission Session/shared
RNG, registered slow areas and composing epoch. The rigid renderer consumes the
canonical body matrix, channels, scale, transparency and visibility, suppressing
its independent viewer simulation for owned instances. Installed preparation
now covers all six completion directors. Two offscreen completion-replay cycles
exercise the canonical shotgun/blood families and their cleanup. The ordinary
rescue/continuation and next wife actor remain required. Native RNG phase, clock
cadence and complete world/draw fidelity remain unverified.

The detached preparation's debug-PC caller-word dependency now has an explicit
portable alternative: `PhysicalProgress::PrototypePs2Zero`, based on the
prototype's zero-initialized physical progress threshold. The historical PC
finalizer still refuses a missing caller word. The new source preparation API
can select the documented prototype threshold without storing a fabricated
argument; actual clock, footprint, physical and environment services remain
mandatory. The related `object_apply_location` identity is probable. This is a
single threshold policy, not adoption of the PS2 layout or whole arithmetic.
The generic MIPS suffix-emulation attempt fails and supplies no parity claim;
the observation is from independent standard-instruction/body review. Normal
native fidelity of detached-child preparation/render integration remains unverified.

The canonical descendant walk now performs common history, local-time sampling,
physical/gravity callbacks and full finalization over supplied real terrain and
declared collision geometry. An installed Wife control passes both shotgun plans
through the class828 child's lifetime and cleanup, with source platform candidates
retained rather than an invented empty platform query. Candidate bounds exclude
irrelevant points; an admitted unresolved footprint still refuses the query.
The common film/render consumer is now wired as described above; its graphical
ordinary mission acceptance remains pending; the scoped replay result is above.

The Story2 declaration census finds 48 platform-flag candidates. The candidate
projection partitions non-raster footprint profiles from raster candidates;
non-raster readers cannot supply the platform bit. Actual raster footprints and
near-candidate admission remain unresolved. Newly reviewed class usage masks and
an absolute declared-scale writer let the cold source bounds be prepared without
discarding those declarations. Texture and state-name services remain separate
from the scalar collision view. Private original-PC block controls cover usage
stores and 512 absolute scale writes; no new PS2 function identity is confirmed.

The blood dependency now has a source3 constructor using the existing ordered
active-range interpreter and transferring the actual state78 payload into the
Session. Source16/source5a configuration retains a separate source relationship
and an integer emission budget. The acquired post-physical contact decision
matches 720 supplied original-PC branch contexts, including signed counters and
retirement precedence. The installed source constructor preserves its two random
passes and refuses at the required contact/child-service boundary; it does not
consume a drop or replay a failed callback. The world composition now executes
actual terrain contact, affine/gravity and the real source surface-child factory,
then publishes the budget and non-respawn deletion mark. Installed supplied-frame
controls cover the real child, its expiry and scope cleanup; a missing factory
still refuses without consuming the budget. Ordinary film/render consumption
now uses the canonical owner. Source3 roots under a Flick support require their actual support
snapshot and inheritance, rather than inventing a positional context conversion.
The two prototype effect search routes remain unknown attributions. No new
playable preview or complete-film admission is established by these dependencies.
The common film now dispatches source3 ground, surface and fixed-curve roots into
the same Session as timed attachments. Contact creates an actual surface child;
the renderer reserves its source geometry but keeps it hidden until that child
is born and prepared. Canonically owned groups do not run the separate inspection
clock. A 317-frame supplied source-event composition covers six effect classes
and two contact births; that control is not graphical or native-cadence evidence.
The explicit completion film-cycle diagnostic exercises source end and re-entry,
without gameplay admission or changing the authored mission condition.

The specific ground-create helper has a probable relationship to the PC opcode5a
block, not a separate PC function identity. The surface-orientation prototype
helper is a stub; preserve the PC implementation and that platform divergence.

## NPC lane in progress - ordinary Rippers in The Wife

The NPC branch implements bounded corpse core retirement with actual
external-owner release, source-list removal and non-respawning declaration
history. Native cleanup fixtures and installed ownership/failure controls cover
that dependency. Local runtime06f37a3 now passes two rendered ordinary deaths,
core retirements, post-death cancellations and fresh entry. OWNED_NPCS.md pins
the executable/endpoint and supplied-command boundary. Incoming-reference/cascade
clearing, health frame/glow/collection and active death children remain open;
do not acknowledge them from this unreferenced core path.
The first rendered cycle retires the corpse and releases the scene, but re-entry
exposes stale combat-process scenario ownership after the temporary retirement
list is drained. Scope detachment now belongs to actual canonical teardown;
process flags and unknown-writer barriers are preserved. This shared fix can be
integrated independently of death FX/health work. The fresh two-cycle run passes
with no stale-scope refusal, actor quarantine or corpse-retirement failure and
zero remaining Session storage/registrations and entities after both returns.
Actual Windows combat/menu re-entry remains distinct and unverified here.

Lethal continuation now has the real partial-pistol callback adapter, preserving
actor/shot/context identity domains, actual effect alias cleanup and failed
prefix ownership. Installed class73/230 composition covers success and two late
service failures; eight exact-PC mode8 null preparations agree without RNG or
child creation. The ordinary NPC-branch caller now consumes real lethal
constructor/audio services and the mode94 no-mana countdown, with current
camera/quality inputs and source-family preflight. Local runtime a67c9f9 now
passes a rendered supplied-player encounter: source movement, reciprocal damage,
ordinary lethal callback and corpse inactivity, with independent AI continuing.
OWNED_NPCS.md pins its executable and precise evidence. Public .14.2 is unchanged. Active death bodies,
health frame/glow/collection and broader reference/cascade retirement remain incomplete.
The first candidate's rendered run stopped on an ordinary ANM clock refusal
before a lethal contact. A shared clock correction now preserves inherited
out-of-duration times and the acquired directional wrap; ten native prefix
cases agree. Preserve that failed run and the subsequent geometry failures;
the fresh successful receipt does not grant complete death FX, health collection
or post-death menu cleanup/re-entry acceptance.
OWNED_NPCS.md records the scope. Continue this runtime wiring directly; do not
claim a kill from context preparation or spend the next turn on scalar variants.

Owner-priority recheck, 21 November: the actual public .14.2 download passes a
rendered living encounter with 112.4 units of Ripper movement, class90 attacks,
reciprocal nonlethal damage and continued AI after a refused lethal contact.
Its exact receipt, inspected endpoint and separate Windows menu/return/re-entry
checks are in OWNED_NPCS.md. GitHub Latest still selects .12.2; QUICK_START.md
now links .14.2 directly. This existing living runtime is already in main and
the common download; do not delay it for isolated health services or publish
another competing preview. Next runtime work must connect the ordinary lethal
path, then verify a real death and cleanup; additional scalar matrices are not
the current delivery. No death/drop or OS-aimed combat acceptance is claimed.

Isolated lethal-path continuation: the health factory now consumes the shared
world-companion bounds and canonical Session affine/current animation slot.
Both installed health births match the original six-word bounds after the real
companion loader. Earlier zero-width native fixtures omitted that loading step;
they do not justify a fabricated pickup radius or a no-contact conclusion. Item
frame/terrain/obstruction/contact/healing, active glows and death/retirement still
need runtime composition. Keep this dependency branch separate from the working
living main build below; it does not gate that build's common publication.

The NPC branch now has owned state37 motion/timer and Mecc collection contracts:
real source birth/step, shared ANM/clock/affine, actual controller contact packet,
canonical healing and a scoped controller copy. Seven grounded/four airborne
scalar native comparisons and eight collection cases support these contracts;
world plane, cold-player selection and cue/stat test boundaries remain explicit.
Collection statistics stop before native lookup; no live counter provider or
ordinary death is acknowledged. Connect actual world/cue/stat consumers and
health/death FX/retirement next. Preserve late failures and the same-primary
expiry/collection behavior; do not gate the working living main delivery on it.

Preview .14.2 includes main `7242798`'s working living runtime `f940069`.
Its combined build/acceptance is separate from the NPC-lane receipt below;
isolated death/health-item dependencies remain next research. Normal testing
uses Preview tools -> Browse all
missions -> Mecc Story 2 -> The Wife, configured movement/aim, right mouse jet
and left mouse pistol, with no NPC-enable flag. Approach the source actors to
exercise detection. OWNED_NPCS.md separates this testable baseline, its exact
receipt and the older `.14.1` download. Main CI success alone is not a published
download; .14.2's common receipt/package/dashboard are recorded separately.
Fresh exact-main executable `266c716c373918d8a88a2342952d6bd9eaa0b361941f22f0454b979e2e2fe56f`
passes the rendered movement/launch/nonlethal/240-step continuation endpoint
(exit0, about170 seconds), plus separate actual Windows entry/fire/return/
re-entry/return. The close endpoint is partly occluded; this is not death or
full visual fidelity. Its receipt and acceptance are in OWNED_NPCS.md.

NPC branch dependency: the source-owned health-object factory now constructs
class785/cold0 ->state37 inside a real lethal callback scope, prepares the actual
mode4 health context and preserves failed prefixes/identities without retry.
Installed medium/large controls, original mode4 null passes and actual first
active constructors/six emitter registrations support this dependency only.
The source56 fixed paired-reference configuration now matches original arguments
and reuses the common reference-channel/visual-resource consumers; ordinary
health emission/collection remains unconnected. Actual debug item36 family
metadata and current owned Mecc/item eligibility are now retained and checked;
six original eligibility controls execute after the genuine weapon dispatcher.
The health constructor now retains its explicit mask0/common-list-only source
request. Contact needs the actual geometry/resource presence and frame ordering:
zero-width bounds in the current supplied controls are not ordinary no-contact
evidence and must not become a guessed pickup radius. Contact, healing and retirement remain required. Main still rejects lethal contacts; no new death, loot,
rendered item or preview availability is claimed. The required installed global
drop probability is100, so do not bypass the health object to ship a visual kill.
Resume actual item primary/collection, active source56 health FX, death effects/
audio, source references, corpse primary and retirement, then the complete
rendered encounter and real Windows lifecycle. OWNED_NPCS.md records the scope;
repeat prototype PS2 lookup before every native continuation.

Continuation `f940069` fixes a concrete freeze: an unsupported lethal pistol
contact is rejected before the victim's callback attempt, preserving its living
AI instead of quarantining it. The exact local rendered executable passes actual
damage 0 ->12 ->24 ->36, then a rejected lethal shot and240 following completed
primary steps on the same declared actor, plus a later ordinary launch/ground
reaction. See OWNED_NPCS.md for the receipt and scoped graphical evidence.
Death/drop services remain the next NPC work; do not claim a kill, silently reduce
health, or divert into unrelated dependencies. This source is newer than public
preview .14.1; the main integration lane retains common preview publication.

Local continuation: the ordinary partial pistol now carries an immutable actual
emission/contact receipt into the nonlethal Ripper callback, source retaliation,
shared blood and audio queue. It preserves source class/amount/range/camera,
current actor ownership, guards and failed-attempt retention without inventing a
canonical state77 actor. Sixteen original callback/cohort controls and emission
provenance tests support this bounded callback; the separate graphical result
below establishes the local nonlethal path.
Source `282417b` / GNU executable
`c5e805558ee931a5611a1bda0bdf41a9a13c489639a8cfbcc074d6a03f80fee6`
now passes the merged-main rendered Wife route (exit0, about159 seconds, image
inspected): real shot9 /classic actor163 /damage12, 49 particles /98 uploaded blood
quads, 30 following active steps and an actual attached muted cue1266 sink.
The previous executable's cancelled hurt cue exposed the missing completed-actor
audio position; the corrected owner also passes the installed two-ticket frame
control. This is a local nonlethal hit delivery, not part of preview .14.1.
The same executable's separate incoming route also passes (exit0, about150
seconds, inspected HUD90): actual class90 projectile246 applies10 damage and
copies the directional velocity response into the real Mecc controller, with
actual muted local cues1504/1684. This verifies both directions in two rendered
runs, not a single full fight or a death. Actual Windows default-mouse fire and
menu/fresh-entry cleanup also pass on this exact executable.
Ripper lethal services, player lethal continuation and the full death/menu loop
remain required. Keep the prototype PS2 lookup step before native continuation;
no new naming attribution is confirmed. See OWNED_NPCS.md for precise scope.

Delivered movement/attack-feedback milestone, preview .13.3: runtime `941342b`,
executable `9a9ae9a4ca1902ecd3c2c46b7d9faf5b9b922bacdf7d7be7cf53d9517d77c962`.
The combined main candidate preserves building interactions. Its rendered Wife
route observes approximately147 units of actual classic-Ripper horizontal motion,
emergence and a class90 launch after isolating an unsupported variant. Exit0 and
an inspected private capture establish that bounded path, with supplied Mecc
commands only. Normal visible menu rendering is separate; physical Escape stops
computer use before Windows mission/re-entry verification. Full NPC goal remains
open: reciprocal health/impacts/lethal/cleanup, special close attacks, other maps
and complete graphical/Windows encounter-menu-reentry acceptance. The source
quality/camera/population producer removes the actual awakening blocker; no
native service or availability was fabricated. See PREVIEW_NOTES.md.

Owner priority, 13 November: integrate the already working movement/attacks into
the common main build now, rather than delaying them for more native dependency
acquisitions. The integration merges current main building interactions with
the ordinary Ripper driver and isolates failed projectile impacts from living
AI. Verify the combined executable graphically and through menu/re-entry before
publication. Preserve explicit missing reciprocal damage/death/close-melee and
native fidelity limits; no invented guard/provider or forced NPC motion.


The surface-linked kind3 adapter now accepts the actual reciprocal class219
marker instead of rejecting every callback owner. Original-PC supplied-marker
controls preserve the four prior receiver results; the installed Rust regression
checks the real constructor, source attribution and broken-link refusal. This is
a corrected dependency, not newly available ordinary damage. The longer .13.3
pursuit diagnostic fails its endpoint and exposes a later classic secondary
selection refusal after repeated shots. Acquire and connect the reached classic
attack-exit/animation continuation before claiming sustained encounters; preserve
the short published receipt and do not weaken its diagnostic to obtain success.
The class73 mode43 primary and secondary are now locally connected, including
the real reciprocal marker close, source animation threshold, class-specific
sound and buried-speed restoration. Sixteen original helper contexts and the
installed owner test pass; rendered acceptance remains pending. The real world
combat guards, player projectile source, special attacks and death remain open.
The routed `d56a0e8` Wife GPU attempt reaches classic actor162 and real class90
launches, then refuses mode41 at step10204 (exit101/no capture). That reached
close-pursuit primary/secondary is now locally connected with22 bounded native
helper comparisons and source-owned target tests. It retains actual movement
commands, horizontal range and cues. Mode42 entry animation is admitted; its
primary and genuine kind3 injury consumer were the next classic encounter
blocker, alongside the shared-world guards. No completed melee or new public
preview is claimed; see OWNED_NPCS.md for precise evidence and limitations.

The subsequent `297f2b3` rendered encounter instead reaches modes35/45 and fails
their unsupported selection (exit101/no capture). Classic modes35/36/45 now
connect through the ordinary driver: real orbit decisions/commands, terrain,
dirt context, reciprocal marker and audio contracts, without forced NPC motion.
Twenty-five bounded original-helper controls agree; actual source constructors
check the shared owner bridge and retained writes after late sound failure.
The five-degree classic close gate is corrected by four additional native
counterexamples. Build `8a37529` then observes five actual classic shots and
repeated movement/pursuit after mode45 without living-AI quarantine; the stricter
mode41 capture endpoint still times out (exit101/no capture). Separate actual
Windows menu entry, cinematic skip, return, re-entry and clean release pass.
These scoped results do not establish reciprocal combat or a complete encounter.
See OWNED_NPCS.md for the executable identity; .13.3 remains the public download.

Classic mode42 now connects the source aim/finished-animation/orbit transition
and real kind3 request to the canonical controlled-Mecc receiver. Fourteen
bounded original-helper contexts agree, stopping before injury in contact cases;
canonical supplied-guard controls cover health/recoil, late refusal and stale
response rejection. Actual reciprocal marker constructors pass for both classes.
At that checkpoint the ordinary world guards remain unbound; no working injury or
death is claimed. Build/render this continuation before treating it as encounter
acceptance. Preserve the central naming lookup before the next native work.

Build `c97c8d0` / GNU executable recorded in OWNED_NPCS.md passes the strict
rendered close-pursuit endpoint: an actual launch attributed to the same classic
actor and20 horizontal units continuously in mode41 (exit0, capture inspected).
Four original cold-Mecc/direct-kind3 controls with a supplied classic header and
explicit world guards also match Rust health/recoil/timer/random/terminal results.
This accepts scoped pursuit, not ordinary damage. Continue beyond that capture
to the actual finished close attack and real world guard producers; do not spend
another acquisition cycle on unrelated timers or UI while the encounter blocks.
The longer `c97c8d0` retreat observation fails at24,000 frames, with the classic
stationary in mode36. Its supplied player pilot holds at200 units after a shot.
The injury diagnostic now keeps its actual terrain-route approach through that
standoff. Test this real approach and
finished attack before inventing a timer decrement or forcing an NPC position.
That corrected `6d8349d` approach reaches a declared classic mode42 at17760,
then its finished primary/kind3 request at17774 refuses the actual unbound
failure/completion guards. The24,000-frame run exits101/no capture/no damage.
Other declared Rippers keep moving and firing. The next ordinary combat blocker
is now precisely the shared-world guard producer and subsequent receiver guards;
do not bypass them or present the attack request as injury/death acceptance.

The local persistent guard projection now connects actual launch/configuration
and parsed source-scenario ownership. It preserves failure and uncertainty across
ticket retirement and never maps the portable campaign boolean to native guards.
Reached unsupported completion/lethal writers invalidate knowledge before later
consumers. Native poisoned-prefix controls, a cold original receiver without
injected world guards, and actual Wife/two-Session binding checks support this
bounded owner. The identified `2893dc5` rendered receipt below adds nonlethal injury;
whole native-world prechecks, completion/health transitions, lethal/restart and
reciprocal Ripper injury/death remain open. See OWNED_NPCS.md for exact limits.

The rendered attempt must use the actual Session-owned initial controller
health. The strict `091e7b7` injury run exposes generic shield100 versus actual
shield0: canonical injury precedes a refused controller copy (exit101, no image).
The earlier build20 pursuit capture with HUD100 is not injury evidence. The
corrected source binds the constructed health/shield/flags before first motion,
retains strict hit validation and rejects replacement after publication.
Source `2893dc5` / executable SHA256
`4fce34524e400b812377f2dcfa461e9764c2789d30ffc5d11eb120d785a4507b`
now passes the strict rendered endpoint (exit0, about162 seconds, image inspected):
actual classic actor162 deals25, and Session/controller/HUD all show health75.
The supplied commands move only the Mecc. Velocity is unchanged in this contact;
no recoil/death or OS-combat acceptance follows. The later unprepared local pain
voice quarantines the attacker after the accepted injury. Connect that requested
voice through the actual shared transport next, then repeat the complete attack
cycle before broadening to unrelated services. Preview .13.3 remains unchanged.

The next source `b74bee8` / executable SHA256
`c5d413c1c1b4880b04824a8dbb58a5529a6bcb0786d1ac99f7beb97e394776bf`
passes the longer rendered test (exit0, about170 seconds, inspected HUD25).
The same actual classic actor162 completes three melee hits: health100 ->75 ->50
->25, with actual muted local sinks for cues1504/1685/1505 and a completed actor
frame after its first injury. Shared pain-source reservation now runs for the
ordinary controller, without inspection flags or a no-op voice acknowledgment.
The fourth attack reaches the explicit unimplemented player-lethal continuation
and quarantines this attacker, preserving health25. Next direct combat work is
that real continuation and the source-bearing player-pistol/Ripper injury/death
path; retain unknown attributions and prototype PS2 lookup. No complete encounter,
death, drops, Windows fight or new public preview is claimed. The preceding
`2893dc5` executable separately passes actual Windows entry/skip/view/menu/fresh
entry/cleanup; see OWNED_NPCS.md for the exact evidence separation.

Next NPC delivery: finish rendered reciprocal contact through the connected
bounded guard owner, alongside the actual radial recipients and positive
hit/Vimp-alert consumers. Source `6354f1d` / GNU executable
`cd1d57ba0e8016fcf467081ef513c8b912aa81e9fd25456fd24ebcca3760877f`
renders two supplied-command Wife attempts: one reaches its diagnostic deadline
after six ground impacts and one expiry; the other contacts the controlled Mecc
at step6473 and refuses the missing guards before damage. Both exit101 without
a capture. No radial obstacle identity was observed. The earlier `f9c1a63`
radial-proof refusal remains unresolved, without positive eligibility or effects.
The new diagnostic preserves the complete conservative predicate; do not weaken
it or supply an unbound context word to obtain a hit/alert receipt.
Startup-policy build `b7cc590` / GNU executable
`b85fff99053befbe50c6e7b5b330e559eadcd41d3afe46972fc765ce9396d7cb`
renders five ground impacts and actual expiry at step6238, then reaches its
step12000 Mecc-damage diagnostic deadline without injury (exit101, about180
seconds, no capture or NPC refusal). No radial obstacle identity is observed.
A second control on the same executable exits0 with an inspected visible ground
explosion after actual impact4694. This is missed-shot feedback only, with health100;
no reciprocal combat, death or full Windows/menu acceptance is established.
Ordinary configuration startup now carries its actual reset projection into
local impact audio. Gain/muting cannot select native no-play; real sinks and
catalog ownership remain separate. This is not damage/death or full encounter
acceptance; see OWNED_NPCS.md and OWNED_MECC_CONTACT.md for evidence boundaries.
The shared-world timer dependency now has an acquired countdown helper and the
separate strictly-positive display-call gate. 192 original helper contexts and
16 original gate contexts agree; film/menu effects and input ownership remain
supplied. Missing consumers retain partial timer/failure effects instead of
acknowledging reset or film start. This is not a live timer owner: actual
initialization, authored command18 execution, display cadence, failure UI/restart
and common world guards remain prerequisites. Do not call a zero timer each
fixed tick or use absence of command18 as a live-zero receipt. The private
Mecc-primary caller label is corrected to a display-phase caller, with its alias
preserved. See OWNED_NPCS.md; no rendered acceptance is extended by these controls.
The genuine shared-world failure/completion guards required by direct Mecc
contact also remain unbound. Earlier source `3297c8c` / GNU executable
`7dbfc7408cc75ca0d21a43f283d4b86de7f45618413c6b56e506258f0eacd21e`
completes actual class232 expiry and retirement at step4590 in a continuous
rendered supplied-command Wife encounter. The next shot contacts the actual
controlled Mecc at step5035 and refuses the missing world owner before damage
publication. Exit101/no capture is a failed whole-encounter candidate, not
reciprocal damage or visually inspected expiry fidelity. Earlier `501b628`
expiry refusal is superseded for this dependency only. The branch connects actual
pending expiry to its own ordered sound/FX/radial/marking and retirement receipt,
including the second tail after ground contact.
Eighty original reached-tail observations and five synthetic controls pass;
actor/clock/TLS and unavailable sound/FX consumers are supplied in those native
controls. The real source ground regression passes on two tickets. The new
rendered processing/retirement observation establishes no complete primary,
playback parity, accepted live hit or completed encounter. Prototype PS2
`projectile_logic`/`projectile_cleanup` remain unknown relationships. Actual shared-world
guards, startup no-play ownership, reciprocal injury/death and full Windows
encounter/menu acceptance remain required. Keep main's mission/publication lane
separate and preserve its concurrent work.

The corpse-helper dependency now has an explicit Rust contract in
`ripper_corpse`: real global clock, conditional mana request and removal mark,
separate from lethal damage and resource retirement. Connect it only after a
genuine completed lethal callback and the real primary prefix. Its required
nearby-recipient/mana factory, body-owner cleanup and positive rendered death
remain open; never use a successful request or a removal bit as their receipt.
The separately acquired lethal callback's chance-based drop is another path,
not an excuse to duplicate corpse mana or copy Vimp ghosts/meat. Keep both PC
contracts distinct. The corpse helper's `ripper_death_logic` identity is now
confirmed by independent prototype/PC structure and callee evidence, not by a
score; this does not confirm the separate lethal/drop producer or close any
runtime acceptance requirement.

The owned direct state23 damage adapter now retains canonical partial callback
fields and RNG effects on external failure, refuses replay/ordinary continuation
of a failed actor and rejects stale publication into a replaced Session. Scalar
preflight is shared with the acquired kernel; it does not mutate or quarantine an
unstarted callback. Successful calls rearm for later genuine hits. A missing
lethal effect retains the earlier health write without synthesizing the later
mode94/death receipt. Three previous-adapter counterexamples fail before the fix.
These supplied-service checks do not connect the ordinary Mecc partial-pistol
serial to a launched state77 actor. Birth, parent/reference/owner and one actual
trajectory must be established at fire time; do not manufacture an actor at the
impact or substitute the Mecc for the projectile source. Shared-world guards,
real injury/blood/lethal consumers and full rendered encounter acceptance remain
open. Main's progression/publication lane remains unchanged.

Owner request, 12 November: integrate source-declared Rippers to the same concrete
ordinary interaction level as Vimps, starting with The Wife, then other declared
maps. Main owns The Wife progression and common publication; the NPC lane must
not replace that mission flow or publish another preview.

Current ordinary milestone: the actual missed class232 ground shot now composes
retained flight/query time, the named mixed-effect population, genuine whole-list
no-effect proof, positional sound transport and canonical shot retirement.
The common geometry consumer prepares its real body buffers before scoped cleanup.
Source world clocks/RNG, current colliders and static declared platform queries
remain explicit; changed inputs or a possible hit/Vimp alert cannot pass via this
proof. Two supplied-input Wife entries reach impact step2755 with26 actual births
and25 geometry frames, then physical actor contact at3242. The longer encounter
previously reached class230 mode67 at3251 and refused its continuation. That primary
is now connected to real target validation, steering commands and shared-RNG
mode68/69 selection. Six original whole-primary controls and six secondary
first-two-channel controls pass; required cue failures retain prior steering/RNG.
The ordinary secondary admits those actual animation selections, while subsequent
mode69 primary and actual melee hurt remain unacquired. The ordinary mode68
primary now faces its living target, waits for the actual ANM finished flag and
returns to66 before a possible kind3 hurt request. Strict full three-dimensional
range and actual class-global damage are preserved, separately from planar
approach/projectile contact. Six complete original controls plus one actual
pre-hurt service boundary match Rust; that boundary stops without a fabricated
native return and proves no damage delivery. Required consumer failure retains
mode/steering and forbids replay. These supplied
controls establish no complete rendered encounter. Next connect those attack
continuations and bind the genuine active-hit owners;
complete reciprocal damage/death, an identified rendered GNU executable and actual
Windows menu/reentry remain required. No preview/publication or complete encounter
is established by these CPU controls.
The earlier isolated approach consumed mode67 plus the mode68 animation selection
at3251, advanced the real attack ANM, then failed at3293 on the missing kind3
hurt consumer, with the source already in mode66. It excludes the Vimp
component and supplies player commands; no GPU or actual Windows encounter is
established by this diagnostic. Do not reroute it to hide the pending attack.
The source `33b3168` graphical candidate displayed an explosion but refused a
missing inter-step geometry/cleanup phase; it is not a pass. The corrective
ordinary-controller path now invokes the common geometry consumer with the real
camera between simulation steps. Its64-step renderer-gap control passes both
tickets without replay or extra RNG. Rebuild and revalidate GPU output on that
exact corrected source before transferring any graphical acceptance.
The corrected local GNU source `0714920` (SHA256 prefix `9632deaa1a0d`) reaches a
genuine projectile object contact with the Mecc in the combined rendered game,
before its first ground impact. That required direct-hit continuation refuses;
the run terminates without capture. It does not validate the corrected explosion
on GPU. The isolated CPU fixture lacks the live Vimp component and its exact
miss/contact route must not stand in for this combined29-object scene.
**First rendered blocker:** actual projectile-to-Mecc direct damage and source
retirement. After the acquired class230 mode67/68 decisions, actual kind3 melee
hurt and the mode69 primary remain separate required consumers. Connect both,
reciprocal Ripper hurt/death and the remaining owners;
do not reroute the pilot or force poses to hide active hits.
The offline nonlethal Mecc receiver now distinguishes direct class73/230 state23
kind3 from owned projectile kind0/2. Eight complete original melee-dispatch controls
match health/flags/impulse/reset/RNG with supplied gates and dormant voice timers;
a synthetic identity test rejects exchanging those source/kind families. This
does not establish an ordinary kind3 service. The canonical class230 mode68
`update_ripper_variant_melee_with_mecc` adapter is now provided: actual active
primary/finished-channel/target/range checks, a separate epoch-bound melee attempt,
cold-Mecc health/velocity/timer publication and required controller/voice/post-hurt
consumers. No projectile metadata or cleanup is substituted. Five supplied-frame
controls and four original class230 dispatcher observations pass; late failures
retain earlier publication and refuse replay, while scope cancellation cannot
restore the source. The ordinary host now supplies the actual borrowed controller
response and shared local-voice/retirement device for canonical object and mode68
melee consumers. The real scene contact is not requeried or converted into a
ground impact. Retained contacts keep their projectile; marked contacts use their
distinct object-retirement receipt. Source-backed shared-world guards remain
explicitly unavailable; no normal hit is acknowledged. A source two-ticket frame
control and real muted unique-voice reuse pass on the new adapters, separately
from complete damage/encounter acceptance. Bind the actual shared-world owners
next; these controls do not prove rendered injury or ordinary combat availability.
The extended hit-host graphical control exposed reused mixed-effect frame IDs
when world time advanced with an unchanged fixed Mecc step. Use the common world
sample for effect cohort identity, keeping controlled step IDs for controller/
hit ownership. A two-ticket source control fails before this correction and
passes afterward through actual geometry/cleanup over three such samples.
Recheck the exact corrected build in rendering; the earlier exit0 capture still
contained a component refusal. Ordinary world guards and the explicit startup
no-play policy remain unbound; do not infer availability from ready audio sinks.
Corrected source `736ac96`, executable SHA256
`78119c7d1d10b97dba3fafa29a71400e2b8456a2a80b9a1e913071e9e25e4f83`,
passes the supplied-command rendered missed-ground-shot control: launch4524,
contact4705, retirement/capture4722, five Rippers/fourteen Vimps retained and no
component refusal. The private image shows the explosion. This is separate from
active damage, Ripper death, OS input and full encounter/menu acceptance. The
internal diagnostic can now continue to canonical positive Mecc damage and
fails on an ordinary component refusal; it supplies no health, readiness or AI.
Failure-gate prerequisite: exact-PC callback dispatch and parsed source programs
identify state51/Reaperman actors on The Wife (six declarations). Static acquisition
finds a path-progress failure route and another failure arm. Do not substitute a
Vimp attribution, null-path-only proof, zeroed payload or living-player predicate
for the actual shared failure owner. Next establish these actors' actual mode/
activation and mutation lifecycle together with the existing timer/player failure
and completion guards. This PC relationship adds no confirmed prototype PS2
correspondence or ordinary damage availability; detailed records stay private.

The shared failure producer is now acquired in `mission_failure::State::request`:
signed counts/completion gating, failure/time publication and strict wide delay
are checked against 250 original observations plus four synthetic controls.
Twenty-eight observations stop at the required failure-menu entry before UI
effects. No default initialization, flag-clear acknowledgment, restart or live
guard provider is supplied. The timer caller's actual film/clock ownership and
the actors' failure requests remain integration prerequisites. Prototype PS2
`mission_fail` is an unknown search route; no new confirmed attribution or
rendered encounter is claimed. Keep this dependency separate from main's campaign
flow and bind actual world/controller/audio consumers before rerunning the
combined encounter, reciprocal injury, Ripper death and menu/reentry acceptance.

Earlier dependency evidence: the canonical mixed construction executor now owns real
root/child Session births, child-context retirement, source wait and delayed
continuation/root-context retirement. All44 births match the original on2,596
selected words and phase RNG; duplicate consumption/replay is refused. The
first-phase bodies also pass 168 ordinary source-world preparations with actual
Wife terrain/colliders, common history/physical/finalization/reference services
and an explicit existing prototype PS2 zero-threshold progress policy. No
cinematic scope or invented PC caller word is supplied. The missed-shot host
above now connects the ordinary impact/body schedule and body retirement;
active source-bearing Mecc/Vimp/Ripper hit consumers remain required. The ordinary
complete encounter/death, real Windows menu exit/reentry and identified final
GNU build remain required; these CPU controls do not establish playability.
The existing common unlit mission consumer now reads mixed bodies' actual
Session UV/fade parameters and updates its vertex/color/material inputs, after
real preparation and reference placement. No render-side simulation/RNG is added.
The installed control covers 160 render-input frames and hidden-carrier omission,
retaining actual declared colliders/unprepared-platform refusals. GPU pixels,
native queue order and ordinary explosion/combat availability remain unverified.
The long lifetime frontier first exposed the vertical material's distinct native
descriptor override at fade onset. Its bounded no-texture-alpha RGB-add program
is now reconstructed against the exact debug renderer module, with real factor
alpha and additive/deferred state. The source-world query now binds actual
non-building platform selection and a typed raster platform-bit projection,
without supplying absent full-footprint/neighbor owners. Exact-PC controls cover
1,024 selector cases and 420 raster cases. All 44 bodies then pass 9,853 ordinary
preparations/current geometry frames to native-matched expiry and scoped resource
cleanup. Existing footprints/building queries and changed/moving-world snapshots
remain prerequisites. The missed-shot host above now binds context/body clocks,
common geometry and audio transport. Genuine radial hit consumers and complete
rendered acceptance remain separate from construction/CPU cleanup evidence.
The production `mixed::population::Population` now retains named prepared
contexts through global-clock activation, object-local body preparation in
Session common-list order and separate post-geometry cleanup. The lifetime
control uses this owner for all44 bodies /9,853 callbacks, not a manual replay
loop. It also verifies duplicate/foreign refusal and retained failure at a real
missing platform dependency. It is now bound into the ordinary missed-shot
transaction and frame schedule above; active-hit services remain required.
The host's emptiness is not a render/audio availability acknowledgment.
The nonlethal offline `mecc_enemy_hit` composition now joins actual source-gate,
health, kind0/2 impulse and pain/shared voice services with retained failure/no
replay. Thirty-two supplied-world original-PC controls cover direct/radial
direction, callback-wide versus health-only suppression, strict expired voice
timers and post-hit health thresholds. This is not the ordinary damage adapter:
bind canonical Session state and actual controller velocity/HUD, real world gates
and audio; retain lethal/equipment/critical-voice continuations as dependencies.
The distinct positive object-contact Session continuation and object-only
retirement now preserve the real query identity/point/tag and direct wrapper
ordering, independently of the ground reaction. Forty-eight complete original-PC
controls match damage/impulse/flags, source mark/position/lifetime, reset/RNG and
reached callback/terminal counts with explicitly supplied guards. This is an
intermediate consumer contract, not an ordinary hit backend. The canonical cold
Session Mecc adapter now reads/publishes real health, current controlled velocity,
pain/shared timers and reset fields, with mandatory gate/recoil/cue consumers.
Original constructor writes establish its empty associated-player/character-voice
profile. The same48 controls now also match this Session composition; synthetic
consumer failures preserve prior work and prohibit replay. The ordinary partial
Mecc now binds pain/shared voice countdowns to its actual global clock sample,
once per sample despite multiple physics steps. Its acquired shared initial value
is ten seconds and its actual post-cue value survives Session teardown/reentry.
Thirty-six original-prefix controls and a two-ticket installed Wife control
validate field publication, duplicate refusal and retained ownership without RNG
draws; these are not rendered combat acceptance. Next bind actual world guards,
controller recoil and cue transport;
retain the actual combined-game object-contact failure as the graphical frontier.
Local GNU source42dcd04 (executable SHA256 prefix d14eea1cc791) additionally passes
actual Windows menu/Wife/return/reentry clock lifecycle, with retained negative
shared time across fresh tickets1/3 and no clock/NPC component refusal while idle.
No replay/probe/actor-state writes are used. This is not reciprocal combat/death
acceptance or a new preview; see docs/OWNED_NPCS.md for the exact receipt, controls
and missing numeric process-exit observation.
See docs/OWNED_NPCS.md for receipt separation, immunity and failure semantics.
The controller handoff now carries an opaque health/velocity before/after response,
including health-only changes without impulse. It checks the live callback,
identity, pose/current step and both canonical/local state before copying once.
The partial-controller copy method is implemented but remains unbound until real
world guards and cue transport exist. One private original zero-direction control
and two synthetic health-only/desynchronization controls pass; they are not a
rendered hit or death. Preserve this response when binding the actual host rather
than invoking the scripted development damage path or subtracting damage twice.
The common `complete_enemy_projectile_ground_flight` adapter consumes the actual
pending terrain point and query clock once. The ordinary host now binds it for
proven misses; possible active hits/alerts and distinct object-contact/expiry
branches remain required consumers. Never derive current launch context from
a bare class template or reuse ground-only cleanup for direct object contact.

Earlier graphical failure: local source `a450206` admitted the authored Wife
population but failed before capture: mixed positional sound requests exceeded
the bounded audio queue, closing its real backend and then quarantining both NPC
components. This is a failed supplied-input GPU run, not an encounter pass.
Prepared one-shot positional cues can now stage together in FIFO order while
waiting for their actual sinks; cold/looping cues, controls and foreign tickets
remain barriers. The queue cap and failure guards are unchanged. Local build
`a6c99c7` (SHA256 prefix `004165cacc0f`) repeats this supplied-input GPU approach
successfully: five Rippers and fourteen Vimps, 4,375 controller steps, actual
projectile draw revision32 and a reviewed capture, exit0. No audio failure or
NPC quarantine occurs in this bounded run. Complete
reciprocal damage, Ripper death and ordinary Windows menu/re-entry acceptance
remain required; the projectile-only probe does not satisfy them.

The radial continuation now has a Session adapter for the actual first
additional registration list (not common list0), post-callback node successors,
current Mecc/Ripper/Vimp health owners and real Vimp signal stores. The state6
request is checked against its actual impact phase, source payload, context and
position; attributed hit callbacks and actual world gates remain mandatory.
The initial installed Wife inventory exposed source-declared state0 recipients
whose generic health header was absent. An independent PC constructor control
now establishes its zero initial accumulated damage across18 supplied state0
template/limit cases and poisoned free storage; the template damage is not copied.
Ordinary state0 construction retains that header value once, and radial reads
use its current class limit. Remaining unowned state families, the cross-context
global's actual producer and attributed Mecc reaction/feedback still need binding
before ordinary impact admission.
The debug PC cross-context gate and the historically named Mecc `cutscene`
suppression input now lead to the same acquired console-command handler.
Independent menu-string and writer evidence identifies the former as the
own-base damage toggle; the latter also clears player damage. Neither should be
derived from a cinematic. Actual process defaults/command ownership and their
ordinary runtime consumers still require binding. Also retain the source state0
hit dispatcher and marker-state health prerequisites; a health view alone cannot
acknowledge these damage callbacks.
Do not initialize unknown live health to zero, skip those targets or replace
required callbacks. The new adapter is an intermediate dependency, not an
ordinary explosion or reciprocal-combat delivery.

Current NPC baseline includes main `7e024ac` via merge `77078f9`, preserving its
Wife progression, published receipt and canonical effect services. Five installed
Wife NPC controls, the actual Smartie pickup and mixed canonical effects pass
together. The passive header owner now also retains actual marker health, backed
by69 PC frames. Thirty-two original wrapper controls establish the living passive
no-effect case independently of its two guard words; active/dead recipients are
not covered. The Session predicate authenticates the real enemy impact and
cannot acknowledge an active damage backend. Prototype PS2 attribution remains
unknown. Next connect the six-body mixed explosion program through the common
FX families (including its nested debris and unbound operations), then actual radial
Mecc/Vimp/Ripper hit consumers, audio and retirement. Do not substitute one sprite,
prepared-only context or passive no-effect result for this complete path.
The construction ledger can now retain the actual UV-scroll/vertical-fade setup
as ordered pending renderer needs. Both installed explosion closures and their
delayed phases project, and all referenced classes pass canonical template loading.
The preview/surface/ground consumers refuse the unbound needs rather than hiding
them. Actual mixed-program execution/Session births and renderer setup remain the
first missing impact consumer; the ledger does not establish their availability.
Original PC first-activation controls now reproduce the medium/large16/26 body
sequences. At supplied seed17, ordered classes, final RNG and126 configured
size/duration words match the ledger. This is constructor evidence with supplied
resources/memory/pools/position/quality/TLS, not live Session execution, service
failure-prefix coverage, delayed callbacks, render or damage admission.
The scroll/fade source3 frame now has a bounded canonical timed constructor and
owned callback parameters with Session accessors. This keeps UV in the real body
payload and dynamic fade in typed ownership, with no invented native pointer.
The first frame, lifetime expiry and inactive callbacks do not advance them;
visible updates precede ANM. The exact-duration fade boundary is corrected:
equality stays active, and a later positive delta retires the segment. Whole
mixed-program execution, vertex consumption and impact admission remain open.
Four private original direct-callback controls (176 frames/2,112 selected words)
now match the canonical Session owner, including first/expired frames, steady
clocks and exact-duration/zero-delta boundaries. Required retirement deliberately
fails rather than acknowledging deletion; failure is retained and replay refused.
Complete null-object preparation is admitted for the acquired explosion frames,
with the observed preparation RNG checked. No early child preparation, whole-
program/world scheduling, vertex rendering or ordinary damage is acknowledged.
The remaining root families now have canonical source-offset constructors too:
fixed height/size, ranged gravity and explicit hidden carrier ownership. Twelve
original root snapshots, including the delayed class814, agree on708 selected
words and observed per-constructor RNG prefixes/suffixes. The fixture supplies
the prefixes after preceding children; it does not replace their mandatory work.
Native context controls verify zero/half-step suspension, exact-deadline resume,
the real delayed birth and context retirement. Canonical whole-program execution,
immediate-child reference placement/contact and actual vertex/retirement consumers
remain required before ordinary projectile impact can acknowledge these effects.
Twelve original first callbacks agree on another708 words, preserving the hidden
mark and ordinary visible-root first-frame gates without supplying physical or
retirement success. The roots' later physical callbacks remain outside this check.

Canonical immediate particles now retain their actual source-order construction,
temporary parent/reference identities, forward launch, gravity and contact
parameters. Actual current references drive shared one-shot relative-scale
placement; it consumes the pending binding once and preserves launch for the
next callback. A second callback before placement is refused. Thirty-two original
children match birth/first/placed snapshots on5,664 selected words, plus speed,
reference selectors and constructor/final-stream RNG. Selectors vary with source
declarations; do not hardcode reference1. The ordinary preparation tail uses the
same helper, but this direct callback/helper control does not validate the whole
world/preparation schedule. The next callback deliberately retains a missing
physical-provider failure. A further actual-Story2-terrain control compares96
original physical callbacks on6,720 words, including velocities/plane/floor and
forces:32 contact callbacks and64 airborne. The timed gravity adapter's incorrect
friction/damping field selection is corrected; the shared kernel is unchanged.
The common static-world adapter binds the actual once-per-callback contact-force
tail after completed terrain/motion/gravity, with real payload parameters/flags.
Supplied clocks/static-no-ripple terrain and direct callbacks do not certify the
complete world/preparation walk or object population. Whole mixed-program ownership,
actual world admission, vertex and retirement consumers remain required before
ordinary impact, reciprocal damage/death and GPU/menu-reentry acceptance.
Typed enemy-impact preparation now distinguishes request mode8 (positional
input) from retained context flags. Original mode8 controls match the acquired
constructor/physical profile with supplied camera/quality boundaries. Canonical
selection admits only invariant normal/lite identity; no missing camera/load
producer is fabricated. The request's flag binding is acquired, but whole-program
execution/render/retirement and the actual active hit consumers remain unbound.

The combined local build `e764b7c` (executable SHA256 prefix `2f6b5a16babd`)
failed its first supplied-input GPU retry, exit101 without a capture: an audio
backlog preceded both NPC quarantines. Logs show rapid jet start/stop cycles;
the pilot's single fuel/height thresholds allowed frame-by-frame RMB oscillation.
The probe now separates release/recharge and climb/hover thresholds, with input
logging. Ordinary jet rules, audio caps and NPC state remain untouched. Rebuild
and repeat before claiming a repaired combined graphical path; earlier `a6c99c7`
evidence does not transfer to this executable. The retry on `0fd1ccc` (executable
SHA256 `121abb1e325a21b7ce697bce359110df6b24c6338de6cd929ffba32d6f8d33f3`)
now exits0 after4,521 supplied-command steps and1,681.1061 units of movement.
The actual class232 shot starts at4489 and its draw revision32 is captured at4520.
The inspected image shows Mecc facing the Ripper and its projectile; no audio
failure or component quarantine occurs in this bounded run. This repairs the
combined first-flight diagnostic only, not impact, reciprocal combat, death or
Windows/menu-reentry acceptance. Keep the failed attempt and both exact receipts.

### Earlier NPC milestones and their original evidence scopes

Prepared: a declaration-bound sibling component retains canonical Session
identities and authored poses (The Wife: four class73 and one class230/state23).
Installed two-ticket controls refuse substituted/duplicate/foreign/retired owners.
Normal loading also prepares actual affine/terrain/geometry and cold motion /
finalization owners, without starting history, callbacks or clocks. The Wife
control retains the five source placements and refuses repeated initialization.
Class230 modes62/63/64 now have owned primary callers; a private exact-PC control
agrees on 120 consecutive callback outputs / 2,040 words before common motion,
including transition to the source-selected mode65.
A separate supplied moving-peer control agrees on 123 selected callback outputs /
2,091 words, including three direct-pursuit mode64 callbacks. Neither control
substitutes Ripper movement or establishes ordinary interaction.
Mode65 now uses its verified launch clock and class-specific decisions through
an owned Session/factory caller. The PC sequence agrees on 180 selected non-firing
callbacks / 3,420 words; one real native fire is excluded from that comparison.
Installed diagnostics separately create the actual class232/state6 projectile,
prepare its named effect, resolve the animated muzzle and retain a late audio
failure without replay. The branch/channel entry and flat world are supplied,
audio suppressed; no ordinary flight, hit or graphical acceptance is claimed.
This is CPU evidence, not a live encounter or fidelity acceptance. The prototype
PS2 `ripper_move` correspondence remains unknown; aliases and lookup are retained.

Extended dirt-context preparation now retains the actual recipient mark, backed
by an independent PC control; this acknowledges no emitted or rendered effect.
Local GNU build `364c303` / executable SHA256 prefix `7767186b1ce7` passes two
actual Windows menu-to-The Wife entries and zero-entity returns, including one
natural opening terminal. Canonical cold Ripper resources are initialized on
both entries; Ripper callbacks/rendering remain inactive. This is loading
regression coverage, not encounter/death acceptance. See docs/OWNED_NPCS.md.
The ordinary controller now invokes a bounded Ripper frame/pose consumer using
current Mecc ownership, mission clocks/RNG and real terrain/rigid colliders.
The common renderer accepts only completed class73/230 RGB poses. An installed
two-ticket stationary-player control completes 180 frames with five CPU draw
submissions per frame; repeated clock/ANM consumption is refused. GPU/input
acceptance of this newer consumer remains separate. The admitted primary subset
and explicit refusals are documented in docs/OWNED_NPCS.md; this is not yet a
complete encounter. PS2 `ripper_animselect` attribution remains unknown.
The corrected local build is source `0273154`, executable SHA256 prefix
`72ebdf7bbd39`. A first real Windows entry exposed a null-texture binding refusal;
the corrected route passes headless Bevy asset reuse/animated upload/cleanup.
Corrected-build graphical encounter and menu/re-entry acceptance remain open.
Class73 surfacing now binds the real popup preparation/reset/marker factory.
Owned state48 children advance primary/secondary/full ANM/finalization and feed
the common renderer. An exact-PC supplied marker sequence agrees on 69 frames /
3,519 selected words; installed controls retain shared resources, late failures
and headless asset cleanup with an explicit two-child constructor fixture.
Natural awakening and GPU encounter acceptance remain open. Completed marked
state48 children now clear acquired callback references before real context/audio
release and individual unlink, preserving actual list order and late-failure
prefixes without replay. The renderer consumes their removal; this is marker
retirement, not Ripper death. Prototype PS2 marker/cleanup attribution remains
unassigned, including the additional literal `mound_*` search candidates.
Impact dependencies acquired, still awaiting ordinary composition:
`radial_damage` matches1,692 exact-PC traversal fixtures /689 outgoing requests;
the owned Vimp signal writer has a real source-origin/time contract and installed
constructor/preservation control. Neither is an impact/damage availability provider.
The ordinary Mecc packet now publishes its actual ANM auxiliary-box radial center;
512 native center/impulse controls pass. Canonical enemy-shot/Mecc attribution and
its single-player source gate have1,536 original-callback controls and two-ticket
Wife checks. These publish neither health changes nor a hit-service acknowledgement.
Next connect actual Session list1/health and attributed kind2 hit services with
named FX/audio and retirement. Do not reuse the source-absent nonlethal Mecc path
as a Ripper blast sink or manufacture state77 identity from partial-pistol serials.
Keep pending contact/expiry until those consumers exist; no clear-world fallback.
Current NPC source additionally consumes each real projectile flight's local
ANM clock, persistent epoch and affine, then submits source-skinned geometry to
the common transparent/additive renderer. The installed two-ticket flight control
checks first draw, duplicate-clock refusal, next-step mesh update and cleanup.
Private exact-PC kernel checks match99 non-retiring frames /5,247 words. This is
CPU/asset evidence; a matching GPU projectile encounter remains unverified.
Ground/object impact, expiry, reciprocal damage and source death remain open.
Animated-projectile local GNU build: source `83aade9`, executable SHA256 prefix
`ad3b4d88384d`; receipt and executable digest independently checked. Five The Wife
controls and standard994 Rust /179 ignored,45 Python and strict Clippy pass.
The exact contact diagnostic remains FAILED at the pending terrain contact;
no new GPU projectile encounter acceptance or public preview.
Cooldown/retreat local GNU build: source `857b591`, executable SHA256 prefix
`8c0d5cad92cf`, receipt and executable digest independently checked. Includes the
current-scene flight consumer and class230 modes66/71; no new GPU acceptance.
Earlier current-scene flight local GNU build: source `225f6fa`, executable SHA256 prefix
`b0f1d23f2929`, receipt independently checked; no new GPU encounter verification.
That build passed989 Rust tests /178 ignored and five installed The Wife
controls. Current source additionally connects class230 modes66/71 and acquires the radial
request/signal dependencies, passes1000 Rust tests /180 ignored, the five The Wife controls and one owned-retreat control,
45 Python tests and strict Clippy. The earlier full-contact diagnostic then
reached a pending ground contact after137 flying samples at step2755; the ordinary
missed-shot milestone above supersedes that frontier.
Latest GPU-checked local build (before current-scene flight): source `8e5d72b`, executable SHA256 prefix `865d6ad15293`,
receipt independently checked. This compiles ordinary launch and current
normal-Mecc dedicated contacts, but the exact supplied-input diagnostic still
fails before the ordered static/NPC projectile scene/flight/impacts;
no new GPU encounter acceptance. Standard 987 Rust/177 ignored and four installed
`source_wife_` controls pass; the approach diagnostic is explicitly separate.
Actual Windows menu/render checks on this build enter The Wife twice (tickets1/5,
nineteen body/contact packets each), including its second natural film end,
and release both Sessions to zero entities. The intervening Road Home selection
also admits its authored eight Rippers and fourteen Vimps, without completing
that mission. No Ripper/contact refusal; no reciprocal encounter/death acceptance.
The current rigid scene also includes source-declaration-only identities; do not
fabricate Session actor IDs. Projectile models require their actual skin/ANM.
Earlier GPU-checked contact build: source `c6e363c`, executable SHA256 prefix
`803f9ac4a956`; receipt independently hash-checked. Actual Windows menu entry,
Mecc movement tap, menu return and fresh re-entry pass on tickets1/3, including
one skipped and one naturally finished four-director opening. Each entry has
five completed Ripper body/contact submissions and fourteen Vimps, without a
Ripper geometry/contact refusal. No close-up Ripper visibility, physical encounter,
natural marker retirement on GPU, reciprocal damage or source death acceptance;
no new public preview. Initial sound reservations cancel before playback.
Current source also submits completed class73/230 dedicated collision meshes
and actual animation bounds to the common player/projectile registry, preserving
Session list order across Vimps/Rippers and independent family quarantine.
The four installed The Wife controls and Vimp contact/re-entry regression pass.
Exact PC common event calls return zero for actual absent state2/21/23 entries.
Ripper partial-pistol selection explicitly reports its missing damage consumer;
no Vimp damage callback, health change or kill credit is substituted. Collision
submission is not a completed player/Ripper physical encounter or injury test.
The ordinary approach diagnostic now reaches an actual class230 mode65 after
source target acquisition. The newly connected primary attack bridge constructs
class232 through the real factory, attached-FX preparation, positional sound
submission and current animated muzzle; initial radius/terrain prepare succeeds.
The current-scene flight consumer now advances the actual shot at step2618,
retaining source declaration identities, real controller keys and current Mecc/
NPC meshes. Its separate first-flight CPU control passes on two fresh tickets;
the full-contact diagnostic now consumes class230 modes66/71 and reaches an
actual ground contact at step2755 (about1,593 units moved), after137 flying
samples. That then-pending missed-ground continuation is now bound above; later
local shot-render evidence is separately receipt-bound. Reciprocal damage/death
and the selected mode68/69 close-range attack continuations remain required.
Class73 modes37..39 share this launch bridge but their ordinary encounter branch
has not yet been observed. Launch/flight arithmetic is not a visible attack or damage delivery.
The ordinary controller now provides the actual selected Mecc clip/clock to a
canonical, step-checked dedicated model6 contact producer. It runs the existing
affine/bounds/skinning kernels without changing native channels, health or
readiness; stale/foreign samples and descriptor mismatch refuse, and failed
publication clears the old packet. This removes the Mecc geometry producer gap,
not a complete combat delivery. No new prototype PS2 attribution is confirmed.
The new scene route shares the actual state6 flight/history/query path with the
owned-list API, without a fabricated global vertex epoch or impact provider.
Ground/object/declared contacts and expiry remain pending for real services;
complete native population/interleaving and dynamic static-owner admission stay
unverified. A failed peer packet cannot become an empty-world acknowledgement.
Class230 cooldown/retreat now use actual object time, native cue/RNG ordering,
the current animation threshold and the real class219 marker relation. Marking
mode2 does not acknowledge child callback completion, cleanup or Ripper death.
The private PC controls match485 cooldown and86 retreat callback snapshots;
provided clocks/peer/flat-world inputs do not establish native world fidelity.
No prototype PS2 correspondence is newly confirmed.
Next: connect the projectile's actual ANM/body draw and the reached source ground
impact reactions with genuine radial recipients/damage ownership, then active
popup/dirt/projectile FX and remaining modes (including close-range primary67),
then complete reciprocal contacts, target-to-damage dispatch and combat with
source-specific sounds/blood/death/cleanup. Do not copy Vimp ghosts/meat or force
movement, readiness or damage. Acceptance still requires an identified local
build, a rendered normal-menu encounter, reciprocal interactions, death, menu
return and re-entry, separating supplied controls from actual Windows input.
See docs/OWNED_NPCS.md. No Ripper gameplay availability is claimed yet.

## Delivered preview .12.1 Starving and shared mission progression

Owner direction, 11 November 2026: complete the ordinary twenty-meat return,
source cinematic continuation and next mission, then publish matching main,
Windows preview and dashboard. Runtime `7ae8043`; immutable identities and
acceptance: docs/PREVIEW_NOTES.md and docs/public-preview.json.

Delivered: the normal source collection counter and carried quota feed the
actual authored stationary destination predicate. The exact-build rendered hunt
collects twenty meat, reaches the father destination, completes the shared 2/2
counter, releases the old ticket to zero entities, loads Save Wife, renders its
four-director opening to the actual source terminal and resumes an ordinary Mecc
with cleared meat. Reached-entry bits are saved in the independent sidecar.
No resource, pose, kill, readiness or film terminal is forced. The source has no
separate Starving completion film; the following record supplies the cinematic.

The common method is docs/MISSION_PROGRESSION.md. The parser retains objective
marks/source identity, quota and ordered scenarios; bounded source predicates,
notices and ordinary ticket/film owners are connected. Full native music/precheck,
failure, equipment restoration and persistent-world continuity are not claimed.
The father uses its supported source-selected stationary start pose; live Smartie
animation and general AI remain open. The PC/prototype proximity relationship is
probable, with the AABB/radius divergence preserved; no new confirmed attribution.

Herd admission now follows declarations rather than a Story2 guard. A read-only
census accepts 33 loose worlds and finds herds in 22. Exact-build GPU birth/live
update/draw is checked on Story2 and Story5 (two herds / nineteen world markers plus one mission marker).
Declaration counts are not full gameplay coverage or a census of archive-only
streams. Other character/multiplayer prerequisites and missing markers remain
explicit; no dummy populations are created.

Post-pickup menu cleanup, living contacts (3,473 responses), first death,
three ordinary Mecc/fire/jet/nitro/release cycles, landing, menu lifecycle and
selected cinematic transport pass on this executable. Short OS menu/input/
re-entry checks are separately scoped; the whole hunt uses supplied commands.
982 Rust passes / 169 ignored, 45 Python, fmt/strict Clippy. The separate native
predicate control compares 6,000 supplied contexts without selected differences.
Failed route/render candidates remain private and do not contribute acceptance.

Next, in gameplay order:

1. Test the public Starving loop with normal controls and collect owner feedback;
   retain exact-build evidence and distinguish sustained OS input from pulses.
2. Acquire and connect Save Wife's real rescue/actor conditions and completion
   film before advancing its campaign record. Start each dependency with the
   prototype PS2 lookup, exact PC identity, aliases and independent evidence.
3. Extend common moving/death/equipment predicates, completion-film/non-kind2
   records, failure/restart and genuine native inventory/world continuity.
4. Extend actual non-Mecc and multiplayer population owners only with their
   player/clock/area/audio/lifecycle prerequisites; declarations alone do not
   enable them. General feeding/economy and eligible mana remain separate.
5. Preserve all remaining game scope below. A name, CPU service, source merge or
   asset draw does not complete a gameplay feature or establish fidelity.

## Delivered preview .11.4 - ordinary meat collection

Owner direction, 11 November 2026: continue from prototype PS2 names and deliver
automatic meat collection through normal gameplay, main, public build and dashboard.
Runtime `f92f7ad`; immutable receipt and controls: docs/PREVIEW_NOTES.md.

Delivered: the actual PC quarter-second scan/settled-piece selection and offline
callback consume the normal player's source-owned pose and carried amount at
every ordinary simulation step. Actual pickup cues use the local-player sound
transport. Collected owners retire separately from expired owners without changing
fade, bypassing references or substituting an external-release service. The hint
overlay reads the actual carried count. The exact-build graphical hunt collects
4 pieces / amount 4, retires all 4 owners and observes real muted
pickup sinks. Cancellation after collection, living contacts (3219 responses),
first death, common Mecc cycles/landing, menu lifecycle and selected cinematic
transport pass. These use supplied commands; no current OS gameplay claim.

The lookup and independent evidence yield two probable relationships:
`mecc_collect_food` and `mecc_check_food_chunk_collect`. The latter is a PC primary
block rather than an established function. `vimpchunk_destroy__FP6OBJECT` remains
unassigned. No new confirmed attribution or PS2 layout/signature import.
See docs/MEAT_COLLECTION.md and docs/SYMBOL_NAVIGATION.md. Raw research stays private.

Next, in gameplay order:

1. Obtain owner feedback on normal pickup, aiming/flight and menu re-entry; retain
   exact-build evidence and do not transfer supplied-command results to OS input.
2. Acquire feeding/deposit/economy and their actual mission-objective producers.
   The current no-objective-credit preview branch is explicit, not native mission
   initialization. Eligible Delphi mana remains a separate missing service.
3. Extend mission objectives/progression, other AI and full native Mecc/world
   producers, then replace FX host/terrain/splat policies and verify fidelity.
4. Keep the prototype PS2 lookup before each resumed native dependency, including
   already reconstructed services. A name, CPU control or asset draw is not a
   completed gameplay feature. Preserve the full game scope below.

979 Rust passes / 168 ignored, 45 Python, fmt/strict Clippy. Exact-PC controls:
192 callbacks / 319,008 words, 602 scan plans / 2,007 words; supplied gates/births,
clock and external-release boundaries remain explicit. The initial local candidate
was rejected for collected cleanup; only the corrected executable is delivered.

## Earlier delivery .11.3 - ordinary Vimp collision, injury and death

Owner direction, 11 November 2026: extend the personally tested .11.2 wandering/
sound interaction with player collision, hitboxes, danger, injury/death sounds,
blood, impact/fall recoil, ghost and meat. Preview .11.3 delivers these through
the same normal menu and controls. .11.2 and its owner feedback remain immutable.
Exact runtime `5dbebce`, EXE/ZIP identities, controls and validation are in
the immutable .11.3 release notes. Current identities are in docs/public-preview.json. No script enables gameplay.

Delivered integration:

1. Completed dedicated-slot Vimp collision meshes feed normal player and
   partial-pistol queries, retaining current poses, stable scene keys, nearest
   selection and terrain occlusion. Keys remain distinct from Session IDs.
2. Actual projectile amount, impact and preceding source positions feed damage,
   physical recoil, hurt/recovery and the existing post-switch danger block.
   No stationary/no-source replacement, lowered damage or cleared response state
   enables ordinary hits. Current threat/control words survive the common call.
3. Current-joint wounds own their 50-entry budget and feed the existing
   500-particle renderer. Actual owner positions drive attached audio, source
   loop/reuse bits, exact-owner stops and real sink retirement. Positional death
   cues outlive the retired victim without retaining its owner.
4. The actual full/lite death graph, source assets and reference anchors feed
   separate typed visual keys, shared visual/movement/gravity/terrain kernels,
   retained ghost ANM/state84 and class1117..1119 meat updates/retirement.
   Host-frame FX scheduling, terrain-only contacts and source-owner-lifetime
   splats remain preview policies, not complete native state78/decal admission.
5. The final graphical contact passage records 3534 actual player responses
   with living Vimps and no shots. The hunt records 5 injuries/3 deaths,
   real muted injury/death sinks and rendered blood/ghost/meat/FX. Separate death
   capture, service cancellation, common Mecc cycles, landing, lifecycle and
   selected cinematic transport pass. Commands/clock are supplied. Windows
   gameplay remains unverified after unsafe target selection; no OS input claim
   is inferred from graphical commands or earlier builds.

Historical .11.3 prerequisites (superseded by the current delivery above):

1. Verify sustained ordinary keyboard/mouse interaction when the preview window
   can be safely targeted. Current features are enabled for the owner's normal
   testing; retain exact-build evidence and do not transfer manual results.
2. Acquire actual meat collection/feeding/economy and eligible Delphi mana
   transfer. The real state84 population contains no mana-eligible Mecc; never
   substitute a successful empty-player/transfer provider.
3. Extend complete mission objectives/progression, other staged AI and the full
   native Mecc/world producers. Their current inactive/partial state is retained.
4. Replace declared FX host/terrain/splat policies with acquired native global
   scheduling, physics/object contacts and decal drivers; verify visual/audio
   fidelity independently. Source6f limits the emission window, source5a bounds
   impact-child births, and immediate references remain fixed own0/parent11.

Retained scoped evidence: impulse 768 cases/2,304 velocity words; 300 wound
operations/1,972,200 selected words; 96 directional and 128 rotated-joint cases;
24 ghost deferred/resume cases/1,132 words; 96 state84 branches; eight source skip
preparations and 128 inherited-angle cases/2,176 words. These keep their supplied
inputs and intercepted boundaries. Installed combined controls separately cover
two 6,000-frame entries (three kills, 17 external releases, 276 FX each) and two
12,000-frame 120 Hz entries (five kills, 30 releases, 390 FX each), with no final
FX/meat/proxy/ghost residue. Their external retirement is not a real device proof.
Forty original attached-audio controls verify the loop/reuse branch with supplied
list/upcall/allocator/device/audio seed. Real muted sinks are checked separately.

Prototype PS2 lookup remains mandatory before new/resumed native work. Selected
Vimp names are searchable in source and docs/SYMBOL_NAVIGATION.md; exact PC
attributions remain unknown. Older aliases and private evidence stay findable.
A recovered name is neither a whole implementation nor a fidelity validation.

## Delivered baseline .11.2 - reliable Mecc loop and first living interaction

Owner direction, 11 November 2026: the single integration agent now works in
the background on one ordinary Mecc mission. First verify and repair menu entry,
movement/aim, firing, sustained jet/nitro, release/descent/terrain landing,
return and re-entry. Then connect one actual living actor's birth, animation,
behavior and player interaction through the acquired shared services. Publish
one matching main/Windows-preview/dashboard result when it is testable.

Preview .11.2 now delivers the connected first Story2 Vimp interaction on the
same menu-first Mecc build. Runtime source `0da06b4`; exact EXE/ZIP identities and
checks are in docs/PREVIEW_NOTES.md and docs/public-preview.json. Enter Preview
tools -> Browse all missions -> Mecc -> Starving!, skip the opening, follow the
F8 distance/turn hint and repeatedly shoot near a herd. Ordinary input enables
the component without replay flags. The authored start is roughly 2,000 units
away; no actor is teleported or made ready by the diagnostic.

Actual source herds/markers and terrain, the mission Session, controlled player
clock/position, partial-pistol noise and shared partial-runtime RNG feed guarded
wandering/startle/return callbacks. Completed poses use the canonical renderer;
real positional requests load through the sound registry and actual sinks.
Pending fire/nitro clear on focus/menu loss. The exact supplied-command GPU probe
reaches 44 units from the herd, observes 14 startle entries and 7 returns before
capture, with real muted audio and ready GPU pipelines. Three common Mecc cycles,
separate landing/dust/audio, two runtime lifecycle modes and full selected
cinematic source-terminal/re-entry transport pass. Portable checks: 965 Rust
passes / 162 ignored, 44 Python passes, fmt/strict Clippy and source audit.
Installed two-entry controls separately cover 6,000 frames per ticket, each with
14 Vimps, 259 startles/253 returns, 200 partial-pistol shots and sound cleanup.
These supplied-command/service checks do not certify real OS-held interaction.

Next acceptance: sustained normal keyboard/mouse movement/flight/release/landing
and near-herd reaction/return/re-entry on the exact published executable. Earlier
OS pulse evidence keeps its original build identity. Preserve this gap instead
of closing the objective on CPU or replay checks alone. Further gameplay work:
combat damage, feeding, typed targets, platform contacts, other AI, objectives
and mission completion. Complete native-world population/admission and clock/RNG
interleaving remain unverified. The owned slow-area namespace has no normal birth
action; initial emptiness does not prove absence of native slow areas. Original-PC
clock/noise (1,024 cases), slow areas (384 cases) and mode7 selector (768 cases)
retain scoped private evidence. No new confirmed prototype PS2 attribution.

## Current consolidation - owner direction, 11 November 2026

The main lane now consolidates all available work from Meccs, Delphi, NPCs,
Kabuto and Flick Agent, alone. The result must be one coherent main/runtime,
Windows download and matching dashboard. Review unfinished changes read-only
and preserve each lane's worktree. Integrate/cable the acquired services rather
than stopping after source merges, another Mecc-only snapshot or test counts.

| Lane / shared area | Available work to reconcile | Integration acceptance |
| --- | --- | --- |
| Shared normal input | A short keyboard fire tap was lost on the local next-preview candidate. The host now retains the press until one simulation step; the installed pistol/cooldown control passes. | Repeat actual short taps and held/default-input checks on the final common executable; preserve focus/menu cancellation and native cooldown. |
| Mecc | Existing normal terrain-landing actor/audio/renderer; ordered burst execution at `6760908`; unfinished immediate-child/random-parameter changes. | Review the unfinished source and connect supported impact children, real callbacks/audio/render and retirement from normal fire/contact. Keep fall damage/pain/death and genuinely missing providers explicit. |
| Delphi | Ordered projection/activation, shared look angle, completed ANM body drawing through `cd52866`; unfinished generic-player-shell construction. | Reuse the actual generic/control/camera/player identities and entry ordering, publish projection/view and connect supported physical/animation/input phases. Do not substitute a late reset or a constructed body for admission. |
| NPCs | Guarded state0 references, eventless animation, typed parented callbacks and class230 awakening/marker birth through `55cdae7`. | Compose the actual common caller, parent/child ownership and available population/render services; trace the first genuinely unacquired producer instead of default-success callbacks. |
| Kabuto | Shared profile-camera rendering and pitch/provider ordering through `b39a455`. | Reuse the same camera lifecycle and actual owned body, then connect acquired startup/controller phases. Keep explicit inspection distinct from ordinary input and pending initializer gates. |
| Flick | Canonical virtual-support timed storage and source-scoped cancellation already on main through `ed49d45`; actual skip/natural-completion/re-entry evidence. | Connect the normal dispatcher to the canonical owners and available clock/RNG/physical/render/expiry services. Do not turn an ordinary actor into a virtual support or certify original seed/timing from preview policy. |

Before closing consolidation, account for each item: reviewed source identity,
actual producer/consumer wiring, ordinary menu/controls or an explicitly labeled
inspection route, combined lifecycle and interaction evidence, and the exact
download containing it. Only truly unacquired dependencies may remain as named,
reproducible blockers. Never invent providers or force readiness to hide them.
Keep the complete game scope below. BACKLOG.md remains the detailed authority;
the shared work-selection method is docs/GOAL_GAMEPLAY_FIRST.md.

### Consolidation review and actual remaining producer gaps

The integration branch contains all five reviewed committed contributions and
read-only snapshots of Delphi's generic shell and Mecc's immediate constructor/
preparation work. Original worktrees are preserved. The first combined installed
run exposed a stale constructor-field comparison in the jet renderer; it now
reads current canonical fields/channels. The corrected 60-control installed run
passes, including 1,600 ordinary jet/release/descent/landing steps. The published
common preview .11.1 (`bc730ca`) passes seven GPU scopes, runtime/full selected
cinematic transport, 60 installed controls and actual OS menu/input/inspection
checks. Six manual tickets return with zero entities; normal desktop exit passes.
See docs/PREVIEW_NOTES.md for controls, identities and bounded evidence.

| Area | Result and first remaining producer contract |
| --- | --- |
| Normal Mecc / NPC children | All three special children now execute their acquired state0 history/common callback, ANM references and shared vertex-buffer producer. The renderer has no second channel clock. Full owned primary still needs actual impact, voice, damage-display, fire and collection consumers; the partial normal controller remains separate. |
| Mecc projectile impact | Ordered executor and immediate context/zero-pose constructor prefix are integrated. `effect_burst::execution::Services` still has no canonical live constructor/command/finish backend. Immediate parent/reference placement, contact children and audio must execute in source order; projected spawns or a recorder cannot replace them. Canonical terrain-landing FX remain connected. |
| Delphi | Ordered projection, shared look, evaluated body caches and generic class0/state7 shell are retained. F7 now focuses that initial body through the normal browser, with two actual OS entries and R reset verified. App still constructs a collapsed inspection owner. Cold same-Id retyping now retains common nodes/context through ordered projection and special activation. Connect successful persistent camera/lens startup and that shell path, then bind local-target/physical/held-copy scheduling, scene keys and water. A second player or late reset cannot satisfy entry. |
| Kabuto | The shared inspection camera reads the actual owner's look/size. F7 in free inspection now calls this service using compatible external coefficients; two actual OS entries and R reset pass on .11.1. Actual startup/warm ordering remains absent; `ProjectionReset`, `AnimationCache`, `ProceduralMaterial` and `GeometryRegistration` remain pending. Inspection acknowledges none of them or live input/primary admission. |
| NPC population | All 134 supported Story2 neutral declarations have acquired callbacks, including references/eventless animation; Mecc children now feed the normal renderer. Class230 awakening constructs its actual marker. Live herd/Vimp admission still needs control factor, time/slow-area/noise population and shared RNG ordering. The App has no producer for the supplied installed-test contexts. Class230 later mode62 is not acquired. Do not acknowledge unsupported actors by updating only convenient ones. |
| Flick timed effects | Virtual supports, canonical payloads, scoped expiry children and cancellation are retained alongside normal film ownership/transport. The menu renderer still uses preview timed playback. Migration requires source clock/RNG interleaving and detached-child ordinary preparation, including its acquired `physical_argument_word` and populated environment/footprint services. App has no producer for these native caller contracts. A Rust ID, zero or delta is no substitute; never run two simulations. Per-director seed1 remains an explicit preview policy. |

These gaps were checked against combined Rust callers; they are not new prototype
PS2 attributions. Native acquisition must start with the central method's name
lookup. Published availability is pinned to .11.1 below; failed earlier runs
remain separate from the corrected exact-executable acceptance.

## Normal-path priority - owner direction, 10 November 2026

Follow [GOAL_GAMEPLAY_FIRST.md](docs/GOAL_GAMEPLAY_FIRST.md). Preserve the full
scope below and complete common player experiences before specialized variants.

[Preview .11.1](https://github.com/YYoudi/giants-rs/releases/tag/preview-2026.11.11.1)
is the current common download at `bc730ca`. Start New Single Player Game:
WASD/mouse, right-mouse thrust, Space nitro, left-mouse partial pistol, R view,
Escape return. Canonical jet callbacks and real terrain-landing dust/audio are
connected. Brief remapped keyboard shots, default mouse fire after GUI reset,
jet pulse, view toggle and two normal entries/returns pass on this exact build.
Browse all missions -> Delphi/Kabuto -> free inspection -> F7 focuses each initial
body; R resets. Two actual OS entries each pass, without gameplay admission.
Seven GPU scopes include supplied flight cycles, plume/projectile/descent/landing
and both body inspections. Runtime and full selected cinematic transport/re-entry
pass. Sustained OS-held flight and fidelity remain unverified. Earlier .10 is
immutable and does not contain this milestone's landing/callback/F7 changes.

The first normal-path check is the continuous ordinary Mecc loop: stable real movement/aim,
sustained thrust/nitro, release, visible descent and landing, then entry again.
That whole interaction remains unverified; the 1,600-step installed CPU check
selects descent41 without proving a real-input falling-pose image. Preserve the
first reproducible failure and do not replace this delivery with numeric counts.
Full native impact/health/display/voice/fire ownership remains separately open;
never invent those providers or acknowledge an unfinished native parent.

- Main: retain one common application, verify actual producer/consumer order,
  publish exact receipt-bound snapshots and keep current downloads distinct from
  later source and historical captures. The current .11.1 runtime is `bc730ca`;
  historical previews retain their original identities. Initial-body inspection is not new playable controls.
- Mecc: finish the continuous input/action check and the first concrete visible
  impact/fire dependency. Native actor/FX/damage, sustained firing and firing-pose
  ownership remain missing; countdown or rare-effect research follows this loop.
- NPC: Story2 factory/declaration staging is present in .9, but actual common-world
  callbacks and their clock/RNG/control/environment providers, then birth and
  animation rendering, must produce the first visible interactive herd.
- Delphi and Kabuto: reuse the staged constructor identities. Later initial-body
  inspection remains separate from ordinary controls. Connect the required
  projection/camera/startup/physical/input owners at the real declared start,
  preserving water/contact requirements and pending initializers.
- Flick: prioritize the missing story/transport consumer that blocks ordinary
  mission continuity. The independent 545-source census stays pinned to .7;
  zero complete films are certified. Preserve source completion, actual voice
  ownership and cancellation rather than adding rare samples as an endpoint.

Reports begin with what the owner can actually test, its exact build and controls,
or explicitly "intermediate dependency only" with its first remaining blocker.
After the basic loop, advance NPC interactions, objectives, failure/restart and
progression, then character/campaign coverage and finer fidelity. Detailed domain
inventories and dated evidence below remain authoritative within their scope.

### Later main follow-ups, outside the frozen .9 download

Health/fuel gauges present the existing controller values, with low/critical
colors; a local supplied-command GPU image verifies their initial display, not
real changing levels or native HUD fidelity. Separate local build ec097cb
accepts two actual mouse-fire actions and Escape cleanup; long flight and its
manual projectile image remain unverified there. Initial Delphi/Kabuto body
inspection and external PC camera coefficient reading remain dependencies for
the same live controllers, not new gameplay readiness. Their dated technical
and release notes retain the precise source/build identity and remaining owners.

A separate later build of source `6d34ce5` graphically reaches the ordinary
descent clip41 at supplied step653, with raised arms and jet draws hidden after
release. This is outside frozen .9 and does not verify OS-held flight or landing.
The next delivery remains the continuous ordinary-input loop, not another pose
or numeric catalog.

### NPC prerequisites for the first interactive herd

The NPC lane's selected delivery is an actual Story2 herd through ordinary mission
entry, live callbacks/animation and the common renderer. Current source now binds
the registered Vimp resources and actual herd/marker declaration IDs to the mission
owner; two CPU entry tickets retain one herd/sixteen markers without spawning or
advancing them. The next missing consumer is real common-world callback admission,
including population/clock/RNG/control/terrain/effect ownership. The common renderer
now consumes completed Vimp poses, with an explicit primary-model policy and actor/
ticket asset cleanup. A supplied-callback CPU control reaches fourteen bodies per
entry and updates their meshes across two tickets; GPU and real input/return/
re-entry validation remain open. No public AI map is available.
The initial Vimp contact is now pinned to the actual constructor clear and retained
by the physical owner; owned movement consumes it without an injected predicate.
Later object/threat contacts remain incomplete. Story2's 166-node common roster
includes three parented Mecc children before the herd, 134 other state0 actors and
eleven state23 actors; do not bypass those active callbacks to claim live AI.
The shared nonphysical callback adapter now admits 133 empty-channel state0
neutral declarations, including four with retained reference resources. Its actual
absent-primary guard preserves matrices without a current pose; six PC callbacks
observe zero reference writes and two node projections match 156 selected words.
The selected-cohort source control runs 399 callbacks with supplied clock/control/
force admission. The eventless single-channel state0 declaration now uses the same owned channel,
epoch and reference services: three PC/source callback projections match 999
selected words, including all fifteen reference matrices and a loop crossing.
The installed cohort now admits all 134 neutral declarations /402 callbacks and
checks actual position-buffer consumption. The three typed Mecc children now also
have bounded local common callbacks: twelve PC/source visits match 800 selected
words, and two source tickets retain binding, local poses and retirement guards.
Their parented finalizer marks dirty without publishing a world affine. Parent
completion/attachment publication, other AI families and real whole-world inputs/
admission remain required; loading still enables no default callback or live AI.
The .11.1 consolidation hands normal jet presentation to the completed child
owner. The earlier constructor-snapshot guard
and single animation producer remain required.
The next state23 dependency now has an owned class230 mode0/61 route through the
existing shared prefix/perception/motion machine and actual marker factory. Three
first-callback PC/source controls match 90 selected words under supplied flat
terrain, camera/clock/control, peer eligibility and diagnostic audio boundaries.
It preserves class-specific sounds, the second clock query after context changes,
and the unconditional real marker copy/link without resetting source motion.
Failures retain published prefixes and a marker already born before audio failure;
replay refuses. At this acquisition checkpoint, mode62 onward, live player
pose/vitals/perception inputs, owner audio, secondary/ANM/finalization and
whole-world admission remained open; current Ripper work is tracked at the top.
This historical acquisition enables no
ordinary NPC map and does not acknowledge a completed whole-world actor turn.




## Ordinary Mecc terrain-landing presentation

Actual air-to-terrain contact now requests the canonical source hard-landing
actor, positional sound and shared particle rendering in the ordinary controller.
This is enabled without a diagnostic switch. Local sourceb34e1e2 / executable6923eacb graphically shows the source dust cloud
at the Mecc feet after natural contact, with an actual muted audio sink. Supplied
commands use the ordinary controller; real held-input interaction remains open.
Validate the combined main build; native fall damage/pain/death, slide,
carried/special profiles and full owned admission remain separate prerequisites.

## Prototype PS2 attribution method â€” 5 November 2026

Apply [RECONSTRUCTION_METHOD.md](docs/RECONSTRUCTION_METHOD.md) before every
native-function acquisition or implementation, including resumed tasks in every
character lane. The read-only corpus audit verifies 4,769 literal function symbols;
the reviewed summary confirms three routine identities, keeps two candidate
matches probable and one unassigned. No gameplay status changes follow from names.

- Next Mecc work: retain completed name lookups for the ordinary-camera producer
  and approach helper; carry probable wall/profile candidates and their missing
  PS2 comparisons without inferring types from them. Acquire pre-primary and
  subjective fire timing, positional audio and native mesh/list producers, with
  separate PC/PS2 identities and platform differences.
- The central method records current primary/subjective function
  lookups as unassigned, with their exact PC aliases, current owned Rust
  relationships and missing comparisons. Reuse those identity-bound searches;
  preserve older presentation-module references as historical aliases rather
  than attributing the owned pipeline to that presentation implementation.
- Revisit acquired services incrementally on touch: primary/animation, aim/target,
  collision, physics, wield/projectiles, audio and shared actor services. Preserve
  old identifiers as aliases. Use the central continuation record and the lookup
  tool's profile/alias fields so resumed work retains its exact evidence identity.
  Do not batch-apply naming tables.
- Delphi/Kabuto and cinematic continuations must record the same lookup for their
  next actual functions; resources or an inferred module name prove no controller.
- Recover ambiguous demangling and any useful `.mdebug` types privately only when
  needed; validate layouts against the actual PC build. Retain explicit unknowns,
  rejected candidates and missing evidence in each handoff.
- Publish additional minimal attribution rows only after the central method's
  evidence/confidentiality review. Corpus-wide mapping and type recovery remain
  incomplete; `BACKLOG.md` retains these prerequisites, not a second task database.

## Parallel character work

### NPC and interaction lane

The dedicated NPC lane resumes existing work; see
[OWNED_NPCS.md](docs/OWNED_NPCS.md) for the service inventory and boundaries.

- Revalidate the authored herd -> Vimp birth -> initialization chain on current
  source, retaining terrain/clock/RNG test boundaries and failure quarantine.
  First installed control passes 28 parents / 313 initialized children and 26
  injected terrain failures. Preserve two inactive-parent exclusions and two
  parser-refused world files; they are not empty or fully covered populations.
- Connect herd scheduling and admitted Vimp updates to actual world ownership,
  retaining the acquired ordering: active history prepass before callbacks,
  then successor lookup after each callback. A separate owned Vimp history API
  now avoids per-callback recopying; 256 native helper controls match 2,304
  position/history words, and three source controls retain failure/preflight
  boundaries plus eight Rust-composition frames. This admits no live world.
  Newborn entry now retains constructor histories and composes initialization,
  living continuation, physics and ANM in its first callback. Native controls
  match 32 scenarios / 96 snapshots / 824,168 normalized words, including 448
  first callbacks, within supplied cohort/control/time/terrain/RNG boundaries.
  Two installed controls retain a 14-child source cohort and late required-FX
  failure. A subsequent original-PC-only mutable walk records 2,880 callbacks /
  2,432 history preparations across 32 scenarios; all 448 newborns run in their
  birth step. This acquires neither Rust composition nor whole-world admission.
  Bounded herd/marker common-node dispatch now owns ANM epochs and nonphysical
  finalization with required environment/footprint providers. A composed Rust
  mutable walk matches 32 scenarios /96 snapshots /824,168 normalized words,
  including all 2,880 callbacks and 448 birth-step first callbacks. Five source
  controls retain same-step births, skipped-primary clock separation, affine
  publication, partial environment
  failure/quarantine and stop after lost control. The real environment/platform
  failure control also retains terrain stages through the owned herd adapter.
  Separate empty-ANM controls
  match 128 cases /4,864 words. Next bind actual world admission and phase
  producers around this composition; retain unsupported-actor refusals and
  acquire required threat/feeding/effects/audio providers. Do not impose an
  extra newborn history copy or defer a child through a population snapshot.
  Outer world admission,
  global clock/RNG ownership and active FX/audio remain prerequisites.
  Then acquire threat/feeding services and active effects/audio before ordinary
  mission admission. Preserve existing refusal and late-failure behavior.
- Threat consideration now has a controlled original-PC/Rust helper comparison:
  1,505 cases /9,030 output/read-count words, with priority gates, strict XY
  proximity, ordered peer reads and once-per-noise memory. The isolated owned
  entry retains late writes/quarantine; two source cohort controls pass. Next
  bind response/escape selection to actual owners and caller timing. Response
  dispatch now matches 1,024 controls /28,672 projected words: 927 helper returns,
  75 vector boundaries and 22 action boundaries. The latter are prefix evidence,
  not completed services. Session predicates match 2,840 contexts /5,680 words.
  Vector/route controls now match 676 contexts /22,308 words (393 returns,
  248 required-action and 35 hint/terrain boundaries). An isolated Session adapter now
  publishes actual child/parent/route prefixes and rereads callback changes, with
  failure quarantine and cancellation checks. Six installed controls cover a
  fourteen-child cohort plus callback/failure/owner boundaries. Session snapshot,
  affine entry phase, origin and RNG phase remain supplied. The isolated response adapter now
  binds actual inline physical/channel flags and composes the owned vector with
  the same RNG. Six further installed controls retain terminal callback writes,
  noise targets, opaque bytes, nested failure and cancellation. Priority/signal/
  channel entries and session/noise/affine/RNG phases are declared test inputs,
  not native caller/readiness producers. A separate actual-PC caller control
  injects only the warm signal: 28 animation-unready entries and one completed
  response/vector return are observed without forcing physical/channel flags.
  The captured-helper Rust comparison matches 29 entries /957 words; caller
  binding/tail and Rust whole-primary composition remain excluded. Next acquire
  the remaining caller phases after that helper return. The four-stage active
  block now matches 115 native entries /1,495 state/RNG/control words, including
  a persistent Rust-state comparison with supplied caller motion/clock inputs
  and external draw schedule. One real native source cycle reaches completion
  with only one signal injected and no forced readiness. The isolated active
  Session adapter now owns its arrival timer without an invented constructor zero,
  publishes required-service prefixes, rereads heading callback changes and retains
  terminal action/cancellation effects. Six installed controls cover the owner and
  replay/error boundaries; a separate actual-Session control matches 115 native
  entries /1,495 words with retained outputs/RNG and supplied caller inputs/external
  draw counts. Movement and active response now share one owned lease/RNG,
  matching 115 native contexts /2,070 words with retained commands, scalar/retry
  and active state. The separate movement prefix matches 1,024 /9,216 words and
  117 source entries /1,053 words. Earlier producer gate, obstruction predicate,
  growth/motion/clock inputs and external draws are supplied; do not infer a zero
  constructor contact header. Preserve first-handled versus later growth/movement
  production and bind the earlier caller plus later look/physics/ANM. Story2 is
  the first intended ordinary mission target; no public map currently admits its
  Vimp AI. Establish real population/global/clock/contact/environment and visible
  ownership, then test player interaction, cancellation and re-entry. The mode1 animation selector now consumes owned gait/physical flags;
  1,088 native numeric contexts /39,168 channel words agree, including real blend
  modes and descriptor visibility controls. A declared synthetic idle-turn alias
  covers that absent source descriptor only numerically. One installed control
  covers three actual locomotion resources after owned physics, retained pending
  frame state and ANM replay refusal. Gait/contact inputs remain supplied. The
  growth helper is already reconstructed: the first handled response skips it
  together with ordinary movement. Bind actual movement/contact producers and
  compose the response at its callback point before common look/physics/ANM. Keep
  required action and hint bodies, live session snapshot and typed linked/target
  ownership, active response/mode7 continuation, required
  sound/animation and exact primary call timing; bind world-noise production.
  The Session adapter must publish prefixes before provider callbacks, preserve
  callback writes/retirement and reject stale-owner replay rather than restore
  a working copy after a callback.
  Do not enable fleeing or replace the ordinary primary's refusals from this
  helper proof alone. See `docs/OWNED_NPCS.md`.
- Resume the persistent Ripper primary/perception/attack services, actual player
  target identities, physical/ANM order and required firing/audio/effect providers.
  Do not replace them with a generic new AI or enable unsupported modes.
- Reuse Smartie carry/drop ownership; acquire initialization and independent
  rescue/follow/work/fear behavior separately. Workers/economy, allied squad AI,
  other enemies/bosses and interactive world objects remain explicit scope.
- Keep character-player and Flick changes separate, preserve concurrent shared
  service work, and hand coherent validated runtime patches to main integration.
  No private research records or original data may enter the public repository.

The main integration lane owns combined runtime wiring and delivery, using
[INTEGRATION.md](docs/INTEGRATION.md). Prioritize ordinary gameplay reachability
and cross-lane regression checks over additional stand-alone demonstrations.

Delivery milestone, 9 November: NPC baseline PR #2 is merged and combined Windows
preview `preview-2026.11.09.12` is published with independently verified public
assets. Each build retains its immutable receipts; `docs/public-preview.json`
pins the current verified download separately from newer source progress.
This does not close ordinary native Mecc motion/impact or other-character/
NPC world admission; continue connecting ready services through the common runtime.

The following combined source integration retains Mecc local-voice transport,
landing/directional-air continuation and prepared damage-smoke services alongside
the latest other lanes. The resident now owns bounded wounded-primary smoke with
an explicit source/frame-bound display snapshot. Ordinary App impact/voice/display
binding still needs actual mission gates and pre-world subjective ownership;
prepared smoke is not an active renderer. Resolve the damage-inhibit and separate
suppression-gate producers (historical `cutscene` field), keeping the non-mode-4
authority path distinct from the still
supplied mode-4 delegate. A selected camera mode does not establish a prepared
subjective actor. Preserve these prerequisites when consuming the next Mecc lot.
The 10 November native camera review adds 162 owner-selection prefix cases and
864 full ordinary-Mecc pre-world admission cases (sixty active copies); see
[OWNED_CAMERA.md](docs/OWNED_CAMERA.md). Reference-point status and actual display
activity are separate. Before App binding, complete startup/mode/override lifecycles
and world ordering, resolve the actual owner and model references, and preserve
per-call inactive transitions. These native controls still supply current globals
and resources; they do not establish whole-header Rust equivalence or normal
gameplay admission. The shared mode command and camera eligibility policy are now
implemented in `camera_mode`, with 1,280 native/Rust command comparisons and the
864 admission vectors. `State::prepare_from_camera` connects this policy to actual
Session preparation/inactivity and returns the resulting display snapshot. Keep
profile/scale/projection backends, camera startup/override producers and world
ordering explicit before connecting App damage/fire; the default driver is unchanged.
Activation projection reset and the lens kernel now share that camera state with
mode changes. All 96 native/Rust sequences match 576 invocations /3,456 selected
state/call words; the earlier mode/admission controls repeat unchanged. Resolve
the actual coefficient/input/device producers and caller order before using
this in App initialization. The cold Mecc constructor's projection-reset request
remains pending there. Full player continuity, in-place live type changes and
team/restore branches are not supplied by this shared reset service.
The acquired owner-selection prefix is now `camera_owner::State`, with all 162
native/Rust selections matching. Its Session adapter reads real headers, retains
callback writes/errors and refuses stale/foreign selected owners; `preworld`
connects that checked owner to existing subjective preparation. The source control
covers duplicate classes and owner removal/reconstruction. Next bind the actual
reference-point body, startup/override writers and enclosing world order. Do not
seed unknown camera words from a view toggle or treat editor/equipment-preview
player swaps as ordinary mission startup.
Current profile family/view selection is now Session-bound: 20,580 full native/
Rust controls match 41,160 selection words, including independent controlled
class/state and nonrecursive parent substitution. Its required coefficient catalog
has no default. An external PC-backed coefficient reader now covers all nine
families and three bounded views, matching 44 original getter contexts /88 words;
an actual owned Delphi reset control captures projection requests with supplied
mode/owner inputs. Next bind actual input/device producers and startup/activation/
world order; the reader alone acknowledges no pending projection reset. Preserve
separate current owner/controlled identities and requery after mode/scale callbacks; never cache the first query for the second.
See [OWNED_CAMERA.md](docs/OWNED_CAMERA.md) for the authoritative contract and
supplied boundaries. No ordinary App admission follows from this selector.
The current independently verified download is `preview-2026.11.10.8`, source
`1be8830`. It preserves Flick's immutable .7 lot, the Mecc pistol/smoke services,
Delphi/Kabuto continuations and shared camera prerequisites. Actual offscreen
acceptance includes three 128-frame owned movement cycles, jet lift/fuel and an
active-thrust capture with real muted audio, alongside development/film cleanup.
The pistol renderer now hides true absence during draw and still rejects stale
poses. Replay commands, clocks and mission gates remain supplied; ordinary native
input, idle continuation, impact/display/FX birth and world scheduling stay open.
The .5 manual observations are not transferred to .8. The cinematic census stays
pinned to .7; do not relabel it as an .8 measurement.

The combined `.3` source includes NPC PR #5's history/newborn runtime, cold Delphi
support and the shared camera-mode/Session composition alongside Kabuto and Flick.
Its normal window caption is restored after cinematic retirement; actual muted
menu, double-click/Escape skip, partial Mecc entry, return and second entry were
checked on the exact downloadable executable. Default tests pass 870 Rust cases
(65 ignored); 43 installed source controls retain their declared boundaries.
Keep actual world/marker dispatch, startup/override and suppression producers,
required effects/audio, normal character controls and fidelity open. The native-only
mutable NPC walk on later main is not a completed Rust population scheduler.

The 10 November integration review exercised the published `.13` menu, opening
skip, ordinary Mecc entry and menu return on an independent muted profile. Its
per-emitter ambient step trace produced about 183 MiB of local output during the
session. The detailed trace is now opt-in, lifecycle/error events remain enabled,
and both settings pass the existing silent zero-PCM/gain-zero real-sink controls.
The correction is published in the receipt-bound combined Windows preview above,
with a manual menu/skip/mission/return/re-entry check on its exact executable.
This does not close the
ordinary native jet/descent/landing or held-input/fidelity prerequisites above.

- Review committed Flick, Mecc, Delphi, Kabuto and NPC contributions against actual
  runtime entry points; retain CPU-only and supplied-provider boundaries.
- Wire ready contributions into the shared menu-to-mission application, including
  lifecycle/cleanup and re-entry. Resolve shared-service dependencies without
  weakening readiness or inventing missing behavior.
- Validate combined source, then publish receipt-bound Windows previews and
  accurate dashboard availability. Serialize each publication with outstanding
  builds/drafts; preserve active specialized releases during the transition.
- Current Mecc visual discrepancy: ordinary right-click thrust, descent and
  contact must use the integrated controller/effects, with release and landing
  verified. Historical scripted captures are not proof of that ordinary path.
  Keep incomplete inspection-menu experiments out of the release until reviewed.
  Dashboard capture labels now make this diagnostic boundary explicit; that
  presentation correction does not close the controller integration task.

Each chat works alone in its own worktree and `codex/` branch. The Delphi fork
starts from the current public main, not the older fork snapshot. Keep one menu
and mission runtime; do not create separate character executables or copy the
Mecc controller into another engine. Use an isolated Cargo target per worktree.

| Lane | Scope and primary files | Shared dependencies |
| --- | --- | --- |
| Main integration | Common menu-to-mission wiring, combined regressions, main/Windows preview/dashboard publication | Consume reviewed lane contributions; preserve ownership and evidence boundaries |
| Flick | Cinematic lifecycle, attached/timed effects and source traversal | Shared actors, animation, effects, renderer, audio and menu transitions |
| Mecc (active in `codex/mecc-native`) | Existing `mecc_*` services, owned primary/target/fire, jet/descent/contact and remaining Mecc features | Actor storage, physics, animation, camera, effects and audio; main lane validates ordinary-gameplay integration |
| Delphi (active in `codex/delphi-native`) | `delphi_*`: declaration/resource preparation, cold initialization, land/water movement, energy, then sword/bows/spells | Reuse the same actor and mission services; acquire character-specific callbacks separately |
| Kabuto (active in `codex/kabuto-native`) | `kabuto_*`: declaration/resource preparation, cold initialization, movement/growth, then feeding/attacks/offspring | Reuse actor/world services; do not change Delphi or Mecc rules |
| NPCs (active in `codex/npc-native`) | Existing PNJ/AI work, non-player behavior, scheduling and interactions with the player | Shared actors, targeting, contacts, damage, factions, world lifecycle and player interfaces; coordinate with every character lane |
| Worlds and mission presentation (separate future lane) | Missing building/scenery admission, ambient emitters, loading/briefing flow | Shared scene loader and renderer; coordinate with NPC scheduling and runtime admission |

Formats, actor ownership/storage, collisions, animation clocks, effect pools,
audio and the menu/loader are shared infrastructure, not three character copies.
Prefer character modules and small additive integration hooks. If a shared service
needs a behavior change, preserve other character profiles and validate their
regressions. Merge the latest main before integration, retain concurrent work,
and serialize main/release publication; never force-push over another lane.
BACKLOG.md, PROGRESS.json, generated README and release notes are also shared:
update the relevant rows and preserve other lanes' evidence and limitations.

### Delphi next steps

5 December dialog-backed camera gate: the authored camera's legacy `mode` is the
actual dialog level, distinct from camera mode/view/reference. The ordinary
application now binds one actual launch-owned process clock through menus and
uses its receipts in world signals, Mecc and Delphi components. An actual
frontend-camera gate pushes/pops the dialog stack; pop consumes the same clock
reset and persistent input-context history backend. Missing/ambiguous UI and
late consumer failures cannot acknowledge a successful empty gate. This is one
host frontend gate, not complete native UI/cinematic ownership. The pre-heading
camera reader and actual target/dash consumers remain required. Its context
publication now has a real process-owned character-history backend and an ASCII /
Backspace Bevy message producer. Original reset/append/context bodies match 96
supplied programs with no substituted consumer. Held controls are independent;
unbound text translation cannot become a complete history before actual reset.
The native dialog UI hooks, process-clock reset adapter and pre-heading camera
phase remain required before targeted App admission. The common App
now retains canonical override/owner/status fields through a temporary prefix
borrow, preserves partial failed writes, and reads actual force/reference values
instead of independent constants. The explicit inspection lifecycle invokes the
acquired clear writer; native startup and forced/reference view bodies remain
separate. Forced/nonnegative routes refuse before physical advance. The 96-program
original writer/prefix control records reference requests and stops before lens;
it does not certify reference matrix bodies or ordinary targeted admission. Acquired stack
push/pop/reset/base-level operators now feed a selected-owner Session callback.
Retained records and warning/clock/context ordering remain explicit. The original
256-case control supplies recording consumers; the entered owned-actor control
checks active/empty dialog gating, actual ANM camera/clear, failed-pop prefix and
selection-before-gate ordering. This is a source prerequisite: the common App
dialog/UI lifecycle, real clock/context adapters and shared force/reference owner
remain needed before targeted admission. Do not initialize a missing dialog owner
from a camera mode, a menu caption or a successful recording sink. Pending target/
geometry scheduling, proxy drawing and linked consumers remain open.

5 December persistent item-access provider: actual application launch owns the
spell-quantity bypass independently of camera force/owner override, moves it once
into Runtime and retains its word/uncertainty across menu/mission retirement.
The driver reads it without admitting targeting. Original command dispatcher,
string comparison, session guard and following item eligibility pass 576 supplied
cases; startup zero storage is separately checked. The ordinary CLI exposes no
native writer. Source controls check warm retention and missing/unknown refusal
before physical advance/no replay. Camera selector lifecycle, actual pending/target
geometry producers, proxy drawing and linked consumers remain the dash blockers.
This is a source prerequisite, not a new preview or complete console/startup proof.

5 December source camera-point provider: external immutable metadata plus the
actual camera position/published axis now feed the same preceding-view App
reader. Bounded original dispatcher/fallback controls cover 384 distinct samples
and match 24,576 source words. Device calls, actor/clock/lens and wall providers
retain their controlled boundaries. This supplies one required target provider;
real override routing, target/pending geometry owners, proxy drawing and linked
consumers still block ordinary terrestrial dash. Keep the existing rendered build
and download receipts distinct; this is not another playable-preview claim.

The source follow-up passes 1,185 portable tests, the separate installed original-
point comparison and three App entry/water/re-entry controls, strict Clippy/fmt,
45 Python checks and site export/syntax. No new rendered executable is claimed.

5 December App camera/selection reader: ordinary motion now consumes actual
selected binding and preceding successful normal-camera publication. The camera
and physical clocks have explicit correspondence, while selection, current camera
owner and viewport producer retain independent identities. Three App controls
check scene/buffer correspondence, distinct owners, stale refusal before physical
advance, quarantine and fresh entry. Override routing, actual pending/geometry
providers, proxy drawing and linked consumers remain required before dash
admission; do not treat this input reader as that ordinary action.

Combined source `be347370dc84494766547402510e3fd25f9f8fe2` includes main
`3de136fe`; GNU executable SHA256
`6cd01232ee506539c33d930d4e670fa481220ca2fc6bdd007557727798f6cf8c`.
The 1,182 portable Rust tests, eighteen installed Delphi, three App and two Kabuto
navigation controls pass with strict Clippy/Python checks. Same-binary rendered
slide and two live-descendant cancellation/re-entry regressions pass. Their
twenty/thirty-six camera samples retain the preceding physical frame. Windows
menu/skip/Alt-jump events were observed separately, but later input is unattributed
and that ongoing process is not a completed interaction/re-entry verdict. Keep
the new gallery image, older rendered receipts and public preview scopes separate.

5 December composed targeted/water entry: the owner can now retain both prepared
resource profiles in one component frame. The actual shared post world/stop sink
is used once before reserve/items; the ordinary dry and water entries keep their
guards. The new installed control covers single post timing, real immersion and
boost, supplied terrain return, following typed-target activation/sequence and
failed splash sound/no replay. Its sequence clock advances even on empty passes;
pending source ANM/splash contexts and voices have explicit cleanup. Terrain,
inventory/perception and request sinks are controlled. This removes an App wiring
prerequisite, but the normal driver still lacks actual local-target providers,
proxy drawing and linked consumers. Do not mark the dash or full Delphi goal
complete from this component control; no new rendered build is claimed.
Two following physical frames consume the produced movement. Portable Rust
tests (1,178), eighteen installed Delphi controls, three Delphi App and two Kabuto
navigation controls pass, together with strict Clippy and 45 Python checks.

5 December shared world guards: the existing Kabuto notification context is now
shared with Delphi, preserving the old API and decisions. The solo landing adapter
uses the acquired offline authority branch; damage/owner sound remain unprepared.
Owned movement checks the actual notification guard before transport, so its
offline installed control no longer supplies a successful notification callback.
Ten complete original-PC cases agree on offline authority/notification separation
and network guard decisions, with offline actor/peer reads excluded and network
headers unchanged. Prototype PS2 attribution remains unknown. Actual App target
selection/viewport, proxy drawing, linked physics, override/sequence/post-world
consumers still block ordinary dash; no new rendered build or public preview is
claimed by this source dependency.
The 1,178 portable Rust tests, seventeen installed Delphi controls, three Delphi
App and two Kabuto navigation controls, strict Clippy and 45 Python checks pass;
the actual movement control keeps its original-PC owner prefix and no-replay
checks while requesting no offline transport.

5 December owned linked helper: the actual running caller's position/reserve,
lazy eligibility and shared current Ripper shape now feed real proxy construction,
flags and retained manual matrices. Cost rejection needs no facing cache, health
or selected identity. Six caller cases plus a real Kabuto final-effect/constructor
role control pass; three complete original-PC helpers match new/reused proxy and
unaffordable outputs, with unchanged unrelated headers/payload words. Target
choice/reserve, flat terrain and selected identity remain controlled. Other
families' shape providers, actual mission selection/viewport, proxy drawing,
linked physical, override/authority/notification/sequence/post-world consumers
remain required. This is not ordinary dash, native scheduling or fidelity; do
not close the full Delphi objective on the linked/proxy CPU dependency.

Combined source `6b7acdfef8ef5f852b47c2b539ceffb2d98f6dc5` includes main
`e555c1dc`; its GNU executable SHA256 is
`b32db8ec012e2cadf9fb1faac5a61d78d6486cf9b2d12262136372f089e45dbb`.
The 1,177 portable Rust tests, seventeen installed Delphi controls, three App
entry/water/re-entry and two Kabuto navigation controls, strict Clippy and 45 Python
checks pass. Same-binary rendered slide and two live-descendant cancellation /
re-entry regressions pass under supplied commands. Inspected endpoints show the
partial water/back view and menu, not new target/dust pixels, Windows events or
fidelity. The private ten-member draft passes integrity checks with distribution
assessment pending; no public preview changes on this component milestone.

5 December owned Ripper scalar: pending selection now reads the actual primary's
independent retained field by default, with no speed/opacity/zero fallback. An
installed near case runs the primary and real motion/terrain-finalization/bounds
producers before typed pending publication; the far primary rejects without
asking for unfinished geometry. Missing/failed primary and unfinished accepted
geometry retain failure/no replay. Two complete PC primary controls and two
23-actor selectors agree on compared outputs and lazy order. Camera/perception,
clock, absent contacts and caller window remain supplied; secondary/ANM and App
admission remain separate. Other target families, mission selection/viewport and
linked/proxy/downstream consumers still prevent ordinary dash. Preserve that
boundary rather than treating this owned component as a completed player action.
Combined source `cb98e1bb` / executable SHA256
`038f7d27404b2cb6b85a3375a510de9132ad33f82713d2a7219fa89b85c574f2`
includes main `e609f1c2`, preserving the shared Ripper path primary and house
owners. Fifteen installed Delphi and combined portable/App/Clippy/Python checks
pass; post-merge native comparison inputs remain identical. Its rendered Delphi
slide/live-descendant re-entry regressions pass on that exact binary. The private
draft passes integrity verification; these are not App targeting/dash, Windows
events, a new public preview or the complete Delphi objective.

5 December retained resident bounds: pending selection now defaults to the
completed resident environment's cached box. Five installed caller cases check
initial/moving/primary geometry, stale/missing refusal and cleanup; three valid
outputs agree bit for bit with the full original PC writer and cached transform.
Only six bound words change in those native controls. Descriptor/affine inputs
remain supplied from the installed source control; this does not prove native
world scheduling or ordinary dash. Other target families, mission selection,
scalar, linked/proxy and downstream consumers remain required. Do not refresh
geometry during selection or substitute a fresh mesh computation for its cache.

Combined source `f35b5e07` / GNU executable SHA256
`e0c671a277b6c591d787bb8805c0a8eede8b8733de17b3d215696d97bb8d350a`
retains main `0429264` and passes Delphi full-slide/live-descendant re-entry and
Kabuto standing/running-jump menu regressions on that same binary. Combined
portable, installed Delphi/App/Kabuto, Clippy and Python controls pass; the
private draft passes integrity verification. These regress existing runtime
paths, not App pending-target admission, Windows events or native fidelity.
Continue live selection/scalar/other-family bounds and linked/proxy consumers;
do not close ordinary dash or the full Delphi objective on this dependency.

5 December owned pending selection: the running local caller now consumes the
actual common list, owner pose/preceding facing and lazy owned eligibility. The
whole-list control exposed an absent held state0 damage owner; cold class669
construction now retains the independently verified common allocation store
once before publication. Eight poisoned-storage PC constructor cases pass.
One 25-actor Source/PC search agrees on chosen identity, five selected-player
reads and scalar/bounds order, with unchanged original headers. Viewport,
scalar/cached bounds and caller kind/window remain supplied; this is not their
live production or App targeting. The installed caller checks first ties,
threshold rejection, actual typed pending publication, missing required services,
retained failure/no replay and cleanup. Thirteen target/movement and three App
entry/water/re-entry regressions pass. Next bind actual mission selection and
live scalar/bounds owners, then linked/proxy/override/authority, notification,
sequence transport and post-world display. Do not infer a current cached box
from mesh geometry or constructor storage. Ordinary dash remains unavailable.

Runtime `3fcfa3e`, executable SHA256
`3572bd197c4435dc284174fe1a4d2d00f9dd35c20e2fa557e7883be93d3ec15d`, regresses
the existing rendered full-slide route and two live-descendant cancellation/
re-entry cycles with real muted voices and clean old draw/audio ownership.
This does not validate pending-target rendering, live boxes or ordinary dash;
the new pending path still requires its explicit world providers.

5 December common-source harmonization: the Delphi branch now incorporates
main `9ea3384`, retaining the shared NPC/pub-health owners, mission progression
and Kabuto controller. Common body refresh preserves current completed poses,
model-change remounting and topology checks for both characters; audio resolves
their distinct views and canonical actor owners. The Delphi installed draw
fixture now starts with the real mounted vertex topology rather than empty
meshes. Twelve installed target/movement controls and fourteen combined App
entry/water/Kabuto/NPC/pub controls and three further Mecc/Ripper/platform
regressions pass. Runtime `57fea9c`, executable SHA256
`324254c0ea2794af04f033eee9ee5b9cd5cdce73df7536d05bf18c5df46efcf9`, passes the
rendered supplied-command full slide, two live-descendant cancellation/re-entry
cycles and Kabuto standing/running jump menu re-entry on the same build. Its
Windows attempt fails activation twice before input; ordinary-device acceptance
remains open. OWNED_DELPHI.md retains the exact scope and visual limitations.
The public .12.05.1 download and all gallery comparison receipts stay pinned.

5 December owned candidate readers: the pre-physical filter now binds actual
header/class/exclusion/position fields, acquired health owners and lazily required
selected-player context/facing. Physics/busy guards consume the owner's real
fields. The viewport control uses these instead of three scripted booleans.
Twelve admitted owned decisions agree with the original PC on 24 return/selector
read values; controlled context/combat writes and supplied selection stay explicit.
Unknown health stops a required query with retained candidate/failed phase and no
replay. Twelve installed target/movement controls pass. Before App targeting,
bind actual mission
selection, pending/linked, target scalar/bounds, override and remaining item/
authority services, notification, sequence transport and post-world display.
Do not invent cold/live health, scalar or bounds for an unacquired owner, or close
this gameplay objective on these field controls. Ordinary dash remains refused.

5 December target providers: the running local caller now has separate normal
camera terrain and viewport candidate routes, using the preceding owner facing
cache without reading held-child caches. An installed three-step terrain/mesh
control retains cold/previous ownership, nearest selection, separate points,
independent selector reads and cleanup. Actual item eligibility/default/context
availability replace that control's scripted rejection; original-PC/source
agreement covers 858 cases / 1,716 selected values. Special item world bodies
remain refused. Camera/override, pending/linked readiness and physical floor are
still supplied there. Wire actual mission camera/geometry, pending/eligibility,
override, remaining item and authority services, notification and sequence
transport, plus post-world display consumers before enabling ordinary dash.
No new App targeting admission, native world proof or Windows download is claimed.

5 December common-runtime display: the mission driver now prepares the acquired
display state before physical/copy work from the actual preceding camera owner
and mode, and supplies it to the water/landing copy-history entry. Three installed
App entry/water/cancellation/re-entry controls pass with frame and fresh-lifecycle
checks. Normal entry may correctly leave the display inactive. Lifecycle channel
initialization remains explicit preview policy; post-world display animation,
placement and rendering remain unconnected. Next connect actual target/readiness,
notification and sequence transport plus those display consumers before enabling
ordinary terrestrial dash. This is runtime plumbing, not new OS-input acceptance.
Runtime `07e935a` also passes receipt-bound rendered full-slide retirement and
two cancellation/re-entry cycles with both particle/render descendants live.
Old draw/audio owners release with no missing assets; normal mode0/view0 keeps
the display inactive. The exact executable receipt is in OWNED_DELPHI.md.

5 December pre-world display dependency: `delphi_display` borrows the actual
owned alternate model, retains preceding animation channels and publishes the
camera-owner/activity gate without mutating the source actor. Four independent
PC/source steps agree on 172 selected values, including explicitly supplied
inter-frame channels. The three installed movement controls now use the actual
producer rather than a supplied successful boolean; the new display control
also passes. Native startup, actual camera lifecycle/post-world display, target
queries, notifications and audio sequence ownership remain unfinished. Wire those
consumers into the common App before admitting ordinary terrestrial dash. This
bounded dependency does not establish ordinary input, rendering or fidelity.

5 December retained slide follow-up: the common App owns the real context,
two-channel emitter, local loop sink and dust/rubble descendants. Its binding
uses the effect's own sampled reference after ANM, with the actual parent affine
and scale. A live-owner control found premature generic voice retirement;
transport now recognizes the actual canonical emitter independently of a
presentation mirror. Build `9611552` passes natural slide/voice/particle retirement,
two active-emitter menu cancellation/fresh-entry cycles, two further cycles with
both source particles/render owners live, and water-jump/re-entry. All old
mission, particle draw and audio owners release with no missing assets. These
are supplied-command runtime controls, not Windows input or native global order.
A side capture from the earlier `6798db5` shows a small rubble fragment; clear dust
feedback remains unverified, and that image is not sustained-audio evidence.
Three installed slide controls, 1,143 portable Rust tests and 45 Python tests pass
in their stated scopes. Constructor/selector comparisons are in OWNED_DELPHI.md;
earlier landing selection retains 160 cases / 196,000 words and required damage gates.
Next finish clear dust and earned hard-landing feedback, fall-damage authority/
body/owner sound, actual target/display producers, ordinary dash, HUD, combat
and spells. Do not close this gameplay objective on these bounded controls.

5 December owned terrestrial component: the explicit targeted entry now binds
actual typed pending/active targets and shared sequence handles to physical,
copy, post/reserve, item activation and secondary/zero-ANM phases. Native/source
owner prefix: three frames / 2,781 selected words agree, including the first
active physical step. Recovery animation/command selection: 80 isolated cases /
97,800 words agree. Source controls cover linked reserve movement, foreign-pool
refusal, retirement, retained late failure and cleanup. These use supplied
query/display/notification/audio boundaries and do not deliver ordinary dash.
Next connect actual landing effects/damage and display/target/authority producers
to the common App driver, then combined water/HUD/real input/render/audio/cleanup.
Do not replace missing providers with successful requests or close the gameplay
objective on these component controls. Existing Windows/gallery receipts remain.

5 December movement metadata dependency: immutable terrestrial movement constants
now come from the supplied debug-reference executable's checked read-only data
section, with no supplied probe constants or bundled fallback. Fresh native/Rust
movement comparison: 512 cases / 623,104 words agree. Other layouts refuse until
acquired. This reader does not open the active physical profile; bind actual
target/sequence lifetime and active physics/reserve/copies/landing next.

5 December target-selector dependency: `delphi_target_selection` and external
sword-row metadata now cover the active movement/strike animation decision and
completed-strike serial/control bookkeeping, including an already-matching clip.
96 isolated native/Rust cases agree on 117,218 words and unchanged RNG. This
component does not execute a strike body or open the active physical profile.
Next connect actual target/sequence ownership and active physics/reserve/copies,
with the real landing branch and its required effect/damage consumers. The
existing common Windows build and public download retain their receipts.

5 December owned copy-tail integration: source `9f4aa31` now applies the actual
Session copy/held sampler before common post and secondary processing. It replaces
the final constructor-array hide, retains ordered prefix effects and skips a held
object rejected by the acquired lookup. A constructed two-owner control validates
inactive short-circuiting, supplied active sampling, late failure and cleanup.
The exact Windows build passes shore, water-jump and two boost cancellation/
fresh-entry rendered regressions; four independent owned trajectories retain
native cohort/RNG/request/stop agreement. OWNED_DELPHI.md pins the receipt.
Ordinary active dash still refuses: next bind actual readiness/typed targets and
sequence ownership, active force/secondary/reserve and copy callback scheduling,
including the real landing branch, then HUD/combat. No active copies or energy
gauge is delivered by this source follow-up; the public download is unchanged.

5 December copy-history dependency: `delphi_copy_history` now implements the
required terrestrial physical tail's pose/channel sampling and copy/held
visibility stores. Two isolated native/Rust controls agree on 1,280 and 1,920
samples, including heading wrap, clip/blend branches, display suppression and
history exhaustion. Native-produced history is the supplied boundary of this
sampler control, not an owned full-frame trajectory. Next bind the actual typed
copies to active physical/secondary/reserve scheduling and the real target/item
producer. The common physical driver still refuses terrestrial active movement;
no dash, rendered copies or energy gauge is delivered by this CPU dependency.

5 December terrestrial-dash dependency: all 576 native/source activation calls
now agree, including 48 complete new-sequence constructions through the real
shared Rust sequence pool and duplicate retirement (701,946 compared words).
The older control stopped those 48 cases at constructor entry. Supplied target
positions and offline/null-device boundaries remain explicit; pending queue
creation is not playback. Ordinary target readiness and typed active targets,
then physical/reserve/HUD scheduling, remain the first runtime blockers. The
current playable source build and public download are unchanged.

5 December held-boost shore follow-up: exact `cac290b` source build passes the
common source-start route, 54 boost frames and 32 consecutive physical dry frames
with the request still held, ordinary ground selection, actual owner sound stop
and restored held visibility flag. No bit is cleared to bypass the selector;
only the prepared boost profile admits the acquired post-reset bookkeeping state.
The new dashboard image and exact receipt are in OWNED_DELPHI.md. A 128-frame
independent sloping-grid native/source comparison agrees on all compared cohort
words/RNG/stops; the three prior boost/parameter/jump sequences are rechecked.
Same-executable active boost, ordinary water-jump and two boost cancellation/
fresh-entry rendered regressions pass. Supplied commands; Windows input and held
attachment pose remain unverified. Next connect terrestrial dash/reserve/HUD,
then combat while retaining the complete target/post/held/world/campaign scope.
This is a source candidate; the .12.04.1 download remains unchanged.


5 December swimming-boost source follow-up: exact `5f2f408` common build now
passes active boost and actual looping owner sound, first release/stop, ordinary
water-jump regression and two active-boost/voice cancellation/fresh-entry cycles.
The normal player/body/camera remain; every menu return releases mission/audio
owners. OWNED_DELPHI.md pins the build and three dashboard captures. Three
independent 256-frame native/source owned sequences agree on compared cohorts,
RNG and sound/stop order, including a boost jump and supplied positive timer cycle.
This wet timer is distinct from terrestrial energy; no energy gauge is delivered.
Next acquire the ordinary boost-to-shore transition while still held, preserving
its real bookkeeping/held reset, before terrestrial dash/reserve/HUD work. Keep
Windows input, broader variants, materials, combat, complete target/post/held/world
schedule and campaign acceptance open. Source candidate only; .12.04.1 unchanged.


5 December ordinary swimming-jump follow-up: source `781014c` now passes
one supplied jump after 32 actual wet frames in the common rendered application,
60 dry frames, return to swimming and a second real splash/actual muted owner
voice. The first effect retires and the same player/body/normal camera remain.
The receipt and dashboard image are pinned in OWNED_DELPHI.md. Two independent
256-frame idle/forward native/source controls agree on the compared cohorts and
RNG. Windows input remains unverified. Next prioritize ordinary water-movement
turbo/energy and its visible feedback; retain specialized jump variants, combat,
materials and complete primary/target/post/held/world scheduling. The full goal
stays active. Earlier milestones below retain their own build identities; the
.12.04.1 download is unchanged.


Fast-water source follow-up: the ordinary driver registers the real named
context, selects/submits its owner sound, then activates the canonical class966
actor in a later host world phase. Prior bodies use real shared world services,
SKN/ANM positions, vertical fade and the common particle renderer. Native/source
constructor comparisons agree on RNG order, 46 numeric header words and 65
payload words, retaining typed pointer ownership. Source start plus supplied
movement/jump reaches 215 wet frames and 42 splash draw packets, actual gradient,
expiry, live-effect cancellation and fresh entry. Shared smoke regressions pass.
These lifecycle checks are source/asset controls. Exact build `6dc2a59` now also
passes two receipt-bound rendered command probes: visible canonical splash and
real muted owner-voice start/follow, then 215 wet frames, splash retirement and
first dry contact. The later exact `7d26fa5` rendered build also passes two
live-splash/actual-voice menu cancellation and fresh-entry cycles: no remaining
mission entities, particle objects or active actor voices, six then twelve actual
owned asset removals without missing handles. OWNED_DELPHI.md pins both builds
and their evidence boundaries. Windows input remains unverified after the actual
`6dc2a59` menu was observed but the tool failed to activate its window twice.
Do not repeat identical activation attempts without changed desktop/provider
state. Next prioritize the common water-jump action before deeper turbo/combat
work. Host phase cadence and the explicit portable finalization policy do not
prove native world scheduling.
Water jump, turbo/energy, combat, materials and the full primary/target/post/held
schedule remain part of the full goal.

4 December swimming source candidate: the same mission driver now applies
ordinary wet forces, actual sword swimming animations and ordered held visibility.
Its source Rstory1 route passes slow entry, 235 wet frames and return to land,
owner-bound sound-stop submission, cleanup and fresh entry. Independent native
controls compare complete owned cohorts on 128 swimming and 128 sloping-shore
frames, including stop ordering. Commands/grid/time are supplied in those native
controls; the installed route uses actual authored terrain and static meshes.
Neither establishes new OS input or full fidelity. The common audio queue owns
the stop consumer; a submission is not backend completion. Required splash still
refuses. Rendered entry/swim/first dry contact now pass on source95bbbb1 with
receipt-bound gallery copies and common stop processing. New Windows input
remains unverified after activation recovery fails. Next acquire actual splash
transport, water jump and turbo/energy while retaining real-input acceptance. Full primary, combat
and campaign remain open; no new download or complete mission readiness.
The older physical refusal at frame 246 below is historical and is superseded
for this slow entry by the connected ordinary swimming path.

The common App now connects the REAPER keyboard/mouse profile to the same
mission-owned physical component, evaluated body meshes and retained normal
camera. Local build `5a2e158` checks actual Windows menu entry, cinematic skip,
brief forward/right inputs, Alt jump/ground return, mouse camera response,
F6 free/resume and two clean mission entries/exits. Sustained held input and
aimed collision remain separate acceptance. Default physical WASD corresponds
to ZQSD on AZERTY; bindings remain configurable in the Reaper options.
The installed entry control exercises this actual driver for 32 steps on each
of two tickets. Physical scene preparation now tests source eligibility before
decoding cold geometry, avoiding refusals from eleven ineligible Rstory1 actors;
eligible missing geometry still refuses. Prepared animation effect contexts are
retained and reported, without scene/audio transport. Water, turbo, combat and
the complete target/post/held schedule remain required. This is a local source
candidate, not a new downloadable preview or complete mission admission.

The next water dependency now has a checked decision component: original-PC
controls compare the immersion splash threshold/position and ordinary/alternate
force arguments. The real physical component consumes that decision but still
refuses the wet frame. Bind actual splash/audio, held-equipment transitions and
water animation consumers before admitting swimming; do not turn a parameter
plan or a required request into a successful callback. See OWNED_DELPHI.md for
the control boundaries. Existing dry local-build interaction evidence is unchanged.
The installed shoreline route exposed the camera's blanket below-zero refusal
at physical frame 200. A 512-case original PC branch control now checks the
living/dead floor distinction, consumed by the shared normal camera with actual
personality and physical damage fields. Low-level interfaces without those
owners still refuse. Further direct calls after a camera failure are quarantined
before another physical advance. Continue with the physical splash/audio and
swimming animation consumers; these components do not admit wet gameplay.
The checked source route now reaches that physical refusal after completed
frame 246, with no splash required for its slow entry. It preserves the last
snapshot without publishing it as current and checks quarantine/cleanup/fresh entry.
Combined local source `62581bd` includes current main's Mecc/pub, NPC and Kabuto
contributions. Its scripted body render passes with a manifest-bound display
copy. New Windows input acceptance remains unverified after window activation
failure; the earlier `5a2e158` manual evidence keeps its separate receipt.

The shared body renderer now refreshes its existing mesh vertices and lit camera
parameters when it receives a newly completed Delphi physical-frame snapshot.
The installed source-entry control exercises this consumer across 32 steps on
each of two tickets. The complete required primary/target/post/held schedule
remains separate from this mesh control and the bounded Windows checks above.

The common App now defers the ordered Delphi entry until the matching world
scene and real source-view upload buffers exist. It constructs the generic
shell before declarations, applies the source world pose, copies the live start
marker and retypes that same owner through projection and initial body creation.
The normal-profile inspection camera consumes actual source terrain and twenty
eligible initial rigid meshes in Rstory1. Its camera cohort excludes declarations
the acquired camera walk cannot visit; unresolved eligible geometry still refuses.
Installed controls verify both matrix uploads, retained failure, no replay,
cleanup and fresh entry. The entry component's initial inspection and the later
partial motion preview do not establish complete native startup/global-reset provenance.
The next delivery is the shared primary/target/physical/held/evaluated-body loop
with actual input, water/contact/effect producers and visible movement. Full
gameplay admission remains unavailable. No new downloadable preview is implied.

The world reader now retains ordered command39 pose words and indexes. The
generic shell can consume the last explicit index-zero declaration before its
required camera update; missing/inherited and non-finite poses refuse without
camera side effects. Nine installed declarations agree with the original PC's
36 copied words, offsets and indexes. An installed owned-shell control retains
the real camera-provider boundary and failed-entry ownership. A fifth normal-
camera component profile also consumes this source pose through retained same-Id
activation and following view updates, with supplied clock, flat world and sinks.
This is declared
source preparation and an entry component, not complete world loading or camera
startup. Upstream global state and inherited/default producers remain separate;
do not replace them with the older supplied control inputs.

The cold entry now has an ordered live-marker consumer after generic camera
startup. It selects the first eligible actual source marker, copies position,
angles and all seventeen stored cache words, and preserves shell history and
common-list identity. Retyping retains the copied raw cache on the same player;
auxiliary children do not inherit it. Stored marker caches may be stale: this
copy neither recomputes them nor certifies a current evaluated affine. Installed
controls cover ordering, stale storage, missing cache, no match, replay and
cleanup. One PC/Rust component sequence agrees on 335 root field/cache words and
all fifteen list orders at three checkpoints, with supplied marker caches,
camera transport and matching disabled blending. Cache production and complete
loader/camera startup are not compared by that sequence. Its continuation now
compares all six first-ray words with the PC's actual held lookup, matrix dispatch
and normalization. The owned target caller consumes the copied owner cache while
held/reference storage stays constructor-zero; it records this provenance
separately from evaluated affines. An installed sequence connects actual marker,
shell replacement, first targeting, physical/held placement and following-frame
targeting. It retains required local-context and stale-cache refusals; clock,
camera transport and flat world remain supplied. App still needs the real ordered entry/scheduler and source scene/water/
input providers. This is a CPU dependency, not newly available Delphi gameplay.

The acquired fresh generic shell can now be replaced by Delphi with its same
Id and retained common registration nodes. Context one survives into copies and
held bindings; projection still precedes history/special/animation and the root's
class registration follows completion. Two PC/Rust component observations agree
on 9,502 field/payload words plus contexts and all fifteen list orders across
three checkpoints; installed controls retain failure/replay/cleanup boundaries.
This is an intermediate dependency only. App still needs the actual successful
persistent camera/lens startup before this replacement, then the existing full
primary/target/physical/held-copy and source scene/water/input producers below.
The observations deliberately stop the generic entry at a required provider and
run type activation separately; they do not acknowledge complete startup or
ordinary Delphi controls. No new playable preview is claimed.

The required generic camera and type-projection callbacks now have a bounded
normal binding in `player_camera::Normal`. It borrows the same mode/owner/chase
state across retyping and queries live viewport/depth parameters for every
projection. One PC/Rust sequence agrees on five projections, three views, root
fields and retained chase values. Its normal context, fresh chase boundary,
pose/clock/input, flat/empty world and device sinks are supplied; installed
controls preserve failures and cleanup. App must still produce real startup/
reset provenance, direct normal context and world/renderer consumers and schedule
this path before the full player loop. This does not deliver ordinary Delphi.

Held placement and the following target ray now admit the actual inherited
local context after a completed controlled parent frame, retaining same-Id
allocation and parent/header/binding context agreement. A 64-step PC/Rust
component sequence agrees on 510,528 normalized header/reference/payload/list/
ray words and RNG, including return to its supplied flat floor. The extended
eight-owner installed control protects mismatched/unknown/stale contexts and
retains prior frame/reference/cleanup refusals. Source-world admission, full
primary/world/child-ANM scheduling and real menu/input/render remain separate.

Current observable delivery: enter a Reaper mission through the common menu,
retain the actual declared Delphi owner/held/copy group, then connect supported
keyboard/mouse movement, jump and camera. **Construction is now connected:**
`delphi_declared::Factory` and the common loader retain the actual constructor Id,
including late failures, with source-template shell history and declared placement.
The actual initial body now reaches the common renderer through a scratch channel
snapshot; a source-bound offscreen Rstory1 image confirms it is visible with the
declared-start inspection camera. This does not mutate world ANM/affine caches.
A completed-phase body consumer now uses the actual shared ANM/model-buffer epoch,
refuses stale/failed/future phases and invalidates after another actor replaces
the shared model buffer. The partial motion preview now calls this evaluated
consumer on the shared owner; the complete Delphi scheduler remains required.
These component controls are distinct from the bounded graphical/input checks above.
The next runtime gap is actual projection reset and the complete first primary/
physical/camera/input driver, held/copy placement and live animation consuming this
same owner. An ordered pre-special projection checkpoint is now available through
`construct_declared_with_projection`; the required callback precedes history,
children and initial animation. The current collapsed diagnostic path records
`Pending` and cannot be promoted with a late reset. Delphi now publishes its shared
look angle at the acquired prefix and binds physical/manual and ordinary camera
consumers to that value; no body-scale or rotation alias is substituted. Next supply actual shared
camera owner/mode/device providers through ordered fresh entry, then the complete
first primary/physical/input loop. Confirm source start and contact/water prerequisites; do not teleport or force state to make a dry slice.
Main integration owns combined delivery. No ordinary Delphi controls are newly
available; the source-backed App control uses an all-unlocked test menu mask and
proves staging/roles/re-entry, not user input or campaign availability.

The authored camera now uses the common typed override owner and common mode
selector; 512 original writer/predicate programs match 81,920 selected words.
Actual source-backed activation, clear and failure update that same selector.
Keep startup, descriptor/owner resolution and viewport pose epochs explicit.
Do not spend the next task on rare camera variants ahead of the entry gap above.

- Implemented: `delphi_resources::Resources` projects the actual kind-3 mission
  marker, class fields, state template and body/state specifications. The shared
  declaration helper takes an explicit expected kind; the existing Mecc entry
  remains kind 2 only. A source-data check on Rstory1's selected mission passes;
  source resources and probe outputs remain private. This is resource preparation,
  not execution of movement or a playable controller.
- Implemented: `delphi_special::Factory` constructs the ordinary class and its
  cold special phase, including the auxiliary-copy/held-object group and initial
  equipment. Thirty-two native/Rust cases match 127,692 normalized header,
  payload and ordered-list words; six declaration-reader controls pass. Owned
  reference/replay/failure/clear checks pass. See docs/OWNED_DELPHI.md.
  These are CPU controls, not complete player initialization or live integration.
- Implemented: the surrounding cold local-player fields restore class scale,
  transfer supplied history, reset pitch, select the initial animation and set
  activation after special construction. Thirty-two native/Rust cases match
  123,792 normalized words across full actor headers/payload and ordered lists,
  with both blending modes and varied copy/equipment/frame inputs. Projection
  reset is explicitly pending. Prototype PS2 naming was searched; attribution
  remains unknown pending independent algorithm/caller review.
- Acquire projection completion and mission frame producers, then copy/held-object
  callbacks and normal player scheduling. Dynamic live retyping is not admitted.
  Preserve unresolved work explicitly; neither an allocated state-3 payload nor
  a completed special phase is a fully initialized player.
- Implemented: Delphi's first-primary physical initializer loads its seven
  declared physical parameters, preserves the acquired opaque inline word,
  stores scale, clears controls and applies the signed upper limit. The shared
  inline default kernel is reused by Mecc. A separate owned Session entry binds
  physics presence without pointer emulation and rejects replay/foreign profiles.
  The original initializer matches 256 seeded native/Rust controls (311,552 full
  header/payload words). This does not execute motion, a complete primary turn
  or copy callbacks; these are still the next controller dependencies.
- Implemented: the standalone Delphi jump/hold/release kernel, including impulse
  gates, launch latch, context-dependent hold acceleration, source-ordered inline
  request reduction, local-time countdown and release flags/height. It reuses the
  shared object-local clock. Native/Rust controls match 3,543,904 full header/payload
  words across 864 scalar cases and 64 persistent sequences (2,048 steps).
  Contacts, orientation/rates, context and external motion remain supplied
  boundaries; gravity, trajectories and Session/live-controller consumption are
  not implemented by this kernel.
- Implemented: owned ordinary dry physical/jump/ANM/history composition uses
  persistent Rust velocity, terrain/world contacts, affine state, class-shared
  event descriptors and the actual 80-record history ring. The generic ANM core
  is shared with Mecc without broadening its admission. Sixty-four continuous
  native/Rust steps match 510,144 normalized words across all 22 actor headers,
  reference buffers, full owner payload and fifteen ordered lists. Real class
  animation bounds are applied on both sides; commands, flat terrain and time
  are supplied boundaries, not native velocity/trajectory outputs. This executes
  the entered primary prefix, jump and physical body, not a full primary turn.
- Implemented: the owned dry sword locomotion phase composes physical/history,
  the acquired secondary selector and a second zero-time ANM pass, preserving
  latched jump states, random idle/walk variants and clip-based reselection.
  Six continuous 256-step native/Rust cases match 12,243,456 normalized words
  over all 22 actor headers/reference buffers, owner payload and ordered lists,
  plus shared RNG endpoints. Rust owns its trajectory, contacts and history;
  native snapshots are outputs only. Clip identifiers are supplied definitions,
  checked against the owned class resources; no original mode table is bundled.
  `delphi_animation_definitions::Definitions` now reads both equipment columns
  from two independently inspected external PE data layouts. The shared bounded
  reader preserves Kabuto's three existing layouts. All 188 identifiers per input
  match the inspected data references; a retail-metadata replay retains the
  reference-profile behavior. No original tables or executable are bundled or run.
  Other Delphi executable layouts remain unacquired; header recognition is not
  authentication or execution proof for every build.
  Impact/slide effects, nonordinary actions, water and equipment changes remain
  explicit unsupported boundaries. This does not execute the full primary.
- Implemented: the manual heading/look kernel matches 2,531 supplied-boundary
  cases / 488,483 header words in Double53. Its explicit owned controlled profile
  composes entered prefix -> heading/look -> jump/physical/history -> secondary
  -> zero-time ANM. Five 256-step comparisons match 10,202,880 normalized words
  over 22 actors, references, payload and ordered lists, plus shared RNG endpoints.
  Controls cover signed input, wrap/clamps, pause/unpause with held jump, variable
  global time and ordered slow areas/owner exclusion. Look stays actor-owned;
  actual class rotation rates and source-position object time are consumed.
  Paused physical work keeps first ANM/history but skips integration/placement/
  new rates/forces. Three-owner lifecycle/profile/quarantine checks pass.
  Automatic target heading, full primary and live admission remain pending.
- Implemented: controlled body pitch/roll alignment follows jump and precedes
  physics, retaining the acquired conversion factor, shortest-turn normalization,
  object-local time and paused-frame ordering. Four 256-step tilted-start cases
  match 8,162,304 normalized words across the complete 22-actor cohort and RNG
  endpoint. Scalar verification separates 3,484 original-instruction emulator
  cases from a 3,964-case hardware arithmetic translation; the documented huge-
  angle emulator discrepancy is excluded from original-instruction parity.
  Special pose inputs do not implement water detection, swimming or turbo.
- Acquire paused positional-event lazy transform production before admitting
  events needing an absent/stale affine cache. ANM preserves cold absence and
  the older cached pose during body settling; no placeholder matrix is used.
- Implemented: the common owned reference-camera sampler and Delphi's local/mode
  gate, current-reference/animation1 fallback, reset/retained-view and supplied
  target branch. A 2,048-case cached-reference arithmetic comparison matches
  36,864 matrix/lens words. The frozen authored-camera profile now executes the
  callback inside the controlled Session phase after the prefix and before heading,
  sharing the ANM epoch. Three 256-step combined-entry compositions match 6,137,856
  normalized actor/reference/payload/list/override words plus exact RNG. Fallback
  sampling advances the shared ANM epoch. Mode/aspect/local-owner and self-target
  are supplied boundaries; target selection, viewport production, production
  full-primary ordering, normal camera/render/mission wiring remain open. The
  four-owner lifecycle check covers profile refusal, unconsumed invalid inputs,
  foreign targets, retained completed camera effects and replay quarantine.
  Fifteen repeated legacy controls preserve 30,608,640 words and exact RNG.
  These APIs do not admit live Delphi controls or establish visual fidelity.
- Implemented: the owned ordinary third-person/direct-angle camera slice binds
  the completed controlled actor's pose/look/flags and reuses the common camera
  kernels with Delphi's distance policy. Scalar controls match 5,566 cases /
  11,132 words; the complete native normal entry matches 768 steps / 14,592
  pose/chase/cache words with floor excluded, no-hit walls and captured final
  view arguments. A separate class-2 control preserves 768 steps / 14,592 words.
  The immutable base profile loads read-only from acquired external debug data;
  no table or executable is bundled. Source-data checks exercise 64 owned camera
  updates and pre-provider frame/profile refusals. Full camera dispatch, target
  selection, dynamic profile/FOV/projection, underwater floor, angle smoothing,
  shake, real world providers and renderer/mission wiring remain prerequisites.
- Implemented: common lens transition/scaling and finite PC perspective kernels,
  composed in source order. Controls match 25,091 lens cases / 50,182 words,
  9,720 projection cases / 184,680 words and 1,571 complete lens-to-matrix calls /
  31,420 words. Debug and optimized probes repeat the same native inputs.
  Actual PC profile/kind helpers execute in controls; profile FOV, input flags,
  viewport and depth terms remain supplied boundaries. Only device publication
  is skipped. Override preserves the transition; projection refusal retains a
  completed lens update. No renderer or visual-fidelity claim is made.
  The next composition below binds the ordinary profile selector and invocation
  order. Actual input/viewport/depth producers and the common Bevy projection /
  coordinate adapter remain pending. Full dispatch and alternate branches stay open.
- Implemented: the owned local class-3 mode-zero ordinary view selects external
  base/scaled profiles, then executes lens, projection and direct-angle pose in
  source order. The actual native dispatcher branch matches 384 invocations /
  14,976 words across three persistent sequences. A separate 384-call control
  executes original view/cache math and matches 23,424 words, with each next Rust
  depth input produced from its own prior Rust view. Initial cache remains supplied.
  Device publication is skipped,
  walls are no-hit and final view arguments are captured. The source lifecycle
  adds 64 composed owned views with actual actor fields/kind and pre-provider
  refusal checks. Completed lens/projection effects survive later failure and
  cannot replay. Actual input/viewport/depth producers, initial view, complete
  dispatch and renderer/mission scheduling remain prerequisites; no live Delphi
  admission or fidelity status changes follow.
- Implemented: the frozen controlled dry post-physical profile restores the
  physical reset after first ANM, then runs post-placement timing/global clearing,
  paused empty-context cleanup, ordinary non-strike handling, secondary and
  zero-time ANM in source order. Reset controls match 1,536 cases / 12,288 words;
  complete dry post controls match 1,232 cases / 1,500,576 words. Two persistent
  256-frame owned comparisons match 4,081,152 words across 22 actors and exact
  shared RNG. Reset controls supply the post-ANM boundary and a null sound bank;
  composed controls supply commands/time/flat world and external metadata.
  The five-owner lifecycle adds 64 post-profile updates and late-failure retention /
  no-replay checks. Held visibility and sound-stop providers are explicit;
  authored-camera/post composition, real input/view/audio producers, equipment,
  active cleanup, spells, strike/hit routes and full-primary scheduling stay open.
  See docs/OWNED_DELPHI.md. This does not admit live Delphi or certify fidelity.
- Implemented: the acquired reserve callback preserves delay/recharge/cap/drain,
  cancellation order and repeated actual object-time queries. Complete original
  controls match 2,280 cases / 2,774,760 words; 64 movement/splash entry prefixes
  match 77,888 words without acknowledging those services. The frozen dry passive
  owned profile composes physical/reset/post/reserve/secondary/zero-time ANM;
  two 256-frame, 22-actor sequences match 4,081,152 words and exact RNG. A sixth
  source-data owner checks 64 updates, supplied recharge inhibition, wrong-entry
  refusal and completed-prefix retention/replay quarantine after late failure.
  Active-control/immersion admission, real linked-actor movement, nonempty context
  retirement, splash, activation and actual recharge-inhibition production remain
  open. No active turbo, live Delphi or fidelity promotion follows.
- Implemented: the frozen owned item/absent-auxiliary tail composes acquired
  inventory selection and actor-local/global timing after reserve, before
  secondary/zero-time ANM. Two native controls match 1,358 complete callbacks and
  690 required-action entry prefixes / 2,492,416 words, with ordered slow areas.
  Two expanded 256-frame, 22-actor sequences match 4,081,152 words and exact RNG.
  A seventh owner checks 64 updates and retained late auxiliary failure/no replay.
  Actual common-list hidden/state/owner gates execute; eligible state-90 copy,
  distance, held/interaction services, active item/spell actions and nonempty
  auxiliary resources remain open. Mode/participant/owner identity context stays
  supplied. No live Delphi, networking or fidelity promotion follows.
- Implemented: finite target/fallback movement arithmetic and source-ordered
  activation services. Native/Rust controls match 512 movement calls / 623,104
  full words, plus 528 complete activation calls and 48 sequence-constructor
  entry prefixes / 700,992 words. Sound-sequence context identity is acquired;
  it must reuse shared audio ownership rather than the attached-effect pool.
  The generated `Cycle` label is corrected to `TargetMovement`. The actual
  readiness-off return is wired into the owned item adapter. Ready activation
  still needs the actual readiness/pending-target producer, typed active-target
  lifetime, sequence construction/retirement, providers and active physical
  scheduling before admission. Existing-sequence/offline/empty-held/null-bank
  controls do not establish those integrations or live turbo/water fidelity.
- Implemented: acquired debug normal held-cache publication with actual position
  history and held-origin target ray, using shared affine/reference arithmetic.
  The zeroed constructor reference buffer remains distinct from evaluated poses.
  Native/Rust controls match 768 rays / 4,608 outputs and two 256-frame, 22-actor
  sequences / 4,084,224 header/reference/owner/list/ray words and exact RNG.
  Seven-owner lifecycle adds 64 publications and stale/reference/replay/failed
  parent refusal checks. Actual aim-point and candidate queries, readiness and
  typed target/sequence lifetimes are next; full world order, alternate locks,
  child ANM and nonempty footprint/source-version paths remain unprepared.
  No live Delphi or fidelity promotion follows from these geometry services.
- Implemented: the acquired Delphi candidate predicate matches all 512 original-PC
  finite-profile cases. It uses the raw owner-affine column and actual current-player
  identity, without a team restriction. The shared query accepts an explicit
  required policy before geometry while preserving common hierarchy exclusions
  and existing Mecc policies; two synthetic ordering/refusal controls pass.
  Its owned geometry and scan bindings are implemented below; acquire readiness,
  native phase/camera/inventory producers and typed lifetime before live admission.
  This CPU dependency does not enable live Delphi or establish fidelity.
- Implemented: the selected-owner held query resolves actual typed candidates
  through the shared current-affine/bounds/collision-model/posed-buffer provider.
  Original-PC controls match 256 source-resource contexts / 2,124 output words,
  ten targets, 448 geometry visits and 140 mesh visits. Native headers/references,
  lists, bounds/LOD and posed indexed triangles are supplied; native vertex
  production and world timing are unverified. An installed-data lifecycle checks
  pre-frame/pre-held, epoch/future/stale/presentation-parent/foreign refusals,
  unchanged owner payload, repeated results and clear. Range is explicit in this
  lower-level API; the scan below binds acquired range/terrain. Produce readiness
  and typed pending/active target lifetime, then bind movement/audio/physics in the
  actual primary order. No live Delphi or fidelity promotion follows from the API.
- Implemented: the completed-frame target scan reads actual selection and shared
  source definitions, supports held and camera/viewport routes and preserves the
  separate terrain intersection, query point and final aim point. Original-PC
  prefix controls match 256 contexts / 4,677 words, 128 per route, 72 terrain hits,
  23 targets, 408 geometry visits and 173 mesh visits. Native gates/initial flags,
  pose/reference/list snapshots, grid and views/posed triangles are supplied.
  Bank-backed range controls match 256 cases / 512 words and 216 selector cases.
  Installed lifecycle checks viewport use without held cache, held refusal, frame/
  epoch guards, unsupported ranges, unchanged payload and cleanup. Inventory/held
  transitions, camera/viewport production and actual primary/world/child-ANM order
  remain unbound. Default-kind semantics are unknown and refuse; no guessed weapon
  fallback. Next: typed pending/active target publication and readiness, including
  source power/comparison ties and optional retarget/proxy paths, then real movement/
  sequence/audio/physics scheduling. No live Delphi/fidelity promotion follows.
- Implemented: linked-readiness cost/prefix, its distinct eligibility policy and
  target-proxy matrix match 2,048 original-PC/Rust contexts / 12,288 words.
  Preserve stored f32 squared distance and the wide cost comparison, incoming
  readiness on insufficient reserve, actual selected-player context and raw
  affine column. Direct class3d4/state78 birth reuses common resources without
  inventing FX origin/physical initialization; 156 selected normalized words
  match one original birth. Three concurrent source constructors, clear and
  re-entry are checked. Headers/context/rates/dimensions/dispatch and native
  resource/heap setup remain supplied. Next: actual typed pending/active target
  producer/lifetime, optional Kabuto relationship and retarget, owned proxy
  update/retirement and complete readiness/primary composition before movement,
  sequence/audio/physics scheduling. No live Delphi or fidelity promotion follows.
- Implemented: the complete acquired readiness helper now composes required
  typed target/relationship/proxy providers, preserving cost-before-retarget,
  readiness-before-eligibility, both flag stores and identity-before-shape.
  Complete original-PC controls cover 256 contexts, 32 proxy updates and 16
  retargets; Rust matches 6,144 normalized state words and 2,048 provider-count
  checks. Native source-backed allocation executes; Rust composition-control
  constructor/storage callbacks and target/physical/relationship inputs remain
  supplied. A late-shape refusal retains all prefix effects. Next: acquire the
  actual relationship producer and bind owned target/proxy lifetime, mutations,
  retirement and caller-phase guards; no live target assignment or world admission
  follows from this CPU composition. Never recompute cost after retargeting.
- Implemented: the separate viewport/current-bounds-centre selector reuses
  readiness eligibility and matches 768 complete original-PC searches, preserving
  perpendicular ranking, strict limits, first-tie order and wide/stored projection
  boundaries. Its signed range-mode guard matches 1,024 original calls; both
  actual argument-preparation sites match 130 executions using source GData and
  64 variants. Current headers/list/bounds/view inputs remain supplied. The same
  search feeds distinct caller relationships, not one interchangeable target.
  Next: bind the Delphi scalar writer below, acquire other actor writers and actual target
  publications/lifetime, then bind proxy updates/retirement and primary/world
  order. The range-mode guard alone cannot decide readiness or activation.
- Implemented: Delphi's current target-scalar writer matches 513 original-PC
  contexts, preserving shared-mode/link/context gates, source global parameters,
  wide distance and stored lower comparison. Eight negative-zero cases agree.
  In 128 supplied four-actor schedules, independently calculated Rust production
  and target search match 640 native output words (512 scalar intervals / 128
  searches). Registers, headers/links/current-player, positions, bounds, viewport
  and schedule remain supplied. The relationship is now independently acquired
  as physical support: the common location wrapper/contact output feeds a required
  class/context resolver, with unknown nonzero keys refused. A separate 320-case
  original-PC/Rust composition matches 3,840 exact control/position/scalar words;
  floor/plane error is below 0.00000012 within a 0.002 absolute budget. Frozen
  support retention and reset-before-contact are preserved. Single-object traversal,
  prepared geometry/model/part eligibility, headers and the collision-then-scalar
  schedule remain supplied; no same-frame order is inferred. A further 512-context
  control executes the original list walk, radius writer and bounds helper instead
  of supplying their results: 4,608 control/radius/scalar words and 910 ordered
  contacts agree exactly; geometric error stays below 0.00000012. Membership,
  prepared geometry/model/part eligibility, headers and schedule remain supplied;
  active traversal, floor contact and excluded terrain bound this control. Source
  inspection finds the support class in some world catalogs. Its packed class
  attribute is now implemented in the shared field loader: 512 original dispatch/
  defaults/termination/base-copy programs match 31,744 projected words, including
  neighboring writes and raw operand high bits. Three Delphi mission catalogs
  now prepare those fields; an installed control retains ordinary constructor
  refusal. An explicit cold support factory now uses the shared staged Session
  constructor: eight original-PC creations agree on 1,584 normalized header/
  payload words and 32 ordered registrations; Rust repeats with three world
  catalogs selecting the same source template. Payloads are private and immutable
  model/resources shared. Failed construction, source release, clear/stale IDs and
  re-entry pass; current geometry/physical access remains refused. Pointer/UID
  storage is normalized, UID matching-table/counter and retained source/heap/
  texture policies supplied. Native state-payload cleanup is checked; full actor/
  list retirement is not compared. Next: acquire that state's first-update
  initialization, context/geometry producers and complete lifetime, actual scene
  key registry and phase-correct owned
  header publication, other actor
  writers and caller/world/ANM timing. Do not equate scene keys with Session serials,
  conflate support with held/surfacing relationships or substitute zero for a
  missing provider. Target/proxy lifetime, main integration and fidelity remain open.
- Implemented at the CPU boundary: auxiliary-request prefix selection matches
  2,048 original-PC contexts, including 158 selected requests, 1,890 exits and
  4,410 tracked field/list reads. Original authority helpers execute; command
  buttons remain distinct from actor control flags. Rust checks 4,410 required-
  provider failures and 336 snapshot-budget refusals. Native prefixes stop before
  the selected action; neither action completion nor a full primary is claimed.
  Next: acquire typed auxiliary/related-owner producers, current list12 ownership
  and lifetime, then wire this prefix before physical/secondary work. Preserve
  the current Session refusal until those owners and required action services are
  bound; do not replace list12 with the general list or conflate the relationship
  with physical contact/attachment. This does not admit live Delphi.
- Implemented: the periodic proximity continuation preserves authority, stored
  countdown/wide comparison, ordered state/context/damage/anchor filters and first
  candidate semantics. Rust agrees with 2,048 original contexts through 2,024
  returns or 24 first required-action boundaries /7,656 tracked reads/helpers.
  Successful active placement/network effects remain outside this comparison.
  The explicit owned physical/item/proximity/secondary profile matches 256 native
  component iterations /2,040,576 normalized words across 22 actors and the final
  RNG. Profile mismatch, counter persistence, late-error quarantine, clear and
  re-entry pass. Clock/flat ground/commands, metadata and a recorded sound-stop
  request sink are supplied; this does not stop voices or admit live interactions.
- Implemented: the shared post-primary dependency-order pass uses actual typed
  attachment parents or state-62 copy owners and retains registration identities,
  reverse memberships and other lists. All 1,024 original-PC/Rust supplied graph
  controls match object/registration order, including duplicate registrations and
  parents outside list0. Budget/provider failures retain moves; Session traversal
  is quarantined until clear. An actual cold Delphi group with deliberately
  permuted registrations checks ownership, cleanup and reconstruction.
  Native-only four-tick whole-cohort tracing observes held placement after the
  primary/secondary/ANM pass. Wire this phase around the actual startup and
  per-frame cache producers; do not reuse constructor-zero or previous-phase
  caches as current evaluated poses. Full world scheduling and target/readiness
  publication remain unbound. See docs/OWNED_DELPHI.md.
- Implemented: `delphi_local_target::advance` now owns the local caller's reset,
  cooldown/proxy, geometry/aim, pending/item and readiness/action sequence over
  required providers. Distinct typed candidate/highlight/pending/item/proxy slots
  and terrain/query/display-point lifetimes survive partial failures. All 2,048
  original caller contexts match 47,104 projected words /16,978 tracked events;
  injected provider failures retain the corresponding prefix. Geometry, view,
  item, linked-helper and final range results remain supplied. Original inline
  math executes in 465 cases; 27 reject reusing the linked helper's narrower
  squared-distance profile. Bind this caller to the actual Session pre-physical
  epoch and real providers, including item-target writes and target/proxy
  retirement. Keep completed-frame query guards until that phase ownership is
  established; then compose active targeted physics and compare full turns.
- Implemented: the local caller now publishes actual Session scalar state and
  distinct typed target/proxy slots in an owned pre-physical phase. The next
  physical step consumes it once; the frozen profile requires the first producer
  too. Stale, replayed, running and failed phases are refused. Late writes and real partial proxy construction remain owned, with
  incoming-reference protection and cancellation/reconstruction checks. Linked
  physical consumers remain refused. Three installed controls use scripted
  geometry/providers; they do not establish normal perception or gameplay.
  A 256-turn native trace locates sixteen activation calls in the post-physical
  item phase, including the readiness-off guard. The owned component retains
  motion before its required activation-service refusal. Next: bind actual
  geometry/camera/item services and wider linked consumers, then activation and
  active physics in this order. Do not move activation ahead of physical motion
  or simply remove the existing active-control guard.
- Implemented: the running local caller can now read explicitly cold constructor
  or preceding completed held-cache rays and invoke actual shared candidate
  geometry. Four original source-loop samples plus 768 supplied-cache controls
  match all 4,632 ray words. Installed checks cover evaluated held references,
  real source-backed candidates and refused early/missing cache production;
  ordinary completed-frame/geometry guards remain. Terrain and view in these
  controls stay scripted. Next: bind actual terrain and viewport/camera services,
  remaining item/linked consumers and full primary/world ordering. A phase-bound
  held query alone does not enable ordinary Delphi gameplay.
- Implemented: the running held-route terrain provider now consumes actual
  cold/preceding held caches and the shared static terrain query. Its raw point
  write remains separate from hit presence and incremented clipping distance,
  including misses. Original-helper controls match 384 cases /2,304 selected
  words with supplied flat height/plane results. Three installed terrain resources
  exercise actual reader/query and candidate composition plus retained late
  failures; camera/items/time and physical floor remain supplied. No-sample
  output locals stay unacquired. Next: actual viewport/camera production and its
  two selector reads, dynamic ripple, item/linked consumers, then active physics
  and enclosing primary/world/menu order. No ordinary admission follows yet.
- Native-only full-primary diagnosis now completes 256 whole original bodies
  after the retained initialization/generic entry with declared world/view and
  projection/OS/TLS boundaries. Its same-input trajectory differs from the old
  component sequence after target readiness is produced. An inherited zero-
  readiness assertion belonged to that component harness; it was removed from
  the whole-body acquisition without changing native state. Prior component
  comparisons remain scoped to their explicitly acquired sequences.
  Prioritize actual local target/aim/readiness publication before camera/manual/
  physical work, then active movement's physical profile and the remaining
  continuations. Compare full owner/cohort/RNG cycles before menu admission;
  do not force readiness absent or present, nor treat component agreement as a
  completed primary. Typed auxiliary/list lifetime and geometry remain required.
- Compose the surrounding full primary, camera/target/item producers and
  auxiliary callbacks against the acquired complete selected
  actor iterations. Native-only acquisition now traces 3,009 original primary
  calls and 576 phase calls without changing the original 64 final cohort states.
  Three additional 256-step selected-owner controls cover landing, return to rest
  and both random idle variants, with all 22 actor snapshots retained. Supplied
  Windows TLS/error APIs permit the original CRT lookup and RNG instructions to
  run; the earlier missing-environment stop is not a game defect. This is not a
  Rust full-controller comparison. Preserve Delphi's latched jump states and
  source-ordered post-physical secondary/second-ANM selection rather than copying
  Mecc locomotion. Acquire the remaining camera/target producers and callback
  composition with owned state, then water entry/exit, swimming and turbo/energy;
  compare controlled continuous cycles before admitting live controls. Reuse
  shared terrain/collision/input services with the acquired character parameters.
- Connect the validated controller through the existing selected-mission path,
  camera/HUD/audio and return/second-entry cleanup. Then acquire combat and spells.
- Keep Delphi movement/campaign roadmap rows at `todo` until actual runtime
  integration exists. Resource loading alone must not change completion status.

### Kabuto next steps

Work in playable slices, in this order. Native research follows the first actual
blocker in the next slice, rather than continuing adjacent functions by address.

1. Menu-to-mission selection and visible Kabuto at the authored start, with actual
   initialization services. The common loader now selects the declared character
   marker and stages Kabuto's acquired cold group instead of requiring the Mecc
   player preparer. An installed Kstory1 menu request reaches the actual common
   spawn, retains its player identity and passes cleanup/second entry. This source
   composition uses the constructor's existing history; native marker relocation
   and complete caller history remain unverified. All four initializer gates stay
   pending. The initial current-channel body now reaches the shared lit renderer
   (31 source subparts), with actual textures/pose normals and stale-owner guards.
   The earlier Mecc-shaped inspection camera cropped the head. Later source adds
   an explicit mode-1 profile-camera inspection using the real owner, external
   coefficients, separate look angle and size gain. Its reviewed GPU capture on
   `1799a51` shows the textured head/horns in frame. Lower-body placement remains
   unverified. Floor/chase/wall queries are deliberately outside this unclipped
   kernel; no missing provider or initializer is acknowledged. This is a static
   scripted inspection, not normal mission admission, live ANM or input.
   **Next blocker: the actual
   Kabuto camera/profile/projection producer and initializer/startup consumers.**
   The shared external catalog now exposes the actual signed pitch and position
   coefficients. Mode commands accept the signed look angle without changing body
   scale; the size helper and camera coefficient adjustment pass 328 scoped
   original-PC/Rust cases with supplied owners/modes. This remains a CPU dependency.
   Produce actual startup owner/view/look-angle state and projection before
   acknowledging any initializer; neither a recovered profile nor a supplied
   mode command establishes ordinary camera startup.
   Source now retains the separately initialized owner look angle and routes
   shared mode commands into that exact Session actor. The cold image reader
   supplies inspected initial camera words (including PE zero-fill); an installed
   cold-owner/profile/projection control passes with no substituted body angle.
   These are loader-image/cold-prefix inputs, not verified mission-entry globals.
   Next: the common runtime must own the persistent camera state, run actual entry
   writers/selection and publish the projection/view before initializer admission.
   Complete that normal entry before walking/turning; do not substitute an
   inspection fit or a forced readiness event for the native camera contract.
2. Actual input, walking and turning through the common world, camera and
   collisions; then jump/landing and continuous-session exit/re-entry checks.
3. Attack, capture and feeding with real target/lifetime owners.
4. Growth, with the corresponding body, collisions and camera changes.
5. Remaining variants and exceptional paths. Acquire them earlier only when a
   preceding playable slice actually depends on them.


- Implemented at the standalone CPU boundary: the resource-driven action prefix
  preserves its three distinct exits, definition-flag filtering, captured
  interaction identity and separate related-position source. Low/mid-resource
  comparisons retain wide squared distance; the full-resource route reloads the
  narrowed local and consumes the actual bounded draw. Per-target class flags,
  pose snapshots, reserve/meter/counter stores and selected definition remain
  source ordered. 1,024 original-PC/Rust controls match 980,271 words, including
  195 declared mutating status entries and a discriminating rounding pair.
  This is not the complete action policy or its Session/world admission.
  Eight complete native cold primaries additionally identify the caller's actual
  scratch writers: a shared temporary carries different resource/clock/flag
  values at successive frontiers. Do not replace that provenance with a universal
  zero/time default or relabel supplied scratch fixtures as natural admission.
  Next: acquire the remaining flagged and animation-policy continuations,
  including held/target handling, lifetimes, clocks, effects and created actors;
  join the earlier query/reaction branch in full primary order. Preserve the
  existing component exits and all initialization/history prerequisites.

- Implemented at the CPU/owned-Session boundary: the complete acquired
  post-selection continuation orders transient actor marking/link clear, local
  camera selection, 21 UI availability requests, two linked damage/limit checks,
  retained flags and gated position notification. 512 original-PC/Rust controls
  match 1,873,051 words, including service order and retained mutating entries;
  123 external camera-range words match separately. The real native marker,
  widget flag setter, camera request/pose/lens stores and ownership guard execute;
  camera sampling, target-status, sound, rate gate and transports remain declared
  entry providers in this comparison. Typed Session links remain separate from
  pointer-normalized payload cells. The adapter reuses actual channel/counter,
  damage/class-limit, generic marking and shared reference-camera services.
  Its installed composition reaches 509 tails, refuses three unacquired held
  exits, samples six real authored poses and observes 256 declared position
  entries. Late UI refusal/removal retain effects and prevent replay.
  Next: acquire earlier action/scratch/definition admission and connect actual
  link event producers/retirement, camera/UI/rate/transport backends and common
  world order. The standalone native comparison is not a whole source-frame
  comparison; the installed composition supplies world backends explicitly.
  Completing this component does not acknowledge the enclosing primary/history
  or any of the four initializer gates. Ordinary Kabuto remains unavailable.


- Implemented: the locomotion/idle selector preserves lateral-before-longitudinal
  priority, captured earlier behavior/activity/wrap, lazy target-class access,
  required definition data, every PC bounded draw and ordered start/stop requests.
  Its notification word can alias the retained clock or a separate temporary;
  completed packet/world writes survive late errors. 1,024 original-PC/Rust
  controls match 1,104,014 words. The Factory/Session adapter independently matches
  512 source-owned contexts / 247,956 words, with actual fields/reference bank,
  external definitions and required declared RNG/sound/network providers. Three
  installed controls cover success, late sound refusal and owner removal.
  The caller supplies earlier scratch/admission; other-relationship presence,
  live RNG/TLS ownership and real sound/transport outcomes remain prerequisites.
  The shared gate now preserves signed-negative and unchanged-slot exits, and
  resolves reference speed before an eligible request reaches the real shared
  animation setter/ANM. Its 4,096 original-PC/Rust controls match 266,240 words;
  512 owned contexts retain the earlier resource slot rather than rereading live
  channels. Of these, 509 reach commit and three retain the held-reference exit.
  A continuous native selector -> gate -> commit comparison matches 409,086
  final words, including 256 declared notification entries and 1,120 ANM
  dispatcher visits. Earlier actor/scratch/resource data, existing PC RNG/TLS,
  sound/transport mutations and the test's separate commit eligibility context
  are supplied. No intermediate actor/animation/reference/epoch/RNG snapshot is replaced;
  only the declared commit-eligibility owner word and session mode are supplied. This remains independent contexts,
  not whole-primary or ordinary gameplay validation.
  Next: acquire earlier action/definition/scratch admission and the remaining
  caller after selected/skipped animation, including held-reference ordering,
  then bind actual world ownership and lifetime. Negative/equal-slot gates do
  not authorize an unconditional animation, primary/history or initializer
  completion. Live sound/transport/RNG/TLS outcomes remain prerequisites.

- Implemented and compared: an already selected animation now commits through
  the real Session channels, shared setter and zero-second ANM/reference/epoch
  pipeline. It preserves the earlier template for its counter conversion, scales
  reference speed, masks flags and stores the behavior/definition only after the
  required notification. 512 original-PC/source-owned contexts match 410,880
  normalized header/payload/reference/service words, including 256 declared
  mutating transport entries and 768 ANM dispatcher visits. Three installed
  controls cover success, retained late transport failure and owner removal;
  replay/reentry and foreign/checkpoint refusals remain explicit. The selection
  policy is supplied; a native moving path can bypass the held-reference entry.
  Next: acquire complete action/movement selection and its actual primary
  admission/order, and bind world ownership, lifetime and transport providers.
  This component completes neither a primary/history nor the four initializers.

- Implemented in the owned CPU composition: the Factory/Session handoff now
  stores current/held actor identities separately from the pointer-normalized
  payload and updates its actual scale words. Required services observe preceding
  stores; callback effects are reread even after failure. Foreign resources/actors,
  wrong checkpoints, reentry and replay refuse mutation. Late failures quarantine
  the owner; removing it never restores a stale working copy. Four installed
  controls reach the real resource checkpoint and exercise these boundaries,
  including retained caller input after later live channel/mode changes.
  A selected 30-word bank/header/service projection also matches the original
  interval on the source-backed context, under a declared mutating binding entry.
  The captured entry reuses the owning resource phase's decision/frame/wrap
  sample instead of rereading later mutable channels. Eight complete original-PC
  primaries retain the 32 selected caller words between the measured frontiers;
  sixteen converter words agree with the existing Rust time-to-frame service.
  Behavior/clocks/wrap inputs in that control are supplied, not live input.
  Full action/capture policy, scale, mode/owner producers and full
  construction/binding/animation/transport/reset/action/physical backends remain
  required. Complete reference retirement/lifetime, remaining primary order and
  initializer/history completion are not established. Do not turn this component
  checkpoint into gameplay admission.
- Implemented at the CPU boundary: both current/held-reference handoff routes
  match 512 original intervals / 1,076,651 normalized state/service words. They
  retain first-free/first-occupied slot selection, signed counter gates, stores
  before binding, captured replacement identities and post-service rereads.
  One hundred declared late binding failures retain preceding effects. Target
  detachment is shared with the pre-query release, whose 1,331,545-word control
  still agrees. Construction, binding, transport, state18 reset and action bodies
  remain required entry providers; standalone caller inputs are supplied. The
  owned captured entry above reuses its retained resource sample. Only thirteen initialized bytes of the 21-byte created notification
  are established; remaining bytes are unknown. Next: complete reference lifetimes,
  action/capture policy, backend binding and primary ordering. Neither the bounded
  snapshot nor the owned bank certifies complete gameplay.
- Implemented at the CPU boundary: the common attachment request used by Kabuto
  matches 512 original calls / 389,023 normalized header/service words. The first
  128 use the actual initialized executable rule table; its read-only bounded
  reader independently matches 99 scalar words. First match, terminator, current
  animation and scale, complete parent-reference words and low-byte transport
  are preserved. State3/state99 preparation, animation, transport and action
  dispatch remain declared required services. The catalog supports only its
  acquired executable layout; no table bytes are embedded or published.
  The reset body now uses the canonical control word and a separate behavior
  writer, preserving independent response flags. Its 919,700-word body control
  and the 1,331,545-word release composition still agree. Session now retains
  supplied attachment indices and behavior after clearing the parent, without
  manufacturing defaults for actors lacking a producer. Repeated detach,
  rebind, foreign identity and cleanup controls cover that storage primitive.
  Bind actual current-reference publication, channels, constructor behavior,
  lifetimes and backend
  services before gameplay admission; the existing Mecc/Delphi paths are retained.
- Implemented at the CPU boundary: pre-query reference release matches 512
  original intervals / 1,331,545 normalized header/payload/service words. The
  first 128 compose the actual state18 route and false-mode reset body; the
  other reset branches retain an explicit mutating entry provider. Original
  clock/slow-area selection, state89 parameter store, state3 scale predicate,
  normalization and velocity dispatch execute. Required transport and animation
  providers remain declared. Captured-target cleanup stays separate from the
  post-service reference used for the impulse; wide timer subtraction and the
  second stored-timer comparison retain their distinct arithmetic. Eight late
  impulse-transport failures preserve published velocity and the uncleared
  reference. Bind actual Session reference/parent/physical/global ownership and
  lifetime, animation/reset services and transport before consuming this as a
  numbered Kabuto phase. Full primary, world scheduling and live movement remain
  open; this does not finish the initializer/history prerequisites.
- Implemented at the CPU boundary: the complete state18 reference-reset body
  agrees on 512 original calls / 919,700 normalized-header, service-prefix and argument
  words. It restores the source's stored pose when the mode predicate is false, or uses the
  current point and optional constructed actor in the other branch. Shared affine
  multiplication and the existing planar-angle algorithm are reused, preserving
  the wide heading addition before its final store. Common velocity/scale/action,
  preferred-reference/context and conditional child-attachment stores are retained.
  Construction, footprint invalidation, transform preparation and animation have
  declared mutating entry providers in this control; their original bodies and
  real Session ownership/lifetime are not established by this comparison. Required
  services have no defaults. Bind their actual runtime producers, including the
  preferred-reference lifetime and global cache, before connecting this body to
  the preceding Kabuto reference-release phase. A failed late service retains
  preceding effects; callers must quarantine rather than replay the operation.
- Implemented: the action-gated state18 reset route matches 512 original calls /
  136,510 source-header, route and service-prefix words. Preferred state32/82
  wins without a context test; otherwise the first matching full context in
  list13 wins, without added visibility/state filters. Only action10 enters
  selection; failure to find a point requests the acquired current position.
  This earlier route-only control supplies declared mutations at the reset
  entry; the separate body control above does not establish constructor parity.
  A read-only Session adapter resolves actual header metadata and list13 lazily;
  its preferred relationship is still an explicit caller input. Synthetic
  header-only ownership tests add no resource constructor, target publication,
  completed Kabuto phase, NPC behavior or ordinary gameplay admission.
- Shared dependency corrected: the affine product used by the reference-release
  path now preserves native translation addition order under cancellation.
  All 512 finite flagged-matrix controls / 8,704 output words agree, including
  native destination/input aliasing and unchanged separate inputs. The observed
  indirect slot selects the same internal product for all three examined modes;
  no external DLL, clock or RNG owner is needed for this acquired profile.
  Projective products, partial buffer overlap and other initialization paths
  remain outside this control. Reference-release construction/lifecycle and the
  reset-handler services still require their own acquisition and integration.
- Implemented at the CPU boundary: post-query target filtering preserves the raw
  result, rejects a positive score outside squared bounds extents, decrements the
  retained-target timer, announces accepted selection before marker reset, and
  applies source-reference, parent and acquired directional gates. Required
  clock/geometry/parent/announcement/marker services have no defaults; late errors
  retain preceding writes and effects. Existing shared normalization is reused.
  Independent original controls match 512 transitions / 12,512 final/prefix words;
  a complete ray-production/query/filter/retention chain matches another 512
  contexts / 13,248 argument/final/prefix words. Geometry, references, actor state,
  clock inputs and publication storage remain supplied. Typed Session target
  ownership/lifetime, actual marker/global publication and preceding release
  still require integration; no new phase/history completion or gameplay follows.
- Implemented: reference-query argument production selects the acquired three
  parameter pairs from actual mode words, current-state predicates and declared
  reference presence. It uses either actor bounds/negative basis or the supplied
  viewport origin/direction, preserving wide arithmetic and stored results.
  The complete original argument prefix plus query/filter matches 512 contexts /
  5,120 argument/selection/score words. Unused malformed geometry/parameter pairs,
  signed zeros and wide multiply/add are covered. The source resource-phase
  control composes real owned size parameters with the guarded Session query;
  viewport, visibility/category and analytic bounds remain declared inputs.
  Real mode/current-view production, typed reference lifetime, current bounds,
  target publication and later actions still require integration. This is not
  another primary completion or live camera/player admission.
- Implemented: the reference eligibility and ordered bounds query match 512
  declared original scenes / 1,536 selection/score/policy words, with 48 selected
  targets. Preserve source masks versus candidate configuration16 (not personality
  configuration14), null/self/parent exclusions and the state51 attached exception
  for kind1. Wide Z and the wide negative-dot test precede the stored dot/range
  comparison; range and score ties are strict. Direction is not normalized and
  negative scores are not clamped. Supplied list/header/parent/bounds/ray and
  Double53 caller state remain boundaries, including tested signed underflow.
- The read-only Factory query requires this owner's completed resource token and
  actual source/spec identity, reads masks from current payload, and traverses
  real Session list0 and typed parent/state/flag/category metadata. Bounds are
  requested only for eligible actors; no radius/first-model or stale/foreign
  fallback exists. Source controls check ordinary construction, declared analytic
  bounds/visibility/category, parent rejection, missing bounds, foreign/order
  refusal, repeatability and unchanged owner/history/prerequisites. No live ray/
  bounds producer, reference publication, target lifetime or actor interaction
  is admitted. Next: local reference release/timer, actual view/range/bounds
  producers, target publication and the following action/animation consumers.
- Implemented, shared CPU dependency of the following actor-reference consumer:
  state-filtered velocity addition accepts an explicit vector or computes the
  acquired default from source scale/physical factor/basis. All 512 original
  cases match 208,572 source/target/header/delta/service-prefix words, including
  277 applications and 23 notification requests. Source/target alias, absent or
  rejected targets, signed zero, raw peer fallback and distinct source/target
  owner words are covered in a declared Double53 profile. Explicit vector storage
  is separate; finite nonzero-scale defaults and finite outputs bound the control.
  Transport entry is observed, not executed. The source guard is reused and the
  observer sees completed target velocity; failure retains completed stores.
- Next reference/action composition still requires typed target ownership and
  actual Session velocity/physical-cache dispatch, the local reference timer,
  target-specific release, current view/range/query producers and following
  animation/actions. The shared helper alone establishes no player/NPC
  interaction or new ordinary gameplay. Keep those lane contracts separate.
- Implemented: the actual Factory/Session resource phase now follows its owned
  control-force token, executes the acquired guard, and binds actual accumulated
  damage/class limit, current descriptor/channels, model/buttons and the shared
  object-local clock to resource/charge/next-speed-latch production. All 512
  source-backed contexts match 1,317,724 final/scratch/clock/service-prefix words,
  including 2,389 clock queries, 170 sound and 170 notification requests. Prior
  resource/latch state, world time/raw network context and flat/empty prepared
  scene remain supplied. The original interval consumes the exported stage
  frontier; it does not reexecute the upstream Rust phases.
- Required service callbacks see the published real Session and can mutate it.
  Later native consumers reread changed damage/limit/buttons and payload; late
  failure keeps effects, owner removal prevents stale publication, foreign/order/
  replay contexts refuse, and ANM failure cannot bypass into resources. Scratch
  is retained for following action selection; history and all four initializer
  prerequisites remain entered. Source lifecycle refusal is explicit, not a
  successful empty reset. These are CPU controls with service entry providers,
  not device sound, transport or live world admission.
- Implemented, isolated CPU guard: heading/forward-vector and flag publication,
  accumulated-damage gate, shared local timer and ordered growth-decrement,
  sound/notification/reinitialization requests match 512 declared contexts /
  256,743 header/payload/forward/service-prefix words. All three native exits
  are represented: continue to timers, exit primary, require global tail.
  Supplied D-style sine tables and service entry providers remain boundaries;
  reinitialization and the global tail are required consumers, not implemented
  lifecycle success. Failed services retain prior stores/provider effects.
- Fresh owned cold initialization now retains the acquired zero generic header
  damage; the Kabuto query reads the actual class limit and refuses missing,
  foreign, uninitialized or cleared owners. This does not reset live health or
  enable Mecc-only damage operations for Kabuto.
- Implemented, isolated CPU kernel: activity history, resource/delay/cooldown/
  charge counters and next-frame speed-latch production preserve source stores,
  descriptor frame queries, repeated clock queries and sound/notification order.
  All 512 declared contexts / 141,758 payload/scratch/service-prefix words match
  the original interval, including 108 sound and 21 notification requests at
  explicit provider boundaries. The common frame converter and notification
  predicate are reused. Those isolated controls alone do not execute audio/
  network transport; Session binding is now composed above. Failed services retain prefix effects and stop the tail;
  failure behavior is owned policy, not native exception equivalence.
- Next: acquire and connect actual class sound, notification and reinitialization
  consumers, execute the required global tail and continue the native action/
  animation selection from the retained scratch. The supplied service entries
  are not those backends. Complete primary/frame/world admission and all
  prerequisites remain open; do not acknowledge another frame from resources.
- Implemented: the owned post-ANM/gravity control-force phase reuses common
  target/quaternion/basis/force arithmetic. Actual Factory globals, header
  configuration, position/scale, affine/contact/physics, commands and incoming
  speed latch feed the acquired caller attenuation and helper gates. The common
  helpers match 512 original contexts / 10,462 words; the actual source-backed
  caller interval matches 512 / 210,517, including 199 eligible target entries.
  Airborne bypass and grounded/default-basis branches retain acquired ordering.
  The incoming speed latch is supplied in the control; its isolated later
  producer still requires actual Session binding. Whole-header/payload retention, cache/factory/order/replay
  refusals and no advance after ANM failure are checked. Pure preparation failure
  is atomic and does not consume the phase. No primary/history completion occurs.
- Implemented: the numbered Factory-bound clock/ANM/gravity phase consumes its
  owned model phase, reusing shared channel/reference/epoch/event and gravity
  services. The complete original PC interval matches 512 source-backed contexts
  / 303,616 normalized header/payload/reference/epoch/TLS words. The actual cold
  animation is selected; no event fires in this parity profile. Commands/time,
  analytic flat terrain, prepared scene and default transform profile remain
  supplied; preceding phases execute on Rust, not rerun on PC in this control.
  A crossed real resource contact event retains channels/references/epoch,
  quarantines replay and leaves gravity unexecuted when its service is missing.
  Current event/contact/audio services, the later speed-latch producer and the
  primary remainder still block live completion; all prerequisites remain entered.
- Implemented: the Factory-bound post-contact model-rate phase reuses the shared
  displacement-to-model service and object-local clock. It requires the real
  numbered classification/additional contacts, owned affine/physics and factory
  resources. Controlled directional minimums and inactive-axis clears are retained.
  A 512-case original wrapper/body/clock comparison matches 2,048 words; a separate
  actual Session stage-boundary control repeats 512 / 2,048. Other header/payload,
  model history/fourth rate, lists and prerequisites stay unchanged. Wrong order,
  wrong factory/number, invalid clock/missing affine and replay refuse atomically.
- Acquired and compared: the gravity/projection/friction/damping helper matches
  512 contexts / 7,680 words against the unchanged common gravity service.
  Its required ANM predecessor is now bound for the declared profile above,
  preserving references, shared class-event resources, epoch and failure ordering.
  Active event/contact/audio services, control-target/force generation and the
  remaining primary are still open; no phase admits live gameplay.
- The dedicated user-created fork owns Kabuto only, working alone with an
  isolated Cargo target. The owner permits necessary test windows; avoid unrelated
  focus changes and sound. Preserve the
  Mecc/Delphi lanes and the single menu-first runtime.
- Implemented: the missing ordered ground-offset and configuration-mask class
  stores now match 256 native/Rust scalar controls (98,816 complete header words)
  and 768 additional native seeded-mask controls. `kabuto_resources::Resources`
  prepares the kind-1 marker and actual body/state resources and can construct
  the ordinary cold class through the existing owned Session.
- Two ordinary cold Kabuto constructors match the native headers, state payloads
  and ordered registrations. Typed resources, independent reference/shadow caches,
  atomic failure and release are checked. See docs/OWNED_KABUTO.md. This does not
  relocate the actor to the mission marker.
  Unknown state-1 classes, legacy profiles and mission state writes remain refused.
- Implemented: the public cold player-field initializer matches 64 native cold
  setup controls (25,856 normalized header/payload words and list counts).
  It uses the common primary-channel selector, preserves cold payload/caches,
  enforces factory ownership and atomic refusal, and returns a pending projection
  reset. This does not implement live type-change cleanup or camera completion.
- Acquired, native only: eight first-primary contexts return with actual auxiliary
  resources; the callback creates two auxiliary actors, nine effects and inline
  physics. A separate 288-case full size-refresh control passes on supplied size
  pairs. The owned size candidate is now implemented separately below; no owned
  first-primary or growth-trigger comparison exists yet. See docs/OWNED_KABUTO.md for the supplied boundaries.
- Implemented: `kabuto_size::prepare` prepares the full debug size-dependent
  parameter/scale/category/radius candidate with Double53 arithmetic, typed source
  resources and atomic refusal. It reuses the shared radius writer. The service
  does not choose a growth target, advance growth or publish a Session phase.
  All 544 native/Rust controls match 219,776 complete header/payload words,
  including variable parameters/scales and absent-class cases.
- Implemented: auxiliary geometry vertex/topology preparation matches 112 native
  controls (173,808 words), preserving generated normals, seams, UV offsets and
  height accumulation. The isolated cold initialization helper is acquired in
  eight contexts separately from the primary remainder. Generated material,
  owner/global-list registration and deformation are still prerequisites; this
  geometry allocation must not be treated as an audio sequence.
- Implemented: the cold auxiliary factory uses actual source classes, constructor
  masks and declared effect-state allocation followed by the acquired empty-state
  destructor/release. Eight contexts match 88 constructor/reset outcomes and
  16,984 normalized header words plus list counts. Nonempty effects remain
  refused atomically; parent/reference binding and complete initialization are
  separate. See docs/OWNED_KABUTO.md.
- Implemented: post-prefix physical generation refresh composes shared inline
  reset, Kabuto parameters and the acquired size/radius tail. All 512 native/Rust
  controls match 206,848 header/payload words. Same-generation absence is retained
  and cannot acknowledge gameplay readiness. Full first-initializer composition,
  parent links and material/animation resources remain pending.
- Implemented: atomic twelve-actor cold group field composition now matches
  16 native contexts (53,728 words), including all actor headers, owner payload,
  typed links, geometry buffers and ordered lists. Late failure preserves the
  existing Session; clear/re-entry and generation-without-physics checks pass.
  The group's pending camera/animation-cache/material/global-geometry services remain
  explicit; this is not full first-initializer behavior or gameplay readiness.
- Implemented: explicit external executable-data provider and immutable cold
  animation-definition cache, reusing shared ANM reference resolution. Three
  inspected PE layouts produce the same 62 normalized records as the native
  reference (61 resolved nodes), including ranges, flags and opaque parameter
  prefixes. No source table or native instructions are bundled. The optional
  factory/group cache retains specification ownership and releases with its
  owners. Native warm/reset controls preserve the cached records; process/world
  reset scheduling is still pending, so `Pending::AnimationCache` stays explicit.
- Implemented: owned cache lifecycle now preserves cumulative bounds and prior
  node-source ownership across reset/rebind, with atomic failed refresh and warm
  identity guards. Six native phases match 372 normalized records, including an
  absent animation after reset. The actual Kabuto hook is removed by native reset
  dispatch, deduplicated on registration and registered again on reuse. Group
  composition refuses a supplied provider awaiting refresh. Full world teardown
  ordering and runtime reset dispatch remain pending; no readiness gate is cleared.
- Implemented: normal cold procedural texture generation reuses the shared RNG
  and matches 64 native seeds (131,072 source pixel words and 64 final RNG states).
  The Factory/group shares the CPU image, consumes no draws on reuse and releases
  it with its owners. Native constructor controls also observe two-entry geometry
  insertion and the already-resident material bypass. GPU material interpretation,
  that bypass in the owned backend, world lifetime/reset and geometry registration
  remain pending; CPU image data does not clear `Pending::ProceduralMaterial`.
- Implemented: ordered normal-cold CPU geometry registry, last-entry material
  retirement and regenerated RNG phase match 32 native scenarios / 144 removals.
  Registered group construction stages actors, registry and RNG atomically.
  The acquired custom cold cleanup reuses common deletion marking, preserves
  actor/list ownership, and retires its geometry/image. Eight complete native
  group contexts match 36,624 normalized words, all lists and 88 mark calls.
  Same-ticket foreign scopes, replay and dirty/partial publication refuse.
- Implemented: normal geometry-entry submission prepares the acquired transposed
  transform and seven ordered backend commands using the common basis/matrix,
  SIMD trigonometry and shared RNG services. Sixty-four native controls match
  24,876 words, including complete vertices/indices and the final RNG state.
  Disabled entries consume nothing; owned invalid profiles refuse before RNG
  publication. Backend failure retains the completed prefix and consumed draw.
  The scalar/mode kernel is acquired below; registry visitor/world scheduling and real GPU
  consumer remain prerequisites; this is a CPU packet, not rendered Kabuto.
- Implemented: the geometry-header tail selects the supplied local-camera or
  body/target route, preserves inactive fields, transforms the current attachment,
  and measures the target distance. All 384 native controls match 4,992 complete
  header words across modes, selected/unselected owners, target presence and
  matrix flags. The shared Double53 point kernel preserves its distinct operation
  order without changing the existing aiming kernel. The scalar/mode kernel is acquired below;
  animation/sound composition and active-extra teardown remain open. Header preparation
  alone does not complete this helper, full primary or world rendering.
- Implemented: the scalar/mode and target-reference phase matches 768 native
  controls, 7,816 final/notification words and all 209 notification calls. It
  preserves source bit toggles, Double53 timer stores, scalar updates, identity
  comparisons and notification-before-target / mode-before-notification order.
  The eligibility guard retains the first matching peer, fallback and low-byte
  owner comparison. Transport is an explicit supplied boundary, not a network
  implementation. Five synthetic controls cover ordering, inactive bypass,
  atomic refusal, signed zero and unchanged reference identity. Actual Session
  field binding, preceding/following transitions and world dispatch remain open.
- Implemented: separately prepared class1199 auxiliary construction uses actual
  class/specification resources and the shared Session constructor. Sixteen
  native contexts match 3,872 normalized header/list words. Its required class
  command `0x4e` is a one-byte mask operation; 512 seeded/mixed native controls
  match the public configuration kernel. No declaration bytes are bundled.
- Implemented: atomic owner binding and explicit mark/reference-clear use the
  common ticket-owned actor IDs, attachment metadata and deletion-bit writer.
  Twenty-four native geometry-prefix contexts match the auxiliary lifecycle
  slice (11,596 words, four creates, three marks, every extra header and all
  fifteen lists). Marked actors retain ownership and attachment; re-entry
  allocates a new ID. Active-extra group cleanup is refused until that teardown
  profile is acquired. This auxiliary-only receipt excludes animation/sound/
  epoch/event comparison; the owned transition receipt is recorded below.
- Implemented: the standalone template clock preserves base-before-truncation
  and the signed-64 conversion's low word; 512 native cases match, including
  signed coefficients and wrapping/indefinite conversions. The existing channel
  converter retains its separate arithmetic. The Session geometry-gate query
  uses its current primary channel and immutable owner descriptor, refusing
  foreign/stale, retired and nonselected contexts. This query alone does not
  advance clocks or publish references.
- Implemented: owned geometry transition composes upstream mode publication,
  ordered selections/sound-service calls, the 1,600-tick gate, typed auxiliary
  create/mark and the shared actor-local ANM/reference/epoch/event pipeline.
  Eighty-four native contexts match 23,322 words over four channels, eleven
  reference matrices, epochs, auxiliary flags/links and fifteen lists, including
  enabled/disabled blending and below/equal/above-threshold cases. The sound bank
  is absent in these controls; device audio and fired-event effect cadence are
  unverified. Upstream mode/physical/contact producers and time areas are supplied
  boundaries. Late provider failure retains prior publication and quarantines
  replay. Cold-only cleanup refuses entered transitions. Full primary, dynamic
  cleanup, geometry-header/render consumption and live admission remain open.
- Implemented: second-auxiliary normalized-pose selection uses the shared channel
  setter, source distance arithmetic and ordered local-list minimum stores. The
  public kernel matches 1,024 original-helper controls / 197,632 full child-header
  words, including absent-child, local/remote, signed-radius and finite-extreme
  profiles. Actual Session child/size/pose/list binding matches another 64 source-
  resource contexts / 6,720 channel/clock/list words. Root identity and preceding
  poses are supplied; this does not produce a live local player or world pose.
  Invalid inputs/foreign identities refuse before publication. Owner payload,
  allocations, lists, unsampled references and pending gates remain unchanged;
  entered subphases refuse cold-only cleanup. Next acquire the following helper,
  physical/mode producers and full primary; ANM cadence and movement remain open.
- Implemented: the acquired additional object-contact traversal now filters the
  prepared scene, selects height/radius or historical-reference probes, runs
  cached/uncached transforms and box/radial queries, then executes the actual
  callback's request/reference policy. Two 1,024-invocation original-PC controls
  match 49,317 trace/state words, including dense caches and detailed query
  coordinates/distances. They exercise 924 contacts, 83 requests and 551 writes.
  The fixed PC callback always returns zero; its normal returns make the later
  correction blocks unreachable. Positive native controls observe no entry there
  and unchanged owner headers, despite arbitrary action-provider return values.
  Do not add an invented motion response or replace the pass with an empty-list
  return. The native result remains false even when peer effects occurred.
- Implemented: the Factory/Session consumer requires its exact classified history,
  specification and physical storage. It reads actual affine and preceding raw
  reference storage, including constructor-cleared slots, plus Factory globals.
  Another 1,024 source-backed controls match 26,543 original-helper words at an
  explicitly supplied classified boundary; prior PC cold/history phases are not
  rerun in that control. The earlier motion/classification proof stays separate.
  An actual original cold construction independently confirms eleven cleared
  reference buffers. This acquired historical read does not certify current ANM.
  Actions see the real Session; their mutations are reread before later peers.
  Reentry, foreign/stale factories and wrong numbers refuse. Late errors retain
  effects and quarantine replay; source-owner cancellation does not resurrect it.
  Complete/entered tokens retain all history and initializer prerequisites.
  Prepared list/pose/reference inputs, supplied trig/default transform context,
  action execution and dynamic membership remain boundaries, not live-world
  integration. Next acquire current control forces/gravity and the primary
  remainder while connecting the actual scene/action producers.
- Implemented CPU dependency: the callback used by the subsequent object-contact
  traversal retains the original authority guard, gated service-11 request and
  post-service peer-flag reread before its peer-reference store. Its native return
  is always zero; the owned result reports only the reference publication intent.
  A 512-context original-PC control matches 2,520 request/state words, including
  59 requests and 157 writes. The original authority helpers run; the action
  dispatcher is an explicit provider that mutates flags/reference to check order.
  State-1 scaling consumes an opaque state scalar; other states bypass it. No
  gameplay meaning, damage execution, feeding rule or live-world admission is
  inferred. The additional traversal now has the separate owned consumer/control
  described above; actual action and scene production remain prerequisites.
  Static inspection shows that the call following classification is this extra
  object-contact pass, not merely spatial publication. Keep the entered history
  until it, world publication, current forces and the primary remainder complete.
- Implemented: factory-bound physical classification consumes the exact owned
  motion prefix and publishes contact fields, physical flags/force, resource-
  derived radius and the current affine cache. A composed actual Session control
  matches 384 original-PC contexts / 155,136 complete owner-header/payload words;
  the PC common history and Rust history gate both execute. This control supplies
  an empty prepared geometry scene and analytic flat terrain; Rust does not
  consume the PC intermediate state. Nonempty synthetic prepared-mesh controls
  check peer-support effects before terrain, including retained effects and
  replay quarantine after late provider failure. The shared response boundary
  also exposes the acquired reciprocal peer-reference write before later queries.
  Scene keys are explicit logical identities, not allocation serials or native
  pointers. The scene/peer producer and publication into a live mission remain
  pending. Owner publication is atomic on success; failure preserves external
  effects and quarantines the group (owned policy, not native exception parity).
  Classification still retains the numbered history and all four initializer
  gates: actual world publication, new forces and the primary remainder are next.
- Implemented CPU kernel: Kabuto's acquired contact callback distinguishes the
  handled result from the peer-support write. Null/class-669 peers bypass numeric
  reads; strict height/scaled-radius thresholds and independent exclusion masks
  retain their order. A 512-context original-PC control matches 1,024 decision
  words, including 217 peer-support writes. The shared prepared-geometry path
  exposes object identity and current contact state to an explicit class handler;
  its legacy callers retain their unhandled-event default. A synthetic composed
  contact checks support-before-callback and retained peer effects on late terrain
  failure. Source scene/peer binding, live mutation publication, whole-world
  classification, new forces and complete Session scheduling remain prerequisites.
  This kernel does not advance the owned history or enable a second frame.
- Implemented: factory-bound input/orientation and force-to-position prefix now
  owns its model/velocity/history fields and reuses common primary history,
  actor orientation, object time, integration and position limiting. A 384-context
  typed projection matches 89,472 words; a separate 384-context Session control
  matches 155,136 complete owner-header/payload words. Incoming forces, resolved
  commands, preferences, poses and ordered time areas are supplied boundaries.
  The owned profile is unparented; the kernel separately covers frozen-parent
  behavior. Source input-mask order and the opaque header-mode gate are retained.
  The prefix consumes a real history phase, publishes atomically, and refuses
  replays/new histories while contacts, classification, new control forces and
  the primary remainder have no consumer. All four initializer gates remain.
- Implemented: factory-bound target decision reads the actual owner state threshold
  and target, preserves the shared wide integer conversion and four-value wrap,
  and publishes the target before its notification and the reset after it. The
  existing notification guard is reused. A 512-context kernel control matches
  2,509 words / 237 service-boundary observations, including old/new state timing.
  Another 512-context actual Factory/Session decision + size + auxiliary control
  matches 315,440 words. Sound executes the original null-bank return; notification
  transport is supplied. The threshold field's producer and gameplay role remain
  unassigned: no feeding, keyboard trigger or complete primary is inferred.
- Implemented: factory-bound size pursuit publishes the supplied target, retains
  actor-local time as Double53 through the fixed step, clamps current size and
  invokes the existing complete parameter/radius refresh whenever the incoming
  sizes differ (including zero time). Equality bypasses time selection. Composed
  with second-auxiliary selection, 1,024 native contexts match 627,712 normalized
  owner/child header, owner-payload, physical-buffer and refresh words. One
  512-step trajectory reaches all four sizes and retargets/shrinks; controls
  include ordered time areas and owner-skip/first-hit behavior. Source targets,
  preceding poses and root identity are explicit inputs, not growth/feeding rules.
  Owned factory identity, invalid-input rollback and clear are checked. No cached
  world collision/affine refresh, target producer or live growth is acknowledged;
  full primary, following helper and movement remain open.
- Complete the remaining custom cleanup profiles: the active additional-reference
  teardown, GPU material release and dynamic/entered turns. The acquired geometry
  prefix stores class1199 in that reference; its broader gameplay role is unassigned.
  The owner remains state1 after the custom callback; common state transition
  and actual marked-actor retirement must be acquired separately. `Session::clear`
  alone does not dispatch the explicit external geometry registry.
- Complete first-initializer behavior beyond the acquired field group: animation
  cache/reset service lifetime, generated material/global
  geometry registration and camera reset
  consumption. Acquire the native Kabuto-specific teardown and complete primary;
  the current release proof covers whole-Session clear only.
  Reuse `physical_initial::reset`. The native effect auxiliaries pass through
  their declared effect state before becoming inactive; preserve the acquired
  transition/cleanup when composing the group, rather than using only a final-state seed.
  Acquire marker relocation and camera consumption, then land movement/jumping,
  size-dependent collision and actual feeding/growth triggers.
  The special dispatcher returns for Kabuto without Mecc/Delphi child creation.
  Reuse owned actor, terrain, input, animation, effect and audio services with
  acquired Kabuto parameters and explicit phase order.
- Connect validated behavior through selected missions, camera/HUD/audio and
  return/second-entry cleanup. Keep the campaign/movement/growth roadmap at
  `todo` until live integration is established. Private probes are not runtime
  integration, a playable preview or visual-fidelity evidence.

## Immediate runtime prerequisites

- Combined integration checkpoint: source `ca43619` preserves the reviewed Mecc
  `bac59d8` and Delphi `897d80d` lots. The combined workspace passes 913 Rust
  tests (106 ignored), 27 installed Mecc and 14 installed Delphi controls,
  plus two 512-frame App controls (CPU and real zero-PCM muted audio). Commands,
  gates and clocks remain supplied; these do not admit a complete world.
  Keep the .8 download and its historical captures separate from these later
  source services. Next integrate actual common camera/input/projection and
  activation order alongside the lanes' required impact, target and world owners;
  preserve failure quarantine rather than supplying default gates or no-op services.

- Application actor roles now retain constructor-returned Session identities for
  the player and carried actor. Resource, motion, pickup and audio consumers no
  longer depend on a unique actor class, and stale/foreign owners refuse rather
  than choosing another instance. Keep this binding separate from development
  motion publication and preserve identities after later initializer failures.
  Next acquire actual native player replacement/retirement and world ownership;
  this application correction does not provide native selection globals, camera
  startup producers or ordinary owned Mecc admission. The published preview's
  exact source is pinned independently; preview `.5` now includes this application
  identity correction, while later native ownership work remains incomplete.
  The continuous owned-App CPU diagnostic now passes 128 prepared mission frames
  with actual terrain, camera, ANM and weapon presentation. The pistol action bank
  belongs to the registered class; the actor retains its typed active binding.
  Real hand replacements execute after class events inside both ANM passes.
  Deferred weapon commit and interruption ordering are retained, including commits
  before and after selection when required. Two 160-frame native/Rust grounded
  controls match 14,400 selected numeric words, with a separate declared startup
  epoch normalization. Wet/material absence must still come from a real producer;
  missing material preserves completed state and quarantines replay. Ordinary
  idle selection now preserves the acquired weighted choice, shared-clip states
  and RNG consumption even without a new channel request. A 4,032-context native
  selector matrix agrees; eleven seeded 512-frame primary controls cover every
  selected idle variant and match 253,440 selected numeric words plus relative
  epoch advancement. Clocks, flat floor, commands and empty populations remain
  supplied. Empty zero-level damage smoke now advances without fabricating a
  display snapshot: 80 native policy controls and one 512-frame Rust wounded
  trajectory agree against both supplied native display-reset outcomes, including
  health and smoke state (24,576 numeric words plus relative epochs per comparison).
  Active smoke still requires its actual display owner. Prepared App CPU and
  zero-PCM device controls pass the baseline 512-frame profile; prolonged thrust/
  boost refuses the missing impact provider at frame 402. The separate health
  suppression guard has debug/menu and temporary countdown writers; cinematic
  activity alone does not determine it. The shared completion-countdown phase now
  preserves temporary claim/release, wide expiry versus stored onset comparison,
  and independent clock calls. Native/Rust agreement covers 216 independent
  contexts and nine ten-step retained-state sequences (306 snapshots / 2,448
  selected state/control words). Outer admission, initial state and clocks remain
  supplied; the following message/progression phase is not executed. Ordered
  admission now preserves mode-gated precheck, first-visit/request publication,
  required callback argument/order and current-record rereads. Native/Rust prefix
  agreement covers 824 supplied contexts (12,360 state words / 2,348 decision and
  callback results); composition reaches the countdown in 32 contexts, with ten
  pending and 22 expired. Actual precheck and previous-record callback effects are
  supplied: inspection exposes music/player-transition responsibilities, not an
  acquired one-time initializer. Completion continuation now orchestrates notice
  marking, signed progress update, next-record scan and all four record kinds,
  preserving callback-relative mission/player/world rereads and late-failure
  writes. In 373 whole-handler contexts, Rust's composed admission/countdown/tail
  agrees with native selected state, clocks, returns and 1,454 ordered provider
  entries with intermediate state/arguments. Mission data, clocks and helper
  callback effects are supplied; actual UI/music/save/load/event/countdown-start
  bodies, precheck/previous-record services and world/storage ownership remain
  required. Next acquire those full backends and debug/menu/editor lifetimes;
  then bind common ownership and impact/voice/display/FX world services. Broaden populated
  contact and live sessions. Do not default a guard to bypass these prerequisites.
  See OWNED_MECC_CONTACT.md for scope; ordinary gameplay and fidelity remain open.


- Desktop preview entry: giants-rs.exe detects the adjacent game installation or
  offers a folder picker, then opens the integrated menu with an independent
  Preview All profile and unlocked
  mission catalog. The overlay exposes mission browsing, Mecc test arena and
  installation changes. Synthetic routing/profile checks and interactive adjacent
  startup, mission browsing, arena launch/return and picker cancellation passed.
  Broaden installation/edition and full-session coverage. These changes do not restore
  original saves or implement missing mission/character services.

- Owned Mecc targeting: the explicit Session scan now publishes typed target
  links, aim point and terrain-reticle state. The 64 controlled source-backed
  CPU cases match the reference; 128 provider/epoch failure checks preserve the
  earlier publication. See docs/OWNED_TARGETING.md. The main driver does not yet
  execute this scan. OwnedHeaders now reads class initialization/copies, Mecc
  child inheritance and acquired Ripper/projectile context publications; 128
  producer cases match the reference. Complete mission mutation coverage and the
  class805 special-header producer remain unresolved. Effective declaration range 700;
  normal pistol caller distance 500. Do not substitute a default range of 1000.
- Local target/fire coupling: advance_local now executes the actual owned scan,
  range-reticle decision and tracked/untracked pistol transaction. Its 64-case
  full callback control matches 16,890 words, including 18 shots/15 tracked shots;
  eight backend failure/refusal checks pass. See docs/OWNED_LOCAL_FIRE.md.
  The optional owned primary phase now supplies physical/first-ANM storage,
  local time and shared FX/RNG, before jet/secondary/second ANM. A continuous
  64-frame walking/pulsed-trigger control matches 31,532 normalized words,
  including two projectiles, 64 held-world/reference caches and deferred FX.
  Missing muzzle and late sound failures quarantine without replay; FX/RNG survive
  the latter. This controlled partial Mecc-then-held cohort is not a full world.
  Armed walk, standing-shot/aim, side and turn selections are acquired. Five
  continuous CPU controls (576 frames, 22 shots, 341,220 normalized words) match
  player/projectile state, held caches, FX contexts and RNG. Standing shots
  restart without blending, retain their control flag until channel end, then
  select the aiming idle. Broader reactions and other weapon styles remain open.
- Connect the primary phase to actual main-driver camera/viewport producers,
  prior held muzzle caches and positional audio; acquire remaining secondary
  reactions and full scheduling. The application still supplies `fire: None`.
  A typed selected target cannot use the no-target fire
  profile merely because its raw pointer slots remain normalized.
- Subjective dispatch: the optional primary now requires actual camera ownership
  and pre-world display status separately from camera mode. The immediate API
  retains its active-display refusal. The new Session-bound route requires a
  genuine pre-copy and defers body fire without prematurely resetting auxiliary
  fields/clocks. Its pending post blocks the next frame. The actual held pass,
  virtual ANM/shared publication, local target/fire/projectile/FX and zero-time
  tail now compose at CPU scope. Four controls match 320 frames, 144 active
  subjective updates, twelve shots and 391,552 normalized snapshot words, with
  camera production/eligibility and partial-world population/order supplied;
  positional sound is explicitly absent. The 576-frame/22-shot immediate matrix
  and ten failure controls remain identical. A source-backed lifecycle control
  covers genuine preparation, current held ownership, no-shot/successful fire,
  retained late sound failure, pending-post blocking and replay refusal.
  Predicate evidence remains separate: 512 PC/PS2-body/Rust cases and 128 native
  pre/post observations. Main `fire: None` remains; bind actual camera production,
  posed-vertex/drawing policy, scene contexts and audio before main admission.
- Subjective shared storage: native observations confirm that source state and
  reference matrices are shared while channels remain independent. The acquired
  reference composition now writes the authoritative source cache, preserves
  undeclared slots and invalidates the old body's sample binding. Two reference
  controls match 96 frames / 26,112 words; four failure and one empty-primary
  control preserve publications. See docs/OWNED_LOCAL_FIRE.md. The Session-bound
  post now executes the actual fire callback using the current held cache rather
  than reattaching from overwritten source references. The position producer now
  uses the existing model-resource bank and actual virtual channels/stamp. Acquire
  its real draw consumers and admission; do not substitute an independent
  presentation player. Current controlled flags are read after
  primary; copied motion/channels and world-shared weapon history have distinct
  producers. This remains a CPU prerequisite, not full subjective integration.
- Ordered subjective camera: the Session-produced post now calculates the inner
  view after selector execution and before placement/ANM/fire. Its world owner
  tracks camera invocations separately from world frames, then publishes the
  matching outer view for rendering. Four controls pass 320 frames/12 shots with
  generated cameras; a separate 64-frame capture also checks inner renderer
  matrices. Preserve explicit startup/eligibility/static-world boundaries. Next,
  bind the acquired position producer to actual subjective drawing before
  enabling main-driver fire; complete target contexts and positional audio remain.
- Subjective vertices: the Session API refuses incomplete, skipped, failed,
  inactive, stale, foreign and cleared post states. Two controls pass 64 frames,
  544 model snapshots and 716,414 words, including full positions/cache and the
  earlier world/fire snapshots. Forced and mixed cache gates are explicit inputs;
  live LOD, part masks, material submission and world draw policy remain open.
  The same trajectory exposed a backward-air secondary transition, now acquired
  for the normal pistol. Other directional-air variants and reactions remain
  separate prerequisites. These CPU checks enable no new campaign or live fire.
- Subjective submission: the class-2 body/virtual dispatcher and temporary held
  parent redirection now match 8,192 + 144 native cases. Callback interception is
  not geometry execution. Next bind actual completed-post/held identities and
  acquire the preparation and immediate/deferred model consumers. Reuse existing
  `render_parts`, `render_sort`, `lod` and the shared model bank; the observed
  submission entry is distinct from the previously examined draw helper. Keep
  other-character rules separate and retain detached parents and late failures.
  Main-driver startup camera, target contexts and positional audio remain open.
- Subjective held pose: provider inspection identifies the held wrapper as an
  attachment/world-pose phase, not graphics submission; `submit_held` remains a
  deprecated alias of `update_held_pose`. The normal pistol now samples the actual
  completed virtual affine and shared references without advancing ANM or changing
  its real binding/frozen firing cache. Two 32-frame controls match 32 matrices
  (544 words); position/history/spatial finalization is intercepted. Lifecycle
  checks refuse stale/foreign/cleared/skipped/numeric and replaced-reference input.
  Next acquire the enclosing held pose/finalization scheduling and connect actual
  body/subjective/held rendering through live culling, LOD, parts and materials.
- Owned body models: `mecc_model_draw` binds the actual completed outer camera,
  source/specification and shared-channel positions to the main inspection
  renderer. The native selector and full model snapshots match 1,280 selections /
  256 snapshots / 309,472 words. Six receipt-bound Bevy endpoints cover automatic,
  forced and absent models; model 0 uses 736 vertices/eight parts, model 7 uses
  57 vertices/six parts. Quality/override settings remain explicit inspection
  inputs. See docs/OWNED_MODEL_DRAW.md. Next bind native culling, node/part masks,
  material/normal context and immediate/deferred scheduling; model selection
  alone is not full world or subjective draw admission.
  Migrate the retained model-0 diagnostic presentation consumers before claiming
  native shared-bank ordering across actors; this inspection still prepares that
  diagnostic pose separately from its selected-model upload.
- Extended owned movement remains incomplete. The inverted secondary height
  comparison is corrected after 1,049 controlled original-PC branch executions;
  both velocity and height thresholds are strict. The corrected general replay
  previously refused the unacquired high-descent transition at step 143.
  That ordinary transition now matches 128 complete native-selector/channel
  controls with blending disabled/enabled (41,920 words), including hold and
  precedence over later reactions. The ordinary contact selector now owns logical
  state 60 and a real prepared slide-effect context. Native controls match 14
  selector calls / 4,622 words and 256 preparation/empty-cleanup pairs / 17,920
  words, including the previous-state delay, held-channel preservation, source
  ownership and three shared RNG draws. See docs/OWNED_MECC_CONTACT.md.
  The actual owned Bevy replay prepares its context at step 159 and reaches step
  190, where the actor crosses below zero height and the acquired ordinary profile
  explicitly refuses further updates. Retain the earlier step-143/152/158 failures.
  Next acquire the original subzero primary/secondary path and its actual
  physical/environment/health inputs; do not assume water, death or a clamp.
  The living selector's absolute-negative-height refusal is now removed after
  144 original/Rust controls (47,520 words). A 128-frame native acquisition agrees
  with Rust for 40 frames, including seven negative-height endpoints, then reaches
  another still-refused object-flag profile. Preserve that failed full comparison
  and acquire the following flag/state/health path; this is not a completed run.
  The new exact Bevy replay passes the former step-190 gate, stops at step 242
  without a device, and reaches step 348 with the real reserved/muted backend
  (three actual sound starts). The later unequipped depletion acquisition now
  covers all admitted control-mask combinations: 288 native branch controls
  invoke no services and only zero fuel; 1,536 jet-prefix controls still agree.
  Source f24febd passes step 348 without fuel refill or dummy effects, reaches
  step 441 with seven actual muted sink starts, then refuses the independent
  impact-reaction provider. Acquire that reaction before extending the replay;
  equipped shield/cloak depletion remains excluded. Long-run cancellation/re-entry
  remains unvalidated. The shared positional hard-landing preparation now matches
  256 native controls / 512 operations / 17,920 words, including its integer cue
  draw and two ordered floating intervals. Invalid late operands preserve RNG.
  This is preparation only. Bind the actual impact damage context and retained
  health/channel writes, contact precedence, positional cue transport, active
  effect execution and emitted-object cleanup before admitting the reaction.
  Explicit positional activation configuration now matches 256 original-PC
  controls / 3,840 words with the original audio-disabled gate: retained/pending
  cue, sizes/lifetime, angular rates and shared RNG. Prepared activation avoids
  repeating root draws; general/timed phase admission stays unchanged. Legacy
  burst controls still match 315 objects / 6,018 words. The separate owned birth
  now publishes a real Session state-78 actor before the required cue provider,
  then executes size/lifetime/angular commands with its shared RNG. Complete
  normalized headers/payloads match 256 native endpoints and four cue-entry
  snapshots / 67,600 words, using the original audio-disabled gate. Source-data
  controls cover interleaved provider draws, retained late failure, cross-factory
  replay refusal and image/cache ownership. Successful birth retires its temporary
  context; failed active contexts cannot use prepared-only cleanup. This is CPU
  birth, not live cue transport or complete effect execution. The owned timed
  class-867 callback now advances actual age/size/fades, angles/cache, descriptor
  clocks and local references with a shared world-owned ANM epoch. First entry
  does not age even at zero time; expiry stops the retained cue before marking.
  Late stop failure keeps completed writes and forbids another attempt. Across
  64 native sequences / 384 callbacks, all 512 normalized full snapshots including
  stop entry match 141,824 words. Native audio remains disabled and local time
  supplied. Actor-local core retirement now requires tracked external release,
  rechecks references, drops the acquired payload/reference ownership and unlinks
  its common registration. Native controls cover 192 retirements/reuses with a
  preserved live peer: 53,184 release-entry state words and 2,880 ownership-protocol
  words match. Source-data checks retain failed release/new-reference effects
  without replay and reject foreign/stale/referenced identities. The enclosing
  propagation, active-context, global audio/reference prepass, other profiles and world scheduling remain open.
  Actual ready positional transport is now device-tested as described below;
  main reaction binding remains pending. Next search prototype
  PS2 names for each actual cleanup-prepass or impact service before acquisition,
  then bind the independent damage/channel composition. Explicit context
  cancellation and pointer-slot reuse semantics remain separate from core actor
  retirement. Preserve identities/aliases; current touched-helper attributions
  remain unknown.
  Before binding impact audio, retain separate effect-VM and audio-module RNG
  owners. Original module-specific TLS allocation/getter controls and 20 native
  interleavings keep six VM draws independent of one frequency draw. OS TLS and
  existing thread blocks are supplied; no original launch/device is certified.
  Both source impact cues vary frequency. Existing supplied-provider interleaving
  tests do not prove shared live ownership. Reuse actual ready-voice transport
  with its audio state, preserving attachment-root play/stop routing, source-miss
  versus decode/device failure and real start acknowledgement. Do not redirect
  audio variation into the VM state or acknowledge a merely queued entity.
  The App now reserves real source PCM and provides actual ready positional
  play/stop/tracked release with separate audio RNG, acquired owner attenuation
  and root identity. Thirty-two native parameter cases match 160 words; two
  actual muted Bevy starts additionally match ten words. Source controls verify
  same-sound peer preservation, core release, late sink failure quarantine and
  zero audio assets after flush. Queued PCM without a device fails before audio
  draws and retains the published actor/context without replay. Reservation is
  wired into the owned inspection, but the secondary reaction does not yet call
  this provider. Next bind it only with acquired damage/channel/context ordering;
  retain the supplied listener/local anchor and unverified process-seed timeline
  as separate prerequisites. Do not replace the step-441 refusal with a dummy
  reaction. Audible fidelity and enclosing cleanup/world scheduling remain open.
  The exact ad508a4 common executable repeats seven muted jet starts and real
  paused impact reservations, then the expected step-441 refusal. This confirms
  the prefix regression, not impact playback or completed movement cycles.
  The owned secondary now composes actual Session health and positional
  preparation before normal pistol states 61/62, with damage preceding contact
  precedence and previous-state slide work preceding the channel setter.
  Original controls match 628 complete selectors / 209,615 state/protocol words;
  differing live/current-history positions are acquired for self-point kind16.
  A separate 64-prefix control matches 21,056 words at the pain-voice entry.
  The actual supplied falling-entry primary retains 15 damage, zero contexts and
  unchanged VM RNG, then quarantines its missing voice service without replay.
  Its actor countdown is deliberately negative: do not clamp/reset it or supply
  silent audio. The owned voice tail now preserves replacement cooldown/shared
  timer ordering: 136 native/Rust contexts / 136 cue entries / 1,224 selected words
  agree, including ratio and integer-choice boundaries. The Session binds its
  actual shared countdown; an optional primary voice provider completes one
  falling-entry frame with supplied cues and preserves both late-failure paths
  without replay. This is CPU composition, not actual voice transport. Next bind
  the actual mission gates and complete movement/injury lifecycle before binding the App
  primary. Local pain/ambient transport is now independently device-tested:
  960 native/Rust 2D caller cases / 16,968 selected words cover required-service
  order and descriptor/owner reuse. Four damage cues plus one jet cue reach real
  muted sinks; two reuse calls draw nothing. The typed-root adapter shares the
  actual backend without mutable aliasing, and selected sink loss refuses while
  unrelated loss preserves reuse. Quarantine/release removes owned assets.
  General instance retirement/cadence, nonlocal routing and restart transport
  remain open; no complete player trajectory or audible fidelity follows. The main inspection still supplies no impact provider and keeps
  step 441; native gate production, full wounded trajectory, heavy carried channel,
  active effect scheduling and cleanup remain prerequisites. The existing
  positional effect transport is for later activation, not secondary preparation.
  Post-impact selector continuation now admits states 61/62 and all acquired
  air directions: 1,680 native contexts / 560,640 selected words agree, including
  816 pre-weapon-commit boundaries. Another 48 contexts explicitly refuse the
  actual idle-draw callback; no fabricated pointer or immediate commit substitutes
  for it. These unblended controls supply floor, damage, velocity history and
  positive idle timer. Those selector-only controls did not validate a wounded
  whole primary. The subsequent whole-primary and pistol ANM/wield bindings are
  now acquired; the old selector-only refusals remain historical controls. The
  .8 renderer also handles the early unequipped interval. Actual ordinary world
  admission and remaining idle/impact/FX providers stay open.
  Full-primary discovery now identifies damage-smoke preparation as an additional
  prerequisite: three original 128-frame controls expose the context/VM draw
  after a supplied wound. The bounded policy matches 2,080 contexts / 18,780
  selected words; separate real preparation/release matches 256 contexts /
  16,640 words. The actual prepared adapter passes source-resource reuse,
  replacement, display-reset, stale/foreign and late-failure controls. Bind its
  persistent owner and actual display decision at the pre-secondary boundary.
  This subsequent binding now passes 384 complete acquired primary frames /
  124,800 normalized header/payload/VM words with supplied wounds and display
  snapshots. The typed resident owns smoke across frames before the periodic scan;
  its required display is source/frame checked. Late selector failure retains
  context/RNG and quarantines replay; prepared cancellation preserves peers.
  Real owned impact -> following wounded frame also preserves health and completed
  supplied cues. The primary now admits its bounded nonlethal profile with that
  explicit service; independent healthy-only APIs keep their guards. Acquire App
  camera-owner/global gate production, active smoke/emitted-object lifetime and
  full movement/injury trajectory before ordinary gameplay admission. The App
  still supplies no impact/voice/display provider for this path.
  The retained smoke constructor now stages real state78 resources, hidden-effect
  flags and its ranged descendant bank: 24 native/Rust constructions / 11,880
  normalized words agree; 72 additional native retained-context callbacks do not
  recreate the object or draw again. Canonical activation now keeps the occupied
  context, actual Session emitter and head insertion into list14. A further 24
  native activation/stop cases match 4,632 words; the bounded explicit stop marks
  the object dead before retiring its context and preserves its lists/resources.
  Sixteen supplied wounded-primary frames retain/reset/cancel active ownership.
  Parent-reference invalidation now retains the context in ParentLost before or
  after construction: 48 native/Rust cases / 576 words agree, including repeated
  cleanup and explicit stop after loss. Current and historical recipient
  identities stay distinct; missing live storage/foreign Sessions are refused.
  Explicitly stopped, unadvanced smoke now has canonical teardown after context
  retirement: 24 native controls / 216 selected Rust ownership results agree.
  The native bank-before-payload free order is observed separately; installed
  weak-owner, count, peer and generation checks cover actual Rust release.
  Dead-parent attachment invalidation precedes destruction. Unacquired service
  variants and dependent children refuse before release.
  The canonical hidden emitter callback now runs with explicit actor-local time,
  actual source-pool/RNG/stamp ownership and a required current guide resolver.
  The first call advances ANM without emission; later calls use preceding
  sampled guides, a strict-negative channel and at most one real child request.
  The acquired child null-pass consumes two size and one gravity draw; side speed
  belongs to active interpretation. Across three programs/eight supplied seeds,
  240 native/Rust callbacks agree on 2,640 selected words and 72 child requests.
  Installed controls cover exact boundaries, invalid/repeated calls, late guide
  failure retaining clock/RNG, quarantine and stopped teardown after owned calls.
  This is deferred child preparation, not active particles or a renderer.
  Descendants now activate into the common Session timed owner, consuming four
  active size/gravity/side-speed draws after their distinct null pass. The acquired
  ease-out size flag stays distinct from linear sizing. Forty-eight constructions,
  their first callbacks and next pre-velocity prefixes match 144 snapshots /
  14,976 selected native/Rust words. Installed controls connect actual returned
  emitter children, retain detached children after emitter destruction, preserve
  required-physics failure prefixes and refuse replay/stale or altered requests.
  Initial velocity now writes the common physical header before integration;
  no duplicate canonical velocity is retained. Source/rotated/nonorthogonal bases
  match 432 native/Rust snapshots / 47,520 selected words. The concrete Session
  smoke callback reuses main's actual motion/affine/gravity phases, preserves
  independent supplied clocks and marks finite expiry without a child program.
  Forty-eight constructions and first/moving/expiry callbacks match 288 snapshots
  / 31,680 selected words with empty environment population. Missing physical
  clocks retain completed launch stores and quarantine replay; actual movement
  and expiry are installed-tested. The actor/resources remain until destruction.
  Expired detached children now have bounded canonical destruction after actual
  origin retirement. Forty-eight native common-cleanup controls with living
  shared-class peers match 432 selected ownership results. Payload release before
  reference release is observed separately; installed weak-owner/count/list,
  peer and newer-generation controls verify actual Rust lifetime. Common walks,
  live/failed actors, foreign origins, optional services and dependent children
  refuse before release. No allocator-address/reuse equivalence is claimed.
  Canonical smoke draw packets now bind actual identity, model/vertex buffers,
  affine/facing and changing transparency without advancing clocks or RNG. The
  normal mission installs a Bevy consumer using common unlit materials, actual
  source textures/geometry and actor/mission asset retirement. Native draw matrix/
  cull fragments match 576 packets / 9,792 selected words with supplied views/slot.
  Installed App packets and CPU Bevy asset/entity lifecycle controls pass; they
  create no graphics device. World/effect pass multiplicity stays distinct.
  The driver still lacks impact/voice/display and FX birth/world owners: this
  consumer creates no actors. Next validate actual GPU submission, native alpha
  queue ordering and birth/clock/cleanup ownership; acquire populated terrain/
  contact, live parent/child transforms and ordinary world admission. Preserve
  the completed prototype PS2 lookups (all unassigned), exact PC identity, old
  aliases, separate preparation/active draws and source image ownership. See
  docs/OWNED_MECC_CONTACT.md for the staged constructor contract.
  The native no-play startup projection is now acquired separately: 32 dispatcher
  contexts and 216 attachment-wrapper contexts / 680 selected words agree; the
  real suppressed voice tail also matches 64 contexts / 64 cue entries / 576 words.
  The typed local-voice adapter handles explicit suppression without backend/device
  access while preserving VM cooldown/shared draws. Capture muting is separate.
  Bind the actual startup owner for all affected paths, then acquire other wrappers
  and jet-sequence no-play behavior; do not use this option as a silent default
  provider to pass step 441. The shared damage inhibition flag has input/editor-UI
  writers; its full transitions remain unbound. Keep the historical `cutscene`
  label as an alias until its actual producer is established, rather than deriving
  it from cinematic activity. These are separate prerequisites from no-play.
  Keep the low-floor flag/state/health
  acquisition as a separate prerequisite rather than inferring it from this path.
  Bind the prepared effect's later active interpreter, emitted-object cleanup
  and real world scheduling, then independent impact reactions. Prepared-only
  cleanup is not active-effect cleanup. The 128-step inspection
  cycles cover resource retirement separately and do not validate this trajectory.
- Ordinary camera: the owned mission inspection driver now owns sequential
  direct-angle camera production after primary/held updates, using actual scene
  terrain and prepared rigid meshes. The presentation consumes the generated
  view/cache instead of recomputing it from the player look. Camera and clipping
  CPU controls pass 64/256 cases respectively; see docs/OWNED_CAMERA.md and the
  receipt-bound runtime checkpoint in docs/RELEASES.md. Normal campaign admission,
  native list/model/part preparation, configured angle smoothing, special camera
  modes, enclosing world admission and main-driver subjective fire/drawing binding
  remain prerequisites. The
  existing inspection gate and `fire: None` remain; this is not a default-route
  owned readiness claim.
- Actor/projectile/effect scheduling, damage, mission objectives and progression.
- Projectile terrain occlusion: the selected-controller pistol and development
  arena now limit object/target queries to the terrain-clipped segment, as the
  owned-flight path already does. The old code fails the new behind-terrain
  regression; corrected before/behind controls pass. This does not complete
  owned firing, actor reactions, live list admission or native trajectory fidelity.
  The GNU build passed both silent three-launch lifecycle endpoints and the real-data
  declared-obstacle, empty-obstacle and development-target damage/reset replays
  on 5 November 2026. The exact behind-terrain case remains a synthetic proof.
- Cinematic integration proceeds through reviewed runtime patches; preserve the
  concurrent gameplay implementation. See the dedicated coverage and prerequisites below.
- Campaign menu-to-mission and manual controls require interactive checks.
  Silent development-session cycles passed on 4 November 2026 for the recorded
  transition binary: three launches/three returns and three launches/two returns
  ending in development gameplay, with fresh state and owned-entity cleanup
  markers. Reproduce with tools.runtime_smoke; this does not establish campaign
  loading, complete memory reclamation, manual input or visual fidelity.
- Windows downloads are owner-authorized without mandatory human release review.
  Require complete dependency/toolchain notices, an exact build/review receipt,
  asset-free package and independent checksum verification. See
  docs/DISTRIBUTION_REVIEW.md. The constgebra Apache option and conservative
  Rust/GCC/MinGW notices are now included; missing notices still block packaging.
- Add native Linux and macOS previews later, with separate build, runtime and
  notice validation. Do not label the Windows binary cross-platform.
- Preserve the AI-assisted source-review limitations recorded in
  docs/PUBLICATION_REVIEW.md; future reconstructed code and fixtures need their own
  provenance checks. Escalate concrete protected-material concerns before exposure.
- Source cutover is complete after technical review and clean-clone checks; the
  owner-authorized repository is public, with Pages enabled for this project.
  Continue checking exact-revision hosted results and validate each public binary package.
- Dashboard: all 302 owner-authorized historical comparisons have public labels,
  draggable superimposed-image dividers and an optional side-by-side view, without
  private report paths. Use grouped roadmap tables and explicit state colors/counts.
  Keep historical captures separate from current-build proof.
  Future captures require the same metadata/provenance filtering and hash inventory.
  Three reviewed engine captures and the cover now render directly in HTML;
  the complete comparison gallery appears before the progress tables.

## Cinematics / Flick: coverage and next prerequisites

- Ordinary transition check on local source `e579332`: actual menu clicks enter
  the first Story1 mission; Escape skips its visible opening into Mecc control,
  and another Escape returns to the menu. A second actual menu entry then reaches
  the natural end of all 14 declared directors with drained voices and returns
  to Mecc control; menu return and F10 close the owned test window. Both tickets
  release their tracked mission/film/text resources. This muted OS-input check
  is separate from scripted replays, later NPC/landing source, the public
  download and complete timing/audio/visual fidelity. No new timed-FX consumer
  or whole-scene certification follows from it.
- Next shared queue delivery: connect the source-marked timed-shot family to
  the canonical mission Session, including its real support, retirement child
  and cleanup. The retained program survey identifies 77 requests in seven
  sources; the first affected Story2 completion chain has two shot-only sources
  followed by a source mixing shots and other families. Reuse the existing
  complete-program, callback and retirement controls. Ordinary actor parents
  cannot stand in for virtual Flick supports, and preview draw submission does
  not establish live queue admission.
  The canonical timed-owner API now distinguishes actual actor parents from
  virtual Flick supports and retains source scope on positional retirement
  children. Staging moves the existing payload/resources into Session; failed
  owner checks retain the context and active RNG, and cut cleanup refuses an
  in-progress callback. Installed controls exercise foreign/stale supports,
  a real retirement child and independent-generation cancellation. This is a
  CPU dependency only: the main Flick dispatcher does not consume these APIs
  yet. Bind actual event dispatch, clocks/RNG and required world services before
  claiming menu availability; do not substitute an ordinary parent or no-op
  physical/retirement provider. The retained ordinary preparation comparisons
  still pass through their shared callback path, with supplied boundaries.
  A new dependency control executes the exact PC thread-state initializer,
  random helper and time-sampled seed setter: state survives repeated calls on
  one supplied thread, stays separate on another, and an actual setter replaces
  the lazy initial seed. A follow-up identifies the other discovered direct
  setter as demo playback: six supplied two-header cases restore the first
  header's seed unchanged, while four short/version-invalid cases refuse before
  the setter. Independent native diagnostics distinguish this from ordinary
  mission loading. The time-seeding wrapper is reachable from the executable's
  startup chain before its message loop; direct-branch analysis finds no return
  edge from that loop to the seed call. This is bounded static/control evidence,
  not proof of actual thread scheduling, all indirect writes or live draw order.
  The mission's current RNG state and sharing with the renderer remain open.
  Preserve the existing
  partial-preview limitation; do not promote a per-director seed reset into the
  native runtime contract. No queue gap or complete-scene count closes here.
- Persistent main-renderer batch: private source `04cb614` produces all 23
  selected-director images through four startup and nineteen completion chains,
  reusing one exact-build image. Each has same-ticket/director creation, visible
  draw submission and GPU preparation. These first-active snapshots reach 24
  of 25 declared requests; the second request in one source occurs later.
  Source `d87ffc5` initially suspended on a post-advance clock tick before that
  request was dispatched. Its apparent late-sample success is rejected.
  The corrected observer records the command cursor's actual evaluation tick,
  checks the consumed effect revision/director/generation, and waits for every
  live persistent owner to advance twice. It preserves native dispatch order.
  A separate receipt-bound `2ad85fa` capture reaches and draws both request
  offsets, with both owners advanced. Keep the two executable scopes distinct.
  The current queue already shares supports by declared effect slot; no inferred
  placement, duration or retarget policy was substituted. Original world/lifetime
  behavior, full playback and native pixels remain to certify.

- Reached-time image comparison: the main-menu persistent observer accepts an
  optional tick bound for an explicitly selected director. It waits for actual
  playback and Session-owned updates, then suspends the reached state for GPU
  capture. It writes no source time or effect lifetime. A receipt-bound MinGW
  build of `d87ffc5` passes selected startup and completion captures, including a
  nonzero animation origin, the default observer and five invalid-input refusals.
  A misplaced negative-test profile directory is retained as a failed harness
  attempt; it supplied no guard evidence before that fixture was corrected.
  Reported-time comparisons make earlier apparent pose differences much smaller;
  native final-image phase, global lighting/glare phase and complete fidelity
  remain unverified. Source origins must be read per director, never assumed.
  The retained original source/table/protocol identities remain prerequisites.

- First ordinary mission transport regression: a private receipt-bound MinGW
  build of combined source `04cb614` follows Story1 menu mission 0 through all
  fourteen declared directors and nine voice commands on each of two entries.
  Actual source terminals and drained muted sinks lead to the Mecc preview;
  both menu returns release tracked entities, movie assets and rendered text
  atlases. The same executable captures an actual persistent owner from Rstory1
  menu mission 2. Its installed ownership cohort also passes after the merge.
  These are scripted/offscreen transport controls, not verified normal input,
  ordinary mission gameplay, native timing or visual fidelity. Real skip input
  and the film-to-player interaction remain the next Flick runtime checks;
  preserve the separate Mecc action/controller work. No matching first-opening
  reference was found in the retained set of 226 native-image reports searched;
  do not transfer another film's visual evidence. Frozen downloads are unchanged.

- Active persistent capture from the main build: `showcase-persistent` now waits
  for an actual Session-owned effect to advance twice in the selected menu
  mission, then records the reached director/tick and suspends for GPU capture.
  The optional sequence filter does not seek or create an effect. Completion
  samples reuse the menu's existing `CompletionReplay` intent without completing
  objectives or claiming native replay-state reconstruction. The capture gate
  now admits the mounted mission-film camera only with its existing explicit
  `cinematic_capture_ready` observation, preserving replay guards.
  A receipt-bound MinGW build passes one startup sample and one filtered
  completion sample after eleven real director transitions, with actual owned
  effects, prepared GPU assets, no injected input and device-free silent capture.
  Invalid identifier/role combinations refuse. These are inspection samples,
  not ordinary gameplay, full playback or visual/temporal fidelity proof.
  Menu declaration mapping covers 56 missions: four persistent cohort sources
  are in startup chains and nineteen in completion chains; one unrelated startup
  request has no matching world-table entry and remains an explicit refusal.
  Retained exact-profile image candidates exist, but their exact image clock and
  source-effect attribution need review before pixel-aligned comparisons. Continue
  current/original camera, pose, material and draw-queue comparisons; leave native
  pool/world population and complete gameplay-transition requirements open.

- Persistent named-selection follow-up: all 25 requests in the 23-source cohort
  resolve to two programs whose normal/lite choices identify the same actual
  image entry. The current invariant guard therefore needs no invented load,
  quality or camera default. Both original source-helper/named-preparation paths
  were compared across 144 supplied count, quality, distance and camera contexts;
  all retained the source program and cinematic context mark, including 60
  actual camera-query paths. Two additional entries stop at the distinct count
  query of the alternate flag branch; they are not completed preparations.
  This is preparation/selection evidence, with no object allocation or physical
  occupancy proof. The count filter is real; its two possible selections agree
  for this cohort. Preserve real producer requirements for non-invariant targets,
  physical pool capacity/cleanup, mission populations and world scheduling.
  Reused renderer evidence also preserves its temporary director-clock scope;
  no clock substitution or new duration is justified by this follow-up.
  Runtime code, the frozen preview identity and the 545-source gap counts are
  unchanged. Next compare the current main-rendered persistent geometry/materials
  against identity-bound original evidence while acquiring the remaining world
  producers. Keep all unchecked pixels, timing and full gameplay transitions open.

- Constant persistent ownership: the bounded 23-source /25-request cohort now
  moves its actual state storage, header, channels and references into the active
  mission Session. Queue entries retain typed identities; the main renderer reads
  that same owner. Shared support slots are scoped by ticket/director/generation,
  distinct from ordinary actors, and terminal requests still refresh them.
  The constant callback keeps aging disabled rather than inventing a duration.
  Actual callback/ANM/bind order retains completed writes after late failure and
  refuses replay. Host cancellation checks incoming typed references before
  removing the source cohort; unrelated residents and other generations survive.
  Installed ownership controls cover all 23 sources /25 requests and 92 queue
  lifecycles. Retained original-PC controls also match 50 route cases and 14
  preparation states through actual Session objects; clock/support/model-query
  inputs remain supplied, and these are not new original recordings.
  Exact combined source `88dd2ff` passes 894 Rust tests (82 ignored), strict
  Clippy/Rustfmt, the cohort, ordinary timed preparation, camera/actor roles and
  nine Delphi installed controls. Its receipt-bound MinGW executable passes both
  silent development endpoints, three active persistent cancellations and two
  source-terminal/re-entry cycles with real muted sinks and text cleanup.
  Published preview .7 pins that exact source; notices/package/public-download
  checks pass. Its fresh census covers 545 sources /16 worlds, zero preparation
  errors, 59 reported-gap sources, 56 general-queue refusals and zero certified films.
  This closes duplicate host ownership, not native world admission, stock,
  current populations, clock/RNG ownership, world cadence or virtual-support
  lifetime parity. Attribution remains unknown. Full visual/audio/timing and
  ordinary gameplay transitions stay open; no complete film is certified.

- Persistent selector follow-up: 900 private original-PC/Rust controls now
  execute the real model selector and prepared-format query instead of supplying
  slot zero and a positive alpha answer. The controlled descriptor formats cover
  0 through 8, with automatic/forced selector entry modes, birth and four owned
  preparations, and near/boundary/far draw-range cases for two source programs.
  All 2,376 format answers and 1,188 model selections match the existing public
  kernels. The source model table and both nonzero material-routing scalars also
  match resources in all four cohort worlds. Within this bounded domain the
  eligible parts remain deferred across all supplied formats; this does not
  acquire the actual resident descriptor producer, GPU preparation, global queue
  ordering or pixels. No runtime code, dependency, downloadable capability or
  inventory count changes; the exact preview and receipts above remain separate.
  Prototype PS2 searches precede this follow-up; attribution stays unknown.
  Retained ordinary-world population evidence remains diagnostic: the exact-
  binary capture contains only a post-attachment sample, while the older loading
  trace has a separate, incomplete identity chain. Neither proves an atomic
  allocator census or whole-world admission. Next: acquire identity-bound world
  population/scheduling and actual texture/material consumers, then the general
  and mixed queue families. Do not derive a shared quota from a list length.

- Persistent draw-traversal milestone: first owned constant-effect preparation
  now consumes the acquired constructor gate and publishes active geometry,
  including zero-delta preparation. The common film submits each bounded
  attached part through the ordinary and adjacent effect traversals. Only the
  ordinary route uses the current source camera/director range; both use the
  same owned matrix, channel, mesh and material, without a second clock.
  Private original-PC/Rust controls match 50 actual source-object part-selection
  cases and 14 preparation states, with supplied camera, alpha-query and model-
  slot boundaries. Both entry/release cycles of all 23 sources / 25 requests
  pass near/far route checks. Prototype PS2 lookups remain unknown attributions.
  Exact GNU source `da01d3b` passes three live-object cancellations, both
  development endpoints and two Rstory1 mission-index-2 source-terminal/re-entry
  cycles with silent voice/text release. Actual muted menu controls on Rstory5
  original mission index 2 pass two 19-director natural endings, then a third
  entry with double-click after birth and both rendered routes, Escape back to
  the menu and tracked cleanup. Three profile files remain unchanged after
  initial unlock. These controls retain the partial free-camera endpoint and
  gameplay refusal. Original global sort, raster/material equivalence, complete
  world occupancy/admission, native cadence and full visual/audio/subtitle parity
  remain open. Draw counts do not certify a scene or reduce the gap inventory.

- Persistent attached-FX implementation milestone: the main film now consumes
  actual FLK39 events through source-marked, ticket-owned contexts and objects,
  using the shared attached constructor and current owned channel/reference
  outputs in the common renderer. Retiring a context keeps its object alive;
  repeated source slots retain earlier objects on the same current support.
  Director changes and film release discard the marked objects without lifetime
  children. The existing mission-readiness refusal is retained.
  The refreshed whole-corpus inventory on source `da01d3b4306a168ea6aecfbcf864a7be6167a8e6`
  prepares all 545 sources / 16 worlds with zero top-level errors; it records
  23 bounded persistent sources / 25 requests. CPU creation/update/retirement
  controls pass both entries of all 23 (50 objects created and released), and
  find no later carrier/ancestor link, offset or scale commands in those 25
  requests. Four native/Rust supplied-support matrices match all 68 words.
  Actual native source-helper reuse controls retain both objects on one support;
  fixtures supply zero actors, resident resources and outer allocation services.
  Prototype PS2 lookups precede this work; correspondence remains unknown.
  Main-menu natural/re-entry controls pass both Rstory1 mission 3 and Kstory1
  mission 1 on that exact executable, with real persistent births, owned clocks
  and zero remaining objects/contexts at release. Rstory1 also records its actual
  visible mesh parts. Both 54-director Story4 mission 2 natural/re-entry cycles
  also pass on that executable, with persistent/terminal dispatch and tracked
  resource cleanup. The subsequent exact GNU source
  `0b050fbcf89eeae0ff0dd473133d496ac3496aa7` passes three service cancellations
  after actual persistent objects advance, with zero remaining objects/contexts,
  two Rstory1 natural/re-entry cycles and both development lifecycle endpoints.
  The cyclic observer now stays pending until its requested object exists;
  whole-world presentation and one-shot capture completion cannot end this probe
  early. This tests cancellation services, not interactive skip gestures.
  A later silent interactive control of that same preview uses the actual main
  menu and Rstory1 mission 3: Escape skips after a persistent object is born,
  a second entry reaches natural completion, and a third entry skips with a
  double-click before the object is born. Each returns through the partial
  free-camera scene to the mission menu; tracked session entities and owned
  assets are released, with zero objects/contexts remaining. This does not admit
  Delphi gameplay or verify other scene/gesture combinations, audible playback,
  native pixels or whole-device resource lifetime. Double-click with an active
  persistent object was not tested on that earlier preview; the later combined
  build's Rstory5 completion control below covers that gesture separately.
  Native support-generation acquisition now covers 153 bounded producer cases
  (2,461 generation words) plus 20 original command-processor wait cases (1,294
  calls / 1,274 time updates). Within supplied silent scene/header boundaries,
  an unsatisfied wait updates the clock and renews director then actor generations;
  a satisfied wait dispatches onward without that update. Initial clock reset
  still renews generations. Actual source construction/render/cache phase and
  world scheduling remain prerequisites; these controls add no runtime behavior.
  Identity-bound prototype PS2 lookups remain unknown, separate from PC behavior.
  Follow-up source-actor controls cover 158 actors in all 23 bounded sources.
  Forty have independent channel clocks, but the source/reference audit finds
  none used by these 25 FX supports. With actual source camera binding, the
  original time/epoch routine and actual actor-channel updates, four supplied
  phase deltas produce 100 support samples / 1,700 words matching both the
  explicit-clock Rust projection and the current runtime clock selection.
  Twenty-five initial support caches are cold; a clean repetition agrees.
  This closes no whole-world admission or fidelity requirement. Full VM/frame
  scheduling and capacity remain to acquire; do not add
  a synthetic delay, first-frame pose or independent-clock substitution based
  only on the count of independent actors. The phase records and raw proofs
  remain private.
  The native active-context/preparation path now advances two retained object
  programs through eight preparations, including birth-frame channel advancement.
  Rust matches all 496 compared words; the context can retire while its object
  survives. The private harness now supplies sufficient stack for the real
  interpreter; no byte patch or invented first-frame delay is used. This bounded
  control does not establish whole-world allocation, capacity or scheduling.
  Source-declared completion replay is now integrated into Preview tools and the
  existing menu/loader/film lifecycle, with a distinct inspection launch intent.
  All 23 cohort sources have declared routes: four startup and 19 completion.
  Five completion choices across four cohort worlds preserve original mission
  indices; changed source bytes are refused. No guessed alias is added.
  Exact implementation source `4ef72a1` passes actual muted UI controls for
  Rstory5 mission 2 (19 directors) and mission 3 (33): both natural endings,
  then mission 2 re-entry and Escape after persistent birth. Tracked film assets,
  objects/contexts and session entities are released; the three preview profile
  files remain unchanged after initial unlock. Existing attachment omissions and
  a reserved Mecc audio-source refusal remain visible. The replay route does not
  reconstruct native live replay state, mark victory or admit Delphi gameplay.
  Combined source `c96c4a2` also passes actual muted UI double-click after birth
  and draw, returning to the menu with tracked cleanup and no reserved Mecc audio
  override. This verifies that gesture on Rstory5 mission 2 only; other scene and
  gesture combinations remain open. Both development lifecycle endpoints pass.
  Physical object-stock acquisition now executes the original initializer and
  constructs 3,000 simultaneous source-program objects with supplied resident
  resources/support. Three marked objects still occupy slots until the actual
  global cleanup pass; their freed slots are reused in observed order. All 3,003
  retirements finish with zero active objects and all 3,000 free slots restored.
  Three empty-free-head fixtures reach the original diagnostic entry; its fatal
  handler and recovery are not executed or certified. Failed early controls and
  an unproven generation-field interpretation remain private and rejected.
  A separate batch constructs all 158 Flick actors in the 23 bounded sources in
  an actual initialized stock: their construction leaves its counter, list and
  free head unchanged and never calls its object allocator. This observation
  excludes later VM callbacks, source FX and mission population. Do not equate
  Flick actor counts with ordinary-world occupancy or invent a per-film quota.
  Ordinary mission placement header follow-up: the shared owned declaration
  constructor now applies the acquired command3/4 object/status marks to its
  generic state0/state23 mission profiles after successful construction. World
  declarations and character-specific cold startup keep their existing routes;
  the already-acquired mission herd-marker path reuses the same header helper.
  A native 512-case control checks all 395,264 object bytes across the bounded
  template-copy/flag-store fragment, stopping before the initial affine writer.
  Rust agrees on all 512 header cases. The real source preparation path in four
  cohort worlds constructs and marks 32 mission actors and releases all tracked
  residents; its 40 existing declaration refusals remain explicit. Synthetic
  ownership controls reject failed/duplicate declarations without publishing or
  allocating another identity. This corrects owned header inputs, not physical
  stock accounting or complete mission admission.
  Initial-affine follow-up: the call after those placement marks is the acquired
  affine writer, not a behavior callback. The shared main-loader path now stages
  that cache from the source root pose and class scale before applying a later
  scale override. An override retains the real initial cache; current-pose queries
  refuse it until a genuine later writer runs. Failed preparation publishes no
  declaration, actor or resource identity. The unchanged affine kernels reuse
  their retained 2,048-case native control. A separate 64-case root/scale/writer
  control matches 2,304 words, including 42 scale changes that leave the cache
  untouched before an explicit rewrite. The first menu mission in each of four
  cohort worlds retains 24 current and eight stale mission caches, releases all
  101 tracked residents and preserves the 40 existing refusals. These 32 root declarations have no separate
  orientation-store requests. Other mission commands, locked-child construction,
  post-load services and full world/frame scheduling remain open; this does not
  establish complete native mission state or visual fidelity.
  Post-load CPU follow-up executes the complete acquired list helper: 96 lists /
  240 object visits / 64 pending-marker clears; all other object bytes, including
  affine caches, remain unchanged. Sixteen outside-grid cases stop at the original
  diagnostic branch, without running its handler or proving recovery. This is not
  a final-cache rewrite, full mission loading or a new Rust consumer. Producer
  follow-up reuses the exact-debug 512-case class configuration proof: all 30,720
  template/instance words match current Rust. The marker already comes from the
  shared class projection. All 2,104 acquired residents in the 56-mission CPU
  sweep have zero markers; 840 class-profile refusals and 10,852 other-state
  exclusions remain outside that result. Deprioritize this no-op dependency for
  these acquired profiles. Actual terrain-cell classification, wider caller/world
  phases, later affine writers and shared admission remain open. Continue the
  general/mixed FX selection, RNG and ownership producers; terminal-only requests
  in the older program survey must not be counted as nonterminal queue blockers.
  The physical capacity/recycle boundary is acquired; real mission occupancy,
  shared admission, error handling and full world scheduling remain open. No
  shared Rust capacity policy or new gameplay admission follows from CPU proof.
  The 59-source gap total, 56 general-queue admission refusals and 282 strict-
  profile reviews remain: this is a partial runtime path, not 23 fully admitted
  or faithful scenes. Native in-mission producers remain required for gameplay triggers; the
  source-backed inspection route does not implement those callbacks. Live support generations, native world scheduling/admission and pool
  capacity, complete rendering/audio/subtitle parity and broader interactive coverage remain
  open. Next: finish these persistent contracts, then the mixed/other queue
  families and the overlapping partial FX/audio/credits/resume priorities below.
  All-menu CPU follow-up: 56 named missions / 19 menu worlds prepare; acquired
  mission roots retain 438 current and 235 stale caches, with no additional root
  orientation requests. All 2,104 constructed residents release. Preserve the
  840 class-profile refusals and 10,852 other-state exclusions (per-mission
  counts). Actual world admission and scene fidelity remain unverified.

- Preserve actual source-end/owned-voice-drain observations across transport
  cleanup. The replay observer previously could miss a sink becoming empty
  between its read and the normal retirement consumer, then wait in free
  inspection after the movie was removed. The transport now retains the
  ticket-bound terminal fact before releasing its camera/audio resources.
  A new attempt clears the prior fact; unrelated tickets cannot consume it;
  cancellation without observed source completion produces no fact. This is
  a lifecycle observation, not a synthesized Ready event or timing adjustment.
  Published .6 passes two actual offscreen terminal/re-entry cycles: both facts
  precede cleanup and their consumers run afterwards; cancellation fabricates none.
  Native timing and full film/gameplay fidelity remain open.

- Published preview .6 pins source `14d1ebf` (full identities in RELEASES.md),
  with reproducible MinGW build, complete notices, verified three-asset download
  and ten package members. Its exact runtime passes silent development, three
  persistent cancellations and two terminal/re-entry voice/text cleanup cycles.
  Fresh .6 census: 545 sources /16 worlds /0 preparation errors /59 gaps /56
  general-queue refusals /282 reviews /0 certified films. Visual/native timing
  coverage and manual .5 observations are not inherited. Later Delphi proximity and dependency-order
  source work remains outside this frozen executable.

- Canonical detached timed preparation now binds callback, shared finalization,
  environment and the unparented attachment tail to the existing Session actor.
  Floor, contact plane, velocity/history, model-rate history, hit/support and the
  inline physical flags/force projection retain one owner. Actual affine writes
  follow finalization; a late environment failure preserves completed contact
  state, leaves the old affine stale and quarantines further calls.
  Retained original-PC controls cover 128 parent/child cycles across sixteen
  actual static source terrains: 1,152 states /226,944 selected words and 902
  ground queries match without injecting per-step native entry state. Support,
  clocks, the acquired physical caller word and empty mesh/platform populations
  remain supplied. A late platform-error control retains physical contact and
  refuses replay. This is a Session dependency, not admission of more films.
  Next: actual mission geometry/populations, stock/occupancy and scheduling,
  clock/RNG producers, physical caller semantics beyond the supplied boundary,
  virtual Flick support lifetime/domain bridge and timed main-film rendering.
  Lower-level unreturned mutations remain open. No terrain, time, support or
  native pointer is invented; prototype PS2 attribution stays unknown.

- Source-only ordinary-environment prerequisite: shared finalization retains
  completed environment stages on later provider errors, including physical
  contact fields, inline-physics projection and completed-stage counters. A
  failed initial ground query retains the already cleared response/hit/support
  prefix; a failed platform query retains completed terrain/contact results.
  Callers must quarantine consumed phases rather than replay external services.
  Internal unreturned mutations from lower-level mesh/terrain resolvers still
  require their own continuations; this change does not acquire those contracts.
  The sixteen-terrain comparison remains unchanged: 1,152 states /299,520 words
  and 902 queries, with native entry data and empty mesh/platform populations
  supplied. The canonical timed preparation/header binding is now implemented as above;
  actual world providers and main-film admission remain open. Preview .6 includes
  this prerequisite, adding no certified scenes or visual coverage. Prototype PS2
  attribution stays unknown.

- Timed Session actors now own their physical velocity/history header alongside
  the actual inline physical payload. The shared force integrator consumes an
  independently supplied physical clock sample; no second actor registry or Mecc
  controller is introduced. Motion, actual affine publication, gravity/friction,
  deferred size/orientation and ANM remain ordered phases. Owned motion/gravity
  refuse repeated consumption. Late gravity failures retain preceding affine and
  force writes; subsequent callbacks refuse replay. Motion failures leave the
  derived affine stale; later ANM failures retain completed matrix stores.
  Reused native positive/zero controls retain 576 states /100,224 selected words;
  an additional 3,456 native velocity/history words and 768 intermediate phase
  samples /44,544 words exercise the new ownership and service order. These are
  bounded state78 parent/child controls, not additional scenes or complete physics.
  Dynamic headers begin from acquired ordinary allocation. The sixteen-grid
  comparison now also reaches their owned environment/header updates through
  ordinary preparation as above. Actual mission populations, stock/occupancy,
  dispatcher/model-rate/clock/RNG producers and main-film rendering/admission
  remain open. No successful terrain fallback is fabricated. Clock equality
  in a supplied fixture does not establish a shared live clock.
  Published preview-2026.11.10.4 pins the owned header at source `ffb2f60`;
  RELEASES.md/public-preview.json retain its full receipt/checksum identities.
  The exact build passes 870 Rust tests (65 ignored), targeted native/installed
  controls, silent development/cancellation/source-terminal/re-entry checks and
  independent verification of the three downloaded assets/ten package members.
  Its ordinary timed-film admission and visual/audio/native-gameplay fidelity
  remain unverified; no manual observations from .3 are inherited by .4.
  Its fresh 545-source /16-world census has zero preparation errors and retains
  59 gap sources, 56 general-queue refusals, 282 reviews and zero certified films.
  This updates the audited executable identity, not the scope of visual coverage.

- Detached ordinary-finalization comparison now executes the original complete
  parent/child preparation, retirement and cleanup against actual static terrain
  from all sixteen inventoried worlds. Across 128 controlled cycles, the shared
  Rust finalization/environment services match 1,152 finalizations, including
  640 detached states, all 299,520 header/payload words and 902 ground queries.
  Source grids retain their acquired prepared topology; dynamic ripples are
  disabled. The initial native fixture lacked its numeric-table initialization;
  executing the original initializer resolves the sloped-terrain discrepancy
  without changing Rust or inventing terrain. The earlier missing-grid failure
  is retained as historical evidence, superseded within this controlled scope.
  Entry headers, physical payload/history, affine and the actual caller-slot word
  remain supplied to the Rust finalizer. Mesh/platform population is explicitly
  empty. This closes the static-terrain finalization comparison prerequisite,
  not real mission population, world scheduling or film admission. The subsequent
  owned motion/header and ordinary preparation continuations are implemented
  above. Native stock/clock/RNG and actual film rendering/admission remain next.
  Virtual Flick supports keep their separate identity domain; no fake world slots.
  No binary change or newly certified scene follows from this CPU evidence.

- Detached timed actors now use the same Session registry and borrowed callback
  as their attached parents. Actual context consumption is one-shot; the original
  payload allocation, class resources, channels and reference cache remain owned.
  Physical/retirement services remain required. A real matrix write refreshes the
  derived affine cache, including before a later ANM error; partial physical work
  without that write leaves the old cache stale and the callback quarantined.
  Replayed retained controls match all 576 parent/child states /100,224 selected
  words through Session: 256 actual parent preparation states and 320 detached
  callbacks whose first ordinary preparation remains supplied. This adds a shared
  owner/consumer, not new native world coverage. A separate original-PC comparison
  checks eight constructor/list cases, six of which distinguish classification
  before wrapper flag changes. Attached creation retains its explicit zero mask;
  positional creation retains classification from pre-wrapper class fields. Later
  flag changes do not relist the actor. Eight Rust replays match those memberships.
  The supplied velocity/history/terrain fixture is not a physical world producer.
  The owned static detached preparation/environment and physical/header are now
  implemented above. Next: actual mission geometry/populations, native pool/stock
  retirement and occupancy, dispatcher/model-rate/clock/RNG and
  main-film rendering/admission. Caller Session selection remains explicit for
  positional requests. No additional complete film is certified by this step.
  Published preview-2026.11.10.2 pins this bounded owner at source `3a4d237`;
  full receipt/checksums are in RELEASES.md and public-preview.json. Exact-build
  checks pass 866 Rust tests (58 ignored), retained timed/impact controls,
  23 persistent sources /50 released objects, silent cancellation/re-entry and
  a muted manual first-opening natural end followed by second-entry double-click
  skip and menu return. Partial Mecc entry is observed; full gameplay is not.
  A fresh 545-source /16-world census retains 59 gaps, 56 general-FX refusals,
  282 reviews and zero certified films. Aggregate diagnostics do not identify
  every missing visual element. Actual virtual Flick supports must retain their
  own identity domain; do not consume ordinary world slots to fabricate parents.

- Attached timed actors now transfer into the existing Session registry: actual
  fields, inline payload, canonical channels and reference cache are borrowed by
  the same callback kernel as the staged owner. Source image, typed resources,
  origin and parent binding stay owned; no second live actor registry is added.
  Required physical/retirement services see the registered actor after the
  callback prefix has been published. Pending calls refuse re-entry; late errors
  preserve completed writes and actual child-context requests without replay.
  Shared ordinary parent preparation still retires from the pre-binding point.
  Replaying the retained original-PC controls through Session matches 256 parent
  preparation states /44,544 selected words. The standalone regression retains
  all 576 rows /100,224 words (256 parent preparation plus 320 detached callback
  states); these are reused controls, not new native coverage. Source checks also
  cover foreign-session refusal without context/RNG consumption, stale creation,
  payload allocation stability, pending-service refusal, clear and second entry.
  The later detached follow-up above closes the bounded constructor/list
  consumer. Next: actual dispatcher rates/clock, environment and physical/stock retirement producers,
  then connect this owner to main-film admission and rendering. Parent support
  and time are still supplied. This source-only dependency does not change the
  published preview13, the full-corpus counts or zero certified complete scenes.

- The acquired parented preparation now composes callback, existing common
  finalization and actual source attachment/history in native order. Retirement
  captures the current pre-binding point; even a marked parent then completes
  the current binding pass. Moving-support controls match 256 parent preparation
  states /44,544 selected words across positive and zero-delta variants. The same
  runs retain 320 detached callback regressions /55,680 selected words, with their
  initial detached post-preparation still supplied. Shared attachment/history
  publication is also used by existing main cinematic attached effects.
  This profile requires a real parent, physical storage, stationary-relative
  history and acquired no-sleep dispatcher inputs; unexpected footprint or
  environment work refuses. It reuses actor_finalization rather than a second
  cinematic physics implementation. The earlier detached fixture stopped at a
  missing terrain service; the sixteen-world controls and owned continuation
  above supersede that failure within their declared static profile. Actual
  dynamic terrain/populations, dispatcher model rates/clock producers,
  ordinary stock/world admission and scene fidelity remain open. Canonical
  attached Session transfer is now covered by the source follow-up above. The last full inventory and zero certified scenes are unchanged.

- Bounded timed effects now retain their source image, class/state resources,
  owned reference cache and one actual inline payload across context retirement.
  Their acquired callback orders the first-frame gate, lifetime/transparency,
  required physical service, matrix updates, shared ANM epoch/references and
  required retirement service before deferred marking. Positive and zero-delta
  original-PC controls match 576 callbacks / 100,224 selected configuration,
  header, payload, channel and matrix words across 64 controlled parent/child
  lifecycles. The fixture executes 192 common physical and 128 retirement service
  calls; ordinary post-callback preparation, motion/world inputs and stock remain
  supplied. These are not 64 separate source films or a complete world scheduler.
  An installed-data failure control retains resources after external owners drop,
  preserves partial physical/age writes and quarantines late failures without
  replay. The common first-entry helper is reused by existing main cinematic
  attached effects and owned positional impacts. The new timed owner itself is
  not yet admitted by the main film. Its owned ordinary preparation and physical
  header are now integrated above. Next: actual world geometry/populations,
  retirement/context/stock producers, support lifetimes and world RNG/cadence. All 545-source
  inventory totals and zero certified scenes remain unchanged; prototype PS2
  counterparts remain unknown.

  Published `preview-2026.11.09.11` pins this dependency to source
  `cf12894bb487da0395509eff112d35b6c40ef62a`, with 831 Rust tests /48 ignored,
  41 Python tests, formatting, strict Clippy and MinGW. One-time context consumption
  refuses stale creation without another RNG draw. The ownership/failure source
  control, all 23 persistent queue route/lifecycle checks and three source impact
  checks pass; five Delphi and the new Kabuto Session resource-phase check pass
  in the combined source. Exact-binary silent offscreen development endpoints,
  three active cancellations and two source-terminal/re-entry voice/text cleanup
  cycles pass. The fresh downloaded three-asset/ten-member bundle passes receipt,
  notices and checksum checks. This does not certify timed main-film admission or
  change the preview-6 full-corpus inventory. The later canonical Session
  transfer above closes that storage prerequisite for attached actors only;
  real world binding and complete timed-film admission remain open.

- The acquired timed attached and detached linear-gravity frames now compose
  their following VM commands with the shared owned initial constructor. Separate
  command-boundary controls isolate size, lifetime/fade, retirement binding and
  gravity effects within each original interpreter invocation. Sixty-four
  parent/child full-program states match 10,624 selected configuration, header,
  payload, channel, matrix, position and RNG words. Active attachment samples only
  once after context preparation; equal-size endpoints retain a disabled
  interpolation flag in four controlled native variants. Gravity preserves the distinct render word and
  physical payload alias. Wrong classes refuse without consuming RNG. The size
  writer preserves the existing affine bottom row; existing ordinary/cinematic
  attached effects and owned impacts reuse these acquired size/lifetime helpers.
  This is a bounded configuration dependency before ordinary preparation, not
  full actor/stock admission or a completed film. Context consumption, resources,
  references/ANM, live physical owner, callbacks, world RNG/cadence and retirement
  remain to compose. The last full 545-source census and fidelity counts remain
  unchanged; prototype PS2 counterparts remain unknown.

  Published `preview-2026.11.09.9` pins the configuration dependency to source
  `241739c14772a35cd3de73ab95a7693a9742db77`, with 829 Rust tests / 45 ignored,
  40 Python tests, MinGW/Rustfmt/strict Clippy and zero source-audit findings.
  Both offscreen development endpoints, three active cancellations and two
  source-terminal/re-entry voice/text cleanup cycles pass on that executable.
  The downloaded ten-member bundle and all three assets pass independent checks.
  Later combined source retains Delphi terrain/view scans and passes four silent
  Delphi and three impact controls. Keep the exact binary receipt and unchanged
  preview-6 full-corpus inventory separate from these dependency checks.

- Shared state78 construction now serves both existing attached/cinematic FX and
  owned positional impacts through one immutable class/spec/state preparation.
  The acquired attach/detach wrappers initialize their physical block through the
  shared reset and retain a typed originating cursor plus its payload presence.
  Attached construction previously omitted that presence. The physical view reads
  the actual owned payload; it survives context retirement without another block.
  Sixty-four parent/child constructor states match 10,432 selected native/Rust
  fields and RNG words before later VM commands. Class/origin refusals, independent
  payload mutation and access after context/resource-template retirement pass.
  A bounded cinematic timed-context API consumes the acquired preparatory draw
  and preserves the cinematic mark; different normal/lite selections and unknown
  inheritance producers refuse before allocation/RNG. All 23 persistent queues,
  their two entry/release cycles and both routes pass; the three silent source
  impact ownership/callback/retirement checks pass. These shared services are
  integrated dependencies, not complete timed parent/child world actors. Ordinary
  physical-slot ownership/admission, subsequent VM commands/callback composition,
  source parent-field binding and full retirement scheduling remain open.
  Published `preview-2026.11.09.7` pins the shared constructor to source
  `faa7195`; silent lifecycle/source-terminal/re-entry and independently downloaded
  package checks pass. Existing census/readiness/fidelity limits retain their scope.

- Source timed-FX actor fields now admit the acquired flag-only class opcode52,
  reusing the existing common flag projection. A 256-case native dispatch control
  checks 49,408 header words with all other words unchanged after dispatcher
  setup. The real parent/child resource projection now matches 64 allocator
  snapshots / 9,024 selected class/header/payload words; it previously refused
  the parent class. These snapshots precede effect-wrapper mutations and do not
  prove complete headers or owned state78 actor/world admission. Reuse the shared
  `physical_initial::reset`: a separate 256-case full-helper control matches
  3,840 words and preserves the opaque word and surrounding guards. Next acquire
  the owned timed parent/child wrapper, physical aliases and actual retirement
  binding; do not bypass the existing ordinary constructor's state78 refusal.

- Fresh preview `.6` CPU census rechecks all 545 installed sources / 16 worlds:
  zero top-level preparation errors, 59 gap sources, 56 general-queue prerequisites
  and 282 overlapping strict reviews. All category/count aggregates are unchanged;
  the reviewed public summary is repinned to the exact `2386822` executable
  receipt. This inventories declared consumers, not all missing rendered elements.
  No complete scene or visual/temporal/functional/audio parity is certified.

- Shared effect-word separation: attached/cinematic metadata now owns its
  independent render/effect flags. The previous constructor mixed the cinematic
  mark into the shared actor response/status word and tested that conflated word
  at first update. Constructor, callback and main route snapshots now agree with
  the actual separate native words. Eighteen controlled states / 774 header,
  channel and position words match, including independent supplied bits. All 23
  source-backed queues retain two entry/release cycles and near/far routing;
  50 part-selection cases and 14 preparation states still match. Real flag
  producers, full physical ownership/world scheduling and fidelity remain open.
  Published `preview-2026.11.09.6` pins this correction and the adjacent retirement/
  class-field prerequisites to source `2386822`. Silent lifecycle, source-terminal
  transport and downloaded package checks pass; no interactive or full-scene
  certification follows.

- Retirement-chain follow-up: 32 supplied native parent/child lifecycles now
  execute the actual global context updater, retirement helper, deferred mark,
  global object cleanup and child activation. The mark keeps the parent slot
  occupied; only cleanup frees it, and the child reuses that slot. All 64 object
  retirements finish with zero active object/context heads and both supplied
  eight-slot free lists fully restored. This is not mission population/capacity.
  Rust matches 1,024 selected RNG, construction, position and matrix words.
  Preview `preview-2026.11.09.5` pins this preparation dependency to source
  `32286b7`; receipt-bound silent lifecycle checks and the downloaded ten-member
  package pass. The mode/inheritance and physical-ownership prerequisites below
  remain open; no additional film admission is counted.
  The child initial frame is implemented in the shared skip service with no
  random draw. The shared context pool now prepares the acquired retirement mode
  from current parent object/render fields, preserving all eight combinations
  of its three inherited bits, source label, position and RNG. Thirty-two
  original-PC/Rust preparations match 320 selected words. Different normal/lite
  targets refuse before allocation or RNG; actual selection producers remain
  required there. This primitive neither marks nor frees the parent. The plain
  positional API retains its distinct mode. A further 96 supplied child callbacks
  match 384 position/age words; contact and actual world cadence stay open.
  Main cinematic ownership, actual parent-field/retirement-service binding, world
  RNG and frame scheduling remain unbound. No source becomes admitted from these
  controls. The existing published binary retains its earlier source receipt.

- Timed FX callback ordering: the shared Playback wrapper formerly discarded
  every zero-time callback, leaving its native first-update gate pending. It now
  executes that callback without inventing elapsed time. Native/Rust comparison
  covers 32 source constructions, two RNG phases, prepared matrices, lifetime
  aging and retirement requests (1,120 selected words). A further zero-time
  schedule matches 1,152 words across the same 32 contexts; a direct native
  initial-zero control confirms the gate independently of matrix preparation.
  The initial positional mismatch was an incomplete control phase: the actual
  ordinary preparation produces the Rust attachment matrix, so no placement
  change is justified. Main-runtime retirement-helper binding, child activation,
  parent release, actual world scheduling/RNG and complete rendering remain open. The
  queue/readiness guards and cinematic gap counts are preserved. These supplied
  contexts use the acquired nonphysical class; zero-time motion/contact profiles
  beyond that fixture still need their own native comparisons.
  Preview 2026.11.09.4 pins source7d639880 with 805 Rust tests / 32 ignored,
  40 Python tests and silent offscreen menu/cancel/natural-re-entry controls.
  Package receipt/notices/all ten member checksums pass again after download.

- General FX follow-up: the largest remaining family has 77 requests in seven
  sources, five with no other non-persistent family. The complete original named
  preparation consumes exactly one size-range RNG draw before creating any
  object. The shared Rust initialization service now implements this acquired
  seven-record frame, with finite operand validation and atomic RNG failure.
  All 64 supplied-seed native preparations agree with Rust. Normal/lite lookup
  resolves to the same source entry, so this frame needs no invented selection
  input. This is preparation only: actual world RNG, active object ownership and
  queue, lifetime/retirement-effect execution, source VM cadence and rendering
  remain open. No new film admission or gap-count reduction is claimed.
  Preview 2026.11.09.3 binds the preparation dependency to source95b5b434:
  798 Rust tests / 30 ignored, 40 Python tests and silent offscreen menu lifecycle,
  active-effect cancellation and source-terminal/re-entry checks pass. Package
  contents/notices/checksums are independently verified after public download.

- Published preview 2026.11.05.6 / FX-prefix milestone validated: the real source/ancestry audit covers 208 active
  requests in 72 sources. The former guard conflated Flick34 shadow descriptors,
  text state, ordinary draw range and numeric audio with placement mutations.
  Two command32 records affect actors outside their FX carrier ancestry. Typed
  framing/payload checks now admit these non-placement prefixes, while relevant
  carrier/ancestor offsets, scales/animation changes, unknown commands and cycles
  remain refused. Retained shadow construction research is reused, not converted
  into a claim of shadow raster fidelity.
  The full 545-source inventory now reports zero prefix refusals, 56 general
  nonterminal FX queue refusals, and 59 sources with implementation/preparation
  gaps (486 without reported gaps remain unverified). Fifty sources moved to the
  next real blocker; only two additional terminal-only bindings became admitted.
  Strict-profile review stays separate at 282 sources; zero complete scenes are
  certified. The 52-source bucket is not 52 corrected renderings.
  Exact-binary silent controls pass both 54-director natural/re-entry cycles for
  Story4 mission 2, both Story4 mission 1 control cycles and both development
  endpoints. The previously refused terminal pair actually spawns/retires in
  director42 on both long-chain entries. Text atlases and tracked film assets
  release; total GPU/process memory reclamation and native timing remain open.
  The long chain still ends in its explicit Mecc partial preview, with readiness
  gates intact. The control still reaches Gameplay.
  Initial queue plan: a private program survey separates 22 root
  programs, including a bounded persistent-attachment family with retained native
  construction/startup controls. Existing visual preview is not sufficient to
  acknowledge live queue, owner, opaque constructor fields or cleanup contracts.
  The source-bound follow-up finds 28 persistent requests in 26 sources. Twenty-
  three sources across four worlds contain only that nonterminal family (25
  requests); three sources also need other families. All 28 use attached mode
  and pass the existing initial class-facing profile. Prioritize that coherent
  23-source cohort for shared queue/backend integration, then mixed families.
  These were implementation candidates, not newly admitted or visually verified
  sources. Reused native startup controls supplied placeholder owners; real owner
  updates, world admission, slot reuse and source-marked cleanup still require
  their own integration evidence. Prototype PS2 candidate names were checked
  against the pinned ELF before continuing; correspondence remains unknown.
- Owner's active work order (5 November 2026): address the shared 52-source FX
  prefix refusal first, then general queue admission and partial FX services,
  followed by remaining audio/credits/resume prerequisites. Work alone, prefer
  background checks; necessary test windows/interactions are authorized, with
  sound muted and no unrelated focus changes. Re-run the whole-corpus inventory and actual silent menu
  lifecycle/transport controls after coherent integrations, updating this backlog,
  PROGRESS, the dashboard and receipt-bound MinGW previews. Keep unknown visual,
  temporal and functional behavior explicitly open; do not waive a real mutation
  or readiness guard merely to reduce an inventory count.

- Previous whole-corpus inventory baseline on the recorded public-runtime source: 545
  sources / 16 worlds, zero top-level preparation errors, 61 sources with a
  reported implementation/preparation gap. The 484 others remain unverified;
  they are not certified accurate. The independent strict-profile review queue
  contains 282 sources and overlaps the gap set. See the aggregate dashboard
  table and docs/cinematic-inventory-summary.json; per-source names, reasons,
  command counts and evidence remain in private JSON/TSV/HTML reports.
- Active priorities after the prefix correction (counts overlap):
  - General nonterminal FX queue: 56 sources exceed the admitted
    terminal-only profile. Connect real creation, update, retirement and ownership
    through the main dispatcher; partial preview geometry is not complete binding.
  - Partial visual FX services: 15 sources / six worlds retain contacts, sounds,
    trails, texture/density/cadence or cross-director lifetime limits. These counts
    overlap the refused binding set; do not add them as distinct broken scenes.
  - Numeric audio: 23 commands in two sources lack a live Flick consumer. Retained
    native table snapshots found the concerned IDs absent at sampled instants;
    audible impact at every dispatch remains unknown. Do not invent sound aliases.
  - Credits: nine commands in two sources lack the cinematic credits renderer.
  - External FX resume: one source still requires a real resume producer; do not
    substitute an arbitrary delay.
- Inventory review controls excluded 265 specialized attachment ownership routes
  from missing-geometry counts. Another 28 empty visual-preview requests across
  14 sources have admitted terminal-only mission bindings: no particle geometry
  is expected from those programs. Two remaining visual-preview refusal sources
  stay in the review queue. Strict-parser rejection is not evidence of a missing
  live draw, and the legacy opaque_blocks metadata field is effect-slot capacity.
  FLK and MDV opcode spaces remain distinct; this batch does not audit MDV music.
- Continue visual/reference comparison for all 545 sources, with exact source,
  terrain, build, camera and time attribution. Lighting, shadows, water, materials,
  temporal behavior and complete functional fidelity stay unknown until compared.
  This batch changes diagnostics only; it does not add cinematic playback features.
  The subsequent merge preserves the separate cold Kabuto lane; its combined
  source passes 705 Rust tests (16 ignored), 30 Python tests, formatting and
  Clippy. These checks do not relabel the pinned 545-source audit as a fresh run
  of that later executable.

- Scope: 545 historical sources across 16 worlds, including all variants. The
  retained research records 317 engine images, 57 native render observations and
  18 transport checks; **zero complete scenes have verified fidelity**. Historical
  evidence is private and is not proof of the current menu build.
- A fresh CPU preparation baseline on the preceding public runtime prepared all
  545 declared sources without a top-level error. Preparation deliberately retains
  deferred body-part, rigid-attachment and effect consumers. It does not verify
  GPU output, complete playback, voices, timing, transitions or gameplay admission.
- Reviewed runtime adaptations: unscaled point supports retain an identity basis
  for child references; terrain visibility preserves the retained exact-reference
  arithmetic order and division precision. The retained terrain control covers
  2,048 rays over 16 worlds. Neither result certifies scene rendering.
- Main-build text ownership: mission adoption selects the actual installation;
  film release drops its glyph nodes, camera, all atlas versions, font and cached
  language. Another ticket and a live standalone reader cannot be taken over.
  Synthetic release/re-entry tests pass, including preservation of unrelated images.
  Preview 2026.11.05.2 passed three offscreen selected-opening/cancellation cycles
  with fresh tickets and zero reported owned film assets, plus both main-build
  development lifecycle endpoints. Its exact GNU build, notices, package and
  downloaded checksums were verified. These short samples
  allocated no glyph atlas: GPU cleanup after visible subtitles, audio-clock
  progression and full subtitle visual/timing comparisons remain pending.
- Preview 2026.11.05.3: isolated, receipt-bound checks completed two natural
  source-terminal cycles for Story4 mission 1 (13 directors, 11 voices each,
  Gameplay) and Story1 mission 5 (one director, two voices, Mecc preview with
  campaign admission still incomplete). Both returned to the menu and re-entered.
  Story1's sync track retired before its director, with zero audio time and no
  fabricated tail. It declares no bitmap-text blocks/calls; automatic voice-caption
  policy is not established. Story4 retired 190 text entities and 12 atlas images
  per entry, including a last voice observed empty at retirement. Main-world
  owned image entries were gone; total GPU/process memory reclamation and subtitle
  pixel/timing parity remain unverified.
- Final synthetic validation used the isolated worktree target: 695 Rust passed,
  14 ignored, 20 Python passed, formatting/Clippy passed. The earlier shared-cache
  inventory was rejected. Both development lifecycle endpoints passed on the
  exact packaged executable, and the downloaded ZIP/checksums were verified.
  The completed .3 baseline passed 18/29 declared menu roots. Ten failed on the
  common unrelated Mecc cue preload; Story4 mission 2 failed on periodic-effect
  preview reserve exhaustion. Do not drop effects or enlarge a constant to hide
  that failure. Investigate actual scheduling, lifetime and render ownership.
  The .4 matrix stopped after 24 completed, passing roots out of 29; its last
  partial case and remaining roots are unverified. Transport passes do not
  certify complete scenes or all 545 sources.
- Published preview 2026.11.05.5 fixes fixed attached-emitter catch-up allocation.
  A diagnostic main build failed with four occupied slots after a measured
  215 ms callback; replaying its deltas with the actual source recipe reproduces
  the failure. Demand allocation preserves the fixed constructor's cold cache,
  requests, RNG order, lifetimes and retirement; expired slots are reused.
  Reference-channel admission is unchanged. The unlit renderer creates actual
  additional slots. Ordinary film updates now adopt late meshes, materials,
  buffers and draw entities, not only those created at director setup.
  The exact published executable passes two natural-terminal/menu/re-entry
  cycles each for Story4 missions 1 and 2, Story1 mission 5 and Rstory5 mission 2,
  plus both development endpoints. The previously failing long chain completes
  all 54 directors twice, with nonempty text-atlas cleanup, 38 late draw entities
  adopted per ticket and 7,702 tracked main-world film assets absent per release.
  697 Rust tests pass (14 ignored), 20 Python tests and Clippy pass. Independent
  downloaded package/notices/receipt checks pass. The later optional Mecc source
  work is preserved by merge and checked separately; do not attribute that newer
  source identity to the published executable.
  The subsequent combined-main source passes 699 Rust tests (14 ignored), Clippy,
  an isolated GNU build, both development endpoints and three selected-opening/
  cancellation cycles. That separate build does not repeat the long natural
  transport proof or verify the optional Mecc fire phase.
  Native allocator capacity, global scheduling, visual/audio/subtitle parity,
  skip input and complete GPU/process memory reclamation remain unverified.
- Read-only sync-track size inventory: all 545 files parsed, 51 declarations,
  49 distinct tracks; none falls below the acquired streaming-buffer size.
  This limits the immediate relevance of the unresolved short-stream constructor
  profile; it does not prove hardware timing, admission or the live caller state.
- Published preview 2026.11.05.4, validated on its isolated exact executable: Mecc-specific cue/carry/footstep
  preloads now require the actual single command11 declaration of kind2. Other
  or ambiguous starts retain generic actor lookup from their real catalogs and
  explicitly lack an implemented local-player cue profile. A failed Mecc player
  preparation must not suppress required Mecc sounds. Read-only packet controls
  identify kind3 in the failing Reaper entry and kind2 in the Mecc control.
  Two source-terminal/re-entry cycles passed for each of Rstory5 mission 2,
  Rstory1 mission 3, Story4 mission 1 and Kstory1 mission 1. Mecc retained its 22
  preloaded sources; other profiles reported no Mecc cues and no replacement
  samples. Both development lifecycle endpoints passed. The subsequent merged
  source passes 696 Rust tests/Clippy; its final package revalidation is pending.
  This does not implement Delphi/Kabuto audio or waive admission.
- Exact-reference audio research: 32 CPU query controls cover absent streams,
  supplied device failures/cursors and wrap state. Six additional controls execute
  the worker's retirement path after a supplied EOF/end notification, then the
  real cleanup and time query. Retiring the matching stream clears its clock;
  retiring another stream preserves the selected clock. No device, original
  thread or natural notification timing was verified by these controls.
- The common audio master now supplies zero after stream retirement, disabling
  drift correction while the director continues on its own clock. It no longer
  invents a realtime audio tail or rejects a director solely because its sync
  track ended first. Synthetic clock/restart/track-replacement controls pass in
  the isolated target. The exhausted-track Story1 menu control passed on the
  published executable. Native notification timing, small-buffer admission and
  device mix remain open. Analysis stays private.
- Preserve the menu -> selected mission -> preparation -> full movie -> skip or
  natural end -> gameplay -> menu -> second-entry acceptance path. The silent
  opening-cycle replay calls the real selection and cancellation services without
  key/mouse injection; it samples an opening, not natural completion or gameplay.
  Selected-opening master/voice systems now honor the explicit device-playback
  policy. A slow silent replay exposed players being queued without an audio
  plugin; the corrected combined build passes three cancellation cycles with
  zero queued players for each ticket. Prepared audio assets remain owned and
  released. Muted full-transport verification is separate from this control.
- Menu opening inventory: 56 selectable mission requests across 19 menu world
  entries; 29 declared opening chains, 26 without an opening request and one
  unresolved Kabuto name. Menu world entries include catalogs outside the
  16-world cinematic corpus. These are declarations, not playback coverage.
  The Kabuto case matches retained exact-reference name-resolution research:
  an absent table name does not justify an invented alias or another movie.
  Its live caller/world state and resulting mission flow remain unresolved.
- Common blockers remain: general effect dispatch beyond the admitted terminal
  binding, deferred mixed attachments/body variants, real world visibility inputs,
  glare/occlusion integration, exact audio-clock/end behavior and material/light/
  shadow/water comparisons. Review existing private evidence before new analysis;
  do not import the historical commit series or private fixtures in bulk.
- Do not broaden campaign readiness or invent placement, delays, effects or an
  audio tail to hide a mismatch. Supported partial previews remain explicit.
  Interactive controls, skip gestures and full-session validation are pending;
  current work is strictly offscreen, without focus changes, input or sound.

## All other game systems

Track concrete tasks here as each whole-game roadmap family is opened, including
Delphi, Kabuto, squad AI, bases/economy, multiplayer, saving, UI, audio and fidelity.
Preserve untouched families in the roadmap; do not replace it with recent CPU work.

## Parented preparation delivery checkpoint â€” 9 November 2026

Windows preview `preview-2026.11.09.13` retains exact source `ca6b2f8` and the
parented preparation dependency described above. Its silent development,
active-effect cancellation and source-terminal/re-entry checks pass; all three
downloaded assets and ten ZIP members are independently verified. Exact hashes
and validation scopes are in `docs/RELEASES.md` and `docs/public-preview.json`.
The 545-source census still has zero complete scenes verified. The later source
checkpoint transfers attached state into Session. The newer owned motion/header
and static detached ordinary preparation are implemented above. Actual dispatcher
rates/clock, dynamic mission populations, stock/retirement providers, virtual
support lifetimes and world scheduling remain before timed-film admission.
Manual input and complete visual/audio/temporal comparisons remain pending.
