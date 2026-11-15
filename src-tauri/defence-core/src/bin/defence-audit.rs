//! Командная утилита проверки «Обороны работы».
//!
//! ```text
//! defence-audit run [--games N] [--from I] [--out DIR]   бот играет N партий с протоколом
//! defence-audit check FILE...                            проверить записанные партии (NDJSON)
//! defence-audit one-by-one                                      улучшения, предметы, награды, усиления
//! ```
//!
//! `run` пишет в `DIR` по файлу `game-<номер>.ndjson` (одна запись на строку; читать
//! можно чем угодно: `jq`, `sqlite3`, DuckDB, Python) и сводку `summary.json`.
//! Код выхода 1, если нашлась ошибка (находка степени `error`) или проверка по одному не прошла.

use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use defence_core::audit::{self, Sev};
use defence_core::batch;
use defence_core::one_by_one;
use defence_core::protocol::Rec;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn print_findings(name: &str, findings: &[audit::Finding]) {
    for f in findings {
        println!("  [{}] {} волна {} шаг {}: {} ({name})", if f.sev == Sev::Error { "ОШИБКА" } else { "замечание" }, f.code, f.wave, f.tick, f.msg);
    }
}

fn run(args: &[String]) -> ExitCode {
    let games: u64 = arg(args, "--games").and_then(|v| v.parse().ok()).unwrap_or(50);
    let from: u64 = arg(args, "--from").and_then(|v| v.parse().ok()).unwrap_or(0);
    let out = arg(args, "--out").map(PathBuf::from);
    if let Some(dir) = &out {
        fs::create_dir_all(dir).expect("папка для записей");
    }
    let mut index = from;
    let sum = batch::run(from, games, |res, recs, _| {
        if let Some(dir) = &out {
            let path = dir.join(format!("game-{index:05}.ndjson"));
            let mut w = std::io::BufWriter::new(fs::File::create(path).expect("файл партии"));
            for r in recs {
                serde_json::to_writer(&mut w, r).expect("запись");
                w.write_all(b"\n").expect("перевод строки");
            }
        }
        println!("{} → {} волн {} записей {} ошибок {}", res.name, if res.won { "победа" } else { "поражение" }, res.waves, res.records, res.errors);
        index += 1;
    });
    println!("\nпартий {}, побед {}, записей {}", sum.games, sum.wins, sum.records);
    println!("проверено: {:?}", sum.checked);
    if sum.totals.is_empty() {
        println!("находок нет");
    }
    for (code, n) in &sum.totals {
        println!("находок {code}: {n}");
    }
    for (name, f) in &sum.findings {
        print_findings(name, std::slice::from_ref(f));
    }
    println!("улучшения ни разу не взяты: {:?}", sum.never_taken);
    println!("предметы ни разу не куплены: {:?}", sum.never_bought);
    if let Some(dir) = &out {
        fs::write(dir.join("summary.json"), serde_json::to_vec_pretty(&sum).expect("сводка")).expect("запись сводки");
        println!("записи и summary.json лежат в {}", dir.display());
    }
    if sum.errors() > 0 { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

fn check(files: &[String]) -> ExitCode {
    let mut bad = false;
    for file in files {
        let reader = BufReader::new(fs::File::open(file).expect("файл"));
        let recs: Vec<Rec> = reader.lines().map(|l| serde_json::from_str(&l.expect("строка")).expect("запись протокола")).collect();
        let report = audit::audit(&recs);
        println!("{file}: записей {} ошибок {}", recs.len(), report.errors());
        print_findings(file, &report.findings);
        bad |= report.has_errors();
    }
    if bad { ExitCode::FAILURE } else { ExitCode::SUCCESS }
}

fn one_by_one_all() -> ExitCode {
    let mut failed = 0;
    for p in one_by_one::probe_all() {
        if !p.ok {
            failed += 1;
            println!("улучшение {:?} ранг {}: {}", p.up, p.rank, p.note);
        }
    }
    for (what, checks) in [("предмет", one_by_one::probe_items()), ("награда", one_by_one::probe_rewards()), ("усиление", one_by_one::probe_boosts()), ("оружие", one_by_one::probe_weapons())] {
        for c in checks {
            if !c.ok {
                failed += 1;
                println!("{what} {}: {}", c.name, c.note);
            }
        }
    }
    println!("{}", if failed == 0 { "проверка по одному: всё делает обещанное".to_string() } else { format!("проверка по одному: не прошло {failed}") });
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("run") => run(&args[1..]),
        Some("check") => check(&args[1..]),
        Some("one-by-one") => one_by_one_all(),
        _ => {
            eprintln!("использование: defence-audit run [--games N] [--from I] [--out DIR] | check FILE... | one-by-one");
            ExitCode::from(2)
        }
    }
}
