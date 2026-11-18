-- «Оборона работы» вместе: партии между волнами и рекорды совместной игры.
-- Партия живёт в памяти сервера; сюда она пишется между волнами и после команд, чтобы пережить перезапуск.
CREATE TABLE IF NOT EXISTS defence_coop_rooms (
    id         UUID PRIMARY KEY,
    data       JSONB NOT NULL,
    finished   BOOLEAN NOT NULL DEFAULT FALSE,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS defence_coop_rooms_open ON defence_coop_rooms (finished, updated_at);

-- Рекорд совместной партии на работе: отдельно от одиночного (решение владельца, 15 ноября 2026).
CREATE TABLE IF NOT EXISTS defence_coop_bests (
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    figurine_id UUID NOT NULL REFERENCES figurines(id) ON DELETE CASCADE,
    hard        BOOLEAN NOT NULL DEFAULT FALSE,
    stars       SMALLINT NOT NULL DEFAULT 0,
    waves       SMALLINT NOT NULL DEFAULT 0,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, figurine_id, hard)
);
