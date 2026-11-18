//! «Оборона работы» вместе: создание и вход (REST), соединение (WebSocket), награды за итог
//! (`coop.rs`, `TASKS-DEFENCE-MULTIPLAYER.md` этап D). Правил боя здесь нет: их исполняет движок
//! в `Hub`, а здесь — кто садится на место, какой картой и что получает в конце.

use super::*;
use crate::coop::{ClientMsg, EndReport, RoomSpec, RoomSummary, Sitter};
use crate::defence::*;
use axum::extract::ws::{Message, WebSocket};
use defence_core::Setup;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoopCreateRequest {
    pub figurine_id: Uuid,
    #[serde(default)]
    pub hard: bool,
    /// Своя карта; нет — карта гостя.
    #[serde(default)]
    pub card_id: Option<Uuid>,
    #[serde(default)]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoopJoinRequest {
    #[serde(default)]
    pub card_id: Option<Uuid>,
    #[serde(default)]
    pub password: Option<String>,
}

/// Смена карты места в ожидании: слаг карты и чьё место (своё или второе на этом экране).
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoopCardRequest {
    pub card: String,
    #[serde(default)]
    pub local: bool,
    /// Номер добавленного места этого экрана; без него — первое.
    #[serde(default)]
    pub seat: Option<usize>,
}

/// Какое добавленное место этого экрана имеется в виду; без номера — первое.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoopSeatRequest {
    #[serde(default)]
    pub seat: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CoopNameRequest {
    pub name: String,
    #[serde(default)]
    pub seat: Option<usize>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoopCreated {
    pub id: Uuid,
    pub code: String,
}

fn refusal(word: &str) -> AppError {
    AppError::BadRequest(format!("defence:{word}"))
}

impl AppService {
    async fn coop_open(&self) -> Result<DefenceSettings> {
        let settings = self.get_defence_settings().await?;
        if !settings.enabled || !settings.coop_enabled {
            return Err(refusal("coopOff"));
        }
        self.coop.set_max_rooms(usize::from(settings.coop_max_rooms.clamp(1, 200)));
        Ok(settings)
    }

    /// Человек, садящийся на место: имя, карта и опыт. Свою карту берёт только вошедший.
    async fn coop_sitter(&self, user_id: Uuid, name: &str, card_id: Option<Uuid>, skip: &[String], settings: &DefenceSettings) -> Result<Vec<Sitter>> {
        let guest = self.repo.user_is_guest(user_id).await?;
        let shelf = self.defence_shelf().await?;
        let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(24).collect();
        let mut out = Vec::new();
        if let (false, Some(id)) = (guest, card_id) {
            let owned = self.repo.list_owned_battle_cards(user_id).await?.into_iter().any(|o| o.card_id == id);
            let card = shelf.iter().find(|c| c.id.parse().ok() == Some(id)).filter(|_| owned).ok_or_else(|| refusal("badSquad"))?;
            let xp = self.defence_xp(user_id).await?.get(&id).copied().unwrap_or(0);
            out.push(Sitter { user: user_id, name: name.clone(), guest, member: member(card, xp, settings), card_slug: card.slug.clone(), card_id: Some(id), local: false });
        }
        // Запасные: карты гостя, на случай если выбранная уже занята в партии.
        for c in Self::guest_cards(settings, &shelf) {
            if skip.contains(&c.slug) || out.iter().any(|s| s.card_slug == c.slug) {
                continue;
            }
            out.push(Sitter { user: user_id, name: name.clone(), guest, member: member(c, 0, settings), card_slug: c.slug.clone(), card_id: None, local: false });
        }
        if out.is_empty() {
            return Err(refusal("noCards"));
        }
        Ok(out)
    }

    /// Создать совместную партию: создатель садится первым и становится организатором.
    pub async fn coop_create(&self, user_id: Uuid, name: &str, req: CoopCreateRequest) -> Result<CoopCreated> {
        let settings = self.coop_open().await?;
        self.check_rate_limit("coop_create", &user_id.to_string(), 20, 3600).await?;
        let work = self
            .repo
            .list_defence_works()
            .await?
            .into_iter()
            .find(|w| w.figurine_id == req.figurine_id && w.enabled)
            .ok_or_else(|| AppError::NotFound("No such defence work".into()))?;
        let material = read_material(&work.material).ok_or_else(|| refusal("badWork"))?;
        let guest = self.repo.user_is_guest(user_id).await?;
        // Хард открывает организатор: гостю он закрыт, остальным — победой в спокойном (или настройкой).
        if req.hard && (guest || (!settings.hard_open && !self.repo.defence_wins(user_id).await?.contains(&(work.figurine_id, false)))) {
            return Err(refusal("hardClosed"));
        }
        let unlocked = if guest { Vec::new() } else { super::defence::read_unlocks(&self.repo.defence_unlocks(user_id).await?) };
        let base = Setup {
            work: defence_core::WorkSpec { health: work.health, armor: work.armor, material },
            waves: (!settings.waves.is_empty()).then(|| settings.waves.clone()),
            balance: self.defence_balance().await?,
            hard: req.hard,
            room_percent: settings.camera_zoom,
            unlocked_items: unlocked.iter().filter_map(|u| if let Unlock::Item(i) = u { Some(i.clone()) } else { None }).collect(),
            unlocked_lands: unlocked.iter().filter_map(|u| if let Unlock::Land(l) = u { Some(l.clone()) } else { None }).collect(),
            unlocked_weapons: unlocked.iter().filter_map(|u| if let Unlock::Weapon(w) = u { Some(*w) } else { None }).collect(),
            ..Default::default()
        };
        let slug = self
            .repo
            .list_defence_figurines()
            .await
            .ok()
            .and_then(|l| l.into_iter().find(|f| f.id == work.figurine_id))
            .and_then(|f| f.slug)
            .unwrap_or_default();
        let sitter = self.coop_sitter(user_id, name, req.card_id, &[], &settings).await?.remove(0);
        let spec = RoomSpec { figurine_id: work.figurine_id, work_slug: slug, hard: req.hard, base };
        let (id, code) = self.coop.create(spec, sitter, req.password.clone()).map_err(refusal)?;
        self.coop.spawn_loop(id);
        Self::log_domain_event("defence_coop_created", "defence_coop", id, "ok");
        Ok(CoopCreated { id, code })
    }

    pub async fn coop_list(&self) -> Result<Vec<RoomSummary>> {
        self.coop_open().await?;
        Ok(self.coop.list())
    }

    /// Войти в партию по номеру или коду. Пароль считается попытками: больше тридцати за десять минут не пускает.
    pub async fn coop_join(&self, user_id: Uuid, name: &str, key: &str, req: CoopJoinRequest) -> Result<Uuid> {
        let settings = self.coop_open().await?;
        self.check_rate_limit("coop_join", &user_id.to_string(), 30, 600).await?;
        let mut last = "coopNoRoom";
        for sitter in self.coop_sitter(user_id, name, req.card_id, &[], &settings).await? {
            match self.coop.join(key, sitter, req.password.as_deref()) {
                Ok(id) => return Ok(id),
                // Выбранная карта занята — пробуем следующую из запасных.
                Err("coopCardTaken") => last = "coopCardTaken",
                Err(why) => return Err(refusal(why)),
            }
        }
        Err(refusal(last))
    }

    /// Ещё одно место на этом экране: карта гостя, без своей учётной записи. Номер к имени дописывает хаб.
    pub async fn coop_add_local(&self, user_id: Uuid, owner_name: &str, room: Uuid) -> Result<()> {
        let settings = self.coop_open().await?;
        let shelf = self.defence_shelf().await?;
        let mut last = "noCards";
        for c in Self::guest_cards(&settings, &shelf) {
            let sitter = Sitter { user: user_id, name: owner_name.split_whitespace().next().map(|n| n.chars().take(20).collect::<String>()).unwrap_or_default(), guest: true, member: member(c, 0, &settings), card_slug: c.slug.clone(), card_id: None, local: true };
            match self.coop.add_local(room, user_id, sitter) {
                Ok(()) => return Ok(()),
                Err("coopCardTaken") => last = "coopCardTaken",
                Err(why) => return Err(refusal(why)),
            }
        }
        Err(refusal(last))
    }

    /// Убрать добавленное место этого экрана (в ожидании).
    pub async fn coop_remove_local(&self, user_id: Uuid, room: Uuid, seat: Option<usize>) -> Result<()> {
        self.coop_open().await?;
        self.coop.remove_local(room, user_id, seat).map_err(refusal)
    }

    /// Имя добавленного места этого экрана: пробелы сжимаются, длина до 24 знаков, пустое не берётся.
    pub async fn coop_rename_local(&self, user_id: Uuid, room: Uuid, seat: Option<usize>, name: &str) -> Result<()> {
        self.coop_open().await?;
        let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(24).collect();
        if name.is_empty() {
            return Err(refusal("badName"));
        }
        self.coop.rename_local(room, user_id, seat, name).map_err(refusal)
    }

    /// Сменить карту места в ожидании. Карты гостя доступны любому месту; свою карту берёт только вошедший
    /// игрок: на своё место — с её уровнем (опыт идёт ей), на добавленное место этого экрана — без уровня
    /// (опыт 0, номер своей карты не пишется: добавленное место наград не получает).
    pub async fn coop_set_card(&self, user_id: Uuid, room: Uuid, req: CoopCardRequest) -> Result<()> {
        let settings = self.coop_open().await?;
        let shelf = self.defence_shelf().await?;
        let card = shelf.iter().find(|c| c.slug == req.card).ok_or_else(|| refusal("badSquad"))?;
        let common = Self::guest_cards(&settings, &shelf).iter().any(|c| c.slug == card.slug);
        let (xp, card_id) = if common {
            (0, None)
        } else {
            let id: Uuid = card.id.parse().map_err(|_| refusal("badSquad"))?;
            let owned = !self.repo.user_is_guest(user_id).await?
                && self.repo.list_owned_battle_cards(user_id).await?.into_iter().any(|o| o.card_id == id);
            if !owned {
                return Err(refusal("notYourCard"));
            }
            if req.local { (0, None) } else { (self.defence_xp(user_id).await?.get(&id).copied().unwrap_or(0), Some(id)) }
        };
        let sitter = Sitter { user: user_id, name: String::new(), guest: false, member: member(card, xp, &settings), card_slug: card.slug.clone(), card_id, local: req.local };
        self.coop.set_card(room, user_id, req.local, req.seat, sitter).map_err(refusal)
    }

    /// Соединение игрока: первое сообщение — `{"t":"hello","token":"…"}` (ключ в адрес не кладём).
    pub async fn coop_socket(&self, room: Uuid, mut socket: WebSocket) {
        let hello = tokio::time::timeout(std::time::Duration::from_secs(10), socket.recv()).await;
        let token = match hello {
            Ok(Some(Ok(Message::Text(t)))) => serde_json::from_str::<serde_json::Value>(&t).ok().and_then(|v| v["token"].as_str().map(String::from)),
            _ => None,
        };
        let user = match token {
            Some(t) => self.get_player_from_session(&t).await.ok(),
            None => None,
        };
        let Some(user) = user else {
            let _ = socket.send(Message::Text(r#"{"t":"err","why":"unauthorized"}"#.into())).await;
            return;
        };
        let (conn, mut rx, first) = match self.coop.connect(room, user.id) {
            Ok(x) => x,
            Err(why) => {
                let _ = socket.send(Message::Text(format!(r#"{{"t":"err","why":"{why}"}}"#))).await;
                return;
            }
        };
        let _ = socket.send(Message::Text(first)).await;
        let mut ping = tokio::time::interval(std::time::Duration::from_secs(15));
        // Браузер отвечает на ping сам: тишина дольше 45 секунд — сеть пропала без закрытия, место освобождается для ИИ.
        let mut heard = std::time::Instant::now();
        loop {
            tokio::select! {
                m = rx.recv() => match m {
                    Ok(text) => {
                        if socket.send(Message::Text(text.to_string())).await.is_err() {
                            break;
                        }
                    }
                    // Клиент не успевал: следующий кадр партии идёт полным, иначе пропущенные изменения не вернулись бы.
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => self.coop.force_full(room),
                    Err(_) => break,
                },
                m = socket.recv() => match m.inspect(|_| heard = std::time::Instant::now()) {
                    Some(Ok(Message::Text(t))) => match serde_json::from_str::<ClientMsg>(&t) {
                        Ok(msg) => {
                            if let Err(why) = self.coop.handle(room, conn, msg) {
                                let _ = socket.send(Message::Text(format!(r#"{{"t":"err","why":"{why}"}}"#))).await;
                            }
                        }
                        Err(_) => {
                            let _ = socket.send(Message::Text(r#"{"t":"err","why":"badMessage"}"#.into())).await;
                        }
                    },
                    Some(Ok(Message::Close(_))) | None | Some(Err(_)) => break,
                    _ => {}
                },
                _ = ping.tick() => {
                    if heard.elapsed() > std::time::Duration::from_secs(45) || socket.send(Message::Ping(Vec::new())).await.is_err() {
                        break;
                    }
                }
            }
        }
        self.coop.disconnect(room, conn);
    }

    /// Фоновая задача «Вместе»: поднимает партии из базы после перезапуска, пишет партии между волнами
    /// и превращает итоги в пыль и опыт. Очередь берёт один раз.
    pub fn start_coop(&self) {
        let Some(mut rx) = self.coop_reports.try_lock().ok().and_then(|mut g| g.take()) else { return };
        let svc = self.clone();
        tokio::spawn(async move {
            match svc.repo.load_open_coop_rooms().await {
                Ok(rows) => {
                    for row in rows {
                        match serde_json::from_value::<crate::coop::SavedRoom>(row) {
                            Ok(saved) => svc.coop.restore(saved),
                            Err(e) => tracing::warn!(target: "gotiga_server::domain", error = %e, "defence coop room not restored"),
                        }
                    }
                }
                Err(e) => tracing::warn!(target: "gotiga_server::domain", error = %e, "defence coop rooms not loaded"),
            }
            while let Some(event) = rx.recv().await {
                match event {
                    crate::coop::CoopEvent::Save(saved) => {
                        let id = saved.id;
                        match serde_json::to_value(&*saved) {
                            Ok(v) => {
                                if let Err(e) = svc.repo.save_coop_room(id, &v).await {
                                    tracing::warn!(target: "gotiga_server::domain", room = %id, error = %e, "defence coop room not saved");
                                }
                            }
                            Err(e) => tracing::warn!(target: "gotiga_server::domain", room = %id, error = %e, "defence coop room not serialised"),
                        }
                    }
                    crate::coop::CoopEvent::End(report) => {
                        // Выплата идемпотентна (одна на человека и партию): неудачу повторяем, оплаченное не удвоится.
                        for attempt in 0..3u64 {
                            match svc.coop_pay(&report).await {
                                Ok(()) => break,
                                Err(e) => {
                                    tracing::warn!(target: "gotiga_server::domain", room = %report.room, attempt, error = %e, "defence coop rewards not paid");
                                    tokio::time::sleep(std::time::Duration::from_secs(2 << attempt)).await;
                                }
                            }
                        }
                        let _ = svc.repo.finish_coop_room(report.room).await;
                    }
                }
            }
        });
    }

    /// Смотреть партию: те же снимки, управлять нельзя. Первое сообщение — `{"t":"hello","token":"…","password":"…"}`.
    pub async fn coop_watch_socket(&self, room: Uuid, mut socket: WebSocket) {
        let hello = tokio::time::timeout(std::time::Duration::from_secs(10), socket.recv()).await;
        let (token, password) = match hello {
            Ok(Some(Ok(Message::Text(t)))) => {
                let v = serde_json::from_str::<serde_json::Value>(&t).unwrap_or_default();
                (v["token"].as_str().map(String::from), v["password"].as_str().map(String::from))
            }
            _ => (None, None),
        };
        let user = match token {
            Some(t) => self.get_player_from_session(&t).await.ok(),
            None => None,
        };
        // Пароль нельзя подбирать через просмотр: попытки считаются по человеку так же, как при входе.
        let ok = match &user {
            Some(u) => self.check_rate_limit("coop_watch", &u.id.to_string(), 30, 600).await.is_ok(),
            None => false,
        };
        if !ok {
            let _ = socket.send(Message::Text(r#"{"t":"err","why":"unauthorized"}"#.into())).await;
            return;
        }
        let (mut rx, first) = match self.coop.watch(room, password.as_deref()) {
            Ok(x) => x,
            Err(why) => {
                let _ = socket.send(Message::Text(format!(r#"{{"t":"err","why":"{why}"}}"#))).await;
                return;
            }
        };
        let _ = socket.send(Message::Text(first)).await;
        loop {
            tokio::select! {
                m = rx.recv() => match m {
                    Ok(text) => {
                        if socket.send(Message::Text(text.to_string())).await.is_err() {
                            break;
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => self.coop.force_full(room),
                    Err(_) => break,
                },
                // Зритель ничего не шлёт: любое сообщение, кроме ответа на ping, закрывает соединение.
                m = socket.recv() => match m {
                    Some(Ok(Message::Pong(_) | Message::Ping(_))) => {}
                    _ => break,
                },
            }
        }
        self.coop.unwatch(room);
    }

    /// Идущие партии и закрытие — для админки.
    pub fn coop_admin_list(&self) -> Vec<serde_json::Value> {
        self.coop.admin_list()
    }

    pub fn coop_admin_close(&self, room: Uuid) {
        self.coop.close(room);
    }

    /// Награды за совместную партию: каждому вошедшему месту — остаток пыли и опыт его карты, меньше, чем в одиночной
    /// (`coop.dustPercent`, `coop.xpPercent`), в пределах суточного предела режима. Гостю и второму месту на экране ничего.
    pub async fn coop_pay(&self, r: &EndReport) -> Result<()> {
        let settings = self.get_defence_settings().await?;
        let bal = self.defence_balance().await?;
        let mut failed = 0;
        for seat in r.seats.iter().filter(|s| !s.guest && !s.local) {
            // Каждое место платится отдельно: сбой одного не оставляет остальных без награды.
            let res: Result<()> = async {
                let dust = (i64::from(seat.dust_left.max(0)) * i64::from(bal.coop.dust_percent.max(0)) / 100) as i32;
                // Опыт: столько же за каждую пройденную волну, как в одиночной, но с множителем режима.
                let total: u32 = (0..r.cleared).map(defence_core::level::wave_xp).sum();
                let xp = seat.card_id.map(|id| (id, (total * bal.coop.xp_percent.max(0) as u32 / 100) as i32));
                // Победа открывает хард и печать, как в одиночной: первая победа вошедшего на этой работе.
                let win = if r.won {
                    let have = super::defence::read_unlocks(&self.repo.defence_unlocks(seat.user).await?);
                    Some((r.figurine_id, r.hard, next_unlock(&have).map(|u| { let (k, v) = u.row(); (k.to_string(), v) })))
                } else {
                    None
                };
                let best = Some((r.figurine_id, r.hard, r.stars, i16::from(r.cleared)));
                let (given, first_win) = self.repo.finish_coop_seat(seat.user, r.room, dust, settings.daily_dust_cap, xp, win, best).await?;
                Self::log_domain_event("defence_coop_paid", "defence_coop", r.room, if first_win { "first_win" } else if given > 0 { "dust" } else { "none" });
                Ok(())
            }
            .await;
            if let Err(e) = res {
                failed += 1;
                tracing::warn!(target: "gotiga_server::domain", room = %r.room, user = %seat.user, error = %e, "defence coop seat not paid");
            }
        }
        if failed > 0 { Err(AppError::BadRequest(format!("defence:coopPayFailed:{failed}"))) } else { Ok(()) }
    }
}
