-- Канал объявляет и работу, которую можно защищать в «Обороне работы».
--
-- Работы, уже включённые в режим к первому проходу, сервер отметит
-- пропущенными сам (ключ `telegram_channel_since_defence`): иначе канал начал
-- бы с объявления всех отобранных работ разом.
ALTER TABLE telegram_channel_posts DROP CONSTRAINT IF EXISTS telegram_channel_posts_kind_check;
ALTER TABLE telegram_channel_posts
    ADD CONSTRAINT telegram_channel_posts_kind_check
    CHECK (kind IN ('work', 'leaf', 'card', 'etude', 'defence'));
