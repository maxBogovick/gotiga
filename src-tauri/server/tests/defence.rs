//! «Оборона работы» на свежей базе: партия от начала до конца через службу —
//! команды между волнами, переигровка волны по записи нажатий, пыль в
//! кошелёк под пределом режима, опыт карт, печать и открытое ею, гость.
//!
//! Правила партии проверены в `defence-core` без базы; здесь — только стык.
//! Требует `DATABASE_URL` и права CREATE DATABASE.

use defence_core::replay::{Recorder, WaveLog};
use defence_core::{Phase, State};
use gotiga_server::config::Config;
use gotiga_server::db::Repository;
use gotiga_server::defence::*;
use gotiga_server::models::{GiveBattleCardsRequest, SaveBattleCardRequest};
use gotiga_server::services::{AppService, ProtocolBatchRequest, ProtocolRecordsQuery};
use sqlx::PgPool;
use uuid::Uuid;

fn config() -> Config {
    Config {
        database_url: "postgres://localhost/ignored".into(),
        host: "127.0.0.1".into(),
        port: 0,
        admin_api_key: "test-admin-api-key-0123456789".into(),
        upload_dir: format!("/tmp/gotiga-defence-uploads-{}", Uuid::new_v4()),
        public_url: "http://127.0.0.1".into(),
        rust_log: String::new(),
        admin_login: "admin".into(),
        admin_password: "test-password-123".into(),
        dev_open_admin: false,
        cors_allowed_origins: vec![],
        telegram_bot_token: None,
        telegram_login_bot_token: None,
        telegram_login_bot_username: None,
        telegram_webhook_secret: None,
        telegram_channel_id: None,
        telegram_channel_extra: vec![],
        telegram_chat_id: None,
        smtp_host: None,
        smtp_port: None,
        smtp_user: None,
        smtp_pass: None,
        smtp_from: None,
        geoip_db_path: None,
        admin_log_db_path: format!("/tmp/gotiga-defence-logs-{}.sqlite", Uuid::new_v4()),
        analytics_hash_secret: "test-analytics-secret-0123456789".into(),
        auth_pepper: "pepper-for-tests-0123456789".into(),
        google_client_id: None,
        google_client_secret: None,
        apple_client_id: None,
        apple_team_id: None,
        apple_key_id: None,
        apple_private_key: None,
        auth_pepper_old: None,
    }
}

fn card(slug: &str, health: i16, power: i16, reach: i16) -> SaveBattleCardRequest {
    SaveBattleCardRequest {
        slug: Some(slug.into()),
        status: "published".into(),
        // Движение на поводу: у карты проверок доски его нет — она про числа.
        motion_wear: None,
        tier: 1,
        race_id: None,
        type_en: None,
        type_ru: None,
        type_uk: None,
        type_es: None,
        type_de: None,
        type_it: None,
        title_en: slug.into(),
        title_ru: slug.into(),
        title_uk: String::new(),
        title_es: String::new(),
        title_de: String::new(),
        title_it: String::new(),
        // Опубликованной карте нужен эффект (`card_readiness` → `noEffect`), и
        // без него весь этот файл падал на создании первой же карты.
        effect_en: Some("A test card.".into()),
        effect_ru: Some("Испытательная карта.".into()),
        effect_uk: None,
        effect_es: None,
        effect_de: None,
        effect_it: None,
        lore_en: None,
        lore_ru: None,
        lore_uk: None,
        lore_es: None,
        lore_de: None,
        lore_it: None,
        cost: 1,
        power,
        health,
        mana: 0,
        traits: Vec::new(),
        kind: "unit".into(),
        armor: 0,
        ward: 0,
        attack_channel: "physical".into(),
        reach,
        step: 1,
        speed: 3,
        mend: 0,
        abilities: Vec::new(),
        price_dust: Some(10),
        price_feed: None,
        level_price_dust: None,
        art_url: None,
        art_focal: None,
        frame_override: None,
        lendable: false,
        shoots: false,
        edition_size: None,
        figurine_id: None,
    }
}


async fn seed_user(pool: &PgPool, guest: bool) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO users (email, display_name, visual_password_hash, is_guest)
         VALUES ($1, 'Игрок', 'x', $2) RETURNING id",
    )
    .bind(format!("defence-{}@example.test", Uuid::new_v4()))
    .bind(guest)
    .fetch_one(pool)
    .await
    .expect("завести игрока")
}

/// Служба, три карты, работа в режиме и включённый рубильник.
async fn prepare(pool: &PgPool) -> (AppService, Uuid) {
    let service = AppService::new(Repository::new(pool.clone()), config());
    for (slug, health, power, reach) in [("rubaka", 6, 5, 1), ("luchnik", 5, 4, 3), ("srednii", 7, 3, 2)] {
        service.admin_create_battle_card(card(slug, health, power, reach)).await.expect("карта");
    }
    let work = Uuid::new_v4();
    sqlx::query("INSERT INTO figurines (id, name, material, dimensions) VALUES ($1, 'Портной', 'fabric', '20 cm')")
        .bind(work)
        .execute(pool)
        .await
        .unwrap();
    service
        .admin_save_defence_work(SaveDefenceWork {
            figurine_id: work,
            enabled: true,
            health: 400,
            armor: 0,
            material: "cloth".into(),
        })
        .await
        .expect("работа в режиме");
    service
        .save_defence_settings(DefenceSettings { enabled: true, daily_dust_cap: 30, ..Default::default() })
        .await
        .unwrap();
    (service, work)
}

fn state_of(dto: &DefenceRunDto) -> State {
    serde_json::from_value(dto.state.clone()).expect("состояние читается")
}

/// Сыграть волну так, как это делает страница: модуль движка с ботом, запись
/// нажатий, итог браузера.
fn play_wave_locally(state: &State) -> (WaveLog, BrowserResult) {
    let (mut s, _) = defence_core::begin_wave(state.clone());
    let mut rec = Recorder::default();
    let mut won = false;
    while s.phase == Phase::Fighting {
        let input = defence_core::bot::input(&s);
        rec.note(s.tick + 1, &input);
        let (next, ev) = defence_core::step(s, &input);
        won |= ev.iter().any(|e| matches!(e, defence_core::Event::WaveCleared { .. }));
        s = next;
    }
    (rec.log, BrowserResult { work_hp: s.work.hp, tick: s.tick, won })
}

async fn wallet(pool: &PgPool, user: Uuid) -> i64 {
    sqlx::query_scalar::<_, Option<i64>>(
        "SELECT SUM(amount)::bigint FROM battle_wallet_entries WHERE user_id = $1 AND currency = 'dust'",
    )
    .bind(user)
    .fetch_one(pool)
    .await
    .unwrap()
    .unwrap_or(0)
}

#[sqlx::test]
async fn a_run_is_played_through_and_pays_under_its_cap(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    service
        .admin_give_battle_cards(&GiveBattleCardsRequest { user_id: user, card_ids: vec![], all: true, level: 1 })
        .await
        .unwrap();
    let home = service.defence_home(Some(user)).await.unwrap();
    assert_eq!(home.works.len(), 1);
    assert_eq!(home.own_cards.len(), 3);

    let mut run = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: home.own_cards.clone(), hard: false, squad_size: None, endless: false, condition: None })
        .await
        .expect("партия начата");
    // Вторая попытка начать возвращает ту же партию.
    let again = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert_eq!(again.id, run.id);
    // «Тяжёлый» закрыт, пока работа не защищена.
    assert!(service
        .start_defence_run(seed_user(&pool, false).await, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: true, squad_size: None, endless: false, condition: None })
        .await
        .is_err());

    let mut waves = 0;
    while run.status == STATUS_ACTIVE {
        let mut s = state_of(&run);
        // Между волнами: награда и одна покупка, если по карману, — через сервер.
        if !s.offer.is_empty() {
            run = service
                .defence_command(user, run.id, DefenceCommandRequest {
                    command: Some(defence_core::Command::Reward { index: 0 }),
                    replace: None,
                })
                .await
                .expect("награда");
            s = state_of(&run);
        }
        if s.shop.first().is_some_and(|i| i.price() <= s.dust) {
            run = service
                .defence_command(user, run.id, DefenceCommandRequest {
                    command: Some(defence_core::Command::Buy { index: 0 }),
                    replace: None,
                })
                .await
                .expect("покупка");
            s = state_of(&run);
        }
        let (log, browser) = play_wave_locally(&s);
        let expected = browser.work_hp;
        run = service
            .defence_wave(user, run.id, WaveRequest { wave: Some(s.wave), log: log.clone(), browser, page: None })
            .await
            .expect("волна переиграна");
        assert!(!run.mismatch, "сервер насчитал другое");
        assert_eq!(state_of(&run).work.hp, expected);
        // Повтор той же волны (ответ потерялся): партия возвращается как есть.
        let again = service
            .defence_wave(user, run.id, WaveRequest { wave: Some(s.wave), log: log.clone(), browser: Default::default(), page: None })
            .await
            .expect("повтор записанной волны");
        assert_eq!(state_of(&again).wave, state_of(&run).wave);
        assert_eq!(again.status, run.status);
        // Без номера волны та же запись не принимается: её переиграли бы по
        // следующей волне.
        if run.status == STATUS_ACTIVE {
            assert!(service
                .defence_wave(user, run.id, WaveRequest { wave: None, log, browser: Default::default(), page: None })
                .await
                .is_err());
        }
        waves += 1;
        assert!(waves <= 10);
    }

    let end = state_of(&run);
    let paid = run.paid_dust.expect("пыль записана в конце");
    assert_eq!(paid, end.dust.min(30), "в кошелёк — непотраченное, не больше предела");
    assert_eq!(wallet(&pool, user).await, i64::from(paid));
    let home = service.defence_home(Some(user)).await.unwrap();
    assert!(home.levels.iter().all(|l| l.xp > 0), "карты получили опыт");
    assert!(home.current.is_none());
    if run.status == STATUS_WON {
        assert_eq!(run.unlocked, Some(UNLOCK_ORDER[0]), "печать открыла первое из списка");
        assert!(home.works[0].won);
    }
}

#[sqlx::test]
async fn a_squad_of_one_or_two_cards_plays_a_wave_and_a_wrong_size_is_refused(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    for size in [1u8, 2] {
        let user = seed_user(&pool, false).await;
        let run = service
            .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: Some(size), endless: false, condition: None })
            .await
            .unwrap();
        assert_eq!(state_of(&run).squad.len(), usize::from(size));
        assert_eq!(run.squad_slugs.len(), usize::from(size));
        let (log, browser) = play_wave_locally(&state_of(&run));
        service.defence_wave(user, run.id, WaveRequest { wave: None, log, browser, page: None }).await.unwrap();
    }
    for bad_size in [0u8, 4] {
        let user = seed_user(&pool, false).await;
        let err = service
            .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: Some(bad_size), endless: false, condition: None })
            .await
            .unwrap_err();
        assert!(err.to_string().contains("badSquad"), "{err}");
    }
}

#[sqlx::test]
async fn a_replay_that_does_not_finish_is_refused(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    let run = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    let (mut log, browser) = play_wave_locally(&state_of(&run));
    log.steps /= 3;
    log.changes.retain(|c| c.at <= log.steps);
    let err = service.defence_wave(user, run.id, WaveRequest { wave: None, log, browser, page: None }).await.unwrap_err();
    assert!(err.to_string().contains("defence:unfinished"), "{err}");
}

#[sqlx::test]
async fn a_wrong_browser_result_is_logged_and_the_server_wins(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    let run = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    let (log, mut browser) = play_wave_locally(&state_of(&run));
    let truth = browser.work_hp;
    browser.work_hp = 999;
    let done = service.defence_wave(user, run.id, WaveRequest { wave: None, log, browser, page: None }).await.unwrap();
    assert!(done.mismatch);
    assert_eq!(state_of(&done).work.hp, truth);
    let flagged: bool = sqlx::query_scalar("SELECT mismatch FROM defence_wave_logs WHERE run_id = $1")
        .bind(run.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(flagged);
}

#[sqlx::test]
async fn a_guest_plays_the_trial_without_dust_or_growth(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let guest = seed_user(&pool, true).await;
    let run = service
        .start_defence_run(guest, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert!(run.guest);
    assert_eq!(state_of(&run).waves, 3, "проба — три волны");
    assert!(run.squad.iter().all(Option::is_none), "отряд выдан");
    assert_eq!(run.squad_slugs.len(), 3);
    assert!(run.squad_slugs.iter().all(|s| !s.is_empty()), "у выданной карты нет слага");
    let replace = service
        .defence_command(guest, run.id, DefenceCommandRequest {
            command: None,
            replace: Some(ReplaceRequest { slot: 1, card_id: Uuid::new_v4() }),
        })
        .await;
    assert!(replace.is_err());
    let abandoned = service.abandon_defence_run(guest, run.id).await.unwrap();
    assert_eq!(abandoned.status, STATUS_LOST);
    assert_eq!(wallet(&pool, guest).await, 0);
}

#[sqlx::test]
async fn the_switch_off_starts_nothing(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    service.save_defence_settings(DefenceSettings::default()).await.unwrap();
    let user = seed_user(&pool, false).await;
    assert!(service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .is_err());
    assert!(service.defence_home(Some(user)).await.unwrap().works.is_empty());
}

#[sqlx::test]
async fn somebody_elses_card_cannot_join_the_squad(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    let shelf = service.list_battle_cards_public().await.unwrap();
    let id: Uuid = shelf[0].id.parse().unwrap();
    let err = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![id], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap_err();
    assert!(err.to_string().contains("defence:badSquad"), "{err}");
}

#[sqlx::test]
async fn admin_sees_suggested_numbers(pool: PgPool) {
    let (service, _) = prepare(&pool).await;
    let works = service.admin_defence_works().await.unwrap();
    assert!(works.iter().any(|w| w.saved && w.material == "cloth"));
    let probe = service
        .admin_defence_probe(DefenceProbeRequest { seeds: 2, ..Default::default() })
        .await
        .unwrap();
    assert_eq!(probe.runs.len(), 2);
    assert_eq!(probe.squad.len(), 3);
}

fn numbers(json: serde_json::Value, note: &str) -> SaveBalanceRequest {
    SaveBalanceRequest { balance: json, note: note.into(), author: None }
}

#[sqlx::test]
async fn saved_balance_goes_into_new_runs_and_old_runs_keep_theirs(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    service
        .admin_save_defence_balance(numbers(serde_json::json!({"boss": {"beamLife": 111}}), "first"))
        .await
        .unwrap();
    let user = seed_user(&pool, false).await;
    let first = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert_eq!(state_of(&first).balance.boss.beam_life, 111);

    service
        .admin_save_defence_balance(numbers(serde_json::json!({"boss": {"beamLife": 222}}), "second"))
        .await
        .unwrap();
    // Идущая партия возвращается с прежними числами.
    let again = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert_eq!(state_of(&again).balance.boss.beam_life, 111);
    // Новая партия видит новые.
    let other = seed_user(&pool, false).await;
    let fresh = service
        .start_defence_run(other, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert_eq!(state_of(&fresh).balance.boss.beam_life, 222);
    // Волна идёт по числам партии и переигрывается без расхождения.
    let (log, browser) = play_wave_locally(&state_of(&first));
    let done = service.defence_wave(user, first.id, WaveRequest { wave: None, log, browser, page: None }).await.unwrap();
    assert!(!done.mismatch);
}

#[sqlx::test]
async fn balance_save_reports_unknown_clamped_and_unusual_numbers(pool: PgPool) {
    let (service, _) = prepare(&pool).await;
    let out = service
        .admin_save_defence_balance(numbers(
            serde_json::json!({
                "pests": {"mouseSpeed": 0, "mouseHp": 400, "nonsense": 5},
                "ghost": {"x": 1},
                "boss": {"beamLife": 300}
            }),
            "  a   note \n",
        ))
        .await
        .unwrap();
    assert_eq!(out.saved.pests.mouse_speed, 1, "скорость 0 вернулась в жёсткий предел");
    assert_eq!(out.saved.pests.mouse_hp, 400);
    assert!(out.unknown.contains(&"pests.nonsense".to_string()) && out.unknown.contains(&"ghost.x".to_string()));
    assert!(out.clamped.iter().any(|c| c.path == "pests.mouseSpeed" && c.from == 0 && c.to == 1));
    assert!(out.warnings.iter().any(|w| w.path == "pests.mouseHp"), "400 здоровья мыши вне разумного диапазона");
    // Не объект и чужая форма — отказ.
    let err = service.admin_save_defence_balance(numbers(serde_json::json!([1, 2]), "")).await.unwrap_err();
    assert!(err.to_string().contains("defence:notAnObject"), "{err}");
    let view = service.admin_defence_balance().await.unwrap();
    assert_eq!(view.balance.pests.mouse_hp, 400);
    assert_eq!(view.history[0].note, "a note", "лишние пробелы и переводы строк убраны");
    assert!(view.history[0].changed >= 2);
    assert!(view.fields.len() > 200);
}

#[sqlx::test]
async fn balance_history_rolls_back_as_a_new_record(pool: PgPool) {
    let (service, _) = prepare(&pool).await;
    let a = service
        .admin_save_defence_balance(numbers(serde_json::json!({"boss": {"intro": 100}}), "a"))
        .await
        .unwrap();
    service.admin_save_defence_balance(numbers(serde_json::json!({"boss": {"intro": 200}}), "b")).await.unwrap();
    assert_eq!(service.admin_defence_balance().await.unwrap().balance.boss.intro, 200);
    let back = service.admin_rollback_defence_balance(a.id).await.unwrap();
    assert_eq!(back.saved.boss.intro, 100);
    let view = service.admin_defence_balance().await.unwrap();
    assert_eq!(view.balance.boss.intro, 100);
    assert_eq!(view.history.len(), 3, "откат — новая запись, прежние остались");
    assert_eq!(view.history[0].note, format!("rollback to #{}", a.id));
    assert_eq!(service.admin_defence_balance_record(a.id).await.unwrap().boss.intro, 100);
    assert!(service.admin_rollback_defence_balance(999_999).await.is_err());
}

#[sqlx::test]
async fn balance_presets_are_built_in_and_custom(pool: PgPool) {
    let (service, _) = prepare(&pool).await;
    let view = service.admin_defence_balance().await.unwrap();
    let ids: Vec<&str> = view.presets.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["light", "normal", "strict"]);
    let by = |id: &str| view.presets.iter().find(|p| p.id == id).unwrap().balance.clone();
    let (light, normal, strict) = (by("light"), by("normal"), by("strict"));
    assert_eq!(normal, defence_core::balance::Balance::default());
    assert!(light.pests.mouse_hp < normal.pests.mouse_hp && normal.pests.mouse_hp < strict.pests.mouse_hp);
    assert!(light.economy.price_armor_all < normal.economy.price_armor_all);
    assert!(light.boss.period_1 > normal.boss.period_1 && strict.boss.period_1 < normal.boss.period_1);
    for p in [&light, &strict] {
        assert_eq!(p.clone().clamped(), *p, "набор вышел за жёсткие пределы");
    }

    let presets = service
        .admin_save_defence_balance_preset(SaveBalancePreset {
            name: "  Мой  набор ".into(),
            balance: serde_json::json!({"pests": {"mouseHp": 50}}),
        })
        .await
        .unwrap();
    let mine = presets.iter().find(|p| !p.builtin).expect("свой набор");
    assert_eq!(mine.name, "Мой набор");
    assert_eq!(mine.balance.pests.mouse_hp, 50);
    // То же имя перезаписывает.
    let presets = service
        .admin_save_defence_balance_preset(SaveBalancePreset {
            name: "Мой набор".into(),
            balance: serde_json::json!({"pests": {"mouseHp": 60}}),
        })
        .await
        .unwrap();
    assert_eq!(presets.iter().filter(|p| !p.builtin).count(), 1);
    let id: Uuid = presets.iter().find(|p| !p.builtin).unwrap().id.parse().unwrap();
    let presets = service.admin_delete_defence_balance_preset(id).await.unwrap();
    assert!(presets.iter().all(|p| p.builtin));
    assert!(service.admin_delete_defence_balance_preset(id).await.is_err());
    assert!(service
        .admin_save_defence_balance_preset(SaveBalancePreset { name: "   ".into(), balance: serde_json::json!({}) })
        .await
        .is_err());
}

#[sqlx::test]
async fn probe_can_use_a_draft_without_saving_it(pool: PgPool) {
    let (service, _) = prepare(&pool).await;
    let draft = serde_json::json!({"pests": {"mouseHp": 100000, "mothHp": 100000, "dampHp": 100000}});
    let weak = service
        .admin_defence_probe(DefenceProbeRequest { seeds: 3, balance: Some(draft), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(weak.won, 0, "с такими вредителями бот не выигрывает");
    // Черновик нигде не сохранён.
    assert_eq!(service.admin_defence_balance().await.unwrap().balance.pests.mouse_hp, 9);
    assert!(service.admin_defence_balance().await.unwrap().history.is_empty());
    let bad = service
        .admin_defence_probe(DefenceProbeRequest { seeds: 1, balance: Some(serde_json::json!(5)), ..Default::default() })
        .await;
    assert!(bad.is_err());
}

#[sqlx::test]
async fn probe_can_use_draft_waves_and_edits_reach_the_change_log(pool: PgPool) {
    let (service, _) = prepare(&pool).await;
    // Волны-черновик: одна группа из сотни быстрых мышей против одной карты бота.
    let heavy = vec![vec![defence_core::waves::Group {
        at: 0,
        kind: defence_core::PestKind::Cat,
        count: 40,
        side: defence_core::Side::Left,
        speed: 300,
    }]];
    let drafted = service
        .admin_defence_probe(DefenceProbeRequest { seeds: 2, squad_size: 1, waves: Some(heavy.clone()), ..Default::default() })
        .await
        .unwrap();
    let plain = service.admin_defence_probe(DefenceProbeRequest { seeds: 2, squad_size: 1, ..Default::default() }).await.unwrap();
    assert_ne!(drafted.reached, plain.reached, "черновик волн должен менять ход пробы");
    assert!(service.get_defence_settings().await.unwrap().waves.is_empty(), "черновик не сохраняется");

    // Сохранение пишет в журнал по разделам; то, что не менялось, не пишется.
    let base = service.admin_defence_changes(50).await.unwrap().len();
    let mut s = service.get_defence_settings().await.unwrap();
    s.waves = heavy;
    s.daily_dust_cap = 77;
    service.save_defence_settings(s.clone()).await.unwrap();
    service.save_defence_settings(s).await.unwrap();
    let all = service.admin_defence_changes(50).await.unwrap();
    let log = &all[..all.len() - base];
    let mut sections: Vec<&str> = log.iter().map(|r| r.section.as_str()).collect();
    sections.sort();
    assert_eq!(sections, ["settings", "waves"]);
    let settings_row = log.iter().find(|r| r.section == "settings").unwrap();
    assert_eq!(settings_row.after["dailyDustCap"], 77);
    assert_ne!(settings_row.before["dailyDustCap"], 77);
}

#[sqlx::test]
async fn endless_waves_and_conditions_are_gated_scored_and_leave_no_print(pool: PgPool) {
    use defence_core::condition::Condition;
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    service
        .admin_give_battle_cards(&GiveBattleCardsRequest { user_id: user, card_ids: vec![], all: true, level: 1 })
        .await
        .unwrap();
    let start = |endless: bool, condition: Option<Condition>| StartDefenceRequest {
        figurine_id: work,
        card_ids: vec![],
        hard: false,
        squad_size: None,
        endless,
        condition,
    };

    // Бесконечные волны закрыты, пока работа не защищена; гостю условие и бесконечные недоступны.
    assert!(service.start_defence_run(user, start(true, None)).await.is_err());
    let guest = seed_user(&pool, true).await;
    assert!(service.start_defence_run(guest, start(false, Some(Condition::Swarm))).await.is_err());
    assert!(service.start_defence_run(guest, start(true, None)).await.is_err());

    // Работа защищена (первая победа записана): бесконечные волны открыты.
    sqlx::query("INSERT INTO defence_wins (user_id, figurine_id, hard, run_id) VALUES ($1, $2, false, $3)")
        .bind(user)
        .bind(work)
        .bind(Uuid::new_v4())
        .execute(&pool)
        .await
        .expect("победа записана");
    let home = service.defence_home(Some(user)).await.unwrap();
    assert!(home.works[0].won);
    assert_eq!(home.works[0].best_endless, None);

    let mut run = service
        .start_defence_run(user, start(true, Some(Condition::Swarm)))
        .await
        .expect("бесконечная партия с условием");
    let first = state_of(&run);
    assert!(first.endless);
    assert_eq!(first.condition, Some(Condition::Swarm));
    assert_eq!(first.waves, 30);

    let mut played = 0;
    while run.status == STATUS_ACTIVE && played < 40 {
        let mut s = state_of(&run);
        if !s.offer.is_empty() {
            run = service
                .defence_command(user, run.id, DefenceCommandRequest {
                    command: Some(defence_core::Command::Reward { index: 0 }),
                    replace: None,
                })
                .await
                .expect("награда");
            s = state_of(&run);
        }
        let (log, browser) = play_wave_locally(&s);
        run = service
            .defence_wave(user, run.id, WaveRequest { wave: Some(s.wave), log, browser, page: None })
            .await
            .expect("волна переиграна");
        assert!(!run.mismatch);
        played += 1;
    }
    assert_ne!(run.status, STATUS_ACTIVE, "партия кончилась");
    let end = state_of(&run);
    // Без победы и печати: запись о победе осталась одна, открытого нет.
    let wins: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM defence_wins WHERE user_id = $1")
        .bind(user)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(wins, 1, "бесконечная партия не пишет побед");
    assert!(run.unlocked.is_none());
    // Лучший результат и побитые вредители записаны.
    let home = service.defence_home(Some(user)).await.unwrap();
    assert_eq!(home.works[0].best_endless, Some(i32::from(end.wave)));
    assert!(!home.bestiary.is_empty(), "побитые вредители записаны");
    assert!(home.bestiary.iter().all(|(_, n)| *n > 0));
    let killed: u32 = end.stats.killed.iter().map(|k| k.1).sum();
    let noted: i32 = home.bestiary.iter().map(|(_, n)| *n).sum();
    assert_eq!(noted as u32, killed, "в справочник ушло ровно то, что побито");
    // Пыль под пределом, как у обычной партии.
    assert!(run.paid_dust.unwrap() <= 30);
}

#[sqlx::test]
async fn cards_get_options_after_a_wave_and_the_server_applies_the_pick(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    service
        .save_defence_settings(DefenceSettings { enabled: true, daily_dust_cap: 30, ..Default::default() })
        .await
        .unwrap();
    let user = seed_user(&pool, false).await;
    service
        .admin_give_battle_cards(&GiveBattleCardsRequest { user_id: user, card_ids: vec![], all: true, level: 1 })
        .await
        .unwrap();
    let run = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .expect("партия начата");
    let s = state_of(&run);
    assert!(s.squad.iter().all(|f| f.menu.is_empty()), "до первой волны предложения нет");

    let (log, browser) = play_wave_locally(&s);
    let run = service
        .defence_wave(user, run.id, WaveRequest { wave: Some(s.wave), log, browser, page: None })
        .await
        .expect("волна переиграна");
    assert_eq!(run.status, STATUS_ACTIVE, "первая волна выиграна");
    let s = state_of(&run);
    assert!(s.squad.iter().all(|f| f.menu.len() == 3 && f.points == 1), "по трём вариантам на карту");
    let want = s.squad[0].menu[1];
    let run = service
        .defence_command(user, run.id, DefenceCommandRequest {
            command: Some(defence_core::Command::Pick { slot: 0, index: 1 }),
            replace: None,
        })
        .await
        .expect("улучшение взято");
    let s = state_of(&run);
    assert_eq!(s.squad[0].ups, vec![want]);
    assert!(s.squad[0].menu.is_empty() && s.squad[0].points == 0);
    // Предложенное улучшение можно убрать до конца партии: сервер применяет ту же команду.
    let run = service
        .defence_command(user, run.id, DefenceCommandRequest {
            command: Some(defence_core::Command::RemoveUpgrade { slot: 1, index: 0 }),
            replace: None,
        })
        .await
        .expect("улучшение убрано из предложений");
    let s = state_of(&run);
    assert_eq!(s.squad[1].banned.len(), 1);
    assert_eq!(s.squad[1].menu.len(), 3, "место занял другой вариант");
    // Чужое улучшение (не из предложения) через сервер не пройдёт: номера нет.
    assert!(service
        .defence_command(user, run.id, DefenceCommandRequest {
            command: Some(defence_core::Command::Pick { slot: 1, index: 7 }),
            replace: None,
        })
        .await
        .is_err());
}

#[sqlx::test]
async fn stars_of_a_finished_run_become_the_record_for_the_work(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    service
        .admin_give_battle_cards(&GiveBattleCardsRequest { user_id: user, card_ids: vec![], all: true, level: 1 })
        .await
        .unwrap();
    let mut run = service
        .start_defence_run(
            user,
            StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None },
        )
        .await
        .expect("партия");
    let mut played = 0;
    while run.status == STATUS_ACTIVE && played < 40 {
        let mut s = state_of(&run);
        if !s.offer.is_empty() {
            run = service
                .defence_command(user, run.id, DefenceCommandRequest {
                    command: Some(defence_core::Command::Reward { index: 0 }),
                    replace: None,
                })
                .await
                .expect("награда");
            s = state_of(&run);
        }
        let (log, browser) = play_wave_locally(&s);
        run = service
            .defence_wave(user, run.id, WaveRequest { wave: Some(s.wave), log, browser, page: None })
            .await
            .expect("волна переиграна");
        assert!(!run.mismatch);
        played += 1;
    }
    assert_ne!(run.status, STATUS_ACTIVE, "партия кончилась");
    let end = state_of(&run);
    let total: i32 = end.ratings.iter().map(|r| i32::from(*r)).sum();
    let home = service.defence_home(Some(user)).await.unwrap();
    let best = home.works[0].best_stars;
    assert_eq!(best, if total > 0 { Some(total) } else { None }, "рекорд по звёздам расходится с оценками волн");
    assert!(end.ratings.iter().all(|r| *r <= 3));
}

#[sqlx::test]
async fn a_card_build_goes_into_new_runs_and_the_wave_replays_without_mismatch(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    let before = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert!(state_of(&before).squad.iter().all(|f| f.card.shot.is_empty()), "без сборки числа общие");

    let mut build = ShotBuildDef { id: "u:fast".into(), name: "Быстрая".into(), ..Default::default() };
    build.numbers.insert("shotSpeed".into(), 777);
    build.numbers.insert("cooldownShot".into(), 20);
    let mut settings = service.get_defence_settings().await.unwrap();
    settings.shot_builds.push(build);
    for slug in ["rubaka", "luchnik", "srednii"] {
        settings.card_shot.insert(slug.into(), "u:fast".into());
    }
    service.save_defence_settings(settings).await.unwrap();

    // Идущая партия прежняя, новая берёт сборку.
    let again = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert!(state_of(&again).squad.iter().all(|f| f.card.shot.is_empty()));
    let other = seed_user(&pool, false).await;
    let fresh = service
        .start_defence_run(other, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    let state = state_of(&fresh);
    assert!(state.squad.iter().all(|f| f.card.shot.get("shotSpeed") == Some(&777)), "сборка у каждой карты");
    // Игроку уходят только назначенные сборки и кому какая.
    let home = service.defence_home(Some(other)).await.unwrap();
    assert_eq!(home.shot_builds.len(), 1);
    assert_eq!(home.card_shot.len(), 3);
    // Волна со сборкой переигрывается без расхождения.
    let (log, browser) = play_wave_locally(&state);
    let done = service.defence_wave(other, fresh.id, WaveRequest { wave: None, log, browser, page: None }).await.unwrap();
    assert!(!done.mismatch);
}

// ── Протокол боя ────────────────────────────────────────────────────────

/// Партия, сыгранная через службу при включённом протоколе: записи есть, проверка
/// чистая, выгрузка читается, страница и сервер сходятся по отпечаткам.
#[sqlx::test]
async fn the_protocol_of_a_run_is_stored_audited_and_exported(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    service
        .save_defence_settings(DefenceSettings { enabled: true, daily_dust_cap: 30, protocol: true, ..Default::default() })
        .await
        .unwrap();
    let user = seed_user(&pool, false).await;
    let mut run = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert!(state_of(&run).trace, "флаг протокола вошёл в партию");
    let mut waves = 0;
    while run.status == STATUS_ACTIVE {
        let mut s = state_of(&run);
        if !s.offer.is_empty() {
            run = service
                .defence_command(user, run.id, DefenceCommandRequest { command: Some(defence_core::Command::Reward { index: 0 }), replace: None })
                .await
                .unwrap();
            s = state_of(&run);
        }
        // Страница играет волну и присылает отпечатки по секундам.
        let (log, browser, hashes) = play_wave_with_hashes(&s);
        let page = defence_core::protocol::PageStats { frames: 600, avg_ms: 8.0, p95_ms: 12.0, hashes, ..Default::default() };
        run = service.defence_wave(user, run.id, WaveRequest { wave: Some(s.wave), log, browser, page: Some(page) }).await.unwrap();
        assert!(!run.mismatch);
        waves += 1;
        assert!(waves <= 10);
    }
    // Конец партии проверяет её сам, отдельной задачей: ждём её недолго.
    let mut runs = service.admin_defence_protocol_runs().await.unwrap();
    for _ in 0..50 {
        if runs.first().is_some_and(|r| r.errors.is_some()) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        runs = service.admin_defence_protocol_runs().await.unwrap();
    }
    assert_eq!(runs.len(), 1);
    assert!(runs[0].records > 500, "записей {}", runs[0].records);
    assert_eq!(runs[0].errors, Some(0), "{:?}", service.defence_protocol_report(run.id).await.unwrap().report.findings);

    let report = service.defence_protocol_report(run.id).await.unwrap();
    assert_eq!(report.unreadable, 0);
    assert!(report.report.count("calc") > 100, "проверка не пустая");
    assert!(report.report.count("page") >= waves as u32 - 1, "данные страницы дошли до проверки");
    assert!(!report.report.has_errors(), "{:?}", report.report.findings);
    // Разбор для человека собран из той же записи и сходится с ней.
    assert_eq!(report.analysis.verdict.errors, report.report.errors());
    assert_eq!(report.analysis.verdict.records as usize, report.records);
    assert!(!report.analysis.waves.is_empty() && !report.analysis.timeline.is_empty());

    // Постраничное чтение с отбором по виду.
    let calcs = service
        .admin_defence_protocol_records(run.id, ProtocolRecordsQuery { kind: Some("calc".into()), limit: Some(10), ..Default::default() })
        .await
        .unwrap();
    assert_eq!(calcs.items.len(), 10);
    assert!(calcs.next.is_some());
    assert!(calcs.items.iter().all(|r| r["kind"] == "calc" && r["id"].is_i64()));
    // Выгрузка читается обратно и даёт ту же проверку.
    let ndjson = service.admin_defence_protocol_export(run.id).await.unwrap();
    let recs: Vec<defence_core::protocol::Rec> = ndjson.lines().map(|l| serde_json::from_str(l).expect("строка читается")).collect();
    assert_eq!(recs.len() as i64, runs[0].records);
    assert_eq!(defence_core::audit::audit(&recs).findings, report.report.findings);
    // Протокол удаляется вместе с партией.
    sqlx::query("DELETE FROM defence_runs WHERE id = $1").bind(run.id).execute(&pool).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM defence_protocol").fetch_one(&pool).await.unwrap();
    assert_eq!(left, 0);
}

/// Как `play_wave_locally`, плюс отпечатки состояния по секундам (их считает модуль страницы).
fn play_wave_with_hashes(state: &State) -> (WaveLog, BrowserResult, Vec<String>) {
    let (mut s, _) = defence_core::begin_wave(state.clone());
    let mut rec = Recorder::default();
    let (mut won, mut hashes) = (false, Vec::new());
    while s.phase == Phase::Fighting {
        let input = defence_core::bot::input(&s);
        rec.note(s.tick + 1, &input);
        let (next, ev) = defence_core::step(s, &input);
        won |= ev.iter().any(|e| matches!(e, defence_core::Event::WaveCleared { .. }));
        s = next;
        if s.phase == Phase::Fighting && s.tick.is_multiple_of(defence_core::protocol::SNAPSHOT_EVERY) {
            hashes.push(defence_core::protocol::digest(&s).to_string());
        }
    }
    (rec.log, BrowserResult { work_hp: s.work.hp, tick: s.tick, won }, hashes)
}

/// Без флага ничего не пишется, а страница не может включить протокол сама.
#[sqlx::test]
async fn a_run_without_the_flag_leaves_no_protocol(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    let run = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    assert!(!state_of(&run).trace);
    let (log, browser, hashes) = play_wave_with_hashes(&state_of(&run));
    let page = defence_core::protocol::PageStats { frames: 10, hashes, ..Default::default() };
    service.defence_wave(user, run.id, WaveRequest { wave: None, log, browser, page: Some(page) }).await.unwrap();
    let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM defence_protocol").fetch_one(&pool).await.unwrap();
    assert_eq!(rows, 0);
    assert!(service.defence_protocol_report(run.id).await.is_err());
}

/// Страница, чей отпечаток разошёлся, получает находку с шагом расхождения.
#[sqlx::test]
async fn a_diverged_page_is_reported_with_the_step(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    service
        .save_defence_settings(DefenceSettings { enabled: true, daily_dust_cap: 30, protocol: true, ..Default::default() })
        .await
        .unwrap();
    let user = seed_user(&pool, false).await;
    let run = service
        .start_defence_run(user, StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: false, squad_size: None, endless: false, condition: None })
        .await
        .unwrap();
    let (log, browser, mut hashes) = play_wave_with_hashes(&state_of(&run));
    assert!(hashes.len() > 3);
    hashes[2] = "12345".into();
    let page = defence_core::protocol::PageStats { frames: 100, hashes, ..Default::default() };
    service.defence_wave(user, run.id, WaveRequest { wave: None, log, browser, page: Some(page) }).await.unwrap();
    let report = service.defence_protocol_report(run.id).await.unwrap();
    let f = report.report.findings.iter().find(|f| f.code == "page.diverged").expect("находка о расхождении");
    assert!(f.msg.contains(&format!("{}", 3 * defence_core::protocol::SNAPSHOT_EVERY)), "{}", f.msg);
}

/// Пакетный прогон и проверка по одному работают через службу и ничего не находят.
#[sqlx::test]
async fn the_batch_and_the_one_by_one_check_run_through_the_service(pool: PgPool) {
    let (service, _) = prepare(&pool).await;
    let sum = service.admin_defence_protocol_batch(ProtocolBatchRequest { games: 8, from: 0 }).await.unwrap();
    assert_eq!(sum.games, 8);
    assert_eq!(sum.errors(), 0, "{:?}", sum.findings);
    // Больше предела за раз не играет.
    let capped = service.admin_defence_protocol_batch(ProtocolBatchRequest { games: 100_000, from: 0 }).await.unwrap();
    assert_eq!(u64::from(capped.games), gotiga_server::services::BATCH_MAX_FOR_TESTS);
    let each = service.admin_defence_protocol_one_by_one().await.unwrap();
    assert_eq!(each.failed, 0, "{each:?}");
    assert!(each.upgrades.len() >= 90 && each.items.len() == 24 && each.rewards.len() == 12 && each.boosts.len() == 8);
}

#[sqlx::test]
async fn hard_is_gated_starts_low_keeps_its_own_record_and_pays_more_experience(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let user = seed_user(&pool, false).await;
    service
        .admin_give_battle_cards(&GiveBattleCardsRequest { user_id: user, card_ids: vec![], all: true, level: 1 })
        .await
        .unwrap();
    let own = service.defence_home(Some(user)).await.unwrap().own_cards;
    let hard = || StartDefenceRequest { figurine_id: work, card_ids: own.clone(), hard: true, squad_size: None, endless: false, condition: None };
    // Хард закрыт, пока работа не защищена на спокойном.
    assert!(service.start_defence_run(user, hard()).await.is_err());
    sqlx::query("INSERT INTO defence_wins (user_id, figurine_id, hard, run_id) VALUES ($1, $2, false, $3)")
        .bind(user)
        .bind(work)
        .bind(Uuid::new_v4())
        .execute(&pool)
        .await
        .expect("победа записана");

    let run = service.start_defence_run(user, hard()).await.expect("хард открыт");
    assert!(run.hard);
    let first = state_of(&run);
    assert!(first.hard && first.room.low, "работа должна стоять внизу");
    assert_eq!(first.waves as i32, first.balance.hard.waves);

    // Первая волна: опыт ×`xpPercent`, рекорд харда отдельно от спокойного.
    let (log, browser) = play_wave_locally(&first);
    let won = browser.won;
    let run = service
        .defence_wave(user, run.id, WaveRequest { wave: Some(first.wave), log, browser, page: None })
        .await
        .expect("волна переиграна");
    assert!(!run.mismatch, "сервер насчитал другое");
    let home = service.defence_home(Some(user)).await.unwrap();
    if won {
        let want = defence_core::level::wave_xp(0) * first.balance.hard.xp_percent as u32 / 100;
        assert!(home.levels.iter().all(|l| l.xp == want), "опыт за волну харда: ждали {want}, есть {:?}", home.levels.iter().map(|l| l.xp).collect::<Vec<_>>());
    }
    let run = if run.status == STATUS_ACTIVE { service.abandon_defence_run(user, run.id).await.unwrap() } else { run };
    let cleared = i32::from(state_of(&run).wave);
    let home = service.defence_home(Some(user)).await.unwrap();
    assert_eq!(home.works[0].best_stars, None, "звёзды харда не пишутся в рекорд спокойного режима");
    assert_eq!(home.works[0].best_hard_waves, (cleared > 0).then_some(cleared));
    assert!(home.works[0].best_hard_stars.is_none() || cleared > 0);
}

#[sqlx::test]
async fn the_hard_open_setting_lets_a_player_start_hard_without_a_win_but_not_a_guest(pool: PgPool) {
    let (service, work) = prepare(&pool).await;
    let hard = || StartDefenceRequest { figurine_id: work, card_ids: vec![], hard: true, squad_size: None, endless: false, condition: None };
    let user = seed_user(&pool, false).await;
    assert!(service.start_defence_run(user, hard()).await.is_err(), "по умолчанию хард закрыт");
    service
        .save_defence_settings(DefenceSettings { enabled: true, daily_dust_cap: 30, hard_open: true, ..Default::default() })
        .await
        .unwrap();
    assert!(service.defence_home(Some(user)).await.unwrap().hard_open);
    let run = service.start_defence_run(user, hard()).await.expect("хард открыт настройкой");
    assert!(run.hard);
    assert!(service.start_defence_run(seed_user(&pool, true).await, hard()).await.is_err(), "гостю хард закрыт");
}
