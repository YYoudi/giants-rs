# Windows preview: quick start

This is an incomplete, unsigned Windows x64 development preview. Approximately
99% of the current project content is AI-generated according to the owner's
estimate, and has not received comprehensive human review. Automated checks
do not establish complete playable missions or fidelity.

## Download and start

1. Obtain your own legal PC installation of Giants: Citizen Kabuto.
2. Download the Windows x64 ZIP from
   [preview .12.07.1](https://github.com/YYoudi/giants-rs/releases/tag/preview-2026.12.07.1).
   Use this explicit prerelease link to get the executable described below.
3. Extract the ZIP and keep its bundled notices. Move **giants-rs.exe** beside
   the original **Giants.exe**, in the game folder containing `Bin`. The different
   name preserves the original executable.
4. Double-click **giants-rs.exe**. It detects the adjacent installation and opens
   the integrated menu. No terminal, installer or launch arguments are needed.
5. Alternatively, leave the preview in its extracted folder and run it there.
   A folder picker asks for the installation and remembers that selection.

Choose the installation directory containing `Bin` and its `.gzp` archives. Do not select `Bin` itself, the
project source tree, a save directory or the directory above the installation.
The launcher does not copy original data into the download folder. User state is
stored separately under `%LOCALAPPDATA%\Giants-Recomp\preview` by default.

The independent **Preview All** profile is selected by default, with the mission
catalog unlocked. This is preview progress, not an imported original save,
restored inventory or completed campaign. Other profiles and original saves are
preserved. If all five slots are occupied and Preview All is absent, free a slot
in Player IDs to create it; the program never replaces an existing profile.

Open **Preview tools** in the upper-right corner for **Browse all missions**,
**Mecc test arena** and **Game installation...**. Changing the installation uses
the folder picker and restarts the preview. Escape in the test arena returns to
the menu. These actions do not require debug commands.

Installation selection and the startup log (`installation.txt` and `Giants.log`)
are stored beside the independent profiles in the user-data folder. A missing or
stale selection opens the picker when no adjacent installation is found.
Cancelling exits without loading. Startup errors appear in a dialog. `Play.ps1` is optional and also
supports graphical startup without arguments.

`Play.ps1 -DataRoot 'D:\Games\Giants' -CheckOnly` checks the selected directory
and prints the launch arguments without opening a game window.

## What to expect

This preview combines the Mecc, Kabuto, Delphi and Ripper work of all lanes.

**Mecc shops and aiming.** Choose **Mecc Story 2 -> High Village**. Walk into the
small shop building to open its overlay, click a weapon row to buy the Machine
Gun or RPG, then leave the overlay. Q and Tab switch between owned weapons; the
bottom-right slots show the selected weapon and its ammunition. The crosshair
uses the game's own art: orange when nothing is in range, a red ring over ground
nearer than the weapon's range, and red brackets only on an enemy building that
is actually aimed at and within range. Left mouse fires. Shop refusals, repeated
purchases, ammunition limits and the remaining arsenal are still incomplete.

**Development teleport keys.** In a Mecc mission, **F1** moves the Mecc near the
declared shop, **F2** near the selected damageable building and **F3** back to the
mission start. These are preview development shortcuts, not original controls:
they skip the route and can skip mission conditions. A mission without the
declared object only logs a refusal. **F10** quits and **Esc** returns to the menu.

**Kabuto.** Choose **Kabuto first world -> Attack of the Evil Smarties**. Skip the
partial opening. WASD (ZQSD on AZERTY) moves, the mouse turns and looks, Left Alt
jumps and Left Mouse attacks a creature in reach. Contact can kill a Ripper, with
death pieces and blood. Adrenaline, grabbing, feeding, growth and the rest of the
campaign are not playable yet. Kabuto reads animation data from the original
**Giants.exe** in the selected installation and needs the debug-enabled reference
executable; with another layout the mission explains that its preview is
unavailable. Nothing is written to the installation.

**Delphi.** Choose **Delphi first world -> Yan, the Samurai Smartie**. Escape
skips the partial opening. WASD (ZQSD) moves, Alt jumps, the mouse looks and the
configured right mouse button boosts while wet. Ground movement, swimming, water
entry and exit, the heading camera and authored camera views work. Combat,
spells, the bow arsenal and complete controls remain unavailable.

**Campaign chain.** **Starving!**, **The Wife**, **The Road Home** and **High
Village** can follow each other with their own objectives: collect and return
twenty meat, rescue the wife, carry her home, then destroy five marked Ripper
barracks with the pistol or a bought weapon. Each completed mission enters the
next one and saves the reached record.

**Ripper health.** A classic or large Ripper killed with the pistol leaves a glowing
health kit. A damaged Mecc that walks into it picks it up and sees the health
notice. This is recent and has not been accepted in ordinary Windows play.

For the guard barracks of an earlier preview, choose **Preview tools -> Browse
all missions -> Mecc Story 4 -> Gordon & Bennett's Dilemma**. Approach the declared building and
shoot with the normal pistol. Its source health poses update rendering and
collision; terminal damage plays source sounds/effects and removes the barracks.
Returning to the menu and entering again restores it. No activation script is needed.

For Rippers, choose **Mecc Story 2 -> The Wife** and use normal movement/jet to
approach the declared enemies. Their movement, ranged attacks and bounded
nonlethal damage use the common runtime. Lethal, health-drop and corpse services
are present in the merged source with separately scoped controls. This preview's
building/mission regressions do not certify complete encounters: a lethal Mecc
continuation, special close attacks and projectile impact consumers remain
incomplete. See [the NPC integration record](OWNED_NPCS.md) and the bundled
release notes for precise evidence and remaining limits.

Open **Preview tools -> Browse all missions**.
For the added class101 palms, choose **Mecc Story 1 -> A Boy Called Timmy**.
The same normal pistol destruction also remains available for class102 palms
in **Starving!**: their foliage
disappears with wood effects and sound, leaving a solid, separately damageable
stump. Other tree profiles remain incomplete. In **The Road Home**, approach the
wife to carry her, then reach the authored return destination. This starts the
completion film and, after its natural end, enters **High Village**. That next
mission's AI remains partial. No feature-enable script is needed for either path.

The entry point is the integrated menu. Select a mission there. Openings may be
skippable; resident Mecc controls are available only where the build can admit
the required player state. Other entries may remain inspection views. Mission
completion, active enemies, full combat, the Mecc squad and bases, the Kabuto and
Delphi campaigns, multiplayer and full saved campaign continuity are incomplete. CPU-validated services
may not yet be connected to this menu-to-mission path.

In a Delphi or Kabuto free-camera inspection, **F7** focuses the initial body;
**R** resets that view. Delphi uses its declared-start inspection view. Kabuto
uses the acquired profile when the supplied installation is compatible. These
are scene inspections, with gameplay controls still unavailable. An unsupported
profile keeps the existing free view and shows a status message.

For the current Mecc path, select **Start New Single Player Game**, wait for the
mission to load and use **Escape** to skip the opening. The default Mecc bindings
are **WASD** for movement, mouse motion for aiming, **right mouse held** for thrust,
**Space** for nitro where supported, **left mouse** for the diagnostic pistol and
**R** for the view toggle. **Escape** returns to the menu. Check the profile's
Mecc control options if bindings were changed. The normal controller can present
the source jet models, acquired descent animation, base-pistol projectile and
health/fuel gauges in snapshots that contain those integrations. No replay or
experimental-backend flag is needed to activate supported normal controls.

For **Starving!** (Story2), open **Preview tools -> Browse all missions -> Mecc**.
Let the opening finish, or skip it with Escape, then dismiss objectives when
shown. Follow the F8 herd hint, hunt Vimps and walk over their settled meat.
Previews containing the complete Starving return support twenty carried meat
followed by return to the father on the starting plateau. The hint then points
to that authored destination. Use jet/nitro and skirt steep cliffs on the way
back. Satisfying the return starts the following record's cinematic, then resumes
the player in **The Wife** with cleared meat. Read your ZIP's exact release notes:
earlier .11.4 only collects meat and cannot complete this objective.

Preview .14.2 also checks **The Road Home**: approach the declared wife to
pick her up, then carry her to the authored return destination. This starts the
completion film and enters **High Village** after its natural end. High Village's
complete mission remains uncertified; generic platform footprints and full named
actor initialization remain explicit requirements. Ordinary admitted palms can
be shot and leave a separately
colliding, damageable stump; other vegetation profiles remain incomplete.

No diagnostic script enables supported normal actions. Other mission
completion, live Smartie AI, general feeding/economy and complete
native world/inventory continuity remain incomplete. Authored herd declarations
are used on supported Mecc maps; declarations on other character/multiplayer
maps do not enable their gameplay.

Read the release notes accompanying your ZIP for its exact runtime source,
included features and actually completed checks. Current main, later captures
and earlier preview acceptance do not update that executable. Brief OS mouse
pulses and supplied-command GPU diagnostics do not establish sustained held-input
flight, nitro, descent and landing as one continuous interaction. The descent
rule requires sufficient vertical speed and floor clearance; releasing thrust
alone does not select it. Combat, impact and native world ownership remain partial.
Historical captures retain their recorded build and do not expand this scope.

Movement uses physical WASD, Space and Ctrl where supported; right mouse controls
the view in inspection modes. Follow the on-screen hints for the active mode.
Do not treat development shortcuts as original-game controls. Report the release
tag, selected mission, GPU and exact steps when a control fails.

## Requirements and troubleshooting

- Windows x64 and a graphics driver supporting the runtime's Vulkan or Direct3D 12
  backend are required. A minimum supported Windows version and GPU are not yet
  established by a hardware compatibility matrix.
- For rendering initialization failures try `-Backend dx12` or `-Backend vulkan`.
- The primary reference is the debug-enabled PC build dated December 18, 2000.
  Earlier comparisons used version 1.449. Broad compatibility across retail/GOG
  editions is not yet certified. A recognized archive directory is not proof
  that every required asset exists or that the edition is supported.
- Keep the startup error and Giants.log locally. Include the preview tag and
  GPU model in a bug report; do not attach original assets, archives, memory
  dumps, personal paths or private save data.
- If Windows blocks the unsigned program, inspect the download source and the
  published SHA-256 checksum. The project does not provide a signing certificate.

## Build without Visual Studio

Install Rust's GNU Windows toolchain and MinGW-w64 on `PATH`, then run from the
repository root:

```powershell
cargo +stable-x86_64-pc-windows-gnu build --locked --release -p giants-app --target x86_64-pc-windows-gnu
.\target\x86_64-pc-windows-gnu\release\giants-app.exe --data-root 'D:\Games\Giants' --scenario world --mecc-dev --mecc-menu --user-data-root "$env:LOCALAPPDATA\Giants-Recomp\preview"
```

Use the recorded toolchain for a specific preview. No game assets are downloaded
by the build. Python is needed for project checks and packaging, not to run the
extracted preview.
