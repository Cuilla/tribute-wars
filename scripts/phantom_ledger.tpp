// ================================================================
//  PHANTOM LEDGER —  T++ 经济引擎型 AI
//  核心创新：
//   1) 三段式动态储备（危险/过渡/安全）+ 对应空中模式切换
//   2) quiet 和平窗口触发经济冲刺（工人/房屋/士兵）
//   3) 基地血量 < 40% 时清空储备紧急造兵
//   4) win_mode 胜利后立即止战（Peace Era 不浪费资源）
//   5) alive_factions <= 2 决赛圈强化兵力
//   6) house_income / total_mined 驱动后期经济深化
// ================================================================
ai "Phantom Ledger" {
    color = #1ABC9C
    archetype = "Economy Engine"

    // ----- 已获胜：Peace Era 停止一切建造 -----
    when win_mode {
        stop
    }

    // ----- 三段式动态储备 + 空中模式联动 -----
    // 危险期：死守配额，绝不发额外贡品，飞机全力采矿
    when timer < 12.5 {
        reserve quota * 1.08
        air mining
        bonus 999
    }
    // 过渡期：半储备，空中自动调度
    when timer >= 12.5 and timer < 20.0 {
        reserve quota * 0.50
        air auto
        bonus 25
    }
    // 安全期：低储备，激进进攻，主动发额外贡品拿奖励
    when timer >= 20.0 {
        reserve quota * 0.18
        air assault
        bonus 12
    }

    // ----- 紧急救援：基地血量危急，清空储备造兵 -----
    when cycle >= 2 and base_under_attack and base_hp < base_max_hp * 0.4 and res >= soldier_cost {
        reserve 0
        build soldier
        stop
    }

    // ----- 紧急救援：基地被攻击，造兵但不碰储备 -----
    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }

    // ----- 工人底线：绝不停产 -----
    when workers < 3 and spendable >= worker_cost {
        build worker
        stop
    }

    // ----- 和平窗口：quiet 触发经济冲刺 -----
    when cycle >= 2 and quiet and workers < 8 and spendable >= worker_cost {
        build worker
    }
    when cycle >= 2 and quiet and houses < 10 and spendable >= house_cost {
        build house
    }
    when cycle >= 2 and quiet and soldiers < 5 and spendable >= soldier_cost {
        build soldier
    }

    // ----- 被动收入引擎：房屋优先 -----
    when cycle >= 2 and workers >= 4 and houses < 8 and spendable >= house_cost {
        build house
    }

    // ----- 工人扩张 -----
    when workers < 7 and spendable >= worker_cost {
        build worker
    }

    // ----- 电力与炮塔 -----
    when cycle >= 2 and turrets < 3 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 3 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    // ----- 城墙与门 -----
    when cycle >= 2 and walls < 10 and enemies > 0 and spendable >= wall_cost {
        build wall
    }
    when cycle >= 2 and walls < 6 and spendable >= wall_cost {
        build wall
    }
    when cycle >= 2 and walls >= 6 and doors < 2 and spendable >= door_cost {
        build door
    }

    // ----- 空中力量 -----
    when cycle >= 2 and planes < 2 and soldiers >= 3 and spendable >= plane_cost {
        build plane
    }

    // ----- 动态兵力补充 -----
    when cycle >= 2 and enemies > defenders and spendable >= soldier_cost {
        build soldier
    }
    when cycle >= 2 and soldiers < 8 and spendable >= soldier_cost {
        build soldier
    }

    // ----- 后期经济深化 -----
    when cycle >= 3 and workers < 9 and spendable >= worker_cost * 2 {
        build worker
    }
    when cycle >= 3 and houses < 12 and house_income < 6 and spendable >= house_cost {
        build house
    }
    when cycle >= 4 and total_mined > 1500 and workers < 10 and spendable >= worker_cost {
        build worker
    }
    when cycle >= 3 and soldiers < 12 and spendable >= soldier_cost {
        build soldier
    }

    // ----- 决赛圈：alive_factions <= 2 时强化兵力 -----
    when cycle >= 3 and alive_factions <= 2 and soldiers < 15 and spendable >= soldier_cost {
        build soldier
    }
}