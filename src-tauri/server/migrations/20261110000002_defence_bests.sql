-- Лучший результат в бесконечных волнах «Обороны работы»: сколько волн пройдено
-- на этой работе. Пишется в конце партии с бесконечными волнами; победы,
-- печати и открытое на этих партиях не записываются.
CREATE TABLE IF NOT EXISTS defence_bests (
    user_id        UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    figurine_id    UUID        NOT NULL,
    endless_waves  SMALLINT    NOT NULL DEFAULT 0 CHECK (endless_waves BETWEEN 0 AND 255),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, figurine_id)
);
