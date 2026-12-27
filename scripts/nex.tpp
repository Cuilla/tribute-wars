ai "Nex" {
    color = #9B59FF
    archetype = "Adaptive Dominance"
    personality = aggressive

    workers = 7
    planes = 2
    turrets = 3
    walls = 18
    bonus_extra = 15
    reserve_early = 0.5
    reserve_urgent = 1.05
    fort_soldiers = 4
    assault_soldiers = 5
    early_soldiers = 3
    wall_bias = 2.5
    turret_dist = 3.5
    wave = 2.0

    // Экономика
    when timer < 12.5 {
        reserve quota * 1.05
        air mining
    }

    when timer >= 12.5 and timer < 20 {
        reserve quota * 0.5
    }

    // Экстренная защита
    when cycle >= 2 and base_under_attack and res >= 45 {
        build soldier
        stop
    }

    when workers < 5 and spendable >= 25 {
        build worker
    }

    // Пассивный доход
    when cycle >= 2 and workers >= 5 and houses < 6 and spendable >= 20 {
        build house
    }

    // Энергетическая инфраструктура
    when cycle >= 2 and turrets < 3 and power_used >= power_cap and spendable >= 65 {
        build reactor
    }

    // Оборона
    when cycle >= 2 and turrets < 3 and power_used < power_cap and spendable >= 55 {
        build turret
    }

    when cycle >= 2 and walls < 18 and spendable >= 15 {
        build wall
    }

    // Авиация
    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= 75 {
        air mining
        build plane
    }

    // Наступление
    when cycle >= 2 and enemies > defenders and spendable >= 45 {
        build soldier
        stop
    }

    when cycle >= 2 and soldiers < 10 and spendable >= 45 {
        build soldier
    }

    // Воздушный штурм
    when cycle >= 3 and soldiers >= 5 and quiet {
        air assault
    }
}