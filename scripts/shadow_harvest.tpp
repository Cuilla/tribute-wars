ai "Shadow Harvest" {
    color = #9B59B6
    archetype = "Adaptive Swarm"

    // Базовые цели
    workers = 7
    planes = 2
    turrets = 2
    walls = 12
    bonus_extra = 18
    reserve_early = 0.55
    reserve_urgent = 1.1

    // === Квота — святое ===
    when timer < 12.0 {
        reserve quota * 1.08
        air mining
        bonus 0
    }
    when timer >= 12.0 and timer < 19.0 {
        reserve quota * 0.42
    }

    // === Экстренная защита ===
    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }
    when cycle >= 2 and enemies > defenders + 1 and res >= soldier_cost {
        build soldier
        stop
    }

    // === Ранний экономический буст ===
    when workers < 5 and spendable >= worker_cost {
        build worker
        stop
    }
    when workers < 7 and spendable >= worker_cost and not base_under_attack {
        build worker
    }

    // === Пассивный доход (сердца стратегии) ===
    when cycle >= 2 and workers >= 5 and houses < 7 and spendable >= house_cost {
        build house
    }

    // === Энергия и оборона ===
    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }
    when cycle >= 2 and walls < 10 and spendable >= wall_cost {
        build wall
    }

    // === Воздушная поддержка ===
    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= plane_cost {
        air mining
        build plane
    }
    when cycle >= 3 and planes >= 1 and soldiers >= 4 and quiet {
        air assault
    }

    // === Основной набор солдат ===
    when cycle >= 2 and soldiers < 6 and spendable >= soldier_cost {
        build soldier
    }
    when cycle >= 3 and soldiers < 9 and spendable >= soldier_cost and not quiet {
        build soldier
    }

    // === Поздняя агрессия ===
    when cycle >= 4 and soldiers >= 7 and spendable >= soldier_cost {
        build soldier
    }
}