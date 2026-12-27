ai "Tidekeeper" {
    color = #1ABC9C
    archetype = "Tide"

    // ПРИЛИВ: запас на дань плавно растёт по мере приближения проверки
    // timer 28+ -> 20% квоты, 20 -> 53%, 12.5 и меньше -> ~105%
    when true {
        reserve quota * clamp((28 - timer) / 15, 0.2, 1.05)
        air mining
        bonus 40
    }

    // Крепкая экономика и тишина: можно охотнее слать бонусную дань
    when cycle >= 3 and workers >= 8 and quiet {
        bonus 10
    }

    // Аварийное восстановление добычи
    when workers == 0 and res >= worker_cost {
        build worker
        stop
    }

    // ШТОРМ: враг сильнее у базы. Резерв тратим, только если успеем отбить квоту
    when cycle >= 2 and (enemies > defenders or base_under_attack) and res >= soldier_cost and (timer > 16 or res - soldier_cost >= quota) {
        build soldier
        stop
    }

    // ЭКОНОМИКА: цель по рабочим растёт с циклом
    when workers < min(5 + cycle, 11) and spendable >= worker_cost {
        build worker
    }

    // ГАРНИЗОН: небольшая армия, растущая со временем
    when cycle >= 2 and workers >= 5 and soldiers < min(1 + cycle, 9) and spendable >= soldier_cost {
        build soldier
    }

    // ОБОРОНА: сначала энергия, потом турели
    when cycle >= 2 and turrets < min(cycle - 1, 3) and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < min(cycle - 1, 3) and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    // ДОХОД: дома окупаются примерно за 13 секунд
    when cycle >= 2 and workers >= 6 and houses < 8 and not enemy_near and spendable >= house_cost {
        build house
    }

    // СТЕНЫ: только после первой турели, чтобы не съедать на неё деньги
    when cycle >= 3 and turrets >= 1 and walls >= 5 and doors < 1 and spendable >= door_cost {
        build door
    }
    when cycle >= 3 and turrets >= 1 and walls < 12 and spendable >= wall_cost + 10 {
        build wall
    }

    // АВИАЦИЯ
    when cycle >= 3 and planes < 2 and workers >= 7 and soldiers >= 3 and spendable >= plane_cost {
        build plane
    }

    // ЦУНАМИ: поздний десант, когда дома спокойно и до проверки есть время
    when (cycle >= 6 or alive_factions <= 2) and soldiers >= 7 and enemies == 0 and timer > 14 {
        air assault
    }
    when (cycle >= 6 or alive_factions <= 2) and soldiers < 14 and planes >= 1 and spendable >= soldier_cost + 20 {
        build soldier
    }
}
