-- Протокол боя «Обороны работы» (TASKS-DEFENCE-PROTOCOL.md): записи расчётов партии,
-- по которым проверка находит ошибки. Пишется только у партий с включённым протоколом
-- (настройка режима `protocol`). Хранится 14 дней.
CREATE TABLE IF NOT EXISTS defence_protocol (
    id         BIGSERIAL PRIMARY KEY,
    run_id     UUID NOT NULL REFERENCES defence_runs(id) ON DELETE CASCADE,
    wave       SMALLINT NOT NULL,
    tick       INTEGER NOT NULL,
    -- Вид записи: start, waveBegin, input, ev, calc, snap, shotMade, shotGone, cmd, waveEnd, page.
    kind       TEXT NOT NULL,
    -- Запись целиком (`defence_core::protocol::Rec`): удобно для запросов по полям.
    body       JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX IF NOT EXISTS defence_protocol_run_idx ON defence_protocol (run_id, id);
CREATE INDEX IF NOT EXISTS defence_protocol_kind_idx ON defence_protocol (kind);
CREATE INDEX IF NOT EXISTS defence_protocol_created_idx ON defence_protocol (created_at);

-- Итог проверки партии: считается, когда её просят или когда она кончилась.
CREATE TABLE IF NOT EXISTS defence_protocol_runs (
    run_id     UUID PRIMARY KEY REFERENCES defence_runs(id) ON DELETE CASCADE,
    records    INTEGER NOT NULL,
    errors     INTEGER NOT NULL,
    warns      INTEGER NOT NULL,
    report     JSONB NOT NULL,
    audited_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
