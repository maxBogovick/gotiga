-- Журнал правок «Обороны работы»: кто, когда и что
-- изменил в настройках, волнах, картинках, работах и деревьях. Числа баланса
-- пишутся в свою историю (`defence_balance_history`). Откат — в админке:
-- прежнее значение читается отсюда и кладётся в черновик.

CREATE TABLE IF NOT EXISTS defence_changes (
    id          BIGSERIAL PRIMARY KEY,
    section     TEXT NOT NULL CHECK (section IN ('settings', 'waves', 'pictures', 'work', 'tree')),
    subject     TEXT NOT NULL DEFAULT '' CHECK (char_length(subject) <= 120),
    before_json TEXT NOT NULL CHECK (char_length(before_json) <= 60000),
    after_json  TEXT NOT NULL CHECK (char_length(after_json) <= 60000),
    author      TEXT NOT NULL DEFAULT 'admin' CHECK (char_length(author) <= 60),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
