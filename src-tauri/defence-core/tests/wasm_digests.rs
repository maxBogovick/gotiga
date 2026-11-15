//! Отпечатки состояния, по которым страница и сервер сверяют волну (`protocol::digest`),
//! зафиксированы в файле `tests/unit/fixtures/defence-digests.json`. Тот же файл читает
//! `tests/unit/wasmDigest.test.ts`: он играет ту же партию в `defence.wasm` и сравнивает.
//! Так видно, что модуль в репозитории не устарел (после правки движка обязателен
//! `npm run build:defence`) и что браузерная и серверная сборки считают одно и то же.
//!
//! Файл обновляется только осознанно: `UPDATE_FIXTURE=1 cargo test --test wasm_digests`.

mod common;
use common::setup;
use defence_core::protocol::{digest, SNAPSHOT_EVERY};
use defence_core::*;

const STEPS: u32 = 240;
const FIXTURE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tests/unit/fixtures/defence-digests.json");

/// Партия страницы: движок в том же порядке вызовов, что у модуля (`start`, `begin`, `tick`).
fn play() -> (String, Vec<String>) {
    let mut s = setup(21, 3, 2, false);
    s.trace = true;
    let text = serde_json::to_string(&s).expect("настройка");
    let mut state = new_game(&s);
    state = begin_wave(state).0;
    let input = Input { held: 0, pressed: 0, aim_x: CENTER_X, aim_y: CENTER_Y, auto: true, drop: 0 };
    let mut out = Vec::new();
    for _ in 0..STEPS {
        state = step(state, &input).0;
        if state.phase == Phase::Fighting && state.tick.is_multiple_of(SNAPSHOT_EVERY) {
            out.push(digest(&state).to_string());
        }
    }
    (text, out)
}

#[test]
fn the_fixture_for_the_wasm_module_is_current() {
    let (setup_text, digests) = play();
    assert_eq!(digests.len() as u32, STEPS / SNAPSHOT_EVERY, "волна закончилась раньше времени");
    let now = serde_json::json!({ "steps": STEPS, "setup": setup_text, "digests": digests });
    if std::env::var("UPDATE_FIXTURE").is_ok() {
        std::fs::write(FIXTURE, serde_json::to_string_pretty(&now).unwrap() + "\n").expect("запись файла");
        return;
    }
    let saved: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(FIXTURE).expect("файл отпечатков есть")).expect("файл читается");
    assert_eq!(saved, now, "отпечатки изменились: если игру правили намеренно, обновить файл (UPDATE_FIXTURE=1) и пересобрать модуль (npm run build:defence)");
}
