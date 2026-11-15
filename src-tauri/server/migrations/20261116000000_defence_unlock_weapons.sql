-- Печать за пройденные волны открывает и оружие «Обороны работы»: лазер и мины.
ALTER TABLE defence_unlocks DROP CONSTRAINT IF EXISTS defence_unlocks_kind_check;
ALTER TABLE defence_unlocks ADD CONSTRAINT defence_unlocks_kind_check CHECK (kind IN ('land', 'item', 'weapon'));
