# Руководство по языку T++ (Tribute++)

**T++ (Tribute++)** — встроенный скриптовый язык для написания собственных ИИ в режиме **Benchmark Mode (`BENCHMARK (T++)`)** игры *Tribute Wars: AI Spectator Arena*.

---

## 1. Быстрый старт

1. Запустите игру и в главном меню нажмите **`BENCHMARK (T++)`**.
2. В левой панели уже загружены примеры скриптов из папки `scripts/` (`titan_eco.tpp`, `sky_blitz.tpp`).
3. Чтобы добавить свой скрипт:
   - нажмите **`+ New`** (или **`Paste`** из буфера обмена), отредактируйте код во встроенном редакторе и нажмите **`Save & Add`**;
   - либо сохраните файл с расширением **`.tpp`** в папку `scripts/` и нажмите **`Scan`**.
4. При желании включите встроенных соперников (`Cri`, `Cob`, `Eme`, `Sol`, `Ame`, `Emb`, `Tea`, `Nov`).
5. Выберите размер карты (`28`, `38`, `48`, `60`), число матчей (`10`, `25`, `50`, `100`) и нажмите **`RUN BENCHMARK`**.
6. По мере выполнения матчей справа обновляется таблица результатов (можно нажать **`Copy Table`**, чтобы скопировать таблицу в Markdown).

> Минимум нужно **2 участника** (например, 2 своих T++-скрипта или 1 скрипт + 1 встроенный ИИ). Если участников больше `8`, на каждый матч случайным образом выбирается сбалансированная восьмёрка.

---

## 2. Структура скрипта

Каждый T++-файл содержит один блок `ai "Имя" { ... }`:

```tpp
ai "Iron Bastion" {
    // Комментарии: // до конца строки (или #, если это не цвет #RRGGBB)
    color = #E74C3C
    archetype = "Fortress"

    // Декларативные параметры (необязательные)
    workers = 6
    planes = 2
    turrets = 3
    walls = 14
    bonus_extra = 15

    // Динамические правила (выполняются сверху вниз каждый тик ИИ)
    when timer < 12.5 {
        reserve quota * 1.05
    }

    when cycle >= 2 and base_under_attack and res >= 45 {
        build soldier
        stop
    }

    when workers < 6 and spendable >= 25 {
        build worker
    }
}
```

### Два режима работы
- **Только параметры (без правил `when`/`if`)**: используется стандартная логика Tribute Wars с вашими параметрами (`workers`, `walls`, `turrets`, `reserve_early`, `bonus_extra` и т. д.). Удобно для быстрой настройки стратегий.
- **С правилами (`when`/`if`)**: игра каждый тик исполняет ваши правила сверху вниз. Вы сами решаете, когда копить на дань, строить юниты, укрепления, менять режим самолётов и т. д.

> Правило первого цикла (`C1`): строить солдат, самолёты и укрепления можно только начиная со **2-го цикла** (`cycle >= 2`).

---

## 3. Декларативные параметры

| Параметр | Тип | Диапазон / значения | Описание |
|---|---|---|---|
| `color` | `#RRGGBB` | hex-цвет | Цвет фракции на графиках и в таблице |
| `archetype` | `"строка"` | любой текст | Короткая подпись стратегии |
| `personality` | идентификатор | `balanced`, `aggressive`, `economic`, `tribute_hunter` | Базовый характер (если нет правил `when`) |
| `workers` | число | `1..20` | Целевое число рабочих |
| `planes` | число | `0..8` | Целевое число самолётов |
| `turrets` | число | `0..8` | Целевое число турелей |
| `walls` | число | `0..40` | Лимит стен |
| `doors_ratio` | число | `1..12` | Отношение стен/домов к дверям |
| `bonus_extra` | число | `>= 0` | Запас сверх `bonus_min` для бонусной дани |
| `reserve_early` | число | `0.0..2.0` | Доля `quota`, резервируемая при `timer < 20` |
| `reserve_urgent` | число | `0.0..2.5` | Доля `quota`, резервируемая при `timer < 12.5` |
| `fort_soldiers` | число | `0..18` | Минимум солдат для начала застройки |
| `assault_soldiers` | число | `2..18` | Минимум солдат у базы для `Assault`-вылета |
| `early_soldiers` | число | `0..18` | Лимит солдат в циклах `C1–C3` |
| `wall_bias` | число | `-4.0..6.0` | Смещение стен в сторону ближайшего врага |
| `turret_dist` | число | `2.0..5.5` | Желаемая дистанция турелей от базы |
| `wave` | число | `0.0..8.0` | Частота волнистости органичных стен |

---

## 4. Правила и действия

Синтаксис правила (вместо `when` можно писать `if`):

```tpp
when <условие> {
    <действие 1>
    <действие 2>
}
```

### Доступные действия
| Действие | Описание |
|---|---|
| `build worker` | Построить рабочего (`25`) |
| `build soldier` | Построить солдата (`45`, с `C2+`) |
| `build plane` | Построить самолёт (`75`, с `C2+`) |
| `build wall` | Построить стену (`15`, с `C2+`) |
| `build door` | Построить сквозную дверь в стенах (`20`, с `C2+`) |
| `build turret` | Построить турель (`55`, с `C2+`, требует `1` энергию) |
| `build reactor` | Построить реактор (`65`, с `C2+`, даёт `+2` энергии) |
| `build house` | Построить дом (`20`, с `C2+`, приносит `+1.5/s`) |
| `reserve <выражение>` | Переопределяет резерв дани на текущий тик (пересчитывает `spendable`) |
| `bonus <выражение>` | Динамически задаёт порог бонусной дани |
| `air assault` | Самолёты предпочитают воздушный десант (`Assault`) |
| `air mining` | Самолёты возят рабочих и забирают их обратно (`Mining` / `Pickup`) |
| `air auto` | Автоматический выбор миссии по профилю |
| `stop` | Остановить проверку остальных правил на этом тике |

За один тик может построиться не больше **одного юнита** (при готовом `build_cooldown`) и **одного строения** (при готовом `fort_cooldown`).

---

## 5. Встроенные переменные

### Экономика и цикл
- `cycle` — номер текущего цикла (`1, 2, 3...`).
- `timer` — оставшиеся секунды до выплаты дани (`35.0 → 0.0`).
- `quota` — обязательная квота текущего цикла.
- `res` (или `resources`) — текущие ресурсы фракции.
- `reserve` — текущий резерв на дань.
- `spendable` — `res - reserve` (свободные ресурсы).
- `rewards` — количество уже полученных бонусных наград.
- `house_income` — текущий пассивный доход от домов в секунду.
- `total_mined` — всего добыто за матч.

### Армия, флот и строения
- `workers`, `soldiers`, `planes` — текущее число юнитов (включая пассажиров в самолётах).
- `turrets`, `reactors`, `walls`, `doors`, `houses` — количество живых построек.
- `power_used`, `power_cap` — потреблённая и доступная энергия.

### Обстановка и бой
- `enemies` — вражеских солдат в радиусе `< 10` тайлов от базы.
- `defenders` — своих солдат в радиусе `< 10` тайлов от базы.
- `enemy_near` — `true`/`1`, если враг ближе `7.5` тайлов.
- `base_hp`, `base_max_hp` — текущее и максимальное HP базы.
- `base_under_attack` — `true`/`1`, если база недавно теряла HP.
- `quiet` — `true`/`1`, если на карте `>= 15s` не было боёв.
- `alive_factions` — число живых фракций.
- `win_mode` — `true`/`1`, если фракция уже победила (мирная эра).

### Константы цен
- `worker_cost` (`25`), `soldier_cost` (`45`), `plane_cost` (`75`)
- `wall_cost` (`15`), `door_cost` (`20`), `turret_cost` (`55`), `reactor_cost` (`65`), `house_cost` (`20`)

---

## 6. Операторы и функции

- **Арифметика**: `+`, `-`, `*`, `/`, унарный `-`, скобки `(...)` (деление на `0` безопасно возвращает `0`).
- **Сравнения**: `==`, `!=`, `<`, `<=`, `>`, `>=`.
- **Логика**: `and` / `&&`, `or` / `||`, `not` / `!`.
- **Булевы литералы**: `true` (`1`), `false` (`0`).
- **Функции**:
  - `min(a, b)` — минимум из двух чисел.
  - `max(a, b)` — максимум из двух чисел.
  - `clamp(x, lo, hi)` — ограничить `x` диапазоном `[lo, hi]`.
  - `abs(x)` — модуль числа.

---

## 7. Примеры стратегий

### Пример 1: Чистая декларативная настройка (без `when`)
```tpp
ai "Steel Wall" {
    color = #5DADE2
    archetype = "Turtle"
    personality = economic
    workers = 7
    planes = 1
    turrets = 3
    walls = 20
    bonus_extra = 20
    reserve_early = 0.5
}
```

### Пример 2: Умный «Домостроитель» с пассивным доходом
```tpp
ai "Civic Empire" {
    color = #F4D03F
    archetype = "Merchant"

    when timer < 12.5 {
        reserve quota * 1.05
    }
    when timer >= 12.5 and timer < 20 {
        reserve quota * 0.45
    }

    when cycle >= 2 and base_under_attack and res >= soldier_cost {
        build soldier
        stop
    }

    when workers == 0 and res >= worker_cost {
        build worker
        stop
    }

    // В начале фокус на рабочих
    when workers < 6 and spendable >= worker_cost {
        build worker
    }

    // При перевесе врага — оборона
    when cycle >= 2 and enemies > defenders and res >= soldier_cost {
        build soldier
        stop
    }

    // Строим дома для пассивного дохода (+1.5/s)
    when cycle >= 2 and workers >= 5 and houses < 8 and spendable >= house_cost {
        build house
    }

    // 1 реактор и 2 турели для защиты квартала
    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= reactor_cost {
        build reactor
    }
    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= turret_cost {
        build turret
    }

    when cycle >= 2 and walls < 10 and spendable >= wall_cost {
        build wall
    }

    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= plane_cost {
        air mining
        build plane
    }

    when cycle >= 2 and soldiers < 7 and spendable >= soldier_cost {
        build soldier
    }
}
```

### Пример 3: Агрессор с адаптацией под квоту
```tpp
ai "Red Comet" {
    color = #FF5252
    archetype = "Rusher"

    when timer < 13 {
        reserve quota * 1.05
        air mining
        bonus 0
    }
    when timer >= 13 {
        reserve quota * 0.35
        air assault
        bonus 30
    }

    when cycle >= 2 and base_under_attack and res >= 45 {
        build soldier
        stop
    }
    when workers < 5 and spendable >= 25 {
        build worker
    }
    when cycle >= 2 and quiet and workers < 7 and spendable >= 25 {
        build worker
    }
    when cycle >= 2 and planes < 2 and soldiers >= 2 and spendable >= 75 {
        build plane
    }
    when cycle >= 2 and turrets < 2 and power_used >= power_cap and spendable >= 65 {
        build reactor
    }
    when cycle >= 2 and turrets < 2 and power_used < power_cap and spendable >= 55 {
        build turret
    }
    when cycle >= 2 and walls < 8 and spendable >= 15 {
        build wall
    }
    when cycle >= 2 and soldiers < 10 and spendable >= 45 {
        build soldier
    }
}
```

---

## 8. Как читать таблицу результатов

| Столбец | Значение |
|---|---|
| `#` | Место (сортировка по `Win%`, при равенстве — по `AvgCyc`) |
| `AI Name` | Имя скрипта из `ai "..."` или встроенного ИИ |
| `Type` | `T++` (кастомный скрипт) или `AI` (встроенный) |
| `G` / `W` | Сыгранные матчи / победы |
| `Win%` | Процент побед |
| `AvgCyc` | Среднее число прожитых циклов |
| `QuotaE` | Выбывания из-за неуплаты квоты |
| `CmbtE` | Выбывания из-за уничтожения базы в бою |
| `AvgRw` | Среднее число бонусных наград |
| `AvgMin` | Средний объём добытых ресурсов |
| `PkBld` | Среднее пиковое количество построек |

## 9. Советы по балансу и отладке
- Если ваш скрипт часто выбывает в **`QuotaE`** — увеличьте `workers`, добавьте `reserve quota * 1.05` при `timer < 12.5` и переключите самолёты на `air mining` перед квотой.
- Если часто выбывает в **`CmbtE`** — добавьте правило `when cycle >= 2 and base_under_attack and res >= 45 { build soldier; stop }`, стройте 1 реактор + 2 турели и немного стен.
- Если при нажатии **`Save & Add`** появилась красная строка внизу редактора — в ней указан точный номер строки (`Line N: ...`).
- Имена файлов в `./scripts/` создаются автоматически из имени ИИ (латиница + `_`).
