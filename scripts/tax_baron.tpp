ai "Tax Baron" {
    color = #00E5FF
    archetype = "Oligarch"

    // Базовые ориентиры
    workers = 8
    planes = 3
    turrets = 4
    walls = 14
    doors_ratio = 4
    bonus_extra = 0

    // --- 1. Экономика, резерв (с учётом пассивных домов!) и бонус ---
    when timer < 12.5 {
        reserve clamp(quota * 1.03 - house_income * max(0, timer - 2.0), 0, quota * 1.03)
        bonus 0
    }
    when timer >= 12.5 and timer < 20.0 {
        reserve clamp(quota * 0.45 - house_income * max(0, timer - 4.0) * 0.6, 0, quota * 0.50)
        bonus 0
    }
    when timer >= 20.0 {
        reserve 0
        bonus 0
    }

    // --- 2. Умное управление авиацией ---
    when timer < 14.0 or soldiers < 6 or enemies > 0 {
        air mining
    }
    when cycle >= 3 and timer >= 14.0 and soldiers >= 8 and enemies == 0 and not win_mode {
        air assault
    }

    // --- 3. Мирный SimCity после победы ---
    when win_mode {
        air mining
        build house
        build worker
        build plane
        stop
    }

    // --- 4. Аварийное выживание (без суицида об налоговую!) ---
    when workers == 0 and res >= worker_cost {
        build worker
        stop
    }
    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }
    when cycle >= 2 and enemies > defenders and timer > 5.0 and res >= soldier_cost {
        build soldier
        stop
    }

    // --- 5. Здания (параллельно с юнитами!) ---
    // Стартовый разгон домов: 4 дома за 80 ресов = +6/s (+210/цикл)
    when cycle >= 2 and houses < 4 and spendable >= house_cost {
        build house
    }
    // Базовая оборона: 1 реактор + 2 турели
    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }
    // Первая линия стен + проходные двери
    when cycle >= 2 and doors < 2 and walls >= 3 and spendable >= door_cost {
        build door
    }
    when cycle >= 2 and walls < 8 and spendable >= wall_cost {
        build wall
    }
    // Главный экономический двигатель: 14 домов = +21/s (+735/цикл!)
    when cycle >= 2 and houses < 14 and spendable >= house_cost {
        build house
    }
    // Усиление крепости до 4 турелей
    when cycle >= 3 and turrets < 4 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 3 and turrets < 4 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }
    when cycle >= 3 and doors < 4 and walls >= 8 and spendable >= door_cost {
        build door
    }
    when cycle >= 3 and walls < 14 and spendable >= wall_cost {
        build wall
    }
    // Поздняя налоговая неуязвимость
    when cycle >= 3 and houses < 32 and spendable >= house_cost + 25 {
        build house
    }

    // --- 6. Юниты ---
    // Не остаёмся голыми в начале C2
    when cycle >= 2 and soldiers < 2 and spendable >= soldier_cost {
        build soldier
    }
    // Разгон экономики в C1 и восстановление рабочих
    when workers < 7 and spendable >= worker_cost {
        build worker
    }
    when (cycle == 1 or quiet or house_income >= 12.0) and workers < 9 and spendable >= worker_cost {
        build worker
    }
    // Авиация
    when cycle >= 2 and planes < 2 and workers >= 6 and soldiers >= 2 and spendable >= plane_cost {
        build plane
    }
    when cycle >= 3 and planes < 3 and workers >= 9 and house_income >= 15.0 and spendable >= plane_cost {
        build plane
    }
    // Армия
    when cycle >= 2 and soldiers < 14 and spendable >= soldier_cost {
        build soldier
    }
    when cycle >= 4 and soldiers < 20 and house_income >= 20.0 and spendable >= soldier_cost {
        build soldier
    }
}