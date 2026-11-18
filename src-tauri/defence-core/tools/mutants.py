#!/usr/bin/env python3
"""Порча правил «Обороны работы» по одной: проверка протокола и проверка по одному обязаны её найти.

Запуск из каталога `src-tauri/defence-core`:  python3 tools/mutants.py [часть названия порчи ...]

Для каждой порчи файл `src/lib.rs` подменяется на испорченный, запускаются тесты
`protocol` и `one_by_one`, затем файл возвращается. Порча считается пойманной, если хотя бы
один из тестов упал. Непойманная порча — дыра в проверке: код выходит с ошибкой.
Исходный файл копируется рядом (`lib.rs.mutants-orig`) и возвращается в конце, даже
если скрипт прервали (`finally`).
"""
import os
import shutil
import subprocess
import sys

SRC = "src/lib.rs"
TIMEOUT = 600

# (что испорчено, что искать, на что заменить)
MUTANTS = [
    ("прибавка против вида вдвое слабее", "let amount = amount * (100 + vs) / 100;", "let amount = amount * (100 + vs / 2) / 100;"),
    ("броня вредителя в расчёте больше на 1", "let (base, vs, armor) = (amount, versus(m, p.kind), b.pest(p.kind).armor);", "let (base, vs, armor) = (amount, versus(m, p.kind), b.pest(p.kind).armor + 1);"),
    ("«Урон» даёт на 1 меньше", "upgrades::Up::Hit => hit += g.gen_hit,", "upgrades::Up::Hit => hit += g.gen_hit - 1,"),
    ("усиление «Броня» не меняет броню", "Boost::Armor => s.mods.all_armor += sign * r.armor,", "Boost::Armor => s.mods.all_armor += 0 * sign * r.armor,"),
    ("броня работы вдвое слабее", "let amount = (amount - armor).max(1);\n    let hp_before = s.work.hp;", "let amount = (amount - armor / 2).max(1);\n    let hp_before = s.work.hp;"),
    ("«Лечить работу» чинит на 1 больше, чем пишет", "s.work.hp += gain;\n", "s.work.hp += gain + 1;\n"),
    ("«Отбрасывание» не отбрасывает", "knock_back(s, cx, cy, r, g.area_knock * rk(Up::AreaKnock));", "knock_back(s, cx, cy, r, g.area_knock * 0);"),
    ("«Щит отражает» не отражает", "let reflect = i32::from(upgrades::rank_of(&f.ups, upgrades::Up::ShieldReflect)) * bal.upgrades.shield_reflect_percent;", "let reflect = 0 * i32::from(upgrades::rank_of(&f.ups, upgrades::Up::ShieldReflect)) * bal.upgrades.shield_reflect_percent;"),
    ("«Глубокое замедление» не замедляет глубже", "p.deep = deep;", "p.deep = 0;"),
    ("«Рывок бьёт по пути» в 10 раз слабее", "rk(Up::DashSweep) * g.dash_sweep_percent / 100;", "rk(Up::DashSweep) * g.dash_sweep_percent / 1000;"),
    ("«Залп» не добавляет выстрел", "for n in 1..=(rk(Up::ShotVolley) + ab.shot_volley) {", "for n in 1..(rk(Up::ShotVolley) + ab.shot_volley) {"),
    ("«Стойка» ничего не прибавляет", "upgrades::Up::Stand => guard += g.gen_stand,", "upgrades::Up::Stand => guard += 0,"),
    ("усиление на волну не снимается в конце волны", "        change_boost(s, b, -1, &mut Vec::new());", "        let _ = b;"),
    ("«Бросок дальше» снова не ограничивает дальность", "            let d = d.min(far * ab.throw_step.max(1));\n", ""),
    # Совместная партия (`coop.rs`, тесты `tests/coop.rs`).
    ("совместная: передача пыли не списывает у отдавшего", "    from.dust -= amount;", "    from.dust -= 0;", "src/coop.rs"),
    ("совместная: возрождённая карта встаёт с полным здоровьем", "f.hp = (f.max_hp * c.revive_percent / 100).max(1);", "f.hp = f.max_hp;", "src/coop.rs"),
    ("совместная: ход возрождения не убывает", "None => f.revive = f.revive.saturating_sub(c.revive_decay.max(0) as u16),", "None => {}", "src/coop.rs"),
    ("совместная: волновая пыль только первому месту", "    for k in 0..s.players.len() {\n        credit(s, k, amount);", "    for k in 0..1 {\n        credit(s, k, amount);", "src/coop.rs"),
    ("совместная: чужую карту можно трогать", "if slot.is_some_and(|k| usize::from(k) != seat) {", "if false && slot.is_some_and(|k| usize::from(k) != seat) {", "src/coop.rs"),
    ("совместная: подобранная пыль идёт первому месту", "        coop::credit(s, usize::from(slot), d.amount);\n        ev.push", "        coop::credit(s, 0, d.amount);\n        ev.push"),
    ("совместная: здоровье вредителей не растёт с числом мест", "        more => hp * more / 100,", "        _ => hp,"),
    ("совместная: числа предметов общие, а не владельца", "        let m = coop::owner_mods(&s.mods, &s.players, s.seat, i).clone();\n        let q", "        let m = s.mods.clone();\n        let q"),
    ("совместная: место без связи слушается", "if s.players.get(k).is_some_and(|e| !e.connected) {", "if false && s.players.get(k).is_some_and(|e| !e.connected) {"),
    # Вторая очередь: необычные команды, свойства выстрела, босс.
    ("продажа возвращает на 1 больше", "let refund = s.balance.price(item) * s.balance.effects.sell_percent.clamp(0, 100) / 100;", "let refund = s.balance.price(item) * s.balance.effects.sell_percent.clamp(0, 100) / 100 + 1;"),
    ("«Вернуть очко» не дорожает", "let price = bal.effects.retake_price + bal.effects.retake_step * i32::from(s.retakes);", "let price = bal.effects.retake_price;"),
    ("«Другие варианты» не дорожают", "let price = ef.more_price + ef.more_step * i32::from(s.more_used);\n            match of {", "let price = ef.more_price;\n            match of {"),
    ("замена помощника снова обнуляет убранные улучшения", "            f.banned = s.squad[*slot as usize].banned.clone();\n", ""),
    ("«Убрать улучшение» без предела", "            if banned_total(&s) as i32 >= s.balance.effects.remove_max {\n                return Err(\"removeMax\");\n            }\n            let Some(f) = s.squad.get(*slot as usize) else { return Err(\"noSuchCard\") };\n            let Some(&gone)", "            let Some(f) = s.squad.get(*slot as usize) else { return Err(\"noSuchCard\") };\n            let Some(&gone)"),
    ("цепь слабеет не на тот процент", "dmg = dmg * ab.shot_chain_percent / 100;", "dmg = dmg * ab.shot_chain_percent / 100 + 1;"),
    ("взрыв бьёт вдвое сильнее", "let dmg = (sh.damage * ab.shot_blast_percent / 100).max(1);", "let dmg = (sh.damage * ab.shot_blast_percent / 50).max(1);"),
    ("осколок сильнее выстрела", "damage: (sh.damage * ab.shot_split_percent / 100).max(1),", "damage: (sh.damage * ab.shot_split_percent / 100).max(1) + 5,"),
    ("огонь поджигает без события загорания", "            if before == 0 {\n                ev.push(Event::WorkBurning);\n            }\n", "", "src/boss.rs"),
    ("босс не входит в последнюю фазу", "    } else {\n        2\n    };\n    if phase != b.phase {", "    } else {\n        1\n    };\n    if phase != b.phase {", "src/boss.rs"),
]


def run(args):
    r = subprocess.run(["cargo", "test", "--release"] + args, capture_output=True, text=True, timeout=TIMEOUT)
    return r.returncode != 0 and "error[" not in (r.stdout + r.stderr), r.returncode


def main():
    only = sys.argv[1:]
    muts = [m for m in MUTANTS if not only or any(o in m[0] for o in only)]
    files = sorted({m[3] if len(m) > 3 else SRC for m in muts})
    origs = {f: open(f).read() for f in files}
    for f in files:
        shutil.copy(f, f + ".mutants-orig")
    missed = []
    try:
        for m in muts:
            name, find, repl = m[:3]
            f = m[3] if len(m) > 3 else SRC
            orig = origs[f]
            if orig.count(find) != 1:
                print(f"? {name}: шаблон найден {orig.count(find)} раз — обновите таблицу")
                missed.append(name)
                continue
            open(f, "w").write(orig.replace(find, repl))
            caught = []
            for label, args in (("one_by_one", ["--test", "one_by_one"]), ("protocol", ["--test", "protocol"]), ("coop", ["--test", "coop"])):
                found, _ = run(args)
                if found:
                    caught.append(label)
            print(("поймана " + "+".join(caught)) if caught else "НЕ ПОЙМАНА", "—", name, flush=True)
            if not caught:
                missed.append(name)
            open(f, "w").write(orig)
    finally:
        for f in files:
            shutil.move(f + ".mutants-orig", f)
            # Без этого cargo считает вернувшийся файл старым и не пересобирает испорченную сборку.
            os.utime(f)
    print(f"\nпорч {len(muts)}, не поймано {len(missed)}")
    return 1 if missed else 0


if __name__ == "__main__":
    sys.exit(main())
