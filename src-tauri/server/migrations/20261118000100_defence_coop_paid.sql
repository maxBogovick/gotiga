-- Итог совместной партии оплачивается каждому человеку один раз: опыт и победа не имели ключа повтора, как пыль.
CREATE TABLE IF NOT EXISTS defence_coop_paid (
    room_id    UUID NOT NULL,
    user_id    UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (room_id, user_id)
);
