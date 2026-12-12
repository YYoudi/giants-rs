# Original symbol navigation

## Shops and weapon inventory

The literal prototype PS2 `minishop_icon_is_available` and
`minishop_use_icon__FP6OBJECTii` are **unknown** navigation routes to the acquired
PC stock predicates/stores in [`minishop`](../crates/giants-game/src/minishop.rs).
The current-customer shop choices remain separate from player item admission.
The literal prototype PS2 `inv_check_pickup`, `inv_award_item`, `OtherInvIdGet`
and `OtherInvSet` are **unknown** navigation routes for the three-slot item
inventory, pickup admission and award stores of the explosive and other icons
in [`mecc_other_inventory`](../crates/giants-game/src/mecc_other_inventory.rs).
The literal prototype PS2 `minishop_process`,
`mecc_check_enter_minishop__FP6OBJECT` and `ShopMenuSlotCollision__Fi` are
**unknown** routes for the first-primary/entry components and bounded weapons
click in [`mecc_shop`](../crates/giants-game/src/mecc_shop.rs). The canonical
Session and ordinary app adapters preserve actual shop identities. Independent
PC comparisons establish component behavior, not a confirmed prototype function
identity, signature or memory layout. Entry-pose/refill and complete ordinary
weapon execution remain open; see the central method for exact scope.
The literal prototype PS2 `mecc_fire_logic__FP6OBJECT` is an **unknown** route to
the separately acquired numeric perturbation in
[`mecc_shot_spread`](../crates/giants-game/src/mecc_shot_spread.rs). Its original-PC
control supplies the two CRT draws and proves only that instruction span, not
the live RNG phase, complete firing callback or ordinary weapon execution.
`WeaponIdGetSlot__FP6OBJECT`, `WeaponIdCheck__FP6OBJECT` and
`item_get_ammo` / `item_use_ammo` are **unknown** routes for
[`mecc_weapon_inventory`](../crates/giants-game/src/mecc_weapon_inventory.rs)
and the bounded ammunition grant/depletion stores in
[`mecc_ammunition`](../crates/giants-game/src/mecc_ammunition.rs).
Literal IconDef* names also guide the explicit catalog metadata projection in
[`weapons`](../crates/giants-formats/src/weapons.rs). These are search routes,
not confirmed original function identities, prototype signatures or ABI imports.
Private PC comparisons cover bounded stock, capacity, slot and ammunition
components. Ordinary shop access/purchase, wield changes, firing and the rendered
inventory/reticle remain required by [the active method](SHOPS_AND_ARSENAL.md).

## Other acquired services
The normal-view pre-physical routes in
[`delphi_target_scan`](../crates/giants-game/src/delphi_target_scan.rs) and
[`delphi_target_owned`](../crates/giants-game/src/delphi_target_owned.rs), and
item eligibility/effect-free availability in
[`delphi_item_query`](../crates/giants-game/src/delphi_item_query.rs), retain
**unknown** prototype PS2 attribution. The required lookup selected no raw symbol
or demangled name. Private records retain earlier PC aliases and both binary
identities. These bounded services do not establish App targeting, item execution,
native world scheduling or ordinary dash availability.
Actual header/health/context readers are in
[`resident_states::delphi_readiness`](../crates/giants-game/src/resident_states/delphi_readiness.rs),
using the lazy service boundaries in
[`delphi_target_readiness`](../crates/giants-game/src/delphi_target_readiness.rs).
Their prototype attribution remains **unknown**, separately from the original-PC
decision checks. No recovered routine name is assigned by these adapters.
The actual common-list pending component is in
[`resident_states::delphi_pending`](../crates/giants-game/src/resident_states/delphi_pending.rs),
using the lazy eligibility boundary in
[`delphi_pending_target`](../crates/giants-game/src/delphi_pending_target.rs).
Its App consumers remain separate. The default scalar reader now uses the
independent retained field in
[`ripper_primary_turn`](../crates/giants-game/src/ripper_primary_turn.rs), with
missing/failed-owner refusals. The existing `ripper_move` prototype search route
retains **unknown** attribution; other target families need their own producers.
The default box
reader now uses the completed resident environment, retaining the shared
[`collision_bounds`](../crates/giants-game/src/collision_bounds.rs) output without
query-time refresh. The bounds writer and cached point-transform dependency
also retain **unknown** prototype PS2 attribution after fresh lookups;
the fresh lookup assigns no prototype routine identity or ABI. The held state0
constructor's retained health store is likewise PC evidence, not a recovered name.
The owned linked helper is in
[`resident_states::delphi_linked`](../crates/giants-game/src/resident_states/delphi_linked.rs),
reusing [`delphi_target_readiness`](../crates/giants-game/src/delphi_target_readiness.rs)
and the shared current target header/radius owner used by Kabuto feedback.
It constructs and retains actual proxy matrices without granting renderer or
linked physical admission. The helper, state1 predicate, constructor and shape
callee all retain **unknown** prototype PS2 attribution after fresh lookups.
The shared authority and notification guards are in
[`world_authority`](../crates/giants-game/src/world_authority.rs), with the former
Kabuto context retained as a public reexport. Fresh prototype PS2 lookups retain
**unknown** attribution for the guards and their dependencies. Offline authority
and notification have distinct results; this grants no network transport,
actor-identity conversion, damage execution or ordinary targeted App controller.
The composed `advance_delphi_targeted_swimming` entry in
[`resident_states::delphi`](../crates/giants-game/src/resident_states/delphi.rs)
shares the acquired water/post/reserve/item phases with one post owner. Their
fresh prototype PS2 lookups retain **unknown** attribution; composing the phases
assigns no additional native identity, scheduling equivalence or App admission.
The common App driver in
[`mission_runtime::delphi`](../crates/giants-app/src/mission_runtime/delphi.rs)
now binds actual selected identity and preceding normal-camera publication to
motion. The underlying normal camera kernels retain their existing reviewed
identities. The viewport predicate retains **unknown** attribution after fresh
prototype PS2 lookup; the new reader assigns no additional native identity and
supplies no override route, query result or ordinary dash admission.

Fresh prototype PS2 clock/time/frame searches leave **unknown** attribution for
the process origin/reset/update owner in
[`frame_clock`](../crates/giants-game/src/frame_clock.rs). The App now shares its
actual launch clock through menus and identified world receipts; frontend gate
pop consumes that same reset. These connections establish no prototype ABI,
original nested UI identity or complete native scheduling equivalence.

Fresh prototype PS2 input/character/buffer searches select no correspondence for
[`input_context`](../crates/giants-game/src/input_context.rs), whose acquired PC
reset/append/context service now has an actual App launch owner and portable
character-message producer. This **unknown** attribution and its typed ring
position imply no native device translation, string query or UI/clock admission.

The literal prototype PS2 `camera_set_camera` is an **unknown** navigation route
for the acquired override writers and shared owner-selection prefix in
[`camera_override`](../crates/giants-game/src/camera_override.rs). The common
Delphi App now keeps their owner/status fields canonical through temporary
prefix borrows. Raw status retention and required reference requests do not
prove matrix production, original startup or complete forced-camera dispatch.

Delphi pre-world display preparation is implemented in
[`delphi_display`](../crates/giants-game/src/delphi_display.rs), reusing the
camera-owner/activity predicate in
[`first_person`](../crates/giants-game/src/first_person.rs).
The required prototype PS2 lookup leaves this attribution **unknown**: no raw
symbol or demangled interpretation was selected. The private records retain the
PC aliases and both binary identities. This bounded producer does not establish
post-world rendering, startup or ordinary dash availability.
The common mission driver now binds that producer in
[`delphi_motion`](../crates/giants-app/src/mission_runtime/delphi_motion.rs)
using the preceding camera owner; the same unknown attribution and display
consumer limitations apply.

The literal prototype PS2 name `sound_setup_sequence` is an **unknown**
navigation route to the required sound constructor in
[`delphi_movement_activation`](../crates/giants-game/src/delphi_movement_activation.rs)
and the shared pending-sequence owner in
[`mecc_jet_owned`](../crates/giants-game/src/mecc_jet_owned.rs).
The explicit owned target/reserve consumer is in
[`resident_states::delphi_movement`](../crates/giants-game/src/resident_states/delphi_movement.rs).
Its typed identities and component-frame controls assign no additional routine
identity or ordinary mission admission.
CPU composition controls cover new pending sequences and duplicate retirement;
they do not establish ordinary dash availability, playback or prototype ABI.

The literal prototype PS2 `kabuto_attack_or_eat__FRC10CntrlInputif` is an
**unknown** navigation route to the acquired PC predicate in
[`kabuto_target_status`](../crates/giants-game/src/kabuto_target_status.rs).
It checks current target flags, acquired parent links, actual state/category
fields and owner masks through the shared eligibility predicate.
Its common Session adapter and unmatched flagged continuation are connected;
positive target/action selection and impacts remain required. This assigns no
prototype function identity, signature or ABI and enables no ordinary attack.
The same unknown route leads to the acquired CPU range dependencies in
[`kabuto_attack_range`](../crates/giants-game/src/kabuto_attack_range.rs) and
[`kabuto_attack_sample`](../crates/giants-game/src/kabuto_attack_sample.rs).
Complete PC kernel controls use supplied retained nodes and field inputs.
The source-owner binding in
[`resident_states/kabuto_attack_range`](../crates/giants-game/src/resident_states/kabuto_attack_range.rs)
now consumes the shared ANM cache/epoch and current actor fields through the
actual flagged prefix. Its side-mask prefix has a separate original-PC control.
The acquired local-resource decision now connects the canonical typed target and
first declared animation selection. Its parent comparison supplies resource,
selector and caller inputs; the ordinary-source pilot supplies movement/buttons
only. The retained animation-window sampler in
[`kabuto_attack_pending`](../crates/giants-game/src/kabuto_attack_pending.rs)
now consumes the real ANM clocks and target owners. Complete PC controls supply
retained cache-hit nodes and current fields. The same unknown route now leads to
[`kabuto_hit`](../crates/giants-game/src/kabuto_hit.rs), whose ordered helper has
separate original offline controls. The source consumer constructs real shared
impact families and connects the bounded unparented Ripper callback/wrapper,
including actual lethal consumers, independent world score and the unmarked
objective finalizer. Marked-objective context and other source owners remain
required; this CPU integration does not enable ordinary combat.
Material descriptor selection in the acquired PC profile is not playback.
Unsupported relationship/capture continuations remain required; no damage is
fabricated, and this work establishes no prototype ABI or new attribution.
This unknown route enables no ordinary attack or native-fidelity claim.

The same unknown route leads to the flag-based PC caller selection in
[`kabuto_attack_pending::strength`](../crates/giants-game/src/kabuto_attack_pending.rs).
The actual retained definition selects the base or alternate owned strength;
the pending sampler and Ripper receiver no longer assume one animation number.
Paired definitions still require their separate consumer. Original-PC caller
slices use real definition rows with supplied sampler/hit boundaries; they
establish neither a full parent nor an additional prototype identity. The
installed command-only late-approach pilot independently selects another normal
animation and reaches real contact/child geometry. Ordinary input, remaining
target continuations, capture and fidelity remain separate acceptance.

The same unknown navigation route reaches the ordinary wrapped pending caller in
[`resident_states/kabuto_held_reference`](../crates/giants-game/src/resident_states/kabuto_held_reference.rs)
and its existing `kabuto_idle_continuation::advance` policy. A real miss retains
the typed target and joins idle without damage. Joined original-PC controls use
real definitions with supplied sampler/hit boundaries; the command-only runtime
pilot independently reaches a miss and released continuation. Neither establishes
a complete native parent, prototype identity, ordinary input or GPU combat.

The literal prototype PS2 `kabuto_jump__FRC10CntrlInputif` is an **unknown**
navigation route to the acquired PC request and animation continuations in
[`kabuto_jump_request`](../crates/giants-game/src/resident_states/kabuto_jump_request.rs)
and [`kabuto_reaction_admission`](../crates/giants-game/src/kabuto_reaction_admission.rs).
The owned App driver connects stationary and moving destination producers,
retained animation-clock launch guards, physical motion and landing recovery.
Installed 360-frame standing and running controls pass; graphical menu/input
validation remains separate. These results assign no prototype routine identity,
signature, ABI or native initialization.
The acquired target calculations are in
[`kabuto_jump_destination`](../crates/giants-game/src/kabuto_jump_destination.rs),
using the common static terrain ray and preceding published camera for stationary
requests. Parent duration, launch calculation and animation guards are in
[`kabuto_jump_launch`](../crates/giants-game/src/kabuto_jump_launch.rs).
PC controls independently cover these bounded contracts; a recovered name alone
establishes neither implementation nor fidelity.

The prototype PS2 raw ELF spelling `kabuto_move__FRC10CntrlInputif` is an
**unknown** search route to the PC resource/caller components in
[`kabuto_resource_timers`](../crates/giants-game/src/kabuto_resource_timers.rs)
and [`kabuto_reference_target`](../crates/giants-game/src/kabuto_reference_target.rs),
with owned query feedback in
[`kabuto_query_feedback`](../crates/giants-game/src/kabuto_query_feedback.rs)
including the acquired current-target translation/scale transform and the
Session-owned selection-indication/final-effect scalar stores,
and the mode/geometry continuation in
[`kabuto_query_geometry`](../crates/giants-game/src/kabuto_query_geometry.rs),
then the bounded common reaction caller in
[`kabuto_reaction_admission`](../crates/giants-game/src/kabuto_reaction_admission.rs)
and the resource-driven action prefix in
[`kabuto_action_charge`](../crates/giants-game/src/kabuto_action_charge.rs),
followed by the bounded ordinary animation policy in
[`kabuto_action_policy`](../crates/giants-game/src/kabuto_action_policy.rs)
and the bounded no-target following caller in
[`kabuto_idle_continuation`](../crates/giants-game/src/kabuto_idle_continuation.rs)
and the owned component-frame receipt in
[`kabuto_frame`](../crates/giants-game/src/kabuto_frame.rs).
They retain acquired caller locals and the consumed query clock. This assigns
no prototype routine identity, ABI or complete controller implementation; its
signature interpretation remains unassigned.

The source foot-contact continuation is in
[`kabuto_step_contact`](../crates/giants-game/src/kabuto_step_contact.rs), with
ticket-owned diagnostic projection assets in
[`mission_player/kabuto_steps`](../crates/giants-app/src/mission_player/kabuto_steps.rs).
The owned contact-impact birth and bounded scalar callbacks are in
[`kabuto_step_impact`](../crates/giants-game/src/kabuto_step_impact.rs).
Their prototype PS2 correspondence remains **unknown**. PC controls and CPU
actors/assets do not establish the impact world lifecycle, native retained drawing
or ordinary gameplay; no additional routine identity or ABI is assigned here.

Kabuto navigation candidate: the literal prototype PS2 name `kabuto_init` is
searchable in [`kabuto_animation_cache`](../crates/giants-game/src/kabuto_animation_cache.rs).
Its relationship to the acquired PC cold cache prefix remains **unknown**. This
broad initialization name is a search route, not a confirmed cache-function name
or evidence of live animation/gameplay. The common App now supplies external cold
definitions to its owned factory; native reset scheduling remains unfinished.

This manually reviewed index lets an engine contributor search literal prototype
PS2 names and find the related Rust code. It is a small navigation aid, not an
export of the private symbol corpus or a complete PC-to-PS2 attribution table.
The central [reconstruction method](RECONSTRUCTION_METHOD.md) defines binary
identities, attribution evidence and the required name lookup.

## Delphi water navigation

The raw prototype PS2 symbol `reaper_walkrun_go__FP6OBJECT` is an **unknown**
navigation route to [`delphi_water::plan`](../crates/giants-game/src/delphi_water.rs)
and the acquired wet decision in `delphi_physical`, plus
[`delphi_swimming::select`](../crates/giants-game/src/delphi_swimming.rs).
The containing physical callback's bounded copy-history tail is implemented in
[`delphi_copy_history`](../crates/giants-game/src/delphi_copy_history.rs); its
isolated CPU controls do not establish active dash scheduling or copy rendering.
The common physical followup binds its owned actors through
[`resident_states::delphi_copies`](../crates/giants-game/src/resident_states/delphi_copies.rs).
Its acquired inactive consumer and supplied active binding controls assign no
additional routine identity or display-global producer.
The related active sword animation branch is in
[`delphi_target_selection`](../crates/giants-game/src/delphi_target_selection.rs).
Its isolated selector controls do not establish the containing physical/strike
body or an additional prototype identity; the same unknown search route applies.
The interpretation of the
encoded signature and its exact PC counterpart remain unassigned. Original PC
request/argument and bounded owned swimming/shore controls establish their PC
contracts; the name does not confirm splash/audio execution, the full primary
or playable fidelity.

The literal prototype PS2 base name `reaper_swim_turbo` is an **unknown**
search route to [`delphi_swim_turbo`](../crates/giants-game/src/delphi_swim_turbo.rs),
the wet branch of `delphi_post_physical`, and the boost selection in
`delphi_swimming`. The acquired PC common callback is larger than this wet
branch; no exact prototype counterpart or encoded signature is assigned.
The dry continuation after the owned held reset is in
[`delphi_locomotion::select_after_swim_reset`](../crates/giants-game/src/delphi_locomotion.rs).
It preserves request bookkeeping without assigning an additional routine identity.
Terrestrial reserve consumption remains separate from the wet timer cycle.

The separately confirmed `SetupCameraDataNormal` route also leads to
[`delphi_camera_floor`](../crates/giants-game/src/delphi_camera_floor.rs).
Its acquired PC floor decision and required health owner do not confirm a new
prototype helper identity or complete PC/prototype camera equivalence.

## Reviewed identities

These routine identities are already confirmed by the central method. Their
Rust implementations retain narrower, separately documented PC behavior.

| Prototype PS2 name | Rust entry | Scope |
| --- | --- | --- |
| `SetupCameraDataNormal` (base of the raw mangled symbol recorded centrally) | [`mecc_camera_update::State::advance`](../crates/giants-game/src/mecc_camera_update.rs) | Ordinary acquired camera profiles; also discoverable by Rustdoc alias. |
| `chase_value_time` (literal ELF symbol) | [`mecc_camera_update::approach` / `approach_with_time`](../crates/giants-game/src/mecc_camera_update.rs) | Acquired camera call profile of the temporal-approach service. |
| `ripper_death_logic__FP6OBJECT` (raw symbol; base name `ripper_death_logic`) | [`ripper_corpse::ripper_death_logic`](../crates/giants-game/src/ripper_corpse.rs) | Confirmed routine identity; bounded PC class73/230 corpse helper, without ordinary lethal integration or positive mana-creation acceptance. |

## Mission search route awaiting attribution

The mission work also follows the literal prototype symbol
`mission_check_obj_proximity__FP6OBJECT` (prototype address `0x0016d9e8`). Its
relationship to PC debug-1.1 `FUN_00497590` and
[`mission_objectives::proximity`](../crates/giants-game/src/mission_objectives.rs)
is **probable**, not confirmed. Independent evidence includes the mission-mark
filter, carried-resource comparison and one-shot counter/notice behavior. The
PC point/AABB fallback differs from the prototype's summed-radius test. The
central method pins both binary digests; old PC aliases remain valid. See
[MISSION_PROGRESSION.md](MISSION_PROGRESSION.md) for the bounded runtime scope.

The raw prototype PS2 symbol `mission_check_obj_death__FP6OBJECT`
(prototype address `0x0016d980`) is a **probable**, unconfirmed route to PC
debug-1.1 `FUN_00497480` and
[`mission_objectives::death`](../crates/giants-game/src/mission_objectives.rs).
The inherited PC evidence includes the health/retirement alternative, objective
mark, three suppression gates, time guard and one-shot counter/mark updates.
This integration reuses that acquired producer rather than confirming a new
identity. Formatting/translation/GUI continuation and platform/version differences
retain their own boundaries. Both binary digests remain pinned centrally;
the PC alias is preserved and no prototype ABI or layout is imported.

## Fresh startup and tree search routes awaiting attribution

The literal prototype names `read_world_list` and
`scenerio_start_mission__Fv` also lead to
[`mission_cinematics::select_fresh_world`](../crates/giants-game/src/mission_cinematics.rs)
and the ordinary startup guard. Their PC identities remain **unknown**. Original
PC controls establish fresh empty slot initialization and the empty-opening
startup branch, with explicit external service boundaries. They do not establish
native continuity; the separate .14.1 rendered return acceptance is recorded
in MISSION_PROGRESSION.md.

Tree integration begins with the literal prototype search routes `tree_process`,
`tree_init` and `collision_wood__FP6OBJECT`. Their PC attributions remain
**unknown**. See [BUILDINGS.md](BUILDINGS.md) for the separately validated .14.1
shared damage, physical/render, wood-effect and replacement integration. The
bounded source palm/stump implementation is in `mission_buildings::trees`;
naming and installed controls alone do not establish rendered acceptance. The unknown literal
`mission_init__FPc` route also reaches source command7 retention in
`declared_residents` / `resident_states`; no meaning or PS2 layout is inferred
for that opaque PC scalar.

## Vimp search routes awaiting attribution

The following seven names are literal function names present in the pinned
prototype ELF. Their existence is established; **their exact correspondence to
a PC function is still unknown**. The Rust locations identify the related work
for investigation, without asserting equivalent signatures, whole-function
coverage or behavior. Each source module repeats its search key so `rg` and
editor search work without opening this index first.

| Literal prototype PS2 symbol | Related Rust location | Attribution |
| --- | --- | --- |
| `vimp_logic` | [`vimp_living`](../crates/giants-game/src/vimp_living.rs), `Session::advance_vimp_living_after_history` | Unknown; partial common-primary composition. |
| `vimp_shot` | [`vimp_damage`](../crates/giants-game/src/vimp_damage.rs), `Session::damage_vimp_from_partial_pistol` | Unknown; source-bearing PC damage adapters. |
| `vimp_animselect` | [`vimp_animation`](../crates/giants-game/src/vimp_animation.rs) | Unknown; locomotion and hurt selection subsets. |
| `vimp_cleanup` | [`resident_states::vimp_retirement`](../crates/giants-game/src/resident_states/vimp_retirement.rs) | Unknown; bounded PC owner retirement. |
| `create_one_vimp_chunk` | [`vimp_chunks::Factory::birth`](../crates/giants-game/src/vimp_chunks.rs) | Unknown; owned meat birth. |
| `vimpchunk_move` | [`vimp_chunks`](../crates/giants-game/src/vimp_chunks.rs), `Session::advance_vimp_chunk` | Unknown; owned meat update. |
| `vimpsoul_move` | [`resident_states::vimp_soul`](../crates/giants-game/src/resident_states/vimp_soul.rs) | Unknown; state84 branch without mana-eligible players. |

Older Rust names and private PC address aliases remain valid search routes.
Finding a symbol here changes neither gameplay availability nor fidelity status.
The runtime's detailed prerequisites remain in [BACKLOG.md](../BACKLOG.md).

## Meat collection routes

| Literal prototype PS2 symbol | Related Rust location | Attribution |
| --- | --- | --- |
| `mecc_collect_food` | [`Session::collect_vimp_chunk`](../crates/giants-game/src/resident_states.rs), [`mecc_collection`](../crates/giants-game/src/mecc_collection.rs) | **Probable** PC routine identity; offline unparented subset implemented. |
| `mecc_check_food_chunk_collect` | [`mecc_periodic_scan::plan`](../crates/giants-game/src/mecc_periodic_scan.rs), [`Session::collect_nearby_vimp_chunks`](../crates/giants-game/src/resident_states/mecc_collection.rs) | **Probable** correspondence to an acquired PC primary block, not a separate established function. |
| `vimpchunk_destroy__FP6OBJECT` | [`Session::cleanup_collected_vimp_chunk`](../crates/giants-game/src/resident_states/vimp_retirement.rs) | **Unknown** relationship to generic PC retirement; no guessed state destructor. |

See [MEAT_COLLECTION.md](MEAT_COLLECTION.md) for independent evidence, version
differences, normal integration and the separately admitted objective boundary.

## Ripper search route awaiting attribution

The literal prototype PS2 symbol `ripper_move` is a navigation candidate for
[`ripper_primary_turn`](../crates/giants-game/src/ripper_primary_turn.rs),
[`ripper_attack`](../crates/giants-game/src/ripper_attack.rs) and their
owned `Session` callers, including
[`ripper_calls`](../crates/giants-game/src/resident_states/ripper_calls.rs).
Its exact relationship to PC debug-1.1
`FUN_004d61f0` remains **unknown**. The PC callback and its class-specific
continuations remain independently acquired; the symbol does not transfer a PS2
signature, layout or implementation claim. The related shared launch bridge is
[`primary_enemy_fire`](../crates/giants-game/src/primary_enemy_fire.rs); its PC
helper at 0x004dbaf0 remains unassigned after prototype ripper/missile searches.
A real actor launch does not establish ordinary projectile flight or damage.
The class230 cooldown and class73/class230 retreat adapters also lead to
[`cooldown`](../crates/giants-game/src/ripper_primary_turn/cooldown.rs) and
[`ripper_retreat`](../crates/giants-game/src/resident_states/ripper_retreat.rs):
independently checked PC timer/animation/marker contracts, not newly confirmed
prototype identities or complete combat delivery. Both binary identities are
pinned by the central method. Old address aliases remain valid.
The same unknown route reaches the shared actions0/3 entry in
[`state23_entry`](../crates/giants-game/src/state23_entry.rs). Source action3 is
retained through the owned primary/surface/fire/contact adapters; it is not
rewritten to action0. Original-PC prefix comparisons and the separate bounded
Story1 observation assign no new routine identity or full-map combat acceptance.
Actions1/2/100/101 retain their distinct continuations. See OWNED_NPCS.md.
The classic mode41/mode43 helper is distinct from its enclosing primary: source
marker-before-personality ordering, its own cue and buried-speed restoration
remain separate from the variant's mode71 contract. Their `ripper_move`
navigation relationship remains unknown; see [OWNED_NPCS.md](OWNED_NPCS.md).
The acquired grab-candidate and held-target selectors are separately searchable
in [`ripper_grab_query`](../crates/giants-game/src/ripper_grab_query.rs), through
`ripper_move` and `object_lock_logic`. Both relationships remain **unknown**.
The selectors alone do not establish those runtime consumers. The separate
ordinary [`ripper_held`](../crates/giants-game/src/resident_states/ripper_held.rs)
adapter owns the actual Mecc parent/ref4/ref0, late pose and release/throw
continuation; `mecc_animselect` also supplies an **unknown** navigation route to
its retained partial-controller descriptor. Neither the rendered integration
nor the acquired PC controls confirms a new prototype identity or full native
parented physics/camera fidelity. See [OWNED_NPCS.md](OWNED_NPCS.md).
The same route reaches the classic stored-angle close pursuit and horizontal
attack selection, without establishing its subsequent melee or world guards.

`ripper_chase_location__FP6OBJECTP3P3Df` is another literal prototype search key
in [`ripper_steering`](../crates/giants-game/src/ripper_steering.rs). Its exact PC
correspondence is **unknown**. The separately acquired PC angle helper alias
`FUN_004dbd10` and the class230 primary caller remain the behavior references.

## Ripper injury search route

The literal prototype PS2 symbol `ripper_shot` is a search candidate for
[`state23_damage`](../crates/giants-game/src/state23_damage.rs) and
[`state23_hurt`](../crates/giants-game/src/state23_hurt.rs). Its relationship to
PC debug-1.1 `FUN_004dafd0` remains **unknown**. Existing callback controls do not
establish an ordinary partial-pistol hit adapter, lethal consumers, platform
layout equivalence or a confirmed prototype attribution.
The same unknown route now also leads to the scoped direct callback in
[`resident_states::ripper_damage`](../crates/giants-game/src/resident_states/ripper_damage.rs).
Its canonical partial publication and failure/replacement protection do not
establish an ordinary pistol hit, positive lethal services or a playable death.

The raw prototype symbol `ripper_death_logic__FP6OBJECT` leads to the acquired
corpse helper in [`ripper_corpse`](../crates/giants-game/src/ripper_corpse.rs).
Its correspondence to PC debug-1.1 `FUN_004d92a0` is **confirmed** from the
class-dependent mana parameters, ordered clock/creation/removal branches and
independent callee roles. See the central method's reviewed rationale. The
separate raw symbol `dead__FP6OBJECT` occurs at two prototype addresses and is
not a unique attribution. The PC helper's global countdown, conditional mana
request and removal mark are distinct from lethal damage, successful creation,
ordinary primary integration and canonical resource cleanup. No prototype
signature or layout is imported; both binary identities and old aliases remain
in the private record. This dependency does not establish a playable death.

## Ripper animation search route

Ripper corpse retirement also uses the literal prototype PS2 names
`object_destroy` and `object_free_all_allocated_data` as **unknown** search
routes to `resident_states/ripper_retirement`. The acquired PC state23 table has
no state destructor. Its common core release remains distinct from death,
reference clearing, real external-owner release and declaration history; no
prototype memory layout or signature is imported.

The literal prototype PS2 symbol `objanim_walker` is an **unknown** navigation
candidate for the shared `animation_loop` clock stage. The acquired PC
debug-1.1 four-channel prefix keeps inherited clocks outside a new descriptor's
duration and wraps in the playback direction. Bounded original-PC clock controls
establish that behavior, not this symbol's identity or complete pose/events.

The literal prototype PS2 name `ripper_animselect` is a navigation candidate
for `Session::update_state23_animation` and the separate ordinary ANM consumer
in `ripper_calls`. Its correspondence to the PC debug-1.1 secondary callback
at 0x004db670 remains **unknown**. Animation selection, clocks, reference/event
evaluation and successful ordinary frame completion are distinct contracts.

The child marker primary/secondary at PC debug-1.1 0x004dc540/0x004dc630
remain **unassigned**. The literal prototype PS2 symbols `mound_move`,
`mound_animselect` and `mound_shot` are additional search candidates from the
PC state's debug label. Their presence in the ELF is established, but the label
and names alone do not confirm any PC correspondence. Their related PC kernels
are in `surface_marker`, with owned ordinary phases and bounded retirement in
[`surface_frame`](../crates/giants-game/src/resident_states/surface_frame.rs).
Literal `object_destroy` and `object_free_all_allocated_data` remain **unknown**
search candidates for the separately acquired common cleanup/reference/data
release path at PC debug-1.1 0x0049de20/0x004a08d0/0x004a05d0.
Old PC address aliases remain valid. These names establish neither equivalent
signatures, prototype layouts nor complete gameplay availability.

## Attached effect preparation route

The literal prototype PS2 name `fx_create` is a search key for
[`attached_effect_context`](../crates/giants-game/src/attached_effect_context.rs).
Its correspondence to PC debug-1.1 `FUN_0044c0a0` is **unknown**. The acquired PC
extended attached preparation preserves the recipient's flag400 as context
flag10000. This establishes neither effect-object activation nor rendered FX.
The enemy-projectile mode8 preparation entry uses the same acquired PC wrapper:
mode8 selects positional input, separately from retained context flags. The
bounded original control supplies camera/quality inputs; canonical invariant
selection does not invent them. `fx_create` attribution remains **unknown**.

## Radial damage search route

The literal prototype PS2 symbols `hurt_object` and `hurt_object_do_multi`
remain **unknown** correspondence candidates for [`radial_damage`](../crates/giants-game/src/radial_damage.rs)
and its [`Session` adapter](../crates/giants-game/src/resident_states/radial_damage.rs).
The latter reads actual ordered radial registrations and acquired live health,
writes the owned Vimp signal and requires attributed hit consumers. A completed
name lookup or traversal calculation establishes neither a damage callback nor
ordinary explosion/combat availability. Original PC aliases remain in the private
identity-bound record; no prototype signature or layout is imported.
## Smartie proximity route

The literal prototype PS2 symbol `smartie_check_follow__FP6OBJECTf` leads to
[`smartie_follow::smartie_check_follow`](../crates/giants-game/src/smartie_follow.rs).
Its PC relationship is **probable**, not confirmed. The port admits the ordinary
selector3/Mecc selection branch with explicit clock, actor and inventory inputs;
it does not perform pickup or establish runtime integration. Keep the mangled
spelling as a search key; no equivalent Rust signature or platform layout is
asserted. See [MISSION_PROGRESSION.md](MISSION_PROGRESSION.md).

The literal routes `smartie_move` and `smartie_board_player__FP6OBJECTT0i`
also lead to [`smartie_declared`](../crates/giants-game/src/smartie_declared.rs)
and `Session::pickup_declared_mecc`. These function relationships remain
**unknown**. The new ordinary composition retains authored actor identity,
selector and flags and shares the acquired Mecc attachment services with
command12. It does not establish complete Smartie AI or equivalent ABI/layout.

## Physical finalization route

The literal prototype symbol `object_apply_location` leads to
[`actor_finalization::finalize_with_progress`](../crates/giants-game/src/actor_finalization.rs).
Its relationship to the debug-PC finalizer is **probable**. The prototype's
physical progress threshold starts at zero, whereas debug PC reuses its caller
argument bits. The portable `PrototypePs2Zero` policy selects only that threshold;
the default PC entry stays strict and other arithmetic remains independently
scoped. This is not an imported signature/layout or whole-function PS2 parity
claim. See [MISSION_PROGRESSION.md](MISSION_PROGRESSION.md).

## Detached cinematic splash route

The literal prototype name `fx_setupVerticleFade__FP10FXSTACKTAGfffff`
leads to `vertical_fade`, `effect_actor::Template::random_vertical_positioned`
and `cinematic_timed`. This remains an **unknown** PC attribution. The bounded
PC single-segment initializer/callback has independent controls including the
exact-duration boundary; the installed detached source event has canonical
creation, fade, lifetime and scoped cleanup controls. These do not establish
native scheduling, pixels, full film completion or any imported PS2 layout.

## Effect ground-contact routes

The literal prototype search route `FLK_FxSpawn__FP9FLK_FlickiiiiPc`
leads to `cinematic_support` and `cinematic_timed`. The PC cinematic effect
caller uses a loaded scalar class-zero support and source actor/reference pose;
the prototype uses a different support class and factorization. This is an
unknown function attribution, not permission to import its class or layout.
The source3 constructor snapshots the genuine support while preserving the
attached creation context. A recovered spawn name does not certify film fidelity.

The literal prototype symbols `fx_logic` and
`fx_processOpCodes__FP6FxDataiP6OBJECT` lead to the related work in
[`effect_ground_emission`](../crates/giants-game/src/effect_ground_emission.rs)
and the source constructor in `effect_actor::Template::ground_positioned`.
Both relationships remain **unknown**. The acquired PC contact subset decides
whether to request a child and retire its parent; source names do not validate
the physical query, child factory, whole callback or film integration. The
source constructor retains its mutable budget in the canonical actor payload.

The same unknown `fx_processOpCodes__FP6FxDataiP6OBJECT` route also reaches
[`effect_scene`](../crates/giants-game/src/effect_scene.rs): its construction
ledger retains the guard effect's sampled spin/curved size and pending
source15/source47 requests. Parameter and RNG controls do not execute their
physical, retirement, replacement or rendering consumers. No new identity or
prototype signature/layout is asserted.

Literal `fx_setSpeed__FP10FXSTACKTAGf` is a further **unknown** navigation
route for `effect_scene::Op::FixedSpeed`. The bounded PC command stores the
supplied speed and enables its motion flag without sampling RNG. Its original
instruction-span control covers active, skip and suppression branches; it is
not a whole-context, direction, motion or rendering result. The prototype raw
name is ELF-verified; its signature interpretation and PC identity remain
separate from that PC behavioral acquisition.

The literal `object_render__FP6OBJECTiG7f32quat` is an **unknown** route for
[`static_geometry::Scene::constructed_rigid_draw`](../crates/giants-game/src/static_geometry/constructed.rs).
This new Rust composition reuses acquired source resources, LODs and material
profiles for already constructed rigid owners. It is not one attributed PC
function or proof of construction, collision registration or GPU execution.
The separately pinned renderer module's shader/material/cube name lookup has no
prototype match; its bounded material controls confirm no new PS2 identity.

The more specific literal `fx_setupGroundHitCreate__FP10FXSTACKTAGii` has a
**probable block-level relationship** to the acquired PC opcode5a writer in
`effect_ground_emission::Source::configure`. Independent body evidence includes
lookup/result gating, emission-budget/child stores and the matching control
flag. This is not a separate PC function identity or an equivalent signature;
lookup-argument representation and platform layout remain distinct. The shared
flag-writer route `fx_setupGroundHit__FP10FXSTACKTAGi` remains unknown.

`fx_orientToGround__FP10FXSTACKTAGf` is a literal prototype stub; the related PC
surface helper performs a real query, alignment and location update. Its
relationship remains **unknown**. Find the PC reconstruction in
`effect_actor::Template::surface_positioned` and `effect_surface`; do not replace
it with the prototype's no-op behavior.

The literal prototype PS2 symbols `fx_setupUVScrolling__FP10FXSTACKTAGff` and
`fx_setupVerticleFade__FP10FXSTACKTAGfffff` are **unknown** attribution search
routes to [`effect_scene::RenderCommand`](../crates/giants-game/src/effect_scene.rs).
The PC construction ledger retains the actual source-ordered scroll/fade
operands as pending services, including repeated setup. One bounded source3
frame also has a canonical constructor in `Timed::scrolling_vertical_object`;
[`effect_render_parameters`](../crates/giants-game/src/effect_render_parameters.rs)
owns its UV/fade callback parameters and
[`vertical_fade`](../crates/giants-game/src/vertical_fade.rs) supplies its single
segment. Literal `fx_move` is an **unknown** callback search route here too.
The current parameters come from the same Session body; vertex-buffer use,
the other source bodies, delayed phase and whole mixed-program execution remain
unbound. No prototype signature or memory layout is imported.

`fx_processOpCodes__FP6FxDataiP6OBJECT` also remains an **unknown** search route
to `Timed::mixed_root_object` in
[`timed_effect_object`](../crates/giants-game/src/timed_effect_object.rs) and the
checked source-offset constructors in `effect_actor`. The acquired PC root
prefixes preserve their own positional, hidden and physical distinctions;
constructing a root does not execute children, consume waits or acknowledge the
whole program. Existing PC aliases remain unchanged.
Literal `fx_process_one` and `fx_logic` are additional **unknown** search routes
to [`mixed::Execution`](../crates/giants-game/src/attached_effect_context/mixed.rs).
This canonical source constructor owns root/child births, retained waits and
context retirement. The related
[`population::Population`](../crates/giants-game/src/attached_effect_context/mixed/population.rs)
retains those actual contexts across caller frames, selects body-local clocks and
owns separate cleanup over its Session cohort. Scoped controls do not establish
complete native scheduling, render/audio completion, damage, prototype
signatures/layouts or a confirmed attribution.
The literal prototype name `object_render__FP6OBJECTiG7f32quat` is an **unknown**
search route to the acquired mixed-body draw view in
[`timed_effect/draw`](../crates/giants-game/src/resident_states/timed_effect/draw.rs).
The shared [`smoke_particle_draw::Geometry`](../crates/giants-game/src/smoke_particle_draw.rs)
consumes that same prepared body's UV/vertical-alpha inputs. Construction alone
does not admit drawing, and this wiring does not establish native queue/pixel
fidelity or a prototype signature/layout correspondence.
The same draw view now admits a persistent source3 paired child through the
acquired attachment writer; a source24 birth keeps its zero mask and owns no
draw. This adds no native identity. The health item's ground wrapper at PC
debug-1.1 0x00458970 (delegating 0x00458510) was matched by disassembly
structure to the routine behind `terrain_queries::StaticTerrainQuery`; that
identity is **inferred**, with no separate native control.
The related `unlit_material::prepare_with_vertical_alpha` path uses a separately
pinned debug renderer module, SHA256
`ae000c1aa2e90a321b89c38833dd1e0c933689425a92f9b089691f4d92399318`.
Its shader-name lookup in the prototype PS2 returned no match; the relationship
remains **unknown**. The acquired PC gradient descriptor differs from a plain
material fade. Native state controls supply explicit capabilities and a recording
device, and do not establish live renderer selection or GPU pixel fidelity.
The common mission adapter in
[`mission_npc_scene::unlit`](../crates/giants-app/src/mission_npc_scene/unlit.rs)
consumes completed vertex-reference alpha with those existing bounded material
programs. It owns no fade clock or native callback acknowledgement. The same
unknown search routes apply; this adapter confirms no additional identity.
`Pool::activate_vertical_positioned` in
[`attached_effect_context`](../crates/giants-game/src/attached_effect_context.rs)
connects the registered detached context to the canonical Session constructor
in a later world phase. Literal `fx_logic` / `fx_processOpCodes` remain unknown
search routes. The ordinary driver shares the existing SKN/ANM, fade and particle
draw owners; neither the constructor comparison nor the host phase policy
confirms native whole-world timing or an additional prototype identity.

The literal prototype PS2 name `object_lock_logic` is an **unknown** search
route to the acquired PC debug-1.1 helper at0x00473b30 and the canonical
[`immediate` placement adapter](../crates/giants-game/src/resident_states/timed_effect/immediate.rs).
Its reviewed normal relative-scale branch uses the shared attachment math and
actual current references, clears the temporary binding once and retains the
next launch callback. Translation-only, absolute-scale and inherited-transparency
branches are not admitted by this adapter. Direct PC/helper controls do not
confirm a cross-platform attribution or the ordinary world schedule. No prototype
signature/layout is imported and prior PC identifiers remain retained.

## Mecc hurt search route

The literal prototype PS2 name `mecc_shot` leads to
[`mecc_hit_source`](../crates/giants-game/src/mecc_hit_source.rs) and
[`mecc_damage`](../crates/giants-game/src/mecc_damage.rs). Its relationship to the
independently traced debug-PC hurt callback at 0x0050c2a0 remains **unknown**.
The separate Rust `mecc_shot` module owns weapon firing; its name does not assert
this prototype identity. Source-gate and arithmetic controls do not supply full
attributed health/impulse/voice/death execution or ordinary combat availability.
The suppression snapshot has both console and temporary completion-countdown
writers; neither generic film activity nor a value without its lifecycle supplies those owners.
Prior PC aliases, raw names and uncertainty remain retained.

The same unknown route also leads to
[`mecc_enemy_hit`](../crates/giants-game/src/mecc_enemy_hit.rs), the offline
nonlethal class90/232 source-bearing kind0/2 composition of health, current
direction and pain/shared voice consumers. Its supplied-world original-PC
controls do not establish Session/controller binding, lethal services, shield/
gyro/critical-voice coverage or ordinary combat availability.
The canonical cold-player publication adapter is
[`resident_states::mecc_enemy_hit`](../crates/giants-game/src/resident_states/mecc_enemy_hit.rs).
It retains the same **unknown** prototype relationship and requires real world,
controller and audio consumers. Original constructor/control evidence is kept
private; no associated-player layout is inferred from a null relationship.
The literal `mecc_logic` is an **unknown** search route to the independently
acquired countdown fragment in
[`controlled_mecc_hit_clock`](../crates/giants-game/src/controlled_mecc_hit_clock.rs)
and its ordinary partial-controller clock binding. The PC shared initializer and
both original clock calls stay distinct from full primary/world scheduling;
their controls do not confirm a prototype function identity or ABI/layout.

The literal `hurt_object` search route also reaches
[`resident_states::enemy_object_contact`](../crates/giants-game/src/resident_states/enemy_object_contact.rs),
the independently acquired positive class90/232 object-hit wrapper and distinct
retirement receipt. This relationship remains **unknown**. Original-PC controls
of the direct dispatch and nonlethal receiver do not confirm a prototype function
identity or install ordinary world/Mecc reaction providers. Previous identifiers,
raw symbols and demangling uncertainty remain in the private lookup records.

These unknown routes also lead to the ordinary
[`rippers::combat`](../crates/giants-app/src/mission_runtime/rippers/combat.rs)
consumer wiring and its mode68 melee adapter. They borrow the current partial
Mecc health/velocity and real shared audio device. Shared-world guards remain
unavailable; this names no confirmed PS2 identity and establishes no rendered hit.

## Projectile expiry routes

The literal prototype PS2 names `projectile_logic` and `projectile_cleanup`
are **unknown** search routes to
[`resident_states::enemy_expiry`](../crates/giants-game/src/resident_states/enemy_expiry.rs).
The acquired PC expiry fragment requests sound before FX and conditional radial
work, then marks for its distinct retirement. Supplied-tail controls do not
confirm a PS2 routine identity, a whole primary or ordinary combat availability.
Prior PC aliases and raw-symbol/demangling uncertainty remain private.

## Declared platform query route

The literal prototype PS2 names `collgrid_make_grid` and
`collgrid_forcemake_grid` are **unknown** search routes to the independently
acquired debug-PC selector at0x0040fff0 and raster at0x00410f40. Find the related
Rust work in [`footprint_policy`](../crates/giants-game/src/footprint_policy.rs),
[`footprint_builder::platform_bits`](../crates/giants-game/src/footprint_builder.rs)
and [`declared_platform_scene`](../crates/giants-game/src/declared_platform_scene.rs).
The typed projection supplies only platform membership over actual prepared
geometry, not full footprints, neighbor mutations or registered world owners.
Exact-PC controls and the static Wife-world body lifetime control do not confirm
prototype function identities, signatures/layouts or ordinary combat delivery.
Prior PC aliases remain retained; detailed records and native controls stay private.

## Publication boundary

The literal prototype PS2 route `mission_fail` leads to
[`mission_failure::State::request`](../crates/giants-game/src/mission_failure.rs),
whose correspondence to the acquired PC failure producer remains **unknown**.
Signed-count gates, shared failure/time writes and the required failure-menu
boundary are independently acquired PC behavior. Private controls stop before
that menu's effects; this establishes neither its UI/restart owner nor live
world initialization, guards or ordinary Ripper combat. Earlier PC aliases remain
in the private identity-bound record; no PS2 signature/layout is imported.

The same unknown `mission_fail` route and the `mission_init` search prefix also
lead to [`mission_guard_state::Process`](../crates/giants-game/src/mission_guard_state.rs)
and the ordinary `mission_runtime::combat_globals` binding. These own separate
process/configuration/source-entry field writes; they do not confirm another
prototype identity or import a layout. Native prefix and cold receiver controls,
actual source scope, persistent failure and explicit unbound-writer invalidation
remain separate from whole native-world/UI and rendered lethal acceptance. See
[OWNED_NPCS.md](OWNED_NPCS.md) for the precise current partial-process scope.
The same unknown `mission_init` route also leads to the parsed-counter projection
in [`mission_notice::Loaded`](../crates/giants-game/src/mission_notice/loaded.rs).
Kabuto's source binding retains that counter while its objective predicate
remains unavailable, then reads the actual persistent process guards and common
owned-actor hit route. Neither a missing configuration/counter nor an unsupported
program supplies successful damage, campaign completion or native readiness.

## Building damage search routes

The literal prototype PS2 names `house_process`, `house_shot` and
`house_handle_destruction` lead to
[`building_damage`](../crates/giants-game/src/building_damage.rs). All three
function relationships remain **unknown**. The acquired debug-PC decision
kernels preserve cumulative damage, health-animation thresholds and ordered
effect/sound/mission/retirement requests. Their source/collider/render/audio
consumers and initial registration remain separate contracts; these kernels
alone establish neither ordinary interaction nor full callback execution.
The literal names `deathfx_shot` and `deathfx_logic` also lead to the separate
[`building_death_fx`](../crates/giants-game/src/building_death_fx.rs) decisions.
Both PC relationships remain **unknown**. Their weapon gates, direct captured
effect entries and replacement requests must not be replaced by universal house
behavior. The ordinary adapters are in `mission_buildings`, with source health
geometry in `building_geometry`; naming does not validate those consumers.
See [BUILDINGS.md](BUILDINGS.md) for current integration evidence and acceptance.

The literal prototype PS2 names `barracks_logic`, `barracks_shot`,
`barracks_alert_rippers__FP6OBJECT`, `rpman_alert_team__FP6OBJECTf` and
`distancesq2d__FP3P3DT0` also lead to
[`building_barracks`](../crates/giants-game/src/building_barracks.rs). These
relationships remain **unknown**. The PC building-origin team branch and the
inlined state23 alert loop retain different horizontal-radius and target rules.
The Rust service boundary preserves ordered alerts, damage, effects/sounds,
conditional mission requests and retirement. It neither constructs the missing
mission actors nor establishes a complete world list or ordinary building hit.
The canonical initial owner is in
[`resident_states::barracks`](../crates/giants-game/src/resident_states/barracks.rs),
with typed list alerts in
[`resident_states::building_alert`](../crates/giants-game/src/resident_states/building_alert.rs).
Initial selector/stock/channel setup and the health-frame helper use actual source
globals; their numeric contracts do not acknowledge later spawning/AI, a world
tick, rendered damage or an audio backend start. These routes remain unknown
attributions, independently of their PC controls.
The literal prototype PS2 names `sound_play_obj` and `sound_play_3dpos` also
provide **unknown** navigation routes to the object/position request adapter in
[`mission_buildings::barracks`](../crates/giants-app/src/mission_buildings/barracks.rs).
Independent PC controls retain the absent-descriptor no-voice branch; neither
an accepted request nor a missing source establishes backend playback. The shared
[`effect_scene`](../crates/giants-game/src/effect_scene.rs) continuation preserves
the original absent immediate-child branch without inventing a child or a random
draw. These bounded contracts do not confirm cross-platform identities or ABI.

## Publication boundary

`MeccPhysicsExApplyLocation` is an **unknown** prototype PS2 navigation route to
the related player-location/object-walk work. The bounded independent initial
mesh cohort is exposed by
[`declared_mesh_scene::prepare_players`](../crates/giants-game/src/declared_mesh_scene.rs)
and consumed through `player_world_collision`. Original-PC object-walk controls
separate player mesh eligibility from generic actor footprints. They do not
confirm this prototype identity, full native-world admission or platform
behavior. Player, environment and projectile role ownership remains distinct.

The literal prototype names `object_copy_personality` and `texture_add_file`
provide **unknown** navigation routes for
[`actor_static_shadow`](../crates/giants-game/src/actor_static_shadow.rs) and the
registered resource retained by `actor_fields`. Initial source registration,
class-header and copy controls do not confirm these function identities or
prototype signatures/layouts. Static shared references, missing-name allocation
and generated/dynamic copies stay distinct; shadow drawing and a new ordinary
building delivery do not follow from the field preparation. Prior aliases remain
unchanged, and detailed native records stay private.

The literal prototype PS2 name `hurt_object` is an **unknown** search route to
the separately acquired PC shot-dispatch boundary and
[`mission_buildings/no_shot`](../crates/giants-app/src/mission_buildings/no_shot.rs).
The original state0 descriptor has no callback function to attribute. Its
unchanged-actor controls remain distinct from the original positive house and
scenery callbacks, the ordinary hit adapter and pending rendered acceptance.
This imports no prototype signature or layout and confirms no new identity.
The exact PC dispatcher alias and both binary identities remain private.

The literal prototype PS2 names `FLK_FlickProcess__FP9FLK_Flick`,
`FLK_FlickUpdateTime__FP9FLK_Flickf` and `FlickAnimate__FP9FLK_Flick` are search
routes to [`flick::Timeline`](../crates/giants-game/src/flick.rs),
`cinematic_camera` and `mission_effects`. These relationships remain **unknown**,
not confirmed function identities. The acquired PC command/clock/process call
chain distinguishes reached requests from future declarations at animation
retirement. Rust retains that distinction without importing prototype layouts,
ABI or a guessed signature. See MISSION_PROGRESSION.md for the common runtime
settlement contract; naming does not certify rendering, timing or mission completion.

The literal prototype PS2 name `mission_fail_flick__Fv` is an **unknown**
search route to [`mission_timer`](../crates/giants-game/src/mission_timer.rs).
The PC countdown and display-call gate retain separate clocks, selected-source
metadata and required failure/film/menu consumers. Original controlled slices
do not establish full display scheduling, live timer initialization, those
consumers' availability or ordinary Ripper injury. Prior aliases remain private;
no prototype signature or layout is imported.
The literal prototype PS2 names `object_allocate_type`, `object_copy_personality`,
`object_copy_activedata`, `object_copy_posdirinfo` and `object_bbox_to_world_bbox`
lead to the bounded ordinary replacement owner in
[`mission_buildings::replacement`](../crates/giants-app/src/mission_buildings/replacement.rs)
and its shared class/header/bounds projections. These relationships remain
**unknown** PC identities. Constructor fields, acquired inheritance, placement
history, bounds inputs, independent physical/render identities and later world
admission remain separate evidence. Logical old-object/source aliases do not
assign semantics to the original opaque word. Naming is not native fidelity or
ordinary build acceptance; see [BUILDINGS.md](BUILDINGS.md).

The same constructor/copy routes also lead to
[`declared_residents`](../crates/giants-game/src/declared_residents.rs) and
[`actor_fields`](../crates/giants-game/src/actor_fields.rs), including the bounded
cold class53/state7, class215/state51 and class686/1060/1226/state98 profiles.
These remain unknown attributions; cold identities, payloads and list registration
do not acknowledge NPC AI, a world tick or the ordinary building-hit consumers.
The declared Story4 mission2 class686 admission also uses the existing
`barracks_logic` search route to
[`resident_states::barracks`](../crates/giants-game/src/resident_states/barracks.rs).
Its acquired PC first-state and damage services do not confirm a prototype
identity, later spawning/AI or full native scheduling. See [BUILDINGS.md](BUILDINGS.md)
for the separately scoped rendered delivery.

The literal prototype PS2 name `object_lock_logic` also
provides an **unknown** search route to
[`Session::advance_delphi_held_pose`](../crates/giants-game/src/resident_states/delphi_held.rs).
This is related placement work; the name does not establish an exact PC
counterpart, prototype ABI/layout or a whole child/world scheduling contract.
Independent PC controls and scoped context ownership remain separate evidence.

The literal prototype PS2 `mission_start_at_marker__Fi` provides an **unknown**
search route to the ordered cold marker consumer in
[`player_shell`](../crates/giants-game/src/resident_states/player_shell.rs)
and the existing [`player_start`](../crates/giants-game/src/player_start.rs)
selection kernel. The name alone does not establish a PC identity. The actual
PC copy contract, cached storage, enclosing startup and first targeting turn
remain separate evidence; no prototype ABI or memory layout is imported.

The literal prototype PS2 `read_worlds_bin` provides an **unknown** search route
to [`world::parse_world`](../crates/giants-formats/src/world.rs) and its ordered
entry-pose declarations, consumed by
[`player_shell::Entry`](../crates/giants-game/src/player_shell.rs). This related
resource-reading route does not establish an exact PC identity or prototype
layout. Declared pose copying, inherited world state, actual camera providers
and successful ordinary entry remain separate evidence.

The pub's shared movement research starts with the literal prototype names
`playerobj_normal_logic`, `playerobj_turn`, `playerobj_walkrun` and
`playerobj_gravity`. These are **unknown** attribution search routes to
[`actor_common_motion`](../crates/giants-game/src/actor_common_motion.rs), not
recovered PC routine names. Original state7 controls support the shared arithmetic
with supplied state. The newer
[`ordinary_building_body`](../crates/giants-game/src/ordinary_building_body.rs)
and its Session facade own the fresh pub history, finalization and current rigid
collision phase. `object_init_usage`, `object_initframe_location` and
`object_bbox_to_world_bbox` remain unknown search routes there;
`object_apply_location` retains its separately documented probable relationship.
Original phase controls with an explicitly empty population do not establish
ordinary map collision/render consumption or a native complete world update.

The literal prototype PS2 names `mission_fail__Fv`, `mission_init_failure__Fv`
and `draw_mission_failure__Fv` provide **unknown** navigation routes to
[`mission_failure`](../crates/giants-game/src/mission_failure.rs), the ordinary
[`mission_runtime::failure`](../crates/giants-app/src/mission_runtime/failure.rs)
continuation and the related sourced menu in `frontend_scene`. Demangled
signatures and exact PC counterparts remain unassigned. Original PC count,
clock and menu-field controls establish narrower PC contracts; they confer no
prototype ABI/layout, complete native retry or rendered acceptance. Earlier
aliases remain valid; see [MISSION_PROGRESSION.md](MISSION_PROGRESSION.md).

The literal prototype PS2 routes `mecc_next_weapon`, `mecc_prev_weapon`,
`WeaponIdCycleToNext` and `mecc_play_weapon_select_snd` lead to
[`mecc_weapon_inventory`](../crates/giants-game/src/mecc_weapon_inventory.rs),
[`resident_states::mecc_weapon_selection`](../crates/giants-game/src/resident_states/mecc_weapon_selection.rs)
and [`mecc_audio`](../crates/giants-game/src/mecc_audio.rs). These are **unknown**
attributions. Original-PC directional-slot and feedback controls establish bounded
PC contracts, not PS2 signatures, full primary/wield behavior or input delivery.
`SelectMeccCrossAim` remains an unknown HUD research route; its name does not
establish a current scene target or red-reticle integration.

This index publishes only selected names, reviewed navigation relationships and
attribution status. Binary/ELF inputs, raw tables, listings, matching outputs,
disassembly and detailed research remain private. The central method pins the
prototype identity and the PC identities used by reviewed attributions. Symbols
do not grant redistribution rights to those inputs or to game assets.

## Delphi camera-point search routes awaiting attribution

Literal prototype PS2 `camera_get_info` (`0x001148f8`) and `XFGetCameraAxis`
(`0x001f62e0`) are **unknown** navigation candidates for PC debug-1.1 getters
`FUN_0040d1f0` and `FUN_0051dfc0`, respectively. The acquired camera-point block
belongs to `FUN_004c2520`; it is not a separately established function entry.
[`delphi_target_camera`](../crates/giants-game/src/delphi_target_camera.rs)
retains these aliases and search keys. The central reconstruction method pins
both binary identities. PC caller/getter observations and scoped controls establish
the implemented PC point calculation, not these prototype correspondences, a
prototype signature/layout, the complete primary or playable dash fidelity.

## Delphi persistent item-access search route

Literal prototype PS2 `reaper_can_cast_spell_specific__FP6OBJECTP13ObjSpecReaperi`
(`0x001a2d10`) is an **unknown** navigation candidate for PC debug-1.1 item
eligibility `FUN_004c1d80`, retained in
[`delphi_item_query`](../crates/giants-game/src/delphi_item_query.rs) and
[`spell_access::Process::eligible`](../crates/giants-game/src/spell_access.rs).
Its signature interpretation remains unassigned. The separate PC command
producer `FUN_004a6020` has no assigned prototype identity. Original command,
string/session guard and eligibility controls establish only the acquired PC
field/command profile; they confirm neither these names nor a console UI,
native startup, complete targeting or fidelity. The central reconstruction
method pins both binary identities; no prototype ABI/layout is imported.

## Dialog-backed camera search routes

| Literal prototype PS2 symbol | PC debug alias / related Rust | Attribution |
| --- | --- | --- |
| `dialog_level_is_base` (`0x00123938`) | `FUN_0042bb90`; `dialog_stack::State::is_base` | Unknown |
| `dialog_level_push` (`0x00123a58`) | `FUN_0042bbf0`; `dialog_stack::State::push` | Unknown |
| `dialog_level_pop` (`0x00123b38`) | `FUN_0042bc80`; `dialog_stack::State::pop` | Unknown |

[`dialog_stack`](../crates/giants-game/src/dialog_stack.rs) also retains the
separate PC reset contract (`FUN_0042bda0`), with no assigned prototype identity.
The acquired Delphi camera caller `FUN_004c43a0` reads this dialog predicate after
selected-player equality; its Rust consumer is
[`advance_delphi_camera_with_dialogs`](../crates/giants-game/src/resident_states/delphi_camera.rs).
These literal names and bounded PC operator controls do not confirm a prototype
signature/layout, caller identity, complete UI or ordinary dash fidelity. The
central reconstruction method pins both binary identities; detailed records stay
private and no prototype ABI is imported.

## Forced-view search routes

| Literal prototype PS2 symbol | PC debug alias / related Rust | Attribution |
| --- | --- | --- |
| `XFSetCamera4x4` (`0x001f6658`) | `FUN_0051e4b0`; `camera_view::from_authored` | Unknown |
| `XFSetCameraComponents__FP4M4X4` (`0x001f6530`) | `FUN_0051e510`; `camera_view::from_view` | Unknown |

These are vocabulary navigation routes only; the central method keeps the PC
viewport cache without an assigned prototype counterpart. The acquired forced
branch of the camera dispatcher `FUN_0040d320`, its lens `FUN_0040cf50` and its
projection publication `FUN_0051e2b0` have no assigned prototype identity either.
Their Rust consumer is `Normal::advance_forced` in
[`player_camera`](../crates/giants-game/src/player_camera.rs), publishing through
[`camera_view`](../crates/giants-game/src/camera_view.rs). A 256-program original
dispatcher control establishes the implemented PC routes and publication only: it
confirms neither these prototype correspondences, a signature/layout, device
rendering nor fidelity. The central reconstruction method pins both binary
identities; detailed records stay private and no prototype ABI is imported.
The literal prototype PS2 `TextGetPtr` and `chat_insert` are **unknown** navigation
routes for the PC health-pickup text getter and common message writer. Follow
[`ripper_health_drop::PickupNotice`](../crates/giants-game/src/ripper_health_drop.rs)
and [`mission_messages`](../crates/giants-game/src/mission_messages.rs). Historical
`Statistic` / `statistic` identifiers remain aliases only: this caller posts
localized route1 text, not a counter increment. Complete supplied-world CPU
controls do not establish ordinary item/glow/collection or native HUD fidelity.

Health guide/glow constructor stages and source56 ownership are in
[`ripper_health_fx`](../crates/giants-game/src/ripper_health_fx.rs), sharing
[`effect_reference_emission`](../crates/giants-game/src/effect_reference_emission.rs).
Prototype PS2 `fx_logic` / `fx_processOpCodes` remain **unknown** attribution
routes. A persistent paired context is distinct from the temporary immediate
wrapper; constructor/request-prefix comparisons do not provide Session callback,
reference/world, rendered pickup or retirement availability.
