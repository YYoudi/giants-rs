# Shops, player arsenal and inventory presentation

This feature method complements [RECONSTRUCTION_METHOD.md](RECONSTRUCTION_METHOD.md).
The active acceptance and remaining item families are centralized in
[BACKLOG.md](../BACKLOG.md). The owner prioritizes usable Mecc weapon shops before
further missions; the same framework must support independently acquired Delphi
shop rules. The current public preview remains the separate immutable snapshot
in public-preview.json until this new path is rendered, validated and published.

## Acquire the ordinary path

Inspect actual world/mission shop declarations and their entry/exit callbacks.
Search literal prototype PS2 function names before acquiring or changing a native
contract; preserve both binary identities and independently verify the PC behavior.
A name, automatic match, nearby function or icon declaration is not shop readiness.
Keep resource inventories, tables, disassembly, native controls and worksheets private.

Trace access and catalog choice through eligibility, purchase side effects,
inventory writes, selection, ammunition and actual projectile/hit ownership.
Determine the real price/resource rules rather than assuming money or free items.
Read the supplied HUD/menu/icon resources with the existing parsers; artwork names
alone establish neither slot order nor presentation behavior.

## Keep reusable owners

- Catalog and access: actual shop identity, character/faction, source tier and
  available choices, separate from a world actor's visual mesh.
- Transaction: acquired eligibility/cost/capacity and one committed inventory
  result; menu rendering and held input cannot repeatedly grant an item.
- Inventory/equipment: current session/player ownership, slots, quantities,
  selected item and carried effects. Share this owner with shots and the HUD.
- Weapon execution: acquired fire gates, depletion, launch, movement, collision,
  damage and effects. A larger copied pistol damage value is not a new weapon.
- Presentation: borrowed game resources, displayed slots/counts/selection and
  crosshair. Red feedback follows the actual target eligibility/range result;
  the reticle is not itself a firing gate unless the acquired contract says so.

Reuse common lifecycle and view services, while retaining separate Mecc/Delphi
item policies. Do not invent a generic scripting VM, platform ABI or missing
actor producer to hide an unsupported purchase or projectile family.

## Initial source status

At the start of this objective, the common mission path had a partial base-pistol
owner and functional health/fuel overlay with a drawn white cross. Acquired inventory readers,
source weapon declarations and local-target publication are reusable dependencies;
they do not yet establish ordinary shop access, purchase, another usable weapon,
a rendered source reticle or complete native HUD fidelity. No shop correspondence
is confirmed by this initial inventory. Record actual implementation and matching
rendered receipts here as the path is connected.

## Resource dependency checkpoint

`menu_art::Art::load` reads selected images from the supplied menu archive and
reuses the acquired GZP/TGA decoders. It preserves top-down color and straight
alpha, rejects ambiguous requests and exposes borrowed-source pixels to the
presentation layer. A read-only formats example inventories Mecc/Delphi/menu
resources without assigning behavior from filenames. An installed-data control
passes sixteen actual crosshair, weapon, slot and equipment textures. This is
decoding/resource evidence only: shop transactions, weapon consumers and a
rendered inventory/reticle remain required by the active acceptance.

## Inventory and stock component checkpoint

The weapon catalog now exposes explicit style, wield/pickup class, ammunition
link, maximum/give quantity and menu-family writes. An absent write stays
unknown; no native default table is bundled. Source and reordered/reset/signed
synthetic programs match the PC dispatcher in 2,033 explicit field comparisons.

`minishop` reads the real two-family stock payload, tests the first matching
cooldown against actual current shop selections, and applies the first matching
use-notice store. Offline native comparisons cover 336 availability cases and
32 use-notice contexts. These operations are not inventory grants or purchases.

`mecc_weapon_inventory` distinguishes the dedicated base slot and three
additional weapon slots. Its ammunition-backed capacity/refill admission keeps
the native output icon: a permitted refill changes the requested weapon into
its ammunition icon. The transaction must consume that output, since weapon and
ammunition declarations can have different give quantities. The separate grant
component stages actual slot/selection/reserve stores; an existing weapon is
selected rather than duplicated. It acknowledges no weapon FX/audio/zoom cleanup,
wield replacement, network operation or sound. The existing six-weight mass
projection remains a separate acquired service; do not reinterpret its array
as the complete four-slot weapon inventory.

Original-PC comparisons pass 2,940 finite offline uncarried-player admission /
grant cases across the seven ammunition-backed weapon profiles, including full
slots, explicit destinations, existing ownership and source-default quantities.
The separate ammunition-only component passes 448 comparisons, retaining the
machinegun's floating reserve and integer overflow/capping behavior elsewhere.

Weapon-only depletion now has a separate acquired component. Ordinary discrete
weapons decrement their reserve by one and clamp after the signed operation;
the machinegun subtracts a rate times its actual object-local delta, then tests
the wide result before narrowing its stored reserve. The shot owner must supply
the acquired invocation cadence and local time; emission count cannot stand in
for that producer. Original depletion and the real native local-time helper
match 1,344 supplied finite empty-slow-area cases. Throwable slot removal remains
outside this weapon-only component.

These are intermediate components, not rendered gameplay acceptance. No new
prototype PS2 attribution is confirmed. The next integration must bind actual
shop entry/exit and the complete transaction, then the same player inventory to
wield and shots. The public download remains unchanged.

## Visible HUD and declared-owner checkpoint

The mission HUD now reads all four weapon slots, selection and ammunition from
the canonical Session inventory. It loads supplied weapon/slot/infinity artwork,
resolves names from the same supplied English text table as the frontend, and
composes a neutral reticle from the supplied corner image. Local rendered
inspection confirms these elements in ordinary Mecc gameplay. Layout, scale and
reticle animation fidelity remain unverified; this is a portable composition,
not an acquired native pixel layout. The reticle remains neutral until the
actual target/range/occlusion producer is bound. Loading a red image does not
establish that producer.

The inspected Windows GNU development executable has SHA256
`a72564223673513d5a7a8ecc191ed188c07ea912177aae96bc75d93d29427f43`.
It is a private precommit development snapshot, not a released package or an
acceptance of shop access, purchases or additional weapons. Three ordinary menu
cancellations and fresh entries pass on that same executable, including removal
of all ten owned HUD images per entry and preservation of the shared font. Preserve
the existing public preview identity until the complete requested path is tested.

Declared class1092 mini-shops also acquire cold Session ownership through their
actual mission/world keys and source stock writes. An installed-data control
checks both stock lists, repeated-construction refusal and fresh-ticket ownership.
It retains the live-callback refusal: construction does not initialize or execute
the shop's first callback, GUI entry, purchase, effects or audio. This source
extension follows the inspected HUD executable and still requires rendered
integration in the final common build.

## First primary, entry and weapons-click integration checkpoint

The acquired offline first primary now selects the real animation channel,
retains the opaque source global word and initializes shop damage. Its final
channel store is a clock of one second, not an opacity value. Later positive
stock cooldowns use actual object-local time and may cross below zero. Private
PC comparisons cover 88 first/later contexts without service substitutions.
Canonical Session owners advance event-free source animation and reference
anchors separately from complete world-phase acknowledgements. Installed
controls cover fresh owners, ordered/repeated/skipped component frames and the
real High Village declaration.

Entry geometry uses the current physical frame and its first contact-history
sample against the actual reference anchor. Native comparisons cover 2,176
finite boundary contexts, including different narrowing of the two squared
distances. The app binds actual shop health/context, list order and controlled
player history; it does not substitute a rendered-frame sample or mesh center.

The weapons click uses actual stock, separate GUI choices, admission's effective
icon, supplied give amounts and canonical player storage. It preserves feedback
before capacity admission: a success cue can occur without an inventory grant.
Private comparisons of the complete bounded native click cover 1,680 contexts;
the opaque GUI text provider and captured, unplayed sound request are explicit
substitutions. This is not device or ordinary purchase acceptance. No Mecc
stock-use cooldown notification or currency debit is invented for this path.

The app now has a portable mission overlay wired to this owner, pointer hit
testing from Bevy layout, an isolated weapons section, actual feedback requests
and Escape cancellation. It pauses its controlled movement clock while the
overlay owns input and drains underlying frontend keys. Purchases update the
same Session inventory displayed by the HUD. Additional weapon execution remains
unbound: a guard prevents a purchased selection from silently firing the old
pistol. The explicit navigation fixture supplies movement/look/jet commands to
the real declared anchor; it writes no pose, stock, weapon, ammunition or damage.
These source changes do not finish the complete ordinary shop/weapon acceptance
and do not change the public download. The bounded positive control below is
separate from the remaining arsenal and lifecycle acceptance.

A subsequent window-rendered control on development executable SHA256
`0873731ca3ae903604f2538bbfd04709cfddfc979d70455dc72b232b5ce533a7`
passes one positive purchase. Supplied ordinary movement/look/jet commands reach
the actual High Village mini-shop anchor, the real entry predicate opens its
overlay and a pointer press on the laid-out Machine Gun row grants the weapon.
The inspected capture shows the source RPG/Machine Gun labels, selected second
weapon slot and 800 ammunition from the same Session inventory. Focus and
pointer levels are supplied; this is rendered application integration, not
Windows-event input or complete shop/weapon fidelity. The executable is a dirty
development snapshot with a private source/build receipt, not a released package.

Two failed diagnostic predecessors remain retained: the first route stalled
at a cliff; the corrected offscreen route opened the overlay but could not test
pointer interaction because no window exists. The positive purchase uses the
same executable as that second attempt, now with an actual window. Neither
failed run is counted as purchase acceptance. Repeated/refused purchases and
ordinary cancellation/re-entry still need rendered controls.

Entry heading/placement, entry refill, active weapon FX/audio/zoom cleanup,
wield replacement, additional firing profiles and real targeting feedback remain
open. The acquired cleanup helpers cancel weapon effects/audio and alternate
weapon state; they are not evidence that carried people must be dropped.
Keep the complete ordinary arsenal and release acceptance in BACKLOG.md active.

## Selected weapon geometry and machinegun spread checkpoint

`held_weapon::Weapon::load_arsenal` prepares supplied rigid weapon geometry,
normal data, source references and the existing common lit/reflection material
routes. The original pistol-only loader retains its contract. Seven additional
weapon profiles prepare from an installed folder; their initial body attachment
and muzzle controls pass alongside the base pistol. The Machine Gun's scaled
handle now uses the existing acquired affine cofactor inverse; rigid pistol
references retain their previous path. No fabricated unscaled handle replaces it.

The mission equipment owner reads the selected owned Session item, prepares its
actual geometry and shares the environment's generated reflection cube. Its own
meshes, textures, materials and buffers have an explicit release owner. It binds
to the current world-body pose without acknowledging native wield timing or a
complete secondary callback. The old pistol is hidden for a different selection;
its first-person overlay is not reused as a different weapon's presentation.
First-person additional-weapon resources, native wield timing and rendered
cancellation/re-entry still need their own integration and acceptance.

A window-rendered ordinary-command control passes on development executable
SHA256 `b4e9656fb8d574bc30a5ecaf49e1ac168245d63d227c279ca79d896ec68ee994`.
It reaches High Village's actual mini-shop, buys the Machine Gun by pointer UI,
prepares its three real model parts and supplied materials, and draws them from
the controlled character's current pose. The inspected capture shows the held
weapon and the selected HUD slot with 800 ammunition. This is a private dirty
development snapshot with a source/build receipt, not a released package. Earlier
failed controls are retained: an early capture did not wait for reflection
preparation; the next control exposed the old scaled-reference refusal. They are
not counted as successful weapon drawing. Focus/input levels are supplied, not
Windows-event input proof. Precise raster, pose and native timing fidelity remain
unverified. The firing guard still prevents a purchased weapon from shooting the
old pistol. This checkpoint does not complete the ordinary arsenal goal or alter
the public download.

The separate `mecc_shot_spread` component preserves the machinegun's two ordered
fifteen-bit random draws, quantized trigonometry, float product stores, wide
distance and float percentage constant. A private original-PC instruction-span
comparison passes 272 contexts, executing the actual sine-table initialization
prefix and trig/distance kernels. The CRT draw provider is explicitly supplied;
live RNG ownership/interleaving, later reference query, nozzle effects, complete
shot construction, ammunition and runtime firing are not established by that
numeric comparison. The prototype naming route remains unknown.


## Ordinary partial machinegun firing checkpoint

The same canonical inventory now admits the selected supplied Machine Gun into
shared class38 straight transport. Its declaration supplies cadence, damage,
speed and range; two ordered draws from the ticket's shared random owner feed
the acquired spread component. Empty ammunition suppresses emission. Successful
emissions consume the actual Session reserve using the acquired object-local
quantity rule, so purchases, firing and the HUD share one inventory. A physical
step can be consumed only once; a failed emission boundary is retained rather
than replaying its RNG or inventory stores. Unsupported selected weapons advance
older projectiles without emitting the previous weapon under the new selection.
Presentation must match the selected item before it can fire.

The legacy pistol constructor remains bounded. Its shared transport retains one
serial space across selection changes and snapshots each emitted contact's own
source, definition, range, damage and camera. Synthetic controls cover unavailable
ammunition, two-draw spread, residual cadence, rejected profiles and an older
pistol contact after selection changes. The class38 supplied impact recipes are
identical for these two declarations; the pistol's per-shot and flight-audio
requests are not sent for the machinegun. Its persistent nozzle/audio still need
their actual execution and cancellation owners.

Separately, `mecc_shot::MachinegunFactory` owns the acquired canonical selector16
request boundary, distinct from the ordinary partial transport and the legacy
pistol request API. It preserves the reference1 / spread / reference0 /
constructor-effect / reference1 launch ordering and has no pistol sound draw.
Original-PC allocation for declarations16/17 and an installed Rust comparison
agree on both complete 500-byte payloads after excluding only two native callback
pointers with typed Rust counterparts. A second installed control checks the
real constructor-effect pool, cooldown suppression, ordered supplied reference
boundaries and launch velocity. These are component controls; they do not prove
canonical world scheduling, native nozzle playback or ordinary canonical firing.
Prototype PS2 naming remains an unknown attribution, not a newly confirmed match.

Development Windows GNU executable SHA256
`ef37642e0327611951aad4cb13d2812f5e681936b6a81e312f981c2a90e2e74e`
passes a window-rendered High Village path: ordinary movement reaches the declared
shop, a pointer purchase grants the Machine Gun, Escape closes its overlay, the
selected supplied model is drawn, and maintained fire emits five actual partial
projectiles. Release produces no additional shot. The canonical HUD shows 795
from the purchased 800 reserve; four terrain contacts and one still-live shot
are observed at the endpoint. The inspected capture shows the held model,
neutral source reticle and selected ammunition slot. No barracks hit/destruction
is established by this control. Input/focus levels are supplied, not Windows
events. The dirty development source/build receipt is private; this is not a
released package or a new public download.

The failed predecessor is retained: it fired before shopping and reached five
machinegun emissions but ended on an old pistol-only assertion, without a capture.
Its strict verdict is false. The successful executable suppresses pre-purchase
shots and checks release explicitly. A legacy endpoint log in that executable
still says `initial_ammo_unchanged=true`; the actual HUD and dedicated shop-fire
record establish 795. The source log has subsequently been corrected; that text
correction is not retroactively attributed to the captured executable.

Next acceptance remains actual barracks damage, the remaining ordinary arsenal
including RPG, selection commands, persistent nozzle/audio and cleanup, negative
and lifecycle shop controls, actual eligible/in-range/visible red targeting and
the final same-executable main/preview/dashboard release. The full goal stays open.


The same captured executable also completes three ordinary new-campaign pistol
entries through natural introductions, four shots per distinct player ticket,
one world contact per entry and three menu returns with zero remaining mission
entities. The inspected final capture is the returned menu, not a firing image.
The first private wrapper used nonexistent cleanup log labels and therefore
reported false despite application exit zero. A separate retained, hash-bound
review checks the actual session-release/menu-cancellation records, distinct
tickets, exact shot counts and the unchanged executable; that reviewed regression
passes. The original wrapper result is preserved rather than rewritten.

For this source checkpoint, the GNU workspace passes 1,163 synthetic tests with
342 ignored; both installed request/constructor controls pass, as do strict
workspace/all-target Clippy, formatting and 45 Python checks. The staged-source
publication-pattern audit has zero findings. This is selected-source review, not
a clearance of all reachable history or of binary redistribution.


## RPG constructor dependency

The supplied shop's RPG uses a distinct class1114 declaration6 whose cold
registered template is state0 without a payload. It must not be presented as a
class38 pistol with different damage. The bounded basic-constructor owner now
admits this exact debug-profile template, preserving the existing class38 guards.
Original-PC allocation and an installed canonical Session control agree on the
500-byte state77 payload after normalizing only the two typed callback pointers.
All fifteen native list memberships also agree: the single constructed actor
belongs to lists0/1/6. Named constructor-effect submission is recorded with a zero
return in the native collection; activation, launch/nozzle, motion, contact,
radial damage, audio and ordinary RPG firing are outside this result. The first
Rust fixture incorrectly passed template fields without their acquired instance
copy; it is retained as a failed control, then corrected without weakening the
Session field validator.

A separate original-PC cold launch now also supplies one explicit parent-position,
reference-minus-one and target context. Its matrix, velocity and six world-bounds
values agree bit-for-bit with the acquired straight math and actual class1114
resources. `Bounds::load_cold_rpg` preserves inactive channel254 and its absent
current auxiliary bounds; it does not select the separately declared descriptor1
or relax the original class38 loader. Constructor/nozzle effect calls and their
immediate tick are captured with zero-return service boundaries, not played.
The original collector also labeled an unverified header window as channels;
that interpretation is explicitly discarded in its retained reviewed receipt.
This control proves the stated cold geometry context, not a live held-weapon
reference, active nozzle, canonical launch callback or general flight fidelity.

Read-only `projectile_profile_inspect` exposes supplied class/specification,
initial state, resource and effect metadata for explicitly requested icon IDs.
Keep its installation-derived output private. Prototype PS2 literal function
names and addresses were checked in the ELF; `projectile_new__Fii`,
`projectile_logic` and `projectile_shot` remain navigation routes with unknown PC
attribution. No signature, ABI or layout is imported by analogy.

The observed PC request has a dedicated RPG sound and a separate muzzle-effect
boundary. The flight path distinguishes direct contact damage from its radial
request and preserves a distinct contact-actor argument. The RPG linkage still
needs original-PC dynamic controls and actual world consumers; do not replace it
with multiplied pistol damage or a fabricated generic blast. Existing canonical
radial traversal retains its acquired source/other/list-order semantics.

Preparation for the shared arsenal also snapshots immutable definition/class and
damage in each actual partial straight shot. Rendering checks each live shot's
birth profile rather than the current selection. The unbound development-contact
fallback now retains birth damage too; a synthetic switch control catches the
previous possibility of taking a newer weapon's damage. At that constructor
checkpoint RPG flight and rendering were still unbound. Actual RPG purchase-to-barracks gameplay and the full
shop/arsenal release acceptance remain open. No new executable, preview or gallery
capture is claimed by this dependency checkpoint.


## First ordinary RPG integration - development, 6 December 2026

The ordinary partial straight transport now admits the supplied RPG profile
separately from class38. Its successful emissions consume the canonical selected
ammunition. Every live shot keeps its immutable birth definition, class, damage
and impact-effect selection across equipment changes. The renderer owns separate
class38/class1114 geometry and releases each class owner with the mission ticket;
it does not activate the cold RPG's separately declared animation descriptor.
The state23 direct-hit adapter also admits this exact RPG provenance, preserving
its separate partial-shot identity instead of inventing a canonical actor.

The shared source-effect backend now consumes the declared RPG muzzle and
above-zero impact graphs. Fixed attached muzzle roots follow the current held
weapon's acquired reference frame; immediate detached children keep their birth
and flight. The bridge preserves visual age and retires the root when the supplied
owner disappears. This is a partial world/frame integration, not native attached
context or scheduler acknowledgement. Fixed speed is distinct from sampled speed
and consumes no RNG. Original-PC instruction-span controls cover 84 active/skip/
suppression contexts. Complete positional preparation agrees in 24 impact
contexts, including both adaptive variants; another 24 smoke contexts agree on
context fields, cleanup and final RNG. The smoke float interval values were not
independently compared by that last collector. Prototype naming remains unknown.

Development Windows GNU executable SHA256
`27aee2820242d94524025f4994cbf443f9152c376e6d25988e8b86c81172cca9`
passes the visible-window High Village purchase/fire path: ordinary movement,
pointer purchase, Escape closure, actual held RPG geometry, one partial projectile,
source nozzle and terrain-impact effects, fixed fire sound and canonical 25-to-24
ammunition. The release period crosses the next cooldown without another shot.
The inspected endpoint capture shows the held model, selected slot, 24 reserve
and neutral source reticle; it is after impact, not an explosion-frame or barracks
proof. Input/focus/button levels are supplied, not Windows device events. Audio
is muted: resource requests and sink observations are not an audible comparison.
The two earlier rendered attempts failed at impact-effect preparation and are
retained as failures; the complete graph/descendant control subsequently passes
for both variants, with all bodies expiring on the supplied clock.

RPG radial damage, deflection, trail and below-zero splash remain unbound. Native
launch/wield/context scheduling, first-person equipment fidelity, further weapons,
selection commands, full shop negatives/lifecycle and eligible red targeting also
remain open. This dirty source/development build is not a packaged preview;
main/public download/dashboard delivery still requires the complete active path.


The same Q executable also passes three ordinary pistol held/release and
menu/re-entry cycles: four partial shots and one world contact per entry, three
fresh tickets and three menu returns with zero mission entities. The inspected
final capture is the returned menu. A later source-only accounting fix counts
attached muzzle roots lost between world updates once, while detached children
continue to expire normally. Its separate installed control passes; this fix is
not contained in the Q graphical snapshot above.


A subsequent visible-window combined route passes on GNU development executable
SHA256 `021f930eb37ea8ce6b12e03b9ae7c3a2c8f2cdb7a263adc7acd0a1e35df8bfef`.
It enters the actual High Village shop, buys the RPG through the laid-out pointer
row, closes with Escape, navigates to a declared class1226 barracks, contacts its
physical mesh and destroys it with ten actual direct projectiles. Canonical damage
advances by 40 to its source limit400, traversing the actual damage geometries
before retirement. The shared HUD ends with 15 ammunition and objectives1/5.
The inspected capture shows the held RPG, selected ammunition, smoke and airborne
building debris; it also shows player health60, with no supplied invulnerability.
Fire, impact and building-destruction sounds use actual source requests/sinks,
muted throughout. No position, inventory, health, projectile or damage is injected.
The movement/look/button/focus inputs are still supplied rather than Windows
hardware events. This proves neither RPG radial damage nor complete native combat.

The combined input fixture now permits a real muted window while retaining its
explicit Mecc-replay, mute and exclusion gates. Earlier combined offscreen
attempts are not acceptance: one selected the wrong class for this mission;
another reached the shop but had no Window for ordinary UI pointer hit testing.
They were stopped and retained. The corrected route selects the actual class1226
declarations and uses real UI hit testing, without calling a transaction directly.
The later root-accounting fix described above is not in this R snapshot either.

Current source passes 1,167 GNU workspace synthetic tests with 347 ignored,
formatting, strict all-target Clippy and 45 Python checks. Three installed effect
controls separately cover live-frame refresh, both impact graphs/draw/expiry,
and once-only lost-root accounting with normal child expiry. Selected staged-source
publication-pattern review has no findings; all-reference history and release
package validation remain separate required work. This is a local development
checkpoint, not a new preview download or completion of the active arsenal goal.


## Fast relocated probes - 9 December 2026

`tools/mission_probe.py` and the supplied-test relocation (docs/BUILD.md) replace
the ten-minute walk for every debugging cycle. On GNU development executable
SHA256 `c35764f9bc5f83f0bb3a96d9ed32c2afeab5ade1368876e76221575fe2f602a4`:

- `shop-destroy` passed twice with identical step counts: the RPG is bought through
  the real overlay, the Mecc is relocated 90 units from a marked barracks, walks
  to its physical mesh, returns to that stand and destroys it with ten direct hits.
- `shop-lock` passed: red lock observed at the stand, zero shots, 25 ammunition.
- `key-shop-fire` passed: one supplied F1 press, one relocation, purchase, one shot.
- `shop-fire` passed earlier on another development executable (43 seconds).

The relocations move the player only; inventory, health, stock and damage are not
supplied. The barracks retreat had twice stalled against a rock at low frame rate;
the contact-then-stand sequence replaced it. Observed and unexplained: while the
Mecc stood 63 units from that barracks, the crosshair stayed neutral on its roof.
Each relocated run validates only what it reaches; the whole ordinary route
(`walk-destroy`) remains to be rerun on the published executable. Windows keyboard
input remains deferred by the owner.


## Repeated purchase and cancel/re-entry controls - 11 December 2026

Two relocated window controls pass on GNU development executable
`ddd5b82c0dc329e6bd65e306c9a1d2a1407fc975e289f7e774f5f2badf917ef7`, each starting
60 units from the High Village shop:

- `shop-repeat`: the RPG row is bought through the real overlay, then clicked
  again through the same pointer path. The second click is refused by the
  purchase rules (`granted=false`), the notice reads "No inventory change", and
  the single later shot still leaves 24 of 25 rounds.
- `shop-cancel-reentry`: the first overlay is closed with Escape before any
  click, nothing is bought; the fixture walks in again, the overlay mounts a
  second time and the RPG is bought and fired.

Both use supplied movement, pointer and key commands. Stock, money and
inventory are not injected. On the same build, `shop-mg-repeat` buys the Machine
Gun, refuses a second click at full ammunition and ends five shots later at 795
rounds. The acquired shop kernel has stock, inventory capacity and ammunition
maximum rules but no money or price field: a "not enough money" refusal does not
exist to control, and no currency is invented. The crosshair query keeps the
nearer admissible actor along its ray and lets an excluded actor hide nothing
(CPU control); a window control with a live actor in the line of fire remains
open.


## Explosive and other items - development, 12 December 2026

The High Village shop declares, for a Mecc, the grenade (menu section 2), the
health syringe and the flare (section 5) and the bush camouflage (section 3)
beside its two weapons. The overlay now lists the grenade, syringe and flare
rows; the `weapon_catalog_icons` example lists a supplied catalog read-only.

The click of a section 2 or 5 icon follows the exact PC reference read
statically: feedback cue, then a reserve read through the ammunition getter,
refusal when that reserve already reaches the declared give amount, otherwise
the reserve is cleared and the award store puts the icon into the first free of
three item slots and fills its counter up to the declared maximum. These rules
are in [`mecc_other_inventory`](../crates/giants-game/src/mecc_other_inventory.rs)
and `item_click` in [`mecc_shop`](../crates/giants-game/src/mecc_shop.rs); CPU
controls cover first and repeated clicks, full slots, stock, press and refused
sections.

Observed, unexplained: the ammunition getter of that reference returns the
mine counter for the grenade, the grenade counter for the mine, and counters
one step off for icons 40 to 43, while its award, pickup admission and use
stores agree with each other and with the prototype. The click and the throw
follow the three agreeing stores and the prototype: a second grenade click at
the declared give amount is refused. The getter discrepancy is kept in the
tests and must be resolved before missile and mortar ammunition work. Other
consequences kept as read: the syringe reads the flare counter, so it is
refused while at least one flare is held; with three other items held, the
slot write lands on the mortar ammunition word.

`shop-grenade` passes on GNU development executable
`6f06b77a95cba8acfeb462af0c1b839799f08db1804158d0656caaa216d559d2`: the
grenade row is bought through the real overlay with a supplied pointer command,
the log then shows item slots `[8, -1, -1]` and five grenades. Nothing is
injected. Throwing or using a bought grenade, syringe or flare, their HUD
presentation and the special-item award of the bush are not acquired; the bush
row stays unlisted.

## Throw wind-up and use store - development only, 12 December 2026

Read on the exact PC reference beside the prototype PS2 use routines and
ported as CPU kernels in
[`mecc_other_inventory`](../crates/giants-game/src/mecc_other_inventory.rs),
not yet called by the game:

- a throw request for a held grenade or mine stores its icon, resets the
  wind-up timer when the timer is not above the request limit and sets the
  throw flag; a missing item changes nothing but the stored icon;
- every step advances the timer by its local seconds; when the flag is set and
  the timer reaches the wind-up duration, the flag clears and the step decides
  one throw of the stored icon at its launch speed, provided its count is
  above zero, else a refusal;
- the use store removes one unit, never below zero, and the item leaves its
  slots when the count reaches zero.

On a development build the declared grenade binding raises a request and
every physical step of the controlled Mecc runs the wind-up decision, with the
limit (0.5 s), duration (0.2 s) and two launch speeds (100) read from the
supplied global table when the mission's shops are prepared. The normal
primary of the reference saves the wind-up timer before its call and restores
it afterwards, so the timer advances only during a throw under way; a first
attempt advanced it on every step and its request was refused after half a
second of play.

`shop-grenade-throw` passes on GNU development executable
`ea2175aa467aa9425db15e21b79492c3eb7d1f136b7447808650d71cf0c4e6da`: after the
real purchase, one supplied press of the grenade binding is accepted with a
zero timer, and 23 physical steps later the wind-up decides one throw of the
grenade at speed 100. Nothing is injected. The launch of the projectile is
not acquired, so the decided throw changes no inventory and nothing leaves the
hand. Not acquired: the aim and launch of the projectile, its flight, bounce,
explosion and damage, and the presentation. A bought grenade therefore still
cannot be thrown in the game.

## Weapon selection - source integration, 6 December 2026

The ordinary Mecc controller now consumes the configured next/previous weapon
bindings (defaults Q and Tab) through the existing retained action edges. It uses
the canonical four-slot Session inventory, skips exactly empty slots, preserves
ammunition and feeds actual selection/stop-sound requests to the shared audio
owner. Both commands in one physical step retain the acquired forward-before-
backward order. Focus loss and a shop/menu capture cancel pending edges. The
presentation and firing owners still require the actual selected held model;
a selection does not grant an item or reset the shot clock.

Private original-PC comparisons agree for 144 directional slot/payload cases and
14 feedback dispatches. The Session wrapper refuses unacquired held-marker or
alternate-weapon cleanup before writing inventory and preserves the native
control-suppression gate. These are bounded component contracts, not acknowledgement
of the complete primary, native wield scheduling or Windows input delivery.
Prototype PS2 next/previous/cycle/select-sound names remain unknown attribution
search routes; no new PC identity has been confirmed.

A muted development window reached an actual RPG pointer purchase and relinquished
fixture commands to ordinary input. The Windows helper could not reliably activate
the game; no keyboard/mouse gameplay test was performed. That attempt later failed
at the diagnostic replay deadline, so it is retained as a failed run. Source now
relinquishes that deadline together with fixture input, without changing gameplay
readiness. The owner deferred keyboard testing; it remains open rather than being
replaced by the component comparisons. No new public preview is claimed.

Reticle acquisition separately distinguishes terrain proximity from an active
eligible target strictly within the current declared weapon range. A retained
original-PC control executes 432 normal-Mecc HUD callback contexts without service
substitutions. This establishes visibility-flag consumption only. Scene targeting,
resource-state mapping, occlusion and rendered red-reticle acceptance remain open;
the current ordinary HUD remains neutral.


The subsequent graphical logical-command control passes on GNU development
executable SHA256
`ae63603ef9483b50939e8877b15626401f29b9cbfef712dde7840121925f113a`.
It reaches the actual High Village shop, buys the RPG through the pointer row,
closes the overlay, emits one partial RPG shot, selects the base pistol and then
returns to the owned RPG. The actual held-model owner releases/prepares the
corresponding classes; the shared audio owner observes one selection sink for
each command, muted. No additional projectile is emitted during the held/release
period; the selected second slot ends at 24 ammunition. The inspected endpoint
capture shows the held RPG and that HUD state, after impact. Intermediate model
changes are evidenced by the owner log, not that single endpoint image.
Movement/look/pointer levels and directional commands are supplied; this does not
replace the deferred Windows keyboard test. No inventory, pose, health, reserve
or damage is injected. Menu/cancel/re-entry and the combined full arsenal/reticle
acceptance remain open. The same source passes 1,168 GNU workspace synthetic
tests with 347 ignored, strict all-target Clippy and 45 Python checks. The public
download remains unchanged.

## Owned reticle and game-team player context - 6 December 2026

The controlled Mecc now runs the acquired local prepass each physical step for
its selected shop weapon and the shared HUD shows exactly one of the supplied
crosshair states: neutral, the red lock on an eligible aimed target strictly
within the declared range, or the red in-range ring when the aimed terrain is
nearer than that range. The icon-to-texture binding follows the supplied names and
shapes; the loader binding itself is not acquired. A captured overlay runs no
prepass and resets both flags, so the reticle stays neutral. The hide-bit input
action and the yellow `st_xhair_on` trigger remain open.

A muted development window on GNU executable SHA256
`26cfd13f36785108f0b6275b97cd0f30d21c0c6e3e8e1926efa9ed6f3339e791` reaches the
High Village shop, buys the RPG through the pointer row, selects it and records
the red lock on the aimed barracks with zero shots and 25 ammunition; the inspected
same-build capture shows the lock brackets centered on the wall with the RPG slot
selected. No lock occurs on the whole approach before the barracks, where the
probe reports no target at ray distances beyond the 700 declaration range; the
state returns to neutral or the in-range ring when the aim leaves it. The same
route without the capture endpoint still destroys the barracks with ten direct
hits and objective 1/5. Movement, look and pointer levels are supplied; this does
not replace the deferred Windows keyboard test. No inventory, pose, health or
damage is injected.

The lock required the game-team player context: the cold player constructor
leaves context zero, equal to ordinary mission objects, so the acquired predicate
admitted nothing. See [OWNED_TARGETING.md](OWNED_TARGETING.md) for the dispatch,
the store and their private controls. `Session::prepare_mecc_target_candidates`
runs the acquired ordinary affine writer on admissible candidates that have no
current affine, as the original query reads current matrices. The list
registrations and spawn-point selection of the setup routine are not executed.
Occlusion by other actors, the complete arsenal, menu/cancel/re-entry and the
combined publication acceptance remain open. The public download is unchanged.
The same source passes 1,171 GNU workspace synthetic tests with 347 ignored,
strict all-target Clippy and 45 Python checks.
