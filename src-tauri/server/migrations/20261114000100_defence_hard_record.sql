-- Рекорд харда в «Обороне работы» отдельно от спокойного: лучшее число звёзд за
-- партию и сколько волн пройдено дальше всего. Пишется в конце партии на харде.
ALTER TABLE defence_bests
    ADD COLUMN IF NOT EXISTS hard_stars SMALLINT NOT NULL DEFAULT 0 CHECK (hard_stars BETWEEN 0 AND 255),
    ADD COLUMN IF NOT EXISTS hard_waves SMALLINT NOT NULL DEFAULT 0 CHECK (hard_waves BETWEEN 0 AND 255);
