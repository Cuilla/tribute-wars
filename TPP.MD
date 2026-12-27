# T++ (Tribute++) Language Guide

**T++ (Tribute++)** is the built-in scripting language for writing custom AI controllers in the **Benchmark Mode (`BENCHMARK (T++)`)** of *Tribute Wars: AI Spectator Arena*.

---

## 1. Quick Start

1. Launch the game and click **`BENCHMARK (T++)`** on the main menu.
2. Example scripts from the `scripts/` folder (`titan_eco.tpp`, `sky_blitz.tpp`) are automatically loaded in the left panel.
3. To add your own script:
   - click **`+ New`** (or **`Paste`** from the clipboard), edit the code in the built-in editor, and click **`Save & Add`**;
   - or save a **`.tpp`** file into the `scripts/` folder and click **`Scan`**.
4. Optionally toggle built-in AI opponents (`Cri`, `Cob`, `Eme`, `Sol`, `Ame`, `Emb`, `Tea`, `Nov`).
5. Choose a map size (`28`, `38`, `48`, `60`), number of matches (`10`, `25`, `50`, `100`), and click **`RUN BENCHMARK`**.
6. As matches finish, the results table on the right updates live (click **`Copy Table`** to copy it as Markdown).

> At least **2 participants** are required (for example, 2 custom T++ scripts or 1 script + 1 built-in AI). If more than `8` participants are enabled, each match drafts a balanced random roster of `8`.

---

## 2. Script Structure

Every T++ file contains a single `ai "Name" { ... }` block:

```tpp
ai "Iron Bastion" {
    // Comments: // to end of line (or # when not a #RRGGBB hex color)
    color = #E74C3C
    archetype = "Fortress"

    // Declarative parameters (optional)
    workers = 6
    planes = 2
    turrets = 3
    walls = 14
    bonus_extra = 15

    // Dynamic rules (evaluated top-to-bottom on every AI tick)
    when timer < 12.5 {
        reserve quota * 1.05
    }

    when cycle >= 2 and base_under_attack and res >= 45 {
        build soldier
        stop
    }

    when workers < 6 and spendable >= 25 {
        build worker
    }
}
```

### Two Execution Modes
- **Parameters only (no `when`/`if` rules)**: uses the standard Tribute Wars AI logic parameterized by your values (`workers`, `walls`, `turrets`, `reserve_early`, `bonus_extra`, etc.). Great for quick strategy tuning.
- **With rules (`when`/`if`)**: the game evaluates your rules top-to-bottom on every AI tick. You directly control when to save for tribute, build units or fortifications, switch aircraft modes, and so on.

> Cycle 1 rule (`C1`): soldiers, planes, and fortifications can only be built starting from **Cycle 2** (`cycle >= 2`).

---

## 3. Declarative Parameters

| Parameter | Type | Range / Values | Description |
|---|---|---|---|
| `color` | `#RRGGBB` | hex color | Faction color in charts and results table |
| `archetype` | `"string"` | any text | Short strategy label |
| `personality` | identifier | `balanced`, `aggressive`, `economic`, `tribute_hunter` | Base personality (when no `when` rules are defined) |
| `workers` | number | `1..20` | Target worker count |
| `planes` | number | `0..8` | Target plane count |
| `turrets` | number | `0..8` | Target turret count |
| `walls` | number | `0..40` | Wall limit |
| `doors_ratio` | number | `1..12` | Wall/house-to-door ratio |
| `bonus_extra` | number | `>= 0` | Surplus above `bonus_min` required to send bonus tribute |
| `reserve_early` | number | `0.0..2.0` | Fraction of `quota` reserved when `timer < 20` |
| `reserve_urgent` | number | `0.0..2.5` | Fraction of `quota` reserved when `timer < 12.5` |
| `fort_soldiers` | number | `0..18` | Minimum soldiers before building fortifications |
| `assault_soldiers` | number | `2..18` | Minimum soldiers near base to launch an `Assault` airlift |
| `early_soldiers` | number | `0..18` | Soldier cap during cycles `C1–C3` |
| `wall_bias` | number | `-4.0..6.0` | Wall placement bias toward the nearest enemy |
| `turret_dist` | number | `2.0..5.5` | Preferred turret distance from base |
| `wave` | number | `0.0..8.0` | Angular wave frequency for organic wall shapes |

---

## 4. Rules and Actions

Rule syntax (`if` can be used as an alias for `when`):

```tpp
when <condition> {
    <action 1>
    <action 2>
}
```

### Available Actions
| Action | Description |
|---|---|
| `build worker` | Train a Worker (`25`) |
| `build soldier` | Train a Soldier (`45`, `C2+`) |
| `build plane` | Build a Plane (`75`, `C2+`) |
| `build wall` | Build a Wall (`15`, `C2+`) |
| `build door` | Build a pass-through Door in walls (`20`, `C2+`) |
| `build turret` | Build a Turret (`55`, `C2+`, requires `1` power) |
| `build reactor` | Build a Reactor (`65`, `C2+`, supplies `+2` power) |
| `build house` | Build a House (`20`, `C2+`, generates `+1.5/s` passive income) |
| `reserve <expr>` | Override the tribute reserve for this tick (updates `spendable`) |
| `bonus <expr>` | Dynamically set the bonus tribute threshold |
| `air assault` | Prefer aerial troop drops (`Assault`) |
| `air mining` | Focus planes on worker shuttles & pickups (`Mining` / `Pickup`) |
| `air auto` | Automatic mission selection based on profile |
| `stop` | Stop evaluating further rules on this tick |

At most **one unit** (when `build_cooldown` is ready) and **one building** (when `fort_cooldown` is ready) can be constructed per tick.

---

## 5. Built-in Variables

### Economy & Cycle
- `cycle` — current cycle number (`1, 2, 3...`).
- `timer` — seconds remaining until tribute check (`35.0 → 0.0`).
- `quota` — mandatory tribute quota for the current cycle.
- `res` (or `resources`) — current faction resources.
- `reserve` — current tribute reserve.
- `spendable` — `res - reserve` (available surplus).
- `rewards` — number of bonus rewards unlocked so far.
- `house_income` — current passive income per second from Houses.
- `total_mined` — total resources mined in the match.

### Units, Fleet & Structures
- `workers`, `soldiers`, `planes` — current unit counts (including passengers aboard planes).
- `turrets`, `reactors`, `walls`, `doors`, `houses` — alive building counts.
- `power_used`, `power_cap` — consumed and available power.

### Combat & Situation
- `enemies` — enemy soldiers within `< 10` tiles of base.
- `defenders` — own soldiers within `< 10` tiles of base.
- `enemy_near` — `true`/`1` if an enemy soldier is within `< 7.5` tiles.
- `base_hp`, `base_max_hp` — current and maximum base HP.
- `base_under_attack` — `true`/`1` if the base recently lost HP.
- `quiet` — `true`/`1` if no combat occurred anywhere for `>= 15s`.
- `alive_factions` — number of surviving factions.
- `win_mode` — `true`/`1` if this faction has already won (Peace Era).

### Cost Constants
- `worker_cost` (`25`), `soldier_cost` (`45`), `plane_cost` (`75`)
- `wall_cost` (`15`), `door_cost` (`20`), `turret_cost` (`55`), `reactor_cost` (`65`), `house_cost` (`20`)

---

## 6. Operators & Functions

- **Arithmetic**: `+`, `-`, `*`, `/`, unary `-`, parentheses `(...)` (division by `0` safely returns `0`).
- **Comparisons**: `==`, `!=`, `<`, `<=`, `>`, `>=`.
- **Logic**: `and` / `&&`, `or` / `||`, `not` / `!`.
- **Boolean literals**: `true` (`1`), `false` (`0`).
- **Functions**:
  - `min(a, b)` — minimum of two numbers.
  - `max(a, b)` — maximum of two numbers.
  - `clamp(x, lo, hi)` — clamp `x` to `[lo, hi]`.
  - `abs(x)` — absolute value.

---

## 7. Strategy Examples

### Example 1: Pure Declarative Tuning (no `when` rules)
```tpp
ai "Steel Wall" {
    color = #5DADE2
    archetype = "Turtle"
    personality = economic
    workers = 7
    planes = 1
    turrets = 3
    walls = 20
    bonus_extra = 20
    reserve_early = 0.5
}
```

### Example 2: Smart Civic Builder with Passive House Income
```tpp
ai "Civic Empire" {
    color = #F4D03F
    archetype = "Merchant"

    when timer < 12.5 {
        reserve quota * 1.05
    }
    when timer >= 12.5 and timer < 20 {
        reserve quota * 0.45
    }

    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }

    when workers == 0 and res >= worker_cost {
        build worker
        stop
    }

    // Focus on workers early
    when workers < 6 and spendable >= worker_cost {
        build worker
    }

    // Defend if outnumbered near base
    when cycle >= 2 and enemies > defenders and res >= soldier_cost {
        build soldier
        stop
    }

    // Build Houses for passive income (+1.5/s each)
    when cycle >= 2 and workers >= 5 and houses < 8 and spendable >= house_cost {
        build house
    }

    // 1 Reactor + 2 Turrets to protect the district
    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    when cycle >= 2 and walls < 10 and spendable >= wall_cost {
        build wall
    }

    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= plane_cost {
        air mining
        build plane
    }

    when cycle >= 2 and soldiers < 7 and spendable >= soldier_cost {
        build soldier
    }
}
```

### Example 3: Quota-Adaptive Aggressor
```tpp
ai "Red Comet" {
    color = #FF5252
    archetype = "Rusher"

    when timer < 13 {
        reserve quota * 1.05
        air mining
        bonus 0
    }
    when timer >= 13 {
        reserve quota * 0.35
        air assault
        bonus 30
    }

    when cycle >= 2 and base_under_attack and res >= 45 {
        build soldier
        stop
    }
    when workers < 5 and spendable >= 25 {
        build worker
    }
    when cycle >= 2 and quiet and workers < 7 and spendable >= 25 {
        build worker
    }
    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= 75 {
        build plane
    }
    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= 65 {
        build reactor
    }
    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= 55 {
        build turret
    }
    when cycle >= 2 and walls < 8 and spendable >= 15 {
        build wall
    }
    when cycle >= 2 and soldiers < 10 and spendable >= 45 {
        build soldier
    }
}
```

---

## 8. Reading the Results Table

| Column | Meaning |
|---|---|
| `#` | Rank (sorted by `Win%`, tie-broken by `AvgCyc`) |
| `AI Name` | Script name from `ai "..."` or built-in AI |
| `Type` | `T++` (custom script) or `AI` (built-in) |
| `G` / `W` | Games played / Wins |
| `Win%` | Win percentage |
| `AvgCyc` | Average cycles survived |
| `QuotaE` | Eliminations from missed tribute quota |
| `CmbtE` | Eliminations from base destruction in combat |
| `AvgRw` | Average bonus rewards unlocked |
| `AvgMin` | Average total resources mined |
| `PkBld` | Average peak building count |

## 9. Balance & Debugging Tips
- If your script suffers many **`QuotaE`** losses — increase `workers`, add `reserve quota * 1.05` when `timer < 12.5`, and switch planes to `air mining` before quota checks.
- If it suffers many **`CmbtE`** losses — add `when cycle >= 2 and base_under_attack and res >= 45 { build soldier; stop }`, build 1 Reactor + 2 Turrets, and add perimeter Walls.
- If **`Save & Add`** shows a red status line at the bottom of the editor, it includes the exact line number (`Line N: ...`).
- Saved filenames in `./scripts/` are generated automatically from the AI name (alphanumeric + `_`).
