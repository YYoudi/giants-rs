# Owned Delphi construction, physical state and animation

## Crosshair and surface Turbo - 13 December 2026

`Session::advance_delphi_world_controlled` composes the acquired frame of the
ordinary land path: the local target phase (terrain ray, candidate geometry,
eligibility, readiness, pending search, linked helper), then the physical frame
with the authored camera, reserve, targeted movement, landing and water in one
owner frame. The lane's physical entry refused frames that carry target or proxy
links, which would quarantine Delphi whenever an object stands under the
crosshair; the composed entry keeps those links through its own profile check.
The App binds the providers to the actual Session, mission terrain and scene
resources, and reads the preceding camera publication for the viewport basis.

The real mission exposed four gaps in the providers, each closed from the
source rather than by a default:

- Candidate geometry refused any actor without a current affine cache. Both
  acquired point transforms have an uncached branch that builds the header's own
  placement; it is ported for the world transform. Its inverse is the analytic
  transpose over the squared scale, not a bit match of the source's own inverse
  basis.
- Listed Rippers that no component drives had never run their late
  initialization. The Delphi entry now runs the acquired affine writer and
  environment initialization once for them.
- The selection scalar and damage word of an undriven actor had no owner. The
  generic constructor clears the whole header (observed in the pinned build), so
  an actor that no component drives reads zero for both. A prepared Ripper
  primary or combat state keeps its own value.
- The pending search needs environment bounds that only the Ripper family owns.
  An undriven resident of another family is not a pending candidate. This is a
  reported limitation, not a measured bounds value.

The held route reads the held weapon's ray cache. No held-object owner runs in
this profile, so that route publishes no point and no candidate while the
authored-view input is held.

Input: holding the configured Turbo input on land now sets the acquired request
bit next to jump; in water the swim boost bit is unchanged. The dash sequence
submits its cues through the driver's ordered sound queue; the common actor
audio service owns the voices, and a new fade event carries the release gain.
Cue durations are the catalog's real sample counts.

A dash that reaches water: by the acquired reserve kernel, the water flag
retires the movement in the same frame (its sequence is interrupted, the
movement control is cleared and a splash is requested), and the reserve phase
runs before the swimming phase in the composed frame. This is read from the
code and kernels, not observed in play. Sending the land request while already
in water is what meets the swimming refusal; the player driver does not do it.

HUD: `mission_delphi_crosshair` projects the aim point through the actual
publication and draws `Rp_xhair_blue` for a surface point and `Rp_xhair_red`
when a highlighted or candidate object owns it. The prototype status callback
shows a target image, a surface image when a spell is selected, or nothing; the
mapping of its two image identifiers to the two supplied icons is inferred. Size
and centring are presentation choices.

Installed control on the first Delphi mission (`source_delphi_*`): the crosshair
is published on every idle frame within 3e-5 of the publication's axis, and 600
frames of held request start a dash on the first ready frame, emit eight start
and eight release cues, travel about 631 units and drain the reserve to zero
before it recharges. State: runtime connected, CPU control only. Not verified:
rendered crosshair, dash sound, a linked dash onto an enemy, a dash entering
water, and ordinary Windows input.

A tolerant survey runs the same entry, eight idle frames and 600 request frames
on the other Delphi worlds. Rstory2 (dry), both entered Rstory3 race starts (in
water) and Rstory4 enter and publish without refusal; Rstory4's start view is
level with no terrain within the ray's range, so it publishes no point until
the player looks down. Rstory3's first race and Rstory5 refuse at the camera mesh
preparation of one declared world actor, so Delphi cannot enter those two
worlds yet. The cold collider projection now covers that actor's class
commands (the collision-consumed bit of one writer and the writers of header
words no collider field reads); the remaining refusal is that actor's live
state, which has no owner for its mesh declaration. No world
other than the first had a point within the reserve from its start view, so the
dash itself was exercised on the first world only.

## Screen-side input - 6 December 2026

The owner reported inverted side keys and inverted left/right mouse rotation in
ordinary Delphi play on the forced-view build. A portable control measures the
convention with the shared kernels and the ordinary camera: a positive side axis
moves along the object's +X, which that view places on the screen's left, and a
rising heading turns the view left. The Delphi driver fed the shared channels in
the Mecc order (right action to the positive side axis) and passed the device
counters unnegated, so both effects were mirrored on screen. It now resolves the
side actions in the order left/right and negates the horizontal device counter
before the heading channel, as the Kabuto driver already does for its side
actions. The shared channel, force, rotation and camera kernels are unchanged,
as are the probe's supplied commands and the look axis.

`delphi_side_actions_and_mouse_keep_their_named_screen_sides` checks both side
actions at five headings and one rightward mouse sample through the shared
channel assembly, rotation kernel and ordinary camera view. With the previous
order and sign it fails on the first side assertion. State: runtime connected,
interaction unverified. The sign of the native device counters and the native
order of the side actions were not acquired again here. The same measurement
applies to any driver feeding these channels in the previous order, so the Mecc
driver and Kabuto's heading deserve an in-play check in their own lanes.

## Forced-view publication in the common renderer - 6 December 2026

The common Delphi motion path no longer refuses a forced camera override. Once
the pre-heading callback has selected an authored matrix, the following camera
invocation runs the acquired forced branch of the dispatcher instead of the
ordinary camera: owner selection, profile query, lens, then that matrix. An
authored lens replaces the profile lens without consuming the transition; the
forced word itself selects the release branch and withholds input scale. The
matrix is converted by the acquired publication, which negates its depth axis
and derives the viewport origin and axis caches, and reaches the same
view/projection upload resources as an ordinary camera. No pose, chase, floor or
mesh work belongs to that invocation; the ordinary pose history resumes when the
override clears.

Motion still requires the actual preceding publication, now either an ordinary
pose output or the forced view of the override's current selection. A forced
publication that no longer matches the retained matrix, a forced override
without any publication and an ordinary publication under a forced override
refuse before the physical prefix. Scene entry keeps its ordinary sequence: no
producer can select a forced view before the motion driver exists. The forced
owner/vector route, reference preparation, camera reset, the unacquired
special-camera flag, the unforced publication of the alternate mode, shake,
device publication and rendering remain outside this connection.

A private control executes the complete original PC dispatcher over the forced
word, mode word and matrix status in 256 supplied programs: 64 reach the ordinary
camera entry, 96 the forced publication and 96 the owner/vector entry. The
original lens, projection and forced view/cache math run with a synthetic class-3
actor and the actual immutable profile; projection and view device calls are
recording boundaries, and the ordinary and vector camera bodies are skipped at
their entries. Rust matches the published view and viewport words of all 64
forced programs it admits, and the projection matrix and lens transition of the
32 among them without scaled input, which this binding excludes. The conversion
alone retains its separate 512-case control. The prototype PS2 correspondence of
the dispatcher, lens and publication remains unknown.

Validation: 1,204 portable Rust tests, strict workspace/all-target Clippy and
formatting pass. The installed forced-view control checks both lens sources, the
untouched pose history, resumption of the ordinary camera and refusal of an
unusable lens, a failed view consumer and a nonfinite authored word. All three
installed App entry/water/re-entry controls now also hold the authored-view
input on the real source: the override's matrix is published with its lens,
uploaded to both view buffers, and the ordinary camera resumes on release. All
48 Python checks, local dashboard export and JavaScript syntax pass. The
all-reference source audit flags no revision of this change; its remaining
findings are other lanes' document revisions. These are source/CPU controls
over real data with supplied commands. No new executable, rendered receipt,
ordinary Windows-input acceptance or preview download is certified; the
published rendered receipt below still identifies the older tested executable.

## Delphi pre-heading camera ownership - 6 December 2026

The common Delphi motion path now borrows the actual launch-owned frontend
dialog reader during the pre-heading callback, before manual rotation, while
sharing the existing water, turbo, landing and display services. Selection comes
from the actual preceding camera publication, independently of camera ownership;
the aspect comes from the live viewport. The callback writes the canonical
camera override. Its ordinary no-button route clears the override and lens.
An unobserved, failed or retired frontend owner refuses instead of supplying an
invented base level. A callback failure retains the completed physical prefix
and quarantines further motion; replacing the UI owner cannot replay that frame.

This connects the ordinary clear route, not a held authored-view input or its
renderer: target selection, forced-view consumption, the full primary schedule,
Windows movement acceptance and complete Delphi fidelity remain open. The
published rendered receipt below still identifies the older tested executable;
these source changes do not replace it or constitute a new preview download.

Validation: 1,203 portable Rust tests, strict workspace/all-target Clippy and
formatting pass, plus the installed owned Delphi composition and all three
installed App entry/water/re-entry controls. Those controls observe the real host
frontend-camera transition and check canonical lens clearing, unobserved-UI
failure and refusal to replay. All 48 Python checks, local dashboard export and
JavaScript syntax pass. These are source/CPU controls, not new rendered or
ordinary Windows-input acceptance.

## Common process clock and frontend dialog consumers - 5 December 2026

The common application now retains one launch-owned process clock, sampled
through menus as well as gameplay. On Windows its counter boundary calls the
actual `timeGetTime` API. The acquired reset and frame routines share the same
origin and state; first-frame/reset calls preserve distinct counter observations,
retained last/virtual/deadline counters and partial failure writes. Clock failure
prevents stale publication or replacement by another timing source. Ordinary
mode selection remains the explicit existing normal profile; other native mode
producers and timer-resolution configuration are not established here.

Ticket-owned world signals now consume that clock's identified frame/revision
receipt instead of advancing a separate mission clock. Repeated, stale or foreign
publications refuse. Ordinary Mecc motion reads the same seconds, retaining its
existing bounded physical-step budget; Delphi's ordinary physical and landing
components read them too. Genuine zero deltas are not replaced with invented
time. Supplied-command probes retain their explicit stepping boundaries. This
is not the complete native callback schedule or all character/cinematic clocks.

The actual host frontend camera's visibility now pushes/pops one process-owned
frontend gate. Pop resets this same live clock and clears the actual persistent
character history through its acquired context consumer. A missing, ambiguous or
retired UI owner cannot become a successful empty-dialog result. Late failure
retains real clock/stack prefixes and prevents replay. This single host gate does
not assign original nested-menu callback identities, implement every native UI
producer or grant mission/campaign readiness.

A private original-PC control executes 64 reset/frame programs, 512 operations,
with supplied individual OS counter readings and initial modes/state. All game
clock bodies execute; only OS observations are supplied. Rust matches every
state/origin word and the number of counter calls in both acquired precision
profiles. Fresh prototype PS2 lookups remain unknown. The next Delphi consumer is
the actual pre-heading camera phase; local-target providers and remaining dash
services still need their own owners. No complete character or campaign is
certified by these clock/UI dependencies.

Validation: 1,202 portable Rust tests, all three installed Delphi App controls,
six normal Mecc/NPC controls, the barracks/pub controls, the Ripper current-frame
and Mecc hit-clock re-entry controls, plus owned Delphi composition pass. Strict
workspace/all-target Clippy and formatting pass. Rendered/menu acceptance of this
new source remains separate from these CPU/source controls.


The local GNU executable from `1e6372e09090d679e99f2f0c02e8010c7d7ab0c3`,
SHA256 `70da5b8bd087f55fadd2ee164c38e35f70ff1c98e075e35072600b761631fe9c`,
passes a 20.574-second rendered jump/slide/effect cleanup control and a separate
30.387-second two-entry live-particle cancellation/menu/re-entry control. Actual
frontend gate transitions retain the same clock source across both sessions;
there are no clock/UI refusals, and both menu endpoints clear entity/audio owners.
The inspected images are a partial water/back endpoint and the mission menu,
without clear dust, ordinary targeted dash or native pixel-fidelity acceptance.
The gallery pins the actual new display copy with this exact receipt.

A separate Windows session reaches this Delphi scene through real menu clicks
and an Escape opening skip. The subsequent movement action was interrupted by
the user's physical Escape; earlier unexpected jump input is not attributed to
automation. Sustained movement and ordinary input acceptance remain unverified.
The game was left under user control. This local build is not a new preview ZIP,
main integration or Pages deployment. The complete Delphi goal remains open.


## Process-owned input context for Delphi dialogs - 5 December 2026

The context publication consumer now owns its acquired character-history reset,
with one actual launch owner moved from Configuration into the common Runtime.
The ordinary application records ASCII character and Backspace messages in that
same history before frontend handling. Mission retirement retains it. Context
publication resets the real 32-byte history, cursor and count while preserving
the pending word; it does not clear held keys, mouse axes or profile edit text.

The signed character filter, low-byte store, independent wrapping count and
context/reset order match 1,536 original-PC operations in 96 supplied programs.
Those leaf bodies execute without substituted consumers. Loader-image words are
checked separately; the source initializer is not complete native device/UI
startup. A portable non-ASCII text message leaves history explicitly unknown
until the actual reset overwrites all uncertain history fields. No ANSI/code-page
or native Windows message equivalence is inferred from Bevy text.

The App message control checks launch ownership, pressed characters/Backspace versus release,
unknown translation, retained context/history on retirement and independent held
buttons. The Delphi installed controls retain the same owner across their real
entry/menu/re-entry cycles. These are source message/command controls, not OS
input or a new rendered receipt. String query helpers, original input mapping,
the dialog UI lifecycle and actual process-clock reset adapter still need their
own consumers. The pre-heading camera and targeted dash remain unavailable in
the ordinary driver; the full Delphi goal and current public preview stay separate.
Fresh prototype PS2 searches select no character/context routine correspondence.

Validation: 1,195 portable Rust tests, the separate original input-context
comparison, all three installed Delphi App entry/water/re-entry controls and the
owned Delphi composition pass. Strict all-target workspace Clippy, formatting,
48 Python checks and dashboard export/JavaScript syntax checks pass. No new
executable, OS-input test, Pages deployment or preview download is certified.


## Canonical Delphi camera fields - 5 December 2026

The common Delphi entry now retains one camera override owner for both the
forced-view writers and normal-camera selection. A temporary owner-prefix borrow
commits its selected identity, raw reference/matrix status and any failed prefix
back to that same owner. Skipped preparation preserves every status bit; clear,
owner binding and matrix selection keep their acquired stores. A failed required
reference consumer prevents later shared writers or a fresh successful borrow.
No separate persistent selection copy can drift from the override fields.

The existing partial App lifecycle executes the acquired clear operator and
reads its actual force/reference state for normal-view admission and pre-world
display input. A reached forced or nonnegative-reference route is refused before
physical advance until its required view consumer is bound. This does not claim
the original global startup, a complete forced-camera dispatcher or the ordinary
targeted controller. Reference status alone never proves matrix production.

A private original-PC control interleaves owner binding, matrix selection, clear
and the real dispatcher selection prefix across 96 supplied programs. It records
reference requests and stops before lens production; reference bodies, the full
camera/world schedule, rendering and native UI readiness are outside that
control. Fresh prototype PS2 lookups retain unknown attribution. Actual App
entry/water/re-entry and the owned Delphi camera composition remain separate
runtime regressions. Dialog UI/clock/context adapters and the pre-heading bridge,
local-target providers and remaining dash consumers are still required. The
existing rendered executable and public download keep their separate receipts.

Validation: 1,191 portable Rust tests, the 96-program original prefix comparison,
the installed owned Delphi composition and all three App entry/water/re-entry
controls pass. Strict workspace/all-target Clippy and formatting pass. The App
controls use actual shared fields and supplied camera/command mutations; they
are not ordinary forced-camera input or a new rendered receipt.


## Dialog-backed camera gate - 5 December 2026

The legacy authored-camera `mode` input is the dialog-stack level, read by the
original base-level predicate; it is neither camera mode/view nor camera-reference
selection. The source now provides the acquired push/pop/reset/predicate owner
and a Session camera entry that reads it after checking the actual selected
identity. Active dialogs preserve the retained camera; the base-level no-button
branch clears the existing shared override, while its ANM branch keeps its real
reference producer. A failed stack cannot become an empty-dialog result.

The stack preserves retained records, callback-mismatch/overflow/underflow effects
and the ordered clock-reset/context-publication requests. Their consumers are
required interfaces; no successful default backend or native UI readiness is
provided. The observed logical slot span is not a native array declaration or a
prototype memory layout. A private original control covers 256 supplied operator
cases, recording warning/clock/context boundaries. It does not execute those
consumer bodies or establish the complete UI/world schedule.

The installed owned-actor camera control joins these producers and the real
reference/matrix consumer: a pushed dialog blocks a clear before invalid target/
aspect reads; pop requires clock/context requests; the empty gate then clears or
samples the actual ANM camera. Failed pop keeps its written prefix, refuses replay
and blocks local camera work, while a nonselected callback does not read that
failed dialog state. The App still needs its actual dialog/UI lifecycle,
clock/context adapters and shared camera-force/reference owner before ordinary
targeted admission. The existing rendered build/download keep their own receipts.


Validation: 1,189 portable Rust tests, the separate original dialog-operator
comparison, the extended installed owned-actor composition and three Delphi App
entry/water/re-entry controls pass. Strict workspace/all-target Clippy and
formatting pass. The App regressions retain the existing partial controller;
they do not exercise an App dialog backend or enable terrestrial dash.

## Persistent item-access provider - 5 December 2026

The spell-quantity bypass now has one process owner, moved from actual launch
configuration into the common Runtime and retained across menu/mission retirement.
The Delphi driver reads this independent owner alongside its preceding camera
inputs; a missing startup owner or reached unported writer refuses before the
next physical prefix. Camera force and camera-owner override are separate fields.
The item eligibility adapter preserves the lazy read after its existing gates.

A complete original command-dispatch control executes the original ASCII string
comparison and session guard, followed by original item eligibility. Its 576
supplied cases vary command case/misses, session mode, prior word and independent
camera flags. They establish the bounded toggle/denial and quantity bypass, not a
console UI, other commands, native mission startup or full targeting admission.
The native process image independently supplies the initial zero-storage evidence.
The ordinary CLI exposes neither native writer; the acquired command kernel is
not a newly available gameplay cheat. A reached unported writer remains unknown.

The source App controls exercise move-once startup ownership, retained word across
four entries/menu retirement, missing-owner refusal, stale view and retained
unknown-writer failure without replay. Ordinary dash still needs actual camera
selector ownership, pending/geometry scheduling, proxy drawing and linked consumers.
This source follow-up does not replace the earlier rendered executable or download.


Validation: 1,187 portable Rust tests and all three installed Delphi App controls
pass. The separate original command/item control covers 576 supplied cases; 48
Python checks and dashboard export/syntax pass. The App checks retain the same
process owner through entry, movement/water and menu cleanup; controlled command
calls and an unbound-writer sentinel are explicit test inputs. No ordinary command
UI, new rendered executable, download or complete dash acceptance follows.

## Source camera-point provider - 5 December 2026

The camera-point provider now reads its immutable distance from the external
PC metadata and combines the actual camera-position getter with the published
third axis. It preserves wide multiply/add before the final point store, rather
than using the inverse-view origin, pose direction or an angle reconstruction.
The App reader binds this point to its same successful preceding camera receipt.
This is source integration of one required provider; the target query, override
route, pending actor schedule, proxy drawing and linked consumers remain open.

A bounded original-PC control runs the actual ordinary dispatcher/cache math and
then the acquired primary camera-point block for 384 distinct positions/bases.
The source metadata reader and camera-derived point match all 24,576 compared
words. Supplied actor/clock/lens inputs, no-hit camera walls and skipped device
calls remain explicit. This is not a full primary, OS-input or fidelity result.
Prototype PS2 searches retain unknown getter/primary correspondences. The earlier
rendered executable and public download keep their separate receipts.


Validation of this source follow-up: 1,185 portable Rust tests and all three
installed Delphi App entry/water/re-entry controls pass, including the point
bound to each actual preceding camera sample. Strict workspace/all-target Clippy,
formatting, 45 Python checks and dashboard export/syntax checks pass. The separate
installed original-point test consumes all 384 private observations. These checks
do not replace the earlier rendered build receipt or establish ordinary dash.

## App selected player and preceding camera reader - 5 December 2026

The common motion driver now reads the actual constructed selected player and
the preceding successful normal-camera output before its physical step. View
publication receipts tie the camera sample to the host physical frame without
equating their separate counters. The current camera owner and retained viewport
producer stay distinct; a preceding view is not reconstructed from a render matrix
or replaced with an identity. Mode/owner selection can change before the following
camera pass, independently of that retained cache. Pending, failed, foreign and
stale sources refuse before another physical prefix and retain quarantine.

The three installed App entry/water/re-entry controls compare the reader with
actual scene and shader-buffer submissions, exercise distinct current/published
owners, and check stale refusal/no replay followed by clean entry. This supplies
real App camera/selection data for the target providers; it does not supply their
override route, pending actor producers, query result, proxy rendering or dash
activation. The existing normal camera kernels keep their separately reviewed
identities; fresh prototype PS2 lookup assigns no additional identity to this
reader or viewport-selector relationship.

Combined source `be347370dc84494766547402510e3fd25f9f8fe2` includes main
`3de136fe`; its GNU executable SHA256 is
`6cd01232ee506539c33d930d4e670fa481220ca2fc6bdd007557727798f6cf8c`.
The 1,182 portable Rust tests, eighteen installed Delphi controls, three Delphi
App controls and two Kabuto navigation controls pass, together with strict Clippy
and Python checks. The exact binary passes rendered slide/cleanup and two
live-descendant cancellation/re-entry cycles under supplied commands. All twenty
and thirty-six recorded camera samples respectively retain the preceding physical
frame. Inspected endpoints show a partial water/back view and the mission menu;
the dashboard display copy retains that limited receipt.

A separate muted window test uses Windows events without a game replay driver.
Menu navigation, opening skip and an Alt jump were observed. A subsequent external
input notice ended the agent's interaction; later movement/rotation is unattributed.
This establishes no sustained-control, complete Windows-input or native-fidelity
acceptance. The camera-reader log snapshot has no motion refusal/panic, but is not
a completed menu/re-entry verdict for that ongoing process. Ordinary terrestrial
dash, combat and campaign remain open; the published preview keeps its own build.

## Composed swimming and targeted controller - 5 December 2026

`advance_delphi_targeted_swimming` removes a component-profile incompatibility:
targeted movement and the existing water/turbo phases can now belong to the same
owner frame. It reuses the actual post world and stop sink, runs the swimming-aware
post callback once, then reserve and item work. Existing dry and water entries keep
their resource/consumer guards; splash, sequence, display and transport consumers
remain required. This is a prerequisite for the App controller, not its admission.

A two-case installed control checks a supplied timing sentinel for a single post
subtraction, real physical water contact over controlled terrain, swimming boost,
return to the dry branch and following typed-target activation/sequence playback.
Two subsequent physical frames consume the produced movement and change the
owner's position without an injected pose or velocity.
It also retains a refused splash sound's actual context/RNG prefix and rejects
replay. Shared sequence clocks advance every component frame, including empty
passes; all pending ANM/splash contexts and sequence voices use their actual
cleanup APIs. Terrain changes, inventory/perception and audio request sinks remain
controlled. No natural shore trajectory, active effect world, device/GPU or new
ordinary-input acceptance follows from this control. Earlier failed harness runs
are retained privately as failures. Fresh prototype PS2 lookups leave attribution
unknown; no prototype ABI or layout is imported. The older rendered build below
retains its own receipt.

Validation: 1,178 portable Rust tests, eighteen installed Delphi target/movement
controls, three Delphi App entry/water/re-entry and two Kabuto actual-target /
navigation controls pass. Strict Clippy, formatting and 45 Python checks pass;
dashboard export and JavaScript checks pass. The extended following-physical
control passes separately after adding its two-frame position assertion.

## Shared solo authority and notification guards - 5 December 2026

`world_authority::Context` now owns the common authority/notification decisions;
the established Kabuto `NotificationContext` API reexports that same owner.
Offline authority is granted while notification is suppressed. Networked decisions
still require the actual peer table and actor owner word, retaining the existing
signed fallback and low-byte comparison. A Session serial is not a network identity.
The single-player Delphi landing adapter uses this real offline authority branch;
fall-damage execution and owner sound remain explicit refusals.

Owned movement now checks that shared notification guard before calling transport.
Its installed offline control requests no transport, replacing the former supplied
notification acknowledgment. This does not connect the App's targeted controller.
Ten original-PC guard cases (twenty complete calls) retain the expected decisions:
offline cases execute with an unmapped actor and poisoned unused peer state;
network cases retain unchanged actor headers. Fresh prototype PS2 lookups leave
the guards and dependencies unattributed. Detailed inputs and native records stay
private. This source follow-up does not replace the rendered build receipt below.

Validation: 1,178 portable Rust tests, seventeen installed Delphi target/movement
controls, three Delphi App entry/water/re-entry and two Kabuto actual-target /
navigation controls pass, together with strict Clippy, formatting and 45 Python
checks. The installed movement control retains the original-PC owner prefix,
sequence lifetime and failure/no-replay checks while requesting no offline
transport. This is not a new rendered dash or fall-damage acceptance.

## Owned linked readiness and proxy - 5 December 2026

`complete_delphi_prephysical_linked_target` now reads the running caller's actual
position/reserve and lazy eligibility owners. Cost rejection never demands a
facing cache, health or selected-player service. The complete-candidate CPU API
keeps its existing contract through the same kernel. Selected identity remains
an independent required world provider.

The shared current header/radius reader supplies the ordinary Ripper proxy shape,
also retaining Kabuto feedback's existing transform. Missing geometry and physical
flags remain errors. The acquired direct proxy constructor has its own role,
distinct from Kabuto's same-class final effect. Actual flag stores and manual
matrix writes use the canonical actor cache; construction never invents an
identity matrix, and these writes acknowledge no ordinary affine/render phase.
The state1 replacement reader resolves the actual cold Kabuto group's final
effect; unsupported shape families still require their real providers.

Six installed linked-caller cases check new/reused proxy identity, unaffordable
early exit, missing geometry, health and selected-player refusals, retained late
identity writes, hidden-state preservation, no replay and cleanup. Faults are
introduced at the reached helper, after the outer caller's checks. A separate
actual Kabuto construction checks the final-effect relation and forbids treating
that effect as a Delphi proxy. Target choice/reserve, flat terrain and selected
identity remain controlled; linked physical/render admission is still refused.

Three complete original-PC helper executions, including real proxy construction
and original shape/matrix callees, match readiness, fallback, proxy flags and all
17 matrix words. Selected reads are 1/1/0 for new/reused/unaffordable cases, with
no constructor on reuse or cost rejection. Other caller/target headers and
payload words stay unchanged. These are bounded source/PC controls, not native
world scheduling, ordinary dash or visual fidelity. Fresh prototype PS2 lookups
retain unknown attribution and the earlier aliases; detailed records stay private.

Next connect actual mission selection/viewport, remaining target-family owners,
proxy drawing and linked physical/override/authority/notification/sequence/post-world
consumers. The full Delphi objective remains open. This component follow-up creates
no public download; older rendered builds below retain their own receipts.

Combined source `6b7acdfef8ef5f852b47c2b539ceffb2d98f6dc5`, including main
`e555c1dc`, builds with GNU/MinGW as executable SHA256
`b32db8ec012e2cadf9fb1faac5a61d78d6486cf9b2d12262136372f089e45dbb`.
The 1,177 portable Rust tests, seventeen installed Delphi controls, three Delphi
App entry/water/re-entry and two Kabuto actual-target/navigation controls, strict
Clippy and 45 Python checks pass. This binary also passes the existing rendered
slide and two live-descendant cancellation/re-entry cycles under supplied commands.
Inspected endpoints show the partial water/back view and the mission menu, not
clear dust/target pixels, Windows-event input or native fidelity. Its private
asset-free ten-member draft passes integrity verification; distribution assessment
remains pending and the public preview keeps its separate receipt.

## Owned Ripper scalar and retained bounds - 5 December 2026

Pending selection now defaults to the independent scalar retained by the real
Ripper primary. It reuses that owner's acquired updates; absent, uncommitted
or failed producers remain errors. Neither class speed nor rendered opacity
is substituted. Other target families still require their own scalar owners.

The installed caller control executes class73's actual mode0/31 primary with
controlled camera/perception/clock and suppressed sound transport. A nearby
case completes real common motion, terrain finalization and explicit geometry
refresh, then publishes its typed pending identity from both default readers.
A far case produces the rejecting scalar and never requests its deliberately
unfinished bounds. Missing primary, failed prefix and unfinished accepted
geometry preserve failure/no replay and cleanup. No primary scalar or current
box is injected; the optional exports are observation copies only.

Two complete original-PC primary/ordinary-body executions agree on scalar,
context, mode and RNG. Two full original selectors over the actual 23-actor
source population agree on chosen identity, selected-player reads and lazy
scalar/bounds order; all native headers remain unchanged and no modeled actor
read reaches an unspecified field. Inputs still control camera/perception,
clock, absent contacts/FX/audio and caller window. Secondary/ANM advancement,
native world scheduling and App targeting are not acknowledged by these controls.
Fresh prototype PS2 lookups retain unknown attribution and the previous aliases.

Next connect actual mission selection/viewport, remaining target-family scalar
and bounds owners, then linked/proxy, override/authority, notification, sequence
transport and post-world consumers. Ordinary terrestrial dash remains unavailable.
Combined source `cb98e1bba5f1a2bcceaed9d8fd5359f2c0f10584`, GNU executable
SHA256 `038f7d27404b2cb6b85a3375a510de9132ad33f82713d2a7219fa89b85c574f2`,
includes main `e609f1c2` and passes 1,177 portable Rust tests, fifteen installed
target/movement controls, three Delphi App entry/water/re-entry and two Kabuto
actual-target/navigation controls, strict Clippy and 45 Python checks. All four
post-merge semantic observations remain bit-identical; the original-PC producer
and selector controls pass again against those observations.

That exact executable regresses the existing supplied-command rendered slide
in 14.33s and two live-descendant cancellation/re-entry cycles in 24.38s. Actual
muted voices and two draw owners per ticket retire, with 14/28 cumulative
particle assets removed and none missing. The inspected final image remains
a partial water/back view after retirement, not targeting, clear dust, ordinary
dash, Windows events or fidelity acceptance. The private ten-member draft passes
integrity verification; its receipt-bound distribution assessment remains pending.
No public download changes. Older Kabuto graphical receipts below keep their
separate builds; the new Kabuto controls above are CPU/ECS regressions.

## Retained resident bounds for pending selection - 5 December 2026

The pending-world boundary now reads the actual completed resident environment
by default. It reuses the retained output of the shared bounds writer; selection
never refreshes geometry. Missing, stale or unfinished owners remain errors.
Other target families still require their own acquired producer.

An installed local-caller control checks initial and explicitly refreshed moving
bounds, a controlled primary-model slot, stale/missing refusal, typed pending
publication and cleanup. The three valid retained outputs agree bit for bit
with the complete original PC writer and its cached point-transform dependency:
24 corner transforms, only the six bound words written, other actor/resource
bytes unchanged. Resource descriptors and affine/header inputs are supplied
from the installed source control; this does not prove native world scheduling.
Prototype PS2 attribution remains unknown for both routines after a fresh lookup.

Selected-player identity, viewport, scalar, other cached-bound owners and the
linked/proxy consumers remain prerequisites for ordinary App dash. This is a
component dependency, with no new Windows-input or rendered-target acceptance.

The combined build at `f35b5e0739ccc8b27c9f7a1622c509088b80d128`, GNU
executable SHA256
`e0c671a277b6c591d787bb8805c0a8eede8b8733de17b3d215696d97bb8d350a`,
passes the existing supplied-command full-slide route in 18.14s and two live
descendant cancellation/re-entry cycles in 34.15s. Both tickets have two actual
draw owners; 14/28 cumulative particle assets release with none missing, and
the actual muted voices retire without premature generic stop. The same binary
passes two Kabuto common-menu movement/camera/standing-running-jump sessions
with an intervening clean return in 109.70s. Inspected endpoints remain partial
scenes after recovery/retirement: Delphi's water/back view and Kabuto's cropped
legs/floating distant scenery establish no target, dust or fidelity acceptance.

Combined source checks pass: 1,175 portable Rust tests, fourteen installed Delphi
target/movement controls, three Delphi App entry/water/re-entry controls, two
Kabuto actual-target/navigation controls, one unmatched-attack continuation,
strict Clippy and 45 Python checks. The receipt-bound private ten-member draft
passes integrity verification; its distribution assessment remains pending and
it does not supersede the public preview. The branch includes main `0429264`.

## Owned pending selection and held health - 5 December 2026

The running local caller can now search the Session's actual common-list order
through `query_delphi_prephysical_pending_target`. It reads current owner
position, preceding facing and the lazy owned eligibility services. A rejected
candidate needs no eager health/context projection, scalar or cached bounds.
The existing complete-candidate API delegates to the same numerical search.
Selected-player identity, viewport and actual scalar/cached-bounds producers
remain required; this is not App target admission or ordinary ground dash.

The whole-list control exposed a missing constructor-owned damage header on
Delphi's live held class669/state0 object. Its acquired cold constructor now
retains the shared passive damage owner once before publication. Eight original
PC constructions with poisoned free/template storage and varied class limits
confirm the allocation's zero store, independently of class/state copying.
This establishes initialization, not a damage callback or a zero fallback for
other health owners. Unknown Ripper health still refuses at its real reader.

One actual 25-actor owned search agrees with the full original PC selector and
eligibility callees on chosen identity, five selected-player reads and ordered
scalar/bounds accesses. All original headers remain unchanged and no modeled
actor read reaches an unspecified field. The controlled viewport, class/context,
caller kind/window, scalar and cached bounds remain supplied. Poisoned unread
comparison inputs never feed source providers. The installed control separately
checks a first tie, threshold rejection without bounds, typed pending publication,
missing health/scalar/bounds/selection, retained failed prefix, no replay, phase
guards and cleanup. Unacquired linked consumers still prevent physical admission.

Thirteen installed target/movement controls and three App scene/water/re-entry
regressions pass, along with 1,172 portable Rust tests and strict Clippy. These
are component/constructor checks; new rendered and Windows-device acceptance
remain separate. Actual mission selection, live scalar/bounds publication,
linked/proxy, override/authority, notification, sequence transport and post-world
display consumers still block ordinary dash. Prototype PS2 attribution remains
unknown after fresh lookups; no ABI/layout or corpus is published.

The exact common build at `3fcfa3e48183d60a317baefb2e58f4df3a8d4962`, GNU
executable SHA256
`3572bd197c4435dc284174fe1a4d2d00f9dd35c20e2fa557e7883be93d3ec15d`, also passes
the existing supplied-command full-slide route in 13.55s and two live-descendant
cancellation/fresh-entry cycles in 22.58s. Actual voices/draw owners retire;
14/28 cumulative particle assets release with none missing and no premature
voice stop. The inspected final image remains a partial water/back view after
retirement, not dust-pixel or pending-target rendering proof. This regresses the
partial common controller; it does not exercise ordinary dash, live cached-bound
production, Windows input or native complete-world scheduling.

## Combined main regression - 5 December 2026

Runtime `57fea9c06c803719d854378e5b2f510d169b4293` includes main `9ea3384`.
Its GNU executable SHA256 is
`324254c0ea2794af04f033eee9ee5b9cd5cdce73df7536d05bf18c5df46efcf9`.
Use the common menu: Preview tools -> Browse all missions -> Delphi first world
-> Yan, the Samurai Smartie. Escape skips the partial opening; physical WASD
(ZQSD on AZERTY), Alt, mouse look and configured right-mouse Turbo cover the
partial movement/jump/swimming path. Compatible user-supplied game data and an
external configured Delphi metadata executable remain required. Ordinary ground
dash, combat, spells and the complete campaign remain unfinished.

The exact executable passes the supplied-command full-slide route in 14.31s:
actual context/emitter, two descendant classes, real muted local voice, natural
voice/emitter/particle retirement and no premature generic voice stop. Two
further cancellation/fresh-entry cycles pass in 23.62s with both descendant draw
owners live. Tickets1/3 release all old entities/audio assets and 14/28 cumulative
particle assets, with no missing release. The inspected final slide image is a
water/back view after retirement, not clear dust pixels or alternate-display
rendering. Older gallery copies retain their own receipts.

The same build passes two common-menu-owned Kabuto movement/camera/standing and
running jump controls in 102.02s, with actual airborne/ground/effect recovery and
intervening menu/audio release. The final image is after recovery; scenery gaps
and lower-leg cropping remain visible. These controls supply key/mouse resources
and offscreen focus; they do not establish Windows input or native admission.
The separate ordinary Windows attempt launches the menu process but the automation tool
fails twice with `failed to activate captured window` before any input. The test
process is then stopped; Windows gameplay acceptance remains open.

Combined validation: 1,172 portable Rust tests, 29 installed Delphi/Kabuto/Mecc/
NPC/platform controls, strict workspace/all-target Clippy and 45 Python checks
pass. The private ten-member asset-free draft passes archive integrity checks;
its receipt-bound distribution assessment is still pending. No new public
download or complete-world/fidelity claim accompanies this regression milestone.

## Owned candidate health, context and action guards - 5 December 2026

Ordinary terrestrial dash remains refused in the App. The pre-physical candidate
filter now reads actual acquired actor headers, including the class limit,
exclusion byte and position. Health comes from existing live typed owners; an
unknown health owner never becomes zero. The selected-player identity remains
an explicitly required world callback, independent of owner/camera identity.
Health, selected context and preceding owner facing are resolved only when the
acquired branch reaches them. Special states do not require ordinary health.
The physics and busy-action guards also read the actual owner's current fields.

The installed viewport control now consumes these readers in place of its
scripted candidate/physics/busy booleans. A separate two-step owned control uses
controlled context, combat-state and exclusion writes, a distinct selected
player, cold/preceding caches, and unread poisoned health on an early rejection.
Twelve admitted decisions agree with the complete original-PC body and reached
class/dot callees on 24 return/selected-read values; original headers remain
unchanged. Missing health is separately checked as a required-service error,
including retained caller candidate, failed phase and refusal to replay.

These are field/decision controls, not hits, NPC AI, complete world timing or
App targeting. The twelve installed target/movement controls pass. Actual
mission selection, pending/linked selection, target scalar/bounds producers,
override and remaining item/authority services, notification, sequence transport
and post-world display consumers still need integration. Unsupported health stays
unavailable. The common runtime and older rendered receipts below retain their
own source identities; no new Windows download or rendered claim is made here.
Prototype PS2 attribution remains unknown after the fresh required lookup.

## Pre-physical normal-view geometry and item readiness - 5 December 2026

Ordinary terrestrial dash remains refused in the App. Its next source providers
now include the normal camera route during the running pre-physical caller.
Terrain uses camera angles; candidate collision independently uses the published
viewport origin/basis and the owner's preceding facing column. It reads no held
cache on that route. Constructor/start-copy columns do not grant current affine
readiness. The completed-frame APIs retain their existing guards.

An installed component control runs actual terrain and owned mesh queries over
three local/physical steps, checks separate terrain/aim points, nearest mesh
selection, both independent selector reads, cold/previous cache ownership and
clear. An inadmissible held cache does not block the camera route. Camera inputs,
override, pending/linked readiness and physical floor remain supplied; this
does not establish the native world caller or App targeting admission.

`delphi_item_query` implements eligibility and the effect-free availability
branches over actual inventory/physics fields. It preserves signed indexing
(including selection -1), lazy shared-override reads, the quantity comparison,
default rejection and the context guard. Special item queries still refuse at
their required world service. Returning availability does not execute an item.
The installed viewport control consumes these actual owned item services with
an explicitly supplied override, replacing its scripted item rejection.

Independent original-PC/Rust execution agrees on 576 eligibility and 282 admitted
availability cases: 1,716 selected return/read-count values. These execute the
complete original bodies for admitted paths without replacing callees. Source
and PC storage invariance are checked separately. Headers, payload, physics and
override words are supplied; full primary/world, initialization, x87 exception
state, input and fidelity remain unproved. Prototype PS2 attribution is unknown;
no raw name or demangling was selected, and no ABI/layout was transferred.

Next connect actual mission camera/geometry, pending/linked eligibility, shared
override and remaining item/authority services, then notification, sequence
transport and post-world display consumers. These source changes produce no new
rendered receipt, public download or live Pages deployment. The existing common
runtime's separately pinned launch and regression evidence follows below.

## Common-runtime pre-world display - 5 December 2026

The mission-owned driver now prepares `delphi_display` before physical/copy work,
using the actual preceding camera owner and shared mode. The water/landing entry
passes that same prepared state to the copy-history consumer. Channel startup
still follows an explicit preview lifecycle; it is not acquired native startup.
The ordinary entry's inactive display is retained rather than forcing an active
view. Post-world display animation, placement and rendering remain unconnected.

The three installed App entry/water/cancellation/re-entry controls pass with
current-frame gate and fresh-lifecycle checks. They use actual scene/camera,
resident and buffer owners, with supplied commands and no GPU or OS input proof.
The earlier failed assertions assumed the display was always active; the actual
entry camera state disproved that assumption without a production mode override.
Ordinary terrestrial dash still requires target/readiness, notifications and
sequence transport as well as the remaining display consumers.

Runtime source `07e935a`, GNU executable SHA256
`dcc77f37ca29d638d40467a43de97088e3f32b8e387e859d13a5e9bc16f6c6a6`, passes the
receipt-bound full slide route and two cancellation/fresh-entry cycles with both
particle descendants and render owners live. Actual muted voices and old draw/
audio owners release, with no missing assets or premature retained-voice stop.
The integrated gate is inactive on this actual normal entry (mode 0, view 0).
The inspected final image shows the partial Delphi scene; it is not dust-pixel,
post-world alternate-display or OS-input acceptance. No new public download.

## Pre-world display dependency - 5 December 2026

`delphi_display` now prepares the owned Delphi display snapshot from the real
source actor and its already loaded alternate specification. It preserves the
preceding display animation channels, keeps the source payload owned by the
original actor and exposes the acquired camera-owner/activity gate. Inactive
preparation retains the prior snapshot. Failed or replayed preparation is refused.
It does not run the separate Mecc subjective controller.

Four independent original-PC/source steps agree on 172 selected scalar/channel
values across active/inactive views and explicitly supplied inter-frame channel
writes. This is not a complete header, native startup or post-world comparison.
The installed movement controls now consume this producer instead of a supplied
successful display boolean; all three movement controls and the new installed
display control pass. Camera lifecycle, queries, notification and audio sequence
boundaries remain supplied in these component controls. Prototype PS2 attribution
remains unknown after the required lookup; no name or layout was transferred.

The common App still refuses ordinary terrestrial dash. Its native display
lifecycle and post-world consumers, target/readiness, notifications and sequence
transport remain incomplete. The later common-runtime binding and its separate
rendered regression receipt are described above.

## Retained slide runtime and cancellation - 5 December 2026

The common menu-to-Delphi application owns the retained slide context,
two-channel emitter, actual local loop voice, dust/rubble descendants, timed
physics and canonical retirement. The attachment consumes the effect's own
sampled reference after its animation tail, with the actual parent affine and
scale. The earlier parent-reference binding was incorrect and has an installed
ownership regression.

The live-voice control exposed a second integration bug: generic transport
retired the emitter's voice at birth because it lacked a presentation-position
mirror. Transport now recognizes the actual ticket-owned slide emitter and its
canonical constructor/callback position. This local lifetime lookup does not
establish spatial routing or native instance-owner equivalence. Earlier sink
start/exit-stop logs alone did not prove continuity; retain that counterevidence.

Build `9611552`, GNU executable SHA256
`e3f1918789fb3c2a352981a164f8807e88e8f0af4003b7188258d28cd33b9e90`, passes the
supplied-command Rstory1 bank/jump/slide route, natural context/voice release and
both particle retirements by step632. There is no premature generic voice stop.
Two early-emitter cancellation/fresh-entry cycles observe the exact live sink
owner. Two further cycles cancel with both source descendants and their render
objects present, after natural emitter release. All four use common menu
cancellation and fresh tickets, leaving no old mission entities, particle draw
owners, audio owners or missing released assets. The same executable passes the
water-jump/re-entry regression. These are supplied commands, not Windows input
or complete native world/cancellation-order fidelity.

The earlier `6798db5` side capture shows a small rubble fragment left of Delphi;
clear dust feedback remains visually unverified. It predates the transport fix
and is not sustained-audio evidence. Capture readiness is not pixel verification.

Separate original-PC controls agree on 478 staged-constructor words, 334 child
constructor words and four owner-selection frames / 32 fields. Constructor
normalizations and the CPU null-bank sound boundary remain explicit; these do
not compare a complete callback trajectory or establish original transport,
native world scheduling or pixel fidelity. The three installed slide controls,
1,143 portable Rust tests, 45 Python tests, Rustfmt and strict Clippy pass in their
stated scopes. Prototype PS2 attribution for these routes remains unknown.

Next: clear dust feedback, earned hard-landing feedback and actual fall-damage
consumers, then target/display producers, ordinary dash, HUD, combat, spells and
campaign coverage. No new public Windows download or completed whole-game
feature is claimed here; existing published previews retain their own receipts.

## Earlier landing selection and world consumers — 5 December 2026

The dry sword selector now has an explicit landing profile with externally read
animation rows and impact parameters. It preserves grounded unwrapped landing
priority, the mutable control/damage prefix and shared random state on late
refusal. A fresh original-PC comparison agrees on 160 cases / 196,000 words:
140 complete selector calls and 20 prefixes stopped at the required damage
body entry. Sixty cases execute real effect-context preparation. This does not
validate the damage body, a complete physical trajectory or native fidelity.

The common App driver now retains actual detached landing contexts, activates
the existing positional-impact actors and schedules their audio, drawing and
canonical retirement. Required fall-damage authority, damage execution and
owner-sound producers still refuse explicitly. The installed six-test App
entry/water/cancellation/re-entry suite passes. Rendered landing acceptance is
pending; small jumps reach the ground without an impact effect. The rendered
opposite-shore route reaches the higher bank through actual swimming and boost,
then stops at the explicit missing slide producer during the downhill jump.
The first remaining runtime blocker is this retained slide effect, followed by
an earned landing draw/audio/retirement passage and fall-damage producers.
No new public download or ordinary dash availability is claimed.

This failed rendered acceptance uses source `ba26d30` and GNU executable SHA256
`effab2d1757df84bfb580ec394990cc0e5a0c74a31917cadb68c9af10939a3e4`.
The supplied-command controls do not establish Windows input or native fidelity.

## Owned terrestrial movement component — 5 December 2026

`Session::advance_delphi_targeted_controlled` now composes the prepared local
target phase, active physical/history/copy tail, common post, typed reserve,
item activation, sword selection and zero-time ANM. It requires a distinct frozen
resource profile and actual display, notification and audio providers. Other
profiles keep their active-movement refusal. Only the consumed pending target
link is admitted; other candidate/highlight/item/proxy consumers remain guarded.

The actor retains its active target as a ticket-owned identity and its sound
sequence as a shared-pool handle. Raw target/sequence pointer slots remain zero.
Incoming-reference tracking includes the active target. Activation writes actual
velocity/force/cache, resolves current target and held fields, creates the pending
sequence and calls the required positional stop. Reserve resolves that retained
target on each movement call and interrupts the real shared sequence on retirement.
Completed prefix writes and held mutations survive a late refusal; replay is
quarantined. Active dry physics skips ordinary control-force production after
model/gravity, while keeping integration, placement, ANM and history.

Recovery uses an external sword animation definition and current command bytes,
including the nonlooping recovery animation, retained clip/mode and wrapped return.
The ordinary idle fallback was disproved for the retirement marker and corrected.
Eighty isolated native/Rust recovery cases agree on 97,800 complete header/payload/
request/RNG words. A separately constructed three-frame source trajectory agrees
on 2,781 selected owner motion, history, affine, animation, reserve, activation and
RNG words, including activation and the following active physical step. Native
observations remain expected outputs only. Its target/readiness, flat-world,
clock and command boundaries are supplied; it does not execute native perception,
global audio/world scheduling or a complete dash/landing trajectory.

Installed source controls also cover a real second actor, pending/active links,
the next reserve movement, copy-display ordering, a foreign pool, exhausted-reserve
retirement, retained late-stop effects and cleanup. Audio/display/notification
services are supplied CPU boundaries. The shared sequence update remains an
explicit separate pass. This component is not called by the ordinary App driver
yet. Landing effects/damage, real display/target/authority producers, combined
water scheduling, HUD and ordinary input/render/audio/cleanup acceptance remain
required. The checked Windows build below keeps its own receipt; no new public
download or ordinary dash availability is claimed.

## External terrestrial movement constants — 5 December 2026

`delphi_target_movement::Constants::read` now reads the immutable movement
scalars from the supplied debug-reference executable's initialized read-only
section. The PE parser checks section bounds, overlap and protection; the reader
refuses missing sections, unacquired layouts and nonfinite values. No constant
table or fallback values are embedded. Layout recognition is not authentication.
Retail/original constant locations remain unacquired.

A fresh complete original-PC movement callback comparison agrees on 512 cases /
623,104 header/payload words with Rust using this reader. Source inputs supply
actor/target positions, physical values and global rates, without supplying the
immutable constants or native expected outputs. Synthetic controls additionally
use relocated raw data and different scalars. This removes a metadata dependency;
the common App does not yet invoke active terrestrial movement. Actual target/
sequence lifetime, active physical/reserve/copy/landing consumers and ordinary
input remain open. The checked Windows build below retains its own receipt.

## Terrestrial target animation selector — 5 December 2026

`delphi_target_selection::select` implements the acquired living dry sword
target-movement branch. It selects movement/strike animations, clears completed
strike bookkeeping and preserves the old mode when the mapped animation already
matches. The serial reset remains a separate required store even without a new
animation request. `sword_target_movement` reads the two sword-column definitions
from the supplied executable and refuses inactive entries; no clip table is
embedded. Selection does not execute the attack notification, strike/hit body,
physical motion or sequence/reserve services.

Three isolated original-PC/Rust matrices agree on 96 complete selector cases and
117,218 header/payload/request words, with no RNG draw. They include retained
animations, wrapped strike completion with and without a new animation, and an
object flag ignored by this branch. Original cold actor state is restored before
each supplied controls/mode/wrap/current-clip case. These are selector boundaries,
not an owned full-frame trajectory or ordinary dash availability. The ordinary
mission entry remains closed to active terrestrial movement, and the checked common
Windows build below retains its own receipt. Landing effects/damage, real target/
sequence ownership and active physical/secondary/reserve/copy/HUD scheduling
remain required.

## Owned copy tail in the common frame — 5 December 2026

The checked MinGW source is `9f4aa317cfaee4400222e007327c4e7f09beec5d`, executable
SHA256 `c45ab707c0f279fa0bbdab17de5b49cb0c04f2d363b5ec1ad4a423893399731e`.
Launch `giants-rs.exe --mecc-menu --data-root YOUR_GAME_FOLDER`; Preview tools ->
Browse all missions -> Delphi first world -> Yan, the Samurai Smartie, then
Escape skips the opening. Physical WASD maps to ZQSD on AZERTY; Alt jumps,
mouse look and configurable right-mouse Turbo while swimming remain available.
Use `GIANTS_DELPHI_EXECUTABLE` for compatible external metadata when the
installation's executable layout is unsupported; see BUILD.md.

The common physical followup now applies `delphi_copy_history` through the actual
Session copy list before common post/secondary processing. It checks typed owner,
copy and held relationships, resolves the acquired first non-retiring held match,
and publishes canonical channels and completed prefixes. The previous final
constructor-array hide is removed. The ordinary inactive path hides the copy and
the actually resolved held object; it does not change a held object skipped by
that lookup. Display queries are short-circuited while inactive. A constructed
two-owner CPU control checks that behavior, active sampling with supplied history/
display, late-query refusal, preserved earlier writes and complete Session cleanup.

The same executable passes the supplied-command rendered shore route (54 boost
frames, 32 consecutive physical dry frames, restored held visibility flag and
actual muted owner-voice stop), the water-jump/re-entry regression (60 dry and
12 re-entry frames, two actual splash activations/voices), and two active-boost
menu cancellation/fresh-entry cycles with no remaining mission/audio owners.
The shore image was inspected; washed-out materials and held attachment pose
remain unresolved. Existing public images retain their own older build receipts.
Three 256-frame swimming/parameter/jump trajectories and the 128-frame sloping
shore trajectory still agree with native controls on compared owned cohorts,
RNG, requests and stops. Native outcomes remain expected outputs only.

This connects the existing inactive copy tail, not ordinary terrestrial dash or
rendered active copies. The physical entry still rejects active terrestrial
movement, and its display producer remains unprepared. Target readiness, typed
pending/active targets and sequence lifetime, active physical/secondary/reserve/
copy callbacks, landing behavior and HUD remain required. Supplied commands and
CPU boundaries do not certify OS input, full initialization or native fidelity.
No new public Windows download accompanies this dependency integration.

## Terrestrial dash copy-history dependency — 5 December 2026

`delphi_copy_history` implements the physical tail's bounded history search,
stored delay/fraction arithmetic, position and heading interpolation, shared
primary-channel selection and blend-history stores. An exhausted history hides
both the copy and its resolved held actor. A visible sample reveals only the
copy; it does not fabricate its held actor's separate update. Completed pose
writes survive a later unsupported selection, with enclosing replay quarantine
still required.

Two isolated original-PC/Rust controls agree on 1,280 and 1,920 copy-tail samples
(494,080 and 741,120 complete copy/held header words). Actual native branch traces
cover heading wrap, matching/changed clips, positive/zero transition weights,
inactive slots, matching-owner display suppression and 160 exhausted-history samples in
the second control. They use the actual cold copy cohort and native physical
history. Its captured history is an explicit input boundary to the independent
Rust sampler, not a source-owned full-frame trajectory. Physical pause, poses,
channels, active/display flags and clocks are supplied. This is a required dash
dependency, not ordinary dash, copy rendering or native fidelity. The common
physical driver still rejects active terrestrial movement; typed target and
sequence ownership, active force/secondary/reserve/copy scheduling and their
ordinary mission providers remain to be connected. The playable build below
retains its own receipt.

## Held boost through shore contact — 5 December 2026

Launch source `cac290bc381e2bf3943ab4e83559c996be0ab688` with
`giants-rs.exe --mecc-menu --data-root YOUR_GAME_FOLDER`.
The receipt-bound MinGW executable SHA256 is
`f692cec67e4d1333f9c6e68733bcd33469d1e0bab9f856839718521bbc5317c7`.
Use Preview tools -> Browse all missions -> Delphi first world -> Yan, the
Samurai Smartie; Escape skips the opening. Physical WASD maps to ZQSD on AZERTY,
Alt jumps, the mouse looks and the configurable right-mouse Turbo binding boosts
while swimming. Holding that request at shore now reaches ordinary ground
movement without refusing the retained request-bookkeeping state. F6 toggles
free inspection and Escape returns to the menu.

The native physical reset reveals the actual held child, clears the wet boost
marker/force flags and stops its sound, while retaining the request-bookkeeping
bit. Only the prepared swimming-boost profile admits that precise dry state;
other internal/force states and older profiles retain their guards. The bit is
preserved, not cleared to force ordinary selection. This does not activate the
terrestrial dash or certify the held object's attachment pose.

An independent native/source sloping-grid sequence agrees across 128 complete
compared cohort frames / 1,020,288 normalized words, shared RNG, requests and
independently captured sound-stop frames. It includes first dry contact and wet
re-entry, with initial pose/grid/time/commands supplied and a null native sound
bank. Rust owns its trajectory; native outcomes are expected outputs only.
The preceding three 256-frame boost/parameter/jump sequences are rechecked on
the changed source. These component controls do not establish native full-world
scheduling, rendering, audio or fidelity. Fresh prototype PS2 lookup assigns no
new exact PC identity or layout.

The receipt-bound common application then passes its actual mission-start and
opening-skip route, 54 boost frames and 32 consecutive physical dry frames with
the request still supplied. At step 405 it selects ordinary ground mode 5, the
held object's hidden flag is clear and the actual looping owner voice has
stopped. The normal camera and body continue; the image still shows the shallow
shoreline and washed-out materials. Same-executable rendered regressions pass
active boost, ordinary water-jump/re-entry and two active-boost/voice cancellation
and fresh-entry cycles with no remaining mission/audio owners. These probes
supply commands/menu requests and do not establish Windows input.

Validation: 1,135 portable Rust tests, 45 Python tests, strict all-target Clippy
and formatting pass. The new gallery image pins this build; earlier images keep
their own receipts. Next connect actual terrestrial dash, reserve consumption
and HUD feedback. Windows input, broader variants, held pose/full target/post/
world scheduling, materials, combat, campaign readiness and native fidelity
remain unfinished. This source candidate leaves .12.04.1 unchanged.

## Swimming boost in the common application — 5 December 2026

Launch source `5f2f40878e61229747ca4dd6fbb9d5d8147ac87d` with
`giants-rs.exe --mecc-menu --data-root YOUR_GAME_FOLDER`.
The receipt-bound MinGW executable SHA256 is
`6a0a76d2306c258e4ea32bb3d98af4e5e84b6f5c230cf93e6aa4ee809c8b09a9`.
Use Preview tools -> Browse all missions -> Delphi first world -> Yan, the
Samurai Smartie; Escape skips the opening. Physical WASD maps to ZQSD on AZERTY,
Alt jumps and the mouse looks. Right mouse, configurable as the Reaper Turbo
binding, requests boost while swimming. F6 toggles free inspection and Escape
returns to the menu. The terrestrial dash and its reserve/HUD remain unfinished.

The same owned player now connects the wet post-physical timer, acquired start
and sustained/directional animations, alternate water forces and owner-bound
sound start/stop. The wet timer cycle is distinct from terrestrial reserve
consumption. This does not activate the terrestrial turbo service or fabricate
an energy gauge. Completed stores and required sound effects survive late
refusal; the owner quarantines replay.

Receipt-bound common-application GPU probes supply commands/time after actual
entry/opening skip. The active sample reaches 367 driver steps and 48 actual
boost frames, mode 40, with the normal camera/body and a real looping muted owner
sink. The release sample reaches the first actual ordinary-swim selection and
stops that voice; its captured body blend is still in progress. Two further
cycles cancel while boost and both actor voices are active, then enter a fresh
ticket and repeat. Each return leaves zero mission entities, particle objects,
active voices and remaining audio assets. The first splash already expired
before cancellation; its six asset removals per cycle do not represent a live
boost particle effect. The final image is the ordinary mission selector.
An ordinary swimming-jump/re-entry regression also passes on this exact build.
These are supplied commands/menu requests, not Windows input or fidelity proof.

Three independent original-PC/source sequences compare 256 complete-cohort
frames each: direction/idle/release with installed parameters, a cycle with
explicitly supplied positive timer parameters, and jumping during boost through
water re-entry. All 6,121,728 compared normalized words, composing RNG,
splash/sound requests and independently captured stop frames agree. Native
snapshots are expected outputs, never inputs to the owned Rust trajectory.
Initial pose/grid/time/commands and TLS/request boundaries remain explicit;
active native world effects/render/audio and the complete primary are outside
those component controls. Isolated post/selection controls and a required-sound
refusal regression provide additional bounded evidence. Fresh prototype PS2
lookup confirms no new PC identity or layout.

Validation: 1,134 portable Rust tests, 45 Python tests, strict all-target Clippy,
formatting and the rendered controls pass. Next acquire and validate the ordinary
boost-to-shore transition while the request remains held, then terrestrial dash,
reserve consumption and HUD. Windows input, broader variants, washed-out
materials, combat, full target/post/held/world scheduling and campaign fidelity
remain unverified. Earlier gallery entries retain their own receipts. This
source candidate leaves the published .12.04.1 download unchanged.

## Ordinary jump out of swimming — 5 December 2026

Launch source `781014cf2b06abb61b997aea3202261881e7a2d8` with
`giants-rs.exe --mecc-menu --data-root YOUR_GAME_FOLDER`.
The receipt-bound MinGW executable SHA256 is
`295793da7c7e55de250897257d519c78da8cb2eb30971af8e3f3c6533c7b0b4c`.
Use Preview tools -> Browse all missions -> Delphi first world -> Yan, the
Samurai Smartie; Escape skips the opening. Physical WASD maps to ZQSD on AZERTY,
Alt jumps, mouse looks, F6 toggles free inspection and Escape returns to the menu.
Alt while swimming now reaches the ordinary jumping animation and returns to
swimming after the fall. The first dry secondary preserves concealed held state;
the following physical reset reveals it through the existing service.

The rendered common-application control supplies one jump after 32 actual wet
frames, releases it, observes 60 dry frames and 12 wet re-entry frames, and captures
the second canonical splash at step 391. The normal camera and evaluated body
follow the same player; the first effect retires and two actual muted owner
voices start. The log also observes the player above the water plane during the
arc. The dashboard display copy pins this exact executable. Commands/time and
opening skip are supplied, not Windows input; no pose/contact/result is injected.

Two independent original-PC/source controls compare 256 complete-cohort frames
each, idle and forward swimming jump, including animation, held visibility,
reference caches, payload, named splash preparations, sound selection and shared
RNG. Each compares 2,040,576 normalized words without a difference. Initial
pose/grid/clock/commands and TLS/request boundaries are explicit; active native
world effects/rendering/audio are outside those CPU controls. Specialized aquatic
jump modes are not established by this ordinary jump. Fresh prototype PS2 lookup
remains uncertain and confirms no new PC identity or layout.

Validation: 1,133 portable Rust tests, 45 Python tests, strict all-target Clippy,
formatting and the receipt-bound rendered control pass. Earlier splash/shore and
menu-cycle results below retain their own executable receipts. Windows input,
turbo/energy, combat, washed-out materials, full primary/target/post/held/world
scheduling, campaign readiness and native fidelity remain unfinished. This source
build is outside the published .12.04.1 download.

## Rendered live-splash menu cycles

The latest lifecycle build is source
`7d26fa5633b4d08585ad9b2cb17cc80e050e7416`, MinGW executable SHA256
`4cea6fb6be793c8af858a7e4fd153ce027b38cb867090d18f0e827e000fc76b3`.
A receipt-bound rendered control uses actual mission entry/opening skip and the
same supplied movement/jump route, then requests normal menu cancellation while
both the particle draw owner and actual muted actor voice are still active.
Two distinct tickets complete this path. Each return leaves zero mission
entities, particle objects and active actor voices; actual asset-store removals
advance from six to twelve with no missing owned handle. The final image shows
the ordinary mission-selection menu. This verifies the rendered lifecycle under
supplied commands/menu requests, not Windows input or general VRAM reclamation.
The earlier splash/shore gallery images retain their exact `6dc2a59` identity.

A separate real-window attempt on that earlier `6dc2a59` executable observes the
menu, but Computer Use cannot activate the selected window, including after a
fresh selection. No successful keyboard/mouse interaction is established.
Ordinary Windows input remains unverified; the next common missing action is
jumping from the water, before deeper turbo/energy/combat work.

## Rendered water-entry splash source candidate

Launch a build from source `6dc2a59531a7be0a5dded4dcdebf82acaf2425fb` with
`giants-rs.exe --mecc-menu --data-root YOUR_GAME_FOLDER`. The exact checked MinGW
executable SHA256 is
`ee49e77e57980e244da6bde7f0826e7ed9fbe670efbe2405820a21b2de6736ee`.
Enter Preview tools -> Browse all missions -> Delphi first world -> Yan, the
Samurai Smartie, then Escape to skip the opening. Physical WASD maps to ZQSD on
AZERTY; Alt jumps, mouse movement looks, Escape returns and F6 toggles free
inspection. The source-owned ground jump into water now creates the real splash.
Jump while already swimming, turbo/energy and combat still need their producers;
this remains a bounded preview, not complete Delphi gameplay.

Two receipt-bound common-application GPU probes supply only commands/time after
the actual mission start/opening skip. The splash capture reaches 299 driver
steps, 12 wet frames and ten positive source-alpha samples. The shore capture
reaches 503 steps, 215 wet frames, splash expiry and the first physical dry return;
its land animation blend is still in progress. Both start the actual owner voice
with the real audio plugin at zero volume. The voice follows Delphi's completed
position using her actual normal-camera output. Gallery display copies retain
this exact source/executable identity. Washed-out body/water materials remain
visible discrepancies; no native pixel/audio-fidelity claim follows.

The driver registers the real named context, selects/submits the owner sound,
then activates the canonical detached actor in a later host world phase. Shared
world services, SKN/ANM positions, vertical fade, particle renderer and guarded
expiry own the effect. Host frame cadence and the explicit portable finalization
policy remain distinct from native whole-world scheduling. Source lifecycle
controls cover 42 drawable effect frames, gradient/expiry, cancellation with the
effect still live, resource cleanup and fresh entry. These cleanup controls do
not establish rendered menu-cycle reclamation or Windows keyboard/mouse input.
The later lifecycle build above checks rendered menu cancellation/re-entry;
Windows input remains unverified. Ordinary water jump precedes deeper turbo/combat
work. This source candidate is outside the .12.04.1 download.

## Acquired request and constructor ordering

The optional `Session::advance_delphi_water` profile places its named effect
consumer after first ANM/model/gravity and before wet control forces, then uses
one composing-stream draw for the owner sound. Active construction stays in the
later world phase, preserving its additional random draws after the player sound.
An independent native/source constructor control agrees on 46 numeric header
words, 65 payload words and preparation/player/active RNG order; actual origin
and fade pointers retain typed Rust ownership rather than copied addresses.

Two independent original-PC/Rust trajectories agree over 128 frames each,
including complete owned character cohorts, effect-request position, the five
source-program preparation draws, following sound selection and final RNG.
The native helper returns an allocated effect context; the unchanged first word
of its request argument is not its return value. Both controls use supplied
initial height, static deep terrain, fixed clock and commands. The native sound
bank is absent; Rust records submission at that explicit boundary. No active
effect tick, audible backend, GPU or complete world fidelity follows.

An installed failure control registers the actual source effect context, refuses
the following sound, retains that context and consumed random prefix, quarantines
the unfinished physical owner and refuses replay. Refusing effect creation does
not consume the following sound-selection draw. Cleanup and fresh ownership are
checked. Retaining those request effects does not claim exact native error-path
parity for the incomplete character body.

The former registration-only blocker is connected by the rendered candidate
above. The generic mixed-effect simulator still refuses unsupported render
services; this bounded canonical particle does not remove that guard. Retain the
older numerical controls and swim/shore build receipts with their own scopes.

## Ordinary swimming source candidate

The common mission-owned physical driver now consumes actual wet contact,
ordinary global force parameters and user-supplied sword swimming ANM resources.
It uses the same actor, terrain/static collisions, animation contexts, random
stream, evaluated meshes and retained normal camera as ground movement. Entry
conceals the actual first live held child in owned list order; dry reset reveals
that child and submits its positional stop through the common ticket/owner audio
queue. No successful backend operation is inferred from that submission. Living
owned health makes visibility independent of the still-unbound opaque shared
view mode; exhausted health requires an actual mode and refuses without one.

Private original-PC controls and independently constructed Rust cohorts agree
across 16 idle wet frames, 128 persistent idle/movement/release frames and 128
static sloping-shore frames. The last control observes real dry contact and
water re-entry, with matching owner-bound stop-request frame order. It executes
the original stop helper with an observed absent sound bank; it does not prove
an audible backend. All actor headers, Delphi payload, reference caches, ordered
lists and final random state are compared. Initial submerged pose, static grid,
clock, commands and host resource/TLS providers are explicit supplied boundaries;
no per-frame pose, contact or animation result is injected. Prototype PS2
attribution stays unknown and imports no ABI or layout.

The installed Rstory1 source entry control now crosses the actual shoreline,
executes 235 wet frames and returns to land, checks the stop request's exact owner,
then cleans up and enters afresh. Its commands/time are supplied and its renderer
uploads do not establish GPU or Windows input acceptance. Separate rendered
water/shore probes use the ordinary driver and never acknowledge mission readiness.
Required splash still refuses; water jump, turbo, active context retirement,
combat and full primary/world scheduling remain separate. The earlier frame-246
refusal below records the previous dependency state, not this slow-entry result.

Source `95bbbb1` now has two successful receipt-bound GPU probes: 278 supplied
driver steps reach 32 wet frames, and 482 steps reach first dry contact after
235 wet frames. Both use the ordinary opening skip, retained live camera, actual
body uploads and common audio queue consumer, with zero matching active stop
voices. The inspected shoreline image retains the in-progress animation blend;
materials/water rendering remain visibly incomplete. The capture gate now
recognizes the owned live camera. Earlier failed diagnostic runs remain private.
The Windows menu renders on this same executable; fresh window selection and
activation recovery still fail with `failed to activate captured window`.
This establishes no new Windows input or audible acceptance, and no new preview.

Combined source `6bc36c2` repeats both rendered probes and the installed shoreline
and re-entry control after merging the latest guard-barracks main. Its receipt
and qualified gallery copies supersede the display selection above without
changing the earlier evidence. The Delphi swimming kernels are unchanged by the
merge. It passes 1,129 portable Rust and 45 Python tests, strict Clippy and format.
New OS input, splash, turbo and complete mission/fidelity acceptance remain open.

## Water-contact decision component

Intermediate dependency only: `delphi_water::plan` prepares the acquired PC wet
physical caller's splash request and two possible force-parameter profiles. It
consumes the actual preceding/current contact flags and the vertical velocity
saved before integration, uses a strict threshold, and places the splash at the
current horizontal position with zero height. The alternate profile follows
control bit 0x8000; its actual live producer remains separate. Global parameters
come from the user-supplied data through the checked scalar reader.

A 256-case original-PC decision control covers dry/wet and preceding contact,
threshold boundaries, unrelated flag bits and distinct parameter values. It
observes 26 required splash submissions and 128 wet force-call argument sets,
including the explicit contact override. Native execution stops before the
splash/force callbacks. The force continuation is a separate supplied-register
slice after the sound boundary; it does not execute or acknowledge splash,
sound, random draws, force application, ANM or a complete physical frame. Rust
agrees on the selected parameters and splash positions within those boundaries.
Earlier private harness attempts are retained; their incorrect stack boundary
did not establish a no-splash behavior.

The physical component now uses this decision to identify its missing immersion
services and retains its refusal before publishing a completed wet frame. Water
animations, held-equipment transitions, splash/audio transport, the full schedule
and actual swimming remain required. This does not change the last tested local
ground-motion build or the published download. Prototype PS2 naming was searched;
attribution remains unknown, without importing prototype signatures or layouts.

The source shoreline route exposed an overbroad camera refusal at physical frame
200. `delphi_camera_floor::sample` now distinguishes the acquired PC branches:
an actor with personality bit one, exhausted health and position below zero
keeps its eye at least four units high without querying terrain. Other admitted
subjects, including living Delphi below zero, use the ordinary terrain policy.
The actual skip-floor input retains its separate bypass. A 512-case original PC
branch control executes the real personality predicate, stopping before terrain
queries or distance updates; it matches the Rust decision and retained/clamped
eye height. It does not compare the complete normal camera or renderer.

The shared normal camera supplies personality/maximum damage from its owned
actor and accumulated damage from that actor's physical component. Interfaces
without an explicit health owner retain their earlier below-water refusal.
Subsequent direct motion calls after any camera failure now refuse before
advancing again, retaining an already completed physical snapshot. The installed
source route and cleanup checks remain supplied-command integration evidence,
separate from the last local Windows build and successful playable swimming.

With that camera consumer connected, the same source route reaches the physical
immersion refusal after completed frame 246. This slow entry requires no splash;
its selected force parameters come from actual global data. The last completed
snapshot remains retained privately but is no longer advertised as current after
the failed physical phase. Repeated direct calls cannot advance it. The control
also checks a fresh successful entry after quarantine and retained invalid
projection. No wet-frame completion, animation, effect or audio is acknowledged.

Select and resume work under the shared [gameplay-first
objective](GOAL_GAMEPLAY_FIRST.md). Prioritize the ordinary player-visible path and
its first missing caller/consumer before rare variants. Dated controls and
next-acquisition notes below retain their evidence scope; they do not override the
current delivery priority in `BACKLOG.md`. A handoff must identify the exact
testable build and normal controls, or state "intermediate dependency only" and the
next runtime blocker.

Further native acquisition and implementation follow the central
[reconstruction method](RECONSTRUCTION_METHOD.md), including prototype PS2 name
lookup and separate PC identity, aliases, platform differences and attribution.

## Generic player entry before character activation

`player_shell::Factory` retains the acquired class0/state7 actor without a
fabricated body specification or payload. Its single-use entry applies the view
command before world pose/history, then requires the real camera update. The
controlled identity remains distinct from the current camera owner; completed
stores and service failures survive without replay. Ordinary modeled actors
retain their existing specification requirements.

The installed three-context control checks owner separation, command failure,
pose/history ordering, retained camera-provider refusal and clear/re-entry.
This is an intermediate dependency. The App's collapsed Delphi body inspection
does not execute this sequence or reuse its identity through character retyping.
That missing entry contract cannot be replaced with a late projection reset.
See BACKLOG.md for the remaining runtime producers; no playable Delphi or new
confirmed prototype PS2 attribution follows.

### Cold shell replacement with the same identity

`delphi_special::Factory::retype_player_shell_with_projection` binds the acquired
fresh generic shell to Delphi without allocating a second live player. It
preserves its Id, pose/history, inherited context and common registration nodes.
Projection precedes history, special children and initial animation; the root's
class-specific registration follows them. Copies and held bindings inherit the
actual parent context. Resource staging precedes replacement, and later failures
retain the same owner and completed effects while refusing replay.

Two original PC component observations agree with Rust on 9,502 cohort-field and
root-payload words, contexts and fifteen ordered lists at three checkpoints.
They distinguish a newly selected camera from a retained prior camera. The
generic entry stops at its required lens/reference provider boundary; type
activation then runs as a separate component. Pose, prior camera, viewport,
disabled animation blending and the external projection sink are supplied.
This does not complete persistent startup, rendering or ordinary input. Installed
controls separately cover enabled blending, exact common node retention, no
second root allocation, projection/late-child failure, replay, foreign/stale
identities and cleanup. The following held-placement service separately acquires
the inherited local context; constructor agreement alone did not establish it.
Attribution remains unknown under the pinned PC and
prototype PS2 identities; no ABI, recovered name or readiness is inferred.

### Normal camera across cold type activation

`player_camera::Normal` connects the required generic-entry camera callbacks and
type-projection callback to the same borrowed mode, selected-owner and pose/chase
states. The generic actor uses the external default coefficient record; Delphi
uses its actual class record after replacement. No new camera history is created
at the character switch. Each projection queries the current viewport/depth
provider, including caches changed by the preceding view. Real world queries
and projection/view sinks remain required. Views carry the actual Session Id.
Completed matrix/state effects survive a later failure; subsequent work refuses.

One original PC sequence agrees with the binding on five projection matrices,
three view matrices, all four root-field checkpoints, lens requests and retained
chase values. It runs generic startup, same-Id activation and two following Delphi
camera invocations with live depth-cache feedback. Normal context, fresh chase
initialization, pose, clock/input, a flat terrain grid and empty mesh world are
supplied. Original math and CPU viewport writers run; device submissions are
captured. This validates the component connection, not an ordinary App entry or
graphical fidelity. Installed failure controls additionally retain terrain,
projection and view-transport failures and reject replay/retired identities.

This binding admits only the local negative-reference ordinary mode-zero view.
The caller must establish direct angles and exclude authored/forced/alternate
world, shake and scaled-input branches. Global startup/reset provenance, actual
ordinary-world providers and App scheduling remain upstream, followed by the
player primary/physical/held-copy/input loop. Reusing confirmed common camera
kernels establishes no additional prototype PS2 attribution or gameplay claim.

## Evaluated body consumer - intermediate dependency

F7 in the ordinary free-camera inspection now returns to the loaded Delphi
body's declared-start inspection view. The same common body renderer is used;
R resets this view. No replay is needed for this initial-body inspection, and
no native projection reset, ANM phase, character retyping or playable admission
is acknowledged by focusing the camera. The evaluated live-frame consumer below
still requires its actual completed phase. Preview .11.1 verifies two actual
F7 inspection entries, R reset, native F9 capture and clean return on the exact
common executable; this does not validate the live-frame consumer below.

`player_body::Prepared::from_delphi_frame` consumes a completed, unfailed owned
Delphi phase, its actual ANM epoch, current references and affine. It runs the
existing shared model-buffer producer at that epoch and prepares the same body
draw data used by initial inspection, including the no-normal route. It creates
no scratch epoch and does not advance channels, history or initializers.
Snapshots retain frame/epoch/cache provenance and become stale when another
actor replaces the shared model buffer. Cold, failed and future phases refuse.

The installed controlled-phase check follows changing deformed positions across
movement/jump steps and exercises two real actors sharing a model. Its commands,
time, flat terrain and world services remain supplied. This is a source-level
producer/consumer connection, not graphical or ordinary-input verification.
The common App still publishes its initial inspection snapshot; its actual
Delphi controller/scheduler must call this consumer after the completed phase.
Ordered startup camera/projection, full primary, held/copy placement and ordinary
menu/input/return/re-entry remain open. No new image or preview is claimed.

## Shared owned look angle - producer/consumer dependency

The acquired player prefix now publishes the separate zero look angle before
projection. Raw class construction and special-only initialization leave that
value unavailable; it is not inferred from body rotation or model scale.
Delphi's physical cycle imports the current owned look angle on entry and
publishes its retained result. Ordinary camera reads that same current field,
so a mode command after physical evaluation reaches the camera immediately and
the next physical invocation. The class's body pose and look remain distinct.

A source-backed control applies a common camera command after a completed
Delphi frame, checks both ordinary camera consumers, then advances physics with
zero look input and checks that the command's angle is retained. Mode/owner,
projection sink and flat terrain remain explicit control inputs. The expanded
three-original-activation comparison agrees on 84 pose/history/body-scale/angle/
look words; the earlier 78-word checkpoint record keeps its own scope. Actual App
startup/owner/mode/device binding and real input remain open; no new capture,
download or playable admission follows from this service connection.

## Ordered pre-special projection checkpoint - intermediate dependency

The cold factory now offers `construct_player_fields_with_projection` and the
declared factory offers `construct_declared_with_projection`. Their required
`ProjectionReset` service runs after the actual owner is published and before
history transfer, special children and initial animation selection. The callback
sees the unchanged supplied shell history and new class header; it does not
implicitly replace the separate current camera owner with the controlled actor.
Three original activation controls match 78 targeted pose/history/scale/angle
words before projection and after special initialization. The original entry,
profile/reset and history bodies execute with supplied frame/equipment/viewport
inputs; device submission remains captured. This is not full-world equivalence.

`Attempt` retains projection state and the actual constructor Id through errors.
Source-backed controls exercise current-camera/controlled separation, an explicit
projection failure before history/special, and a late special-resource failure
after completed projection/history. These are host failure-retention checks, not
native exception parity. A completed callback acknowledges only that service;
it does not establish a renderer, world admission or gameplay fidelity.

Common mission staging records `Pending` for its collapsed diagnostic path. The
existing diagnostic group cannot be promoted by applying projection after its
children already exist. Ordinary entry must use the ordered factory with actual
shared camera owner/mode and device providers on a fresh lifecycle. Those App
providers and the first complete primary/physical/input/live-animation loop
remain open. The existing body image and published .8 download keep their earlier
source identities; this checkpoint adds no ordinary controls or new capture.

## Initial body in the common renderer - diagnostic only

The declared Delphi owner now feeds the shared initial-player body renderer.
An immutable scratch evaluation of its actual current channels supplies body
positions without publishing world ANM epochs, reference/affine caches or physics.
Known absence of mesh normal definitions takes the existing no-normal draw route;
models declaring normals still propagate preparation errors. The retained player
Id and current snapshot are checked before drawing, and stale/retired snapshots
cannot replace the current player.

Source `f4795de0de5dd43109e4a1f04f48f617950bd0da` has an exact receipt-bound common
MinGW build. Its silent offscreen Rstory1 menu-request inspection produces a
visually checked Delphi body image using the declared-start diagnostic camera.
The held object, live animation and real input are not connected. A same-build
Kabuto GPU regression keeps its lit body visible with the existing cropped
inspection framing. Installed Delphi/Kabuto construction and second-entry checks,
948 workspace Rust tests (139 ignored), strict Clippy, Rustfmt and 43 Python tests
pass. The new display copy is pinned in the dashboard gallery; the downloadable
preview remains independently pinned. No projection reset or gameplay readiness
is acknowledged. Next connect actual projection and the complete first primary/
physical/input driver, including held/copy placement and live animation, to this
same owner. Check contact/water prerequisites without forcing a dry spawn.

## Declared mission construction and next playable blocker - 10 November 2026

Construction is connected to common mission loading; ordinary Delphi controls
remain unavailable. `delphi_declared::Factory` now selects the actual kind-3
source marker and stages the acquired player/held/copy group. The mission loader
retains its exact constructor identity, including after a later initializer
failure, and keeps Mecc/Kabuto preparation separate. The constructor's projection-
reset requirement is retained with the role binding. Constructor shell history
comes from the actual class template; declared placement does not establish
native relocation parity. Next connect projection reset, first animation/render
and the supported physical/camera/input driver to this same owner. Check actual
start/contact/water requirements before choosing the first supported action;
never change the spawn or force dry state to avoid a necessary dependency.

The source-backed App control creates a real menu request with an explicitly
supplied all-unlocked test mask, executes the common spawn, checks actual declared
placement and held/copy ownership, then clears and re-enters with a new ticket.
Duplicate-class and foreign/retired identities cannot replace the bound player.
A missing factory remains an explicit blocker. A separate actual constructor
control retains the published owner after a supplied late child-resource failure;
this is host failure retention, not native exception equivalence. These controls
use no window, GPU or real keyboard/mouse input and do not prove campaign unlocks,
visible Delphi rendering or playable readiness.

The authored Delphi callback now writes `camera_override::State<Id>`, shared with
the actual common mode/force selector APIs. Its matrix/clear writes and target
route therefore consume one override object rather than two independent flags.
Original protocol controls match 512 supplied programs /81,920 selected words;
installed controls cover authored activation, clear and failure with that same
object. Startup and actual viewport pose/epoch producers remain unbound. See
[OWNED_CAMERA.md](OWNED_CAMERA.md) for the precise scope.

## Running held-route terrain provider - 10 November 2026

`Session::trace_delphi_prephysical_held_terrain` now executes the shared static
terrain sampler from the running caller's cold or preceding-frame held ray.
`mecc_aim::terrain_trace` exposes the original helper's written point separately
from hit presence and clipping distance. A miss keeps the last visited point,
while the returned distance may have advanced beyond range; these must not be
recombined into an endpoint. Existing `terrain_ray` callers retain their original
hit/distance interface. If no sample ran, native output locals remain unacquired
and the new Delphi provider refuses without manufacturing a point.

Across 384 finite Double53 original-helper controls, all 2,304 hit/distance/point/
query-count words agree, including 231 hits and 153 misses. The original sampler,
refinement and output writer execute with an explicit flat-plane/height provider;
this comparison does not execute the terrain-height body. Installed checks use
three actual terrain resources through the shared reader/query and actual owned
cold/previous held caches and candidate geometry. Late query failure retains the
terrain write and quarantines replay. Camera, items, time and the physical floor
remain supplied in those checks; this is not a complete selected mission turn.
Viewport/camera production, ripple, linked/item lifetimes, active movement and
ordinary world/menu admission remain open. No new visual or gameplay claim follows.

## Pre-physical held-cache provenance and candidate geometry - 10 November 2026

`Session::delphi_prephysical_target_ray` reads only during the running local
caller. Its first turn requires the acquired complete cold group, unchanged
zeroed owner/held header caches and the actual unsampled zeroed held reference.
This produces a zero ray without publishing an evaluated affine or substituting
an identity pose. Later turns require the preceding completed physical and held
placement, with actual binding, channel and reference checks. The returned source
identifies the cold constructor or previous frame explicitly. Missing placement,
early cache/reference production, foreign owners and out-of-phase reads refuse.

`query_delphi_prephysical_held_target` connects that ray to the real shared
population, predicate, bounds, mesh and vertex services. Rejected/self candidates
need only their headers; accepted geometry retains its existing preparation
guards. The ordinary completed-frame query and affine readers remain guarded.
Four retained original source-loop cache/output samples and 768 earlier supplied
cache contexts agree on all 4,632 ray words. Installed controls cover cold and
successive previous-frame sources, actual evaluated held references, two placed
source-backed candidates, retained failure quarantine and cancellation. The
geometry/population is real; terrain, view and remaining caller services in these
controls are scripted. Full viewport/current-camera and terrain providers,
linked/item lifetimes, active physics and ordinary world/menu admission remain
open. Prototype PS2 attributions remain unknown; no visual result is asserted.

## Owned pre-physical target phase - 10 November 2026

`Session::advance_delphi_local_target` now captures the actual actor's scalar
fields and typed target slots, executes the caller kernel over required
Session-borrowing providers, and publishes its retained point/control/readiness
state. The frozen `Resources::with_local_target_phase()` profile requires this
producer before even its first physical frame. The next physical frame consumes
the prepared phase once. Repeated,
skipped, running or failed phases are refused. Linked consumers remain unbound;
the existing dry component refuses those relationships before motion rather
than dropping them. Other actors' typed targets and actual constructed proxies
are protected by the shared incoming-reference query, including partial outputs
after a failure. Native pointer fields remain zero; Session identities are never
encoded into those bytes.

Installed-data controls cover publication followed by physical consumption,
stale/replayed frame refusal, retained cooldown/terrain writes, real proxy
construction after a late linked-provider error, reference protection, mission
cancellation and reconstruction without restoring retired owners. Geometry and
linked decisions are explicit test providers, with a recorded sound-request
sink; these are ownership/component controls, not normal perception or audio.

A separate 256-turn original-primary trace identifies all sixteen movement
activation calls in the item phase, after physical processing. The no-readiness
call returns without activation. The owned component now reaches the required
movement-action refusal after retaining the actual physical frame, rather than
claiming activation occurred before that frame. Complete activation/active
physics, real geometry/camera/item providers and the ordinary primary/world
schedule remain required before menu admission. Existing completed-frame query
guards and the public preview remain unchanged.

## Local target and readiness caller - 10 November 2026

`delphi_local_target::advance` implements the local primary caller's state
production before authority-driven selection/input. It preserves local-only
resets, cooldown/control handling, proxy hiding, suppression gates, separate
terrain and candidate queries, two independent view-selector reads, eligibility,
display aim, pending selection, item availability, movement readiness and the
highlight/action gates. Candidate, highlighted, pending, item-target and proxy
identities remain distinct. An item query can replace its own target even before
a later error. Terrain, query and displayed points also retain separate lifetimes;
linked preparation can change the query point without recomputing the earlier
display aim.

The inline unlinked readiness calculation retains the wide squared distance
before the power/rate comparison. The acquired linked helper instead stores and
reloads that distance as `f32`. Reusing its rounded prefix for the inline caller
would change readiness near the reserve boundary. The original arithmetic runs
in 465 cases of a 2,048-context caller control; 27 distinguish the two profiles.

Across those contexts, Rust matches 47,104 projected state words and 16,978
ordered service/read events. The original caller instructions execute with
supplied geometry, view, item, linked-preparation and final range providers;
their bodies are outside this caller comparison. The original local-clock and
inline distance/power bodies execute within the declared ordinary clock profile.
Inputs include fixed owner headers, current selected-kind/item words and
supplied target/proxy identities. Native controls also check that other payload
words stay unchanged. Rust failures injected at every tracked provider position
retain the corresponding original caller prefix; separate tests preserve
partial terrain, linked and item-target writes. This is host error retention,
not native exception/fault equivalence.

The owned pre-physical publication above now binds this kernel's scalar state,
frame identity and typed references. Real geometry/camera/item providers, wider
linked consumers, active targeted physics and the ordinary callback schedule
remain required before comparing full primary/world turns or enabling Delphi
from the menu. The earlier completed-frame query APIs keep their guards. No new
prototype PS2 attribution is confirmed. The public preview and live Delphi
availability remain unchanged.

## Shared dependency order and attachment phase - 10 November 2026

`Session::order_common_dependencies` adds the acquired post-primary ordering
pass to the common owned actor list. An actual attachment parent takes priority;
state-62 copies otherwise use their typed source owner. The pass selects the
parent's newest reverse registration, leaves dependents already after it in
place, and captures each successor before moving a registration. It preserves
registration identities, reverse memberships and every other list. Duplicate
registrations use the acquired object-identity suffix search. A finite host
budget bounds malformed dependency cycles; it is not a native limit. Errors
retain preceding moves and quarantine common traversal until cleanup.

All 1,024 original-PC/Rust controls agree on final object and registration order
with supplied acyclic graphs, permutations, duplicate registrations and parents
registered only in another list. Reverse memberships and the other list remain
unchanged. Synthetic ownership/failure controls and an installed-data cold
Delphi group check cover typed relationship precedence, retained partial moves,
foreign owners, cleanup and reconstruction. The latter deliberately permutes
registrations; it does not certify ordinary world scheduling.

A separate native-only acquisition executes four whole-cohort first passes,
then the original deferred/subjective guards, dependency pass and attachment
pass. It observes 22 actors and establishes that held placement follows the
primary/secondary/animation pass. Constructor-zero caches, evaluated reference
buffers and later placed caches are distinct states. Time, flat terrain,
commands/preferences, explicit position-history refresh and projection/OS/TLS
boundaries remain supplied. Later world passes, Rust whole-turn equivalence and
normal startup producers remain unverified. No new prototype PS2 attribution is
confirmed. This source-only service enables neither live Delphi nor a new
preview feature; target/readiness publication and active physical movement remain
the next controller prerequisites.

## Proximity continuation and full-primary diagnosis - 10 November 2026

`delphi_proximity::advance` preserves the periodic common-list interaction
continuation: authority, global-time subtraction, a stored narrow countdown and
its wide negative comparison, ordered state/context/damage/anchor filters, and
the first nearby candidate. A candidate with the existing control bit also ends
the walk. Missing candidates clear only that bit; completed scans reset the
countdown. Requests require the actual interaction and transport services.

Across 2,048 native controls, Rust agrees on 2,024 returns and 24 stops at the
first required action service, including 7,656 tracked read/helper events. The
original authority, time, anchor and squared-distance helpers execute. The
supplied candidate model has an unbound reference slot and cached affine anchor;
bound-reference composition and actual geometry freshness remain upstream.
The 14 local-selection and ten notification stops do not validate successful
alignment or network/activation effects. Rust required-provider failures retain
completed timer stores. Invalid-input/fault equivalence is not claimed.

`Resources::with_proximity_continuation` and
`Session::advance_delphi_proximity_controlled` compose the acquired continuation
after items and before secondary/zero-time ANM in an explicit component profile.
The common owned population is walked; state102 current interaction providers
remain refused. Source-backed checks cover profile mismatch, a persistent
countdown, retained late failure, replay quarantine, clear and re-entry. This
sequence matches 256 original component iterations over all 22 actor headers,
reference caches, owner payload and ordered lists: 2,040,576 normalized words
and the final shared RNG state agree. Time, commands/preferences, flat ground,
metadata and a recorded sound-stop request sink are supplied. Voice execution,
a complete primary/world turn and visual fidelity remain open.

A separate native-only control now executes 256 complete original primary bodies
after retained construction/physical initialization and generic entry, with the
declared flat-world/view/projection and OS/TLS boundaries. Paired same-input
component runs show a different trajectory once the whole primary produces
readiness and activates movement. One inherited component-harness zero-readiness
assertion stopped an earlier acquisition; removing that assertion allowed the
original outputs to persist. No original state was forced or corrected.
Full-primary Rust comparison remains pending. The next work is phase-correct
local target/aim/readiness publication, active movement/physical composition and
the remaining primary continuations before ordinary menu admission. No live
Delphi control, capture or new download follows from these controls. Prototype
PS2 attribution remains unknown; detailed records and inputs remain private.

## Auxiliary-request prefix selection - 10 November 2026

`delphi_auxiliary_prefix::select` acquires the source-ordered request selection
before the physical/secondary phases. Authority runs before the command-button
and response gates. The command word is separate from actor control flags.
Inactive gates do not read the auxiliary relationship. An active relationship
loads the specific list12 head and auxiliary state, then searches in source order
for the first related class-matching actor with a nonzero request mode. State
handle loads precede the candidate filters; the selector does not skip required
reads because a later predicate would reject the candidate.

With supplied session/peer, actor/header and linked-list snapshots, 2,048
original-PC prefixes agree with Rust: 1,890 exits and 158 selected requests,
including the order of 4,410 tracked field/list reads. The original authority
helpers execute. Each original prefix stops before the selected action, or at
its branch exit, and writes no actor state. The comparison does not cover every
machine read or the enclosing complete primary turn.

Rust additionally checks 4,410 injected required-provider failures and 336
snapshot-budget refusals. These are ownership/refusal controls, not native fault
or cyclic-list equivalence. State handles do not establish initialization or
current geometry. A returned request still requires its actual action services.

The common Session's existing auxiliary refusal remains: typed current auxiliary
and related-owner producers, list12 membership/lifetime and phase-correct primary
wiring still need acquisition/integration. Do not substitute the general list or
equate the two auxiliary relationships with a physical contact or attachment.
This adds no active construction/spell, playable Delphi, capture or new download.
Prototype PS2 attribution remains unknown; complete inputs and evidence remain
private.

## Cold physical-support ownership - 10 November 2026

`delphi_support::Template` loads the support class from the current world's
registered resources and constructs it through an explicit cold Session route.
It reuses the shared staged constructor for a private zero payload, immutable
model/resource ownership and ordered registrations. Ordinary construction keeps
its existing refusal; this route acknowledges neither initialization nor update.

Eight original-PC pool constructors over an actual prepared source template
agree on 1,584 normalized header/payload words and 32 ordered registrations.
The Rust comparison repeats with three mission catalogs selecting that same
template. Native identifiers and pointers are normalized; the original UID
lookup executes with supplied matching-table/counter inputs. Archive policy,
source buffers, normal policy, opaque texture handles and heap/free remain
declared boundaries of the retained model/specification preparation controller.
No constructor warning or diagnostic occurs in this bounded control.

Installed checks cover distinct payload allocations, shared immutable resources,
failure without publication or leaked owners, source-resource release, clear,
stale identities and re-entry. Missing world declarations are refused. Current
affine/environment/Delphi physical access still fails for these cold residents.
The native control checks state-payload cleanup with an absent type destructor;
it does not compare full actor/list retirement. Rust clear/re-entry is ownership
coverage, not proof of the complete native lifetime.

First-update initialization, current context/geometry production, actual scene
keys, full native retirement and phase-correct scalar/header publication remain
open. No ordinary support behavior, playable Delphi control, capture or new
downloadable preview is introduced. Prototype PS2 attribution remains unknown;
the inputs, complete records and native outputs stay private.

## Support-class field preparation and object traversal - 9 November 2026

The shared class-field loader now accepts the acquired packed support attribute:
it consumes a full source word, stores its low byte without changing neighboring
controls and preserves the accompanying personality flag. Original dispatch,
defaults, termination and base-copy controls agree on 512 ordered programs /
31,744 projected configuration words. Repeated attributes, adjacent byte writes
and operands with high bits set retain their source behavior; malformed inputs
remain refused before partial mutation.

Source-backed header preparation now succeeds for the support class in three
Delphi mission catalogs. An installed control preserves ordinary-constructor
refusal without publishing a resident or list entry. Prepared fields/models are
not an initialized actor, current context or live support relationship; acquire
initialization/update/lifetime before admission.

A further original-PC/Rust control executes the original object-list traversal,
radius production, bounds helper, floor contacts, location dispatcher and later
Delphi scalar interval. Across 512 bounded contexts, 4,608 control/radius/scalar
words and 910 ordered contact identities agree exactly. The eight geometric
words per context stay within the declared 0.002 absolute budget; maximum error
is below 0.00000012. Traversal, radius and overlap results are no longer supplied
callbacks in this control. Frozen-location retention, locked-radius behavior,
excluded candidates and multi-object/subdivided movement are covered.

The source list membership and headers, prepared identity-world geometry,
model-slot/animation preparation, part eligibility and collision-then-scalar
schedule remain supplied. The world traversal switch is fixed to the active
profile, terrain is explicitly excluded and narrow response events are outside
this floor-contact control. The original state3 notification dispatcher executes
its acquired absent callback. The wrapper's geometric state is compared; the
Rust outer composition's additional location flags are outside this comparison.
This is not native mission construction, scene ownership or full phase timing.

Read-only source-resource inspection locates the required support class in only
some world catalogs. Bind actual actor construction and lifecycle before scene
keys can resolve current owned headers. No default context, guessed Session
serial, target publication, playable preview or capture is introduced. Prototype
PS2 attribution remains unknown; inputs and detailed records stay private.

## Physical support feeding target-scalar production - 9 November 2026

`delphi_target_scalar::produce_from_support` resolves the physical support key
produced by player contact before applying the acquired scalar writer. A zero
support is actual absence; a nonzero unknown or stale key must fail in the
required header resolver. The inactive shared mode does not read that header.
The older `Input::linked` name remains compatible and now documents its acquired
physical-support role, distinct from held equipment and surfacing markers.

A composed original-PC/Rust control covers 320 supplied schedules through the
actual location wrapper, narrow floor-contact body and later scalar interval.
All 3,840 control/position/scalar words agree exactly. Five floor/plane words per
case agree within the declared 0.002 absolute budget, with maximum error below
0.00000012. This includes 256 contact passes, 128 actual post-location event
dispatches and 56 active distance routes. The acquired state3 event slot is
absent; its original dispatcher executes rather than replacing a live callback.
Frozen-location support retention and reset-before-contact remain distinct.

Single-object traversal, prepared identity-world geometry, model/animation slot,
part eligibility, header identities and the collision-then-scalar schedule are
supplied. This does not establish same-frame primary/physics order. Scene keys
must be bound to actual class/context ownership and lifetime, not assumed equal
to Session serials. Owned header publication, other actor writers and full world
admission remain open. No asset, screenshot, preview or fidelity claim is added.
Prototype PS2 correspondences remain unknown; detailed records stay private.

## Delphi scalar production before target selection - 9 November 2026

`delphi_target_scalar::produce` implements the Delphi writer of the current
scalar consumed by the bounds-centre selector. Its actual shared-mode, linked
class/context and current-player context gates reset the scalar on their inactive
routes. The distance route uses the source global interval, preserving wide
distance arithmetic, the upper comparison and the reloaded single-precision lower
comparison, including stored negative zero. No broader rendering or gameplay name
is assigned to this field.

The original producer interval agrees with Rust on 513 contexts, including actual
mode and distance helpers, source global parameters and eight negative-zero
cases. A separate composition runs the original producer intervals followed by
the original selector over 128 supplied four-actor schedules. Independently
calculated Rust production/query results match 640 normalized output words;
native scalar results are not supplied as Rust inputs. These schedules contain
512 scalar intervals and 128 searches. Outer registers, actor/link/current-player
headers, positions, bounds, viewport and schedule remain supplied. Construction,
earlier primary work and complete world/ANM timing do not execute in this control.

This acquires the Delphi writer, not owned header publication or the writers for
other actor types. The physical support must be resolved through actual scene
ownership; an arbitrary held actor or default zero cannot replace it.
Target lifetime, proxy update/retirement and main admission remain open. No new
playable preview, capture or fidelity claim follows. Prototype PS2 attribution
remains unknown; detailed discovery and controlled records stay private.

## Ordered bounds-centre selection and range-mode guard - 9 November 2026

`delphi_pending_target::query` implements the separate viewport search used by
the original caller before linked readiness. It reuses the readiness eligibility
policy, then tests personality, a required current header scalar and current
world bounds. It ranks perpendicular distance to the viewport segment, retaining
earlier equal candidates. The near endpoint is inclusive; the far endpoint and
perpendicular limit are strict. It does not substitute a triangle hit, normalize
the supplied basis or rank candidates by distance along the segment.

Original-PC/Rust controls agree on 768 searches, including multi-axis views,
empty selections, equal-distance ordering, endpoint/width limits and a subnormal
case that distinguishes the wide sign test from stored zero. The original
projection stores and comparison order remain explicit in Rust. Candidate
headers, ordered population, viewport, current bounds and parameters are supplied;
these controls do not prove the corresponding live producers.

`Parameters::from_globals` agrees with 130 original argument-prefix executions
at both caller sites, using the actual source table plus 64 finite variations.
The same search feeds two distinct caller relationships; their publication must
remain separate. The acquired signed `mode_skips_range_check` guard agrees on
1,024 original calls, including integer extrema. It is one range-check guard,
not a complete readiness or movement-activation decision.

Owned current-header publication and other actor writers, target lifetime, both caller
relationships, proxy update/retirement and full phase composition remain open.
No Session target assignment, mission admission, new capture or playable preview
is introduced. Prototype PS2 correspondences remain unknown; detailed lookup,
instruction/store controls and source inputs remain private.

## Linked readiness and direct target proxy preparation - 9 November 2026

`delphi_target_readiness::complete` now composes the complete acquired helper over
required typed target/relationship/proxy providers. Readiness is written before
eligibility. An eligible state1 target may replace the link and fallback; the
original cost is not recomputed. Proxy creation/reuse then preserves both ordered
flag writes, identity and the current shape calculation. A late provider refusal
retains these prefix effects; the caller must quarantine replay.

The complete original-PC body executes in 256 controlled contexts, including 32
proxy updates and 16 retargets. Rust agrees on 6,144 normalized state words and
2,048 provider-count checks. Native proxy allocation uses actual source resources;
Rust constructor/storage callbacks in this composition control remain supplied,
separate from the source-bound direct constructor below. Current headers,
reserve/rate, physical presence and the state1 replacement relationship remain
supplied on both sides. A synthetic late-shape refusal retains readiness, changed
target/fallback, proxy birth, flags and identity. This does not establish the
relationship producer, complete owned Session composition or live target lifetime.

`delphi_target_readiness::prepare` preserves the acquired position-copy and
reserve comparison prefix. Squared distance is stored in single precision, while
the subsequent power/rate product remains wide for the inclusive comparison.
Readiness uses the global fallback rate even for a linked actor and preserves
the incoming readiness word when reserve is insufficient. This is a bounded CPU
prefix, not the complete optional retarget/proxy path or a live activation.

The separate eligibility policy preserves the four special state tests,
class/personality and flag exclusions, ordinary limit/accumulated/exclusion tests,
actual current-player context comparison and unnormalized owner-column test.
It shares the acquired facing arithmetic with the simpler geometry-scan policy;
the two policies remain distinct. The target-proxy matrix service preserves the
physical-block flag test, height/scale stores, translation and matrix flags.

Original-PC/Rust controls agree on 2,048 contexts / 12,288 words: 512 readiness,
1,024 eligibility and 512 proxy matrices. Ninety readiness cases distinguish
premature duration rounding and nineteen distinguish an unstored squared
distance. Current headers, selected-player context, reserve/rate, target dimensions,
physical presence and Double53 dispatch are supplied. These controls do not
produce live targets, physical state or world timing.

The source-backed direct proxy constructor reuses shared state78 resource loading
without the attached/positioned FX initializer. It retains a zero payload, no
physical block/origin and common-list-only membership. One original direct birth
matches 156 selected normalized Rust words: configuration, channels, complete
payload and cleared reference storage, plus class/state/flags/scale/list mask.
Native resource/heap/string setup remains supplied. An installed-data control
checks three concurrent constructors, clear and re-entry; ordinary affine access
continues to refuse this unprepared proxy.

Owned pending/active target lifetime, the optional Kabuto relationship/retarget,
proxy update/retirement and complete readiness producer/caller composition remain
open. No callback, render route, ordinary gameplay, new screenshot or downloadable
Delphi preview is admitted. Prototype PS2 correspondences remain unknown; raw
lookups, aliases and detailed controls stay private. Existing preview receipts,
notices and checksums retain their original source identities.

## Owned range, terrain and two-route target scan - 9 November 2026

`Session::scan_delphi_target` reads the owner's actual selected slot and the shared
debug declaration bank. Nonpositive selection keeps the acquired long-range
branch; the four selectable slots resolve the five acquired spell kinds. Missing
declarations, unsupported indices and the unacquired default-kind branch refuse.
Inventory mutation and held-object transitions are still separate producers.

The actual three-word view predicate chooses between the published held ray and
the camera/viewport route. The latter derives the terrain direction from camera
angles but uses the separate viewport origin/basis for candidates, and requires
no held cache. Both reuse the common static terrain and current collision buffers.
Candidate clipping preserves the sampled/refined distance, including half-cell
overshoot on a miss. The returned terrain intersection, candidate point and final
aim point remain distinct; no target/readiness payload is published by this API.

An original-PC selected-owner geometry-prefix comparison agrees on 256 contexts /
4,677 output words: 128 per view route, 72 terrain hits, 23 targets, 408 geometry
visits and 173 mesh visits. Range selection, actual view getters, casts, candidate
traversal and final point stores execute. Gates/initial flags, current headers,
reference/list snapshots, flat static grid, camera/viewport snapshots and posed
indexed triangles are supplied; this does not prove their native producers or
enclosing primary/world order. Native actor headers remain unchanged.

Separate controls execute the original declaration loader and selected-range
prefix: Rust agrees on 256 bank-backed cases / 512 words, including actual
definition choices. All 216 signed view-selector cases agree. The source-data
lifecycle now checks viewport access before held publication, held-route refusal,
terrain intersection, both frame/epoch guards, unsupported range refusal, payload
preservation and cleanup. The existing seven-owner regression remains separate.

Live camera/inventory/held transitions, default-kind semantics, typed pending and
active target lifetime, readiness, sequence/audio/physics binding and native phase
ordering remain open. Delphi stays unavailable in missions; water/swim/turbo,
combat and rendered fidelity are unprepared. Prototype PS2 attributions remain
unknown; detailed lookup, stack ambiguity and control records stay private.

## Owned candidate geometry query - 9 November 2026

`Session::query_delphi_target` now derives the held ray from its published frame,
reads actual candidate headers and returns a typed resident identity and world
point. It uses the same current-affine, animation/model bounds, collision-model
selection and posed-buffer provider as Mecc. The character filter keeps the raw
owner column separate from the normalized ray. Common list/hierarchy exclusions
remain upstream of that policy; unavailable or stale geometry refuses.

An original-PC comparison agrees on 256 source-resource contexts / 2,124 output
words, including ten selected targets, 448 geometry visits and 140 mesh visits.
The complete held-query wrapper, candidate predicate, nearest traversal,
transforms and triangle tests execute. Native inputs are supplied current
headers, reference buffers, lists, source bounds/LOD tables and posed indexed
triangles; this does not compare native vertex production or whole-world timing.
Original actor headers remain unchanged. The Rust control constructs its actual
24-resident cohort and prepares collision positions through the common model bank.

A separate installed-data lifecycle checks pre-frame/pre-held refusal, unavailable
epochs, future frames, stale target poses, unsupported presentation parents,
foreign identities and cleanup. Repeated queries preserve the owner's payload
and return the same target/point after valid restoration. The existing seven-owner
dry/held regression remains separate. Prototype PS2 correspondences stay unknown.

Range remains an explicit upstream input. This service publishes neither pending
movement links nor readiness flags. Runtime terrain/range binding, typed target/sequence
lifetime, active physics/audio and primary/world ordering remain required before
live admission; water, combat and rendered fidelity are still unprepared.

## Candidate predicate and shared query policy - 9 November 2026

`delphi_target_predicate::accepts` implements the acquired candidate filter with
actual current-player identity, header flags and position. It tests the raw
negative second owner-affine column against the candidate displacement, with
stored single-precision differences and the acquired wide dot order. The
normalized held-ray direction cannot replace this raw column: tiny and zero
columns retain distinct behavior. This policy adds no team restriction.

The shared `mecc_target_query` traversal accepts an explicitly provided policy
before geometry. Existing hierarchy/current-player exclusions remain common;
the Mecc context/personality policies retain their separate behavior. A missing
policy refuses instead of silently selecting a default. Two synthetic controls
check ordering, common exclusions and provider absence.

A complete original-PC/Rust control agrees on all 512 acquired finite-profile
candidate cases, including the original dot helper and unchanged input headers.
Prototype PS2 attribution remains unknown. This is a CPU dependency only: owned
candidate/mesh binding, terrain and range production, typed target lifetime,
readiness and primary/world scheduling remain open. No live Delphi admission,
new gameplay capture or fidelity claim follows.

## Owned held cache and target ray - 9 November 2026

### Inherited local context after same-Id activation

The normal held publisher now admits the acquired local context inherited from
the fresh generic player. Parent fields, child fields and typed binding must
agree; context one additionally requires the retained generic allocation.
Unknown/mismatched contexts refuse before publication, and changing either
context after publication invalidates the held reader. Existing zero-context
controls, cache/reference/frame checks and zero-footprint restrictions remain.

A 64-step original PC controlled-parent/ANM/held/ray sequence agrees with Rust
on 510,528 normalized cohort-header, reference, root-payload, ordered-list and ray
words, with the same RNG. It includes falling from the supplied height to the
flat floor. The earlier Rust version refuses the first held placement on this
same input. The installed physical control now includes an eighth owner built
through the actual generic pose publisher and same-Id replacement, alongside
the seven earlier profiles. It checks mismatched/unknown contexts, allocation
provenance, retained caches and stale readers, replay and cleanup.

This is a component connection after completed controlled parent frames. Normal
context, pose/commands/time, flat/empty world, selected callback order and device
boundaries remain supplied. The camera prefix is explicitly stopped at a required
provider; it is not acknowledged as complete startup. Full primary/world/child
ANM scheduling, actual source-world contact/water/input and ordinary App entry
remain unverified. The literal prototype PS2 name `object_lock_logic` is only an
unknown-attribution navigation candidate, not a recovered PC function identity.

`Session::advance_delphi_held_pose` now publishes the acquired normal class-669
held cache after a completed Delphi frame. It resolves the actual first live
owner/reference-1 binding, reuses shared parent/reference/scale/inverse arithmetic,
copies the observed inherited header parameter and updates actual held position
history and affine storage. The acquired debug position-publication tail has no
spatial operation; changed positions have an absent footprint in this profile.
Other source profiles, inherited/translation-only/detach variants, child ANM
requests and nonempty footprint services remain excluded.

The child's constructor reference buffer is genuinely zeroed and unevaluated in
these native sequences. Its actual stored words are consumed without evaluating
an animation or substituting an identity. Once evaluated, references must be
current. Publication records binding, channels, pose and reference provenance;
replay, future frames, changed fields/references/cache storage or failed parent
frames refuse. Parented caches use their dedicated reader, without weakening the
ordinary unparented-affine guard. These are completed-frame geometry services,
not admission of the whole native world schedule.

`Session::delphi_target_ray` reads that published cache and the actual first held
reference. `delphi_target_ray::from_poses` composes the held origin using shared
matrix arithmetic and normalizes the negative second column of the owner's
cache, preserving the wide squared-norm/addition order and supplied threshold.
Small vectors return the acquired zero direction. Ray production selects neither
a world hit nor a target and does not manufacture movement readiness.

A complete original-PC/Rust control matches 768 rays / 4,608 output words,
including affine flag/translation variants, near-threshold and very small/large
vectors, hidden and wrong-reference list entries. All original owner/held/reference
inputs remain unchanged; actual list, matrix dispatch and normalization helpers
execute. Two expanded persistent controls execute the complete held update and
ray after the acquired parent sequence: 512 frames / 4,084,224 compared words over
22 actor headers/references, owner payload, lists and six ray outputs, with exact
shared RNG. Commands/time, flat world, metadata and the selected callback order
remain supplied; whole-primary/world scheduling and renderer admission stay open.

The seven-owner installed-data lifecycle adds 64 held publications/rays and checks
replay/future refusal, stale position, replaced reference storage and failed
parent-frame rejection. These CPU proofs do not establish live Delphi input,
rendering, water/swim/turbo or combat fidelity. Aim-point/candidate queries,
readiness, typed target lifetime and active sound/physics binding remain the next
prerequisites. Prototype PS2 correspondences remain unknown; detailed lookups,
failed acquisition/probe attempts and scope corrections stay private.

The exact common build/package and source validations are pinned in
[RELEASES.md](RELEASES.md). Its menu/cinematic regressions exercise the shared
runtime, not live Delphi input, full-world geometry order or rendered fidelity.

## Target movement and activation services - 9 November 2026

5 December follow-up: a new independent control executes all 576 activation
callbacks, including the 48 previously stopped at sequence-constructor entry.
The Rust control uses the real shared `mecc_jet_owned::Pool`, retains typed
handles and compares their canonical creation identities, pending definitions,
remaining value and duplicate retirement with the native queue. All 701,946
compared header/payload/queue words agree. There are 144 readiness-off returns,
384 existing-sequence activations and 48 new-sequence activations. The supplied
selected owner, offline notification, empty held list, null positional sound
bank, allocator and target positions bound this control. Queue creation remains
pending: no sequence playback or rendered dash is established. This extends the
older prefix evidence below; ordinary target readiness, typed active-target
lifetime and physical/reserve scheduling still block the terrestrial dash.

`delphi_target_movement::advance` now computes the acquired finite movement toward
an actual linked actor position or the retained fallback point. It copies the
cached target, clears the inline force triplet, stores squared distance before
the external power/rate calculation, then computes velocity from actual physical
mass and gravity. Source rounding is preserved: the first component uses the
retained wide reciprocal; subsequent components use its stored float, and the
vertical displacement is separately narrowed. Constants remain supplied external
metadata, with rates read from the user's global data. Coincident/nonfinite and
nonpositive-rate/mass behavior stays outside the acquired profile.

`delphi_movement_activation::advance` composes readiness, physical parameter
replacement, required sequence construction, actual target resolution, movement,
linked-duration scaling, notification, held reveal and positional sound stop.
Only after those services complete does it reset the observed timing/context
words and publish final flags. Refusals retain completed effects; the caller must
quarantine replay. The resource handle is a sound-sequence context, established
from its actual constructor, list and owner/cue behavior; it is not assigned to
the attached-effect pool. Existing shared audio services are the integration
candidate; no live sound device or queue binding is acknowledged here.

The former generated item-action label `Cycle` is corrected to `TargetMovement`.
The owned item adapter executes the actual readiness-off return using its owned
state word. Ready activation still refuses until typed pending/active target
ownership, sequence identity/lifetime, required providers and active physical
scheduling are bound. This guard does not substitute a generic success for active
movement. Source-data lifecycle checks now include four inactive requests.

Original-PC/Rust controls match 512 complete movement calls / 623,104 full
header/payload words. Activation controls match 528 complete callbacks and 48
sequence-constructor entry prefixes / 700,992 words. Complete activation includes
144 readiness-off returns and 384 existing-sequence activations; new-sequence
bodies are not covered by those prefixes. Linked/fallback paths, changed previous
target/mass, duration scaling and final flags are covered. Offline notification,
an empty held list and an actual null positional sound bank remain supplied
boundaries. Synthetic checks additionally retain sequence, target and movement
when the later positional stop refuses; no original error-path parity is claimed.
Two new persistent native sequences additionally issue 32 readiness-off requests
over 512 frames / 22 actors. The rebuilt owned Rust comparisons match all
4,081,152 header/payload/reference/list words and the exact shared RNG. No ready movement is admitted to live missions, and these CPU
services do not certify visual fidelity or complete turbo/water behavior.
Prototype PS2 correspondence remains unknown; literal symbols, demangling,
generated aliases and PC relationships remain separate in private evidence.

The exact common build, package and validation receipts are recorded in
[RELEASES.md](RELEASES.md). Its silent menu/cinematic controls exercise the common
runtime; they do not invoke ready Delphi movement or prove rendered fidelity.

## Owned item and absent auxiliary tail - 9 November 2026

`delphi_items::advance` now follows the reserve callback with acquired inventory
selection, item/spell action gates, actor-local elapsed time and the separate
global-time interaction countdown. It rereads action-mutated selection/buttons,
preserves the wide spell-threshold comparison and clears selection bits only
after successful activation. Actions and eligible target interaction must execute
through required services or refuse; recording a request is not execution.

`Resources::with_primary_tail` and `Session::advance_delphi_tail_controlled`
compose physical/reset/post/reserve/item, the absent auxiliary-context route,
secondary and zero-time ANM. The item phase uses actual owned inventory, processed
buttons and the ordered common actor list. Hidden, other-state and foreign-owner
targets are excluded by acquired predicates; an eligible state-90 target refuses
before its pending copy/parent, distance and interaction services. Nonempty
auxiliary resources also refuse. Mode/participant context remains supplied; mode
four additionally requires an explicitly acquired owner identity. The shared
eligibility helper is reused without claiming network or live-world integration.

Two 1,024-case original-PC controls cover 1,358 complete callbacks and 690 action
entry prefixes, with 2,492,416 complete header/payload words compared to Rust.
The second varies ordered slow areas and owner exclusion, retaining the distinct
actor/global timing domains. Native reserve, time, eligibility and actor-kind
helpers execute without behavior replacements. Prefix cases stop at actual
required action entry and do not validate those action bodies. Synthetic controls
check action-induced rereads and retained selection/timing on late scan refusal.
Two persistent 256-frame comparisons over 22 actors match 4,081,152 words and exact
shared RNG against the expanded native item/auxiliary sequence. Supplied commands,
time, flat world and metadata remain boundaries; full primary/auxiliary scheduling,
active effects, live input/render/HUD/audio, water/swim/turbo and combat stay open.

The installed-data lifecycle adds a seventh owner and 64 tail-profile updates.
A later nonempty auxiliary refusal retains completed timing/ANM/history and the
owner quarantines retry, including unchanged retained payload and epoch. Earlier
profiles remain separate. No live Delphi admission or fidelity status changes.
Prototype PS2 correspondence remains unknown; detailed evidence and identities
remain private, with only this bounded independent summary reviewed for source.

The common build and exact validation identities are pinned in
[RELEASES.md](RELEASES.md). Its silent menu/cinematic lifecycle checks exercise
the common runtime, not Delphi manual input or rendered character fidelity.

## Delphi reserve callback and owned passive composition - 9 November 2026

`delphi_reserve::advance` implements the acquired finite PC delay, recharge,
capacity and drain arithmetic. It preserves wide comparisons, stored-float
rounding, repeated object-local time queries and consumption after cancellation.
Cancellation requires owner-bound retirement before restoring physical parameters;
water splash and linked-actor movement must execute through required services or
refuse. The explicit empty-context provider acknowledges only empty retirement.
Activation, nonempty resource retirement and actual movement/effect producers
remain prerequisites; naming does not establish their gameplay meaning.

`Resources::with_reserve` and `Session::advance_delphi_reserve_controlled` compose
physical/reset/post, reserve, secondary and zero-time ANM for the acquired dry
passive profile. Actual owned state, physical flags, damage/limit, updated position
and object-time areas are bound; the recharge-inhibition producer remains supplied.
Existing active-control and immersion guards remain in force. Completed reserve
writes survive a later failure, with replay quarantined. Earlier profiles remain
separate. This is not active turbo movement or live mission admission.

Complete original callback controls match 2,280 cases / 2,774,760 header/payload
words, including passive recharge and dry active cancellation/drain with empty
contexts. Original helpers run without behavior replacements. A separate 64-case /
77,888-word control stops at actual movement or splash entry and matches the Rust
refusal prefix; it does not execute or validate those service bodies. Synthetic
checks verify renewed time queries after movement and retained cancellation before
splash refusal. Two persistent owned sequences match 512 frames / 4,081,152 words
over 22 actors and exact shared RNG. Commands/time, a flat world and metadata
remain supplied; inactive pre-heading camera reset and full-world scheduling are
excluded. The installed-data lifecycle adds a sixth owner, 64 reserve-profile
updates, inhibition, wrong-entry refusal, retained late-failure effects and no
replay. These are CPU controls, not input/render/audio or visual-fidelity proof.

Prototype PS2 correspondence remains unknown. Private identity-bound lookups,
raw-symbol/demangling distinctions, historical aliases, failed intermediate
harness results and independent controls remain private. Remaining full-primary,
item/target, auxiliary and authored-camera composition, water/swim/turbo, combat,
renderer/HUD/audio and menu-to-mission integration stay open.

The combined source/build validation is pinned in [RELEASES.md](RELEASES.md):
808 synthetic Rust tests, the six-owner source-data control and both rebuilt
512-frame comparisons pass. Its exact common executable passes silent menu and
persistent cinematic cancellation regressions. Those runs do not call this
Delphi controller or certify manual input, full scenes or visual fidelity.

## Controlled dry post-physical composition - 9 November 2026

`delphi_dry_reset::advance` restores the acquired physical reset after first ANM
and before model-rate production. It uses the actual inline physical flags,
current owner/held list and external reset parameter. Held visibility follows the
supplied shared view mode and current damage/limit. The positional sound-stop
provider must be bound to this owner; there is no acknowledgement fallback.
The branch copies the reset parameter before the later timed subtraction. No
gameplay meaning is assigned to that observed state word.

`delphi_post_physical::advance` implements finite object-local subtraction,
selected-owner global clearing, paused/inhibited empty-context cleanup and the
ordinary non-strike sword route. Time is queried at the post-placement position;
reusing a pre-movement or actor-slowed camera delta would be wrong. Pause does not
skip the timing prefix. Equipment switching, active context retirement, water,
spells, strike windows/notification and hit services remain explicit refusals,
with completed prefix writes retained. These are scoped PC contracts, without
prototype PS2 ABI/layout imports or newly assigned correspondences.

`Resources::with_post_physical` freezes the new controlled profile.
`Session::advance_delphi_post_physical_controlled` orders the physical reset,
post callback, dry secondary and zero-time ANM. It binds actual owned fields,
physical flags, local ownership, context words and updated position. The view
retains the post-processed input word. Completed physical/post effects survive
later post/secondary refusal, and the owner is quarantined against replay. Earlier
physical/locomotion/manual/authored-camera profiles keep their separate behavior.
This does not establish complete native error-path parity or full-primary entry.

Original block/helper controls match 1,536 reset cases / 12,288 selected words,
including requested/object-flag/ordinary branches, jump exclusions, absent/dead/
foreign held candidates, view modes, visibility thresholds and signed-zero reset.
The post-ANM registers/stack and scalar/list inputs are supplied; execution stops
before the next model producer. Original held/visibility/stop helper bodies run
with an actual null sound bank. Unselected native memory stays unchanged. These
controls do not claim the surrounding physical callback or device audio.

Separate complete original dry post-callback controls match 1,232 cases /
1,500,576 header/payload/global words, with no replaced behavior. They cover
pause, inhibition, signed/negative timed words, local/other ownership, modes and
ordered slow areas. Debug and optimized kernel probes repeat these same inputs.
Two persistent owned comparisons additionally match 512 frames / 4,081,152 words
across 22 actor headers/reference buffers, owner payload, lists and shared RNG.
Commands/preferences/global time, a flat world and external metadata remain
supplied boundaries. The inactive pre-heading global-camera reset, other actor
callbacks and full-world scheduling are excluded.

The installed-resource lifecycle now checks five owners and 64 new-profile
updates. Wrong frozen entries refuse before providers/epoch changes. A late
secondary refusal retains completed first ANM, history, timing, global clearing
and input cleanup; retry consumes neither the epoch nor those effects again.
Actual live input/view/audio providers, authored-camera/post integration, the
remaining primary/target/item and auxiliary callbacks, renderer/mission admission,
water/swim/turbo and combat stay open. No playable Delphi or fidelity status is
promoted. Detailed acquisitions, failed intermediate comparisons and attribution
records stay private; new prototype PS2 correspondences remain unknown.

## Owned ordinary view composition - 9 November 2026

`delphi_ordinary_view::State` composes the acquired local class-3 mode-zero
camera route: external profile selection, lens transition/scaling, source-space
projection, then ordinary direct-angle pose. Scaled input selects the second
immutable class-3 profile while the distance policy retains global mode zero.
`delphi_camera::OrdinaryProfiles` reads both records from the acquired external
debug layout; no original table is embedded. Other selectors remain excluded.

`Session::advance_delphi_ordinary_view` binds the completed controlled owner's
position, heading, independent look, scale, look height, control word and actual
state kind. Foreign identities, incomplete/wrong frames and unsupported profiles
refuse before consuming camera state or world providers. The four-owner source
control adds 64 composed view updates, alternating profile selection and lens
inputs, and checks future-frame/profile refusal. Its viewport/depth and terrain /
wall providers remain supplied; it executes no renderer or live mission player.

The original ordinary dispatcher, profile getter, kind predicates, lens,
projection, distance and pose bodies match 384 Rust invocations / 14,976 words.
Three persistent 128-step sequences vary actual profile selection, input scale,
lens requests, global time and supplied viewport/depth. Native math executes
before a skipped device call; the wall provider is no-hit and final view arguments
are captured. The actor header stays unchanged. A separate 384-invocation comparison also
executes the original view/cache math: all 23,424 pose, lens, projection, view and
depth-cache words agree. Each next Rust projection consumes its own prior Rust
view cache, never native previous-frame outcomes. Only the initial cache is
supplied; both original virtual device calls are skipped. This validates the
closed CPU calculation within the controlled ordinary route, not shared-world
view ownership, device publication or rendered fidelity.

The phase consumes each invocation once. Completed lens and projection effects
survive later pose/provider refusal; a failure quarantines further invocations.
Synthetic controls cover that ordering and a projection refusal before pose work.
These refusal rules do not claim native error-path parity. Actual input and
viewport/depth production, initial common view, coordinate/reversed-depth adapter,
authored/alternate/vehicle/smoothed/shaken camera routes, full-primary/target/item
and auxiliary scheduling, renderer/mission admission, water/turbo and combat stay
open. Prototype PS2 dispatcher/lens/projection correspondences remain unknown;
common reviewed routine identities remain separate from implemented coverage.

## Lens and projection arithmetic - 9 November 2026

`camera_lens::State` implements the acquired finite transition, selected-kind
eligibility, input scale and explicit FOV override. Lens transition uses global
frame time, not actor-local slowed time. `camera_projection::build`
produces the source-space perspective matrix and lens caches from actual supplied
viewport/depth parameters. `camera_projection::advance` composes them in order;
a completed transition survives a later projection refusal. These are CPU
services. They do not select a camera profile, source input state, produce the
world depth terms, publish to a device or adapt the matrix to Bevy coordinates.

Original PC controls match 25,091 lens cases / 50,182 words, 9,720 projection
cases / 184,680 words and 1,571 composed calls / 31,420 words. Both ordinary and
optimized Rust probes repeat these same inputs; they are not additional unique
trajectories. The original profile getter and kind predicates run with supplied
FOV fields in the lens controls. Projection math executes before an observed,
skipped device-publication boundary. The combined controls execute both original
bodies; Rust receives requested inputs, not native transition/matrix outcomes.

The finite perspective profile refuses unusable depth intervals and lens values;
this is not a claim of native error-path parity. Real profile/input/viewport/depth
production, complete camera dispatch, owned-view/renderer/mission integration,
water/turbo and combat remain pending. Prototype PS2 attribution of these added
services remains unknown. Detailed controls and original data remain private.

## Ordinary third-person camera slice - 6 November 2026

`mecc_camera_update::State::advance_delphi_third_person` reuses the common camera
pose, floor iteration, wall-provider, view and viewport kernels. Its acquired
class-3 distance policy consumes the actual control word: one flag adds a stored
float offset and changes the temporal-approach coefficient. The common approach
kernel now takes that coefficient explicitly; the Mecc entry retains its former
coefficient and behavior. Geometry remains calculated before the chase update.
No gameplay meaning or producer is assigned to this flag by the camera helper.

`delphi_camera::ordinary_profile` reads the base third-person class-3 record from
user-supplied initialized PE data, without executing or bundling native code.
Only the acquired debug-reference layout is accepted. Other layouts refuse;
profile switching, zoom and projection remain separate. Synthetic relocated-data
and invalid-input checks pass; the private installed-data reader matches all five
fields of the actual native-selected immutable profile.

`Session::advance_delphi_ordinary_camera` binds position, heading, independent
look angle, scale, look height and control word from the actual owned actor after
its completed controlled frame. Foreign identities, wrong profiles/frames and
failed physical cycles refuse. The caller still supplies global time, profile
and floor/wall providers. The source-data lifecycle exercises 64 such updates,
including paused body settling, and rejects future-frame calls before providers.

A 5,566-case original-PC/Rust distance control matches 11,132 output words. A
separate three-sequence ordinary camera control matches 768 steps / 14,592 pose,
chase and cached position/angle words. It runs the complete native normal-camera
entry and original trig initialization with a synthetic class-3 actor and actual
immutable profile. Floor queries are excluded; walls are a declared no-hit
provider and final view arguments are captured instead of renderer publication.
The same 768-step / 14,592-word class-2 control preserves the shared Mecc path.
Debug and optimized probes repeat these same inputs, not additional unique cases.

These controls do not compare the newly returned Rust view/viewport matrices
against the complete native renderer; their common kernels retain their previous
separate evidence. Vehicle/carried actors, scale modifiers, underwater floor
rules, smoothed angles, shake, dynamic FOV/projection, dispatcher/target selection,
full-primary/world scheduling and mission/renderer wiring remain open. Below-water
floor work refuses explicitly. This adds no live Delphi admission or fidelity
claim. Delphi-specific prototype PS2 attribution remains unknown; previously
reviewed common-service identities keep their separate status.

## Authored camera reference and callback - 6 November 2026

`Session::sample_reference_camera` resolves a declared reference from the actual
prepared specification. A current-clip query consumes the owned reference buffer;
a non-current clip evaluates its hierarchy at the declared start frame and
advances the shared ANM epoch. The existing world cache is consumed as stored,
including an older sampled pose during pause. Missing references return absence;
missing usable caches remain explicit refusals rather than identity poses.

`authored_camera_reference::compose` reuses common matrix operations, vector
normalization and cross products. It preserves the original direction in the
first cross product, then normalizes the resulting basis, inverts and transposes
it. The authored lens conversion retains its intermediate float store. In 2,048
supplied cached-reference native/Rust cases, all 36,864 matrix/lens words match.
These synthetic PC boundaries are separate from the real-resource controls below.

`Session::advance_delphi_camera` implements the local-owner/mode gate, release
reset, current-reference query and animation1 fallback, plus a supplied target
identity branch. Reset retains the prior matrix; inactive gates preserve state.
The selected view remains absent until produced. Late failures preserve the last
view and quarantine replay as an owned policy, not native error-path parity.

The frozen `Resources::with_authored_camera` profile and
`Session::advance_delphi_camera_controlled` now execute this callback inside the
entered controlled phase, after prefix bookkeeping and before manual heading.
A single phase consumer shares the actual ANM epoch with both animation passes;
local ownership and buttons come from the same movement invocation. Existing
physical, locomotion and manual-only entry points retain their frozen profiles.

Three private native/Rust compositions exercise this combined Session entry. Each covers 256 steps across 22 actors, reference buffers, full
owner payload and fifteen ordered lists, plus 21 override-state words per step.
All 6,137,856 normalized words and RNG endpoints match. Mode, aspect, local-owner
and optional self-target are supplied inputs; the external target pointer is
identity-normalized after checking that boundary. Absent inactive view storage is
serialized diagnostically, never supplied as a usable matrix. The source-data
lifecycle control checks retained/reset views, unconsumed invalid inputs, foreign
target rejection and failure quarantine.

The third composition activates the view while body roll settles through pause:
the actual older world matrix is retained and consumed. The real-resource lens
in these controls is static; animated lens tracks and non-self target actors
remain outside this integration proof.

The source-data lifecycle control interleaves four owners, including the camera
profile. Wrong entries refuse before consuming terrain or animation state. A
late invalid rotation retains the already completed camera result and quarantines
the physical cycle; retry cannot consume another camera epoch. The same fifteen
legacy movement/body/locomotion controls still match 30,608,640 normalized words
over 3,840 steps with exact RNG endpoints. These repeat existing controls to
check the changed shared phase dispatch; they are not new unique trajectories.

This is owned controlled-phase integration, not the production full-primary
scheduler or a live player camera. Target and viewport producers,
ordinary camera updates, renderer/mission wiring, other primary/auxiliary phases,
water/turbo and fidelity remain pending. Prototype PS2 attribution stays unknown.

## Manual rotation kernel - 6 November 2026

`player_rotation::advance` implements the acquired finite manual heading/look
helpers with supplied object time, sensitivity, ownership and class rates in the
measured Double53 profile. A 2,531-case PC/Rust scalar comparison matches 488,483
complete header words. It preserves wide upper-heading correction, stored-float
lower correction, nonzero-input look clamping and the distinct pause behavior.
Automatic target heading is refused. Prototype PS2 attribution remains unknown.

`Resources::with_manual_rotation` now fixes this producer into a fresh owned
locomotion profile. `Session::advance_delphi_controlled` executes entered prefix,
manual heading/look, jump, physical/first ANM/history, dry sword secondary and
zero-time ANM in source order. Look is actor-owned independently of body angles;
class rotation rates and actual object-local time are consumed directly.

Five continuous 256-step PC/Rust controls match 10,202,880 normalized words over
all 22 actors, reference buffers, owner payload and fifteen ordered lists, plus
shared RNG endpoints. They cover signed turn/look, heading wrap, local/nonlocal
look limits, pause/unpause, movement/jump, variable global time and ordered
slow-area boundaries with owner exclusion. Native snapshots remain outputs only.
The paused physical branch retains first ANM/history while skipping integration,
placement, new model rates and force production. Jump launch is pause-gated;
existing hold/release semantics remain separate.

The source-data lifecycle control now interleaves four owners across physical,
locomotion, controlled and authored-camera profiles. It checks separate look state, pause without
terrain queries, wrong-entry refusal and retained state after invalid rotation.
Full primary/camera/target/item and auxiliary callbacks, nonordinary effects,
water/turbo, mission input and live admission remain pending. These CPU controls
add no playable capability or verified visual fidelity and are not a full
controller or scheduled-world proof.

## Body pitch and roll - 6 November 2026

`delphi_body_alignment::advance` implements the acquired angular targets,
shortest-turn normalization and float-store ordering in the finite Double53
profile. It retains the actual promoted float conversion factor for movement
pitch. The controlled Session phase runs it after jump and before physical work,
including paused frames. Body pitch/roll remain separate from the look angle.

Four 256-step trajectories with supplied initial roll +30/-30 degrees match
8,162,304 normalized words across all 22 actors, reference buffers, full owner
payload and fifteen ordered lists, plus exact RNG endpoints. They include cold
pause and pause during settling: ANM/history advance while the affine cache
remains absent or retains its older matrix. The owned cache retains its actual
sampled pose rather than relabelling that matrix with the new body angles.
The three-owner
lifecycle control also checks settling from initial roll and state isolation.
The preceding five zero-roll controlled cases remain separate regressions.

Event dispatch accepts an explicitly absent world transform when no crossed
positional-reference event needs it. No identity/zero matrix is fabricated.
A paused event needing an absent or stale transform is refused until its actual
lazy cache producer is acquired; this does not establish native error parity.

The scalar controls retain 3,484 original-instruction emulator cases matching
672,412 complete header words. An extended group exposed a concrete x87
remainder difference for two huge finite angles: the generic emulator loop
returns zero while a hardware x87 loop returns the same remainder as the host
math library. The 480 affected cases are quarantined from original-instruction
parity counts. An independent hardware translation of the acquired arithmetic
matches Rust on all 3,964 cases (7,928 returned scalar words), including optimized
Rust. This translation executes its own arithmetic on the CPU; it does not run
the original PC binary or establish whole-program hardware fidelity.

Special pose-state inputs are supplied in the scalar controls. Actual immersion,
swimming, turbo, complete primary/camera/target/item callbacks, live player
admission and visual fidelity retain their remaining prerequisites.

## Cold construction

`Factory::construct_player_fields` adds the acquired cold local-player field
projection around the special phase. It restores class scale, resets pitch,
transfers supplied position history, creates the special group, selects the
initial animation through the shared channel service and sets the activation
field. It returns a separate, explicit projection-reset requirement; no renderer
acknowledgement or live player scheduling is invented. Prototype PS2 names were
searched against the pinned symbol table; attribution remains unknown pending
independent algorithm and caller review. Detailed records remain private.

`delphi_resources::Resources` prepares the kind-3 mission marker and immutable
class/state specifications. `delphi_special::Factory` now also constructs an
ordinary owned class-3 actor and executes its acquired cold special phase. These
are separate stages; neither acknowledges a fully initialized local player.

The special phase creates the declared auxiliary-copy group and its held
objects, sets their typed source/attachment relationships and parameters, resets
the initial equipment slots and constructs the owner's initial held object. It
uses the existing held-object replacement kernel with Delphi-specific ownership
checks. Mecc player/fire/footprint admission is unchanged.

For the supplied normal data, this is an owned cohort of 22 actors. Copies are
registered in their actual constructor order. Later field changes do not silently
reclassify list membership. Native addresses remain typed owned identities and
resource references; none are stored as emulated pointers in the Rust payload.

The cold player entry takes a supplied finite frame. It does not destroy or
retype an arbitrary existing actor. Invalid input is rejected before allocation;
special-phase failures retain the existing quarantine behavior. The normal
special-only entry still leaves player selection and activation untouched.

## Evidence and scope

`delphi_animation_definitions::Definitions` and
`delphi_physical::Resources::load_locomotion` now read the required animation
definitions from an explicit user-selected executable-data file. The bounded
initialized-data reader is shared with Kabuto; its existing three layout profiles
are preserved. Delphi accepts the two independently inspected layouts, retains
94 rows and both equipment columns, and refuses missing required definitions or
other unacquired layouts. No original table or executable is bundled or run.

Both inputs match all 188 identifiers at their independently inspected data
references. The same six persistent motion/ANM comparisons pass through the public
loader; a separate replay with retail metadata retains the reference behavior.
This is data agreement against the acquired PC behavioral profile, not execution
proof for every executable build. Header tuples identify layouts, not file
authenticity. The complete primary/camera/target and live controller remain pending.

`delphi_locomotion` and `Session::advance_delphi_locomotion` now compose the
acquired ordinary living dry sword selector with owned physical state. Prepare
the physical resources with `with_locomotion(clips)` and use that profile's
explicit entry; the physical-only entry retains its earlier scope. Supplied
clip identifiers must resolve in the actual owned class. The service embeds no
original executable mode table. `load_locomotion` supplies definitions through
the read-only metadata provider; full controller integration still gates admission.

The order is physical/jump/first ANM, physical history, secondary selection and
zero-time ANM. It preserves the jump latch across changed/released inputs,
shared random idle/walk decisions, current-mode retention when a mapped clip
does not change, and canonical references/stamps. Six independent 256-step
native/Rust cases compare 12,243,456 normalized words over all 22 actor headers,
reference buffers, complete owner payload and fifteen ordered lists, plus final
shared RNG states. Both sides use real installation animation bounds/definitions,
their own persistent trajectories, supplied flat terrain/time/commands and three
explicit random seeds, continuous forward/side/back movement and deferred foot
sound-block preparation. Native outputs are not replayed into Rust.

Those controls execute the original entered prefix, jump, physical/history body,
secondary dispatch and second ANM. They exclude the surrounding full primary,
camera/target/item producers, other actor callbacks and general world scheduling.
The broader native-only acquisitions below remain separate. No live controller,
water/turbo, nonordinary landing effects, combat or fidelity is certified.
Four synthetic controls check latch/contact behavior, shared-clip semantics,
idle draw ordering and refusal-state preservation. The silent source-data
ownership control also covers both phase profiles with external clip definitions,
including a late secondary failure that retains payload/references and quarantines
the owner. These are owned-backend guards, not native error-path equivalence.

Combined source `b53e7b28d7705fefa8311848e67fae66691dca95` preserves the latest
Mecc subjective and Kabuto cache-lifecycle work. All six comparisons pass again
with stable source/runner/input hashes. The workspace passes 736 Rust tests
(22 ignored), 36 Python tests, Rustfmt, Clippy, the source-data ownership control
and site/JavaScript checks. Source-history review reports zero findings across
167 commits and 1,809 unique blobs.

Its exact GNU build has a private ten-member validation draft with complete
dependency/toolchain notices and matching receipt/review, without technical
package blockers. Executable SHA256:
`446aa2bb7a6cfd70fb8b9f9a3038f0ed82f818255147eba8b6ef7ec45fdb5c56`;
draft ZIP SHA256:
`9139daab22ad347686660f4d26db4821df39fada88020d4224045f50c2b9b7d4`.
The public download is unchanged by this CPU-only stage.

That exact executable also passes both silent common-runtime lifecycle endpoints
and three selected-opening cancellation cycles, without a window or audio device.
These exercise the menu/Mecc/cinematic lifecycle, not Delphi input, active effects,
complete playback or visual fidelity.

The subsequent Kabuto-texture merge at `4503331` retains identical Delphi,
shared ANM, effect-initialization and RNG source. It passes 737 Rust tests
(22 ignored), 36 Python tests, Rustfmt and Clippy. This later source identity
does not replace the exact source in the earlier executable/package receipt.

Native-only continuation records the complete selected-owner primary/secondary
flow around the acquired physical body. Observers retain 3,009 direct primary
calls and 576 phase calls while preserving the original 64 final cohort states.
The character secondary changes mode and clip after physical history storage,
before the second zero-time ANM pass. Delphi retains some jump states across
command changes; Mecc's locomotion selector is not a substitute.

Three 256-step original-instruction controls additionally cover landing, return
to rest and both idle variants under explicitly supplied random seeds, with 22
actor headers/reference buffers and the full owner payload observed each step.
The offline Windows TLS/error API boundary supplies one thread context; original
CRT lookup and RNG instructions execute. An earlier missing TLS environment was
diagnosed and corrected without replacing a game RNG result. Prototype PS2
attributions remain unknown. These 768 steps are native acquisition, not a Rust
full-primary comparison, complete world scheduling or live gameplay proof.

The next implementation must compose the acquired secondary, heading/look/pitch,
camera/target inputs, energy/item timers and second ANM with owned state. The
existing Rust comparison below still covers only its stated physical-phase scope.

The latest Kabuto cache integration at `2b3fd30` preserves the Delphi and shared
ANM source. The combined workspace passes 731 Rust tests (20 ignored), 36 Python
tests, Rustfmt, Clippy and site/JavaScript checks. No new executable is produced
by this acquisition/documentation stage; earlier build receipts retain their
exact source identities.

`Session::prepare_delphi_physical` and `advance_delphi_physical` now compose the
ordinary dry physical body with the acquired jump service and owned persistent
motion. Integration, position limits, terrain/world contact, affine preparation,
the first animation pass, new model rates, gravity/control forces and the actual
80-record history ring execute in source order. The animation pass consumes the
preceding rates. Class event descriptors are shared across prepared Delphi actors;
reference buffers remain actor-owned. The common ANM implementation is reused by
Mecc through its existing adapter, preserving its selection and admission rules.

Sixty-four continuous steps match 510,144 normalized words over all 22 actor
headers/reference buffers, the complete owner payload and all fifteen ordered
lists. The native control applies real class animation bounds before execution.
Both sides build their own state and receive the same commands, timestep and
flat terrain; native velocity, contacts and trajectories are outputs only.
The comparison executes the entered primary prefix, jump and physical body,
including the first ANM pass. It does not execute the full primary mode/clip
selector, second ANM pass, other actor callbacks or a complete world frame.

A separate silent source-data control runs two owners against shared class
resources, checks falling/contact/jump, duplicate preparation refusal, failure
quarantine, retained payload/effect membership and Session cleanup. These backend
guards do not claim native error-path parity. Nonordinary controls, immersion,
turbo and unacquired context producers are refused. Prototype PS2 lookups retain
unknown attribution; no prototype ABI/layout is imported.

Full primary/secondary composition, copy updates, water/turbo, selected-mission
admission, camera/HUD/audio and combat remain prerequisites. This CPU milestone
does not make Delphi playable or establish visual fidelity. Earlier standalone
results below retain their original, narrower scopes.

Combined source `50472dc895370f9b8ec6a0d552fcc92fd3530187` preserves the latest
Kabuto cold group/physical refresh and shared subjective-reference work. The
64-step native/Rust comparison passes again with stable source/runner hashes,
as does the two-owner source-data control. Its isolated workspace passes 728
Rust tests (20 ignored), 35 Python tests, Rustfmt, Clippy, site/JavaScript checks
and source-history review (145 commits, 1,693 unique blobs, zero findings).

Its exact MinGW build has a private ten-member validation draft with complete
dependency/toolchain notices and matching receipt/review, with zero technical
package blockers. Executable SHA256:
`a405ed6f6908570c32186f128bad88f644b8bd86aa7de4039a6bc8854844bd0f`;
draft ZIP SHA256:
`84bf09999ddbeef66027408a9891f3d090307959b505f31e767f8a4bf6a94863`.
This draft does not acknowledge live Delphi control or change the public download.

The exact executable also passes both silent common-runtime lifecycle endpoints
and three selected-opening cancellation cycles with no window or audio device.
They exercise the common runtime, not this Delphi API, manual controls, complete
cinematic playback or fidelity. The later research-method tooling merge retains
identical runtime source and passes the 36 current Python/site controls; its
source identity is separate from the original build receipt.

`delphi_jump::step` adds the acquired standalone jump/hold/release service. It
preserves the distinct impulse and launch-latch gates, hold acceleration and
countdown, release flags and stored height. The inline physical request chooses
the smaller value unless its current value is zero.
Object-local time uses the shared ordered-area clock, with no fixed timestep.

Eight hundred sixty-four scalar cases and 64 persistent sequences of 32 steps
match 3,543,904 normalized header/payload words. Original jump, request and time
instructions execute. Both implementations carry their own state between steps;
native output snapshots are never fed into Rust. Supplied boundary inputs cover
commands, launch blocking, mode/contact, rates/orientation, position/vertical
speed, two context words, declarations and ordered time areas. The controls
include owner exclusion, area ordering and zero/varied timesteps. Unrelated seeded
header/payload words are compared too. Original helper calls are retained in the
private acquisition trace; no behavior return is substituted.

This is not a gravity/trajectory, terrain or immersion producer, complete primary
turn or Session/live-controller integration. Those consumers remain prerequisites
before admitting gameplay. Finite-profile and clock guards are owned refusals,
not claims of native NaN/error-path parity. Prototype PS2 lookup was performed;
routine attribution remains unknown pending independent prototype algorithm
review. The PC debug behavior, not a prototype layout, defines this service.

Private jump REA evidence:
`ev_81edd7f516b102ff9f375ac159cd56604a7513dce54e9ec99e66d6fb4059e124`;
request helper:
`ev_bd13a1f19cef8f0c3769c135a72b17fb3b32bd885f86008246de9198f0ca116f`.

The combined source at `0c0139d6212b7bdf5e3312596734b4f3e20492a2` repeats all
2,912 jump controls with stable source/runner hashes and passes 725 Rust tests
(17 ignored), 35 Python tests, Rustfmt and Clippy. The common build retains the
latest Kabuto auxiliary geometry, Mecc and cinematic work. Session consumption
of the jump kernel remains a prerequisite, not an acknowledged player frame.

The exact GNU build for that source passes both silent common-runtime lifecycle
endpoints and three selected-opening cancellation cycles without a window or
audio device. Its asset-free private ten-member draft passes receipt, notices and
package verification without technical blockers. Executable SHA256:
`df0a96c8f8d833a6cd00355b6d4fcd733285daec278a05a16ed3dc3a743fd34c`;
draft ZIP SHA256:
`64efdf4516892d86270fb8444cb983978a8f77f38c06d7b2fabbe5fd144f88c0`.
These common-runtime checks do not execute the standalone jump service.
The subsequent Kabuto-auxiliary merge at
`60756cedcd4584974cdfad9486cc7979dea55c02` retains unchanged jump/request/time
source and passes 725 Rust tests (18 ignored), 35 Python tests, Rustfmt and
Clippy; its source identity does not replace the earlier build receipt.

`Session::initialize_delphi_physics` now owns the first-primary physical setup as
a distinct stage after special construction. `delphi_initial` loads the actual
seven scalar declarations and signed limit, restores inline defaults through
`physical_initial` (also used by Mecc), preserves the opaque physical word, stores
the current scale and clears controls. The native payload/physical link is an
owned presence flag, never an emulated pointer. Replay and unrelated/live-profile
inputs are refused; clearing the Session releases the group and physics together.

Two hundred fifty-six native/Rust initializer controls match 311,552 words across
the complete seeded headers and payloads. They vary all declared parameters,
scale, arbitrary dirty payload/header words and signed limits, including negative
values and the upper clamp. Original initialization instructions execute without
behavior substitutes; only the asserted payload/inline links are normalized.
The seeded payloads are supplied inputs, not native-output replay. Separate
source-data checks exercise real resource-backed Session ownership and replay
refusal. This initializer does not execute movement, frame scheduling or a
complete primary callback. Native refusal/error-path equivalence is not claimed.

REA initializer evidence:
`ev_26038f778a560c7c81c4b8271dbafcb03bfc74182e23adbf114d9b47a76db515`.
Prototype PS2 lookup remains an unknown attribution; no prototype ABI/layout is
imported into this PC contract.

Combined source `ea575f0d5500d5739a396203c07a02305e47b16f` repeats all 256
initializer cases with stable source/executable hashes and the real parameter
reader, and passes 719 Rust tests (17 ignored), 35 Python tests, Rustfmt, Clippy
and the resource-backed physics ownership/replay/clear control. Mecc camera and
dispatch plus Kabuto size work are retained in this shared build.

That exact GNU build also passes both silent common-runtime lifecycle endpoints
and three selected-opening cancellations. Its ten-member private draft verifies
complete notices and matching receipt/review with no technical package blockers.
Executable SHA256:
`62c658b7e8c9f276b6e8ef9864ea2b7e3ca0df75d5b814c92b3558130226e7bc`;
draft ZIP SHA256:
`e915e5038d95cc0158bf1aacb35ca05ae40364d68afa607d9ba0bef01509d177`.
These regressions do not execute Delphi control or establish visual fidelity.
The subsequent cinematic-FX merge at
`01ef47e9c4caf0bd01c829a658c1e6f04c0aab78` retains unchanged Delphi physical and
shared actor source and passes 720 Rust tests (17 ignored), 35 Python tests,
Rustfmt and Clippy; its later source is not substituted into the earlier receipt.

Thirty-two exact-reference CPU cases compare 127,692 normalized words: every
actor header, the full owner payload and all fifteen ordered registration lists.
Cases vary pose, scale, finite copy parameters, group size, local-player identity
and the supplied charge declaration. Original constructor, special, held-object
and declaration-reader instructions execute in the acquisition. The Rust side
constructs its own actors and lists; native state snapshots are not replayed as
inputs. Private reference inputs and reports remain outside the public source.

An additional 32 cold generic-to-Delphi native/Rust cases match 123,792 normalized
words across complete actor headers, owner payload and all fifteen ordered
lists. They vary supplied position/current/previous/angles, discarded generic
shell scale, enabled/disabled animation blending, copy counts/parameters, initial
charges and viewport. Original generic construction, type change, projection
math, history, special phase and animation selection execute. Only external
projection submission is intercepted; its finite matrix is retained privately
but not compared to a Rust renderer. Rust receives the supplied inputs, not
native actor snapshots. These controls do not cover arbitrary dynamic switches,
UID-managed multiplayer, mission producers, live ticking or graphics fidelity.

Six additional original-instruction declaration-reader controls distinguish the
charge field from its neighbor, last-write behavior and declaration reset. The
initial slot reads the effective declaration rather than assuming unlimited
charges. Synthetic tests cover this decoding and the bounded finite copy
parameter contract. Singular/nonfinite copy profiles remain explicit refusals.

The source-data control also checks typed incoming references, Mecc-profile
exclusion, rejected reinitialization and complete owned-registry clearing. An
unbound held-list member exercises a late backend failure: partial work is
retained, the owner is quarantined and a second attempt cannot allocate again.
These are owned-backend refusal checks, not native error-path parity claims.

The special-only phase does not execute surrounding player field selection;
the new cold player entry covers that field subset, not a complete live type
change. Neither executes copy or held-object updates, animation/physics ticks,
camera/HUD/audio integration, water behavior,
combat or campaign admission. The main selected-player path still prepares a
Mecc controller only. Delphi campaign and movement remain `todo` in the runtime
roadmap. No playable feature or visual fidelity is claimed by CPU comparisons.

Private REA evidence identities: special dispatch
`ev_888c71a02f9092e68ca24d197226e6c376c6c0044b233de7e9bf1b3fd25a35c4`;
auxiliary creation
`ev_0b9057a2ff107be3d4940c18c81414b827a23212df79322fe60e85473d79cd69`;
equipment reset
`ev_23e32a60600f13b8989e666992f8537a5e56cbd1a90cbd57b6a288977342f5ad`;
slot initialization
`ev_97ee354f10731048b1f728301084c4dfa31384ede145bd1cc27654cb9eb4bb7c`;
default getter
`ev_1707de0530ba5a8dfd93affa5b6ae7e65fc12aa2949f18ef789d4252ad83bc83`;
declaration reader
`ev_c91022ce991a3c2aad05c61700b742b707099a4a70e080c8b1ec3687ea42e2a6`.
Static inspection and controlled execution are distinct evidence.

Cold-player wrapper evidence:
`ev_7c2221184c98a112a75e98586915d666730afe83184441c413781af0539517d2`;
initial channel selection:
`ev_e35d0b1a855c48844a3f24c0a7fd0daf40e0590f8d6c1035a5ec5be162674d38`;
history transfer:
`ev_4590785fe8aba76794f5d596f8774b8a7cfd49210f36854d366b5d5a4e0a2e20`.
The combined camera/Kabuto/Delphi source at
`facf988e7b868ed1225ee45da8ec825ea678d20f` passes the repeated 32-case comparison,
714 Rust tests (17 ignored), 35 Python tests, Rustfmt, Clippy and the source-data
refusal/cleanup control. These cold-field results do not enlarge runtime admission.

The receipt-bound GNU build for that same source also passes both silent common
runtime lifecycle endpoints and three selected-opening cancellations. Its
private ten-member draft passes receipt/notices/package verification without
technical blockers. Executable SHA256:
`8e4f4f161b1e51021a5d40d7980065c8eebc96090f3621ddeb5f2acf58652c83`;
draft ZIP SHA256:
`5c90d0a864e21872950fe7d9ef12f3160c1739a26b9b6c6e4e3050bae649e9a5`.
These regressions do not call the Delphi factory or validate manual controls,
complete playback or visuals. No window or audio device is created.

Integrated source `6ead6a0088ef01d0aef700ec45a6fc2e7b03cb05` retains the
parallel Mecc/Kabuto/cinematic changes. Its isolated workspace passes 707 Rust
tests (17 ignored), 20 Python tests, Rustfmt, Clippy and the source-data control.
The normalized comparison is rechecked against this combined source, with
source and executable hashes captured before and after the run.

Source `5187904951cd049d4db3532c5082d891a4b01765` additionally retains the
cinematic inventory/diagnostic changes. The game-crate source is unchanged from
the compared runtime above. The combined workspace again passes 707 Rust tests
(17 ignored), Rustfmt and Clippy, with all 30 current Python/site tests passing.

The receipt-bound Windows build at
`6012206836aae5c594dd5250e632db604b5fa274` passes both silent development
lifecycle endpoints and three selected-opening cancellation cycles. These
regressions exercise the common menu build, not the Delphi special API, manual
controls, natural cinematic endings or visual fidelity. No window or audio
device is created by these controls.

An asset-free private draft has ten allowlisted members, complete notices,
matching build/review identities and no package-verifier blockers. Executable
SHA256: `c227099f295063bc6827573884c41da7a0cc33c41977d87e56d5e547fcfaf3dc`.
ZIP SHA256: `37880c59eb20426b8c5bdb7c1f6dfaa44d3d862a5efea883644cc3351880fd42`.
It remains a private validation draft; the public download is unchanged by this
CPU milestone.

The acquired 10,000-gap angular approach used by body alignment is now shared
with the Vimp active-response caller. Delphi's inputs, validation and arithmetic
remain unchanged; the additional scalar comparison does not expand Delphi runtime
or visual coverage. See [OWNED_NPCS.md](OWNED_NPCS.md) for the separate NPC scope.
