ai "Neon Swarm" {
    // 🎨 Визуал и стиль
    color = #00FF99
    archetype = "Swarm Guerrilla"
    personality = aggressive

    // 🏗️ Базовые параметры (страховка на случай, если правила не сработают)
    workers = 8
    planes = 3
    turrets = 2
    walls = 12
    bonus_extra = 10

    // 💰 Умное управление данью (Quota)
    when timer < 12.5 {
        reserve quota * 1.1
        air mining // ✈️ Самолеты активно собирают ресурсы перед проверкой дани
    }
    
    when timer >= 12.5 {
        reserve quota * 0.4
        air assault // ⚔️ Переключаем авиацию на атаку, когда дань в безопасности
    }

    // 🚨 Экстренная защита базы (абсолютный приоритет)
    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }

    // 👷 Ранняя экономика: быстро наращиваем рабочих до 7
    when workers < 7 and spendable >= worker_cost {
        build worker
    }

    // 🐜 Фаза "Рой": массовое производство солдат после 2-го цикла
    when cycle >= 2 and soldiers < 18 and spendable >= soldier_cost {
        build soldier
    }

    // ✈️ Авиация для мобильности и контроля карты
    when cycle >= 2 and planes < 3 and spendable >= plane_cost {
        build plane
    }

    // 🔋 Энергетика: строим реактор, если не хватает энергии для турелей
    when cycle >= 2 and turrets < 3 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    
    // 🔫 Точечная защита: турели, только если энергия позволяет
    when cycle >= 2 and turrets < 3 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    // 🧱 Стены строим только тогда, когда армия уже набрана (чтобы не тормозить экономику)
    when cycle >= 2 and walls < 15 and spendable >= wall_cost and soldiers >= 10 {
        build wall
    }
}