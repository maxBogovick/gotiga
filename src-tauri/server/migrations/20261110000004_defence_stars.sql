-- Звёзды «Обороны работы»: лучшее число звёзд за одну партию на обычных волнах
-- на этой работе (до трёх за волну). Пишется в конце партии; бесконечные
-- волны считаются отдельно (`endless_waves`).
ALTER TABLE defence_bests
    ADD COLUMN IF NOT EXISTS stars SMALLINT NOT NULL DEFAULT 0 CHECK (stars BETWEEN 0 AND 255);
