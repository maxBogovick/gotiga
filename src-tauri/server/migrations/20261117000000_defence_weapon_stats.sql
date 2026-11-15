-- Итог оружия «Обороны работы» по виду: сколько всего и лучшая партия.
-- Копится на конец партии (победа, поражение, сдача); профиль показывает любимое оружие и рекорды.
CREATE TABLE IF NOT EXISTS defence_weapon_stats (
    user_id     UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    kind        TEXT NOT NULL CHECK (char_length(kind) <= 24),
    damage      BIGINT NOT NULL DEFAULT 0,
    kills       BIGINT NOT NULL DEFAULT 0,
    fired       BIGINT NOT NULL DEFAULT 0,
    taken       BIGINT NOT NULL DEFAULT 0,
    games       INTEGER NOT NULL DEFAULT 0,
    best_damage INTEGER NOT NULL DEFAULT 0,
    best_kills  INTEGER NOT NULL DEFAULT 0,
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, kind)
);
