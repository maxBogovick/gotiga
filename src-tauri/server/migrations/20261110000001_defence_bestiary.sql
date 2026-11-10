-- Побитые вредители по человеку: сколько каждого вида побито в законченных
-- партиях «Обороны работы» и когда побит впервые. Пишется в конце партии из
-- итога движка (`stats.killed`); гость не пишется.
CREATE TABLE IF NOT EXISTS defence_bestiary (
    user_id    UUID        NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    pest       TEXT        NOT NULL CHECK (char_length(pest) BETWEEN 1 AND 24),
    killed     INTEGER     NOT NULL DEFAULT 0 CHECK (killed >= 0),
    first_at   TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (user_id, pest)
);
