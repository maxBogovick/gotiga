-- Журнал правок «Обороны работы»: раздел «effects» — пресеты вида ударов
-- (снаряд, вспышка выстрела, попадание, звук) и их привязка к картам.

ALTER TABLE defence_changes DROP CONSTRAINT IF EXISTS defence_changes_section_check;
ALTER TABLE defence_changes
    ADD CONSTRAINT defence_changes_section_check
    CHECK (section IN ('settings', 'waves', 'pictures', 'work', 'tree', 'effects'));
