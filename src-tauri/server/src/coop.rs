//! «Оборона работы» вместе: партии нескольких игроков в памяти сервера
//! (`TASKS-DEFENCE-MULTIPLAYER.md`, этап D).
//!
//! Сервер сам гоняет движок (`defence_core::step_coop`, 30 шагов в секунду): клиенты шлют
//! только ввод и команды, а рисуют снимки состояния. Правил боя здесь нет — только места,
//! организатор, голосование, отвал и рассылка. Модуль не знает базы: карты и работу ему
//! даёт сервисный слой (`services/defence_coop.rs`), он же получает итог партии.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use defence_core::{Command, Input, Member, Phase, Setup, State};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;
use uuid::Uuid;

/// Мест в партии не больше трёх.
pub const SEATS_MAX: usize = 3;
/// Шагов движка между рассылками снимка: 2 — 15 снимков в секунду.
const FRAME_EVERY: u64 = 2;
/// Сколько ждёт голосование.
const VOTE_SECONDS: u64 = 20;
/// Сколько все ждут вернувшегося игрока.
const GRACE_SECONDS: u64 = 60;
/// Сколько партия живёт без людей: ожидание и бой.
const IDLE_LOBBY: Duration = Duration::from_secs(600);
const IDLE_PLAYING: Duration = Duration::from_secs(120);
/// Без действий организатора между волнами столько секунд — организатором становится следующий.
const ORGANIZER_IDLE: Duration = Duration::from_secs(300);
/// Предел сообщений одного соединения за секунду.
const MSG_PER_SECOND: u32 = 120;
/// Сколько ждут игроков после перезапуска сервера.
const RESTORE_GRACE: Duration = Duration::from_secs(480);
/// Зрителей на партию не больше.
const SPECTATORS_MAX: usize = 10;
/// Через сколько шагов идёт полный кадр.
const FULL_EVERY: u64 = 90;

/// Что нужно знать о партии до первого игрока: работа и числа режима (без отряда и зерна).
#[derive(Clone, Serialize, Deserialize)]
pub struct RoomSpec {
    pub figurine_id: Uuid,
    pub work_slug: String,
    pub hard: bool,
    pub base: Setup,
}

/// Игрок, садящийся на место.
#[derive(Clone, Serialize, Deserialize)]
pub struct Sitter {
    pub user: Uuid,
    pub name: String,
    pub guest: bool,
    pub member: Member,
    pub card_slug: String,
    /// Своя карта игрока (опыт идёт ей); у выданной и гостевой — `None`.
    pub card_id: Option<Uuid>,
    /// Второе место на том же экране без своей учётной записи.
    pub local: bool,
}

struct Seat {
    sitter: Sitter,
    conn: Option<u64>,
    ready: bool,
    /// Игрок ушёл из партии насовсем: карту ведёт помощник, а сам он снова может сесть в другую партию.
    left: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VoteKind {
    Pause,
    GiveUp,
}

struct Vote {
    kind: VoteKind,
    yes: HashSet<Uuid>,
    started: Instant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoomPhase {
    Lobby,
    Playing,
    Ended { won: bool },
}

/// Итог партии: по нему сервис начисляет награды.
#[derive(Clone, Debug)]
pub struct EndReport {
    pub room: Uuid,
    pub figurine_id: Uuid,
    pub hard: bool,
    pub won: bool,
    pub gave_up: bool,
    pub cleared: u8,
    pub stars: i16,
    pub seats: Vec<EndSeat>,
}

#[derive(Clone, Debug)]
pub struct EndSeat {
    pub user: Uuid,
    pub guest: bool,
    pub local: bool,
    pub card_slug: String,
    pub card_id: Option<Uuid>,
    pub dust_left: i32,
    pub connected: bool,
}

struct Room {
    id: Uuid,
    code: String,
    salt: String,
    pw_hash: Option<String>,
    spec: RoomSpec,
    seats: Vec<Seat>,
    organizer: usize,
    phase: RoomPhase,
    state: Option<State>,
    inputs: [Input; SEATS_MAX],
    pressed: [u8; SEATS_MAX],
    /// Клавиша сброса оружия, нажатая между шагами (одноразово, как `pressed`): 0 — нет, 1 — последнее, 2+ — слот.
    drop: [u8; SEATS_MAX],
    vote: Option<Vote>,
    paused: Option<Pause>,
    tick: u64,
    /// События шагов между рассылками снимка.
    pending: Vec<defence_core::Event>,
    tx: broadcast::Sender<Arc<str>>,
    last_human: Instant,
    last_organizer_action: Instant,
    gave_up: bool,
    reported: bool,
    closed: bool,
    next_conn: u64,
    conn_rate: HashMap<u64, (Instant, u32)>,
    spectators: usize,
    /// Что клиентам уже отправлено по верхним ключам состояния и когда был полный кадр.
    sent: HashMap<String, String>,
    last_full: u64,
    /// Когда последний раз писали в базу и ждёт ли запись после команд: частые команды не дают поток записей.
    last_save: Instant,
    save_due: bool,
}

struct Pause {
    until: Option<Instant>,
    reason: &'static str,
}

/// Что рассылается и что просят клиенты.
#[derive(Debug, Deserialize)]
#[serde(tag = "t", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ClientMsg {
    Input {
        seat: u8,
        held: u8,
        pressed: u8,
        aim_x: i32,
        aim_y: i32,
        auto: bool,
        #[serde(default)]
        drop: u8,
    },
    Cmd { seat: u8, cmd: Command },
    Ready { seat: u8, ready: bool },
    Start,
    NextWave,
    Vote { kind: VoteKind, yes: bool },
    Resume,
    Leave,
    Ping,
}

/// Отказ с коротким словом для страницы.
pub type Refusal = &'static str;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RoomSummary {
    pub id: Uuid,
    pub work: String,
    pub hard: bool,
    pub taken: usize,
    pub seats: usize,
    pub locked: bool,
    pub organizer: String,
}

/// Что хаб сообщает наружу: партию надо сохранить (между волнами и после команд) или она кончилась.
pub enum CoopEvent {
    Save(Box<SavedRoom>),
    End(EndReport),
}

/// Партия для базы: по ней хаб восстанавливает её после перезапуска сервера. Сохраняется только между
/// волнами: идущая волна при перезапуске начинается заново с того же состояния.
#[derive(Clone, Serialize, Deserialize)]
pub struct SavedRoom {
    pub id: Uuid,
    pub code: String,
    pub salt: String,
    pub pw_hash: Option<String>,
    pub spec: RoomSpec,
    pub seats: Vec<(Sitter, bool)>,
    pub organizer: usize,
    pub state: State,
}

#[derive(Clone)]
pub struct Hub {
    inner: Arc<Mutex<HubInner>>,
    on_event: Arc<dyn Fn(CoopEvent) + Send + Sync>,
}

struct HubInner {
    rooms: HashMap<Uuid, Room>,
    max_rooms: usize,
    /// Партий, созданных человеком и ещё не закрытых.
    by_host: HashMap<Uuid, usize>,
}

fn code() -> String {
    const ABC: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
    let n = Uuid::new_v4().as_u128();
    (0..6).map(|i| ABC[((n >> (i * 5)) & 31) as usize] as char).collect()
}

fn hash_pw(salt: &str, pw: &str) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(format!("{salt}:{pw}").as_bytes()))
}

impl Hub {
    pub fn new(max_rooms: usize, on_event: impl Fn(CoopEvent) + Send + Sync + 'static) -> Hub {
        Hub { inner: Arc::new(Mutex::new(HubInner { rooms: HashMap::new(), max_rooms, by_host: HashMap::new() })), on_event: Arc::new(on_event) }
    }

    /// Замок хаба. Паника в одной партии не должна убивать остальные: отравленный замок берём как есть.
    fn lock(&self) -> std::sync::MutexGuard<'_, HubInner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn emit_save(&self, room: &Room) {
        if room.closed || !matches!(room.phase, RoomPhase::Playing) {
            return;
        }
        let Some(state) = room.state.clone() else { return };
        if state.phase != Phase::Ready {
            return;
        }
        (self.on_event)(CoopEvent::Save(Box::new(SavedRoom {
            id: room.id,
            code: room.code.clone(),
            salt: room.salt.clone(),
            pw_hash: room.pw_hash.clone(),
            spec: room.spec.clone(),
            seats: room.seats.iter().map(|s| (s.sitter.clone(), s.ready)).collect(),
            organizer: room.organizer,
            state,
        })));
    }

    /// Поднять партию из базы после перезапуска: все места без связи, игра между волнами.
    pub fn restore(&self, saved: SavedRoom) {
        let mut g = self.lock();
        if g.rooms.contains_key(&saved.id) {
            return;
        }
        let (tx, _) = broadcast::channel(64);
        let mut state = saved.state;
        for i in 0..saved.seats.len() {
            defence_core::coop::set_connected(&mut state, i, false);
        }
        let now = Instant::now();
        let room = Room {
            id: saved.id,
            code: saved.code,
            salt: saved.salt,
            pw_hash: saved.pw_hash,
            spec: saved.spec,
            seats: saved.seats.into_iter().map(|(sitter, ready)| Seat { sitter, conn: None, ready, left: false }).collect(),
            organizer: saved.organizer,
            phase: RoomPhase::Playing,
            state: Some(state),
            inputs: Default::default(),
            pressed: [0; SEATS_MAX],
            drop: [0; SEATS_MAX],
            vote: None,
            paused: None,
            tick: 0,
            pending: Vec::new(),
            tx,
            // После перезапуска игрокам дают время вернуться.
            last_human: now + RESTORE_GRACE,
            last_organizer_action: now,
            gave_up: false,
            reported: false,
            closed: false,
            next_conn: 1,
            conn_rate: HashMap::new(),
            spectators: 0,
            sent: HashMap::new(),
            last_full: 0,
            last_save: Instant::now(),
            save_due: false,
        };
        let id = room.id;
        g.rooms.insert(id, room);
        drop(g);
        self.spawn_loop(id);
    }

    pub fn set_max_rooms(&self, n: usize) {
        self.lock().max_rooms = n;
    }

    /// Создать партию: создатель садится на первое место и становится организатором.
    pub fn create(&self, spec: RoomSpec, host: Sitter, password: Option<String>) -> Result<(Uuid, String), Refusal> {
        let mut g = self.lock();
        if g.rooms.len() >= g.max_rooms {
            return Err("coopFull");
        }
        if g.by_host.get(&host.user).copied().unwrap_or(0) >= 1 {
            return Err("coopOneRoom");
        }
        // Человек сидит в одной партии: вторую ему не создать и не войти, пока не вышел.
        if g.rooms.values().any(|r| Self::holds(r, host.user)) {
            return Err("coopAlreadySeated");
        }
        let (tx, _) = broadcast::channel(64);
        let id = Uuid::new_v4();
        let salt = Uuid::new_v4().simple().to_string();
        let pw_hash = password.filter(|p| !p.is_empty()).map(|p| hash_pw(&salt, &p));
        let code = code();
        let room = Room {
            id,
            code: code.clone(),
            salt,
            pw_hash,
            spec,
            seats: vec![Seat { sitter: host.clone(), conn: None, ready: false, left: false }],
            organizer: 0,
            phase: RoomPhase::Lobby,
            state: None,
            inputs: Default::default(),
            pressed: [0; SEATS_MAX],
            drop: [0; SEATS_MAX],
            vote: None,
            paused: None,
            tick: 0,
            pending: Vec::new(),
            tx,
            last_human: Instant::now(),
            last_organizer_action: Instant::now(),
            gave_up: false,
            reported: false,
            closed: false,
            next_conn: 1,
            conn_rate: HashMap::new(),
            spectators: 0,
            sent: HashMap::new(),
            last_full: 0,
            last_save: Instant::now(),
            save_due: false,
        };
        *g.by_host.entry(host.user).or_default() += 1;
        g.rooms.insert(id, room);
        Ok((id, code))
    }

    /// Открытые партии: ещё не начаты, есть свободные места. Пароль наружу не идёт.
    pub fn list(&self) -> Vec<RoomSummary> {
        let g = self.lock();
        let mut out: Vec<RoomSummary> = g
            .rooms
            .values()
            .filter(|r| !r.closed && r.phase == RoomPhase::Lobby && r.seats.len() < SEATS_MAX && r.seats.iter().any(|s| s.conn.is_some()))
            .map(|r| RoomSummary {
                id: r.id,
                work: r.spec.work_slug.clone(),
                hard: r.spec.hard,
                taken: r.seats.len(),
                seats: SEATS_MAX,
                locked: r.pw_hash.is_some(),
                organizer: r.seats.get(r.organizer).map(|s| s.sitter.name.clone()).unwrap_or_default(),
            })
            .collect();
        out.sort_by_key(|r| r.id);
        out
    }

    /// Человек занимает место в этой партии: она идёт, он не ушёл насовсем.
    fn holds(r: &Room, user: Uuid) -> bool {
        !r.closed && !matches!(r.phase, RoomPhase::Ended { .. }) && r.seats.iter().any(|s| s.sitter.user == user && !s.left)
    }

    fn find<'a>(g: &'a mut HubInner, key: &str) -> Option<&'a mut Room> {
        let by_code = key.len() == 6;
        g.rooms.values_mut().find(|r| !r.closed && if by_code { r.code.eq_ignore_ascii_case(key) } else { r.id.to_string() == key })
    }

    /// Войти в партию по номеру или коду. Возвращает номер партии.
    pub fn join(&self, key: &str, sitter: Sitter, password: Option<&str>) -> Result<Uuid, Refusal> {
        let mut g = self.lock();
        if g.rooms.values().any(|r| r.id.to_string() != key && !r.code.eq_ignore_ascii_case(key) && Self::holds(r, sitter.user)) {
            return Err("coopAlreadySeated");
        }
        let room = Self::find(&mut g, key).ok_or("coopNoRoom")?;
        if room.seats.iter().any(|s| s.sitter.user == sitter.user && !s.sitter.local) {
            // Тот же человек возвращается на своё место.
            return Ok(room.id);
        }
        if room.phase != RoomPhase::Lobby {
            return Err("coopStarted");
        }
        if room.seats.len() >= SEATS_MAX {
            return Err("coopSeatsFull");
        }
        if let Some(h) = &room.pw_hash
            && password.map(|p| hash_pw(&room.salt, p)).as_ref() != Some(h)
        {
            return Err("coopBadPassword");
        }
        room.seats.push(Seat { sitter, conn: None, ready: false, left: false });
        let id = room.id;
        Self::lobby_changed(room);
        Ok(id)
    }

    /// Номер места этого экрана, добавленного человеком `owner`: названное (`seat`) или первое по порядку.
    fn local_at(room: &Room, owner: Uuid, seat: Option<usize>) -> Option<usize> {
        let fits = |s: &Seat| s.sitter.user == owner && s.sitter.local;
        match seat {
            Some(i) => room.seats.get(i).filter(|s| fits(s)).map(|_| i),
            None => room.seats.iter().position(fits),
        }
    }

    /// Ещё одно место на этом экране: без своей учётной записи, карта из отряда гостя. Сколько их у человека,
    /// ограничивает только число мест партии. В `sitter.name` приходит имя хозяина экрана, к нему дописывается
    /// свободный номер («Аня 2», «Аня 3»).
    pub fn add_local(&self, room_id: Uuid, owner: Uuid, mut sitter: Sitter) -> Result<(), Refusal> {
        let mut g = self.lock();
        let room = g.rooms.get_mut(&room_id).filter(|r| !r.closed).ok_or("coopNoRoom")?;
        if room.phase != RoomPhase::Lobby {
            return Err("coopStarted");
        }
        if !room.seats.iter().any(|s| s.sitter.user == owner && !s.sitter.local) {
            return Err("coopNotSeated");
        }
        if room.seats.len() >= SEATS_MAX {
            return Err("coopSeatsFull");
        }
        let named = |k: usize| format!("{} {k}", sitter.name).trim().to_string();
        let number = (2..).find(|&k| !room.seats.iter().any(|s| s.sitter.name == named(k))).unwrap_or(2);
        sitter.name = named(number);
        sitter.user = owner;
        sitter.local = true;
        sitter.guest = true;
        let conn = room.seats.iter().find(|s| s.sitter.user == owner && !s.sitter.local).and_then(|s| s.conn);
        room.seats.push(Seat { sitter, conn, ready: true, left: false });
        Self::lobby_changed(room);
        Ok(())
    }

    /// Убрать добавленное место этого экрана (`seat` — его номер; без номера — первое). Только в ожидании:
    /// в бою место отдаётся помощнику вместе с хозяином экрана.
    pub fn remove_local(&self, room_id: Uuid, owner: Uuid, seat: Option<usize>) -> Result<(), Refusal> {
        let mut g = self.lock();
        let room = g.rooms.get_mut(&room_id).filter(|r| !r.closed).ok_or("coopNoRoom")?;
        if room.phase != RoomPhase::Lobby {
            return Err("coopStarted");
        }
        let at = Self::local_at(room, owner, seat).ok_or("coopNotSeated")?;
        room.seats.remove(at);
        // Организатор — всегда место со своей учётной записью: его номер только сдвигается.
        if room.organizer > at {
            room.organizer -= 1;
        }
        Self::lobby_changed(room);
        Ok(())
    }

    /// Имя добавленного места этого экрана (`seat` — его номер; без номера — первое). Только в ожидании.
    pub fn rename_local(&self, room_id: Uuid, owner: Uuid, seat: Option<usize>, name: String) -> Result<(), Refusal> {
        let mut g = self.lock();
        let room = g.rooms.get_mut(&room_id).filter(|r| !r.closed).ok_or("coopNoRoom")?;
        if room.phase != RoomPhase::Lobby {
            return Err("coopStarted");
        }
        let at = Self::local_at(room, owner, seat).ok_or("coopNotSeated")?;
        room.seats[at].sitter.name = name;
        Self::lobby_changed(room);
        Ok(())
    }

    /// Сменить карту места в ожидании: своего (`local: false`) или добавленного на этом экране (`seat` — его
    /// номер; без номера — первое). Из `card` берётся только карта (боец, слаг, номер своей карты); человек и
    /// место остаются прежними.
    pub fn set_card(&self, room_id: Uuid, owner: Uuid, local: bool, seat: Option<usize>, card: Sitter) -> Result<(), Refusal> {
        let mut g = self.lock();
        let room = g.rooms.get_mut(&room_id).filter(|r| !r.closed).ok_or("coopNoRoom")?;
        if room.phase != RoomPhase::Lobby {
            return Err("coopStarted");
        }
        let fits = |s: &Seat| s.sitter.user == owner && s.sitter.local == local;
        let at = match seat {
            Some(i) => room.seats.get(i).filter(|s| fits(s)).map(|_| i),
            None => room.seats.iter().position(fits),
        }
        .ok_or("coopNotSeated")?;
        let seat = &mut room.seats[at].sitter;
        seat.member = card.member;
        seat.card_slug = card.card_slug;
        seat.card_id = card.card_id;
        Self::lobby_changed(room);
        Ok(())
    }

    /// Подключиться к партии: возвращает номер соединения, ленту сообщений и первое состояние.
    pub fn connect(&self, room_id: Uuid, user: Uuid) -> Result<(u64, broadcast::Receiver<Arc<str>>, String), Refusal> {
        let mut g = self.lock();
        let room = g.rooms.get_mut(&room_id).filter(|r| !r.closed).ok_or("coopNoRoom")?;
        if !room.seats.iter().any(|s| s.sitter.user == user && !s.sitter.local && !s.left) {
            return Err("coopNotSeated");
        }
        let conn = room.next_conn;
        room.next_conn += 1;
        for s in room.seats.iter_mut().filter(|s| s.sitter.user == user) {
            s.conn = Some(conn);
        }
        // Вернулся: его карты снова ведёт игрок.
        if let Some(st) = room.state.as_mut() {
            for (i, s) in room.seats.iter().enumerate() {
                if s.sitter.user == user {
                    defence_core::coop::set_connected(st, i, true);
                }
            }
        }
        room.last_human = Instant::now();
        // Все на связи — пауза из-за отвала кончается.
        if room.paused.as_ref().is_some_and(|p| p.reason == "disconnect") && room.seats.iter().all(|s| s.conn.is_some()) {
            room.paused = None;
        }
        let rx = room.tx.subscribe();
        // Первое сообщение несёт и места этого соединения (`you`): страница узнаёт свои.
        let mut first: serde_json::Value = serde_json::from_str(&Self::lobby_json(room)).unwrap_or_default();
        first["youKey"] = Self::seat_key(room, user).into();
        first["you"] = room.seats.iter().enumerate().filter(|(_, s)| s.sitter.user == user).map(|(i, _)| i).collect::<Vec<_>>().into();
        Self::broadcast_lobby(room);
        // Вошедшему нужны числа партии и полный кадр: прошлые он не видел.
        if room.state.is_some() {
            Self::broadcast_balance(room);
            Self::broadcast_full_frame(room);
        }
        Ok((conn, rx, first.to_string()))
    }

    pub fn disconnect(&self, room_id: Uuid, conn: u64) {
        let mut g = self.lock();
        let Some(room) = g.rooms.get_mut(&room_id) else { return };
        room.conn_rate.remove(&conn);
        let leaving: Vec<usize> = room.seats.iter().enumerate().filter(|(_, s)| s.conn == Some(conn)).map(|(i, _)| i).collect();
        for &i in &leaving {
            room.seats[i].conn = None;
            if let Some(st) = room.state.as_mut() {
                defence_core::coop::set_connected(st, i, false);
            }
        }
        if room.phase == RoomPhase::Lobby {
            // В ожидании место освобождается сразу.
            let gone: Vec<Uuid> = leaving.iter().map(|&i| room.seats[i].sitter.user).collect();
            room.seats.retain(|s| !gone.contains(&s.sitter.user));
            if room.seats.is_empty() {
                room.closed = true;
            } else if room.organizer >= room.seats.len() || gone.contains(&room.seats[room.organizer.min(room.seats.len() - 1)].sitter.user) {
                room.organizer = 0;
            }
            Self::lobby_changed(room);
        } else if room.phase == RoomPhase::Playing && !leaving.is_empty() {
            // Организатор вышел — им становится следующий на связи.
            if leaving.contains(&room.organizer)
                && let Some(next) = room.seats.iter().position(|s| s.conn.is_some() && !s.sitter.local)
            {
                room.organizer = next;
            }
            // Игра встаёт на минуту: игрок может вернуться.
            if room.paused.as_ref().is_none_or(|p| p.reason == "disconnect") {
                room.paused = Some(Pause { until: Some(Instant::now() + Duration::from_secs(GRACE_SECONDS)), reason: "disconnect" });
            }
            Self::broadcast_lobby(room);
        }
        Self::release_host_if_closed(&mut g);
    }

    fn release_host_if_closed(g: &mut HubInner) {
        // Занимают партию те, кто в ней сидит: не ушедшие насовсем и пока партия не кончилась.
        let open: HashSet<Uuid> = g
            .rooms
            .values()
            .filter(|r| !r.closed && !matches!(r.phase, RoomPhase::Ended { .. }))
            .flat_map(|r| r.seats.iter().filter(|s| !s.left).map(|s| s.sitter.user))
            .collect();
        g.by_host.retain(|u, _| open.contains(u));
        g.rooms.retain(|_, r| !r.closed || r.tx.receiver_count() > 0);
    }

    /// Обработать сообщение игрока. Отказ — слово для страницы.
    pub fn handle(&self, room_id: Uuid, conn: u64, msg: ClientMsg) -> Result<(), Refusal> {
        let mut g = self.lock();
        let room = g.rooms.get_mut(&room_id).filter(|r| !r.closed).ok_or("coopNoRoom")?;
        // Предел частоты сообщений одного соединения.
        let now = Instant::now();
        let slot = room.conn_rate.entry(conn).or_insert((now, 0));
        if now.duration_since(slot.0) >= Duration::from_secs(1) {
            *slot = (now, 0);
        }
        slot.1 += 1;
        if slot.1 > MSG_PER_SECOND {
            return Err("coopTooFast");
        }
        let owns = |room: &Room, seat: usize| room.seats.get(seat).is_some_and(|s| s.conn == Some(conn));
        let user = room.seats.iter().find(|s| s.conn == Some(conn)).map(|s| s.sitter.user).ok_or("coopNotSeated")?;
        match msg {
            ClientMsg::Ping => {}
            ClientMsg::Input { seat, held, pressed, aim_x, aim_y, auto, drop } => {
                let seat = usize::from(seat);
                if !owns(room, seat) {
                    return Err("notYourSeat");
                }
                // Ввод вне границ не берётся: прицел зажимает движок, остальное режем здесь.
                if held & !0x0F != 0 || pressed & 1 != 0 || drop > 6 {
                    return Err("badInput");
                }
                room.inputs[seat] = Input { held, pressed: 0, aim_x: aim_x.clamp(-1000, 40_000), aim_y: aim_y.clamp(-1000, 40_000), auto, drop: 0 };
                // Нажатия копятся только в бою: накопленное в паузе и между волнами не выстрелит в первый же шаг.
                if room.paused.is_none() && room.state.as_ref().is_some_and(|s| s.phase == Phase::Fighting) {
                    room.pressed[seat] |= pressed;
                    if drop > 0 {
                        room.drop[seat] = drop;
                    }
                }
            }
            ClientMsg::Cmd { seat, cmd } => {
                let seat = usize::from(seat);
                if !owns(room, seat) || room.phase != RoomPhase::Playing {
                    return Err("notYourSeat");
                }
                let st = room.state.take().ok_or("coopNotStarted")?;
                let before = st.clone();
                match defence_core::coop::command_seat(st, seat, &cmd) {
                    Ok((next, _)) => room.state = Some(next),
                    Err(why) => {
                        room.state = Some(before);
                        return Err(why);
                    }
                }
                Self::broadcast_full_frame(room);
                // Команды идут часто: запись откладывается до ближайшего шага (не чаще раза в две секунды).
                room.save_due = true;
            }
            ClientMsg::Ready { seat, ready } => {
                let seat = usize::from(seat);
                if !owns(room, seat) || room.phase != RoomPhase::Lobby {
                    return Err("notYourSeat");
                }
                room.seats[seat].ready = ready;
                Self::lobby_changed(room);
            }
            ClientMsg::Start => {
                let org = room.organizer;
                if !owns(room, org) {
                    return Err("notOrganizer");
                }
                if room.phase != RoomPhase::Lobby {
                    return Err("coopStarted");
                }
                if room.seats.iter().any(|s| !s.ready && !s.sitter.local) {
                    return Err("coopNotReady");
                }
                let mut setup = room.spec.base.clone();
                setup.seed = Uuid::new_v4().as_u128() as u64;
                setup.seats = room.seats.len() as u8;
                setup.squad = room.seats.iter().map(|s| s.sitter.member.clone()).collect();
                let mut st = defence_core::new_game(&setup);
                for (i, s) in room.seats.iter().enumerate() {
                    defence_core::coop::set_connected(&mut st, i, s.conn.is_some());
                }
                room.state = Some(st);
                room.phase = RoomPhase::Playing;
                room.last_organizer_action = now;
                Self::broadcast_lobby(room);
                // Числа партии нужны странице сразу: без них движок в браузере не принимает состояние
                // (цены «Магазина», проверка клеток для земель). При входе их шлют отдельно (`join`).
                Self::broadcast_balance(room);
                Self::broadcast_full_frame(room);
                self.emit_save(room);
            }
            ClientMsg::NextWave => {
                if !owns(room, room.organizer) {
                    return Err("notOrganizer");
                }
                let mut st = room.state.take().ok_or("coopNotStarted")?;
                if st.phase != Phase::Ready {
                    room.state = Some(st);
                    return Err("notBetweenWaves");
                }
                // Награда места без связи не должна держать остальных: её берёт первая из предложенных.
                for k in 0..st.players.len() {
                    if room.seats.get(k).is_some_and(|s| s.conn.is_none()) && !st.players[k].offer.is_empty() {
                        if let Ok((after, _)) = defence_core::coop::command_seat(st.clone(), k, &Command::Reward { index: 0 }) {
                            st = after;
                        }
                    }
                }
                room.pressed = [0; SEATS_MAX];
                room.drop = [0; SEATS_MAX];
                let (next, ev) = defence_core::begin_wave(st);
                let started = next.phase == Phase::Fighting;
                room.state = Some(next);
                room.last_organizer_action = now;
                if !started {
                    // Награды ещё не все взяты.
                    return Err("coopRewardsPending");
                }
                Self::broadcast_frame(room, &ev);
            }
            ClientMsg::Vote { kind, yes } => {
                if room.phase != RoomPhase::Playing {
                    return Err("coopNotStarted");
                }
                if !yes {
                    // Отказ снимает только то голосование, о котором он: чужое идёт дальше.
                    if let Some(active) = room.vote.as_ref().map(|v| v.kind).filter(|k| *k == kind) {
                        room.vote = None;
                        Self::send(room, serde_json::json!({ "t": "voteEnd", "kind": active, "ok": false }));
                    }
                    return Ok(());
                }
                let fresh = room.vote.as_ref().is_none_or(|v| v.kind != kind);
                if fresh {
                    room.vote = Some(Vote { kind, yes: HashSet::new(), started: now });
                }
                if let Some(v) = room.vote.as_mut() {
                    v.yes.insert(user);
                }
                let voters: HashSet<Uuid> = room.seats.iter().filter(|s| s.conn.is_some()).map(|s| s.sitter.user).collect();
                let humans: HashSet<Uuid> = room.seats.iter().filter(|s| !s.left).map(|s| s.sitter.user).collect();
                // Сдаться, пока кто-то отвалился и его ждут, одному оставшемуся нельзя: он сдал бы партию за всех.
                if kind == VoteKind::GiveUp && room.paused.as_ref().is_some_and(|p| p.reason == "disconnect") && voters.len() < humans.len() {
                    room.vote = None;
                    return Err("coopWaitReturn");
                }
                if room.vote.as_ref().is_some_and(|v| voters.iter().all(|u| v.yes.contains(u))) {
                    room.vote = None;
                    match kind {
                        VoteKind::Pause => room.paused = Some(Pause { until: None, reason: "vote" }),
                        VoteKind::GiveUp => room.gave_up = true,
                    }
                    Self::send(room, serde_json::json!({ "t": "voteEnd", "kind": kind, "ok": true }));
                } else {
                    let n = room.vote.as_ref().map_or(0, |v| v.yes.len());
                    Self::send(room, serde_json::json!({ "t": "vote", "kind": kind, "yes": n, "of": voters.len() }));
                }
            }
            ClientMsg::Resume => {
                if room.paused.as_ref().is_some_and(|p| p.reason == "vote") {
                    room.paused = None;
                    Self::broadcast_lobby(room);
                }
            }
            ClientMsg::Leave => {
                drop(g);
                self.leave(room_id, user);
                return Ok(());
            }
        }
        Ok(())
    }

    /// Игрок уходит насовсем: место освобождается (в ожидании) или отдаётся помощнику-ИИ (в бою).
    fn leave(&self, room_id: Uuid, user: Uuid) {
        let mut g = self.lock();
        let Some(room) = g.rooms.get_mut(&room_id) else { return };
        if room.phase == RoomPhase::Lobby {
            room.seats.retain(|s| s.sitter.user != user);
            if room.seats.is_empty() {
                room.closed = true;
            } else {
                room.organizer = 0;
            }
            Self::lobby_changed(room);
        } else {
            for (i, s) in room.seats.iter_mut().enumerate() {
                if s.sitter.user == user {
                    s.conn = None;
                    s.left = true;
                    if let Some(st) = room.state.as_mut() {
                        defence_core::coop::set_connected(st, i, false);
                    }
                }
            }
            if room.seats.get(room.organizer).is_some_and(|s| s.sitter.user == user)
                && let Some(next) = room.seats.iter().position(|s| s.conn.is_some() && !s.sitter.local)
            {
                room.organizer = next;
            }
            Self::broadcast_lobby(room);
        }
        Self::release_host_if_closed(&mut g);
    }

    /// Один шаг партии. `false` — партии больше нет, цикл кончается.
    pub fn tick(&self, room_id: Uuid) -> bool {
        let mut report = None;
        let alive = {
            let mut g = self.lock();
            let Some(room) = g.rooms.get_mut(&room_id) else { return false };
            if room.closed {
                return false;
            }
            let now = Instant::now();
            if room.seats.iter().any(|s| s.conn.is_some()) {
                room.last_human = now;
            }
            let idle = now.duration_since(room.last_human);
            let limit = if room.phase == RoomPhase::Lobby { IDLE_LOBBY } else { IDLE_PLAYING };
            if idle > limit {
                room.closed = true;
                if room.phase == RoomPhase::Playing && !room.reported {
                    room.gave_up = true;
                    report = Self::report(room);
                }
                Self::release_host_if_closed(&mut g);
                drop(g);
                if let Some(r) = report {
                    (self.on_event)(CoopEvent::End(r));
                }
                return false;
            }
            if room.save_due && now.duration_since(room.last_save) >= Duration::from_secs(2) {
                room.save_due = false;
                room.last_save = now;
                self.emit_save(room);
            }
            if room.vote.as_ref().is_some_and(|v| now.duration_since(v.started) > Duration::from_secs(VOTE_SECONDS)) {
                let kind = room.vote.take().map(|v| v.kind);
                Self::send(room, serde_json::json!({ "t": "voteEnd", "kind": kind, "ok": false }));
            }
            if let Some(p) = &room.paused
                && p.until.is_some_and(|u| now >= u)
            {
                room.paused = None;
                Self::broadcast_lobby(room);
            }
            // Организатор молчит между волнами слишком долго — организатором становится следующий.
            if room.phase == RoomPhase::Playing
                && room.state.as_ref().is_some_and(|s| s.phase == Phase::Ready)
                && now.duration_since(room.last_organizer_action) > ORGANIZER_IDLE
                && let Some(next) = room.seats.iter().enumerate().position(|(i, s)| i != room.organizer && s.conn.is_some() && !s.sitter.local)
            {
                room.organizer = next;
                room.last_organizer_action = now;
                Self::broadcast_lobby(room);
            }
            if room.phase == RoomPhase::Playing {
                if room.gave_up {
                    if let Some(st) = room.state.as_mut() {
                        st.phase = Phase::Lost;
                    }
                }
                let stepping = room.paused.is_none() && room.state.as_ref().is_some_and(|s| s.phase == Phase::Fighting);
                if stepping {
                    let st = room.state.take().unwrap();
                    let inputs: Vec<Input> = (0..room.seats.len())
                        .map(|k| {
                            let mut i = room.inputs[k];
                            i.pressed = std::mem::take(&mut room.pressed[k]);
                            i.drop = std::mem::take(&mut room.drop[k]);
                            i
                        })
                        .collect();
                    let was_fighting = st.phase == Phase::Fighting;
                    let (next, ev) = defence_core::step_coop(st, &inputs);
                    let wave_cleared = was_fighting && next.phase == Phase::Ready;
                    room.state = Some(next);
                    if wave_cleared {
                        // Волна пройдена: партия сохраняется между волнами, а срок молчания организатора идёт от конца волны.
                        room.last_organizer_action = now;
                        self.emit_save(room);
                    }
                    room.tick += 1;
                    room.pending.extend(ev.into_iter().filter(|e| !matches!(e, defence_core::Event::Calc(_))));
                    if room.tick.is_multiple_of(FRAME_EVERY) {
                        let ev = std::mem::take(&mut room.pending);
                        Self::broadcast_frame(room, &ev);
                    }
                }
                let ended = room.state.as_ref().is_some_and(|s| matches!(s.phase, Phase::Won | Phase::Lost));
                if ended && !room.reported {
                    let won = room.state.as_ref().is_some_and(|s| s.phase == Phase::Won);
                    room.phase = RoomPhase::Ended { won };
                    let ev = std::mem::take(&mut room.pending);
                    Self::broadcast_frame(room, &ev);
                    report = Self::report(room);
                    Self::broadcast_lobby(room);
                }
            }
            true
        };
        if let Some(r) = report {
            if let Some(room) = self.lock().rooms.get_mut(&room_id) {
                room.reported = true;
            }
            (self.on_event)(CoopEvent::End(r));
        }
        alive
    }

    fn report(room: &Room) -> Option<EndReport> {
        let st = room.state.as_ref()?;
        Some(EndReport {
            room: room.id,
            figurine_id: room.spec.figurine_id,
            hard: room.spec.hard,
            won: st.phase == Phase::Won,
            gave_up: room.gave_up,
            cleared: st.wave.min(st.waves),
            stars: st.ratings.iter().map(|r| i16::from(*r)).sum(),
            seats: room
                .seats
                .iter()
                .enumerate()
                .map(|(i, s)| EndSeat {
                    user: s.sitter.user,
                    guest: s.sitter.guest,
                    local: s.sitter.local,
                    card_slug: s.sitter.card_slug.clone(),
                    card_id: s.sitter.card_id,
                    dust_left: st.players.get(i).map_or(0, |e| e.dust),
                    connected: s.conn.is_some(),
                })
                .collect(),
        })
    }

    // ── Рассылка ────────────────────────────────────────────────────────

    fn send(room: &Room, v: serde_json::Value) {
        let _ = room.tx.send(Arc::from(v.to_string()));
    }

    fn lobby_changed(room: &mut Room) {
        Self::broadcast_lobby(room);
    }

    fn broadcast_lobby(room: &Room) {
        let _ = room.tx.send(Arc::from(Self::lobby_json(room)));
    }

    /// Непрозрачная метка человека в этой партии: места не сдвигаются в уме клиента, когда кто-то уходит.
    /// Номер пользователя наружу не идёт: метка — часть хеша с солью партии.
    fn seat_key(room: &Room, user: Uuid) -> String {
        use sha2::{Digest, Sha256};
        hex::encode(Sha256::digest(format!("{}:{user}", room.salt).as_bytes()))[..12].to_string()
    }

    /// Следующий кадр — полный: клиент пропустил кадры (не успевал читать).
    pub fn force_full(&self, room_id: Uuid) {
        if let Some(room) = self.lock().rooms.get_mut(&room_id) {
            room.last_full = 0;
            room.sent.clear();
        }
    }

    fn lobby_json(room: &Room) -> String {
        let phase = match room.phase {
            RoomPhase::Lobby => "lobby",
            RoomPhase::Playing => "playing",
            RoomPhase::Ended { won: true } => "won",
            RoomPhase::Ended { won: false } => "lost",
        };
        let seats: Vec<_> = room
            .seats
            .iter()
            .enumerate()
            .map(|(i, s)| {
                // `owner` — место, которое держит это: у своего места оно же, у второго на экране — место хозяина экрана.
                let owner = room.seats.iter().position(|o| o.sitter.user == s.sitter.user && !o.sitter.local).unwrap_or(i);
                serde_json::json!({ "seat": i, "owner": owner, "key": Self::seat_key(room, s.sitter.user), "name": s.sitter.name, "card": s.sitter.card_slug, "ready": s.ready, "connected": s.conn.is_some(), "local": s.sitter.local, "guest": s.sitter.guest })
            })
            .collect();
        serde_json::json!({
            "t": "lobby", "id": room.id, "code": room.code, "phase": phase, "hard": room.spec.hard, "work": room.spec.work_slug,
            "organizer": room.organizer, "seats": seats, "paused": room.paused.as_ref().map(|p| p.reason),
            "locked": room.pw_hash.is_some(),
        })
        .to_string()
    }

    /// Кадр: меняются не все части состояния каждый шаг (расписание волн, рамки, карты почти стоят), поэтому
    /// кадр несёт только изменившиеся верхние ключи состояния (`full: false`); полный кадр (`full: true`) идёт
    /// каждые `FULL_EVERY` шагов, при входе игрока и после команд — им выравниваются те, кто пропустил кадры.
    fn broadcast_frame(room: &mut Room, ev: &[defence_core::Event]) {
        Self::send_frame(room, ev, false);
    }

    /// Числа баланса партии: в кадрах их нет (`light`), а странице они нужны для цен «Магазина» и проверки земель.
    fn broadcast_balance(room: &Room) {
        if let Some(st) = &room.state {
            let _ = room.tx.send(Arc::from(serde_json::json!({ "t": "balance", "balance": &*st.balance }).to_string()));
        }
    }

    fn broadcast_full_frame(room: &mut Room) {
        Self::send_frame(room, &[], true);
    }

    fn send_frame(room: &mut Room, ev: &[defence_core::Event], force_full: bool) {
        let Some(st) = &room.state else { return };
        let value = defence_core::light(|| serde_json::to_value(st).unwrap_or_default());
        let serde_json::Value::Object(map) = value else { return };
        let full = force_full || room.tick.saturating_sub(room.last_full) >= FULL_EVERY || room.sent.is_empty();
        let mut body = String::from("{");
        let mut first = true;
        for (k, v) in &map {
            let text = v.to_string();
            if !full && room.sent.get(k) == Some(&text) {
                continue;
            }
            if !first {
                body.push(',');
            }
            first = false;
            body.push_str(&serde_json::to_string(k).unwrap_or_default());
            body.push(':');
            body.push_str(&text);
            room.sent.insert(k.clone(), text);
        }
        // Ключ, которого в состоянии больше нет (поле пустое и не пишется), клиент должен убрать.
        let gone: Vec<String> = room.sent.keys().filter(|k| !map.contains_key(*k)).cloned().collect();
        for k in &gone {
            room.sent.remove(k);
        }
        body.push('}');
        if full {
            room.last_full = room.tick;
        }
        let events: Vec<&defence_core::Event> = ev.iter().filter(|e| !matches!(e, defence_core::Event::Calc(_))).collect();
        let events = serde_json::to_string(&events).unwrap_or_else(|_| "[]".into());
        let gone = serde_json::to_string(&gone).unwrap_or_else(|_| "[]".into());
        let _ = room.tx.send(Arc::from(format!(r#"{{"t":"frame","tick":{},"full":{full},"state":{body},"gone":{gone},"events":{events}}}"#, room.tick)));
    }

    /// Смотреть партию без места: те же снимки, управлять нельзя. Закрытую паролем смотрят с паролем.
    pub fn watch(&self, room_id: Uuid, password: Option<&str>) -> Result<(broadcast::Receiver<Arc<str>>, String), Refusal> {
        let mut g = self.lock();
        let room = g.rooms.get_mut(&room_id).filter(|r| !r.closed).ok_or("coopNoRoom")?;
        if let Some(h) = &room.pw_hash
            && password.map(|p| hash_pw(&room.salt, p)).as_ref() != Some(h)
        {
            return Err("coopBadPassword");
        }
        if room.spectators >= SPECTATORS_MAX {
            return Err("coopWatchFull");
        }
        room.spectators += 1;
        let rx = room.tx.subscribe();
        if room.state.is_some() {
            Self::broadcast_balance(room);
            Self::broadcast_full_frame(room);
        }
        Ok((rx, Self::lobby_json(room)))
    }

    pub fn unwatch(&self, room_id: Uuid) {
        if let Some(room) = self.lock().rooms.get_mut(&room_id) {
            room.spectators = room.spectators.saturating_sub(1);
        }
    }

    /// Идущие партии для админки.
    pub fn admin_list(&self) -> Vec<serde_json::Value> {
        let g = self.lock();
        g.rooms
            .values()
            .filter(|r| !r.closed)
            .map(|r| {
                serde_json::json!({
                    "id": r.id, "code": r.code, "work": r.spec.work_slug, "hard": r.spec.hard,
                    "phase": match r.phase { RoomPhase::Lobby => "lobby", RoomPhase::Playing => "playing", _ => "ended" },
                    "wave": r.state.as_ref().map(|s| s.wave), "seats": r.seats.iter().map(|s| s.sitter.name.clone()).collect::<Vec<_>>(),
                    "connected": r.seats.iter().filter(|s| s.conn.is_some()).count(), "spectators": r.spectators,
                })
            })
            .collect()
    }

    /// Закрыть партию (админка).
    pub fn close(&self, room_id: Uuid) {
        let mut g = self.lock();
        let mut report = None;
        if let Some(room) = g.rooms.get_mut(&room_id) {
            // Закрытая админом идущая партия — это сдача: игроки получают то, что успели, а строка в базе не воскреснет.
            if room.phase == RoomPhase::Playing && !room.reported {
                room.gave_up = true;
                room.reported = true;
                report = Self::report(room);
            }
            room.closed = true;
            Self::send(room, serde_json::json!({ "t": "closed" }));
        }
        Self::release_host_if_closed(&mut g);
        drop(g);
        if let Some(r) = report {
            (self.on_event)(CoopEvent::End(r));
        }
    }

    /// Сколько партий идёт (для админки и пределов).
    pub fn count(&self) -> usize {
        self.lock().rooms.values().filter(|r| !r.closed).count()
    }

    /// Запустить цикл партии: 30 шагов в секунду, пока партия жива.
    pub fn spawn_loop(&self, room_id: Uuid) {
        let hub = self.clone();
        tokio::spawn(async move {
            let mut iv = tokio::time::interval(Duration::from_millis(33));
            iv.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
            loop {
                iv.tick().await;
                if !hub.tick(room_id) {
                    break;
                }
            }
        });
    }
}

impl Room {
    fn seats_index(&self, user: Uuid) -> Option<usize> {
        self.seats.iter().position(|s| s.sitter.user == user && !s.sitter.local)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use defence_core::card::CardStats;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn sitter(name: &str, slug: &str) -> Sitter {
        let stats = CardStats { power: 16, health: 40, armor: 1, ward: 1, reach: 2, step: 3, verbs: vec![], race: String::new() };
        Sitter { user: Uuid::new_v4(), name: name.into(), guest: false, member: Member::new(stats, 3), card_slug: slug.into(), card_id: None, local: false }
    }

    fn spec() -> RoomSpec {
        let mut base = Setup::default();
        base.work = defence_core::WorkSpec { health: 120, armor: 1, material: defence_core::Material::Cloth };
        RoomSpec { figurine_id: Uuid::new_v4(), work_slug: "mug".into(), hard: false, base }
    }

    fn hub() -> (Hub, Arc<AtomicUsize>, Arc<Mutex<Vec<EndReport>>>) {
        let n = Arc::new(AtomicUsize::new(0));
        let reports = Arc::new(Mutex::new(Vec::new()));
        let (n2, r2) = (n.clone(), reports.clone());
        let hub = Hub::new(5, move |e| {
            if let CoopEvent::End(r) = e {
                n2.fetch_add(1, Ordering::SeqCst);
                r2.lock().unwrap().push(r);
            }
        });
        (hub, n, reports)
    }

    /// Двое в партии, оба на связи; организатор — первый.
    fn pair(hub: &Hub) -> (Uuid, Sitter, Sitter, (u64, broadcast::Receiver<Arc<str>>), (u64, broadcast::Receiver<Arc<str>>)) {
        let (a, b) = (sitter("Аня", "a"), sitter("Боря", "b"));
        let (id, _) = hub.create(spec(), a.clone(), None).unwrap();
        hub.join(&id.to_string(), b.clone(), None).unwrap();
        let (ca, ra, _) = hub.connect(id, a.user).unwrap();
        let (cb, rb, _) = hub.connect(id, b.user).unwrap();
        (id, a, b, (ca, ra), (cb, rb))
    }

    fn start(hub: &Hub, id: Uuid, ca: u64, cb: u64) {
        hub.handle(id, ca, ClientMsg::Ready { seat: 0, ready: true }).unwrap();
        hub.handle(id, cb, ClientMsg::Ready { seat: 1, ready: true }).unwrap();
        hub.handle(id, ca, ClientMsg::Start).unwrap();
    }

    #[test]
    fn lobby_rules_passwords_cards_and_one_room_per_person() {
        let (hub, _, _) = hub();
        let host = sitter("Аня", "a");
        let (id, code) = hub.create(spec(), host.clone(), Some("секрет".into())).unwrap();
        // Пока никто не на связи, партия в списке не видна: она ещё никого не ждёт.
        assert!(hub.list().is_empty());
        hub.connect(id, host.user).unwrap();
        let list = hub.list();
        assert_eq!(list.len(), 1);
        assert!(list[0].locked && list[0].taken == 1);
        // Человек сидит в одной партии.
        assert_eq!(hub.create(spec(), host.clone(), None).err(), Some("coopOneRoom"));
        let b = sitter("Боря", "b");
        assert_eq!(hub.join(&code, b.clone(), None).err(), Some("coopBadPassword"));
        assert_eq!(hub.join(&code, b.clone(), Some("не то")).err(), Some("coopBadPassword"));
        assert_eq!(hub.join(&id.to_string(), b.clone(), Some("секрет")).unwrap(), id);
        assert_eq!(hub.join("ZZZZZZ", sitter("Гена", "g"), None).err(), Some("coopNoRoom"));
        assert_eq!(hub.join(&id.to_string(), sitter("Гена", "g"), Some("секрет")).unwrap(), id);
        assert_eq!(hub.join(&id.to_string(), sitter("Даша", "d"), Some("секрет")).err(), Some("coopSeatsFull"));
        // Тот, кто уже сидит, не может сесть в другую.
        let (hub2_id, _) = hub.create(spec(), sitter("Ева", "e"), None).unwrap();
        assert_ne!(hub2_id, id);
        assert_eq!(hub.join(&hub2_id.to_string(), b, None).err(), Some("coopAlreadySeated"));
    }

    #[test]
    fn rooms_are_capped() {
        let (hub, _, _) = hub();
        for i in 0..5 {
            hub.create(spec(), sitter(&format!("p{i}"), &format!("c{i}")), None).unwrap();
        }
        assert_eq!(hub.create(spec(), sitter("лишний", "x"), None).err(), Some("coopFull"));
    }

    #[test]
    fn only_the_organizer_starts_and_everyone_must_be_ready() {
        let (hub, _, _) = hub();
        let (id, _a, _b, (ca, _ra), (cb, _rb)) = pair(&hub);
        assert_eq!(hub.handle(id, cb, ClientMsg::Start).err(), Some("notOrganizer"));
        assert_eq!(hub.handle(id, ca, ClientMsg::Start).err(), Some("coopNotReady"));
        assert_eq!(hub.handle(id, cb, ClientMsg::Ready { seat: 0, ready: true }).err(), Some("notYourSeat"));
        start(&hub, id, ca, cb);
        // Игра идёт: в список открытых партий она больше не попадает, а войти новым нельзя.
        assert!(hub.list().is_empty());
        assert_eq!(hub.join(&id.to_string(), sitter("Гена", "g"), None).err(), Some("coopStarted"));
    }

    #[test]
    fn the_server_plays_the_game_and_sends_frames() {
        let (hub, _, _) = hub();
        let (id, _a, _b, (ca, mut ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        assert_eq!(hub.handle(id, cb, ClientMsg::NextWave).err(), Some("notOrganizer"));
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        for _ in 0..90 {
            hub.tick(id);
        }
        let mut frames = 0;
        let mut last = String::new();
        while let Ok(m) = ra.try_recv() {
            if m.contains(r#""t":"frame""#) {
                frames += 1;
                last = m.to_string();
            }
        }
        assert!(frames >= 40, "кадров мало: {frames}");
        let v: serde_json::Value = serde_json::from_str(&last).unwrap();
        assert_eq!(v["state"]["players"].as_array().map(Vec::len), Some(2), "в снимке нет мест");
        assert!(v["state"]["tick"].as_u64().unwrap() >= 80);
    }

    #[test]
    fn input_is_checked_and_moves_only_the_own_card() {
        let (hub, _, _) = hub();
        let (id, _a, _b, (ca, mut ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        // Чужое место, мусорные клавиши, Tab.
        let inp = |seat, held, pressed| ClientMsg::Input { seat, held, pressed, aim_x: 0, aim_y: 0, auto: false, drop: 0 };
        assert_eq!(hub.handle(id, ca, inp(1, 1, 0)).err(), Some("notYourSeat"));
        assert_eq!(hub.handle(id, ca, inp(0, 0xF0, 0)).err(), Some("badInput"));
        assert_eq!(hub.handle(id, ca, inp(0, 1, 1)).err(), Some("badInput"));
        let y0 = |ra: &mut broadcast::Receiver<Arc<str>>| {
            let mut y = None;
            while let Ok(m) = ra.try_recv() {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&m) {
                    // Кадр несёт только изменившееся: нет `squad` — карты стоят на месте.
                    if v["t"] == "frame"
                        && let (Some(a), Some(b)) = (v["state"]["squad"][0]["y"].as_i64(), v["state"]["squad"][1]["y"].as_i64())
                    {
                        y = Some((a, b));
                    }
                }
            }
            y
        };
        hub.tick(id);
        hub.tick(id);
        let start_y = y0(&mut ra).expect("нет кадра");
        hub.handle(id, ca, inp(0, defence_core::HELD_UP, 0)).unwrap();
        for _ in 0..20 {
            hub.tick(id);
        }
        let end_y = y0(&mut ra).expect("нет кадра");
        assert!(end_y.0 < start_y.0, "карта места 0 не пошла вверх: {start_y:?} → {end_y:?}");
        assert_eq!(end_y.1, start_y.1, "карта места 1 сдвинулась без ввода");
    }

    #[test]
    fn commands_go_through_the_engine_and_are_checked_by_seat() {
        let (hub, _, _) = hub();
        let (id, _a, _b, (ca, _ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        // Чужая карта, замена помощника, передача себе — отказы движка.
        let r = hub.handle(id, ca, ClientMsg::Cmd { seat: 0, cmd: Command::Take { slot: 1, up: defence_core::upgrades::Up::ShotRange } });
        assert_eq!(r.err(), Some("notYourCard"));
        let r = hub.handle(id, ca, ClientMsg::Cmd { seat: 0, cmd: Command::Gift { to: 0, amount: 1 } });
        assert_eq!(r.err(), Some("noSuchSeat"));
        let r = hub.handle(id, cb, ClientMsg::Cmd { seat: 0, cmd: Command::Heal });
        assert_eq!(r.err(), Some("notYourSeat"));
        // Отказ не ломает партию: следующая команда идёт.
        hub.handle(id, ca, ClientMsg::Cmd { seat: 0, cmd: Command::Gift { to: 1, amount: 0 } }).err();
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
    }

    /// Страница шлёт поля в camelCase (`aimX`): разбор их принимает.
    #[test]
    fn client_messages_use_camel_case_fields() {
        let m: ClientMsg = serde_json::from_str(r#"{"t":"input","seat":0,"held":1,"pressed":2,"aimX":100,"aimY":200,"auto":true}"#).unwrap();
        assert!(matches!(m, ClientMsg::Input { aim_x: 100, aim_y: 200, auto: true, .. }));
        let c: ClientMsg = serde_json::from_str(r#"{"t":"cmd","seat":1,"cmd":{"type":"heal"}}"#).unwrap();
        assert!(matches!(c, ClientMsg::Cmd { seat: 1, cmd: Command::Heal }));
        assert!(serde_json::from_str::<ClientMsg>(r#"{"t":"vote","kind":"giveUp","yes":true}"#).is_ok());
    }

    /// Передача пыли между местами идёт командой места, меняет только две записи и рассылается кадром.
    #[test]
    fn a_gift_moves_dust_between_seats_and_reaches_everyone() {
        let (hub, _, _) = hub();
        let (id, _a, _b, (ca, mut ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.inner.lock().unwrap().rooms.get_mut(&id).unwrap().state.as_mut().unwrap().players[0].dust = 40;
        hub.handle(id, ca, ClientMsg::Cmd { seat: 0, cmd: Command::Gift { to: 1, amount: 15 } }).unwrap();
        let dust: Vec<i32> = hub.inner.lock().unwrap().rooms[&id].state.as_ref().unwrap().players.iter().map(|e| e.dust).collect();
        assert_eq!(dust, vec![25, 15]);
        // Нельзя больше, чем есть, и чужим местом.
        assert_eq!(hub.handle(id, ca, ClientMsg::Cmd { seat: 0, cmd: Command::Gift { to: 1, amount: 99 } }).err(), Some("noDust"));
        assert_eq!(hub.handle(id, cb, ClientMsg::Cmd { seat: 0, cmd: Command::Gift { to: 1, amount: 1 } }).err(), Some("notYourSeat"));
        // Кадр с новой пылью дошёл до игроков.
        let mut seen = false;
        while let Ok(m) = ra.try_recv() {
            if m.contains(r#""t":"frame""#) && m.contains(r#""dust":15"#) {
                seen = true;
            }
        }
        assert!(seen, "кадр с переданной пылью не разослан");
    }

    /// Вышедший из идущей партии насовсем может создать новую или войти в другую.
    #[test]
    fn leaving_a_running_game_frees_the_person() {
        let (hub, _, _) = hub();
        let (id, a, _b, (ca, _ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        assert!(hub.create(spec(), a.clone(), None).is_err(), "сидящий в партии создал вторую");
        hub.handle(id, ca, ClientMsg::Leave).unwrap();
        // Организатором стал второй, а ушедший свободен.
        assert!(hub.create(spec(), a.clone(), None).is_ok(), "ушедший не смог создать новую партию");
        assert_eq!(hub.connect(id, a.user).err(), Some("coopNotSeated"), "ушедший вернулся на покинутое место");
    }

    /// Награду места без связи берёт сервер, иначе она держит следующую волну всем.
    #[test]
    fn an_absent_seats_reward_does_not_block_the_next_wave() {
        let (hub, _, _) = hub();
        let (id, _a, _b, (ca, _ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        {
            let mut g = hub.inner.lock().unwrap();
            let st = g.rooms.get_mut(&id).unwrap().state.as_mut().unwrap();
            st.players[1].offer = vec![defence_core::Reward::Damage];
            st.players[0].offer = vec![];
        }
        // Второй на связи и не выбрал: волна ждёт.
        assert_eq!(hub.handle(id, ca, ClientMsg::NextWave).err(), Some("coopRewardsPending"));
        hub.disconnect(id, cb);
        hub.handle(id, ca, ClientMsg::Resume).ok();
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        let g = hub.inner.lock().unwrap();
        let st = g.rooms[&id].state.as_ref().unwrap();
        assert!(st.players[1].offer.is_empty() && st.players[1].rewards.len() == 1, "награда отсутствующего не взята");
    }

    /// Отказ снимает только своё голосование; сдаться одному, пока другого ждут, нельзя.
    #[test]
    fn votes_are_scoped_and_a_lone_player_cannot_give_up_for_the_absent() {
        let (hub, n, _) = hub();
        let (id, _a, _b, (ca, mut ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        hub.handle(id, ca, ClientMsg::Vote { kind: VoteKind::GiveUp, yes: true }).unwrap();
        // «Нет» к паузе не отменяет голосование за сдачу.
        hub.handle(id, cb, ClientMsg::Vote { kind: VoteKind::Pause, yes: false }).unwrap();
        hub.handle(id, cb, ClientMsg::Vote { kind: VoteKind::GiveUp, yes: true }).unwrap();
        for _ in 0..5 {
            hub.tick(id);
        }
        assert_eq!(n.load(Ordering::SeqCst), 1, "голосование за сдачу потеряно чужим отказом");
        while ra.try_recv().is_ok() {}
        // Новая партия: второй отвалился, первый один не может сдать за всех.
        let (hub, n, _) = self::hub();
        let (id, _a, _b, (ca, _ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        hub.disconnect(id, cb);
        assert_eq!(hub.handle(id, ca, ClientMsg::Vote { kind: VoteKind::GiveUp, yes: true }).err(), Some("coopWaitReturn"));
        for _ in 0..5 {
            hub.tick(id);
        }
        assert_eq!(n.load(Ordering::SeqCst), 0, "партию сдали за отсутствующего");
    }

    /// Закрытая админом идущая партия — сдача: итог приходит один раз, строка в базе не воскреснет.
    #[test]
    fn closing_a_running_game_reports_it_once() {
        let (hub, n, reports) = hub();
        let (id, _a, _b, (ca, _ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.close(id);
        hub.close(id);
        assert_eq!(n.load(Ordering::SeqCst), 1);
        assert!(reports.lock().unwrap()[0].gave_up);
    }

    /// На одном экране добавляются два места; имя, карта и удаление идут по номеру места.
    #[test]
    fn two_local_seats_on_one_screen() {
        let (hub, _, _) = hub();
        let a = sitter("Аня", "a");
        let (id, _) = hub.create(spec(), a.clone(), None).unwrap();
        hub.add_local(id, a.user, sitter("Аня", "g")).unwrap();
        hub.add_local(id, a.user, sitter("Аня", "h")).unwrap();
        assert_eq!(hub.add_local(id, a.user, sitter("Аня", "i")).err(), Some("coopSeatsFull"));
        let names = |hub: &Hub| seats_of(hub, id).0.into_iter().map(|s| s.0).collect::<Vec<_>>();
        assert_eq!(names(&hub), ["Аня", "Аня 2", "Аня 3"]);
        // Своё место по номеру добавленного не найти.
        assert_eq!(hub.rename_local(id, a.user, Some(0), "Маша".into()).err(), Some("coopNotSeated"));
        assert_eq!(hub.set_card(id, a.user, true, Some(0), sitter("", "z")).err(), Some("coopNotSeated"));
        hub.rename_local(id, a.user, Some(2), "Маша".into()).unwrap();
        hub.set_card(id, a.user, true, Some(2), sitter("", "z")).unwrap();
        assert_eq!(seats_of(&hub, id).0[2], ("Маша".to_string(), "z".to_string(), true));
        assert_eq!(seats_of(&hub, id).0[1], ("Аня 2".to_string(), "g".to_string(), true));
        hub.remove_local(id, a.user, Some(1)).unwrap();
        assert_eq!(names(&hub), ["Аня", "Маша"]);
        // Номер «2» освободился и выдаётся снова.
        hub.add_local(id, a.user, sitter("Аня", "g")).unwrap();
        assert_eq!(names(&hub), ["Аня", "Маша", "Аня 2"]);
    }

    /// Имена, карты и организатор партии по порядку мест.
    fn seats_of(hub: &Hub, id: Uuid) -> (Vec<(String, String, bool)>, usize) {
        let g = hub.lock();
        let r = &g.rooms[&id];
        (r.seats.iter().map(|s| (s.sitter.name.clone(), s.sitter.card_slug.clone(), s.sitter.local)).collect(), r.organizer)
    }

    #[test]
    fn local_seat_is_removed_and_organizer_keeps_the_role() {
        let (hub, _, _) = hub();
        let (a, b) = (sitter("Аня", "a"), sitter("Боря", "b"));
        let (id, _) = hub.create(spec(), a.clone(), None).unwrap();
        hub.connect(id, a.user).unwrap();
        hub.add_local(id, a.user, sitter("гость", "g")).unwrap();
        hub.join(&id.to_string(), b.clone(), None).unwrap();
        // Чужое второе место не убрать, своего у Бори нет.
        assert_eq!(hub.remove_local(id, b.user, None).err(), Some("coopNotSeated"));
        hub.remove_local(id, a.user, None).unwrap();
        let (seats, organizer) = seats_of(&hub, id);
        assert_eq!(seats.iter().map(|s| s.0.as_str()).collect::<Vec<_>>(), ["Аня", "Боря"]);
        assert_eq!(organizer, 0);
        assert_eq!(hub.remove_local(id, a.user, None).err(), Some("coopNotSeated"));
        // Место освободилось: его можно занять снова.
        hub.add_local(id, a.user, sitter("гость", "g")).unwrap();
    }

    #[test]
    fn local_seat_is_renamed_only_by_its_screen() {
        let (hub, _, _) = hub();
        let (id, a, b, _, _) = pair(&hub);
        assert_eq!(hub.rename_local(id, a.user, None, "Маша".into()).err(), Some("coopNotSeated"));
        hub.add_local(id, a.user, sitter("гость", "g")).unwrap();
        hub.rename_local(id, a.user, None, "Маша".into()).unwrap();
        assert_eq!(hub.rename_local(id, b.user, None, "Чужой".into()).err(), Some("coopNotSeated"));
        let (seats, _) = seats_of(&hub, id);
        assert_eq!(seats[2], ("Маша".to_string(), "g".to_string(), true));
        assert_eq!(seats[0].0, "Аня");
    }

    #[test]
    fn card_changes_in_lobby_and_same_card_is_allowed() {
        let (hub, _, _) = hub();
        let (id, a, _b, (ca, _ra), (cb, _rb)) = pair(&hub);
        hub.add_local(id, a.user, sitter("гость", "g")).unwrap();
        // Одну карту могут взять несколько мест.
        hub.set_card(id, a.user, false, None, sitter("", "b")).unwrap();
        hub.set_card(id, a.user, false, None, sitter("", "c")).unwrap();
        hub.set_card(id, a.user, true, None, sitter("", "a")).unwrap();
        // Та же карта у того же места — не отказ.
        hub.set_card(id, a.user, true, None, sitter("", "a")).unwrap();
        let (seats, _) = seats_of(&hub, id);
        assert_eq!(seats[0], ("Аня".to_string(), "c".to_string(), false));
        assert_eq!(seats[2], ("гость 2".to_string(), "a".to_string(), true));
        // Партия началась: карту, имя и место уже не поменять.
        start(&hub, id, ca, cb);
        assert_eq!(hub.set_card(id, a.user, false, None, sitter("", "d")).err(), Some("coopStarted"));
        assert_eq!(hub.rename_local(id, a.user, None, "Маша".into()).err(), Some("coopStarted"));
        assert_eq!(hub.remove_local(id, a.user, None).err(), Some("coopStarted"));
    }

    #[test]
    fn too_many_messages_are_refused() {
        let (hub, _, _) = hub();
        let (id, _a, _b, (ca, _ra), (_cb, _rb)) = pair(&hub);
        let mut refused = false;
        for _ in 0..(MSG_PER_SECOND + 20) {
            if hub.handle(id, ca, ClientMsg::Ping).err() == Some("coopTooFast") {
                refused = true;
            }
        }
        assert!(refused, "поток сообщений не ограничен");
    }

    #[test]
    fn a_dropped_player_pauses_the_game_and_may_come_back() {
        let (hub, _, _) = hub();
        let (id, _a, b, (ca, mut ra), (cb, rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        for _ in 0..10 {
            hub.tick(id);
        }
        drop(rb);
        hub.disconnect(id, cb);
        let tick_of = |ra: &mut broadcast::Receiver<Arc<str>>| {
            let mut t = None;
            while let Ok(m) = ra.try_recv() {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&m) {
                    if v["t"] == "frame" {
                        t = v["state"]["tick"].as_u64();
                    }
                }
            }
            t
        };
        let before = tick_of(&mut ra);
        for _ in 0..30 {
            hub.tick(id);
        }
        // Игра стоит: новых кадров нет.
        assert_eq!(tick_of(&mut ra), None, "игра шла, хотя игрок отвалился (до: {before:?})");
        // Вернулся на то же место — игра идёт дальше.
        let (_cb2, _rb2, first) = hub.connect(id, b.user).unwrap();
        assert!(first.contains(r#""phase":"playing""#));
        for _ in 0..10 {
            hub.tick(id);
        }
        assert!(tick_of(&mut ra).is_some(), "после возвращения игра не пошла");
    }

    #[test]
    fn the_organizer_leaving_passes_the_role_on() {
        let (hub, _, _) = hub();
        let (id, _a, _b, (ca, _ra), (cb, mut rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.disconnect(id, ca);
        let mut org = None;
        while let Ok(m) = rb.try_recv() {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&m) {
                if v["t"] == "lobby" {
                    org = v["organizer"].as_u64();
                }
            }
        }
        assert_eq!(org, Some(1), "организатором не стал следующий");
        hub.handle(id, cb, ClientMsg::Resume).ok();
        hub.handle(id, cb, ClientMsg::NextWave).unwrap();
    }

    #[test]
    fn give_up_needs_every_connected_player_and_ends_the_game_once() {
        let (hub, n, reports) = hub();
        let (id, a, b, (ca, _ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        hub.handle(id, ca, ClientMsg::Vote { kind: VoteKind::GiveUp, yes: true }).unwrap();
        hub.tick(id);
        assert_eq!(n.load(Ordering::SeqCst), 0, "сдались одним голосом");
        hub.handle(id, cb, ClientMsg::Vote { kind: VoteKind::GiveUp, yes: true }).unwrap();
        for _ in 0..5 {
            hub.tick(id);
        }
        assert_eq!(n.load(Ordering::SeqCst), 1, "итог партии должен прийти ровно один раз");
        let r = reports.lock().unwrap()[0].clone();
        assert!(r.gave_up && !r.won);
        assert_eq!(r.seats.len(), 2);
        assert!(r.seats.iter().any(|s| s.user == a.user) && r.seats.iter().any(|s| s.user == b.user));
        // Партия кончилась: цикл останавливается сам не сразу, но итог больше не приходит.
        for _ in 0..30 {
            hub.tick(id);
        }
        assert_eq!(n.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn a_refused_vote_clears_it() {
        let (hub, n, _) = hub();
        let (id, _a, _b, (ca, mut ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.handle(id, ca, ClientMsg::Vote { kind: VoteKind::GiveUp, yes: true }).unwrap();
        hub.handle(id, cb, ClientMsg::Vote { kind: VoteKind::GiveUp, yes: false }).unwrap();
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        for _ in 0..10 {
            hub.tick(id);
        }
        assert_eq!(n.load(Ordering::SeqCst), 0);
        let mut denied = false;
        while let Ok(m) = ra.try_recv() {
            denied |= m.contains(r#""t":"voteEnd""#) && m.contains(r#""ok":false"#);
        }
        assert!(denied, "отказ не разослан");
    }

    /// В описании партии у каждого места есть `owner`: у второго на экране — место хозяина, у чужого — своё.
    #[test]
    fn lobby_tells_which_seats_belong_to_one_screen() {
        let (hub, _, _) = hub();
        let a = sitter("Аня", "a");
        let b = sitter("Боря", "b");
        let (id, _) = hub.create(spec(), a.clone(), None).unwrap();
        hub.join(&id.to_string(), b.clone(), None).unwrap();
        hub.add_local(id, a.user, sitter("гость", "g")).unwrap();
        let (_c, _rx, first) = hub.connect(id, a.user).unwrap();
        let v: serde_json::Value = serde_json::from_str(&first).unwrap();
        let seats = v["seats"].as_array().unwrap();
        // Места: 0 — Аня, 1 — Боря, 2 — второе место Ани на её экране.
        assert_eq!(seats[0]["owner"], 0);
        assert_eq!(seats[1]["owner"], 1);
        assert_eq!(seats[2]["owner"], 0);
        assert_eq!(seats[2]["local"], true);
        // Первое сообщение называет места этого соединения: свои и добавленные на экране.
        assert_eq!(v["you"], serde_json::json!([0, 2]));
    }

    #[test]
    fn a_local_second_seat_belongs_to_the_owner_and_has_no_account() {
        let (hub, _, _) = hub();
        let a = sitter("Аня", "a");
        let (id, _) = hub.create(spec(), a.clone(), None).unwrap();
        let (ca, _ra, _) = hub.connect(id, a.user).unwrap();
        let local = sitter("гость", "g");
        hub.add_local(id, a.user, local.clone()).unwrap();
        assert_eq!(hub.add_local(id, Uuid::new_v4(), sitter("чужой", "x")).err(), Some("coopNotSeated"));
        // Оба места на одном соединении: второе ведёт ввод через то же.
        hub.handle(id, ca, ClientMsg::Ready { seat: 0, ready: true }).unwrap();
        hub.handle(id, ca, ClientMsg::Start).unwrap();
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        hub.handle(id, ca, ClientMsg::Input { seat: 1, held: 1, pressed: 0, aim_x: 0, aim_y: 0, auto: false, drop: 0 }).unwrap();
    }

    /// Кадры с изменениями, сложенные подряд, дают то же состояние, что полный кадр.
    #[test]
    fn delta_frames_rebuild_the_full_state() {
        let (hub, _, _) = hub();
        let (id, a, _b, (ca, mut ra), (cb, _rb)) = pair(&hub);
        start(&hub, id, ca, cb);
        hub.handle(id, ca, ClientMsg::NextWave).unwrap();
        hub.handle(id, ca, ClientMsg::Input { seat: 0, held: defence_core::HELD_UP | defence_core::HELD_LEFT, pressed: 0, aim_x: 0, aim_y: 0, auto: true, drop: 0 }).unwrap();
        let mut merged: serde_json::Map<String, serde_json::Value> = Default::default();
        let mut deltas = 0;
        let feed = |ra: &mut broadcast::Receiver<Arc<str>>, merged: &mut serde_json::Map<String, serde_json::Value>, deltas: &mut u32| {
            while let Ok(m) = ra.try_recv() {
                let v: serde_json::Value = serde_json::from_str(&m).unwrap();
                if v["t"] != "frame" {
                    continue;
                }
                if v["full"] == true {
                    merged.clear();
                } else {
                    *deltas += 1;
                }
                for (k, x) in v["state"].as_object().unwrap() {
                    merged.insert(k.clone(), x.clone());
                }
                for k in v["gone"].as_array().unwrap() {
                    merged.remove(k.as_str().unwrap());
                }
            }
        };
        for _ in 0..200 {
            hub.tick(id);
            feed(&mut ra, &mut merged, &mut deltas);
        }
        assert!(deltas > 20, "кадров с изменениями почти нет: {deltas}");
        // Новый игрок получает полный кадр: сложенные кадры совпадают с ним.
        let (_c, mut rx, _) = hub.connect(id, a.user).unwrap();
        feed(&mut ra, &mut merged, &mut deltas);
        let mut full = None;
        while let Ok(m) = rx.try_recv() {
            let v: serde_json::Value = serde_json::from_str(&m).unwrap();
            if v["t"] == "frame" && v["full"] == true {
                full = Some(v["state"].clone());
            }
        }
        let full = full.expect("вошедшему не пришёл полный кадр");
        assert_eq!(serde_json::Value::Object(merged), full, "сложенные кадры расходятся с полным");
    }

    /// Замер нагрузки: много партий на троих в харде идут по 20 секунд; сколько стоит шаг и сколько весит кадр.
    /// `cargo test --release --lib coop::tests::load_probe -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn load_probe() {
        let rooms = 60;
        let (hub, _, _) = hub();
        hub.set_max_rooms(1000);
        let mut ids = Vec::new();
        let mut rxs = Vec::new();
        for r in 0..rooms {
            let sitters: Vec<Sitter> = (0..3).map(|k| sitter(&format!("p{r}{k}"), &format!("c{r}{k}"))).collect();
            let mut sp = spec();
            sp.hard = true;
            sp.base.hard = true;
            let (id, _) = hub.create(sp, sitters[0].clone(), None).unwrap();
            for s in &sitters[1..] {
                hub.join(&id.to_string(), s.clone(), None).unwrap();
            }
            let mut conns = Vec::new();
            for s in &sitters {
                let (c, rx, _) = hub.connect(id, s.user).unwrap();
                conns.push(c);
                rxs.push(rx);
            }
            for (k, c) in conns.iter().enumerate() {
                hub.handle(id, *c, ClientMsg::Ready { seat: k as u8, ready: true }).unwrap();
            }
            hub.handle(id, conns[0], ClientMsg::Start).unwrap();
            hub.handle(id, conns[0], ClientMsg::NextWave).unwrap();
            ids.push(id);
        }
        let start = Instant::now();
        let mut worst = Duration::ZERO;
        for _ in 0..600 {
            for id in &ids {
                let t0 = Instant::now();
                hub.tick(*id);
                worst = worst.max(t0.elapsed());
            }
        }
        let total = start.elapsed();
        let (mut n, mut sum, mut max) = (0usize, 0usize, 0usize);
        for rx in &mut rxs {
            loop {
                match rx.try_recv() {
                    Ok(m) => {
                        if m.contains(r#""t":"frame""#) {
                            n += 1;
                            sum += m.len();
                            max = max.max(m.len());
                        }
                    }
                    Err(broadcast::error::TryRecvError::Lagged(_)) => {}
                    Err(_) => break,
                }
            }
        }
        println!(
            "{rooms} партий × 3 места, 600 шагов: всего {:?}, на шаг партии {:?}, худший шаг {:?}; кадров {n}, средний {} Б, наибольший {max} Б",
            total, total / (600 * rooms as u32), worst, sum / n.max(1)
        );
    }
}
