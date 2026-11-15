//! Протокол боя и проверка протокола (`TASKS-DEFENCE-PROTOCOL.md`).
//!
//! Что доказывают тесты:
//! 1. запись протокола не меняет игру;
//! 2. записи читаются обратно из JSON;
//! 3. партии бота по разным настройкам проходят проверку без находок, и проверка
//!    не пустая (счётчики проверенного не нулевые);
//! 4. проверка видит порчу: на каждый вид нарушения есть опыт с испорченной записью.

mod common;
use common::*;
use defence_core::audit::{self, Report};
use defence_core::batch;
use defence_core::bot::{self, Profile};
use defence_core::protocol::{self, Body, Rec};
use defence_core::trace::Src;
use defence_core::*;

/// Партия бота без протокола: тот же цикл, что у `protocol::play_bot`.
fn plain(setup: &Setup, profile: Profile) -> State {
    let mut s = new_game(setup);
    loop {
        match s.phase {
            Phase::Ready => {
                s = begin_wave(bot::between_with(s, profile)).0;
                if s.phase != Phase::Fighting {
                    break;
                }
            }
            Phase::Fighting => {
                let i = bot::input(&s);
                s = step(s, &i).0;
                if s.tick >= replay::MAX_WAVE_STEPS {
                    break;
                }
            }
            Phase::Won | Phase::Lost => break,
        }
    }
    s
}

fn configs() -> Vec<(String, Setup, Profile)> {
    let mut v = Vec::new();
    for seed in 1..=6u64 {
        for (pi, &profile) in bot::PROFILES.iter().enumerate() {
            let level = 1 + (seed as u8 + pi as u8) % 4;
            let hard = seed % 3 == 0;
            let mut s = if seed % 2 == 0 { setup_races(seed, 3, level, hard) } else { setup(seed, 3, level, hard) };
            s.endless = seed == 5 && pi == 0;
            v.push((format!("seed {seed} {profile:?} level {level} hard {hard} endless {}", s.endless), s, profile));
        }
    }
    v
}

fn report(recs: &[Rec]) -> Report {
    audit::audit(recs)
}

#[test]
fn the_protocol_does_not_change_the_game() {
    for (name, setup, profile) in configs().into_iter().take(10) {
        let (with, _) = protocol::play_bot(&setup, profile);
        let without = plain(&setup, profile);
        assert_eq!(digest_state(&with), digest_state(&without), "{name}: протокол изменил партию");
        assert_eq!(with.wave, without.wave, "{name}");
    }
}

#[test]
fn records_survive_json() {
    let (_, recs) = protocol::play_bot(&setup(2, 3, 2, false), Profile::Focus);
    let text: Vec<String> = recs.iter().map(|r| serde_json::to_string(r).unwrap()).collect();
    let back: Vec<Rec> = text.iter().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(recs, back);
    // Аудит прочитанного даёт тот же ответ, что аудит записанного.
    assert_eq!(report(&recs), report(&back));
}

#[test]
fn bot_games_pass_the_audit_and_the_audit_is_not_empty() {
    let mut sum: std::collections::BTreeMap<String, u32> = Default::default();
    let mut bad = Vec::new();
    for (name, setup, profile) in configs() {
        let (_, recs) = protocol::play_bot(&setup, profile);
        let rep = report(&recs);
        for (k, n) in &rep.checked {
            *sum.entry(k.clone()).or_default() += n;
        }
        for f in rep.findings.iter().take(3) {
            bad.push(format!("{name}: [{:?}] {} w{} t{}: {}", f.sev, f.code, f.wave, f.tick, f.msg));
        }
    }
    println!("проверено: {sum:?}");
    assert!(bad.is_empty(), "находки:\n{}", bad.join("\n"));
    // Без этого тест прошёл бы и на пустой проверке.
    for k in ["calc", "hit", "hp.chain", "hp.anchor", "blow.base", "calc.armor", "calc.versus", "shot.hit", "boost.effect", "pick.effect", "buy", "dust.cmd", "dust.flow", "wave.rating", "wave.spawns", "calc.mending"] {
        assert!(sum.get(k).copied().unwrap_or(0) > 20, "проверка «{k}» почти не работала: {:?}", sum.get(k));
    }
}

// ── Проверка видит порчу ────────────────────────────────────────────────

fn base() -> Vec<Rec> {
    let mut s = setup(1, 3, 1, false);
    // Предметы против видов и броня: у партии есть что проверять.
    s.unlocked_items = vec![shop::Item::CatBell, shop::Item::Thorns];
    protocol::play_bot(&s, Profile::Rotate).1
}

/// Применить порчу к первой подходящей записи; вернуть, нашлась ли такая.
fn tamper(recs: &mut [Rec], f: &mut dyn FnMut(&mut Rec) -> bool) -> bool {
    recs.iter_mut().any(f)
}

fn has(rep: &Report, code: &str) -> bool {
    rep.total(code) > 0
}

#[test]
fn the_clean_base_has_no_findings() {
    let rep = report(&base());
    assert!(!rep.has_errors(), "{:?}", rep.findings);
}

#[test]
fn it_notices_a_wrong_damage_total() {
    let mut recs = base();
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Calc(c) if c.kind == trace::CalcKind::Damage && matches!(c.to, Who::Pest(_)) => {
            c.dealt += 1;
            true
        }
        _ => false,
    }));
    let rep = report(&recs);
    assert!(has(&rep, "calc.total") || has(&rep, "calc.hp"), "{:?}", rep.findings);
    assert!(has(&rep, "hit.mismatch"), "{:?}", rep.findings);
}

#[test]
fn it_notices_a_wrong_armor() {
    let mut recs = base();
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Calc(c) if matches!(c.to, Who::Pest(_)) => c.steps.iter_mut().find(|s| s.what == "armor").map(|s| s.arg += 1).is_some(),
        _ => false,
    }));
    assert!(has(&report(&recs), "calc.armor"));
}

#[test]
fn it_notices_a_wrong_percent_against_a_kind() {
    let mut recs = base();
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Calc(c) if matches!(c.to, Who::Pest(_)) => c.steps.iter_mut().find(|s| s.what == "versus").map(|s| s.arg += 50).is_some(),
        _ => false,
    }));
    assert!(has(&report(&recs), "calc.versus"));
}

#[test]
fn it_notices_a_hit_without_a_breakdown() {
    let mut recs = base();
    let i = recs.iter().position(|r| matches!(&r.body, Body::Calc(c) if c.kind == trace::CalcKind::Damage && matches!(c.to, Who::Fighter(_)))).expect("есть удар по карте");
    recs.remove(i);
    assert!(has(&report(&recs), "hit.nocalc"));
}

#[test]
fn it_notices_a_hidden_change_of_health() {
    let mut recs = base();
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Snap(s) if r.tick > 30 && s.phase == Phase::Fighting && !s.squad.is_empty() => {
            s.squad[0].hp -= 1;
            true
        }
        _ => false,
    }));
    assert!(has(&report(&recs), "hp.unlogged"));
}

#[test]
fn it_notices_a_lost_shot() {
    let mut recs = base();
    let i = recs.iter().position(|r| matches!(r.body, Body::ShotGone { .. })).expect("есть выстрелы");
    recs.remove(i);
    assert!(has(&report(&recs), "shot.count"));
}

#[test]
fn it_notices_a_shot_that_hits_twice_without_piercing() {
    let mut recs = base();
    // Вставить второе попадание того же выстрела сразу после первого.
    let i = recs.iter().position(|r| matches!(&r.body, Body::Calc(c) if matches!(c.src, Some(Src::Shot(_))))).expect("есть попадания выстрелом");
    let extra = recs[i].clone();
    for _ in 0..4 {
        recs.insert(i + 1, extra.clone());
    }
    assert!(has(&report(&recs), "shot.pierce") || has(&report(&recs), "hit.nohit") || has(&report(&recs), "shot.hit"));
}

#[test]
fn it_notices_a_wrong_base_of_a_blow() {
    let mut recs = base();
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Calc(c) if c.src == Some(Src::Blow) => {
            c.base += 7;
            true
        }
        _ => false,
    }));
    assert!(has(&report(&recs), "blow.base"));
}

#[test]
fn it_notices_a_wrong_rating() {
    let mut recs = base();
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Ev(Event::WaveRated { stars, .. }) => {
            *stars = (*stars + 1) % 4;
            true
        }
        _ => false,
    }));
    assert!(has(&report(&recs), "wave.rating"));
}

#[test]
fn it_notices_a_wrong_price_of_a_command() {
    let mut recs = base();
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Cmd { cmd: Command::Buy { .. }, ok: true, after, .. } => {
            after.dust += 1;
            true
        }
        _ => false,
    }));
    assert!(has(&report(&recs), "dust.cmd"));
}

#[test]
fn it_notices_a_boost_that_did_nothing() {
    let mut recs = base();
    // После усиления «Урон» вернуть урон карт к прежнему в ближайшем снимке.
    let mut after_boost = false;
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Ev(Event::BoostTaken { boost: Boost::Damage }) => {
            after_boost = true;
            false
        }
        Body::Snap(s) if after_boost && s.phase == Phase::Fighting => {
            for f in &mut s.squad {
                f.hit -= 100;
            }
            true
        }
        _ => false,
    }), "в партии не было усиления «Урон»");
    assert!(has(&report(&recs), "boost.effect"));
}

#[test]
fn it_notices_an_upgrade_that_changed_nothing() {
    let mut recs = base();
    // Взято общее улучшение «Урон», а у карты урон не вырос.
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::Cmd { ok: true, before, after, .. } if after.squad.iter().zip(&before.squad).any(|(a, b)| a.ups.len() == b.ups.len() + 1 && a.ups.last() == Some(&upgrades::Up::Hit)) => {
            for (a, b) in after.squad.iter_mut().zip(&before.squad) {
                a.hit = b.hit;
            }
            true
        }
        _ => false,
    }), "в партии не взято улучшение «Урон»");
    assert!(has(&report(&recs), "pick.effect"));
}

// ── Полные партии с каждым улучшением ───────────────────────────────────

fn card_with(a: Action) -> card::CardStats {
    let verb = match a {
        Action::Heal => "heal",
        Action::Shield => "shield",
        Action::Slow => "slow",
        _ => "",
    };
    let reach = if matches!(a, Action::Shot | Action::Heal | Action::Shield | Action::Slow) { 3 } else { 1 };
    card::CardStats { power: 5, health: 7, armor: 1, ward: 1, reach, step: 2, verbs: if verb.is_empty() { vec![] } else { vec![verb.into()] }, race: String::new() }
}

/// Партия, где у героя с самого начала есть улучшение на максимальном ранге.
fn game_with(up: upgrades::Up, seed: u64) -> (Vec<Rec>, State) {
    let ability = upgrades::ability(up).unwrap_or(Action::Dash);
    let mut s = setup(seed, 3, 3, false);
    s.squad[0].stats = card_with(ability);
    let rank = upgrades::max_rank(up, balance::Balance::default().upgrades.rank_max.clamp(1, 255) as u8);
    let (fin, recs) = protocol::play_bot_with(&s, Profile::Rotate, |st| {
        let (m, q, b) = (st.mods.clone(), st.quick, st.balance.clone());
        st.squad[0].ups = vec![up; rank as usize];
        refit(&mut st.squad[0], &m, q, &b);
    });
    (recs, fin)
}

#[test]
fn a_full_game_with_each_upgrade_passes_the_audit() {
    let mut used = 0;
    let mut bad = Vec::new();
    for &up in &upgrades::ALL {
        let (recs, _) = game_with(up, 5);
        let rep = report(&recs);
        for f in rep.findings.iter().take(2) {
            bad.push(format!("{up:?}: [{:?}] {} w{} t{}: {}", f.sev, f.code, f.wave, f.tick, f.msg));
        }
        // Способность улучшения в партии применялась: иначе проверять нечего.
        let ability = upgrades::ability(up);
        let acted = recs.iter().filter(|r| matches!(&r.body, Body::Ev(Event::Acted { slot: 0, action, .. }) if Some(*action) == ability || ability.is_none())).count();
        if acted > 0 {
            used += 1;
        } else {
            println!("{up:?}: способность {ability:?} в партии не применялась");
        }
    }
    println!("улучшений, чья способность применялась в партии: {used} из 50");
    assert!(bad.is_empty(), "находки:\n{}", bad.join("\n"));
    assert!(used >= 40, "слишком мало улучшений проверено в бою: {used}");
}

// ── Переигровка волны с протоколом ──────────────────────────────────────

/// Как страница играет волну: состояние до неё, запись нажатий и отпечатки по секундам.
fn page_wave(setup: &Setup, waves_before: usize) -> (State, replay::WaveLog, Vec<u64>, State) {
    let mut s = new_game(setup);
    for _ in 0..waves_before {
        s = bot::between_with(s, Profile::Rotate);
        s = begin_wave(s).0;
        while s.phase == Phase::Fighting {
            let i = bot::input(&s);
            s = step(s, &i).0;
        }
    }
    s = bot::between_with(s, Profile::Rotate);
    let start = s.clone();
    let mut rec = replay::Recorder::default();
    let mut digests = Vec::new();
    s = begin_wave(s).0;
    while s.phase == Phase::Fighting {
        let i = bot::input(&s);
        rec.note(s.tick + 1, &i);
        s = step(s, &i).0;
        if s.phase == Phase::Fighting && s.tick.is_multiple_of(protocol::SNAPSHOT_EVERY) {
            digests.push(protocol::digest(&s));
        }
    }
    (start, rec.log, digests, s)
}

#[test]
fn a_recorded_replay_gives_the_same_wave_and_the_page_hashes_agree_with_the_server() {
    let mut setup = setup(4, 3, 2, false);
    setup.trace = true;
    let (start, log, page_digests, page_end) = page_wave(&setup, 2);
    let plain = replay::play_wave(start.clone(), &log).expect("переигровка");
    let mut rec = protocol::Recorder::new();
    rec.start(&start);
    let with = replay::play_wave_with(start, &log, Some(&mut rec)).expect("переигровка с протоколом");
    assert_eq!(digest_state(&plain.0), digest_state(&with.0), "протокол изменил волну");
    assert_eq!(digest_state(&with.0), digest_state(&page_end), "сервер и страница играют по-разному");
    assert_eq!(rec.digests, page_digests, "отпечатки по секундам разошлись");
    assert!(page_digests.len() >= 5, "волна слишком короткая для проверки");
    assert!(!rec.recs.is_empty());
    let rep = audit::audit(&rec.recs);
    assert!(!rep.has_errors(), "{:?}", rep.findings);
}

#[test]
fn a_changed_input_changes_the_hashes_from_that_second_on() {
    let mut setup = setup(4, 3, 2, false);
    setup.trace = true;
    let (start, mut log, page_digests, _) = page_wave(&setup, 1);
    // Испортить ввод в середине волны: карта «зажимает» стрелку и стоит там.
    let at = (log.steps / 2).max(2);
    log.changes.retain(|c| c.at < at);
    log.changes.push(replay::Change { at, held: HELD_LEFT, pressed: 0, aim_x: 0, aim_y: 0, auto: false, drop: 0 });
    let mut rec = protocol::Recorder::new();
    let _ = replay::play_wave_with(start, &log, Some(&mut rec));
    let first = page_digests.iter().zip(&rec.digests).position(|(a, b)| a != b);
    let first = first.expect("отпечатки не разошлись");
    assert!(((first as u32 + 1) * protocol::SNAPSHOT_EVERY) >= at, "расхождение раньше порчи ввода");
}

#[test]
fn the_page_part_of_a_protocol_is_checked() {
    let mut recs = base();
    recs.push(protocol::Rec {
        wave: 1,
        tick: 0,
        body: Body::Page(protocol::PageStats { mismatch: true, browser_work_hp: 50, server_work_hp: 40, diverged_at: Some(120), ..Default::default() }),
    });
    recs.push(protocol::Rec { wave: 1, tick: 0, body: Body::Page(protocol::PageStats { frames: 100, p95_ms: 90.0, slow_frames: 20, ..Default::default() }) });
    let rep = report(&recs);
    assert!(has(&rep, "page.mismatch"), "{:?}", rep.findings);
    assert!(has(&rep, "page.slow"));
}

#[test]
fn a_small_batch_runs_and_summarises() {
    let sum = batch::run(0, 30, |_, _, _| {});
    assert_eq!(sum.games, 30);
    assert_eq!(sum.errors(), 0, "{:?}", sum.findings);
    assert!(sum.wins > 0 && sum.wins < 30, "победы {} из 30", sum.wins);
    assert!(sum.records > 100_000);
    assert!(sum.upgrades.len() > 20, "улучшений взято слишком мало: {}", sum.upgrades.len());
}

/// Прогон бота обязан доходить до каждой проверки: иначе «ошибок нет» ничего не значит.
/// Если эта проверка упала, партии бота перестали встречать часть игры (сборки выстрела,
/// необычные команды, босс, огонь), и пустой отчёт нельзя считать доказательством.
#[test]
fn a_bot_batch_reaches_every_check() {
    let sum = batch::run(0, 30, |_, _, _| {});
    let seen = |what: &str| sum.checked.iter().find(|(c, _)| c == what).map_or(0, |(_, n)| *n);
    for what in [
        "calc", "hit", "hp.chain", "hp.anchor", "blow.base", "shot.hit", "dust.flow", "boost.effect", "boost.expiry", "buy.effect", "pick.effect", "reward.effect", "wave.spawns",
        "cmd.sell", "cmd.retake", "cmd.replace", "cmd.more", "cmd.remove", "ban.snap", "fx.chain", "fx.blast", "fx.frag", "fx.frag.damage", "fx.event", "boss.appears", "boss.beam", "boss.phase", "boss.reflect",
        "fire.burning", "fire.level", "fire.out", "fire.snap",
    ] {
        assert!(seen(what) > 0, "бот ни разу не дошёл до проверки «{what}»: {:?}", sum.checked);
    }
}

#[test]
fn it_notices_a_boost_that_stays_after_the_wave() {
    let mut recs = base();
    // В конце первой волны усиление «осталось» в снимке.
    let (mut begun, mut ended) = (false, false);
    assert!(tamper(&mut recs, &mut |r| match &mut r.body {
        Body::WaveBegin { .. } => {
            begun = true;
            false
        }
        Body::Snap(s) if begun && s.phase != Phase::Fighting && !ended => {
            ended = true;
            s.boosts.push(Boost::Damage);
            true
        }
        _ => false,
    }));
    assert!(has(&report(&recs), "boost.expiry"));
}

#[test]
fn it_notices_numbers_that_did_not_come_back_after_the_wave() {
    let mut recs = base();
    // Нужна волна без падений карт: числа карт сравниваются только в такой.
    let mut waves_started = 0;
    let mut hit_at_end = false;
    for r in recs.iter_mut() {
        match &mut r.body {
            Body::WaveBegin { .. } => waves_started += 1,
            Body::Snap(s) if waves_started == 1 && s.phase != Phase::Fighting && !hit_at_end => {
                hit_at_end = true;
                s.squad[0].hit += 3;
            }
            _ => {}
        }
    }
    assert!(hit_at_end);
    assert!(has(&report(&recs), "boost.expiry"));
}

/// После «Заменить» у места другая карта и другая сборка выстрела: проверка цепи и взрыва
/// должна считать по новой, а не по той, что стояла в начале партии.
#[test]
fn a_replaced_card_brings_its_own_shot_numbers_into_the_snapshot() {
    use defence_core::{command, new_game, Command, Member, Setup};
    let (_, mut setup, _) = batch::config(0);
    setup.squad = batch::squad(0, 1);
    let mut s = new_game(&setup);
    s.dust = 1000;
    assert_eq!(protocol::snap(&s).builds[2].chain_jumps, 0);
    let mut card: Member = s.squad[2].card.clone();
    card.shot.insert("shotChainJumps".to_string(), 3);
    let (after, _) = command(s, &Command::Replace { slot: 2, card }).expect("замена");
    let builds = protocol::snap(&after).builds;
    assert_eq!(builds[2].chain_jumps, 3, "{builds:?}");
    assert_eq!(builds[1].chain_jumps, 0);
    let _ = Setup::default();
}
