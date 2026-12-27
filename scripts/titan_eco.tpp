ai "Titan Eco" {
    color = #2ECC71
    archetype = "T++ Eco"

    workers = 7
    planes = 2
    turrets = 2
    walls = 12
    bonus_extra = 10

    // Reserve tribute safely before spending on growth
    when timer < 12.5 {
        reserve quota * 1.05
    }
    when timer >= 12.5 and timer < 20 {
        reserve quota * 0.45
    }

    when cycle >= 2 and base_under_attack and res >= 45 {
        build soldier
        stop
    }

    when workers == 0 and res >= 25 {
        build worker
        stop
    }

    when workers < 7 and spendable >= 25 {
        build worker
    }

    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= 65 {
        build reactor
    }

    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= 55 {
        build turret
    }

    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= 75 {
        air mining
        build plane
    }

    when cycle >= 2 and walls < 12 and soldiers >= 2 and spendable >= 15 {
        build wall
    }

    when cycle >= 2 and soldiers < 7 and spendable >= 45 {
        build soldier
    }
}
