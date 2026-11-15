-- Последний выбор в мастере начала «Обороны работы»: работа, режим, условие,
-- размер отряда и карты. Пишется при старте партии вошедшего игрока; страница
-- читает его вместе с `home` и подставляет в мастер («Как в прошлый раз»).
CREATE TABLE IF NOT EXISTS defence_last_choice (
    user_id     UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    figurine_id UUID,
    hard        BOOLEAN NOT NULL DEFAULT FALSE,
    endless     BOOLEAN NOT NULL DEFAULT FALSE,
    condition   TEXT,
    squad_size  SMALLINT NOT NULL DEFAULT 2 CHECK (squad_size BETWEEN 1 AND 3),
    card_ids    UUID[] NOT NULL DEFAULT '{}',
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
