ai "Tax Baron v2" {
    color = #00FFAA
    archetype = "Empress"

    workers = 8
    planes = 3
    turrets = 4
    walls = 14
    doors_ratio = 4
    bonus_extra = 0

    // --- 1. Сверхнадёжный резерв (с 75% учётом пассивного дохода домов) ---
    when timer < 12.5 {
        reserve clamp(quota * 1.04 - house_income * max(0, timer - 2.5) * 0.75, 0, quota * 1.04)
        bonus 0
    }
    when timer >= 12.5 and timer < 20.0 {
        reserve clamp(quota * 0.48 - house_income * max(0, timer - 4.0) * 0.55, 0, quota * 0.50)
        bonus 0
    }
    when timer >= 20.0 {
        reserve 0
        bonus 0
    }

    // --- 2. Умный воздух: копим кулак, потом высаживаемся! ---
    when timer < 15.0 or soldiers < 8 or enemies > 0 {
        air mining
    }
    when cycle >= 3 and timer >= 15.0 and soldiers >= 10 and enemies == 0 and not win_mode {
        air assault
    }

    // --- 3. Мирная эпоха ---
    when win_mode {
        air mining
        build house
        build worker
        build plane
        stop
    }

    // --- 4. Аварийное выживание ---
    when workers == 0 and res >= worker_cost {
        build worker
        stop
    }
    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }
    when cycle >= 2 and enemies > defenders and timer > 3.5 and res >= soldier_cost {
        build soldier
        stop
    }

    // --- 5. Здания: сначала щит, потом печатный станок, потом крепость! ---
    // Быстрый зонтик: 1 реактор + 2 турели
    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }
    // Первая линия коттеджей: 6 домов = +9/s (+315/цикл!)
    when cycle >= 2 and houses < 6 and spendable >= house_cost {
        build house
    }
    // Минимальный периметр + двери
    when cycle >= 2 and doors < 2 and walls >= 3 and spendable >= door_cost {
        build door
    }
    when cycle >= 2 and walls < 8 and spendable >= wall_cost {
        build wall
    }
    // Третья и четвёртая турели (убиваем CmbtE в ноль!)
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
    // Полная крепость
    when cycle >= 3 and doors < 4 and walls >= 8 and spendable >= door_cost {
        build door
    }
    when cycle >= 3 and walls < 16 and spendable >= wall_cost {
        build wall
    }
    // Налоговое бессмертие
    when cycle >= 3 and houses < 36 and spendable >= house_cost + 20 {
        build house
    }

    // --- 6. Юниты: не кормим врага в начале C2! ---
    when cycle >= 2 and soldiers < 4 and spendable >= soldier_cost {
        build soldier
    }
    when workers < 7 and spendable >= worker_cost {
        build worker
    }
    when (cycle == 1 or quiet or house_income >= 9.0) and workers < 9 and spendable >= worker_cost {
        build worker
    }
    when cycle >= 2 and planes < 2 and workers >= 6 and soldiers >= 4 and spendable >= plane_cost {
        build plane
    }
    when cycle >= 3 and planes < 3 and workers >= 9 and house_income >= 18.0 and spendable >= plane_cost {
        build plane
    }
    when cycle >= 2 and soldiers < 16 and spendable >= soldier_cost {
        build soldier
    }
    when cycle >= 4 and soldiers < 22 and house_income >= 18.0 and spendable >= soldier_cost {
        build soldier
    }
}