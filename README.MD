# Tribute Wars: AI Spectator Arena

An observer-style simulation built in Rust using `macroquad`, featuring 2 to 8 autonomous AI factions. These factions gather resources, build up armies, deploy transport aircraft, engage in combat, and must pay a mandatory tribute at the end of every cycle.

## Core Rules and Map

- **White cells** represent full resource deposits (`100/100`). As resources are extracted, these cells darken, shifting from white to gray and eventually black.
- **Brown rocks** are impassable obstacles, generated based on a map seed. Ground units navigate around them using the A* algorithm, without cutting corners diagonally.
- **Base connectivity** is guaranteed during map generation; a traversable path exists between all bases.
- **Tribute cycles** occur every `35` seconds, at which point a quota is checked. The initial quota and the incremental increase depend on the map size:

| Map Size | Initial Quota (C1) | Increase per Cycle |
|---|---:|---:|
| **Tiny (`28×28`)** | `120` | `+80` |
| **Small (`38×38`)** | `155` | `+105` |
| **Medium (`48×48`)** | `195` | `+135` |
| **Large (`60×60`)** | `240` | `+170` |

Any faction that fails to accumulate the required amount of resources is automatically eliminated. During the first cycle (C1), all AI factions are prohibited from constructing military units—this period is dedicated entirely to economic development and preparation for the first tribute payment. - **Bonus Tribute and Rewards** — if there is a sufficient surplus, the AI ​​can send an additional tribute to receive a unique upgrade:
- **Hyper Drills (`DRL`)** — accelerates resource extraction and increases carrying capacity. 
- **Aegis Armor (`ARM`)** — boosts the health of the base and all units (includes partial healing). 
- **Plasma Rifles (`PLS`)** — increases the damage and firing range of soldiers. 
- **Ion Thrusters (`THR`)** — increases the movement speed of ground and air units. 
- **Orbital Drop (`DRP`)** — instantly deploys reinforcements (2 soldiers and 1 worker with `+15%` bonus HP). 
- **Terra-Enricher (`TER`)** — permanently boosts extraction speed and carrying capacity (`+15%` each) without snapping depleted tiles back to `100/100`.

## Units

| Unit | Cost | HP | Features |
|---|---:|---:|---|
| **Worker** | `25` | `45` | Rhombus-shaped. Gathers resources from white tiles and transports them to the base. |
| **Soldier** | `45` | `95` | Circle with a white ring. Defends the base and attacks enemy units (including aircraft) and bases. |
| **Plane** | `75` | `120` | Flies directly **over cliffs** at a speed of `6.2`. Can transport up to **3 units** (workers and soldiers). |

### Aircraft Logic
- **Assault** — picks up soldiers from its own base, flies over cliffs, and deploys them near the nearest enemy base.
- **Mining & Return Pickup** — picks up workers and transports them to distant, resource-rich deposits; idle or returning planes also pick up distant full/returning workers and fly them back to base. Each active Mining/Pickup plane reserves its target area so multiple planes do not duplicate trips. - **On-board Indicators** — three cargo slots are displayed beneath the aircraft (a green dot represents a worker, a white dot represents a soldier, and an empty circle indicates an available slot).
- **Low HP Retreat & Repair** — when HP drops below `30%`, the plane drops its cargo and retreats to base for repair (`8s` minimum cooldown, repairing up to `>= 75%` HP) before accepting new passengers or missions.
- **Upon Being Shot Down** — passengers perform an emergency ejection to the nearest traversable tile, sustaining a loss of HP (if only impassable terrain, such as cliffs, is nearby, the unit is lost), and the faction waits `18s` before rebuilding a plane.

## Named AI Factions (Selectable in Menu)

Before launching a simulation, toggle which of the 8 AI factions participate (minimum 2). Each faction has its own archetype, economy targets, fortification limits/geometry, and air/tribute script:
- **Crimson (`Warlord`)** — Aggressive pressure (`6` workers, `2` planes, `3` turrets, `12` forward-angled walls, `7` early soldiers cap).
- **Cobalt (`Architect`)** — Balanced builder (`6` workers, `2` planes, `3` turrets, `15` walls, early reactors).
- **Emerald (`Harvester`)** — Glass-cannon economy (`7` workers, `1` plane, `1` turret, `12` light walls, Mining-focused).
- **Solar (`Inquisitor`)** — Tribute Hunter (`6` workers, `1` plane, `2` turrets, `12` walls, `+0` bonus threshold, careful reserve).
- **Amethyst (`Skywright`)** — Airborne specialist (`7` workers, `3` planes, `2` turrets, `10` walls, mixed Assault & Mining airlifts).
- **Ember (`Pyromancer`)** — Early rusher (`6` workers, `2` planes, `3` turrets, `8` minimal walls, `8` early soldiers cap, forward turrets).
- **Teal (`Sentinel`)** — Turtle defender (`6` workers, `1` plane, `3` turrets, `18` walls — highest fortification count).
- **Nova (`Vanguard`)** — Balanced high-tech (`6` workers, `2` planes, `3` turrets, `12` walls, `+10` bonus threshold, flexible air-ground play).

### Base Fortifications (Cycle 2+)
- **Organic Layout** — instead of a rigid square, each AI chooses placement dynamically based on terrain (hugging natural rocks and existing walls), enemy direction (turrets face enemies, reactors shelter behind the base), spacing, and per-faction angular waves.
- **Wall** (`15`, `260 HP`) — blocks ground movement and blocks enemy projectiles/lasers (friendly units and turrets can shoot out through their own walls).
- **Door** (`20`, `200 HP`) — built strictly as a pass-through gate between opposite open sides with walls/rocks on the perpendicular sides (never inside solid walls). Owning AI's units pass through freely; enemy units and projectiles are blocked.
- **Turret** (`55`, `180 HP`) — stationary defense (`range 5.2`, `18 dmg`, requires `1` power). Fires at enemy ground units and aircraft when powered.
- **Reactor** (`65`, `220 HP`) — generates `2` power capacity to keep turrets online. If reactors are destroyed, excess turrets shut down.
- **House** (`20`, `150 HP`) — generates passive income (`+1.5/s`) for the faction.
- **Post-Victory Continuation (Peace Era)** — when one AI remains, the victory banner is shown and logged once, and the simulation keeps running: all surviving Reactors and Turrets of the winner are replaced with **Houses**, both **worker and plane caps are removed**, and the AI actively expands its settlement with **Walls, Houses, and Doors**.

## AI Decision Log Window (Separate Window)

In simulation mode, the AI ​​decision log opens in a **separate system window**, which can be moved to another monitor and resized independently of the main game window.
- Opening/Closing: Use the **`Open AI Decision Log Window (L)`** button in the side panel or press the **`L`** key.
- **Filters**: Available by category (`ALL`, `PROD`, `BLD`, `TRIB`, `CMBT`, `MINE`, `AIR`) and by faction.
- **Copying**: The **`Copy`** button (or **`Ctrl+C`** while in the log window) copies the filtered list of decisions to the clipboard.
- **List Management**: Supports mouse-wheel scrolling, **`Follow` / `Hold`** modes (for automatic scrolling to new entries), and a **`Clear`** button. - When closing the game or returning to the main menu, the separate log window closes automatically.

## Copying the Event Log

In the game's side panel, next to the **`EVENT LOG`** heading, there is a **`Copy`** button that copies the match event history (up to the 50 most recent entries, in chronological order) to the clipboard.

## Controls

- **`W / A / S / D`** or arrow keys — move the camera.
- **Right-click / Middle-click + drag** — pan the map.
- **Mouse wheel** — zoom (centered on the cursor).
- **`R`** — reset the camera to the center of the map.
- **`Space`** — pause / resume.
- **`L`** — open / close the AI ​​decision log window.
- **`Enter`** (in the main menu) — start the simulation.

## Project Structure

- `src/main.rs` — entry point, selection of the launch mode (game or separate log window), and the main loop.
- `src/rng.rs` — deterministic random number generator and noise functions (`SplitMix64`, `fbm_noise`).
- `src/types.rs` — constants, map size quotas, structures for units/factions/logs, and action types.
- `src/grid.rs` — map generation (resources and rocks),connectivity, and A* pathfinding.
- `src/game.rs` — simulation, production AI, logic for workers/soldiers/aircraft, tribute cycles, copying the Event Log, and sending decisions to an IPC file.
- `src/log_window.rs` — managing a separate window process for the AI ​​decision log, reading the IPC file, and handling filters, scrolling, and copying.
- `src/render.rs` — rendering the map, units, aircraft, effects, and the sidebar (which includes an "Event Log" copy button).
- `src/ui.rs` — buttons and the initial setup screen.

## Building and Running

```bash
cargo run --release
```

To build the executable without running it:

```bash
cargo build --release
```
