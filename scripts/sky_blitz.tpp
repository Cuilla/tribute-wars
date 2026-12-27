ai "Sky Blitz" {
    color = #A569BD
    archetype = "T++ Air"

    workers = 6
    planes = 3
    turrets = 2
    walls = 10
    assault_soldiers = 3
    bonus_extra = 20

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

    when workers < 6 and spendable >= 25 {
        build worker
    }

    when cycle >= 2 and soldiers >= 3 {
        air assault
    }
    when soldiers < 3 or timer < 14 {
        air mining
    }

    when cycle >= 2 and planes < 3 and soldiers >= 2 and spendable >= 75 {
        build plane
    }

    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= 65 {
        build reactor
    }

    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= 55 {
        build turret
    }

    when cycle >= 2 and walls < 10 and spendable >= 15 {
        build wall
    }

    when cycle >= 2 and soldiers < 9 and spendable >= 45 {
        build soldier
    }
}
