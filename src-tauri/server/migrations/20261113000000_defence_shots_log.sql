-- Журнал правок «Обороны работы»: новый раздел `shots` (сборки выстрела карт).
ALTER TABLE defence_changes DROP CONSTRAINT IF EXISTS defence_changes_section_check;
ALTER TABLE defence_changes
    ADD CONSTRAINT defence_changes_section_check
    CHECK (section IN ('settings', 'waves', 'pictures', 'work', 'tree', 'effects', 'shots'));
