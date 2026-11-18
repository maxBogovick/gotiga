//! «Оборона работы» вместе, сквозная проверка: настоящий маршрутизатор на случайном порту, настоящие
//! WebSocket-соединения двух игроков, база с миграциями. Хаб проверен отдельно (`src/coop.rs`); здесь стык:
//! вход и пароль через HTTP, первое сообщение с ключом, снимки, команды, итог партии, награды и рубильник.
//! Требует `DATABASE_URL` и права CREATE DATABASE (`#[sqlx::test]`).

use futures_util::{SinkExt, StreamExt};
use gotiga_server::api;
use gotiga_server::config::Config;
use gotiga_server::db::Repository;
use gotiga_server::defence::*;
use gotiga_server::logs::AdminLogStore;
use gotiga_server::models::SaveBattleCardRequest;
use gotiga_server::services::AppService;
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio_tungstenite::tungstenite::Message;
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
        .save_defence_settings(DefenceSettings { enabled: true, coop_enabled: true, daily_dust_cap: 30, ..Default::default() })
        .await
        .unwrap();
    (service, work)
}


type Ws = tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

/// Вошедший игрок: запись в `users` и сессия; ключ — токен, в базе лежит его SHA-256.
async fn player(pool: &PgPool, guest: bool) -> (Uuid, String) {
    use sha2::{Digest, Sha256};
    let id: Uuid = sqlx::query_scalar("INSERT INTO users (email, display_name, visual_password_hash, is_guest) VALUES ($1, 'Игрок', 'x', $2) RETURNING id")
        .bind(format!("coop-{}@example.test", Uuid::new_v4()))
        .bind(guest)
        .fetch_one(pool)
        .await
        .unwrap();
    let token = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO user_sessions (user_id, token, expires_at) VALUES ($1, $2, NOW() + INTERVAL '1 day')")
        .bind(id)
        .bind(hex::encode(Sha256::digest(token.as_bytes())))
        .execute(pool)
        .await
        .unwrap();
    (id, token)
}

struct App {
    base: String,
    ws: String,
    service: AppService,
}

async fn spawn_app(pool: &PgPool) -> (App, Uuid) {
    let (service, work) = prepare(pool).await;
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut cfg = config();
    cfg.port = port;
    let router = api::router(service.clone(), cfg.clone(), AdminLogStore::open(&cfg.admin_log_db_path).await.unwrap());
    tokio::spawn(async move {
        axum::serve(listener, router.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap();
    });
    service.start_coop();
    (App { base: format!("http://127.0.0.1:{port}/api/v1"), ws: format!("ws://127.0.0.1:{port}/api/v1"), service }, work)
}

async fn post(app: &App, token: &str, path: &str, body: serde_json::Value) -> (u16, serde_json::Value) {
    let r = reqwest::Client::new().post(format!("{}{path}", app.base)).bearer_auth(token).json(&body).send().await.unwrap();
    let status = r.status().as_u16();
    (status, r.json().await.unwrap_or_default())
}

async fn connect(app: &App, room: &str, token: &str) -> Ws {
    let (mut ws, _) = tokio_tungstenite::connect_async(format!("{}/battles/defence/coop/{room}/ws", app.ws)).await.expect("соединение");
    ws.send(Message::Text(serde_json::json!({ "t": "hello", "token": token }).to_string())).await.unwrap();
    ws
}

/// Следующее сообщение указанного вида (остальные пропускаются), не дольше `secs`.
async fn next_of(ws: &mut Ws, kind: &str, secs: u64) -> Option<serde_json::Value> {
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(secs);
    loop {
        let left = deadline.saturating_duration_since(tokio::time::Instant::now());
        let m = tokio::time::timeout(left, ws.next()).await.ok()??.ok()?;
        if let Message::Text(t) = m {
            let v: serde_json::Value = serde_json::from_str(&t).ok()?;
            if v["t"] == kind {
                return Some(v);
            }
        }
    }
}

async fn say(ws: &mut Ws, v: serde_json::Value) {
    ws.send(Message::Text(v.to_string())).await.unwrap();
}

#[sqlx::test]
async fn coop_is_off_until_the_switch_is_on(pool: PgPool) {
    sqlx::migrate!("./migrations/").run(&pool).await.unwrap();
    let (app, work) = spawn_app(&pool).await;
    let (_, token) = player(&pool, false).await;
    app.service.save_defence_settings(DefenceSettings { enabled: true, coop_enabled: false, ..Default::default() }).await.unwrap();
    let (code, _) = post(&app, &token, "/battles/defence/coop", serde_json::json!({ "figurineId": work })).await;
    assert_eq!(code, 400, "совместная партия создалась при выключенном рубильнике");
    // Без входа — отказ.
    let r = reqwest::get(format!("{}/battles/defence/coop", app.base)).await.unwrap();
    assert_eq!(r.status().as_u16(), 401);
}

#[sqlx::test]
async fn two_players_play_a_coop_game_over_real_sockets(pool: PgPool) {
    sqlx::migrate!("./migrations/").run(&pool).await.unwrap();
    let (app, work) = spawn_app(&pool).await;
    let ((a_id, a), (b_id, b), (_c_id, c)) = (player(&pool, false).await, player(&pool, false).await, player(&pool, false).await);

    // Создание с паролем; вход без пароля и с чужим отказывает; список виден вошедшему.
    let (code, made) = post(&app, &a, "/battles/defence/coop", serde_json::json!({ "figurineId": work, "password": "секрет" })).await;
    assert_eq!(code, 200, "{made}");
    let (room, invite) = (made["id"].as_str().unwrap().to_string(), made["code"].as_str().unwrap().to_string());
    let (code, err) = post(&app, &b, &format!("/battles/defence/coop/{invite}/join"), serde_json::json!({})).await;
    assert_eq!(code, 400);
    assert!(err.to_string().contains("coopBadPassword"), "{err}");

    // Организатор подключился — партия видна в списке; второй входит с паролем.
    let mut wa = connect(&app, &room, &a).await;
    let lobby = next_of(&mut wa, "lobby", 5).await.expect("нет описания партии");
    assert_eq!(lobby["phase"], "lobby");
    let listed: Vec<serde_json::Value> = reqwest::Client::new().get(format!("{}/battles/defence/coop", app.base)).bearer_auth(&b).send().await.unwrap().json().await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0]["locked"], true);
    assert!(listed[0].get("password").is_none() && !listed[0].to_string().contains("секрет"));
    let (code, _) = post(&app, &b, &format!("/battles/defence/coop/{invite}/join"), serde_json::json!({ "password": "секрет" })).await;
    assert_eq!(code, 200);
    let mut wb = connect(&app, &room, &b).await;

    // Ключ в соединение не подходит чужой; зритель смотрит с паролем.
    let (mut bad, _) = tokio_tungstenite::connect_async(format!("{}/battles/defence/coop/{room}/ws", app.ws)).await.unwrap();
    bad.send(Message::Text(serde_json::json!({ "t": "hello", "token": "не тот" }).to_string())).await.unwrap();
    assert!(next_of(&mut bad, "err", 5).await.is_some_and(|v| v["why"] == "unauthorized"));
    let (mut spy, _) = tokio_tungstenite::connect_async(format!("{}/battles/defence/coop/{room}/watch", app.ws)).await.unwrap();
    spy.send(Message::Text(serde_json::json!({ "t": "hello", "token": c }).to_string())).await.unwrap();
    assert!(next_of(&mut spy, "err", 5).await.is_some_and(|v| v["why"] == "coopBadPassword"), "зритель вошёл без пароля");
    let (mut spy, _) = tokio_tungstenite::connect_async(format!("{}/battles/defence/coop/{room}/watch", app.ws)).await.unwrap();
    spy.send(Message::Text(serde_json::json!({ "t": "hello", "token": c, "password": "секрет" }).to_string())).await.unwrap();
    assert!(next_of(&mut spy, "lobby", 5).await.is_some(), "зритель с паролем не вошёл");

    // Готовность, начало, волна.
    say(&mut wa, serde_json::json!({ "t": "ready", "seat": 0, "ready": true })).await;
    say(&mut wb, serde_json::json!({ "t": "ready", "seat": 1, "ready": true })).await;
    say(&mut wb, serde_json::json!({ "t": "start" })).await;
    assert!(next_of(&mut wb, "err", 5).await.is_some_and(|v| v["why"] == "notOrganizer"));
    say(&mut wa, serde_json::json!({ "t": "start" })).await;
    let frame = next_of(&mut wa, "frame", 5).await.expect("после начала нет кадра");
    assert_eq!(frame["state"]["players"].as_array().map(Vec::len), Some(2));
    say(&mut wa, serde_json::json!({ "t": "nextWave" })).await;
    let moving = next_of(&mut wb, "frame", 5).await.expect("в бою нет кадров");
    let t0 = moving["tick"].as_u64().unwrap();
    let later = next_of(&mut wb, "frame", 5).await.unwrap();
    for _ in 0..30 {
        let _ = next_of(&mut wb, "frame", 5).await;
    }
    let much_later = next_of(&mut wb, "frame", 5).await.unwrap();
    assert!(later["tick"].as_u64().unwrap() >= t0 && much_later["tick"].as_u64().unwrap() > t0 + 20, "игра не идёт сама");
    // Зритель видит те же кадры.
    assert!(next_of(&mut spy, "frame", 5).await.is_some());
    // Зритель управлять не может: любое сообщение закрывает его соединение.
    spy.send(Message::Text(serde_json::json!({ "t": "nextWave" }).to_string())).await.unwrap();

    // Сдаться вдвоём: итог партии приходит, игроки получают награды (пыль у них нулевая — запись всё равно одна).
    say(&mut wa, serde_json::json!({ "t": "vote", "kind": "giveUp", "yes": true })).await;
    say(&mut wb, serde_json::json!({ "t": "vote", "kind": "giveUp", "yes": true })).await;
    let ended = loop {
        let Some(f) = next_of(&mut wa, "lobby", 10).await else { panic!("партия не кончилась после сдачи") };
        if f["phase"] == "lost" {
            break f;
        }
    };
    assert_eq!(ended["phase"], "lost");
    // Рекорд совместной партии записан обоим вошедшим.
    let mut bests = 0;
    for _ in 0..40 {
        bests = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM defence_coop_bests WHERE user_id = ANY($1)").bind(vec![a_id, b_id]).fetch_one(&pool).await.unwrap();
        if bests == 2 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(bests, 2, "рекорд совместной партии не записан");
    let finished: bool = sqlx::query_scalar("SELECT finished FROM defence_coop_rooms WHERE id = $1::uuid").bind(&room).fetch_one(&pool).await.unwrap_or(false);
    let _ = finished;
}

#[sqlx::test]
async fn a_room_between_waves_survives_a_restart(pool: PgPool) {
    sqlx::migrate!("./migrations/").run(&pool).await.unwrap();
    let (app, work) = spawn_app(&pool).await;
    let ((a_id, a), (b_id, b)) = (player(&pool, false).await, player(&pool, false).await);
    let (_, made) = post(&app, &a, "/battles/defence/coop", serde_json::json!({ "figurineId": work })).await;
    let (room, invite) = (made["id"].as_str().unwrap().to_string(), made["code"].as_str().unwrap().to_string());
    let mut wa = connect(&app, &room, &a).await;
    let _ = next_of(&mut wa, "lobby", 5).await;
    post(&app, &b, &format!("/battles/defence/coop/{invite}/join"), serde_json::json!({})).await;
    let mut wb = connect(&app, &room, &b).await;
    let _ = next_of(&mut wb, "lobby", 5).await.expect("второй игрок не вошёл");
    say(&mut wa, serde_json::json!({ "t": "ready", "seat": 0, "ready": true })).await;
    say(&mut wb, serde_json::json!({ "t": "ready", "seat": 1, "ready": true })).await;
    // Ждём, пока сервер учтёт готовность обоих, и только потом начинаем.
    loop {
        let l = next_of(&mut wa, "lobby", 5).await.expect("готовность не дошла");
        if l["seats"].as_array().is_some_and(|s| s.len() == 2 && s.iter().all(|x| x["ready"] == true)) {
            break;
        }
    }
    say(&mut wa, serde_json::json!({ "t": "start" })).await;
    let _ = next_of(&mut wa, "frame", 5).await.expect("нет кадра");
    // Партия записана между волнами.
    let mut saved = 0;
    for _ in 0..40 {
        saved = sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM defence_coop_rooms WHERE id = $1::uuid AND NOT finished").bind(&room).fetch_one(&pool).await.unwrap();
        if saved == 1 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }
    assert_eq!(saved, 1, "партия не записана в базу");
    // «Перезапуск»: новая служба на той же базе поднимает партию; те же игроки входят на свои места.
    drop((wa, wb));
    let (app2, _) = {
        let service = AppService::new(Repository::new(pool.clone()), config());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut cfg = config();
        cfg.port = port;
        let router = api::router(service.clone(), cfg.clone(), AdminLogStore::open(&cfg.admin_log_db_path).await.unwrap());
        tokio::spawn(async move {
            axum::serve(listener, router.into_make_service_with_connect_info::<std::net::SocketAddr>()).await.unwrap();
        });
        service.start_coop();
        (App { base: format!("http://127.0.0.1:{port}/api/v1"), ws: format!("ws://127.0.0.1:{port}/api/v1"), service }, ())
    };
    let mut ok = false;
    for _ in 0..30 {
        let mut w = connect(&app2, &room, &b).await;
        if let Some(l) = next_of(&mut w, "lobby", 3).await {
            assert_eq!(l["phase"], "playing");
            assert_eq!(l["seats"].as_array().map(Vec::len), Some(2));
            ok = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    assert!(ok, "партия не поднялась после перезапуска");
    let _ = (a_id, b_id, &app2.service);
}

async fn wallet(pool: &PgPool, user: Uuid) -> i64 {
    sqlx::query_scalar::<_, Option<i64>>("SELECT SUM(amount)::bigint FROM battle_wallet_entries WHERE user_id = $1 AND currency = 'dust'")
        .bind(user)
        .fetch_one(pool)
        .await
        .unwrap()
        .unwrap_or(0)
}

/// Награды за выигранную совместную партию: пыль под суточным пределом, победа (открывает хард и печать),
/// рекорд; гостю и второму месту на экране — ничего; повтор итога ничего не добавляет.
#[sqlx::test]
async fn a_won_coop_game_pays_dust_unlocks_and_records(pool: PgPool) {
    use gotiga_server::coop::{EndReport, EndSeat};
    sqlx::migrate!("./migrations/").run(&pool).await.unwrap();
    let (service, work) = prepare(&pool).await;
    let ((a_id, _), (g_id, _)) = (player(&pool, false).await, player(&pool, true).await);
    let seat = |user: Uuid, guest: bool, local: bool| EndSeat { user, guest, local, card_slug: "rubaka".into(), card_id: None, dust_left: 100, connected: true };
    let report = EndReport {
        room: Uuid::new_v4(),
        figurine_id: work,
        hard: false,
        won: true,
        gave_up: false,
        cleared: 10,
        stars: 21,
        seats: vec![seat(a_id, false, false), seat(g_id, true, false), seat(a_id, false, true)],
    };
    service.coop_pay(&report).await.unwrap();
    // Пыль: 60 % от 100 = 60, но предел суток 30.
    assert_eq!(wallet(&pool, a_id).await, 30);
    assert_eq!(wallet(&pool, g_id).await, 0, "гость получил пыль");
    let wins: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM defence_wins WHERE user_id = $1 AND figurine_id = $2 AND NOT hard").bind(a_id).bind(work).fetch_one(&pool).await.unwrap();
    assert_eq!(wins, 1, "победа не записана");
    let seals: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM defence_unlocks WHERE user_id = $1").bind(a_id).fetch_one(&pool).await.unwrap();
    assert_eq!(seals, 1, "печать за первую победу не открыта");
    let best: (i16, i16) = sqlx::query_as("SELECT stars, waves FROM defence_coop_bests WHERE user_id = $1 AND figurine_id = $2 AND NOT hard").bind(a_id).bind(work).fetch_one(&pool).await.unwrap();
    assert_eq!(best, (21, 10));
    // Повтор итога той же партии: ни пыли, ни второй печати.
    service.coop_pay(&report).await.unwrap();
    assert_eq!(wallet(&pool, a_id).await, 30, "повтор итога дал пыль второй раз");
    let seals: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM defence_unlocks WHERE user_id = $1").bind(a_id).fetch_one(&pool).await.unwrap();
    assert_eq!(seals, 1);
}
