ai "VOID ARCHITECT" {
    color = #8A2BE2
    archetype = "Adaptive Predator"

    // =====================================
    // VOID ARCHITECT v1.0
    // Economy -> Defense -> Domination
    // =====================================

    // 1. RESOURCE MANAGEMENT

    when timer >= 22 {
        reserve quota * 0.25
        bonus 35
    }

    when timer < 22 and timer >= 15 {
        reserve quota * 0.65
        bonus 55
    }

    when timer < 15 {
        reserve quota * 1.10
        bonus 100
    }

    // 2. AIRCRAFT INTELLIGENCE

    when timer < 15 {
        air mining
    }

    when timer >= 15 and workers < 6 {
        air mining
    }

    when timer >= 15 and workers >= 6 and soldiers < 6 {
        air mining
    }

    when timer >= 15 and workers >= 6 and soldiers >= 6 and enemies == 0 {
        air assault
    }

    when enemy_near {
        air auto
    }

    // 3. EMERGENCY SURVIVAL

    when workers == 0 and res >= worker_cost {
        build worker
        stop
    }

    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }

    when cycle >= 2 and enemies > defenders and res >= soldier_cost {
        build soldier
        stop
    }

    // 4. EARLY ECONOMY

    when workers < 5 and spendable >= worker_cost {
        build worker
    }

    when cycle >= 2 and workers >= 5 and houses < 5 and spendable >= house_cost {
        build house
    }

    when cycle >= 2 and workers < 8 and spendable >= worker_cost {
        build worker
    }

    // 5. PASSIVE INCOME EXPANSION

    when cycle >= 3 and houses < 10 and spendable >= house_cost {
        build house
    }

    when cycle >= 5 and houses < 16 and spendable >= house_cost {
        build house
    }

    // 6. DEFENSIVE INFRASTRUCTURE

    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }

    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    when cycle >= 4 and turrets < 4 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }

    when cycle >= 4 and turrets < 4 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    // 7. WALL NETWORK

    when cycle >= 3 and walls < 8 and spendable >= wall_cost {
        build wall
    }

    when cycle >= 4 and doors < 2 and walls >= 6 and spendable >= door_cost {
        build door
    }

    when cycle >= 5 and walls < 16 and spendable >= wall_cost {
        build wall
    }

    // 8. MILITARY DEVELOPMENT

    when cycle >= 2 and soldiers < 3 and spendable >= soldier_cost {
        build soldier
    }

    when cycle >= 3 and soldiers < 6 and spendable >= soldier_cost {
        build soldier
    }

    when cycle >= 5 and soldiers < 10 and spendable >= soldier_cost {
        build soldier
    }

    when cycle >= 7 and soldiers < 16 and spendable >= soldier_cost {
        build soldier
    }

    // 9. AIR FORCE

    when cycle >= 3 and planes < 1 and workers >= 6 and spendable >= plane_cost {
        build plane
    }

    when cycle >= 5 and planes < 2 and spendable >= plane_cost {
        build plane
    }

    when cycle >= 7 and planes < 4 and soldiers >= 8 and spendable >= plane_cost {
        build plane
    }

    // 10. LATE GAME ECONOMY

    when cycle >= 6 and workers < 12 and spendable >= worker_cost {
        build worker
    }

    when cycle >= 8 and houses < 20 and spendable >= house_cost {
        build house
    }

    // 11. FINAL WAR PROTOCOL

    when cycle >= 9 and soldiers >= 10 and timer >= 18 and enemies == 0 {
        air assault
    }

    when cycle >= 9 and soldiers < 18 and spendable >= soldier_cost {
        build soldier
    }

    when cycle >= 10 and planes < 5 and spendable >= plane_cost {
        build plane
    }

    // 12. PEACE ERA

    when win_mode {
        air mining
        bonus 0
        stop
    }
}