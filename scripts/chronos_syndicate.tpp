ai "Chronos Syndicate" {
    // Визуальный стиль и геометрические настройки базы
    color = #00E5FF
    archetype = "Tempo-Eco"

    // Декларативные параметры (влияют на геометрию укреплений и логику десанта)
    workers = 8
    planes = 4
    turrets = 5
    walls = 18
    doors_ratio = 4
    bonus_extra = 45
    fort_soldiers = 2
    assault_soldiers = 5
    wall_bias = 1.8
    turret_dist = 3.2
    wave = 3.5

    // =========================================================================
    // 0. ЭРА МИРА (после победы отключаем лишнюю боевую логику)
    // =========================================================================
    when win_mode {
        air auto
        stop
    }

    // =========================================================================
    // 1. ПРЕДИКТИВНЫЙ РЕЗЕРВ КВОТЫ (учитываем будущий доход от Houses)
    // =========================================================================
    // Ранняя фаза цикла: держим минимальный буфер, разгоняем экономику
    when timer >= 18 {
        reserve max(0, quota * 0.25 - house_income * 8)
    }

    // Средняя фаза цикла: вычитаем 65% гарантированного пассивного дохода за оставшееся время
    when timer < 18 and timer >= 6 {
        reserve max(0, quota * 1.04 - house_income * max(0, timer - 2) * 0.65)
    }

    // Финишная прямая перед проверкой: жёсткая страховка от QuotaE (учитываем лишь 35% дохода)
    when timer < 6 {
        reserve max(0, quota * 1.06 - house_income * timer * 0.35)
    }

    // =========================================================================
    // 2. ДИНАМИЧЕСКАЯ ОХОТА ЗА БОНУСАМИ
    // =========================================================================
    // В ранней игре или под угрозой экономим ресурсы на сноубол и оборону
    when cycle <= 3 or base_under_attack or enemies > 0 or base_hp < base_max_hp * 0.75 {
        bonus 95
    }

    // Когда пассивный доход разогнан и база в безопасности — активно забираем награды
    when cycle >= 4 and not base_under_attack and enemies == 0 and house_income >= 12 {
        bonus 15
    }

    // В глубоком лейте с сильной экономикой забираем бонусы почти без запаса
    when cycle >= 7 and not base_under_attack and enemies == 0 and house_income >= 20 {
        bonus 5
    }

    // =========================================================================
    // 3. ТАКТИЧЕСКОЕ УПРАВЛЕНИЕ АВИАЦИЕЙ (4 режима)
    // =========================================================================
    // Приоритет 1: не хватает ресурсов на квоту — срочно переводим самолёты на добычу
    when timer < 14 and (res + house_income * timer * 0.6) < quota * 1.05 {
        air mining
    }

    // Приоритет 2: база под атакой или враг рядом — не увозим защитников в десант
    when (base_under_attack or enemy_near) and (timer >= 14 or (res + house_income * timer * 0.6) >= quota * 1.05) {
        air auto
    }

    // Приоритет 3: квота обеспечена, дома спокойно и есть ударный кулак — воздушный штурм!
    when cycle >= 3 and not base_under_attack and not enemy_near and planes >= 2 and soldiers >= 6 and (timer >= 14 or (res + house_income * timer * 0.7) >= quota * 1.08) {
        air assault
    }

    // Приоритет 4: ранняя фаза или набор массы — усиливаем добычу
    when not base_under_attack and not enemy_near and (planes < 2 or soldiers < 6) {
        air mining
    }

    // =========================================================================
    // 4. КРИЗИСНЫЙ ПРОТОКОЛ (защита от CmbtE без случайного QuotaE)
    // =========================================================================
    // Полная потеря рабочих — восстанавливаем первого, если не горит квота на последних секундах
    when workers == 0 and res >= worker_cost and (timer >= 5 or res - worker_cost >= quota) {
        build worker
        stop
    }

    // База под прямой атакой: тратим даже резерв, если HP критическое или квота не пострадает
    when cycle >= 2 and base_under_attack and defenders < enemies + 3 and res >= soldier_cost and (base_hp < base_max_hp * 0.65 or timer >= 6 or res - soldier_cost >= quota) {
        build soldier
        stop
    }

    // Враги в радиусе 10 клеток превосходят защитников — экстренный добор солдат
    when cycle >= 2 and enemies > defenders and res >= soldier_cost and (base_hp < base_max_hp * 0.75 or timer >= 7 or res - soldier_cost >= quota) {
        build soldier
        stop
    }

    // Если враг близко, а турелей ещё мало — срочно ставим реактор/турель даже во время обороны
    when cycle >= 2 and (enemy_near or base_under_attack) and turrets < 3 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and (enemy_near or base_under_attack) and turrets < 3 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    // =========================================================================
    // 5. ЭКОНОМИЧЕСКИЙ ЯДЕРНЫЙ РАЗГОН (Цикл 1 и ранний Цикл 2)
    // =========================================================================
    // В 1-м цикле можно строить только рабочих — выжимаем максимум под страховкой резерва
    when cycle == 1 and workers < 7 and spendable >= worker_cost {
        build worker
    }

    // Во 2+ циклах поддерживаем базовый костяк рабочих
    when cycle >= 2 and workers < 6 and spendable >= worker_cost {
        build worker
    }

    // Первые 2 солдата в C2 для отпугивания ранних рашеров
    when cycle >= 2 and soldiers < 2 and spendable >= soldier_cost {
        build soldier
    }

    // Дома окупаются за ~13.3 сек (+1.5/с) — быстро строим базовый жилой квартал (6 домов = +9/с)
    when cycle >= 2 and workers >= 5 and houses < 6 and spendable >= house_cost {
        build house
    }

    // =========================================================================
    // 6. ОБОРОНИТЕЛЬНЫЙ КАРКАС (Реакторы, Турели, Стены и Проходные Двери)
    // =========================================================================
    // Базовая ПВО/ПТО защита: 1 реактор + 2 турели
    when cycle >= 2 and houses >= 3 and turrets < 2 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and houses >= 3 and turrets < 2 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    // Периметр стен с обязательными проходными дверями (1 дверь на каждые 4 стены)
    when cycle >= 2 and turrets >= 1 and walls >= 4 and doors < 4 and walls >= (doors + 1) * 4 and spendable >= door_cost {
        build door
    }
    when cycle >= 2 and turrets >= 1 and walls < 10 and spendable >= wall_cost {
        build wall
    }

    // =========================================================================
    // 7. МАСШТАБИРОВАНИЕ ЭКОНОМИКИ И ФЛОТА (Мидгейм)
    // =========================================================================
    // В спокойной обстановке добираем рабочих до 8 и расширяем жилую застройку до 12 домов (+18/с)
    when cycle >= 2 and quiet and workers < 8 and spendable >= worker_cost {
        build worker
    }
    when cycle >= 2 and turrets >= 2 and houses < 12 and spendable >= house_cost {
        build house
    }

    // Первый и второй самолёты (сначала для добычи, затем для десанта)
    when cycle >= 2 and turrets >= 2 and planes < 2 and soldiers >= 2 and spendable >= plane_cost {
        build plane
    }

    // Наращиваем пехоту для формирования ударного кулака
    when cycle >= 2 and soldiers < 7 and spendable >= soldier_cost {
        build soldier
    }

    // Усиление крепости в мидгейме: до 4 турелей и 16 стен
    when cycle >= 4 and turrets < 4 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 4 and turrets < 4 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }
    when cycle >= 4 and walls < 16 and spendable >= wall_cost {
        build wall
    }

    // =========================================================================
    // 8. ЭНДШПИЛЬ И ТЕМПОВЫЙ РАЗВОРОТ (финальная зачистка карты)
    // =========================================================================
    // Когда осталось мало фракций или идёт 6+ цикл — давим воздухом и армией
    when (cycle >= 6 or alive_factions <= 3) and planes < 4 and soldiers >= 5 and spendable >= plane_cost {
        build plane
    }

    // Агрессивный добор пехоты для бесперебойных десантов
    when (cycle >= 5 or alive_factions <= 3) and soldiers < 14 and spendable >= soldier_cost {
        build soldier
    }

    // 5-я турель и усиление стен в затяжном матче
    when cycle >= 6 and turrets < 5 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 6 and turrets < 5 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }
    when cycle >= 6 and walls < 20 and spendable >= wall_cost {
        build wall
    }

    // Излишки сверх лимита армии конвертируем в дополнительный пассивный доход (до 18 домов = +27/с)
    when cycle >= 5 and houses < 18 and spendable >= house_cost * 2 {
        build house
    }
}
