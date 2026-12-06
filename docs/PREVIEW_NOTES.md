# Windows preview — combined lanes: Mecc shops and aiming, Kabuto, Delphi, Rippers

Preview tag: `preview-2026.12.07.1`.
Runtime source: `__SOURCE__`.
Executable SHA256: `__EXE__`.

This is an incomplete, unsigned development preview. Approximately 99% of the
project content is AI-generated according to the owner's estimate and has not
received comprehensive human review. Supply your own compatible PC installation.
The package contains the independent Rust + Bevy runtime, its receipt and
technical notices. It contains no original game data.

## What is new since preview .12.05.1

This is the first download that combines the work of every development lane.

**Mecc shops and aiming.** In High Village, walking into the mini-shop opens its
overlay. Clicking a row buys the Machine Gun or RPG through the real purchase
rules. Q and Tab switch between owned weapons and the slot HUD shows the selected
weapon and its ammunition. The crosshair now uses the game's own art in three
states: neutral, a red ring over ground nearer than the weapon's range, and red
brackets on an enemy building that is actually aimed at and within range. A
bought RPG destroys a marked barracks in ten direct hits and counts for the
objective.

**Kabuto.** Menu-owned Kabuto movement, mouse camera, jump and landing on the
installed terrain; left/right direction and terrain/water camera upload are
repaired. The ordinary left mouse button now reaches the attack input. A contact
can kill a Ripper: death pieces and blood reach the common effect renderer, the
world score is awarded and attack cries play. Kabuto reads animation data from
the original **Giants.exe** and needs the debug-enabled reference executable; with
another layout the mission explains that its preview is unavailable. This
preview's Kabuto work was recorded by its own lane on its own builds; it was not
re-accepted in ordinary Windows play on this executable.

**Delphi.** One process clock shared by menus and gameplay; the heading camera
reads the actual preceding view and viewport; authored camera views are published
through the common renderer instead of being refused; dialog-stack input context
and Delphi item access are owned at startup, preserving mission transitions.
Movement, swimming and the water jump/boost remain available, and inverted side
keys and left/right mouse rotation are corrected. Delphi work was recorded by its
own lane on its own builds.

**Rippers.** Classic body attacks against a free Mecc, state0 projectile
contacts, death pieces and blood trails through shared world owners, and dropped
health kits with their glow after a pistol kill. A damaged Mecc walking into a
kit picks it up. The health kit is recent and has no ordinary-play acceptance.

**Mecc campaign.** Starving!, The Wife, The Road Home and High Village follow
each other with their own objectives, notices, completion films and saved reached
record, as introduced in preview .12.05.1.

## How to reach it

Unzip and double-click **giants-rs.exe** beside your original **Giants.exe**, or
pick the installation folder. Open **Preview tools -> Browse all missions**.

- Mecc: **Mecc Story 2 -> High Village** (shop, weapons, aiming), or
  **Mecc Story 1 -> Starving!** to start the four-mission chain.
- Kabuto: **Kabuto first world -> Attack of the Evil Smarties**. Skip the partial
  opening. WASD (ZQSD on AZERTY) moves, the mouse turns, Left Alt jumps, Left
  Mouse attacks a creature in reach.
- Delphi: **Delphi first world -> Yan, the Samurai Smartie**. WASD (ZQSD) moves,
  Alt jumps, the mouse looks, right mouse boosts while wet.

Mecc: WASD and mouse move and aim, Left Mouse fires, right mouse holds jet
thrust, Space adds nitro, R changes view, Escape returns to the menu. See
QUICK_START.md for details.

## Validation of this exact executable

__VALIDATION__

Portable checks on the same source: 1,230 GNU workspace tests passed with 412
ignored, strict all-target Clippy, formatting, 48 Python checks, dashboard site
export and the all-reference source audit with no finding.

## Remaining work

Shop refusals, repeated purchases, ammunition limits and consumption; the rest of
the Mecc arsenal; actor occlusion of the crosshair; Windows keyboard acceptance
(deferred by the owner); Kabuto adrenaline, grabbing, feeding, growth and
campaign; Delphi combat, spells, bows and campaign; the Mecc squad and bases;
complete Ripper AI; full saved campaign continuity, checkpoints and native
world persistence; complete visual and audio fidelity.

The controls that validated gameplay supplied movement, look, pointer and fire
commands to the real input system. They injected no inventory, health, damage,
actor pose or readiness. They are separate from sustained Windows input.
