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

The common mission path currently has a partial base-pistol owner and functional
health/fuel overlay with a drawn white cross. Existing acquired inventory readers,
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
