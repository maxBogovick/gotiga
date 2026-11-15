-- «Оборона работы»: деревья улучшений версий 1 и 2 убраны, у всех карт одни
-- улучшения (TASKS-DEFENCE-TREE-V3.md, этап A). Начатые партии со старым
-- деревом закрываются: движок больше не знает их ступеней. Карты, у которых
-- уже были улучшения новой системы (`"pool":true` в состоянии), остаются.
UPDATE defence_runs
SET status = 'lost', finished_at = NOW()
WHERE status = 'active' AND state NOT LIKE '%"pool":true%';

DROP TABLE IF EXISTS defence_trees;
