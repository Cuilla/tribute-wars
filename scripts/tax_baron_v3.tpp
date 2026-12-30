ai "Tax Baron v3" {
    color = #FFD700
    archetype = "Emperor"

    workers = 9
    planes = 3
    turrets = 4
    walls = 16
    doors_ratio = 4
    bonus_extra = 0

    // --- 1. Умный резерв (с 70% учётом реального пассивного дохода домов) ---
    when timer < 12.5 {
        reserve clamp(quota * 1.04 - house_income * max(0, timer - 2.5) * 0.70, 0, quota * 1.04)
        bonus 0
    }
    when timer >= 12.5 and timer < 20.0 {
        reserve clamp(quota * 0.45 - house_income * max(0, timer - 4.0) * 0.50, 0, quota * 0.50)
        bonus 0
    }
    when timer >= 20.0 {
        reserve 0
        bonus 0
    }

    // --- 2. Авиация: не распыляемся, бьём кулаком! ---
    when timer < 14.5 or soldiers < 9 or enemies > 0 {
        air mining
    }
    when cycle >= 3 and timer >= 14.5 and soldiers >= 11 and enemies == 0 and not win_mode {
        air assault
    }

    // --- 3. Мирная эпоха после победы ---
    when win_mode {
        air mining
        build house
        build worker
        build plane
        stop
    }

    // --- 4. Аварийная оборона СТРОГО выше восстановления рабочих! ---
    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }
    when cycle >= 2 and enemies > defenders and timer > 3.5 and res >= soldier_cost {
        build soldier
        stop
    }
    when workers == 0 and res >= worker_cost {
        build worker
        stop
    }

    // --- 5. Здания (двери В САМОМ НИЗУ, чтобы не блокировать стройку!) ---
    // Стартовый зонтик: 1 реактор + 2 турели
    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }
    // Первый жилой квартал: 8 домов = +12/s (+420/цикл)
    when cycle >= 2 and houses < 8 and spendable >= house_cost {
        build house
    }
    // Полная батарея: 2 реактора + 4 турели (режем CmbtE!)
    when cycle >= 2 and turrets < 4 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 4 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }
    // Второй жилой квартал: 18 домов = +27/s (+945/цикл!)
    when cycle >= 2 and houses < 18 and spendable >= house_cost {
        build house
    }
    // Кольцо стен (уже без блокировки домов и турелей)
    when cycle >= 2 and walls < 10 and spendable >= wall_cost {
        build wall
    }
    // Третий жилой квартал: налоговое бессмертие (32 дома = +48/s!)
    when cycle >= 3 and houses < 32 and spendable >= house_cost + 20 {
        build house
    }
    // Доп. укрепления в поздней игре
    when cycle >= 3 and walls < 16 and spendable >= wall_cost {
        build wall
    }
    // Двери — в самом низу, чтобы при неудачном слоте НЕ тормозили ничего выше!
    when cycle >= 2 and walls >= 6 and doors < 2 and spendable >= door_cost {
        build door
    }
    when cycle >= 3 and walls >= 12 and doors < 4 and spendable >= door_cost {
        build door
    }

    // --- 6. Юниты ---
    when cycle >= 2 and soldiers < 4 and spendable >= soldier_cost {
        build soldier
    }
    when workers < 7 and spendable >= worker_cost {
        build worker
    }
    when (cycle == 1 or quiet or house_income >= 12.0) and workers < 9 and spendable >= worker_cost {
        build worker
    }
    when cycle >= 4 and house_income >= 24.0 and workers < 11 and spendable >= worker_cost {
        build worker
    }
    when cycle >= 2 and planes < 2 and workers >= 6 and soldiers >= 4 and spendable >= plane_cost {
        build plane
    }
    when cycle >= 3 and planes < 3 and workers >= 9 and house_income >= 18.0 and spendable >= plane_cost {
        build plane
    }
    when cycle >= 2 and soldiers < 18 and spendable >= soldier_cost {
        build soldier
    }
    when cycle >= 4 and house_income >= 24.0 and soldiers < 26 and spendable >= soldier_cost {
        build soldier
    }
}