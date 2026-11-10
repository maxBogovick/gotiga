-- Баланс «Обороны работы» (TASKS-DEFENCE-BALANCE.md): история сохранений чисел
-- и наборы, которые админ сохранил сам. Текущие числа лежат в настройке
-- `battle_defence_balance`; встроенные наборы («Лёгкий», «Обычный», «Жёсткий»)
-- в базе не хранятся, их считает сервер.

CREATE TABLE IF NOT EXISTS defence_balance_history (
    id         BIGSERIAL PRIMARY KEY,
    balance    TEXT NOT NULL CHECK (char_length(balance) <= 40000),
    note       TEXT NOT NULL DEFAULT '' CHECK (char_length(note) <= 300),
    author     TEXT NOT NULL DEFAULT 'admin' CHECK (char_length(author) <= 60),
    -- Сколько чисел отличается от значений по умолчанию.
    changed    INTEGER NOT NULL DEFAULT 0 CHECK (changed >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS defence_balance_presets (
    id         UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name       TEXT NOT NULL UNIQUE CHECK (char_length(name) BETWEEN 1 AND 60),
    balance    TEXT NOT NULL CHECK (char_length(balance) <= 40000),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
