use gotiga_server::api;
use gotiga_server::config::Config;
use gotiga_server::db::Repository;
use gotiga_server::logs::AdminLogStore;
use gotiga_server::services::AppService;
use sqlx::PgPool;
use std::path::PathBuf;
use tokio::fs;
use tokio::net::TcpListener;

// Spin up the real router against a test Postgres pool on a random port.
async fn spawn_app(pool: PgPool) -> (String, String, PathBuf) {
    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind random port");
    let port = listener.local_addr().unwrap().port();
    let addr = format!("http://127.0.0.1:{}", port);

    let upload_dir = format!("./test_uploads_{}", uuid::Uuid::new_v4());
    fs::create_dir_all(&upload_dir).await.unwrap();

    let config = Config {
        database_url: "postgres://localhost/ignored".to_string(),
        host: "127.0.0.1".to_string(),
        port,
        admin_api_key: "test-admin-api-key-0123456789".to_string(),
        upload_dir: upload_dir.clone(),
        public_url: format!("http://127.0.0.1:{}", port),
        rust_log: "".to_string(),
        admin_login: "admin".to_string(),
        admin_password: "test-password-123".to_string(),
        dev_open_admin: false,
        cors_allowed_origins: vec![format!("http://127.0.0.1:{}", port)],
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
        admin_log_db_path: format!("/tmp/gotiga-api-logs-{}.sqlite", uuid::Uuid::new_v4()),
        analytics_hash_secret: "test-analytics-secret-0123456789".to_string(),
        auth_pepper: "pepper-for-tests-0123456789".into(),
        google_client_id: None,
        google_client_secret: None,
        apple_client_id: None,
        apple_team_id: None,
        apple_key_id: None,
        apple_private_key: None,
        auth_pepper_old: None,
    };

    let repo = Repository::new(pool);
    let service = AppService::new(repo, config.clone());
    let log_store = AdminLogStore::open(&config.admin_log_db_path)
        .await
        .unwrap();
    let router = api::router(service, config.clone(), log_store);

    // Так же, как поднимает дом (`main.rs`), а не «просто serve».
    //
    // Наблюдательность спрашивает адрес обратившегося через
    // `ConnectInfo<SocketAddr>`, и без него КАЖДЫЙ запрос отвечает 500 —
    // здоровье в том числе. Пять проверок этого файла лежали именно из-за
    // расхождения стенда с домом: проверялся не тот сервер, который работает.
    tokio::spawn(async move {
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<std::net::SocketAddr>(),
        )
        .await
        .unwrap();
    });

    (addr, config.admin_api_key, PathBuf::from(upload_dir))
}


#[sqlx::test]
async fn the_protocol_routes_need_the_admin_key_and_answer_through_http(pool: PgPool) {
    sqlx::migrate!("./migrations/").run(&pool).await.unwrap();
    let (addr, key, upload_dir) = spawn_app(pool).await;
    let client = reqwest::Client::new();
    let base = format!("{addr}/api/v1/admin/battles/defence/protocol");
    let run = uuid::Uuid::new_v4();

    // Без ключа ни одна ручка протокола не отвечает.
    for (method, path) in [
        ("GET", "runs".to_string()),
        ("GET", format!("runs/{run}/report")),
        ("GET", format!("runs/{run}/records")),
        ("GET", format!("runs/{run}/export")),
        ("POST", "batch".to_string()),
        ("POST", "one-by-one".to_string()),
        ("POST", "bot-run".to_string()),
    ] {
        let req = if method == "GET" { client.get(format!("{base}/{path}")) } else { client.post(format!("{base}/{path}")).json(&serde_json::json!({})) };
        let resp = req.send().await.unwrap();
        assert_eq!(resp.status(), reqwest::StatusCode::UNAUTHORIZED, "{method} {path}");
    }

    // С ключом: пустой список, 404 на чужую партию, пакет и проверка по одному отвечают по форме.
    let runs: serde_json::Value = client.get(format!("{base}/runs")).bearer_auth(&key).send().await.unwrap().json().await.unwrap();
    assert_eq!(runs, serde_json::json!([]));
    for path in [format!("runs/{run}/report"), format!("runs/{run}/export")] {
        let resp = client.get(format!("{base}/{path}")).bearer_auth(&key).send().await.unwrap();
        assert_eq!(resp.status(), reqwest::StatusCode::NOT_FOUND, "{path}");
    }
    // Записей у несуществующей партии нет; странный вид записи не ломает запрос и не попадает в запрос к базе.
    let resp = client.get(format!("{base}/runs/{run}/records?kind=x%27%3B%20DROP%20TABLE%20defence_protocol%3B--&limit=999999")).bearer_auth(&key).send().await.unwrap();
    assert!(resp.status().is_success(), "{}", resp.status());
    let page: serde_json::Value = resp.json().await.unwrap();
    assert_eq!(page["items"], serde_json::json!([]));

    let batch: serde_json::Value = client.post(format!("{base}/batch")).bearer_auth(&key).json(&serde_json::json!({ "games": 3, "from": 0 })).send().await.unwrap().json().await.unwrap();
    assert_eq!(batch["games"], 3);
    assert!(batch["records"].as_u64().unwrap() > 10_000);
    assert!(batch["findings"].as_array().unwrap().is_empty(), "{}", batch["findings"]);
    let bot: serde_json::Value = client.post(format!("{base}/bot-run")).bearer_auth(&key).json(&serde_json::json!({ "game": 2 })).send().await.unwrap().json().await.unwrap();
    assert!(bot["analysis"]["waves"].as_array().unwrap().len() >= 3, "{bot}");
    assert!(bot["analysis"]["verdict"]["records"].as_u64().unwrap() > 1000);
    assert!(!bot["analysis"]["cards"].as_array().unwrap().is_empty());
    let each: serde_json::Value = client.post(format!("{base}/one-by-one")).bearer_auth(&key).send().await.unwrap().json().await.unwrap();
    assert_eq!(each["failed"], 0, "{each}");
    assert_eq!(each["items"].as_array().unwrap().len(), 24);

    let _ = fs::remove_dir_all(upload_dir).await;
}
