-- Похожие работы для работ, добавленных после первого выбора
-- (`20261018000001_figurine_similar_fill.sql`). Подобраны по фото: тип героя,
-- поза и снимок, затем название и состав. Первыми идут самые близкие.
--
-- Работы названы адресами (`slug`): номера в каждой базе свои. Незнакомый адрес
-- пропускается, `ON CONFLICT DO NOTHING` не затирает выбор, уже сделанный
-- автором в админке.
WITH picks (slug, p0, p1, p2) AS (
  VALUES
    ('mother-winter-art-doll', 'st-nicolas', 'small-art-doll-wizard', 'art-doll-wood-goblin')
)
INSERT INTO figurine_similar (figurine_id, similar_id, position)
SELECT f.id, t.id, k.pos
  FROM picks p
 CROSS JOIN LATERAL (VALUES (0, p.p0), (1, p.p1), (2, p.p2)) AS k (pos, target)
  JOIN figurines f ON f.slug = p.slug
  JOIN figurines t ON t.slug = k.target AND t.id <> f.id
ON CONFLICT DO NOTHING;
