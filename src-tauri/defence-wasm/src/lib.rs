//! Движок «Обороны работы» для страницы `/battles/defence`.
//!
//! Партия одна на модуль. Страница кладёт строку JSON через `alloc` и
//! `start` (настройка) или `load` (состояние от сервера), затем зовёт `tick`
//! раз в 1/30 секунды игрового времени и читает состояние и события строкой:
//! функция пишет её в общий буфер и возвращает длину, адрес буфера даёт
//! `out_ptr`. События копятся между чтениями: страница делает несколько шагов
//! за кадр и читает их один раз. Пока волна идёт, модуль пишет запись нажатий
//! (`log_json`): её страница отправляет серверу в конце волны.

use std::cell::RefCell;

use defence_core::replay::Recorder;
use defence_core::{Command, Event, Input, Phase, Setup, State};

#[derive(Default)]
struct Game {
    state: Option<State>,
    events: Vec<Event>,
    recorder: Recorder,
    /// Отпечаток состояния каждую секунду волны, если у партии включён протокол боя.
    digests: Vec<u64>,
    out: Vec<u8>,
}

thread_local! {
    static GAME: RefCell<Game> = RefCell::new(Game::default());
}

fn write_out(g: &mut Game, text: String) -> usize {
    g.out = text.into_bytes();
    g.out.len()
}

/// Строка, которую страница положила через `alloc`.
///
/// # Safety
/// `ptr` и `len` — ровно то, что вернул `alloc` и что страница туда записала.
unsafe fn take(ptr: *mut u8, len: usize) -> Vec<u8> {
    unsafe { Vec::from_raw_parts(ptr, len, len) }
}

/// Память под строку от страницы; освобождает функция, которой её передали.
#[unsafe(no_mangle)]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    let mut buf = Vec::<u8>::with_capacity(len);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr
}

/// Новая партия по настройке (`Setup` в JSON). 1 — начата, 0 — настройка не
/// прочиталась.
///
/// # Safety
/// `ptr` и `len` — ровно то, что вернул `alloc` и что страница туда записала.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn start(ptr: *mut u8, len: usize) -> i32 {
    let bytes = unsafe { take(ptr, len) };
    let Ok(setup) = serde_json::from_slice::<Setup>(&bytes) else {
        return 0;
    };
    GAME.with_borrow_mut(|g| {
        g.state = Some(defence_core::new_game(&setup));
        g.events.clear();
        g.recorder = Recorder::default();
    });
    1
}

/// Взять состояние партии, присланное сервером (`State` в JSON). 1 — взято.
///
/// # Safety
/// `ptr` и `len` — ровно то, что вернул `alloc` и что страница туда записала.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn load(ptr: *mut u8, len: usize) -> i32 {
    let bytes = unsafe { take(ptr, len) };
    let Ok(state) = serde_json::from_slice::<State>(&bytes) else {
        return 0;
    };
    GAME.with_borrow_mut(|g| {
        g.state = Some(state);
        g.events.clear();
        g.recorder = Recorder::default();
    });
    1
}

/// Начать следующую волну; запись нажатий начинается заново.
#[unsafe(no_mangle)]
pub extern "C" fn begin() {
    GAME.with_borrow_mut(|g| {
        if let Some(s) = g.state.take() {
            let (next, ev) = defence_core::begin_wave(s);
            g.state = Some(next);
            g.events.extend(ev);
            g.recorder = Recorder::default();
            g.digests.clear();
        }
    });
}

/// Команда между волнами (`Command` в JSON). Возвращает длину ответа:
/// `"ok"` или слово отказа в кавычках.
///
/// # Safety
/// `ptr` и `len` — ровно то, что вернул `alloc` и что страница туда записала.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn command(ptr: *mut u8, len: usize) -> usize {
    let bytes = unsafe { take(ptr, len) };
    GAME.with_borrow_mut(|g| {
        let Ok(cmd) = serde_json::from_slice::<Command>(&bytes) else {
            return write_out(g, "\"badCommand\"".to_owned());
        };
        let Some(s) = g.state.take() else { return write_out(g, "\"noGame\"".to_owned()) };
        let answer = match defence_core::command(s.clone(), &cmd) {
            Ok((next, ev)) => {
                g.state = Some(next);
                g.events.extend(ev);
                "ok".to_owned()
            }
            Err(why) => {
                g.state = Some(s);
                why.to_owned()
            }
        };
        write_out(g, serde_json::to_string(&answer).unwrap_or_default())
    })
}

/// Один шаг. `auto` не ноль — способности срабатывают сами по точке мыши.
/// Возвращает номер фазы после шага: 0 — между волнами, 1 — волна идёт,
/// 2 — выиграна, 3 — проиграна, -1 — партии нет.
#[unsafe(no_mangle)]
pub extern "C" fn tick(held: u32, pressed: u32, aim_x: i32, aim_y: i32, auto: u32, drop: u32) -> i32 {
    GAME.with_borrow_mut(|g| {
        let Some(s) = g.state.take() else { return -1 };
        let input = Input { held: held as u8, pressed: pressed as u8, aim_x, aim_y, auto: auto != 0, drop: drop as u8 };
        if s.phase == Phase::Fighting {
            g.recorder.note(s.tick + 1, &input);
        }
        let (next, ev) = defence_core::step(s, &input);
        let phase = next.phase as i32;
        // Протокол боя: тот же отпечаток раз в секунду, что считает сервер при переигровке.
        if next.trace && phase == Phase::Fighting as i32 && next.tick.is_multiple_of(defence_core::protocol::SNAPSHOT_EVERY) {
            g.digests.push(defence_core::protocol::digest(&next));
        }
        g.state = Some(next);
        g.events.extend(ev);
        phase
    })
}

/// Состояние без чисел `balance` (`defence_core::light`): страница читает его
/// каждый кадр.
#[unsafe(no_mangle)]
pub extern "C" fn state_json() -> usize {
    GAME.with_borrow_mut(|g| {
        let text = g.state.as_ref().map_or_else(
            || "null".to_owned(),
            |s| defence_core::light(|| serde_json::to_string(s).unwrap_or_default()),
        );
        write_out(g, text)
    })
}

/// События с прошлого чтения; чтение их очищает.
#[unsafe(no_mangle)]
pub extern "C" fn events_json() -> usize {
    GAME.with_borrow_mut(|g| {
        let ev = std::mem::take(&mut g.events);
        let text = serde_json::to_string(&ev).unwrap_or_else(|_| "[]".to_owned());
        write_out(g, text)
    })
}

/// Отпечатки состояния по секундам волны (десятичные строки): пусто, пока протокол боя выключен.
#[unsafe(no_mangle)]
pub extern "C" fn digests_json() -> usize {
    GAME.with_borrow_mut(|g| {
        let list: Vec<String> = g.digests.iter().map(u64::to_string).collect();
        let text = serde_json::to_string(&list).unwrap_or_else(|_| "[]".to_owned());
        write_out(g, text)
    })
}

/// Запись нажатий идущей или только что кончившейся волны.
#[unsafe(no_mangle)]
pub extern "C" fn log_json() -> usize {
    GAME.with_borrow_mut(|g| {
        let text = serde_json::to_string(&g.recorder.log).unwrap_or_else(|_| "{}".to_owned());
        write_out(g, text)
    })
}

/// Кто выйдет в волне `wave` (с нуля) и откуда.
#[unsafe(no_mangle)]
pub extern "C" fn preview_json(wave: u32) -> usize {
    GAME.with_borrow_mut(|g| {
        let groups = g.state.as_ref().map(|s| defence_core::preview(s, wave as u8)).unwrap_or_default();
        let text = serde_json::to_string(&groups).unwrap_or_else(|_| "[]".to_owned());
        write_out(g, text)
    })
}

/// Цены «Магазина» и услуг, пороги ступеней дерева (`shop::catalog`) по числам
/// идущей партии.
#[unsafe(no_mangle)]
pub extern "C" fn catalog_json() -> usize {
    GAME.with_borrow_mut(|g| {
        let balance = g.state.as_ref().map(|s| s.balance.clone()).unwrap_or_default();
        let text = serde_json::to_string(&defence_core::shop::catalog(&balance)).unwrap_or_else(|_| "{}".to_owned());
        write_out(g, text)
    })
}

/// Улучшения версии 3, которые карта `slot` может взять сейчас: для свободного очка.
#[unsafe(no_mangle)]
pub extern "C" fn upgrades_open_json(slot: u32) -> usize {
    GAME.with_borrow_mut(|g| {
        let open = g.state.as_ref().map(|s| defence_core::upgrades_open(s, slot as usize)).unwrap_or_default();
        let text = serde_json::to_string(&open).unwrap_or_else(|_| "[]".to_owned());
        write_out(g, text)
    })
}

/// Можно ли сейчас поставить землю на клетку (1 — да).
#[unsafe(no_mangle)]
pub extern "C" fn can_place(cx: i32, cy: i32) -> i32 {
    GAME.with_borrow(|g| g.state.as_ref().is_some_and(|s| defence_core::can_place(s, cx, cy)) as i32)
}

/// Урон оружия для карты `slot`: за удар, ударов за выстрел, шагов между выстрелами, в секунду (`weapons::numbers`).
#[unsafe(no_mangle)]
pub extern "C" fn weapon_numbers_json(slot: u32) -> usize {
    GAME.with_borrow_mut(|g| {
        let numbers = g.state.as_ref().map(|s| defence_core::weapons::numbers(s, slot as u8)).unwrap_or_default();
        let text = serde_json::to_string(&numbers).unwrap_or_else(|_| "{}".to_owned());
        write_out(g, text)
    })
}

/// Сколько пыли даст продажа оружия `index` у карты `slot` (только для показа цены на кнопке).
#[unsafe(no_mangle)]
pub extern "C" fn weapon_value(slot: u32, index: u32) -> i32 {
    GAME.with_borrow(|g| g.state.as_ref().map_or(0, |s| defence_core::weapons::sell_value(s, slot as u8, index as u8)))
}

#[unsafe(no_mangle)]
pub extern "C" fn out_ptr() -> *const u8 {
    GAME.with_borrow(|g| g.out.as_ptr())
}

/// Сколько шагов в секунде: страница не держит второе число.
#[unsafe(no_mangle)]
pub extern "C" fn steps_per_second() -> u32 {
    defence_core::STEPS_PER_SECOND
}
