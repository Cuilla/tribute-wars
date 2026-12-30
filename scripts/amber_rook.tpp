ai "Amber Rook" {
    color = #D4A017
    archetype = "Economic counterpuncher"

    workers = 7
    planes = 2
    turrets = 3
    walls = 18
    bonus_extra = 18

    // --- Налоговая политика: сначала квота, потом экономика ---
    when timer < 12.5 {
        reserve quota * 1.05
    }
    when timer >= 20 {
        reserve quota * 0.25
    }
    when timer >= 12.5 and base_under_attack {
        reserve quota * 0.20
    }
    when timer >= 12.5 and timer < 20 and not base_under_attack {
        reserve quota * 0.45
    }

    // --- Бонусная дань: не рискуем перед проверкой квоты ---
    when timer < 13 {
        bonus 0
    }
    when timer >= 13 and timer < 20 {
        bonus 20
    }
    when timer >= 20 {
        bonus 35
    }

    // --- Авиация: добыча в начале и конце цикла, десант в спокойной середине ---
    when cycle >= 2 and timer < 13 {
        air mining
    }
    when cycle >= 2 and timer >= 20 {
        air mining
    }
    when cycle >= 3 and timer >= 13 and timer < 20 and quiet and planes >= 2 and soldiers >= 8 {
        air assault
    }

    // --- Экстренная оборона базы ---
    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }
    when cycle >= 2 and enemy_near and defenders < enemies and res >= soldier_cost {
        build soldier
        stop
    }

    // --- Ранняя экономика ---
    when workers == 0 and res >= worker_cost {
        build worker
    }
    when workers < 7 and spendable >= worker_cost {
        build worker
    }

    // --- Пассивный доход: дома только когда база в безопасности ---
    when cycle >= 2 and workers >= 5 and houses < 8 and not base_under_attack and spendable >= house_cost {
        build house
    }

    // --- Энергия и турели ---
    when cycle >= 2 and turrets < 3 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 3 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    // --- Стены и проходы для своих юнитов ---
    when cycle >= 2 and walls >= 8 and doors < 2 and spendable >= door_cost {
        build door
    }
    when cycle >= 2 and walls < 18 and spendable >= wall_cost {
        build wall
    }

    // --- Авиация после появления пехоты ---
    when cycle >= 2 and planes < 2 and soldiers >= 3 and spendable >= plane_cost {
        build plane
    }

    // --- Армия: базовый гарнизон, затем добивание в поздней игре ---
    when cycle >= 2 and soldiers < 8 and spendable >= soldier_cost {
        build soldier
    }
    when cycle >= 3 and alive_factions <= 3 and soldiers < 12 and spendable >= soldier_cost {
        build soldier
    }
}