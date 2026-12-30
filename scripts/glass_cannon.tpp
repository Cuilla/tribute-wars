ai "Glass Cannon" {
    color = #8E44AD
    archetype = "Tempo Rush"

    // --- Reserve policy: платим квоту вовремя, но не копим лишнего ---
    when timer < 12.5 {
        reserve quota * 1.08
        bonus 0
    }
    when timer >= 12.5 {
        reserve quota * 0.30
        bonus 25
    }

    // --- C1: только рабочие, ничего военного (cycle >= 2 для солдат/строений) ---
    when workers == 0 and res >= worker_cost {
        build worker
        stop
    }
    when cycle == 1 and workers < 4 and spendable >= worker_cost {
        build worker
    }

    // --- Пожарная оборона: солдат строится в тот же тик, когда база под ударом ---
    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }

    // --- Экономика до 5 рабочих, но только в тишину ---
    when cycle >= 2 and quiet and workers < 5 and spendable >= worker_cost {
        build worker
    }

    // --- 1 реактор → 2 турели, порядок жёсткий: сначала энергия, потом пушка ---
    when cycle >= 2 and reactors < 1 and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and reactors >= 1 and turrets < 2 and spendable >= turret_cost {
        build turret
    }

    // --- Стены только после турелей, иначе копим дыру в обороне ---
    when cycle >= 2 and turrets >= 2 and walls < 12 and spendable >= wall_cost {
        build wall
    }

    // --- Авиация: 2 самолёта в режиме mining до середины цикла, потом assault ---
    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= plane_cost {
        air mining
        build plane
    }
    when planes >= 2 and timer < 15 {
        air mining
    }
    when planes >= 2 and timer >= 15 {
        air assault
    }

    // --- Давление: солдаты до 8, но только когда база не горит ---
    when cycle >= 2 and not base_under_attack and soldiers < 8 and spendable >= soldier_cost {
        build soldier
    }

    // --- Дома: пассивный доход +1.5/с, не раньше 5 рабочих и не больше 6 ---
    when cycle >= 2 and workers >= 5 and houses < 6 and spendable >= house_cost {
        build house
    }
}