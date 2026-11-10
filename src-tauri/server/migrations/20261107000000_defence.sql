-- «Оборона работы» (TASKS-WORK-DEFENCE.md, очередь 2): отобранные работы и
-- их числа, деревья карт, уровень обороны, открытое печатью, партии игроков и
-- записи нажатий волн. Правила — в крейте `defence-core`; база хранит только
-- то, что переживает партию, и состояние между волнами.

-- Работа в режиме: только отобранные автором и с утверждёнными числами.
CREATE TABLE IF NOT EXISTS defence_works (
    figurine_id UUID PRIMARY KEY REFERENCES figurines(id) ON DELETE CASCADE,
    enabled     BOOLEAN NOT NULL DEFAULT FALSE,
    health      INTEGER NOT NULL CHECK (health BETWEEN 20 AND 1000),
    armor       INTEGER NOT NULL DEFAULT 0 CHECK (armor BETWEEN 0 AND 20),
    material    TEXT NOT NULL CHECK (material IN ('ceramic', 'cloth', 'metal', 'wood', 'resin')),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Дерево карты, исправленное автором. Нет строки — черновик движка.
CREATE TABLE IF NOT EXISTS defence_trees (
    card_id    UUID PRIMARY KEY REFERENCES battle_cards(id) ON DELETE CASCADE,
    tree       TEXT NOT NULL CHECK (char_length(tree) <= 4000),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Уровень обороны: опыт карты у человека, навсегда. Уровень считается из
-- опыта (`defence_core::tree::level_for`), отдельно от `level` экземпляра и
-- от боевого уровня забега.
CREATE TABLE IF NOT EXISTS defence_card_levels (
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    card_id    UUID NOT NULL REFERENCES battle_cards(id) ON DELETE CASCADE,
    xp         INTEGER NOT NULL DEFAULT 0 CHECK (xp >= 0),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, card_id)
);

-- Что открыла печать за пройденные 10 волн: земля или предмет «Магазина».
CREATE TABLE IF NOT EXISTS defence_unlocks (
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind       TEXT NOT NULL CHECK (kind IN ('land', 'item')),
    key        TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, kind, key)
);

-- Защищённые работы: первая победа на каждой ступени. Отсюда же профиль
-- в очереди 3 берёт «Работы, которые вы защитили».
CREATE TABLE IF NOT EXISTS defence_wins (
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    figurine_id UUID NOT NULL REFERENCES figurines(id) ON DELETE CASCADE,
    hard        BOOLEAN NOT NULL DEFAULT FALSE,
    run_id      UUID NOT NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, figurine_id, hard)
);

-- Партия. `state` — состояние движка между волнами (JSON `defence_core::State`):
-- его сервер переигрывает следующей волной. `squad` — карты по местам
-- (герой первым), `null` — карта выдана, а не своя.
CREATE TABLE IF NOT EXISTS defence_runs (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id      UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    figurine_id  UUID NOT NULL REFERENCES figurines(id) ON DELETE CASCADE,
    hard         BOOLEAN NOT NULL DEFAULT FALSE,
    guest        BOOLEAN NOT NULL DEFAULT FALSE,
    seed         BIGINT NOT NULL,
    status       TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'won', 'lost')),
    -- Волна, которую предстоит играть (с нуля), — как `State::wave`.
    wave_no      SMALLINT NOT NULL DEFAULT 0,
    state        TEXT NOT NULL,
    squad        TEXT NOT NULL,
    -- Пыль, ушедшая в кошелёк в конце; NULL — партия не кончилась.
    paid_dust    INTEGER,
    -- Растёт с каждой записью: два запроса разом не запишут оба.
    version      INTEGER NOT NULL DEFAULT 0,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    finished_at  TIMESTAMPTZ
);

-- Одна незаконченная партия на человека.
CREATE UNIQUE INDEX IF NOT EXISTS defence_runs_active_idx
    ON defence_runs (user_id) WHERE status = 'active';
CREATE INDEX IF NOT EXISTS defence_runs_user_idx ON defence_runs (user_id, created_at DESC);

-- Запись нажатий сыгранной волны и чем она кончилась у сервера. `mismatch` —
-- браузер прислал другой итог: верен серверный, расхождение для разбора.
CREATE TABLE IF NOT EXISTS defence_wave_logs (
    run_id     UUID NOT NULL REFERENCES defence_runs(id) ON DELETE CASCADE,
    wave_no    SMALLINT NOT NULL,
    steps      INTEGER NOT NULL,
    log        TEXT NOT NULL,
    work_hp    INTEGER NOT NULL,
    won        BOOLEAN NOT NULL,
    mismatch   BOOLEAN NOT NULL DEFAULT FALSE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (run_id, wave_no)
);
