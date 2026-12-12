# Build on Windows with MinGW

The installed first-primary/stock/reference control uses the same supplied
`GIANTS_SHOP_ROOT`:

```powershell
cargo test --locked -p giants-game installed_minishop_primary_keeps_real_stock_and_reference_identity --target x86_64-pc-windows-gnu -- --ignored --nocapture
```

It also verifies the ordered combined component clock without acknowledging an
unimplemented common-world phase. Developer examples `minishop_entry_control`,
`minishop_primary_control` and `mecc_shop_click_control` are numeric native-control
adapters. Keep their source inputs and comparison reports private. They do not
establish ordinary GUI purchases or usable additional weapons.

The read-only `weapon_profile_inspect` example accepts a supplied installation
followed by icon identifiers. It checks actual resources, common material
capabilities and initial-body attachment/muzzle preparation; output inventories
stay private. `mecc_shot_spread_control` is a numeric comparison adapter for
supplied point words and two ordered random draws. Neither runner grants an item,
establishes live RNG phase nor verifies ordinary weapon firing. See
SHOPS_AND_ARSENAL.md for the separately rendered development checkpoint.

For the installed mini-shop declaration/owner lifecycle control, set
`GIANTS_SHOP_ROOT` to a compatible supplied installation and run:

```powershell
cargo test --locked -p giants-game installed_minishop_stock_has_one_declared_owner_and_fresh_session --target x86_64-pc-windows-gnu -- --ignored
```

This verifies actual declared stock, repeat refusal and fresh Session ownership;
it deliberately retains the uninitialized live-callback boundary. It is not a
shop-entry, purchase or graphical readiness test. The developer example
`menu_art_inspect` accepts a supplied game folder followed by texture names and
emits a width/height/length header plus raw RGBA per image. Capture stdout as
bytes in private research storage. Never commit extracted images or inspection
streams. Ordinary HUD/rendered acceptance remains in SHOPS_AND_ARSENAL.md.
The owned linked helper uses the compatible Delphi root/executable setup below:

```powershell
cargo test --locked -p giants-game source_delphi_linked_ --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

It uses actual caller/header/radius/proxy owners and new/reused manual matrices,
with controlled target choice, reserve, flat terrain and selected identity. It
checks cost-before-facing, missing providers, retained late effects, no replay,
scope cleanup and the separate Kabuto final-effect/proxy roles. It does not
acknowledge linked physical/render admission, native world scheduling or dash.

For the owned common-list pending-selection control, use the compatible Delphi
root/executable setup below and run:

```powershell
cargo test --locked -p giants-game source_delphi_pending_ --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

It uses actual constructor/health/list owners with supplied viewport, caller
kind/window and scalar/cached bounds. It checks pending publication, lazy reads,
required-service failures/no replay and cleanup. It does not produce live cached
bounds, grant linked physical admission or validate App dash/GPU/Windows input.
The separate `source_delphi_pending_reads_owned_cached_bounds_` control uses
actual initialized resident environments and explicit geometry refresh. It checks
initial/moving/primary bounds and missing/stale refusals without query-time
refresh. Viewport, scalar, eligibility and caller window remain supplied; other
target families and App admission remain separate.
The separate `source_delphi_pending_reads_primary_scalar_` control runs an owned
class73 primary, then the actual near-case motion/terrain-finalization/geometry
producers before searching with both default readers. Its far case rejects before
unfinished bounds; missing/failed owners and unfinished accepted geometry remain
errors. Camera/perception/clock, absent contacts and caller window are controlled.
Secondary/ANM, App admission, native world scheduling and Windows input stay separate.

For the owned candidate reader control, use the compatible Delphi root/executable
setup below and run:

```powershell
cargo test --locked -p giants-game source_delphi_owned_readiness_ --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

It reads actual owned headers/health/caches with controlled context/combat writes
and explicitly supplied selected-player identity. It checks early rejection,
unknown-health refusal, retained caller failure and cleanup. It is not damage
production, NPC AI, App target admission or GPU/OS-input acceptance.

The pre-physical normal-camera target component uses the compatible
`GIANTS_DELPHI_ROOT` and `GIANTS_DELPHI_EXECUTABLE` setup below:

```powershell
cargo test --locked -p giants-game source_delphi_local_phase_viewport_ --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

It queries actual terrain/owned actor meshes and item eligibility/default/context
availability across cold and preceding-frame caches. Camera, override, wider
readiness and physical floor remain supplied. This is separate from App targeting,
native world scheduling, item execution, ordinary dash or GPU/OS-input acceptance.

The common Delphi pre-world binding is covered by the installed App controls:

```powershell
cargo test --locked -p giants-app mission_runtime::delphi::tests --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

Use the compatible Delphi root/executable setup below. These exercise actual
entry camera/scene/buffer owners and supplied movement/water commands, then
cancellation and fresh entry. They check the prepared gate's frame and actual
camera mode; normal entry need not activate the alternate display. They do not
exercise a GPU, Windows input or post-world display animation/rendering.

The Delphi pre-world display control uses the same compatible
`GIANTS_DELPHI_ROOT` and `GIANTS_DELPHI_EXECUTABLE` setup as the installed movement
controls below:

```powershell
cargo test --locked -p giants-game source_delphi_display_ --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

It constructs and initializes actual owned actors, reuses their alternate
specification and checks active/inactive preparation, retained supplied channels,
source invariance, the display gate and late refusal. Lifecycle/camera inputs
remain supplied. No post-world, render, ordinary dash or OS input proof is implied.

The explicit Delphi swimming probe also admits `ground-landing-visible` and
`ground-landing` capture endpoints using the same setup below. It earns a dry
shore approach and downhill jump through supplied controller commands. The
visible endpoint requires actual associated impact draws; the full endpoint
also requires canonical retirement and settled ground animation. No pose,
contact, effect or threshold is injected. These endpoints are development
controls awaiting rendered acceptance, not Windows input evidence.

For the explicit Delphi target-movement component controls, set the compatible
`GIANTS_DELPHI_ROOT` and `GIANTS_DELPHI_EXECUTABLE` as for the other installed
controls, then run:

```powershell
cargo test --locked -p giants-game source_delphi_owned_movement_connects --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
cargo test --locked -p giants-game source_delphi_owned_movement_late_stop --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

These construct owned actors, run real source target/physical/post/reserve/item/
secondary components and check typed links, shared sequence processing, ordered
copy display, late refusal and cleanup. Geometry/query, notification and audio
boundaries remain supplied. The separate `source_delphi_owned_movement_matches_native_owner_prefix`
control requires `GIANTS_DELPHI_ACTIVE_CONTROL` as an absolute path to the private
three-frame original-PC semantic observation file. Its observations are expected
outputs only. These controls do not establish native perception/global scheduling,
an ordinary dash, complete landing, OS input or rendered fidelity.

The Delphi swimming probe additionally accepts
`GIANTS_DELPHI_WATER_CAPTURE=swim-boost-shore`. It keeps the supplied boost request
held after the real water-entry route and requires 32 consecutive observed dry
frames, ordinary ground selection, inactive boost and the actual canonical held
visibility flag restored. The same camera/body/audio consumers run. This does
not set pose/contact/readiness results or certify the held attachment pose,
Windows input or native fidelity. Use the same explicit setup below; the separate
boost-cycle flag still requires its active `swim-boost` capture.

The Delphi swimming command probe also accepts
`GIANTS_DELPHI_WATER_CAPTURE=swim-boost` (48 actual boost frames and sustained
mode) or `swim-boost-release` (first released command and ordinary swim selection).
Use the same explicit Rstory1/mission0, opening-skip, water-probe and muted
transport setup below. `GIANTS_DELPHI_BOOST_CYCLES=2` additionally requires the
exclusive `swim-boost` capture and real muted transport. It cancels with the
actual boost and actor voices live, waits for the real mission/particle/audio
owners to disappear, then enters a new ticket and repeats. It does not force
cleanup or establish OS input/native fidelity. The splash has already expired
before these boost cancellations. OWNED_DELPHI.md pins the exact checked build.

For the explicit Delphi rendered swimming-jump control, launch the common build
with a compatible supplied installation and external metadata executable:

```powershell
$env:GIANTS_MISSION_REPLAY = 'showcase-delphi-body'
$env:GIANTS_SHOWCASE_WORLD = 'Rstory1'
$env:GIANTS_SHOWCASE_MISSION = '0'
$env:GIANTS_CINEMATIC_SKIP_PROBE = '1'
$env:GIANTS_DELPHI_WATER_PROBE = '1'
$env:GIANTS_DELPHI_WATER_CAPTURE = 'water-jump'
$env:GIANTS_AUDIO_MUTE = '1'
# Set GIANTS_DELPHI_EXECUTABLE to the compatible supplied metadata executable.
# Wait for the process and record its exit and output as for other GPU probes.
# Run giants-rs.exe --mecc-menu --data-root YOUR_GAME_FOLDER --offscreen
#     --silent-capture --muted-transport --capture YOUR_CAPTURE.png
```

This opt-in control supplies commands/time after actual entry/opening skip. It
requests one jump after 32 observed wet frames and requires actual dry frames,
12 wet re-entry frames and a positive-alpha splash draw before completion.
The same normal player/body/camera/world-effect/audio consumers run. It is not
Windows input, full primary scheduling or a native fidelity claim. Use a fresh
process/environment for ordinary launch; OWNED_DELPHI.md pins the checked build.
The ordinary wrapped-miss comparison uses the private
`GIANTS_KABUTO_WRAPPED_IDLE_CONTROL` joined-control file. Existing idle controls
use `GIANTS_KABUTO_IDLE_CONTROL` separately:

```powershell
cargo test --locked -p giants-game installed_wrapped_normal_contact_joins_original_idle_policy --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
cargo test --locked -p giants-app source_kabuto_menu_withdrawn_attack_wraps_without_inventing_a_hit --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

The App test requires the same installed root/executable variables below and
supplies approach/turn/retreat/button commands only. It requires a real wrapped
miss, retained target, no recipient hit or score and sixty released cycles on
both menu entries. This does not enable ordinary attacks or prove GPU combat.

The definition-driven Kabuto caller comparison uses the private
`GIANTS_KABUTO_CALLER_CONTROL` request file:

```powershell
cargo test --locked -p giants-game installed_pending_strength_matches_original_caller_requests --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
cargo test --locked -p giants-app source_kabuto_menu_late_attack_uses_actual_base_strength_definition --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

The original caller control supplies sampler/hit boundaries; it compares
definition flags and strength requests, not a complete native parent. The App
control requires `GIANTS_KABUTO_ROOT` / `GIANTS_KABUTO_EXECUTABLE` and supplies
only movement/look/button timing. Actual range selection chooses another normal
animation and earns contact, death children and CPU geometry before release and
re-entry. Neither control enables ordinary attack input or establishes GPU combat.

Parsed-counter ownership has a separate installed control:

```powershell
cargo test --locked -p giants-game installed_parsed_counter --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

It uses `GIANTS_KABUTO_ROOT` for the supplied installation and checks real Mecc
and Kabuto records, request identity and retained supplied post-parse writes.
It admits no unported predicate or completion. The menu controls also reject
missing launch configuration/counter owners and foreign tickets before using
the actual process guards at an earned contact. The installed close-contact
control now completes the first real Ripper death, independent world score and
released continuation twice; ordinary combat and rendered death remain unverified.

The private first-hit helper comparison uses `GIANTS_KABUTO_HIT_CONTROL`:

```powershell
cargo test --locked -p giants-game kabuto_hit --target x86_64-pc-windows-gnu -- --include-ignored --test-threads=1
```

It compares the ordered helper against complete original offline controls with
supplied downstream entries; portable checks retain partial-birth failure and
current-point reload order. The installed close-attack App control below now
constructs three real source impact families after its earned pending sample,
then executes the bounded real Ripper callback/wrapper. It checks target lifetime,
one-shot score, released continuation and whole-scope retirement across two
fresh entries. Applied CPU damage does not establish graphical combat, actual
playback or ordinary Windows attack input.

Private positive-attack arithmetic controls use
`GIANTS_KABUTO_ATTACK_SAMPLE_CONTROL` and `GIANTS_KABUTO_ATTACK_RANGE_CONTROL`:

```powershell
cargo test --locked -p giants-game kabuto_attack_ --target x86_64-pc-windows-gnu -- --include-ignored --test-threads=1
cargo test --locked -p giants-app source_kabuto_menu_positive_attack --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
cargo test --locked -p giants-game source_kabuto_retained_node_shares_reference_epoch_cache --target x86_64-pc-windows-gnu -- --ignored
```

The original-PC controls supply already-retained ANM nodes and current field
inputs, then execute the complete sample and selector with their actual math
callees. They check sample order and wide-versus-stored minimum arithmetic, not
cache preparation or live combat. The App control uses the installed Kabuto roots
and presses button4 after a genuine raw-only or accepted target. Its actual prefix
consumes the shared ANM epoch/cache, real fields and bounds, and gameplay-stream
side-mask draw. Raw-only and accepted targets outside melee reach now complete
normally with ten released frames and clean retirement/re-entry. The closer
held-input control commits its declared attack animation and actual typed target,
then runs retained animation-window samples and real contact impacts until the
missing common hit wrapper. Rejected
replay and whole-scope retirement must preserve that boundary. These are CPU/ECS
controls, not hits, GPU or Windows input. The installed reference control checks raw-node cache reuse across
changed ticks and epochs without publishing another current reference pose.

The private complete pending-sampler comparison uses `GIANTS_KABUTO_PENDING_CONTROL`
and `cargo test --locked -p giants-game installed_pending_sampler_matches_original --target x86_64-pc-windows-gnu -- --ignored`.
It supplies retained cache-hit nodes, affine/motion/bounds fields and animation
intervals; trigger/state/sample-order agreement does not establish a hit.
The portable `brief_configured_jump` App regression covers a released configured
press across zero-step updates, one-time consumption and focus/menu cancellation.

The separate original-PC mask-prefix control uses private
`GIANTS_KABUTO_FLAG8_MASK_CONTROL` text and
`cargo test --locked -p giants-game installed_flag8_mask_matches_original_prefix --target x86_64-pc-windows-gnu -- --ignored`.
It supplies existing TLS state and does not prove complete CRT initialization.

The separate parent range-decision comparison uses private
`GIANTS_KABUTO_RANGE_DECISION_CONTROL` and
`cargo test --locked -p giants-game installed_flag8_decision_matches_original_parent --target x86_64-pc-windows-gnu -- --ignored`.
It supplies local resource bounds, initialized selector outputs and caller words;
it does not execute target construction or the following action/hit consumers.

The actual menu-owned target-roster/navigation controls use
`GIANTS_KABUTO_ROOT` and `GIANTS_KABUTO_EXECUTABLE`:

```powershell
cargo test --locked -p giants-app source_kabuto_menu_target --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

These construct fresh NPC/Ripper/Smartie resources for each real entry. They
check source state/category eligibility, then navigate using commands only,
retaining current body/camera through actual raw and accepted query targets,
resource release and re-entry. They supply no target identity, pose or hit.
They do not establish graphical output, Windows events or combat availability.
The separate complete original-PC transform comparison uses the private
`GIANTS_KABUTO_TARGET_TRANSFORM_CONTROL` fixture:

```powershell
cargo test --locked -p giants-game installed_target_transform_matches_original --target x86_64-pc-windows-gnu -- --ignored
```

The private original-PC target-predicate comparison uses
`GIANTS_KABUTO_TARGET_STATUS_CONTROL` (identity-bound external control text):

```powershell
cargo test --locked -p giants-game installed_kabuto_target_status_matches_original --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-app source_kabuto_unmatched_attack --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

The App control uses the same installed Kabuto roots as the source driver. It
runs 360 actual source frames with held/released/repeated unmatched attack
requests; positive action selection, hits and ordinary attack input remain open.
Keep native inputs and reports private. These are CPU integration controls,
not graphical, Windows-device, native-initializer or combat acceptance.

The installed source jump controls use the same installation and external
metadata configuration as the source-driver controls:

```powershell
cargo test --locked -p giants-app source_kabuto_standing_jump_lands_and_recovers --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
cargo test --locked -p giants-app source_kabuto_running_jump_lands_and_recovers --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

Each completes 360 source frames through the actual request, animation clock,
physical launch, airborne selection and recovery on installed static terrain.
Both observe a natural landing impact family and return to normal movement.
These are supplied-input CPU controls, not graphical, Windows-device or native
initializer acceptance. No upward impulse or default ground plane is supplied.

For read-only mission-rule inventory from a compatible supplied installation,
run `mission_rules_inspect` in giants-formats with a game folder and one or more
world identifiers; run `mission_objectives_inspect` in giants-game with a game
folder, world identifier and menu index. These developer examples read plain
catalog members and never grant gameplay credit. Keep their installation-derived
output in private research storage, outside Git.

For the local High Village live-owner objective control, set
`GIANTS_BUILDING_ROOT` to a compatible installation, then run:

```powershell
cargo test --locked -p giants-game installed_high_village_objectives_keep_live_one_shots_across_session_reentry --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game mission_objectives --target x86_64-pc-windows-gnu
```

The installed control constructs real declared owners but supplies terminal
health/retirement inputs. It checks mark consumption, suppression and ticket
re-entry, not actual weapon hits, FX, HUD, rendering or ordinary gameplay.

For rendered multi-target building-objective acceptance, the existing exclusive
muted/offscreen `showcase-mecc` building-input probe also accepts
`GIANTS_MISSION_BUILDING_OBJECTIVES=1` with
`GIANTS_MISSION_BUILDING_CAPTURE=destroyed`. It selects only the admitted mission's
actual death-target keys, supplies ordinary movement/look/fire commands and
waits for the normal next ticket. It never writes health, poses, marks, counters
or completion. Mission credit is wired in normal gameplay without these flags;
this option only drives and observes the acceptance run. Keep OS input and full
native fidelity separate.

Campaign-changing pilots require a real frontend profile. For an isolated user
directory, first launch the ordinary menu without replay flags, then run the
pilot with that same `--user-data-root`. This uses the normal profile creation
and persistence services. A catalog-only replay into an empty directory can
reach the next scene but fail to save progression; retain that failed report,
and do not treat scene entry alone as persistence acceptance.

Player-start checks use `cargo test --locked -p giants-game player_start
--target x86_64-pc-windows-gnu`. With `GIANTS_BUILDING_ROOT` set, the ignored
`installed_mecc_entry_respects_no_marker_and_requested_marker_sources` control
uses actual Borjoyzee resources and a supplied continuation pose; it does not
prove gameplay or complete native continuity. The synthetic
`a_pub_shaped_collider_cannot_supply_an_absent_body_owner` rejects a collider
without its canonical pub. With `GIANTS_BUILDING_ROOT` set, the ignored
`installed_pub_platform_requires_current_geometry_and_same_canonical_owner`
checks actual current geometry and stale-session rejection. With
`GIANTS_NPC_ROOT` set, the ignored App control
`installed_high_village_effect_platforms_match_current_scene` constructs and
advances the actual ordinary pub before binding its current platform geometry.
That control supplies clock samples and has no GPU/OS acceptance.
The ignored App control
`installed_damaged_house_preserves_non_raster_platform_dependency` uses
`GIANTS_NPC_ROOT` to change actual class1002 health geometry and check the
solid/raster dependency split, including rejection of a newly raster-capable
cohort. It supplies hits and does not establish a rendered encounter.


The exclusive supplied objective pilots share normal look/fire/retreat commands
against actual nearby live Rippers. A carried player first leaves an actual
support through the existing return pilot. This changes acceptance inputs only;
ordinary gameplay gains no automatic aiming, damage, health or mission credit.

The explicit Kabuto input-resource diagnostic uses
`GIANTS_MISSION_KABUTO_INPUT=1`, `GIANTS_MISSION_REPLAY=showcase-mecc`,
`GIANTS_SHOWCASE_WORLD=Kstory1` and `GIANTS_SHOWCASE_MISSION=0` with silent
offscreen muted transport. `GIANTS_CINEMATIC_SKIP_PROBE=1` supplies actual skip
input. It supplies a focus context because offscreen mode has no OS window,
then uses the normal controller's saved-map key and mouse resources. Two entries,
release and intervening menu cleanup are checked before capture. This fixture
does not validate Windows events, natural opening completion or native Ready.
OWNED_KABUTO.md pins the exact rendered control and remaining acceptance.

Kabuto source controls now advance actual position history before model-rate
derivation. The 900-cycle flat walk produces 15 foot projections and no positive
impact family; older inflated cadence counts are superseded. The menu renderer's
positive-family check uses an explicit CPU birth fixture through its actual
mission factory, followed by real callbacks and asset retirement. An exact-build
900-cycle common-renderer diagnostic and its static baseline also pass with
inspected images and real muted sinks; these supplied inputs do not establish
Windows keyboard/mouse interaction. See OWNED_KABUTO.md for the receipt and scope.

The installed `source_kabuto_driver_` controls also consume every surviving
class671/672 impact through current world-frame receipts, actual ANM vertices,
source affine/camera-facing personality and fade. The menu-driver control runs
the common renderer's real mesh/image/material update and retirement path on
both tickets, including ten further released cycles after each existing sequence.
These are CPU/ECS asset checks, not graphical output or native draw-lifetime
parity. Foreign tickets/stale frames/invalid views refuse, and child specification
modifiers remain separate from actor personality. Ordinary startup still refuses
its real initializer/device and graphical requirements; no synthetic Ready.

The source driver controls also check immutable body-asset reuse across cycles,
bit-identical poses/normals/matrices and texture bytes against fresh loads, and
rejection of foreign tickets, resource contexts and replacement specifications.
Only immutable upload inputs are reused; no deformation, history, clock, epoch
or initializer result is substituted. Timing diagnostics are CPU controls,
not graphical frame-rate measurements.

The installed `source_kabuto_` App controls now include 1,200 continuous idle
cycles and two common-menu-owned sequences of 400 idle/400 turn-look-walk/400
released cycles, cleanup and fresh entry. They resolve the former cycle 237
random-idle refusal with actual shared random, owned sound requests, loaded
static terrain and the retained post-heading direction. The 900-cycle walking
control still exercises current body/camera and source impact lifecycle.
These are supplied-input CPU controls: ordinary admission, hardware input,
dynamic GPU output, retained footprint rendering and initializer/device consumers
remain unverified. No forced clip or synthetic readiness is used.

Optional private original-PC controls for that following caller and its direction:

```powershell
cargo test --locked -p giants-game source_kabuto_random_idle_matches_original_caller_and_service_order --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_kabuto_idle_forward_matches_original_post_orientation_prefix --target x86_64-pc-windows-gnu -- --ignored
```

`GIANTS_KABUTO_RANDOM_IDLE` supplies sixteen identity-bound original caller cases;
random answers, terrain heights, offline and sound endpoints are supplied. It
compares scratch words, sampled points and cross-service order. The separate
`GIANTS_KABUTO_IDLE_PREFIX` fixture has five original post-orientation vectors
with supplied yaw/header/PC math setup. Neither proves native RNG/audio stream
interleaving, process initialization, playback or ordinary gameplay. Keep these
inputs and reports private. The prior 1,024-case no-target caller control remains
separate under `GIANTS_KABUTO_IDLE_CONTROL`.

The optional positive-mode foot-contact comparison requires a private,
identity-bound `GIANTS_KABUTO_CONTACT_CONTROL` fixture:

```powershell
cargo test --locked -p giants-game installed_kabuto_step_contact_matches_original --target x86_64-pc-windows-gnu -- --ignored
```

It compares 256 original-PC calls with supplied ground planes and recording impact
endpoints. It excludes the zero-mode path, impact actor creation, native terrain
query and device rendering. Keep its inputs and reports private.

The impact kernels and resource-backed birth additionally have private controls:

```powershell
cargo test --locked -p giants-game installed_kabuto_impact_fit_and_primary_match_original --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_kabuto_impact_birth_uses_actual_resources_and_matches_original --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_kabuto_impact_world_matches_original_and_retires_owned_family --target x86_64-pc-windows-gnu -- --ignored
```

Configure `GIANTS_KABUTO_IMPACT_FIT` and `GIANTS_KABUTO_IMPACT_TICK` to their private
identity-bound fixtures (64 fit/96 callback cases). Callback clock, list and mark
endpoints are supplied. Birth also needs `GIANTS_KABUTO_ROOT` and
`GIANTS_KABUTO_IMPACT_BIRTH`: its bounded seven-actor receipt uses original
resource/class/specification/reference construction. Source allocation release
does not prove native expiry, rendering or ordinary mission cancellation.
The additional `GIANTS_KABUTO_IMPACT_WORLD` fixture covers fifty original-PC
callback/ANM/affine frames after that same birth, including shared epoch and
marking at expiry. Host traversal/history and the no-area global clock are
supplied. Source-only guards additionally exercise outside-reference protection,
children-first teardown and replay refusal; native deletion and raster remain
outside this control.

For the canonical Story1 objective-owner dependency, set `GIANTS_BUILDING_ROOT`
to the user-supplied installation and run `cargo test --locked -p giants-game
installed_story1_objectives --target x86_64-pc-windows-gnu -- --ignored`.
It checks real declarations, supplied terminal health/player inputs, one-shot
marks, stale poses and foreign sessions. It does not produce hits or establish
rendered gameplay. See [OWNED_NPCS.md](OWNED_NPCS.md) for executable-bound checks.

For earned Kabuto component-frame completion/re-entry, use the same compatible
installation and external executable metadata provider, then run:

```powershell
cargo test --locked -p giants-game source_kabuto_frame_ --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

These CPU controls join actual preceding phases, ANM and required tail services;
check both admission routes and late refusal; and enter the next motion/contact
phase while retaining prior state. They do not prove a full second frame,
ordinary input, live world providers, GPU output or initializer readiness.

For the owned ordinary animation policy, use the same compatible installation
and external metadata provider as the action-prefix controls, then run:

```powershell
cargo test --locked -p giants-game source_kabuto_action_policy --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

These CPU controls compose the real preceding phases, ordinary policy, admitted
locomotion or directed selection, common gate and shared ANM commit. A late sound
refusal retains effects and quarantines replay. Sound/transport/RNG entries are
supplied boundaries; no ordinary input, complete primary/history or GPU is proved.

For the owned resource-driven action prefix, set `GIANTS_KABUTO_ROOT` to the
compatible installation and `GIANTS_KABUTO_EXECUTABLE` to its compatible external
metadata executable when needed, then run:

```powershell
cargo test --locked -p giants-game source_kabuto_action_charge --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

These CPU controls compose the preceding resource/query/geometry/reaction stages,
use real cold definitions and retained charge, and check directed output and late
provider refusal. World status remains supplied. They do not exercise a full
primary, ordinary controls or a GPU; all four initializer gates remain pending.

For the owned common reaction caller, set `GIANTS_KABUTO_ROOT` to the compatible
supplied installation and run:

```powershell
cargo test --locked -p giants-game source_kabuto_reaction_admission --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

These three CPU controls compose the preceding query/mode/geometry stages,
consume retained caller data, check real flag/physics-cache stores and supplied
sound/transport/clock effects, and refuse an unacquired request without advancing
charge or selection. They do not exercise ordinary input, a GPU or a full primary.

The owned query-to-geometry continuation has three installed CPU controls. With
`GIANTS_KABUTO_ROOT` set to the compatible supplied installation, run:

```powershell
cargo test --locked -p giants-game source_kabuto_query_geometry --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

They reuse the actual preceding phase's animation contexts/RNG/stamp, supply
explicit command/clock/notification/camera inputs, check notification ordering,
header publication, early-tail selection and retained effects on late refusal.
Unused attachment/bounds services must not run on idle/camera paths. These are
independent CPU contexts, not ordinary controls, a render device or gameplay.

The final-effect query feedback has two installed CPU controls. Set
`GIANTS_KABUTO_ROOT` to the supplied installation, then run:

```powershell
cargo test --locked -p giants-game source_kabuto_query_feedback --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

They compose the actual preceding query with an explicitly supplied analytic
transform result, check the final effect's scalar/flags/pose/cache and preserve
the query prefix on required-provider refusal. They exercise no GPU or real input.

For the composed owned Kabuto query stage, set `GIANTS_KABUTO_ROOT` to a
compatible supplied installation and run:

```powershell
cargo test --locked -p giants-game source_kabuto_owned_query --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

These five CPU controls supply analytic ray/bounds and explicit world services.
They check target/clock publication, callback mutations, late refusal, owner
removal and replacement Session isolation. They do not exercise ordinary input,
live camera/scene producers or a completed continuous primary.

For the owned Kabuto resource/caller checkpoint, set `GIANTS_KABUTO_ROOT` to the
compatible supplied installation and run:

```powershell
cargo test --locked -p giants-game source_kabuto_resources_publish_before_services_and_preserve_primary --target x86_64-pc-windows-gnu -- --ignored
```

The portable `successful_query_carries_its_clock` control verifies the scalar
handoff without another time query or foreign-owner publication. These remain
component controls; they do not admit an ordinary controller or complete frames.

Kabuto cold animation data in the common mission payload uses the supplied
installation's `Giants.exe`; `GIANTS_KABUTO_EXECUTABLE` overrides that metadata
file. It is read only, never launched. Run the installed lifecycle controls with
`GIANTS_KABUTO_ROOT` set to a compatible installation:

```powershell
cargo test --locked -p giants-app source_kabuto_ --target x86_64-pc-windows-gnu -- --ignored
```

These controls exercise ordinary menu request/spawn ownership, cold definitions,
cache release/fresh entry, missing-file refusal and explicit diagnostic camera
reuse. They do not exercise real input, live animation, GPU fidelity or gameplay
admission. Four initializers remain pending.

The acquired Kabuto animation-to-body buffer consumer has a separate installed
CPU control, with the same `GIANTS_KABUTO_ROOT` input:

```powershell
cargo test --locked -p giants-game source_kabuto_body_uses_completed_animation_buffers --target x86_64-pc-windows-gnu -- --ignored
```

This uses independent supplied physical contexts and real preceding ANM phases,
checks changing body vertices and rejects stale/failed/wrong-family phases. It
does not run a continuous controller, a render device or ordinary input.

## Build and launch the ordinary menu

For a receipt-bound Kabuto source build, launch the same application with your
installation and a separate writable profile directory:

```powershell
./tools/play_kabuto.ps1 -BuildDirectory '<build-folder>' -DataRoot '<game-folder>' -UserDataRoot '<profile-folder>' -CheckOnly
./tools/play_kabuto.ps1 -BuildDirectory '<build-folder>' -DataRoot '<game-folder>' -UserDataRoot '<profile-folder>'
```

The build folder must contain `giants-rs.exe` and its `build-receipt.json`.
`-MetadataExecutable '<compatible-PC-executable>'` overrides the read-only
`Giants.exe` metadata input, which defaults to the supplied game folder.
Kabuto's body, camera and animation tables are acquired for one executable
layout only: an installation whose `Giants.exe` has another layout must supply
the debug-reference executable here, and the launcher refuses the other known
layouts with an explicit message instead of opening an unavailable preview.
The launcher verifies the executable digest, clears inherited diagnostic input
and replay flags during execution, uses muted audio and restores the shell's
environment on exit. `-CheckOnly` verifies inputs without opening a window.

Choose **Preview tools -> Browse all missions -> Kabuto first world -> Attack
of the Evil Smarties**, then skip the partial opening. The source controller
uses the saved Kabuto bindings: default physical **WASD** (**ZQSD** on AZERTY), **mouse** for turn/look,
**Left Alt** for jump and **Escape** for the menu. F7 is unnecessary.
This connected movement/camera/jump path has rendered supplied-input evidence;
Windows device interaction remains unverified. Complete native initialization,
campaign admission, combat, feeding and growth remain open. See
[OWNED_KABUTO.md](OWNED_KABUTO.md) for the exact tested source and binary;
this source launcher does not update an older downloaded preview.

Start with the common application and a user-supplied compatible game folder.
From the repository root, with Rust's GNU Windows toolchain and MinGW available:

```powershell
. ./tools/dev-env.ps1
cargo run --locked --release -p giants-app --target x86_64-pc-windows-gnu -- --mecc-menu
```

The graphical picker selects the installation when needed. Follow
[QUICK_START.md](QUICK_START.md) for normal missions and controls. For a recorded
distributable build, commit runtime changes and run `tools/build_preview.ps1`
with a fresh output directory; preserve its source/executable receipt.

## Validate the delivered interaction

For the optional splash refusal/lifecycle control, configure `GIANTS_DELPHI_ROOT`
and the acquired `GIANTS_DELPHI_EXECUTABLE`, then run `cargo test --locked
-p giants-game source_delphi_splash_failure --target x86_64-pc-windows-gnu --
--ignored`. It uses source resources with supplied falling pose, flat terrain,
clock and request sinks. Actual source context registration, effect/sound refusal,
retained RNG and quarantine/replay/cleanup are checked. It does not activate or
render the splash, bind an audio device or enable the ordinary fast-water path.

The explicit Delphi slide observer uses `GIANTS_DELPHI_WATER_PROBE=1`,
`GIANTS_DELPHI_WATER_CAPTURE=ground-slide` and the existing Delphi showcase replay,
with the supplied read-only data/executable configuration. The earned Rstory1
route uses `GIANTS_DELPHI_LANDING_TURN_STEPS=20` and
`GIANTS_DELPHI_LANDING_HOLD_STEPS=4`. It requires actual context/emitter/descendant
birth, source slide selection and full retirement. `ground-slide-visible` instead
requests a live-particle capture after supplied look commands; its capture-ready
marker and positive material alpha are not GPU pixel or Windows-input proof.
`GIANTS_DELPHI_SLIDE_CYCLES=2` instead requests two common menu cancellation/
fresh-entry cycles. `GIANTS_DELPHI_SLIDE_CANCEL_PHASE=emitter` waits for the exact
live emitter/sink owner; `particles` waits for both canonical descendants and
matching render objects after natural emitter release. Both require real muted
transport and the exclusive ground-slide command probe. Release checks cover
old mission entities, particle draw/assets and audio ownership. These controls
do not establish Windows input or native cancellation order.
Keep the required real-sink and fresh-entry acceptance separate. These are
explicit inspection controls, not changes to ordinary gameplay thresholds.

Run the synthetic commands below, then exercise the requested interaction in
the rendered common application, including its effects/audio, mission transition
or cancellation and fresh entry. Keep supplied-command evidence separate from
real Windows input and native fidelity. Follow [GOAL_GAMEPLAY_FIRST.md](GOAL_GAMEPLAY_FIRST.md)
and [RECONSTRUCTION_METHOD.md](RECONSTRUCTION_METHOD.md); optional CPU controls
support the ordinary path and do not replace its acceptance.

The supplied terrain pilot's escape boost releases once horizontal movement
resumes. A continued escape command across subsequent waypoints can overshoot a
cliff turn; retain such a failed run and fix the fixture instead of changing the
game's fuel, collision, mission quota or completion predicate to pass it.

For long rendered acceptance, keep each receipt-bound run in a fresh private
output directory with separate logs, terminal report and process identity.
Prefer a hidden independent background launcher for long serial suites. Before
restarting after a lost tool session, check the recorded PID and exact command
line to avoid duplicate games. A missing terminal report establishes neither
a native crash nor a passing run. Preserve completed cases and resume only the
unfinished scopes; do not discard failed or interrupted evidence.

## Optional installed reconstruction controls

With `GIANTS_DELPHI_CAMERA_FLOOR_CONTROL` pointing to the private original PC
branch observations, run `cargo test --locked -p giants-game
original_pc_camera_floor_decisions --target x86_64-pc-windows-gnu -- --ignored`.
The 512 supplied header/eye cases execute the real personality predicate and stop
before terrain or distance work. They compare the terrain decision and retained/
clamped eye, without claiming a complete camera, projection, walls or rendering.

With a private original-PC decision observation file selected through
`GIANTS_DELPHI_WATER_CONTROL`, run `cargo test --locked -p giants-game
original_pc_water_decisions --target x86_64-pc-windows-gnu -- --ignored`.
The 256 supplied actor/global-field cases compare splash decisions/positions and
wet force arguments. They stop before callbacks, with the force continuation
sampled separately after the sound boundary; no splash/audio execution, force
application, complete frame or playable swimming follows from this control.

With `GIANTS_DELPHI_ROOT` and `GIANTS_DELPHI_EXECUTABLE`, run `cargo test --locked
-p giants-app source_delphi_scene_entry --target x86_64-pc-windows-gnu -- --ignored`.
The actual menu request, environment candidate, source terrain and eligible rigid
meshes feed deferred generic entry, same-owner Delphi replacement and both Bevy
camera upload buffers. Missing scene inputs wait; invalid projection retains a
failed attempt without replay. Two entry/cleanup cycles pass. Each now continues
through 32 controlled physical steps on the same actor, real source terrain,
prepared collision materials and mission effect resources, preparing an evaluated
body after every step and checking horizontal displacement. The same control
feeds every evaluated pose to the shared draw-mesh updater, checks its vertex
positions and verifies a stable mesh count across the 32 steps. Commands, time and
the initial random state are supplied. Unresolved physical declarations stay
reported, and the complete target/post/held schedule remains outside this control.
This verifies resource and physical-component integration. GPU rendering,
complete startup and real input acceptance require separate checks.

The second ticket also follows actual source terrain toward the shoreline with
backward commands. This route exposed the earlier overbroad underwater camera
refusal; the normal camera now consumes the checked living/dead floor decision
with the actual owned damage fields. A failed ticket cannot advance again, and
cleanup/fresh entry remain checked. These checks do not establish swimming.
After the camera correction, this route reaches the physical immersion refusal
after completed frame 246. It requires no splash at that slow entry, retains
the last snapshot without advertising it as current, refuses repeated advances
and verifies a fresh successful ticket after quarantine.

The current source driver extends that slow shoreline route through ordinary
swimming and return to land: 235 wet frames, held reveal, exact owner-bound stop
submission, cleanup and fresh entry. The previous frame-246 refusal above is
historical. Required splash still refuses. For a rendered supplied-command check,
use `GIANTS_MISSION_REPLAY=showcase-delphi-body`,
`GIANTS_DELPHI_WATER_PROBE=1`, `GIANTS_DELPHI_WATER_CAPTURE=water` or `shore`,
`GIANTS_SHOWCASE_WORLD=Rstory1`, `GIANTS_SHOWCASE_MISSION=0`, the acquired
`GIANTS_DELPHI_EXECUTABLE`, `GIANTS_CINEMATIC_SKIP_PROBE=1` for the supplied
opening skip, and a muted fresh offscreen capture. The probe supplies
only fixed-time commands to the ordinary driver and waits for actual wet contact
or the following dry contact; no pose, contact, animation or readiness is injected.
Record the exact build, output and inspected image separately from real input.

The local Delphi source candidate additionally connects the stored REAPER
keyboard/mouse bindings to that mission-owned physical component and camera.
Local build `5a2e158` checks actual Windows menu entry, cinematic skip, brief
forward/right inputs, Alt jump/ground return, mouse camera response, F6 free/resume
and two clean entries/exits. Enter Preview tools -> Browse all missions ->
Delphi's Story 1 -> Yan, the Samurai Smartie; skip the opening with Escape.
Default physical WASD maps to ZQSD on AZERTY; Alt jumps and mouse movement looks.
Sustained held input and aimed collision remain unverified. Prepared animation effect
contexts are retained, without scene/audio transport. Water, turbo, combat and
the complete target/post/held schedule remain unavailable. This source candidate
does not change the published download or acknowledge complete mission readiness.

With `GIANTS_DELPHI_ROOT`, the ignored game test
`source_delphi_world_declaration_reaches_shell_before_required_camera_boundary`
feeds the decoded world entry pose into the real generic shell. It checks view/
pose/history order and retained camera failure, missing/non-finite source data,
replay and cleanup. The required world/device camera provider deliberately
remains unbound; this is neither complete startup nor ordinary movement.

With `GIANTS_DELPHI_ROOT`, the ignored game test
`source_delphi_live_start_copies_stored_cache_and_keeps_player_identity` checks
the live marker list, raw cached transform transfer, retained same-Id replacement
and projection/history ordering. It also retains no-match, missing-cache,
foreign-session, replay and cleanup boundaries. Camera transport remains supplied;
complete startup and ordinary input remain unverified.

With both `GIANTS_DELPHI_ROOT` and `GIANTS_DELPHI_EXECUTABLE`, the ignored game
test `source_delphi_marker_copy_feeds_first_target_then_completed_held_frame`
connects that real marker/shell/type sequence to first targeting, a physical frame,
held placement and the next target turn. The first ray records copied-start
provenance; later targeting consumes the completed frame. Camera transport,
clock/commands and flat world remain supplied. Unproven local context, evaluated
child caches and stale frames remain refused; no ordinary controls are admitted.

With `GIANTS_DELPHI_ROOT`, run `cargo test --locked -p giants-game
source_delphi_shell_retype --target x86_64-pc-windows-gnu -- --ignored` for the
fresh generic-shell replacement component. It checks the unchanged player Id,
common registration nodes, inherited context, projection ordering, failure,
replay and cleanup. `source_delphi_retained_player_attempt` additionally checks
a late missing-child resource on that same identity. Pose and projection sink
remain supplied; neither control runs complete startup or ordinary input.

With both `GIANTS_DELPHI_ROOT` and `GIANTS_DELPHI_EXECUTABLE`, the ignored
`source_delphi_camera_keeps_generic_owner_history_and_live_projection_caches`
game test connects the same owned generic actor, mode/owner/chase state and
required projection/view sinks through cold Delphi replacement. It checks live
depth-cache feedback and retained terrain/transport failures. Normal context,
initial pose cache, pose/clock/input and a flat/empty world remain supplied;
neither a complete source-world startup nor ordinary rendered input is verified.
Its additional source-pose profile now reads the world index-zero declaration
through the same shell entry, retained camera state and type activation. The
initial reset/chase boundary, clock, flat/empty world and device sinks remain
supplied; the original supplied-pose and failure profiles remain covered.

`source_delphi_physical_owns_motion_shares_events_and_quarantines_failure` now
also checks a generic-shell/context-one replacement beside the seven existing
physical profiles. It publishes held placement/rays after completed frames and
rejects mismatched, unknown and stale contexts without consuming the held cache.
Use `GIANTS_DELPHI_ROOT` and `GIANTS_DELPHI_EXECUTABLE` with the ignored game test.
Its pose/clock/commands, flat terrain and selected services remain supplied;
this does not verify ordinary gameplay or the complete primary/child schedule.

The NPC lethal composition control is
`source_lethal_partial_pistol_keeps_context_domain_and_failed_prefix`, run with
`GIANTS_NPC_ROOT` and `--ignored`. It covers actual partial-shot emission, health
birth, death-context preparation/removal and late failure retention for both
classes. Camera, prior injury and sound are fixture boundaries; no ordinary kill
or rendering is certified. `native_ripper_death_root_preparation_preserves_rng_and_context_kind`
also requires private `GIANTS_RIPPER_DEATH_NULL_CONTROLS`; it compares eight
original-PC named-mode8/null-interpreter outcomes. Active FX remain separate.

`installed_ripper_death_child_skip_matches_original_rng_states` additionally
requires `GIANTS_NPC_ROOT` and private `GIANTS_RIPPER_DEATH_CHILD_SKIP_CONTROLS`.
Run it with `cargo test -p giants-game installed_ripper_death_child_skip_matches_original_rng_states -- --ignored`.
It checks twenty-four real source-program preparations against original-PC final
RNG states, plus atomic refusal of an unknown late command. It does not compare
sampled float results, active constructors, emitters, callbacks or graphics.
Keep the control corpus outside Git.

The ignored controls `installed_death_pieces_match_original_header_payload_emission_and_rng`
and `installed_death_spray_constructor_matches_original_without_skipping_other_children`
require `GIANTS_NPC_ROOT` plus private `GIANTS_RIPPER_PIECE_CONTROLS` and
`GIANTS_RIPPER_SPRAY_CONTROLS`, respectively. With both corpora supplied, run
`cargo test -p giants-game --target x86_64-pc-windows-gnu installed_death_ -- --ignored`.
They compare twenty-eight piece and eight spray selected constructor snapshots
and RNG states, using supplied parent/entry-state boundaries. They certify no
live emission, relative-reference placement, full death graph, callbacks or GPU.
The local runtime now connects those consumers through canonical mixed populations;
rendered acceptance and native whole-world fidelity remain separate.

`installed_death_population_uses_actual_emission_geometry_and_retirement` uses
`GIANTS_NPC_ROOT` and real Wife terrain/resources over supplied clocks/RNG and the
explicit existing physical-progress policy. It checks both graphs, real fixed
trail requests, CPU geometry, expiry and cancellation. The untimed carrier has
no invented expiry. `original_fixed_emission_consumer_stops_retain_exact_clock_prefixes`
requires private `GIANTS_FIXED_EMISSION_PREFIX_CONTROLS`; its twelve native
request-kernel controls intercept the factory and establish no child construction.
`installed_death_trail_constructor_matches_original` requires `GIANTS_NPC_ROOT`
and private `GIANTS_RIPPER_TRAIL_CONTROLS`, comparing eight native selected
constructor/RNG outcomes. Keep all control inputs private.

`GIANTS_MISSION_RIPPER_CAPTURE_DEATH_FX=1` is an exclusive internal capture
endpoint for the normal Ripper input probe, without cycles or a grab endpoint.
It waits for an actual pistol death callback and six real player steps, before
corpse retirement. It writes no damage, pose, clock, RNG or FX availability.
Inspect the saved frame; this endpoint alone is not proof of rendered pieces.
Ordinary death effects do not require this selector or any activation variable.

The NPC branch additionally provides the ignored game control
`source_ripper_health_drop_birth_preserves_real_prefix_and_failed_scope` with
`GIANTS_NPC_ROOT` set to the compatible user installation. It constructs the
source medium/large health object during an actual callback, resolves its mode4
context and verifies late failure retention. Stop/blood remain supplied test
boundaries and death FX deliberately refuses; this is neither a kill test nor
ordinary gameplay acceptance. The ignored
`native_ripper_health_emission_registration_matches_scene_configuration` also
requires private `GIANTS_RIPPER_HEALTH_EMISSION_CONTROLS`; it compares six actual
PC registration argument sets and verifies zero interval-RNG consumption at
construction. It proves neither subsequent health emission nor gameplay.
The ignored `native_ripper_health_definition_and_mecc_eligibility_match_loaded_source`
uses private `GIANTS_RIPPER_HEALTH_ELIGIBILITY_CONTROLS` alongside `GIANTS_NPC_ROOT`
to compare the actual declaration and six original full-health/injured/dead
eligibility cases after source weapon loading. No contact or healing is supplied.
See OWNED_NPCS.md before continuing this dependency.

The optional health primary/collection controls additionally use
`GIANTS_RIPPER_HEALTH_PRIMARY_CONTROLS`, `GIANTS_RIPPER_HEALTH_AIR_CONTROLS` and
`GIANTS_RIPPER_HEALTH_COLLECTION_CONTROLS` for private original-PC comparisons.
Run the ignored game tests `native_health_primary_grounded_prefix`,
`native_health_air_prefix` and `native_health_collection` with `GIANTS_NPC_ROOT`.
They exercise actual source births, owned ANM/clock/affine, motion/timers,
normal-controller contact production and canonical health response. Plane,
selected-player native fields and cue/controller consumers have explicit supplied
boundaries. The extended eight-case controls run the real text getter/message
writer and compare the complete Session queue; the historical statistic label
was incorrect. These
controls neither enable the feature nor establish an ordinary kill/rendered drop.

Health guide/glow constructor and reference-bank controls use
`GIANTS_NPC_ROOT`, private `GIANTS_RIPPER_HEALTH_FX_CONTROLS` and private
`GIANTS_RIPPER_HEALTH_REFERENCE_CONTROLS`. Run only their scoped tests:

```powershell
cargo test --locked -p giants-game --lib --target x86_64-pc-windows-gnu ripper_health_fx::tests -- --include-ignored --test-threads=1
```

These compare eight original constructor snapshots and sixteen request-kernel
RNG/clock prefixes, with supplied parent/reference boundaries and an intercepted
factory. They neither activate NPCs nor establish active health FX, ordinary
collection, rendering or live-world cadence. Keep the private controls outside
Git and follow OWNED_NPCS.md before extending their runtime consumer.


```powershell
$env:GIANTS_BUILDING_ROOT='path/to/your/compatible/installation'
cargo test --locked -p giants-game installed_pub_cold_owner_keeps_live_pose_and_callback_boundaries --target x86_64-pc-windows-gnu -- --ignored
```

This checks the authored Story1 pub's cold source identity, specification,
channels, constructor list and duplicate refusal. The live world tick and
player/projectile pose admission must still refuse; this command does not test
gameplay collision or rendering.

The following control checks the newer pub body owner using actual source
resources/terrain and explicitly supplied empty neighbours/platforms:

```powershell
cargo test --locked -p giants-game installed_pub_body_retains_current_collision_and_failed_phase_ownership --target x86_64-pc-windows-gnu -- --ignored
```

It covers current collision triangles/bounds, distinct actor/collision identities,
phase ordinals, retained partial failure, rejected replay/cache publication,
cancellation and fresh ownership. It does not prove the ordinary map population,
graphics, real controls or a new downloadable feature.

The ordinary App consumer has a separate installed map control:

```powershell
cargo test --locked -p giants-app installed_normal_pub_consumes_shared_clock_and_persistent_collision_prefixes --target x86_64-pc-windows-gnu -- --ignored
```

It initializes the real Story1 declarations and map collision/platform candidates,
checks one advancement per shared clock sample and persistence through a supplied
NPC suffix rebuild. Published poses must resolve to actual ordinary renderer
instances by source-file offset; projectile attribution independently retains
the declaration ordinal. It does not replace GPU/contact/shot or Windows-input checks.

`installed_barracks_secondary_usage_preserves_other_fields_and_constructor_boundary`
uses `GIANTS_BUILDING_ROOT` to check class686's actual secondary usage record,
actor/collision projections, preservation of unrelated fields and the still
unadmitted canonical constructor. Run that exact filter with `-- --ignored`.
It is an intermediate dependency and does not enable a new building in normal
play. Keep the source-mask acquisition separate from player/shot/FX acceptance.

`installed_static_palm_preserves_unresolved_auxiliary_links_and_damages_its_own_stump`
uses `GIANTS_BUILDING_ROOT` for class101's actual binding dependencies, separately
retained unresolved auxiliary links, physical/projectile admission, source shot
reaction, effect expiry and independent stump. This is a CPU integration control;
rendered ordinary input and the matching release receipt remain separate gates.
The building input driver can select another authored menu mission through its
existing showcase selection. It still requires an exclusive muted offscreen
replay and the ordinary startup/resident prerequisites; it forces no character,
readiness or pose and does not enable the building feature in normal play.

With `GIANTS_BUILDING_ROOT`, the installed game controls
`installed_platform_ignored_word_keeps_fields_and_unbound_constructor_guard`
and `installed_story1_collision_projection_keeps_constructor_and_platform_boundaries`
check independent class-reader/collision projections, actual source usage masks,
the still-unbound named actor initializer and retained unresolved footprints.
They do not admit a complete bridge constructor, native world or rendered AI.

The optional app controls
`installed_palm_damage_keeps_source_stump_owner_and_independent_hits` and
`installed_following_mission_barracks_retain_opaque_command7_and_initialize`
use `GIANTS_BUILDING_ROOT` and `-- --ignored`. They exercise installed declarations
under supplied hits/time, canonical metadata, complete wood-effect expiry and
replacement collision ownership. These are intermediate CPU controls; normal
menu/input/render and campaign regressions remain required.

The muted rendered building fixture also accepts class102 in Story2's Starving
entry: set `GIANTS_MISSION_BUILDING_CLASS=102` with the existing building probe
and choose `destroyed` or `settled`. It supplies normal navigation, look, jet and
fire, then observes actual foliage retirement, source wood effects/audio and
the independent stump; `settled` additionally requires complete effect expiry
and fresh stump contacts. This is a test driver, not a feature switch. Keep its
exact-build receipt separate from CPU and real Windows-input evidence.

The ordinary-pistol Ripper diagnostic adds
`GIANTS_MISSION_RIPPER_CAPTURE_PISTOL=1` to the existing muted Story2 mission1
supplied-input fixture. It uses actual movement/look/jet/fire and requires an
authentic emitted shot's canonical nonlethal Ripper damage, an active completed
target and shared blood quads. This flag enables no ordinary actor or damage
service. The optional `native_partial_pistol_callback_controls` game test uses
private `GIANTS_RIPPER_PISTOL_CALLBACK_CONTROLS` with `-- --ignored`; its original
source/cohort/zero-blood/no-registry fixtures are CPU evidence only.

The optional `GIANTS_MISSION_RIPPER_CAPTURE_LETHAL_BOUNDARY=1` instead keeps
supplying ordinary fire until a genuine emitted shot reaches the unsupported
lethal service. It then stops firing and requires240 later completed primary
steps on that living actor, without quarantine. This tests rejection/continuation;
it enables no actors or death behavior and is not a lethal-combat acceptance.

The Ripper hit diagnostic's `GIANTS_MISSION_RIPPER_CAPTURE_HIT=1` endpoint has
priority over its shared chase navigation. It requires positive canonical damage,
an actual matching controller health decrease visible after rounding, and 240
following ordinary fixed steps for HUD publication and attack continuation. A pursuit capture, a Session-only
mutation or a refused controller response is not injury acceptance. Ordinary
admission and attacks require none of these diagnostic variables.

The exclusive `GIANTS_MISSION_RIPPER_CAPTURE_MELEE_HIT=1` diagnostic uses the
existing muted ordinary Ripper pilot with `GIANTS_MISSION_RIPPER_TARGET_CLASS=73`.
It releases jet commands near the real target and captures only after a positive
class73 body response has actually been validated and copied into the controlled
Mecc. A projectile hit is insufficient. Death/pistol/grab/cycle endpoints cannot
be combined with it. This supplies player commands only; it enables no NPCs or
attacks, and the saved frame is not a death/menu/reentry or Windows-input witness.

The classic mode42 helper comparison is `cargo test --locked -p giants-game
native_classic_melee_controls --target x86_64-pc-windows-gnu -- --ignored`, with
private `GIANTS_RIPPER_CLASSIC_MELEE_CONTROLS` set. Contact cases stop before
injury. `cargo test --locked -p giants-game canonical_ --target
x86_64-pc-windows-gnu` covers the shared receiver with explicit supplied guards.
The actual marker-constructor regression uses `GIANTS_NPC_ROOT` and the ignored
`source_kind3_accepts_reciprocal_surface_marker_without_using_it_as_hit_owner`.
None establishes ordinary world-guard availability or a rendered lethal encounter.
The separate ignored `native_classic_kind3_controls` uses private
`GIANTS_CLASSIC_KIND3_CONTROLS`; it compares the actual cold original receiver
with supplied classic source/guards and separately replayed caller RNG draws.

The local classic orbit continuation uses `cargo test --locked -p giants-game
classic_orbit --target x86_64-pc-windows-gnu`. Private native controls require
`GIANTS_RIPPER_CLASSIC_ORBIT_CONTROLS`; the installed constructor control
requires `GIANTS_NPC_ROOT`. Use `-- --include-ignored` only with the corresponding
inputs set. Neither test establishes ordinary graphical availability.

The local mode41 continuation has `cargo test --locked -p giants-game
classic_close --target x86_64-pc-windows-gnu`. The optional
`native_classic_close_controls` test uses private identity-bound
`GIANTS_RIPPER_CLASSIC_CLOSE_CONTROLS`; `source_classic_close_keeps_owner_and_uses_actual_target_before_motion`
uses `GIANTS_NPC_ROOT` and `-- --ignored`. These are supplied-phase controls.
The existing Ripper input diagnostic accepts
`GIANTS_MISSION_RIPPER_CAPTURE_CLASSIC_CLOSE=1` with target class73 to require
that actor's actual launch and at least20 units of continuous mode41 movement.
It reuses the sampled player approach and writes no NPC state or attack range.

For the local classic Ripper retreat, run `cargo test --locked -p giants-game
classic_retreat --target x86_64-pc-windows-gnu`. The optional
`source_classic_retreat_marks_real_child_and_restores_buried_parameter` test
uses `GIANTS_NPC_ROOT` and `-- --ignored`; `native_classic_retreat_controls`
uses private identity-bound `GIANTS_RIPPER_RETREAT_CONTROLS` with supplied phase
inputs. None of these CPU checks establishes ordinary combat or rendering.
The existing muted Story2 mission1 Ripper input diagnostic additionally accepts
`GIANTS_MISSION_RIPPER_TARGET_CLASS=73` (or230) to select an actually declared
actor and `GIANTS_MISSION_RIPPER_CAPTURE_RETREAT=1` to wait for the same actor's
observed43-to31 transition. This supplies player commands only and enables no
ordinary actor. A diagnostic deadline remains a failure, not capture acceptance.
Its jet pilot uses actual local terrain clearance, rather than the distant
target's altitude, so a low target does not prevent climbing the departure ridge.
The retreat diagnostic reuses the terrain-route and obstacle-escape input pilot
for the distant approach. This changes supplied player commands, never NPC AI,
colliders or actor positions; route failure remains an explicit test failure.

The optional `cargo test --locked -p giants-game source_kind3_accepts --target
x86_64-pc-windows-gnu -- --ignored` control uses `GIANTS_NPC_ROOT`. It constructs
the installed surface marker on a supplied mode68 attacker, verifies that the
kind3 response retains the Ripper as source, and refuses a broken reciprocal
link before services. World/receiver gates and the actor frame are supplied;
this does not establish ordinary damage, a rendered encounter or Windows input.

For source no-shot surface checks, the existing muted offscreen
building input fixture accepts `GIANTS_MISSION_BUILDING_CAPTURE=unchanged`.
It selects an already admitted source state0 mesh, supplies ordinary contact,
retreat, look and pistol inputs, then requires three actual distinct projectile
hits and unchanged player/projectile geometry. No health, collider, effect or
readiness is written to reach that endpoint. This does not enable an action or
make an unsupported callback indestructible; require real rendered acceptance
on its own receipt and follow [BUILDINGS.md](BUILDINGS.md).

For the initial static-shadow dependency, run `cargo test --locked -p
giants-game actor_static_shadow --target x86_64-pc-windows-gnu`. Its optional
`installed_entrance_retains_registered_shadow_and_shared_copy_identity` control
uses `GIANTS_BUILDING_ROOT` and `-- --ignored`. The app's
`installed_entrance_damage_updates_player_shape_without_inventing_environment_owner`
control uses the same variable. These check initial fields/copies and supplied
damage/geometry ownership, not GPU shadow drawing, Windows input or generic
Raster3 admission; keep the current public preview receipt separate.

The mixed guard effect owner has the optional installed control
`cargo test --locked -p giants-app installed_guard_graph --target
x86_64-pc-windows-gnu -- --ignored`, using `GIANTS_BUILDING_ROOT`. It checks real
source graph resources, lit/unlit draw submissions, contact/lifetime descendants,
clock idempotence, context cleanup and ticket isolation under supplied emission
and time. It does not itself prove GPU/ordinary-input acceptance; preview .13.2
records the separately delivered guard damage/replacement path. Follow
[BUILDINGS.md](BUILDINGS.md).

The barracks effect continuation uses the same installation variable:

```powershell
cargo test --locked -p giants-game installed_barracks_inherited --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-app installed_barracks_graphs --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-app installed_rigid_material_owners --target x86_64-pc-windows-gnu -- --ignored
```

These check prepared contexts/contact variants, complete descendant graphs with
fading draw submissions, and quantized shader uniforms/blend-mode updates and
buffer release. Requests, selection inputs and clocks are supplied. They do not
enable ordinary barracks damage, render GPU pixels or validate Windows input.

`cargo test --locked -p giants-game building_alert --target
x86_64-pc-windows-gnu` checks typed target retention, preflight and primary binding.
The optional `installed_wife_alert_actors_and_barracks_have_cold_owned_construction`
control uses `GIANTS_BUILDING_ROOT` and `-- --ignored`; it also submits alerts to
the real nonempty constructor list. It supplies requests/targets, does not run
NPC AI and does not establish an ordinary building hit or GPU/audio acceptance.
That control also checks canonical initial selector/stock/channels, suppression
and duplicate refusal. The app control
`installed_barracks_initial_queues_real_owner_sounds_once` uses the same variable
and `-- --ignored` to check authored-owner completeness, real audio resource
resolution and once-only object-owned requests. Device sinks and ordinary
rendered hit acceptance remain separate requirements.

The optional app control
`installed_normal_barracks_hits_update_owned_health_geometry_and_retire_effects`
uses `GIANTS_BUILDING_ROOT` and `-- --ignored`. It uses the normal runtime and
actual canonical owners but supplies contact/damage/time. It checks initial
geometry publication, source stages/retirement, distinct actor/position sound
requests including source absence, adaptive named FX and complete expiry. It
does not establish a device start, rendered ordinary pistol hit or Windows input.
`cargo test --locked -p giants-game absent_immediate_entries --target
x86_64-pc-windows-gnu` checks the shared missing-child parser/creation boundary;
existing unsupported child programs must still refuse admission.

The ordinary house owner also has an installed app control:
`cargo test --locked -p giants-app installed_house_damage_updates_all_contact_owners
--target x86_64-pc-windows-gnu -- --ignored`, using `GIANTS_BUILDING_ROOT`.
It supplies hits and time and does not establish GPU or ordinary controls.
The explicit muted offscreen `showcase-mecc` Story2 replay can additionally use
`GIANTS_MISSION_BUILDING_PROBE=1`; `GIANTS_MISSION_BUILDING_CAPTURE` selects
`damaged`, `destroyed` (default), or `settled`. It supplies only normal movement,
look and fire commands and observes actual contact/health/retirement. It neither
writes poses/health/resources nor enables the ordinary building feature. The
settled phase also requires all actual burst bodies to expire. The optional
`GIANTS_MISSION_BUILDING_CLASS` selects a positive authored class already admitted
by the ordinary owner; e.g. 515 selects a small state101 tower, without changing
its health, pose or collision. The default selects a house. Keep this evidence
separate from real Windows inputs and source fidelity.
`GIANTS_MISSION_BUILDING_CYCLES=2` additionally requests two ordinary cancellation/
fresh-entry cycles after the selected live-effect stage; `settled` is refused.
The observer requires real live particles at cancellation and waits for the
normal runtime/environment/owned-entity release before the next request. It does
not force destruction, cleanup, readiness or a new source terminal.

The active building work follows [BUILDINGS.md](BUILDINGS.md). Dependency checks:
`cargo test --locked -p giants-game building_damage --target x86_64-pc-windows-gnu`.
With a user-supplied installation configured in `GIANTS_BUILDING_ROOT`, run
`cargo test --locked -p giants-game installed_houses_share_health_pose --target
x86_64-pc-windows-gnu -- --ignored`. This checks source health deformation and
consistent initial player/projectile geometry; it does not test ordinary damage,
effects/audio, mission credit, retirement, GPU response or actual Windows input.
Those remain required on the final identified menu-first executable.

For meat collection, follow [MEAT_COLLECTION.md](MEAT_COLLECTION.md) and the
identity-bound checks in [PREVIEW_NOTES.md](PREVIEW_NOTES.md). In normal Story2 /
Starving!, hunt a Vimp, wait for settled meat, approach it and observe the carried
count, pickup sound and disappearance. Return to the menu and enter a fresh
mission. Full carried inventory must leave remaining pieces uncollected. The
normal action needs no replay flags. For admitted source-owned mission objectives,
follow [MISSION_PROGRESSION.md](MISSION_PROGRESSION.md) and the current exact-build
release notes; preview .11.4 remains the earlier uncredited collection build.

The internal `GIANTS_MISSION_MEAT_PROBE=1` adds only supplied hunt/approach commands
to the existing `GIANTS_MISSION_VIMP_PROBE=1` Story2 `showcase-mecc` replay. It
requires the existing offscreen silent/muted transport and user-supplied data
folder. It must observe actual births, settlement, source collection, carried
state, real pickup sinks and collected-owner release, with no NPC/collection/audio
refusal. Add the existing `cycle-cancel` subjective probe to check cleanup after
collection. These diagnostics neither enable pickup nor prove OS-held input.
Preserve source/tag/EXE receipts before publishing their captures. New native
dependencies still begin with the central method's prototype PS2 name lookup.

For the current reliable-Mecc/first-living-interaction delivery, first exercise
the shared `mecc_input` edge controls and `mission_runtime::signals` ownership/
reset control, then the `frame_clock` and `world_noise` kernel tests. The clock
and noise original-PC comparison is retained privately, with actual OS clock
values supplied and no game helper replaced. These are dependencies: keep their
source identity and supplied-input scope explicit. Preview .11.2 passes connected
Story2 reaction/render/audio and common GPU/menu lifecycle checks; real OS-held
flight and near-herd interaction on that executable remain unverified.

For the Starving campaign input fixture, `GIANTS_MISSION_CAMPAIGN_PROBE=1` extends
the existing muted offscreen Story2 hunt/collection probe through the authored
return destination, normal next-ticket loading and the following source film's
actual end. It supplies commands only, with no resource, position, readiness or
film-terminal writes. Require twenty actually collected meat, both source
producers, real old-ticket release, saved reached-entry bits, the next source film
end and a fresh ordinary player with cleared meat. Other missions do not inherit
this acceptance. The ignored `installed_round_trip_with_ordinary_motion` control
accepts a private installation root and waypoint file to diagnose the same
terrain-route input fixture without rendering; it never proves campaign or OS
integration. Failed graphical candidates remain private and separate from the
eventual delivery receipt.

For the .12.2 The Wife dependency controls, `cargo test --locked -p giants-game smartie_follow
--target x86_64-pc-windows-gnu` exercises the ordinary selector3 selection
dependency. This is not a pickup/gameplay test. The ignored app control
`installed_wife_completion_has_real_prepared_render_and_effect_owners` uses
`GIANTS_MISSION_OWNED_ROOT` and prepares the actual six-director completion film.
It requires canonical owners, actual root/child geometry and the prepared
collision world for all six directors. Neither this preparation nor the
portable completion-receipt tests establish graphical mission acceptance.
The ignored game control
`installed_declared_wife_selects_actual_start_player_and_attaches_once` uses the
same root and checks the next record's actual declared actor/player start,
retained scan cooldown, typed ownership, pickup services, flag preservation and
duplicate rejection. Its reference/clock/random inputs remain a CPU fixture.
The ordinary whole-chain graphical diagnostic uses
`GIANTS_MISSION_REPLAY=showcase-mecc`, `GIANTS_MISSION_OBJECTIVE_PROBE=1`,
`GIANTS_SHOWCASE_WORLD=Story2`, `GIANTS_SHOWCASE_MISSION=1` and muted offscreen
menu capture with a fresh user-data directory. It navigates through supplied
Mecc commands toward admitted authored proximity targets; it does not alter
poses, objective credit, resources or film ends. Its endpoint requires a new
ordinary player and any required declared pickup. Inspect the real completion
receipt/source terminal separately; the observer itself does not acknowledge it.
The separate ignored game control
`installed_wife_timed_parents_have_canonical_bodies_and_scoped_cleanup` uses the
same root variable. It verifies actual source shotgun-parent bodies, source
retirement-child construction and scope cancellation, with supplied clock/RNG/
epoch. It also checks that an unprovided child service remains a callback failure.
It does not establish the ordinary film's detached-child preparation or drawing;
the whole completion-preparation refusal above remains required.
`cargo test --locked -p giants-game actor_finalization --target
x86_64-pc-windows-gnu` also checks explicit selection of the prototype-derived
physical threshold with no fabricated PC argument. The historical default still
refuses a missing caller word. This dependency test does not establish PS2
whole-function execution, exact cross-platform numerics or ordinary film drawing.
The ignored game control
`installed_wife_children_use_actual_world_and_retained_platform_candidates`
uses `GIANTS_MISSION_OWNED_ROOT` and drives the real class828 descendants through
history, callback, physical/gravity and finalization stages on Story2 terrain and
declared rigid geometry. It retains the 48 source platform-flag declarations,
partitioning non-raster profiles from unresolved raster candidates. A point
admitted by an unresolved footprint remains an error. These are supplied-frame
dependency controls; graphical acceptance of the common consumer remains pending.

The common movie consumer now routes the supported timed family through the
mission's canonical Session and into the rigid renderer. Run the ignored app
control `installed_wife_timed_world_and_render_owners_prepare_together` with
`GIANTS_MISSION_OWNED_ROOT` to verify the actual render/world preparation and
whole-film asset admission and refusal without the actual world. The installed child control above now exercises
the same immutable world preparation. Neither control proves GPU drawing,
ordinary mission completion or native timing; those remain required.

The ignored game controls
`installed_source3_snapshots_real_class_zero_support_and_keeps_context_binding`
and `installed_wife_mixed_source_events_have_canonical_roots_and_children` use
the same root. They check real support/context identity and the mixed source
event walk, respectively. Supplied clocks/RNG and source data are not GPU or OS
input evidence. For a graphical completion-film/re-entry diagnostic, use
`GIANTS_MISSION_REPLAY=showcase-film-cycles`,
`GIANTS_MISSION_FILM_COMPLETION_REPLAY=1`, `GIANTS_SHOWCASE_WORLD=Story2` and
`GIANTS_SHOWCASE_MISSION=1` with the ordinary menu executable, fresh user-data,
`--offscreen --silent-capture --muted-transport`, `GIANTS_AUDIO_MUTE=1` and a
new capture path. This selects the actual declared completion film for inspection;
it does not complete the rescue condition or admit a player in that context.

The ignored game control
`installed_blood_body_uses_canonical_payload_and_requires_contact_services` uses
`GIANTS_MISSION_OWNED_ROOT` to construct the real source blood frame in a Session.
It checks separate null/active random passes, the actual inline integer budget,
single context consumption and a retained failure at missing contact services.
It does not supply a live contact, instantiate a surface child, render blood or
admit the completion film. The portable `effect_ground_emission` controls cover
the ordered contact decision; the private original-PC comparison supplies its
physical flags and intercepts factory/retirement calls rather than executing them.
The separate ignored `installed_source_budget_changes_only_after_matching_completion`
control supplies a contact word to the constructed source body, verifies its
cinematic response mark and checks budget publication/stale-completion rejection.
Its supplied contact is not a successful world query or child creation.

The ignored game controls
`installed_blood_source_pose_uses_real_callback_terrain_before_child_refusal`
and `installed_blood_contact_constructs_real_surface_child_and_retires_parent`
use the same root variable. Both evaluate a supplied pose of the actual source
film actor/reference and execute terrain queries over real Story2 data. The
second supplies the concrete source surface-child factory, observes the actual
budget decrement/deletion mark, advances the child through expiry and cancels
the complete scope. The first requires refusal without that factory. The pose,
frame clock and random stream are dependency inputs; these controls do not
execute normal FLK dispatch, draw the scene or complete The Wife.
`installed_surface_inheritance_and_late_query_rng_are_preserved` checks all eight
contact-packet inheritance combinations against the actual surface constructor
and verifies consumed null/active draws survive an injected late query failure.

For the all-five consolidation, run the shared workspace checks below and the
installed owner/normal-controller controls, including the generic player shell,
ordered Delphi projection/body phase, typed state0 children, class230 awakening,
Mecc immediate constructor/burst and Kabuto profile camera. The ignored controls
require the corresponding user-supplied source roots/executable; their supplied
contexts do not establish ordinary gameplay. On the combined graphical build,
repeat the normal menu/input/return cycle and short fire taps. Browse a Kabuto
mission, skip to free inspection and press F7 with a compatible installation;
check framing, projection, R reset, cancellation and re-entry. Repeat Delphi
initial-body F7 inspection through the same normal browser. Preview .11.1 passes
these actual OS checks (two entries each), brief keyboard/default mouse fire,
jet pulse, six zero-entity returns and normal exit; supplied-controller GPU and
full selected cinematic acceptance remain separately scoped. Kabuto's four startup
requirements must remain pending. Keep actual-input and replay evidence distinct.

Choose and report validations under [GOAL_GAMEPLAY_FIRST.md](GOAL_GAMEPLAY_FIRST.md).
The commands below remain required at their stated scope. For a playable-feature
claim, also test the ordinary menu and real keyboard/mouse path on the exact build,
with visible response, exit and re-entry. A synthetic/installed CPU control or
scripted GPU replay alone does not establish that interaction. Lead the handoff
with the actual test path and availability before numerical results.

For combined character/cinematic contributions, follow
[INTEGRATION.md](INTEGRATION.md) before recording a public preview milestone.
Keep the exact source/build identity and test scope separate from source-only
and diagnostic coverage.

Install Rust with the GNU Windows toolchain (Rust 1.98 or newer), Python 3.11+,
Git, and x86-64 MinGW-w64 GCC/binutils. Put their bin directories on PATH.
Visual Studio is not required. The lockfile pins dependency versions.

Native research follows [RECONSTRUCTION_METHOD.md](RECONSTRUCTION_METHOD.md).
The optional read-only `python -m tools.ps2_symbol_lookup --help` tool uses private,
locally configured inputs; its worksheets stay under ignored `.local`. Synthetic
CI requires neither prototype data nor an original installation.
Preserve build labels and previous identifiers with `--pc-profile` and repeated
`--alias`; the central method defines the private continuation record and the
separate, reviewed public attribution summary.

The guarded ordinary Ripper player-death diagnostic also accepts
`GIANTS_MISSION_RIPPER_FAILURE_PROBE=menu` or `retry-quit`, together with its
existing `GIANTS_MISSION_RIPPER_CAPTURE_PLAYER_DEATH=1` muted The Wife setup.
The first endpoint captures the actual source-clock failure menu; the second
supplies its retry choice, waits for another actual player death, then supplies
quit and waits for common retirement. Neither supplies health, damage, NPC
placement, failure state or readiness. The diagnostic's
`ui_updates=30` field counts pipeline-ready App/UI updates, not native
Present receipts; inspect the actual captured image separately. Normal gameplay
does not depend on these selectors. See MISSION_PROGRESSION.md for source and
scope boundaries, and OWNED_NPCS.md for exact graphical receipts.

The same muted The Wife Ripper diagnostic accepts
`GIANTS_MISSION_RIPPER_CAPTURE_GRAB=held-combat` with target class230. It supplies
ordinary pistol/movement/look commands, first to injure and then to shoot during
a real grab. Its capture endpoint requires death/retirement of the actual held
source and release of the living controller. Verify emitted-shot serials and
parent identities against the actual hit/death logs; an input command alone is
not a hit. For two menu/re-entry cycles, also select its explicit
`GIANTS_MISSION_RIPPER_CAPTURE_DEATH=1` and `GIANTS_MISSION_RIPPER_CYCLES=2`;
the lifecycle admission guard requires that existing death selector. Neither
selector activates NPCs in ordinary play or supplies health/availability.

`GIANTS_MISSION_RIPPER_CAPTURE_HEALTH=1` adds the supplied pickup pilot: once a
dropped health item exists and no living Ripper is within 90 units, it walks the
ordinary Mecc to the actual item without firing. Its endpoint is the first
ordinary collection plus 240 steps, so the cue and notice reach their consumers.
`GIANTS_MISSION_RIPPER_CAPTURE_HEALTH=glow` instead ends when the player is
within 7 units of the live item. With
`GIANTS_MISSION_RIPPER_HEALTH_FRAME=<png>` the pilot requests one diagnostic
offscreen frame at 9 units; play continues. A healthy Mecc is never collected,
so an undamaged run only reaches the 30-second expiry. The pilot supplies
movement, look and fire commands only; it never supplies health, contact,
collection or item state. Both selectors require the existing death selector
and two cycles.

The guarded ordinary Ripper diagnostic also admits authored Story2 scenario
indices 0 through 4 with the existing normal Mecc controller. This changes only
test selection; ordinary NPC admission still follows the selected source plan.
Starving! scenario0 has separate rendered encounter and two-session death/
retirement/menu-re-entry acceptance in OWNED_NPCS.md. Admission of another index
is not its encounter acceptance. RoadHome now has separate carried-player
encounter/cleanup acceptance. Its supplied pilot first follows the actual return
destination out of its initial support bounds; no collider or pose is changed.

`GIANTS_MISSION_RIPPER_INSPECT_NAVIGATION=1` is an exclusive RoadHome diagnostic
with the existing death pilot and no cycles/grab selector. It captures after
2,400 actual player steps and reports nearby collider projections, physical
support and carried load. This is scene inspection, explicitly not an NPC
encounter-success endpoint or proof of contact with every nearby collider.

```powershell
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal --component rustfmt,clippy
rustup target add x86_64-pc-windows-gnu --toolchain stable-x86_64-pc-windows-gnu
. ./tools/dev-env.ps1
cargo test --locked --workspace --target x86_64-pc-windows-gnu
python -m unittest discover -s tests -v
python -m tools.audit_source_tree --output .local/source-history-review.json
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings
./tools/build_preview.ps1 -OutputDirectory .local/build
```

The ignored `source_dialog_stack_matches_original_operator_effects` control
requires private `GIANTS_DIALOG_STACK_CONTROL` rows containing operation, initial
level and eleven five-word retained records, two arguments, resulting level/base
predicate and records, then the count and pairs of recorded consumer events.
Run `cargo test --locked -p giants-game source_dialog_stack_matches_original_operator_effects --target x86_64-pc-windows-gnu -- --ignored`.
Warnings, clock reset and context publication are recording boundaries. The owned
`source_delphi_physical_owns_motion_shares_events_and_quarantines_failure` control
additionally checks the dialog-backed selected-owner camera callback on actual
external resources. These controls do not admit an App UI/clock/input backend.

The history audit visits unique directory-prefix/tree pairs through Git batch
reads while preserving every reachable commit and historical pathname. Its
regressions compare the inventory with recursive Git listings in SHA1/SHA256
repositories, including branch-only files, renamed subtrees, image aliases,
symlinks and submodules. Review/pattern rules are unchanged.

The release executable uses the Windows GUI subsystem. For scripted CLI checks,
explicitly wait for it, for example with Python's `subprocess.run(..., check=True)`.
A bare PowerShell command can finish before the child and close its redirected
stdout; that is not a reliable CLI exit/output check. The Windows workflow waits
and captures the child's `--help` result explicitly.

`cargo test --locked -p giants-game mission_timer --target x86_64-pc-windows-gnu`
runs the synthetic countdown/display-gate controls. The ignored original-PC
comparison additionally needs private helper and caller-gate tables. These
controls do not establish live timer initialization, film/menu consumption,
display cadence or ordinary Ripper damage; see OWNED_NPCS.md.

The installed `source_camera_profile_reads_current_headers_and_checked_shared_states`
control uses `GIANTS_MECC_WORLD_ROOT`. It reads actual Mecc Session headers and
separate controlled-state inputs, then checks live variant changes, foreign/retired
identities and forced-view precedence. It is silent and does not load original
coefficient tables, publish projection or complete activation.

Default tests use synthetic inputs without installed game data. Ignored tests
requiring external data or audio devices are not part of this portable check.

The installed `source_normal_mecc_body_drives_jet_presentation_across_flight_and_release`
control also exercises short keyboard/mouse fire down/up pairs using actual Bevy
input flags and the installed pistol. It retains the press across zero-step host
updates, consumes it once, respects the pistol's cooldown and drops pending input
when disabled. These are supplied input flags; actual OS tap/re-entry checks on
the identified common build remain separate.

With compatible `GIANTS_DELPHI_ROOT`, run
`cargo test --locked -p giants-app source_delphi_menu_entry --target x86_64-pc-windows-gnu -- --ignored`
for common mission construction/role/re-entry checks. Its source menu request
uses an all-unlocked test mask; no actual UI input, campaign unlock or graphics
are claimed. `source_delphi_retained_player_attempt` in `giants-game` additionally
checks constructor identity after an explicit late child-resource failure.

`cargo test --locked -p giants-game vimp_animation --target x86_64-pc-windows-gnu`
checks locomotion/contact/damage precedence, native gait fallback, missing moving
descriptor requests, same-clip and unfinished-entry skips. With a locally set
`GIANTS_NPC_ROOT`, the ignored
`source_vimp_locomotion_animation_consumes_actual_resources_and_physical_phase`
control uses three installed animation resources after owned physics. It supplies
gait/contact flags, retains the unfinished frame and refuses ANM replay. It does
not establish live movement/contact production or ordinary mission admission.

With the same installation, the ignored `source_vimp_contact` control checks
unsupported-contact refusal and a retained physical clear after ground failure;
`source_vimp_active_movement_reads_owned_contact` checks the constructor/physical
owner consumed by movement. Nonzero contact and fault cases are explicit supplied
fixtures, not observed object collisions. These controls enable no playable map.

With `GIANTS_NPC_ROOT`, run
`cargo test --locked -p giants-app source_npc_completed --target x86_64-pc-windows-gnu -- --ignored`
for the actual common Vimp pose/Bevy asset consumer. It retains canonical Story2
staging but explicitly supplies offline birth/callback admission, quiet signals,
clocks and epochs. Two fourteen-body tickets check animated mesh updates, shared
pose copies, camera hide/resume, missing-mesh cleanup/quarantine and asset release.
This is CPU asset coverage, with no GPU or ordinary gameplay availability claim.

With the same root, run
`cargo test --locked -p giants-game source_passive_world --target x86_64-pc-windows-gnu -- --ignored`
for 134 source-backed eventless state0 actors over three supplied callback
steps, including zero/positive/forced-zero ANM entry. Four reference owners retain
unsampled storage; the animated building samples fifteen references and feeds
the actual shared position buffer. The selected-cohort CPU control checks current
affines, unchanged RNG, replay/retirement and retained ANM state after an explicit
environment-gate fault. Whole-world admission/control, clocks and
unused collision/platform providers remain explicit supplied boundaries.
The ignored `source_absent_primary_reference_guard` control separately uses the
actual two reference-bearing class resources and a declared nonzero cache fixture;
it checks retention and unsampled/current-reference refusal, not a generated pose.


With `GIANTS_NPC_ROOT`, run
`cargo test --locked -p giants-game source_variant_awakening --target x86_64-pc-windows-gnu -- --ignored`
for actual class230 constructors, owned first primary and marker birth. Flat terrain,
peer eligibility, clocks/camera and captured/suppressed audio are supplied. It
checks conditional birth, exact copied/reciprocal ownership, post-entry clock
selection, retained prefixes/late audio failure and replay/retirement refusal.
  It does not enable state48 scheduling or ordinary NPC gameplay. The separate
  With the same root, `source_wife_ripper_bindings` and
  `source_ripper_declarations` in `giants-app` cover canonical bindings,
  substituted-owner refusal and authored declaration counts across the first
  five Story2 scenarios. Use `-- --ignored`; these tests enable no live AI.
  The Wife control also prepares cold affine/geometry/motion owners against the
  actual terrain, checks unchanged placements and leaves history/callbacks idle.
  The synthetic `ripper_primary_turn::tests::variant_` controls cover class230
  modes62/63, radius boundaries and retained lost-target audio failures;
  they do not establish a completed actor frame. The synthetic `ripper_attack`
  controls also cover class230 mode65 clock crossing, required-service failure
  and the conditional post-animation RNG draw. With `GIANTS_NPC_ROOT`, run
  `source_variant_primary_launch` in `giants-game` with `-- --ignored` for the
  owned primary/factory launch and retained late sound failure. That control
  supplies mode65/channel entry and flat terrain, prepares actual named FX,
  uses current animated references and suppresses audio. It admits neither
  ordinary NPC scheduling, visible FX nor projectile impact/damage.
  `extended_attached_context` in `giants-game` checks preservation of recipient
  flag400 in extended prepared-context metadata, including unchanged RNG and
  the explicit refusal to call a merely prepared context an active effect.

With the same installation, run
`cargo test --locked -p giants-app source_wife_rippers_complete_current_frames --target x86_64-pc-windows-gnu -- --ignored`
for the ordinary Ripper component's supplied stationary-player prefix: two
fresh tickets, 180 frames each, five current CPU body submissions per frame,
real terrain/rigid colliders and repeated clock/ANM refusal. Every thirty frames
it also submits five dedicated contact models, tests supplied segments through
current source faces and registers them with the ordinary Mecc scene. Cold,
foreign, zero-number and unfinished-history snapshots refuse. These geometry
controls also exercise the normal Mecc's current dedicated-model packet, real
affine writer, source-face crossings, stale/foreign/descriptor/time refusal,
unchanged native ANM channels and clearing an old packet on publication failure.
They do not prove a player collision or damage. Thirty further frames
exercise common headless Bevy asset reuse, animated uploads, visibility and
cleanup, including the acquired null-texture diffuse route. This is not a GPU,
Windows-input, reciprocal-combat or death check. The normal controller invokes
the same component without an activation variable; unsupported continuations
remain explicit failures. See OWNED_NPCS.md for the admitted subset.

The ignored `diagnostic_wife_ripper_supplied_approach_reaches_contact` in
`giants-app` now passes two supplied-input Wife entries: actual missed ground
impact at step2755, then physical actor contact at3242. The longer
`diagnostic_wife_ripper_supplied_encounter_reaches_active_combat` deliberately
continues after contact and currently fails on the real class230 mode67 at3251.
Run either by exact name with the GNU target and `-- --ignored --nocapture`.
No NPC pose, mode, damage or readiness is assigned. These are CPU observations,
not OS input, reciprocal combat/death or graphical encounter acceptance.

The separate ignored `source_wife_ripper_launch_flies_against_current_scene`
control reaches the first actual class232 flight sample on each of two fresh
tickets. It requires changed current/history positions, decreased lifetime and
no pending impact, then consumes the flight-owned ANM clock/affine, checks source
draw submission and duplicate-clock refusal, advances one more actual step and
validates common renderer mesh updates and asset cleanup. The fixture uses the
actual common rigid registry, dedicated Mecc packet and completed Ripper packets;
it does not stage the Vimp component. This is supplied-input CPU/asset evidence,
not a GPU or Windows-input reciprocal encounter. The normal controller also
supplies its real completed Vimp component packets.

Run synthetic `radial_damage` tests in `giants-game` for callback ordering,
whole-traversal early return, zero-slope no-world access, live next-target mutation,
missing-health refusal and failure replay prevention. With `GIANTS_NPC_ROOT`, run
`source_radial_signal_preserves_other_state_and_requires_owned_source` in the same
crate/target with `-- --ignored`. It uses real Vimp/source constructors and copies
only current source-origin/world-time signal fields, preserving other state.
Private exact-PC traversal/signal controls remain separate; these commands do not
supply normal impact, applied damage, FX, player health or GPU encounter acceptance.

The ignored `source_variant_retreat_marks_owned_child_without_acknowledging_cleanup`
in `giants-game` uses the same installation and GNU target. It supplies mode71/
ANM-clock fixtures to actual class230/219 constructors, checking only the typed
retirement mark, no premature channel/cleanup acknowledgement and late-failure
prefix/no replay. Native cooldown/retreat comparisons remain private; they do
not replace ordinary graphical encounter/death acceptance.

With `GIANTS_NPC_ROOT`, run `source_surface_world` in `giants-game` and
`source_wife_marker_children` in `giants-app`, using the same GNU target and
`-- --ignored`. The first control uses real source constructors/animations with
supplied parent motion, flat terrain and clocks; it covers current poses,
enabled/disabled blending, retirement marking, exact-reference clearing before
external release, successful individual retirement and late failure/replay refusal.
The second explicitly constructs two callback children on The Wife's canonical
parents and exercises their ordinary frame and common headless render consumers,
shared resources, visibility and session cleanup. Also run
`source_wife_markers_retire` in `giants-app` with the same options: this adds supplied
parent common-motion commands to the explicit two-child fixture, then exercises
the ordinary component's closing/retirement path and headless child asset removal.
It uses an explicit test release device; the normal controller supplies the actual
owned audio device. None establishes natural awakening, GPU visibility, actual
Windows input, reciprocal combat or source actor death.

With `GIANTS_NPC_ROOT`, run
`cargo test --locked -p giants-game source_parented_state0 --target x86_64-pc-windows-gnu -- --ignored`
for the three acquired special children across two tickets. It supplies local
callback admission/control/time, checks owned ANM/references and position buffers,
retains typed bindings and refuses replay, changed parenting, foreign and retired
owners. Environment providers must remain unentered. A completed child callback
publishes no world affine and does not acknowledge the parent turn or live AI.

With `GIANTS_DELPHI_ROOT` and an explicit `GIANTS_DELPHI_EXECUTABLE`, run
`cargo test --locked -p giants-game source_camera_coefficients --target x86_64-pc-windows-gnu -- --ignored`
for owned Delphi selection and external camera coefficients through projection
reset. Mode/owner inputs are supplied and projection requests are captured;
no App device submission, startup or gameplay admission is acknowledged.

With `GIANTS_DELPHI_ROOT` and optional `GIANTS_DELPHI_EXECUTABLE` as below,
`cargo test --locked -p giants-game source_delphi_local_phase --target x86_64-pc-windows-gnu -- --ignored`
runs six owned-phase controls: publication/physical consumption and later
activation refusal, retained prefix/cancellation, real proxy construction with
typed reference protection, cold/previous held-cache geometry, refused cache
provenance, and held-route static terrain publication. The cache control uses
actual shared candidate geometry and placed source actors. The terrain control reads three installed terrain resources and preserves
miss-point writes and late query failures; camera/items/time and the physical
floor remain supplied. Other controls use scripted terrain/view/geometry/linked
results and sound-request sinks. These checks do not
validate a complete ordinary turn.

With `GIANTS_FLICK_ROOT` and `GIANTS_FLICK_PERSISTENT_COHORT` (private, headerless
world/sequence TSV), run `cargo test --locked --workspace source_constant_cohort_moves_actual_body --target x86_64-pc-windows-gnu -- --ignored`.
This silent control checks actual constant-effect storage transfer to Session,
channel/reference presentation, rejected foreign supports, retained late-failure
prefixes, typed-reference cancellation refusal and independent source generations.
The current cohort has 23 sources /25 requests and exercises 92 queue lifecycles.
Its source support/clock inputs and self-comparison are ownership controls,
not new original-PC comparisons, native world admission or visual fidelity.

`cargo test --locked -p giants-game delphi_local_target --target x86_64-pc-windows-gnu`
checks the local caller's separate point/link lifetimes, inline-wide versus
linked-rounded readiness, retained terrain/linked/item-target failures, inactive
pending selection and nonlocal no-effect entry. Geometry/camera/item/proxy
providers are test doubles; these controls do not validate their runtime binding.

The ignored `source_timed_positioned_preparation_uses_owned_header_and_terrain`
control additionally requires `GIANTS_FLICK_ROOT`, `GIANTS_FLICK_TIMED_TERRAINS`
(private archive/member TSV) and `GIANTS_FLICK_TIMED_PREPARATION_CONTROLS` (private
original-PC rows). It compares actual Session preparation across sixteen static
terrains without per-step state injection, then checks retained contact writes,
stale affine and replay refusal after a late platform failure. Clocks, support,
physical caller argument and empty mesh/platform populations remain supplied;
this is not live mission admission or a fidelity check. Keep its inputs private.

With `GIANTS_FLICK_ROOT`, run
`cargo test --locked -p giants-game source_timed_virtual_support_is_not_an_ordinary_parent --target x86_64-pc-windows-gnu -- --ignored`.
This silent dependency control checks canonical payload transfer, virtual
support identity, foreign-owner staging without context/RNG consumption, actual
retirement-child ownership and cut cleanup across independent source generations.
It also refuses cancellation inside a pending callback. Its clocks/RNG/support
are supplied; the menu dispatcher and live world producers are not established.

With `GIANTS_DELPHI_ROOT` set to compatible installed data,
`source_delphi_dependency_order_keeps_group_identities_and_cleanup` checks the
common dependency-order service against the actual cold Delphi/copy/held group.
It deliberately permutes list0 registrations, then checks typed owner precedence,
unchanged reverse memberships/other lists, cleanup and reconstruction. Run with
`cargo test --locked -p giants-game source_delphi_dependency_order --target x86_64-pc-windows-gnu -- --ignored`.
This silent CPU control does not execute a complete world or validate gameplay.

With `GIANTS_MECC_WORLD_ROOT` set to compatible installed data, the ignored
`source_camera_owner_selection_keeps_callback_effects_and_identity` checks the
camera-owner prefix against actual Session actors and the existing subjective
preparation consumer. It covers duplicate classes, retained callback effects,
late errors, retirement, foreign owners and reconstruction. The reference-point
body, initial words and mode/force/profile inputs remain declared boundaries.
Run it alongside `source_mecc_preworld_camera_prepares_or_retires_actual_display`;
both are silent CPU compositions, not App input or complete world-order checks.

The process-clock control uses the private original fixture in
`GIANTS_PROCESS_CLOCK_CONTROL`:
`cargo test --locked -p giants-game frame_clock --target x86_64-pc-windows-gnu -- --include-ignored`.
It checks 64 reset/frame programs / 512 actual original operations, retaining
individual supplied OS reads, origin and both acquired precision profiles.
`process_clock` and `mission_runtime::dialogs` App controls use the real portable
counter backend without opening a window. They check actual frontend-camera
transitions, shared reset/history effects, scope retention, absent/ambiguous UI
and retained late failure. `mission_runtime::signals` checks identified common
clock receipts rather than a second mission-owned timer. Source world controls
use an explicit supplied origin/counter fixture; none replaces missing startup
or certifies ordinary OS-input/rendered/native-world acceptance.

The portable `input_context` controls cover actual character reset/context
publication, unknown text translation and the independent pending word. With
`GIANTS_INPUT_CONTEXT_CONTROL` pointing to the private original-control fixture,
run `cargo test --locked -p giants-game input_context --target x86_64-pc-windows-gnu -- --include-ignored`.
The fixture covers 96 supplied programs / 1,536 original leaf operations, without
consumer substitutions. `cargo test --locked -p giants-app mission_runtime::input_context --target x86_64-pc-windows-gnu`
checks the actual Bevy message collector and launch-owner installation. These
supplied-message controls establish no original device mapping, native UI/clock
lifecycle, OS input or rendered acceptance.

The Delphi App keeps override writers and the selected camera owner/status in
one canonical `camera_override::State`. Portable `camera_override` controls cover
raw-status preservation, late owner-prefix failure and refusal of subsequent
shared writers. With the private original-control fixture in
`GIANTS_CAMERA_SHARED_CONTROL`, run
`cargo test --locked -p giants-game original_writers_and_owner_prefix_share_one_field_history --target x86_64-pc-windows-gnu -- --ignored`.
It compares 96 supplied writer/prefix programs, recording reference requests and
stopping before lens production. It validates no reference body, full camera/UI
startup, rendering or ordinary dash availability. The three installed Delphi App
entry/water/re-entry controls additionally check that forced/reference routes
are refused without advancing physical state, and clear restores admission to
the existing partial normal path.

The portable `camera_mode` tests also cover activation reset, retained failure
prefixes, quarantine across shared commands and lens evaluation against the same
transition word. They use explicit profile/projection fixtures; these are not
App backend or GPU checks.

With `GIANTS_MISSION_OWNED_ROOT` set to compatible installed data,
`cargo test --locked -p giants-app source_actor_roles --target x86_64-pc-windows-gnu -- --ignored`
checks actual player constructor identity with a second actor of the same class,
local/other audio routing, motion ownership, foreign and retired owner refusal,
and mission cleanup. The same control checks constructor-bound ordinary jet model sizes and visibility,
stale-frame quarantine and unchanged Session animation/world ownership. It also
checks source pistol projectile visual preparation and foreign-ticket refusal. These
checks do not prove GPU rendering or held input. It is silent CPU composition.
The same environment enables
`cargo test --locked -p giants-app source_normal_mecc_body_drives_jet_presentation_across_flight_and_release --target x86_64-pc-windows-gnu -- --ignored`.
This control composes the actual ordinary body, motion publication and jet child
presentation over 1,600 supplied steps, including nitro, release and descent-clip
selection. It samples the current body and preserves constructor channels and
native-world admission guards; cancellation retires its owner. Real input and
GPU appearance remain separate checks on the exact executable.
The additional diagnostic
`source_owned_mecc_runtime_terrain_and_presentation` now passes 128 prepared CPU
frames with actual terrain, camera, ANM and weapon presentation. It checks the
weapon's absence during draw and presence once actually equipped. This does not
certify a graphical run or complete ordinary gameplay. Neither control proves native input or
visual fidelity.

With `GIANTS_KABUTO_ROOT` and, where necessary, `GIANTS_KABUTO_EXECUTABLE` set as
described below, `source_kabuto_held_bank` runs four silent source-backed checks
of the current/held-reference Session composition. They reach the actual preceding
resource checkpoint, then test callback publication/rereads, retained late errors,
replay/reentry refusal, owner removal, clean re-entry and use of retained caller
input after later channel/mode writes. The captured entry reuses the actual
resource-phase sample; the lower-level entry retains supplied inputs. Capture policy/scale,
caller decisions/counters/mode and the binding entry remain supplied. These do
not validate a continuous primary, actual binding/animation/transport bodies or
live Kabuto input. Optional `GIANTS_KABUTO_HELD_BANK_RECEIPT` must be an absolute
output path under ignored local storage; Cargo runs the test in the crate folder.
For example, set it to `Join-Path (Get-Location).Path '.local/bank-receipt.txt'`
from the repository root before launching Cargo. The receipt contains only the
selected diagnostic projection; keep it private.

With the same Kabuto root/executable variables, `source_kabuto_animation_commit_`
runs three silent installed checks of the selected-animation commit, late
notification failure and owner removal. They use the actual common setter and
zero-second ANM pipeline after the real resource stage. Selection/transport/world
policy remains supplied. Optional `GIANTS_KABUTO_COMMIT_INPUTS` and
`GIANTS_KABUTO_COMMIT_RECEIPT` exports require absolute paths under ignored private
storage. Their 512 contexts are independent controls, not completed game frames.

`source_kabuto_action_selection_` runs three further silent installed controls
with the same Kabuto root and an explicit `GIANTS_KABUTO_EXECUTABLE` definition
provider. They test actual Session selection and directed exits, retained late
sound errors and owner removal. Sound/network and one PC RNG context are declared
providers, not live backend validation. Optional `GIANTS_KABUTO_ACTION_INPUTS` and
`GIANTS_KABUTO_ACTION_RECEIPT` require absolute private output paths. The 512
contexts are independent; no primary/history or pending initializer is completed.

Per-emitter ambient step traces are disabled during normal play. For a private
diagnostic run, set `GIANTS_TRACE_AMBIENT_STEPS=1` before launching the application.
The choice is captured when each mission's ambient resources are mounted. This
restores the detailed `mission_ambient_step` state/RNG/service records; it can
produce large logs. Source preparation, voice start/stop/retirement, cancellation
and errors are still logged without this option. Keep diagnostic logs private.

With `GIANTS_DELPHI_ROOT` set to the user's installation (and optional
`GIANTS_DELPHI_EXECUTABLE`), the ignored
`source_delphi_candidates_use_current_geometry_and_preserve_target_payload`
test checks actual owned Delphi/ordinary-actor construction, held-ray targeting,
current geometry/mesh access, bank-backed terrain/target scanning in both view
routes, viewport access before held publication, unsupported range and stale/
foreign refusal, payload preservation and cleanup. It is silent CPU composition
with supplied time, flat terrain and camera/viewport snapshots; it enables no live
input or complete mission/world schedule.
The animation-definition reader accepts only its acquired executable layout.
Compatible installed data does not establish that `Giants.exe` in the same folder
has that layout. When it differs, set `GIANTS_DELPHI_EXECUTABLE` explicitly to the
read-only, identity-checked reference used for the acquisition. A layout refusal
is an unsupported input profile, not permission to bypass the reader or claim a
successful composition. The portable synthetic checks need no such executable.

The ignored `source_delphi_camera_target_matches_original_points` control also
requires `GIANTS_DELPHI_CAMERA_TARGET_CONTROL`, a private text fixture with ten
hexadecimal u32 words per row: actual camera position (three), published third
axis (three), external distance (one), original point result (three). It reads
the distance independently from `GIANTS_DELPHI_EXECUTABLE` and compares result
bits. Keep original observations and fixtures private. Run it with
`cargo test --locked -p giants-game source_delphi_camera_target_matches_original_points --target x86_64-pc-windows-gnu -- --ignored`.
The ignored `source_spell_access_matches_original_command_and_item_branch`
control separately consumes `GIANTS_SPELL_ACCESS_CONTROL`: private rows containing
an ASCII command encoded as hexadecimal bytes (`-` for empty), followed by seven
hexadecimal u32 words (session mode, prior bypass, independent camera force,
independent owner override, original return, resulting bypass, item eligibility).
Run with `cargo test --locked -p giants-game source_spell_access_matches_original_command_and_item_branch --target x86_64-pc-windows-gnu -- --ignored`.
The ordinary CLI exposes no native bypass writer; the App controls separately
check real launch ownership, menu retention and missing/unknown refusal. Keep
original command observations private. Neither control proves a console UI or
native mission startup.

The camera-point control verifies that bounded calculation, not the complete
primary, override route or ordinary dash. The common App entry/water/re-entry controls additionally
bind the point to the actual preceding camera publication and selected owner.

With the same Delphi inputs, the ignored
`source_delphi_proximity_retains_counter_failure_and_refuses_profile_replay`
control exercises the explicit physical/item/proximity/secondary sequence with
source resources, supplied clock/flat ground and a recorded sound-stop request
sink. It checks profile refusal, counter persistence, retained late failure,
quarantine and clear/re-entry. Its owned population has no state102 interaction
actor; active services, actual sound stopping and full-primary/world admission
remain unverified.

With the same `GIANTS_DELPHI_ROOT`, the ignored
`source_delphi_proxy_is_direct_zero_state_without_effect_origin` control checks
three actual source-backed direct target proxies, zero state78 payload, unchanged
class flags, common-list-only membership, refused ordinary affine access, clear
and re-entry. It is silent CPU construction, with no live target assignment,
proxy update, render submission or world scheduler.

With the same `GIANTS_DELPHI_ROOT`, the ignored
`source_delphi_support_owns_private_payload_and_retains_ordinary_refusal` control
checks the explicit cold support factory in three actual mission catalogs. It
checks private payloads, shared resources, rollback, source release, clear and
re-entry while preserving ordinary-constructor and current-geometry refusal.
This is CPU ownership coverage, without initialization, world admission or a
complete native actor-retirement claim.

With `GIANTS_FLICK_ROOT` set to a user-supplied installation, the ignored
`source_timed_effect_owns_resources_and_quarantines_late_services` control checks
bounded timed resource ownership after context/external resource release, shared
ANM epoch wrap and retained writes/quarantine after declared late physical and
retirement failures. It is silent CPU composition, with no world admission,
original-process launch, window, audio or complete cinematic-fidelity claim.

With `GIANTS_MECC_WORLD_ROOT` set to a user-supplied installation, the ignored
`source_mecc_retained_smoke_stages_without_consuming_context` test checks the
three source smoke constructors, retained resources, separate active interval
sample, profile/missing-descendant refusal and unchanged prepared pool. This is
silent constructor staging; it admits no actor, active context or renderer.

With the same `GIANTS_MECC_WORLD_ROOT`, the ignored
`source_mecc_primary_retains_and_stops_canonical_smoke` control runs sixteen
supplied wounded-primary frames with explicit canonical smoke activation,
display-owner replacement and final cancellation. Foreign/duplicate activation
and unsupported stop profiles preserve state. It emits no particles and does not
launch the game; actor destruction and world scheduling remain prerequisites.

With the same `GIANTS_MECC_WORLD_ROOT`, the ignored
`source_mecc_smoke_parent_loss_retains_context_and_refuses_missing_storage`
control checks prepared/active parent-reference invalidation, peer preservation,
foreign/missing live storage refusal, retained origin/cursor and stop after loss.
The existing wounded-primary smoke control also cancels after supplied parent
death. These checks do not run a global cleanup pass or destroy dead actors.

With the same `GIANTS_MECC_WORLD_ROOT`, the ignored
`source_mecc_stopped_smoke_destroys_only_owned_resources` control checks bounded
stopped-emitter destruction, weak resource ownership, parent/peer preservation,
counts, generation reuse and refused live/foreign/stale/wrong-phase/dependent
requests. It does not execute particles or the general world cleanup schedule.

For an optional shared cache set GIANTS_CACHE_ROOT. To add the MinGW bin directory
set GIANTS_MINGW_BIN. Otherwise normal Cargo/Rustup settings and PATH are respected.
Use a separate Cargo target directory for each active worktree. Sharing downloaded
registry/toolchain caches is fine; sharing build artifacts between concurrently
modified worktrees can produce a test inventory from the wrong source. Reject
that result and rebuild in an isolated target before recording a release receipt.

Windows CI restores only Rust dependencies using a pinned cache action; workspace
crates and installed Cargo binaries are excluded. Its key includes the Rust/Cargo
environment plus the GNU compiler binary and MSYS package inventory. Only main
saves the cache. Each runner retains its own target directory and rebuilds the
project crates, tests and receipt; a cache hit is not validation of current source.
Private `.local` research, installed game data and runtime captures are not cached.

Package a draft with `python -m tools.package_preview --help`. Run the extracted
bundle with `./Play.ps1 -DataRoot 'D:/Games/Giants'`. Fonts are loaded from Windows
or GIANTS_INSPECTION_FONT, never bundled. Game data is read-only; user state goes
outside the installation. Interactive coverage is limited to the exact preview
and mission recorded in RELEASES.md; broader gameplay and fidelity remain pending.

## Optional NPC source-resource lifecycle check

With `GIANTS_NPC_ROOT` pointing to the user-supplied installation,
`cargo test --locked -p giants-app source_npc_menu_entry --target x86_64-pc-windows-gnu -- --ignored`
checks actual Story2 menu data, canonical mission resource/declaration binding and
two entry tickets without a window or audio. It supplies unlocked progress and
does not execute world callbacks or render Vimps. The separate ignored game-crate
`source_vimp_registered_factory` check verifies the registered image and rejects
missing/replaced namespaces. These are source controls, not gameplay test paths.

For NPC source-resource ownership regression, set `GIANTS_NPC_ROOT` to the
user-supplied installation and use an isolated Cargo target:

```powershell
cargo test --locked -p giants-game source_npc_herd --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-game source_vimp_world_history --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-game source_vimp_newborn --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-game source_herd_frame --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-game source_vimp_threat --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-game source_vimp_vector --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-game source_vimp_response --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-game source_vimp_active --target x86_64-pc-windows-gnu -- --ignored --nocapture
```

The active-response block's portable tests run in the default workspace suite.
Its separate private captured-cycle comparisons retain supplied caller motion,
clock and external RNG draw schedule; they do not establish ordinary primary,
physical/ANM or world integration. See [OWNED_NPCS.md](OWNED_NPCS.md).

The active Session command adds six installed ownership controls: the arrival
timer persists without a fabricated constructor value, callbacks retain their
effects, and pending/foreign/reentrant/replayed visits refuse. The separately
ignored `source_captured_vimp_active_cycle_retains_session_outputs_and_random`
requires `GIANTS_NPC_ACTIVE_CONTROL` to be an absolute path to a private reviewed
captured-entry control, in addition to `GIANTS_NPC_ROOT`. It retains Session
outputs and RNG across 115 visits with supplied caller motion/clock/flags and
external draw counts. Inputs are not distributed; this is not a normal mission
or whole-primary test. Follow the central reconstruction method for acquisition.

The default `vimp_movement` controls cover the ordered scalar/command prefix,
separate actor/global clocks, strict retry expiry and retained clock errors.
The installed `source_vimp_active` group also covers the combined movement/active
lease. The optional ignored
`source_captured_vimp_movement_active_cycle_retains_outputs_and_random` requires
an absolute `GIANTS_NPC_MOVEMENT_CONTROL` private reviewed control path as well
as `GIANTS_NPC_ROOT`. Its 115-entry composition retains commands, scalar/retry
and active outputs and one RNG, while earlier caller gates, contact predicate,
motion/growth/flags/clock inputs and external draws remain supplied. Neither this
control nor the Story2 resource fixtures enable ordinary mission AI.

The response command checks actual inline physical/channel reads, signal-to-owned
vector composition, terminal callback effects, cancellation and noise-target byte
preservation. Priority/signal/channel entries are declared test inputs; session,
noise, affine entry and RNG phase remain supplied. It acquires no readiness or
caller producer, transport, live linked/target/hint ownership or ordinary primary.

The vector command checks isolated owned route publication, callback rereads,
late-error quarantine and cancellation against source actors. Session snapshots,
affine entry, origin and RNG phase are supplied. It adds no ordinary primary,
world schedule, live action transport, hint ownership or rendered coverage.

This silent CPU check uses authored herd/marker values with a supplied flat
floor, clock and RNG. It covers births, first initialization, owner identity,
terrain-failure quarantine, replay refusal and cleanup. It does not establish
live NPC AI, player interaction, world scheduling or rendering. See
[OWNED_NPCS.md](OWNED_NPCS.md).
It loads world declarations only; mission markers are outside this fixture.
The second command checks separate Vimp history/primary entry, retained late
terrain failure, missing-service preflight and eight controlled frames against
the existing combined Rust route. Time, ground, seed and control identity are
supplied; it establishes no complete native world frame or mission admission.
The newborn control exercises 14 real source births, first-callback continuation
and two warm continuations without overwriting constructor histories. A separate
required-FX failure retains initialized/physical state and rejects replay. Its
ground, cadence and control identity are supplied; no renderer or live sound is
exercised. Parentless allocation is outside the new herd-child entry.

## Optional subjective Mecc lifecycle check

The main owned inspection's model settings and limits are documented in
[OWNED_MODEL_DRAW.md](OWNED_MODEL_DRAW.md). For a silent repeated resource check,
set `GIANTS_MISSION_MECC_BACKEND=owned-inspection`,
`GIANTS_MISSION_REPLAY=owned-player-inspection-cycles` and optionally
`GIANTS_MISSION_MODEL_QUALITY=0`. Launch the same executable with `--mecc-menu`,
your `--data-root`, a separate `--user-data-root`, and
`--offscreen --silent-capture --capture` pointing into ignored local output.
This repeats the acquired 128-step inspection and cancellation, not normal
campaign admission or the unresolved longer movement/landing trajectory.

For a single silent descent snapshot, use the same owned backend and
`GIANTS_MISSION_REPLAY=owned-player-descent-inspection`. This follows the general
movement replay prefix through step 145, asserts its owned descent clip and checks
mesh upload before allowing capture. It stops before the known pending contact
branch at step 158. It does not validate that landing or the complete trajectory.

For the ordinary partial controller, `GIANTS_MISSION_REPLAY=campaign-descent-pose`
uses normal menu/mission admission, supplies prolonged thrust and boost, releases
thrust after step420 and captures only when the real selector chooses clip41.
It refuses after1600 steps if no such pose occurs. Run with a fresh isolated
`--user-data-root`, `--mecc-menu --offscreen --silent-capture --capture <private.png>`
and `GIANTS_AUDIO_MUTE=1`; leave the experimental owned backend unset. This is a
GPU observation with supplied commands, not held OS input or landing validation.
It does not enable the pose: ordinary right-mouse thrust/release already consumes
the same selector without this diagnostic. Keep capture/build identities private
and separate from downloadable-preview availability.

Set `GIANTS_MECC_WORLD_ROOT` to a user-supplied installation and use the isolated
target directory described above:

```powershell
cargo test --locked -p giants-game source_mecc_subjective_publishes_before_fire_and_retains_late_failure --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_mecc_deferred_primary_requires_post_and_retains_real_fire_failure --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_mecc_produced_camera_orders_post_fire_and_outer_publication --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_mecc_preworld_camera_prepares_or_retires_actual_display --target x86_64-pc-windows-gnu -- --ignored
```

The pre-world camera control uses the acquired shared mode policy, actual Session
owner/class identities and prepared resources for admission, inactivity and
re-entry. Current mode/force/profile words remain supplied; it does not establish
their startup writers, native world ordering or application input integration.

The other silent CPU controls check the Session-bound subjective resource and shared
reference publication, retained effects after failure, inhibited fire and stale
identities after cancellation. Its fire failures are explicit test providers;
it executes no original program, real shot, whole-world scheduler or audio device.
The second control executes the owned deferred primary/held/post/local-fire path,
including real Rust projectile/effect construction and an injected late sound
failure. Camera inputs and an empty positional sound bank are controlled; it
creates no window, original process, full mission or audio device.
The produced-camera variant calculates the inner view before placement/fire and
requires post completion before the outer publication. It exercises success,
no-shot and late sound failure using a controlled flat world and known startup
camera. It does not draw a subjective actor or enable main-driver owned firing.
The same source-data controls check completed-post model positions, normal/forced
cache reuse and rejection of skipped, stale, failed, foreign or cleared geometry.
They preserve the body's invalidated reference binding after virtual publication.
The same installed-data checks cover the normal subjective held matrix, unchanged
real binding/firing cache and rejection after shared reference replacement. They
execute no live held geometry, position/spatial finalization or graphics upload.

## Optional positional-impact birth check

With `GIANTS_MECC_WORLD_ROOT` and an isolated target directory, run:

```powershell
cargo test --locked -p giants-game source_positional_impact_retains_ordered_actors_and_late_failure_without_replay --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_positional_impact_ticks_owned_clocks_and_marks_only_after_stop --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_positional_impact_retires_only_after_tracked_release_and_rechecks_references --target x86_64-pc-windows-gnu -- --ignored
```

This silent source-resource control constructs actual owned state-78 actors,
checks publication before the required cue provider, shared RNG interleaving,
retained late failures, replay/foreign-session refusal and resource ownership.
The provider is explicit test code. It creates no window or audio device,
launches no original executable and does not admit the impact into the main world
scheduler. The second control executes the actual owned timed callback, descriptor
clocks/references and shared ANM epoch; it checks deferred marking after a required
test stop provider and retained late failure. Marked actors remain owned. Neither
of the first two controls performs live audio transport or common retirement.
The third checks actor-local core retirement after a required test release
provider, reference rechecks, preserved peers, reuse and late-failure quarantine.
It does not execute the enclosing global cleanup prepass or a real device release.
See OWNED_MECC_CONTACT.md.

## Optional owned impact damage boundary checks

With `GIANTS_MECC_WORLD_ROOT` and an isolated target directory, run:

```powershell
cargo test --locked -p giants-game source_mecc_impact --target x86_64-pc-windows-gnu -- --ignored --nocapture
```

The secondary control checks actual Session health before returned channel
publication, damage-before-contact precedence, real positional preparation and
retained late carried-service failure. The primary control supplies a falling
entry, executes its real physical/ANM/secondary prefix and retains health at the
required missing pain-voice boundary, without cooldown/FX RNG draws or replay.
No window, device, active effect actor or complete trajectory is exercised.
See OWNED_MECC_CONTACT.md for the separate native comparisons and open services.

The same command also runs two additional installed-data controls. The voice
publication control observes committed Session health and timers through explicit
cue callbacks, including late failures and stale/foreign owner refusal. The
primary voice control uses the real post-prefix shared countdown: supplied cues
complete one falling-entry frame and prepare one context; either cue failure
retains health and prevents replay. These are required-service CPU controls,
not an audio device, main-driver admission or a playable trajectory.

## Optional actual impact audio checks

The local Mecc damage-voice transport has a separate silent device control. With
the same user-supplied `GIANTS_MECC_WORLD_ROOT`, an actual audio device, an isolated
target directory and `GIANTS_AUDIO_MUTE=1`, run:

```powershell
cargo test --locked -p giants-app source_owned_mecc_damage_voice --target x86_64-pc-windows-gnu -- --ignored --nocapture --test-threads=1
```

It uses actual installed pain/shared PCM and typed class-2 root registrations;
health/timers are supplied to the acquired voice tail. Four damage-cue starts,
one jet start, unique reuse, distinct RNG owners, nonlocal/root refusal and lost
sink handling are checked on real muted sinks. Quarantine/release removes all
owned audio assets. This is not a complete player, primary/world trajectory,
original audio-device ABI or audible-fidelity test. No window is created. The
ordinary primary context/provider stays unbound pending its acquisition gates.

Set `GIANTS_MECC_WORLD_ROOT` to a user-supplied installation and isolate the Cargo
target as above. The positive control requires an actual audio device and explicit
muting; the negative control creates no audio device. Neither creates a window.

```powershell
$env:GIANTS_AUDIO_MUTE = '1'
cargo test --locked -p giants-app source_owned_impact_audio --target x86_64-pc-windows-gnu -- --ignored --nocapture --test-threads=1
```

This runs actual owned birth/callback/retirement with real muted ready sinks,
checks separate RNG, exact owner/sound stop, late sink loss and full audio-asset
release. The queued-without-device control refuses playback without audio draws
and retains the failed actor/context without replay. Local anchor/listener inputs
are supplied. These tests do not bind the main secondary impact reaction, execute
the global cleanup prepass or certify audible/native-device fidelity.

## Optional Delphi resource check

For the separate Delphi resource-preparation control, set `GIANTS_DELPHI_ROOT`
to a user-supplied installation and run:

```powershell
cargo test --locked -p giants-game source_delphi_start_and_resources_remain_separate_from_mecc --target x86_64-pc-windows-gnu -- --ignored
```

This reads one selected mission's marker/class/state/specification resources.
It creates no window or sound and does not execute a Delphi constructor,
controller, water behavior or mission admission. Game data and private outputs
must stay outside Git. Keep a separate Cargo target for this worktree.

## Optional cold Delphi special check

The acquired Delphi cold special phase has a separate silent source-data control,
using the same `GIANTS_DELPHI_ROOT` installation:

```powershell
cargo test --locked -p giants-game source_delphi_special_group_owns_references_and_refuses_replay --target x86_64-pc-windows-gnu -- --ignored
```

It constructs the owned copy/held-object group, checks reference ownership,
special-only versus cold-player fields, owned initial physics, replay/failure
guards, rejected invalid frames and registry clearing. It executes no original process,
window or audio and does not admit a live Delphi controller. See OWNED_DELPHI.md.

## Optional owned Delphi physical composition check

With `GIANTS_DELPHI_ROOT` set to the compatible installation, the bounded common
mission alpha consumer has an installed resource check:

```powershell
cargo test --locked -p giants-app source_delphi_splash_vertex_alpha_ --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

This uses the actual splash model and checks vertex-reference alpha order,
additive material admission, replacement of owned mesh attributes and removal.
It supplies completed alpha and does not exercise a GPU, ordinary splash birth,
world callback timing or sound transport. With compatible external metadata in
`GIANTS_DELPHI_EXECUTABLE`, run the connected source-start jump/splash/gradient/
expiry and live-effect cancellation/fresh-entry controls with:

```powershell
cargo test --locked -p giants-app source_delphi_fast_water_ --target x86_64-pc-windows-gnu -- --ignored --test-threads=1
```

These supply only commands/time after actual source entry. The common renderer
receives canonical SKN/ANM positions and vertical alpha; no GPU or OS input is
proved. The rendered command probe also accepts
`GIANTS_DELPHI_WATER_CAPTURE=splash` (jump and ten source-visible splash samples)
or `splash-shore` (same jump through the first physical dry return), with
`GIANTS_DELPHI_WATER_PROBE=1`. For two rendered live-effect menu cancellation/
fresh-entry cycles use `splash`, `GIANTS_DELPHI_SPLASH_CYCLES=2`,
`GIANTS_MISSION_REPLAY=showcase-delphi-body`, the actual Rstory1 mission0 request,
opening skip probe and `--offscreen --silent-capture --muted-transport` with
`GIANTS_AUDIO_MUTE=1`. This diagnostic requires a real live particle draw owner
and started actor voice before each cancellation, then actual common cleanup and
fresh entry. It checks asset-store removal receipts and returns to the real menu;
it supplies no pose, contact, mission completion or successful readiness event.
Keep supplied commands/menu requests separate from manual input, general GPU
memory reclamation and complete mission/fidelity claims.

For the owned ordinary Delphi physical/jump/ANM/history composition, with the same
`GIANTS_DELPHI_ROOT` and isolated target, run:

```powershell
cargo test --locked -p giants-game source_delphi_physical_owns_motion_shares_events_and_quarantines_failure --target x86_64-pc-windows-gnu -- --ignored
```

This silent CPU control checks seven owners, persistent motion/contact/jump,
shared class events, physical/locomotion/controlled/authored-camera profiles using external
clip definitions, separate look state, body roll settling, paused terrain exclusion, late secondary
and invalid-rotation quarantine, profile refusal and cleanup. It creates no window or audio device
and does not execute the complete Delphi primary/secondary or live controls.

The same control also samples real owned camera references and checks Delphi's
standalone and entered camera callbacks: retained/reset views, inactive inputs,
foreign targets, rejected profiles and failure quarantine. It verifies that a late
rotation failure retains completed camera effects and prevents their replay. It does not acknowledge camera rendering
or production full-primary scheduling. It also performs 64 ordinary third-person
camera updates from the completed controlled actor, using a supplied synthetic
profile and flat/no-hit providers. Future frames and other profiles refuse before
querying those providers. This is separate from the external immutable profile
reader and from production camera dispatch. A further 64 ordinary view updates
select both external profiles and compose lens/projection/pose, binding actual
owned kind/fields. Lens controls, viewport/depth and world data remain supplied;
future-frame/profile refusals happen before camera-state/provider consumption.
Private native comparisons retain their
separate arithmetic and test-driver scope in [OWNED_DELPHI.md](OWNED_DELPHI.md).

The fifth owner uses the acquired dry post-physical profile for 64 updates,
including paused timing/input cleanup. A required supplied positional-stop
provider records cues; it does not play audio. Wrong frozen entries refuse before
providers or epoch changes. A late secondary refusal retains completed physical /
ANM/history/post effects and quarantines retry. Full primary/other callbacks,
active sound transport, mission admission and fidelity remain unverified.

The sixth owner adds 64 dry passive reserve-profile updates, including supplied
recharge inhibition. Wrong entries refuse before provider/epoch consumption;
late secondary failure retains completed reserve timing/clearing and quarantines
retry. Active turbo, immersion and required movement/splash/nonempty-retirement
services remain unprepared. Native scalar and callback-prefix comparisons retain
separate supplied boundaries; neither this control nor those CPU comparisons
execute live Delphi gameplay.

The seventh owner adds four readiness-off movement requests during its
64 item/absent-auxiliary-tail updates after reserve and
checks retention of completed timing/history/ANM when a nonempty auxiliary
resource is injected. Retry preserves both payload and epoch. The actual common
actor list is scanned using acquired hidden/state/owner gates; eligible target
services remain refusals. This control supplies offline mode context and does not
execute active item/spell services, network transport or live Delphi gameplay.

The seventh owner also publishes 64 acquired debug held caches and target rays.
It keeps constructor reference storage unevaluated, checks replay/future refusal,
stale held position, replaced references and failed-parent rejection. These use
actual owned fields/bindings/reference buffers; the supplied normalization threshold
is a test input. Whole-world order, point/candidate selection and live Delphi
controls are not certified by this source-data check.

The locomotion profile reads the original executable's data as an external asset.
Set `GIANTS_DELPHI_EXECUTABLE` for a separate configurable metadata file; otherwise
this source-data control reads `Giants.exe` inside `GIANTS_DELPHI_ROOT`. The file
is never launched. Delphi currently accepts two acquired PE data layouts; other
variants refuse explicitly. These checks do not establish execution parity across
all native builds.

## Optional cold Kabuto resource check

For the cold Kabuto constructor/resource control, set `GIANTS_KABUTO_ROOT` to a
user-supplied installation and run:

```powershell
cargo test --locked -p giants-game source_cold_kabuto_keeps_player_setup_separate_and_refuses_unacquired_profiles --target x86_64-pc-windows-gnu -- --ignored
```

This reads the selected mission, constructs ordinary owned actors and checks
resource release, refused profiles and the cold player-field initializer without
a window or sound. It does not execute live type changing, camera completion,
movement or growth. See OWNED_KABUTO.md.

For the separate cold auxiliary constructor/reset control, use the same data
variable and isolated target:

```powershell
cargo test --locked -p giants-game source_kabuto_auxiliaries_construct_declared_states_then_clear_empty_effects --target x86_64-pc-windows-gnu -- --ignored
```

This checks the declared effect-state lifecycle, typed resource ownership,
refused nonempty/mask profiles and release without a window or sound. It does
not bind the auxiliaries to the player, tick them or admit a mission.

For the atomic cold group composition/refusal/re-entry control, use:

```powershell
cargo test --locked -p giants-game source_kabuto_group_composes_fields_links_and_physics_atomically --target x86_64-pc-windows-gnu -- --ignored
```

It uses `GIANTS_KABUTO_ROOT` and creates no window or sound. The extended control
also reads `GIANTS_KABUTO_EXECUTABLE`, defaulting to `Giants.exe` in that supplied
installation, to prepare optional cold animation definitions from a supported
PE data layout. It never launches that executable. Unknown layouts refuse; no
archive fallback or bundled original table is used. It checks cache/specification
ownership and release. Process/world cache-reset scheduling, material, registration
and camera services remain unacknowledged; no mission is admitted by this control.

The group control also prepares the optional normal-cold procedural CPU texture,
checks its shared RNG phase, warm reuse, group ownership and release. It does not
upload that image, infer GPU alpha/blending, or acknowledge a material binding.
It now also checks the registered cold path: actor/registry/RNG rollback on a late
foreign-ticket failure, same-ticket foreign-scope cleanup refusal, deferred marks,
unchanged ordered lists, last-material retirement and clean regeneration after
clear/re-entry. This is the custom callback phase, not common actor retirement.

For the bounded owned input/orientation and force-to-position prefix:

```powershell
cargo test --locked -p giants-game source_kabuto_motion_prefix_owns_fields_and_retains_pending_primary --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_kabuto_classification --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_kabuto_object_contacts --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_kabuto_model_motion --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_kabuto_animation_gravity --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-game source_kabuto_control_force --target x86_64-pc-windows-gnu -- --ignored
```

This uses the same `GIANTS_KABUTO_ROOT`, real cold resources, actual common
history and retained prefix state. Optional `GIANTS_KABUTO_MOTION_CONTROLS` /
`GIANTS_KABUTO_MOTION_RECEIPT` paths select private controls and receipts; neither
belongs in Git. Incoming commands/forces/preferences are supplied. It refuses
foreign factories, bad time and repeated/unfinished phases; it cannot acknowledge
the remaining contacts/control forces or start a second primary frame. No window,
audio device, world scheduler or gameplay admission is created.

For factory-bound target decisions and size pursuit composed with the following
auxiliary selection:

```powershell
cargo test --locked -p giants-game source_kabuto_growth_composes_size_and_auxiliary_without_admitting_gameplay --target x86_64-pc-windows-gnu -- --ignored
```

This silent control uses `GIANTS_KABUTO_ROOT`, traverses sizes and checks factory
ownership, failed-input rollback, retained gates and clear. Optional private
`GIANTS_KABUTO_GROWTH_CONTROLS` / `GIANTS_KABUTO_GROWTH_RECEIPT` paths replay the
acquired independent or successive-state source profiles. Neither the inputs
nor receipts belong in Git. `GIANTS_KABUTO_GROWTH_DECISION_CONTROLS` selects the
state-decision composition instead of supplying the resulting target. Poses, root
identity and the threshold remain supplied; this does not establish its producer,
feeding, world collision-cache updates or live gameplay. The default control also
checks the state-bound threshold/target decision, ordered sound request, foreign-
factory refusal and refusal after clear.

For second-auxiliary selection from actual owned resources and actor lists:

```powershell
cargo test --locked -p giants-game source_kabuto_auxiliary_animation_binds_owned_fields_and_refuses_stale_inputs --target x86_64-pc-windows-gnu -- --ignored
```

The control checks channel publication, unchanged payload/lists/ownership,
unsampled references, invalid-input rollback, foreign/stale identities and clear.
Private source-resource controls/receipts may use `GIANTS_KABUTO_AUXILIARY_CONTROLS`
and `GIANTS_KABUTO_AUXILIARY_RECEIPT`. Keep those inputs and outputs outside Git.
This is selection over supplied preceding poses/root identity, not world-pose
production, ANM advancement or a playable Kabuto controller.

For the owned geometry-transition composition, with that same supplied root:

```powershell
cargo test --locked -p giants-game source_kabuto_transition_preserves_order_and_quarantines_partial_failure --target x86_64-pc-windows-gnu -- --ignored
```

This silent installed-data control exercises successful create/mark and shared
ANM/reference publication, then an injected sound-provider failure and refusal
to replay. Pending initializer gates remain. Optional private control/receipt
paths can be supplied through `GIANTS_KABUTO_TRANSITION_CONTROLS` and
`GIANTS_KABUTO_TRANSITION_RECEIPT`; neither control inputs nor receipts belong in
Git. This test does not admit a player or verify actual audio/rendering.

For separately prepared dynamic auxiliary ownership, with the same supplied root:

```powershell
cargo test --locked -p giants-game source_kabuto_extra_owns_binding_refuses_replay_and_marks_without_retirement --target x86_64-pc-windows-gnu -- --ignored
```

This checks actual class/specification preparation, the selected template-clock
query from owned channels/resources, parent/reference binding,
foreign and replay refusal, active-extra cleanup refusal, deferred marking,
second construction and Session clear. Marked actors remain owned/listed.
It creates no window or sound, launches no original executable and admits no
live Kabuto controller. Active-extra teardown and full transition scheduling
remain unverified.

For cumulative animation-cache reset/rebind and retained node-owner checks, use
the same two input variables and isolated target:

```powershell
cargo test --locked -p giants-game source_kabuto_cache_retains_bounds_and_node_owners_across_reset --target x86_64-pc-windows-gnu -- --ignored
```

This uses supplied data plus deliberate timeline/absent-slot variations in owned
memory. It checks warm reuse, retained bounds, source identity, failed refresh
and release without launching the original executable, a window or audio. It
does not execute the full world teardown or acknowledge runtime admission.

## Optional canonical timed-effect ownership check

With `GIANTS_FLICK_ROOT` set to the user-supplied installation and an isolated
GNU target, run:

```powershell
cargo test --locked -p giants-game source_timed_session_preserves_canonical_state_and_quarantines_services --target x86_64-pc-windows-gnu -- --ignored
```

This CPU-only source check observes actual Session state at a required retirement
service, creates the real child context, retains late failures, refuses recursive
and foreign calls, and checks clear/re-entry. Parent motion and time are supplied;
no window, audio service, original executable or live world admission is created.
Optional `GIANTS_FLICK_TIMED_PARENT_CONTROLS` selects the private retained
parent/child rows; positive and zero-delta variants are separate runs. The control
now checks detached canonical physical writes and affine invalidation/publication
as well; velocity/history and initial detached ordinary preparation remain supplied.
Keep those inputs and detailed receipts private. Passing is not film fidelity.

## Optional silent runtime lifecycle check

After building a preview, supply your own installation and a fresh private output:

```powershell
python -m tools.runtime_smoke --executable .local/build/giants-rs.exe --receipt .local/build/build-receipt.json --data-root 'D:/Games/Giants' --output .local/runtime-smoke-NEW
```

This launches two offscreen GPU processes without a window or audio device. Each
performs three development Mecc launches; one returns to the menu three times,
the other finishes in the third development session after two returns. The runner
checks exit status, fresh health/projectile markers, owned-entity cleanup markers,
endpoint and capture completion. A timeout (default 120 seconds per process) or a
missing checkpoint fails the run. The executable must match its build receipt.

Profiles, logs, captures and their checksums remain in the output directory; keep
them private and outside the original installation. They must never enter Git or
release assets. This optional check requires real game data and a GPU and is not
part of synthetic CI. A passing report does not validate manual input, campaign
mission loading, total memory reclamation, pixel fidelity or distribution rights.

Before extraction, run `python -m tools.verify_preview PATH_TO_DRAFT.zip` with its
adjacent `.zip.sha256` file. This checks package integrity and consistent draft/public review
state; it does not run the executable or confer legal clearance. See
docs/RELEASES.md for the complete local packaging sequence with the project license.

## Optional silent cinematic ownership check

```powershell
python -m tools.cinematic_smoke --executable .local/build/giants-rs.exe --receipt .local/build/build-receipt.json --data-root 'D:/Games/Giants' --output .local/cinematic-smoke-NEW --world Story1 --mission 0
```

This uses the integrated menu's selected-mission request and cancellation services
three times. It disables the audio device, creates no window and injects no input.
The runner checks distinct text-owner tickets, releases and a final menu capture;
its receipt must match the GNU executable. Mission indices are zero-based.
The device-disabled profile retains prepared audio assets for ownership checks
and queues no master/voice players. Its retirement receipts must confirm zero
players for all three tickets; a startup audio flag alone is insufficient.
Keep logs, profiles and captures private and separate from the installation.

Add `--persistent-cancel` on a mission with a bounded persistent opening effect
to wait for an actual owned object to advance twice before calling the same
cancellation service. This is an observation gate, not an effect duration or
native scheduling claim. The runner requires three distinct owner tickets and
matching object/context release receipts after each cancellation. It still
injects no input and does not validate interactive skipping. This mode is
separate from `--full` natural transport.

For an active-effect capture from the real menu/mission path, set
`GIANTS_MISSION_REPLAY=showcase-persistent`, `GIANTS_SHOWCASE_WORLD` and
`GIANTS_SHOWCASE_MISSION`, then launch with a private `--user-data-root`,
`--mecc-menu --offscreen --silent-capture --capture <private.png>`.
Optional `GIANTS_PERSISTENT_SAMPLE_SEQUENCE` selects an actual director identifier
in that mission chain. `GIANTS_PERSISTENT_SAMPLE_COMPLETION=1` requests the
existing `CompletionReplay` intent used by the menu's completion replay; it does
not complete objectives, acknowledge a win or reconstruct native replay state.
With an explicit sequence, optional `GIANTS_PERSISTENT_SAMPLE_MIN_TICK` supplies
a nonnegative i32 observation bound. Playback must reach that actual tick in the
selected director and evaluate its command cursor through that tick before the
observer may suspend for capture. The effects consumer must have processed the
same revision, and every live persistent object must have advanced twice. An
older object cannot acknowledge a newly dispatched peer. It does not seek,
set the clock or override an effect's lifetime. An unreachable bound produces no
sample acknowledgement. A reached tick alone does not prove native image phase.
The observer waits for an actual Session-owned persistent
effect to advance twice, records the reached director/tick and suspends that
playback for GPU capture. It creates no effect or input and sends no readiness
acknowledgement. Missing effects/sequences do not acknowledge a sample. This is
an inspection tool; frames still need source/phase attribution and comparison.

The sampled frame count is not proof of audio-clock progression, full playback,
visible-subtitle atlas cleanup, natural ending, skip input or gameplay admission.
Interactive verification remains explicitly pending during background-only work.

For natural-ending transport and second-entry checks, use the explicit muted
transport mode (real audio sinks, zero volume before creation):

```powershell
python -m tools.cinematic_smoke --executable .local/build/giants-rs.exe --receipt .local/build/build-receipt.json --data-root 'D:/Games/Giants' --output .local/cinematic-full-NEW --world Story4 --mission 0 --full --require-text
```

This performs two complete selected-opening cycles, waits for the source terminal
and drained voices, observes the real post-film endpoint, returns to the menu and
re-enters. It does not press keys or mouse buttons. The runner compares declared
director/voice/sync counts with observed terminals and sinks, requires zero sink
volumes, and rejects an unverified local audio tail. A voice may be observed empty
at retirement if it finished after that frame's audio update; a missing or active
sink cannot count as a finished voice. `--require-text` additionally requires
nonempty glyph pools and atlas release on both entries. Omit it for sources with
no text. The default full-run timeout is 1800 seconds; a timeout fails the check.
Passing this check establishes transport/lifecycle observations for the selected
opening only. It does not establish native cadence, audio mixing, skip gestures,
mission rules, other sources or visual fidelity. Preserve all outputs privately.

## CPU-only whole-corpus cinematic inventory

Use a private world/sequence TSV (one declaration per line, no header), a fresh
private output directory and a receipt-bound build. The manifest must cover the
installation's FLK directory exactly; the default expected count is 545.

```powershell
python -m tools.cinematic_inventory --executable .local/build/giants-rs.exe --receipt .local/build/build-receipt.json --data-root 'D:/Games/Giants' --cases .local/world-sequence.tsv --output .local/cinematic-inventory-NEW
```

This calls the real CPU scene preparers before creating an App, GPU, window or
audio service. It inventories all source commands, declared stream file presence,
main mission FX binding and final-consumer diagnostics. Specialized ownership
routes are not counted as missing geometry; identical repeated preparation
messages are deduplicated within each source. A truncated or incomplete run is
rejected. `sources.tsv`, `inventory.json`, the HTML report and raw logs remain
private. The separate `public-summary.json` contains only fixed cause labels,
aggregate counts and build identity; review that projection before publishing it.

Priorities put preparation barriers first, then order common causes by distinct
affected sources within each level. Diagnostic units overlap and are not counts
of missing rendered objects. A clean preparation result leaves visual quality,
native timing, whole-session playback and full audio/subtitle parity unverified.
This tool changes no cinematic behavior and does not require another gameplay
preview merely to publish an inventory summary.

The inventory distinguishes final ownership from preparation logs: specialized
attachment routes and admitted terminator-only FX are not missing geometry.
Strict-profile rejection is a review item when preview consumers prepare the
source. FLK and MDV opcode spaces are distinct; music commands inside MDV are
outside this batch's scope. Detailed output remains private, including cases with
no reported gap; all complete-scene fidelity fields remain unverified.

## Completion cinematic inspection

In the main menu choose **Preview tools → Completion cinematics**, then a world
and one of its source-declared completion entries. Choices retain their original
mission slot, even when the filtered list is shorter. The normal mission loader
prepares the declared film; no startup-name alias or slot-zero fallback is used.
Escape or double-click skips the film into the partial free-camera preview;
Escape returns to the list. A natural ending uses that same preview boundary.
This route does not mark campaign victory, restore original live replay state or
admit gameplay. Original data is read-only; preview unlock uses a dedicated profile.

The optional Kabuto classification controls bind the completed motion prefix to
source-backed physical fields, resolved radius bounds and the affine cache. They
supply prepared geometry/peer and terrain services, check late-failure quarantine,
and retain all initializer gates. They do not enable live world admission or a
second primary frame. Private native control inputs/receipts stay under ignored
local output and are not required by the portable synthetic suite.

The additional-contact source checks consume the real classified owner and raw
preceding reference buffers, test ordered Session action effects, and refuse
reentry/foreign/stale identities. They retain all initializer/history gates.
Prepared scene/action providers and private supplied-boundary PC controls are
separate from live world/ANM production, actual action execution and playability.


## Optional owned Kabuto resource-phase check

With `GIANTS_KABUTO_ROOT` and the isolated target described above:

```powershell
cargo test --locked -p giants-game source_kabuto_resources_publish_before_services_and_preserve_primary --target x86_64-pc-windows-gnu -- --ignored
```

This silent CPU control runs the actual owned cold/history/motion/contact/model/
ANM/gravity/control-force pipeline before the new guard/resource phase. It checks
current descriptor/damage/clock binding, real Session prefix publication and
provider mutations, retained late failures, missing lifecycle, cancellation and
replay refusal. Sound/network entry providers are explicit test code; it opens
no window, executes no device backend and enables no live mission controls.

The same control then exercises the read-only reference query against actual
Session masks, list membership and parent/category metadata. Its ordinary target,
declared visibility/category context, ray and analytic bounds are test inputs;
they do not establish current world bounds, target publication or live selection.
Foreign factories, stale frames and missing eligible bounds refuse explicitly.
It also composes actual owned size parameters with the acquired ray producer and
that guarded query. Mode/reference presence and analytic viewport remain supplied;
the check does not establish a live camera, target lifetime or primary completion.

## Optional Mecc damage-smoke preparation control

With `GIANTS_MECC_WORLD_ROOT` and an isolated GNU target directory, run:

```powershell
cargo test --locked -p giants-game source_mecc_damage_smoke --target x86_64-pc-windows-gnu -- --ignored --nocapture
```

This silent source-resource control checks all three prepared smoke levels,
reuse/recreation, actual context release and refusal/late-failure ownership.
Damage and the display-reset decision are supplied. It performs no active effect
update, original-process launch, window or audio; the full primary remains guarded.
See [OWNED_MECC_CONTACT.md](OWNED_MECC_CONTACT.md).

## Optional wounded Mecc primary controls

With `GIANTS_MECC_WORLD_ROOT` and the isolated target directory:

```powershell
cargo test --locked -p giants-game source_mecc_wounded_primary --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-game source_mecc_impact_primary_voice --target x86_64-pc-windows-gnu -- --ignored --nocapture
```

The first command checks persistent prepared smoke during 384 supplied command
frames, owner/frame binding, cancellation and late-failure quarantine. The second
also checks the next wounded frame after an actual owned falling-entry impact
with required supplied cues. Floor, clocks, wounds/display snapshots and cue
providers remain controlled inputs. No active effect, device or normal mission
input is exercised. An optional `GIANTS_MECC_PRIMARY_RECEIPT` path writes a fresh
private normalized-state receipt; it must stay outside tracked/public artifacts.
See [OWNED_MECC_CONTACT.md](OWNED_MECC_CONTACT.md) for native comparison scope.

For the separate pre-wrapper constructor/list comparison, supply the private
`GIANTS_FLICK_TIMED_REGISTRATION_CONTROLS` and the same installed-data root:

```powershell
cargo test --locked --workspace native_timed_positioned_constructor_keeps_registration_order --target x86_64-pc-windows-gnu -- --ignored
```

This replays eight controlled class-personality cases against actual constructor
registration, including six that differ after wrapper stores. Installed files
are unchanged; this check does not admit native stock or a live world actor.

The `source_herd_frame` controls compose actual owned herd/marker fallback and
Vimp callbacks through the mutable common-list walker with supplied flat ground,
clock, control identity, quiet signals and empty collision/platform cohorts.
They retain same-step births, shared ANM epochs, affine publication, cancellation,
late environment writes and failure quarantine. They enable no live mission AI.

The `source_vimp_threat` controls invoke isolated consideration on owned Vimps
with supplied noise. They check remembered timestamps, unsupported linked state,
invocation ownership and retained writes/quarantine after a late finite-profile
failure. Response, actual world-noise production and primary admission stay open.


## Optional owned Mecc smoke callback check

With `GIANTS_MECC_WORLD_ROOT` and an isolated Cargo target, run:

```powershell
cargo test --locked -p giants-game source_mecc_smoke --target x86_64-pc-windows-gnu -- --ignored
```

This silent installed-resource check advances the real owned emitter, prepares
its deferred child program in the originating pool and checks strict-zero timing,
first-call delay, retained guide-failure prefixes, quarantine and bounded cleanup
after owned callbacks. The guide supplies an explicit world affine and the frame
supplies actor-local time. It exercises no active particle or renderer. See
[OWNED_MECC_CONTACT.md](OWNED_MECC_CONTACT.md#owned-emitter-callback--10-november-2026).

The same filter now checks canonical child activation after the separate null pass,
actual active draws and context retirement, first-call ANM and retained failure at
the required velocity/physical service. All three installed smoke child profiles
are checked. No moving particle or rendered smoke is implied.

The owned Mecc smoke filter also executes the concrete Session motion/gravity
adapter through finite expiry, checks its independently required physical clock
and retained launch/service failure, and rejects replay. It supplies no populated
terrain or renderer. The actor remains allocated after being marked dead.


For the silent expired-child destruction control, use the same installation and
isolated target:

```powershell
cargo test --locked -p giants-game source_mecc_expired_smoke --target x86_64-pc-windows-gnu -- --ignored
```

It verifies actual weak instance-owner release, peer and newer-context retention,
canonical count/list retirement and cleanup-phase/optional-service refusals. It
neither renders particles nor supplies a common-world cleanup schedule.


For source-backed canonical smoke draw packets and the App consumer's CPU asset
lifecycle, set `GIANTS_MECC_WORLD_ROOT` and `GIANTS_MISSION_OWNED_ROOT` to the same
user-supplied installation, keep the isolated target and run:

```powershell
cargo test --locked -p giants-game source_mecc_smoke_draw --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-app source_owned_smoke_draws --target x86_64-pc-windows-gnu -- --ignored
```

These silent controls check identity/admission, current source vertices/alpha,
no draw-driven simulation, actor expiry and Bevy mesh/material/image/buffer/entity
retirement. They create no graphics device and do not verify rendered pixels or
ordinary gameplay birth. The normal mission consumer creates no particles itself.

With the same `GIANTS_MECC_WORLD_ROOT`, the silent source-backed pistol action
composition runs through the actual owned wield factory:

```powershell
cargo test --locked -p giants-game source_mecc_pistol_draw --target x86_64-pc-windows-gnu -- --ignored
```

The group checks supplied-window hand replacement and peer preservation, plus
160-frame complete grounded primaries using actual ANM callbacks. The neutral
case reaches draw completion; the movement case interrupts it. A missing-material
control preserves completed state and refuses replay. Floor, commands, clocks and
empty populations remain supplied; no graphics device is created.

The optional `GIANTS_MECC_DRAW_RECEIPT` records selected Rust words for private
comparison. Use a fresh path under ignored `.local` and run only one of
`source_mecc_pistol_draw_interleaves` or `source_mecc_pistol_draw_interruption`
per receipt. These artifacts must stay private.

With the same installation and isolated target, the silent ordinary-idle control
executes 512 complete grounded primaries through actual ANM and owned services:

```powershell
cargo test --locked -p giants-game source_mecc_idle_primary --target x86_64-pc-windows-gnu -- --ignored
```

Its default supplied seed reaches an idle variant and returns to idle. Optional
`GIANTS_MECC_IDLE_SEED` selects another supplied 32-bit CRT seed; it does not
reconstruct native global startup. `GIANTS_MECC_DRAW_RECEIPT` can write a fresh
private selected-word receipt for this single test. Keep the floor, clock,
empty populations and nongraphical scope distinct from ordinary gameplay.

With the same explicit Kabuto root/executable, `source_kabuto_action_gate_`
continues 512 independent installed contexts through the retained-slot gate and
509 eligible actual animation commits. It keeps the three held-reference exits
separate and refuses foreign/replayed or non-commit requests. Optional private
`GIANTS_KABUTO_GATE_INPUTS` / `GIANTS_KABUTO_GATE_RECEIPT` export the selector/gate
projection; `GIANTS_KABUTO_RESOLVED_COMMIT_INPUTS` /
`GIANTS_KABUTO_RESOLVED_COMMIT_RECEIPT` export eligible animation contexts. All
paths must be absolute. No window or audio device is created. This does not
complete primary/history/initialization or validate live gameplay.

For the effect-free wounded primary, use the same installed Mecc root:

```powershell
cargo test --locked -p giants-game source_mecc_effect_free_wounded --target x86_64-pc-windows-gnu -- --ignored
```

This silent 512-frame control introduces supplied light damage, retains actual
health and an empty smoke binding, and needs no fabricated display snapshot.
An optional fresh private `GIANTS_MECC_DRAW_RECEIPT` includes the extra health and
smoke words for this test; do not share a receipt path with another control.

The App `source_owned_mecc_runtime_terrain_and_presentation` and
`source_owned_mecc_jet_with_reserved_zero_pcm_device` controls accept test-only
`GIANTS_MECC_RUNTIME_FRAMES` (128 through 4096, default 128),
`GIANTS_MECC_RUNTIME_THRUST_UNTIL` (default 48) and
`GIANTS_MECC_RUNTIME_BOOST_UNTIL` (default 33). Device thrust starts at frame 16
and boost at 32; endpoints are exclusive and must fit the frame limit.
Set `GIANTS_AUDIO_MUTE=1` for the zero-PCM device control. The baseline 512-frame
profile passes. Prolonged thrust/boost still reaches an unbound impact provider;
these knobs describe supplied diagnostic inputs, not new gameplay options.

## Combined graphical owned-inspection acceptance — preview .8

The receipt-bound .8 executable also runs the internal
`owned-player-inspection-cycles` replay through three 128-frame GPU cycles with
actual cleanup. The explicit owned backend and supplied replay commands remain
diagnostic inputs. A separate `owned-player-inspection` run with the reserved
backend exercises jet lift/fuel through 128 frames and captures active thrust at
supported step 36. Real `--muted-transport` installs the audio plugin at zero
master volume and requires the existing offscreen/silent/menu and
`GIANTS_AUDIO_MUTE=1` guards. Device-free silent capture still rejects reserved
owned audio. Use fresh private profiles/capture paths and await the GUI-subsystem
child as described above. These checks do not certify manual input, ordinary
world admission, native clocks or visual/audio fidelity. The render consumer
accepts a genuinely missing held pose during draw; stale present poses still fail.


With the same explicit Kabuto root/executable, `source_kabuto_primary_tail_`
runs three silent installed controls after the actual owned resource/action/
selection/ANM composition. They check typed links, generic marking, shared
reference-camera sampling, recorded world entries and retained error/removal
boundaries. The success control reports 509 admitted component contexts and
three refused held routes, not completed gameplay frames. Camera/UI/audio/rate/
transport rendering or delivery and link event producers remain unvalidated.

The shared completion-countdown phase uses synthetic tests without game data:

```powershell
cargo test --locked -p giants-game mission_completion_countdown --target x86_64-pc-windows-gnu
```

These cover temporary suppression ownership, wide expiry versus stored rounding
and retained stores after a failed second clock query. The service takes actual
caller-owned state and clock callbacks; it supplies neither mission admission
nor the following progression phase. Native comparison inputs remain private.

The same `mission_completion_countdown` synthetic filter also covers ordered
admission: precheck before later gates, record replacement/rereads and retained
markers after callback failure. The `admission::Services` methods are required
providers; the precheck is not a one-time initializer. Snapshot production,
actual callback/clock backends and common runtime ownership remain explicit
prerequisites; continuation orchestration is acquired separately below.

The same `mission_completion_countdown` filter includes continuation failure
controls: message-marker retention, post-message replacement increment and
post-resolution queue failure. `continuation::Services` requires actual storage,
text identities, UI/music/save/load/event/countdown-start providers. No method
has a default successful implementation; missing providers must remain errors.
The acquired caller return is separate from mission completion or live admission.

## Optional Kabuto initial-body inspection

This is an intermediate renderer dependency, not playable Kabuto. A compatible
user-supplied Kstory1 installation is required. The ignored App control
`source_kabuto_menu_entry_constructs_owned_group_and_reenters` uses
`GIANTS_KABUTO_ROOT`; it checks the actual menu request/common constructor,
current-channel body preparation, four pending initializers and cleanup/re-entry.

For private GPU inspection set `GIANTS_MISSION_REPLAY=showcase-kabuto-body`,
`GIANTS_SHOWCASE_WORLD=Kstory1` and `GIANTS_SHOWCASE_MISSION=0`. Launch an awaited,
receipt-bound common executable with `--mecc-menu`, your `--data-root`, a fresh
`--user-data-root`, and `--offscreen --silent-capture --capture` to a fresh private
PNG. This explicitly activates the existing environment inspection camera and
suspends opening playback without emitting mission readiness. The body is an
initial snapshot; native camera/projection, live ANM, input and ordinary startup
remain unverified. Inspect the actual image: GPU preparation and a successful PNG
write alone do not prove body visibility or correct framing.

## Optional Delphi initial-body inspection

This is an initial body snapshot, not playable Delphi. The installed App control
`source_delphi_menu_entry_constructs_declared_group_and_retains_player_role` uses
`GIANTS_DELPHI_ROOT` and checks body ownership, untouched cold caches, retirement
and a second ticket. The shared renderer preserves known absence of normals and
uses its existing no-normal route; normal-declaring preparation errors still fail.

For private GPU inspection use `GIANTS_MISSION_REPLAY=showcase-delphi-body`,
`GIANTS_SHOWCASE_WORLD=Rstory1` and `GIANTS_SHOWCASE_MISSION=0`. Run an awaited,
receipt-bound common executable with `--mecc-menu`, your `--data-root`, a fresh
`--user-data-root`, and `--offscreen --silent-capture --capture` to a fresh private
PNG. This diagnostic suspends opening playback and uses the declared-start
inspection camera. It acknowledges no projection reset, normal input, live ANM,
held/copy placement or gameplay readiness. Inspect the actual image separately
from pipeline completion. The source-backed menu request uses a test preview
profile; it does not prove ordinary campaign unlocks.

With `GIANTS_DELPHI_ROOT` and an explicit `GIANTS_DELPHI_EXECUTABLE`, run
`cargo test --locked -p giants-game source_delphi_projection_checkpoint --target x86_64-pc-windows-gnu -- --ignored`
for ordered cold activation. It uses actual resources and external camera
coefficients with supplied mode/current-owner inputs and a projection-request
sink. It checks unchanged pre-projection history, later history/children/animation,
retained projection failure and retained late special failure. No App device,
startup, real input or native exception equivalence is established.

### Kabuto owned camera-header control

With a user-supplied installation in `GIANTS_KABUTO_ROOT` and a compatible inspected
PC executable in `GIANTS_KABUTO_EXECUTABLE`, run:

```powershell
cargo test --locked -p giants-game --target x86_64-pc-windows-gnu source_kabuto_camera_command_updates_exact_owned_look_angle -- --ignored
```

This is a silent CPU control of actual constructed-owner storage, external cold
camera words, current profiles and the projection kernel. It checks owner
isolation, retained effects on failure and retirement. Loader-image state does
not establish actual mission-entry/warm state, device publication or gameplay.


### Explicit Kabuto profile-camera inspection

This source diagnostic is not ordinary Kabuto gameplay and is not in previews .9 or .10.
With a compatible user-supplied PC executable selected by
`GIANTS_KABUTO_EXECUTABLE`, set:

```powershell
$env:GIANTS_MISSION_REPLAY = "showcase-kabuto-camera"
$env:GIANTS_SHOWCASE_WORLD = "Kstory1"
$env:GIANTS_SHOWCASE_MISSION = "0"
# GIANTS_KABUTO_EXECUTABLE must name the compatible executable from your installation.
```

Run the built application with `--data-root` pointing to your game folder,
`--mecc-menu`, a fresh `--user-data-root`, `--offscreen --silent-capture` and a
`--capture` PNG path. The actual menu request/spawn and mode-1 service supply the
owner/profile/look angle/size inputs. The shared renderer consumes the unclipped
position and projection kernels. Floor/chase/walls, actual startup/warm ordering,
live ANM/controls, placement fidelity and initializer admission are excluded.

The silent CPU lifetime control requires the same installation/executable:

```powershell
cargo test --locked -p giants-app --target x86_64-pc-windows-gnu source_kabuto_inspection_camera_uses_owned_mode_profile_and_reenters -- --ignored
```

### First-living component controls (included in preview .11.2)

With a user-supplied installation selected by `GIANTS_NPC_ROOT`, run:

```powershell
cargo test --locked -p giants-game --target x86_64-pc-windows-gnu source_vimp_living_noise_cycles_consume_common_frames_and_effects -- --ignored --nocapture
cargo test --locked -p giants-app --target x86_64-pc-windows-gnu source_normal_vimp_component_uses_player_clock_noise_and_reentry -- --ignored --nocapture
```

The first control supplies admission, terrain, clock/control/noise/session and an
absent sound bank. The second uses actual Story2 resources/terrain and the normal
owned partial runtime, with supplied host timestamps and Mecc commands; it queues
audio without a device or OS input. Neither certifies native complete-world
admission or GPU fidelity. The optional private native selector comparison also
requires `GIANTS_NPC_NOISE_ANIMATION_CONTROL` pointing to a reviewed private
hex-case file; raw controls and original data stay outside Git.

### Guarded Ripper projectile graphical diagnostic

The canonical mixed construction control requires `GIANTS_NPC_ROOT` and private
`GIANTS_RIPPER_EXECUTION_CONTROLS` from the pinned original PC controls:

```powershell
cargo test --locked -p giants-game --target x86_64-pc-windows-gnu installed_mixed_executor_matches_native -- --ignored --nocapture
cargo test --locked -p giants-game --target x86_64-pc-windows-gnu installed_mixed_bodies_use_real_ordinary -- --ignored --nocapture
```

The first compares all44 canonical births, phase RNG, retained waits and actual
context retirement. The second needs only the installed root and exercises168
ordinary source-world preparations with real declared terrain/colliders and an
explicit prototype PS2 zero-threshold progress policy, without a fabricated
debug-PC caller word or cinematic scope. Neither validates the native complete
world walk, GPU rendering, body lifetime cleanup, ordinary impact or combat.
Keep original controls/fixtures and extracted source inputs private.

The longer source-world lifetime control additionally requires private
`GIANTS_RIPPER_EXPIRY_CONTROLS`. Run
`installed_mixed_lifetimes_release_actual_payloads_references_and_registrations`
with the same cargo target and `-- --ignored --nocapture`. It composes the real
Wife declared platform queries, current geometry, expiry and resource cleanup
for 44 bodies / 9,853 callbacks through `mixed::population::Population`.
It checks actual common-list callback order, duplicate frames, foreign tickets,
post-geometry cleanup and a real missing-platform failure without replay.
It supplies clocks and the explicit existing progress policy; it does not prove GPU output, ordinary impact, NPC death or the
native complete-world schedule. Full footprints and moving-world invalidation
remain separate from this typed platform-bit projection.

With `GIANTS_NPC_ROOT` set to the user installation, run
`cargo test --locked -p giants-app --target x86_64-pc-windows-gnu source_wife_missed_ground_impact -- --ignored --nocapture`.
It supplies normal Mecc navigation to the actual impact and requires canonical
shot release, named body births, common particle geometry and positional audio
transport on two fresh tickets. It then exercises64 simulation steps before a
renderer update, using the ordinary per-step geometry/cleanup path and refusing
extra RNG on repeated preparation. It does not prove playback, pixels or damage.
The portable `ground_flight_continuation` controls retain failure/replay checks.
The private original traversal control uses the absolute path
`GIANTS_RADIAL_NO_EFFECT_CONTROLS` and the `no_effect_proof` game test selector with
`-- --include-ignored --nocapture`. Its80 contexts return without side effects or
stop before the genuine alert/hit callback in counterexamples; it does not supply
an empty backend. Radius equality is a possible hit; Vimp alert comparison is
strict and can precede damage. Unknown inputs remain errors.

The private original-PC nonlethal Mecc hit control requires the absolute path
`GIANTS_MECC_ENEMY_HIT_CONTROLS` and runs
`cargo test --locked -p giants-game --target x86_64-pc-windows-gnu mecc_enemy_hit -- --include-ignored --nocapture`.
Its 32 rows compare source-bearing kind0/2 callback results: health/flags,
nonzero direct/radial velocity, callback-reset word, pain/shared timers, RNG and ordered
cue requests. The original target is a genuinely constructed cold Mecc; source
headers, no-aux radial selection, pose, gates, timers and CRT thread state are
supplied, and sound registries are empty. This proves neither live playback,
world initialization, current ordinary geometry, canonical Session publication,
controller consumption, lethal damage nor graphical encounter availability.

For independently collected private exact-PC fixtures, set
`GIANTS_PLATFORM_BITS_CONTROLS` and run
`native_platform_bits_match_without_claiming_other_channels` (420 controls),
then set `GIANTS_PLATFORM_SELECTOR_CONTROLS` and run
`native_debug_selector_preserves_platform_and_building_gates` (1,024 controls),
using the same target and ignored-test flags. No native fixture enters Git.

The source-world control also exercises the common unlit geometry consumer on 160
render-input frames, including live UV offsets, vertex-alpha changes and hidden
carrier omission. Actual Bevy display, queue order and reciprocal combat still
require the identified game executable and rendered acceptance below.

The canonical scroll/fade CPU control requires `GIANTS_NPC_ROOT` and a private
`GIANTS_RIPPER_RENDER_CONTROLS` TSV produced from the pinned original PC controls:

```powershell
cargo test --locked -p giants-game --target x86_64-pc-windows-gnu canonical_ripper_scroll_fade -- --ignored --nocapture
```

It compares one actual source3 object from each mixed explosion, complete
null-object preparation and supplied-clock direct callbacks through required
retirement failure. It does not execute sibling objects, consume the mixed
context, bind vertex output or establish an ordinary encounter. Keep the TSV,
native executables, source inputs, raw records and reports private.

The root-constructor comparison additionally uses private
`GIANTS_RIPPER_ROOT_CONTROLS` and the same `GIANTS_NPC_ROOT`:

```powershell
cargo test --locked -p giants-game --target x86_64-pc-windows-gnu canonical_mixed_roots -- --ignored --nocapture
```

It compares twelve actual PC root births and observed RNG prefixes, including
the delayed root. Prefixes after preceding children are supplied boundaries;
this test does not execute those children, own the context wait, bind graphics
or establish whole-program/world admission.

The immediate-particle comparison uses private `GIANTS_RIPPER_BIND_CONTROLS`
and `GIANTS_NPC_ROOT`:

```powershell
cargo test --locked -p giants-game --target x86_64-pc-windows-gnu canonical_immediate_particles_keep_source_random_order_and_actual_temporary_binding -- --ignored --nocapture
```

It reconstructs the first-phase source-order RNG through32 actual children,
compares their birth/first-callback/one-shot placement fields and selectors,
and refuses a second callback before real placement. It then requires the
missing physical provider and verifies failure retention. It does not execute
the product mixed-program owner, native world/preparation schedule, post-gravity
contact, vertex output, damage or retirement. No executable/GPU acceptance is
implied. Keep its original controls and raw fixtures private.

Set private `GIANTS_RIPPER_PARTICLE_MOTION_CONTROLS` as well to run the same
constructor/placement path through three real static-world physical callbacks
per child. This optional comparison checks96 callbacks against the original PC,
including velocity, plane, floor and forces, with actual Story2 terrain and the
same explicitly supplied static/no-ripple preparation. It binds the real common
motion/terrain/gravity/contact-force consumers; no fake plane or force is used.
It remains a direct-callback control, not the whole world/preparation schedule,
object population, mixed-program lifecycle, renderer or combat acceptance.
The constructor control uses the typed enemy-impact mode8 preparation entry.
Its original mode8 motion fixture retains the supplied camera/quality boundary;
the earlier mode28 fixture remains a separate supplied-prefix comparison.

The radial Session dependency has an optional installed control (same
`GIANTS_NPC_ROOT` setup as the other NPC controls):

```powershell
cargo test --locked -p giants-game source_radial_world_alerts_actual_vimp_before_required_hit_failure --target x86_64-pc-windows-gnu -- --ignored --nocapture
```

It exercises real list/health/signal owners and a captured hit that deliberately
fails. This is not a successful damage service, GPU test or ordinary explosion.

For ordinary local testing, launch the receipt-bound executable with
`--mecc-menu --data-root <your-installation> --user-data-root <test-profile>`.
In **Preview tools → Browse all missions**, select **The Wife** in the Mecc
campaign. Movement/aim, right mouse jet and Space nitro use the ordinary Mecc
controller; Esc returns to the menu. Rippers are admitted by source declarations
without any environment flag. Current main source connects acquired movement,
flight, missed-ground-shot reactions, reciprocal damage, bounded pistol death,
corpse-core retirement and the source large-Ripper grab/throw/release consumers.
Rendered acceptance is mission- and receipt-specific in OWNED_NPCS.md; this does
not establish every lethal variant, complete death effects/items or a played
mission victory. Source changes do not update an older downloadable executable.
An unsupported hit is not a kill or mission completion. The exact
builds, rendered supplied-command results and separate ordinary Windows
menu/fire/re-entry checks are recorded in [OWNED_NPCS.md](OWNED_NPCS.md).
A new encounter still requires acceptance on its final connected build.

The optional `GIANTS_MISSION_RIPPER_CAPTURE_IMPACT=1` changes only the existing
muted supplied-input diagnostic's capture condition to an actual ground reaction
plus16 steps. It never activates Rippers or their effects. A genuine earlier
object hit remains a required consumer; do not change actor poses or claim a
saved image/exit0 as acceptance when a component refusal is logged. The corrected
receipt and failed combined-game frontier are recorded in OWNED_NPCS.md.

The ordinary Ripper component needs no diagnostic flag. To supply only Mecc
navigation/look/jet commands for a first-flight GPU check, set
`GIANTS_MISSION_REPLAY=showcase-mecc`, `GIANTS_SHOWCASE_WORLD=Story2`,
`GIANTS_SHOWCASE_MISSION=1`, `GIANTS_MISSION_RIPPER_PROBE=1` and
`GIANTS_AUDIO_MUTE=1`. Use a fresh
user-data directory with `--offscreen --silent-capture --muted-transport --capture`.
The guard admits explicit source Mecc missions in Story1..5; the ordinary menu
and loader still own actual scenario bounds and player admission. Other
character worlds, unmuted transport, owned-controller inspection
and a simultaneous Vimp probe remain refused. The capture endpoint requires an actual canonical
projectile draw revision,80 by default; the optional
`GIANTS_MISSION_RIPPER_CAPTURE_FLIGHTS` accepts1..120. It follows current source
actors/projectiles through ordinary look commands, never assigning their pose,
mode, target, health, clocks, readiness or birth. It does not fire the pistol.
The supplied pilot uses release/refuel and hover-band input memory so one
numeric threshold cannot alternate RMB every frame. These are diagnostic
steering choices; they change no ordinary jet/fuel/physics or audio-budget rule.
This is an intermediate supplied-input render diagnostic before impact, not
reciprocal combat, death, mission completion or Windows-input acceptance. Retain
the executable receipt and inspect the actual image; draw counters alone do not
establish a visible projectile or GPU fidelity. The full-contact diagnostic above
must still continue to genuine impact/damage/retirement consumers.

### Guarded first-living graphical diagnostic

For a supplied-command GPU/audio check of the connected Story2 component, set
`GIANTS_MISSION_REPLAY=showcase-mecc`, `GIANTS_SHOWCASE_WORLD=Story2` and
`GIANTS_MISSION_VIMP_PROBE=1`. Run with `--offscreen --silent-capture
--muted-transport` and a fresh user-data directory. This guard requires muted
transport. The probe navigates toward the actual nearest Vimp using ordinary
Mecc look/movement/jet/nitro/fire commands; it does not overwrite actor positions,
poses or readiness. Capture waits for actual startle entry and return counters.
This is supplied-command graphical evidence, not OS-held input or native
complete-world scheduling equivalence. Normal Story2 controls enable the same
partial living component without these diagnostic environment variables.

### Connected Vimp combat candidate

With `GIANTS_NPC_ROOT` set to the compatible user-supplied installation, run:

```powershell
cargo test --locked -p giants-app source_normal_pistol_kills_vimps_and_runs_all_remains --target x86_64-pc-windows-gnu -- --ignored --nocapture
cargo test --locked -p giants-app source_normal_120hz_vimp_hunt_recovers_and_retires --target x86_64-pc-windows-gnu -- --ignored --nocapture
```

This exercises actual partial-pistol hits, injuries/recovery, source death FX
and meat/proxy/ghost expiry on two supplied-navigation/time entries. Its external
retirement provider is a test boundary, not a real audio/GPU acknowledgement.
The normal application binds the actual owned device and common render consumers.
Run all `mission_runtime::npc::tests::` installed controls for pose/contact/render
asset/re-entry regressions. Then repeat ordinary menu/left mouse hit/right mouse
jet/Space nitro and return/re-entry on the exact executable with actual sinks.
Do not close the delivery on these CPU controls. FX host scheduling, terrain-only
contact and splat retention remain explicit preview policies in OWNED_NPCS.md.

The many-actor graphical Vimp probe advances one fixed step per rendered host
frame so asynchronous sink creation can run between steps. It does not increase
the normal transport's bounded backlog or acknowledge missing sinks. Adding
`GIANTS_MISSION_VIMP_DEATH_CAPTURE=1` to that graphical probe ends its supplied
controller sixteen steps after the first actual lethal hit, for a remains/effect
capture. It neither enables combat nor creates a synthetic hit or actor pose.
Keep the full lifecycle and cancellation probes as separate checks.
For an independent contact passage, set `GIANTS_MISSION_VIMP_CONTACT_PROBE=1`
instead of the death-capture flag. The supplied controller stops firing, lands
near the herd and continues walking toward an actual Vimp. Its 12,000-step
endpoint requires real player contact responses; no collider or pose is injected.


### Selected machinegun firing controls

With `GIANTS_MECC_WORLD_ROOT` pointing to the supplied debug-profile installation:

```powershell
cargo test --locked -p giants-game mecc_pistol::tests --target x86_64-pc-windows-gnu
cargo test --locked -p giants-game source_mecc_machinegun_request_keeps_ordered_references_without_pistol_feedback --target x86_64-pc-windows-gnu -- --ignored
```

The first command covers shared partial transport, immutable in-flight contact
profiles, selection, spread draw count and ammunition admission. The second uses
actual declarations, constructor-effect ownership and supplied muzzle/aim boundaries;
it does not acknowledge the ordinary nozzle/audio or canonical world phases.
The separate ignored constructor comparison additionally needs
`GIANTS_MACHINEGUN_NATIVE_ROOT` pointing to a privately collected and reviewed
original-PC fixture. Its collection is not shipped with the public repository.
Do not substitute generated expectations or publish its raw payloads.

For the explicit window input control, combine `GIANTS_MISSION_REPLAY=showcase-mecc`,
`GIANTS_SHOWCASE_WORLD=Story2`, `GIANTS_SHOWCASE_MISSION=3`,
`GIANTS_MISSION_SHOP_PROBE=1` and `GIANTS_MISSION_WEAPON_FIRE_PROBE=1` with the
ordinary `--mecc-menu` executable and a fresh user-data folder. Keep audio muted.
A real window is required for laid-out pointer interaction; do not use offscreen.
The supplied movement/look/jet commands reach the declaration without moving the
actor directly, click the actual Machine Gun row, close with Escape and hold then
release fire. Require exit zero, a capture, the exact executable/source receipt,
`mission_shop_fire_probe_completed` with five shots/795 ammunition and no refusal.
Inspect the image. This is a partial firing integration control, not a barracks
hit, full arsenal, Windows-event input or final preview acceptance.


### Fast window probes and the supplied-test relocation

The window controls above walk the whole map at one fixed step per rendered
frame, which costs minutes per run. `tools/mission_probe.py` runs one named
scenario and judges its log:

```powershell
python -m tools.mission_probe --executable <build>\giants-rs.exe --data-root 'D:\Games\Giants' --output <fresh folder> --scenario shop-fire
```

It mutes audio, waits for another game window to close, refuses to overwrite its
output and keeps inherited `GIANTS_*` variables out of the scenario. Exit zero
means every required line was logged, no refused line appeared and the probe
ended as the scenario declares. `shop-fire`, `key-shop-fire`, `shop-purchase`,
`shop-repeat`,
`shop-grenade`, `shop-grenade-throw`, `shop-mg-repeat`, `shop-cancel-reentry`, `shop-lock` and
`shop-destroy` relocate
the player near their subject;
`walk-destroy` keeps the whole ordinary route and is the only scenario that
verifies it.
`GIANTS_MISSION_THROW_PROBE=1` supplies one press of the declared grenade
binding one second after a purchased overlay has closed and logs the throw
request and the wind-up decision (`mission_throw_*`); `shop-grenade-throw` is
its scenario and expects one accepted request and one decided throw. `GIANTS_MISSION_SHOP_REPEAT_PROBE=1` clicks the bought
row a second time through the same pointer path before closing;
`GIANTS_MISSION_SHOP_CANCEL_PROBE=1` closes the first overlay with Escape
before any click, after which the fixture walks in again.
`reticle-stand` observes the crosshair from one stand while the fixture aims at
the nearest damageable building; `GIANTS_MISSION_RETICLE_TRACE=1` prints every
thirtieth prepass and `GIANTS_MISSION_RETICLE_TRACE_CLASS=<class>` the
broad-phase box of that class.
That route needs about 24,000 fixture steps at one step per rendered
frame; `GIANTS_MISSION_REPLAY_BUDGET=<seconds>` widens the fixture's diagnostic
deadline for it on a slow or loaded machine.

`GIANTS_TEST_TELEPORT` lists `trigger:place` requests separated by `;`. A trigger
is `step<N>` (before controlled step N), `shop_closed` (once a granted purchase
has closed the overlay), `building_contacted` (once the player has touched the
selected building's mesh) or `key<F1..F12>` (on every press). A place is `x,y,z`,
`start` (the declared mission start), `stand` (the ground of an earlier
`near:building` relocation) or `near:<shop|building>:<distance>`, which
selects standable ground at that distance from the declared anchor, on the side
the player currently is. The relocation moves the controlled Mecc and its
attached models as one translation and restarts motion at rest. It supplies no
inventory, health, equipment, stock, damage or objective credit: a weapon is
still bought through the real overlay. Afterwards the log reports
`mission_test_teleport` and every probe line carries `forced_pose=true`.

Without the variable the preview binds the same relocation to three development
keys: **F1** near the declared shop, **F2** near the selected damageable
building, **F3** back to the mission start. They are not original controls, they
can skip mission conditions, and a mission without the declared object only logs
a refusal. `GIANTS_TEST_TELEPORT_KEY_PROBE=1` supplies one F1 press to the
`showcase-mecc` fixture; the `key-shop-fire` scenario checks that path. F5 to
F11 keep their existing inspection, view and exit bindings.

A relocated run validates only the services it reaches on the real mission
ticket. It never validates the route it skipped, the encounters on that route,
sustained Windows input or fidelity. `walk-destroy` and the window controls
above without relocation remain the acceptance of the ordinary route.


The RPG constructor dependency has a separate ignored control:

```powershell
cargo test --locked -p giants-game source_mecc_rpg_constructor_matches_original_state_zero_transition --target x86_64-pc-windows-gnu -- --ignored
```

It requires the supplied `GIANTS_MECC_WORLD_ROOT` and a private, independently
collected `GIANTS_RPG_NATIVE_ROOT` containing the original allocator payload and
list-membership fixture. Neither collection nor fixture is redistributed here.
This verifies construction, not RPG firing, splash damage or visual integration.
The read-only `projectile_profile_inspect` example takes a supplied game root and
explicit icon IDs; retain its output privately and do not infer native behavior
from declarations alone.


The companion ignored `source_mecc_rpg_cold_launch_geometry_matches_original_fixture`
control needs the private `GIANTS_RPG_LAUNCH_NATIVE_ROOT`. It compares a supplied
parent-position/reference-minus-one launch against actual matrix/velocity/bounds
snapshots. Effect submission and immediate activation are recorded zero-return
boundaries. It is not a live nozzle, held muzzle, flight or gameplay proof.


For the installed RPG effect adapters, use the same supplied `GIANTS_SHOP_ROOT`:

```powershell
cargo test --locked -p giants-game installed_rpg_nozzle_refresh --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-app installed_rpg_impact_graph --target x86_64-pc-windows-gnu -- --ignored
cargo test --locked -p giants-app installed_rpg_muzzle_frame_loss --target x86_64-pc-windows-gnu -- --ignored
```

The first preserves attached-root age and detached child births under supplied
current/lost frames. The second prepares both source impact variants, draw data,
sounds and descendant expiry. The last counts lost roots once while their
detached children finish normally. These component controls do not establish GPU,
Windows input, damage or native callback fidelity. `effect_context_control` is a
numeric original-PC comparison adapter; keep its supplied source inputs and
receipts private. Ordinary RPG acceptance and remaining gameplay work are in
SHOPS_AND_ARSENAL.md and BACKLOG.md.


The numeric `mecc_weapon_inventory_control` example also accepts `cycle` and the
explicit directional mode with a supplied normalized payload. It compares slot
writes and feedback requests only. The ordinary controller uses the configured
Mecc next/previous bindings; input, presentation and mission-lifecycle acceptance
remain separate in SHOPS_AND_ARSENAL.md. Never publish native input payloads or
private comparison receipts.
