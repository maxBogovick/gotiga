//! «Оборона работы»: начало партии, команды между волнами, переигровка волны,
//! пыль и опыт в конце (`defence.rs`, TASKS-WORK-DEFENCE.md § 3.3).
//!
//! Сервер хранит состояние движка между волнами. Команды между волнами он
//! применяет сам тем же кодом (`defence_core::command`), а волну переигрывает
//! по присланной записи нажатий (`replay::play_wave`): его итог — единственный.

use super::*;
use crate::db::defence::WaveWrite;
use crate::defence::*;
use defence_core::balance::Balance;
use defence_core::{Phase, Setup, State};

/// Строка без переводов строк и лишних пробелов, не длиннее `max` знаков.
fn clean_line(text: &str, max: usize) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(max).collect()
}

fn bad(word: &str) -> AppError {
    AppError::BadRequest(format!("defence:{word}"))
}

/// Побитые вредители партии по виду: имя вида (как в записи) и число.
fn killed_by_kind(s: &State) -> Vec<(String, i32)> {
    s.stats
        .killed
        .iter()
        .filter_map(|(k, n)| {
            let name = serde_json::to_value(k).ok()?.as_str()?.to_string();
            Some((name, i32::try_from(*n).unwrap_or(i32::MAX)))
        })
        .collect()
}

fn read_state(run: &DefenceRun) -> Result<State> {
    serde_json::from_str(&run.state)
        .map(defence_core::fill_trees)
        .map_err(|_| AppError::Internal("Defence state will not read".into()))
}

fn write_json<T: serde::Serialize>(v: &T) -> Result<String> {
    serde_json::to_string(v).map_err(|_| AppError::Internal("Defence state will not serialise".into()))
}


fn read_unlocks(rows: &[(String, String)]) -> Vec<Unlock> {
    rows.iter().filter_map(|(k, v)| Unlock::from_row(k, v)).collect()
}

impl AppService {
    pub async fn get_defence_settings(&self) -> Result<DefenceSettings> {
        let saved: DefenceSettings =
            parse_json_setting("battle_defence", self.repo.get_setting("battle_defence").await?)?;
        Ok(saved.clamped())
    }

    pub async fn save_defence_settings(&self, settings: DefenceSettings) -> Result<DefenceSettings> {
        let before = self.get_defence_settings().await?;
        let clean = settings.clamped();
        self.repo.upsert_setting("battle_defence", &write_json(&clean)?).await?;
        // Журнал по разделам: что именно изменилось, а не вся настройка целиком.
        let basic = |s: &DefenceSettings| {
            serde_json::json!({
                "enabled": s.enabled,
                "dailyDustCap": s.daily_dust_cap,
                "guestWaves": s.guest_waves,
                "guestCards": s.guest_cards,
            })
        };
        if basic(&before) != basic(&clean) {
            self.log_defence_change("settings", "", &basic(&before), &basic(&clean)).await?;
        }
        if before.waves != clean.waves {
            self.log_defence_change("waves", "", &before.waves, &clean.waves).await?;
        }
        if before.images != clean.images {
            self.log_defence_change("pictures", "", &before.images, &clean.images).await?;
        }
        Ok(clean)
    }

    /// Строка журнала правок; хранится последних 500.
    async fn log_defence_change<T: serde::Serialize, U: serde::Serialize>(
        &self,
        section: &str,
        subject: &str,
        before: &T,
        after: &U,
    ) -> Result<()> {
        self.repo.add_defence_change(section, subject, &write_json(before)?, &write_json(after)?, 500).await
    }

    pub async fn admin_defence_changes(&self, limit: i64) -> Result<Vec<DefenceChangeDto>> {
        let read = |text: &str| serde_json::from_str(text).unwrap_or(serde_json::Value::Null);
        Ok(self
            .repo
            .list_defence_changes(limit.clamp(1, 500))
            .await?
            .into_iter()
            .map(|r| DefenceChangeDto {
                id: r.id,
                section: r.section,
                subject: r.subject,
                author: r.author,
                created_at: r.created_at,
                before: read(&r.before_json),
                after: read(&r.after_json),
            })
            .collect())
    }

    /// Текущие числа режима (настройка `battle_defence_balance`); нет — по
    /// умолчанию. Числа читаются в жёстких пределах.
    pub async fn defence_balance(&self) -> Result<Balance> {
        let saved: Balance =
            parse_json_setting("battle_defence_balance", self.repo.get_setting("battle_defence_balance").await?)?;
        Ok(saved.clamped())
    }

    fn balance_presets(&self, own: Vec<BalancePresetRow>) -> Vec<BalancePresetDto> {
        let mut out = builtin_presets();
        out.extend(own.into_iter().filter_map(|r| {
            serde_json::from_str::<Balance>(&r.balance).ok().map(|b| BalancePresetDto {
                id: r.id.to_string(),
                name: r.name,
                builtin: false,
                balance: b.clamped(),
            })
        }));
        out
    }

    /// Всё для раздела «Баланс» в админке.
    pub async fn admin_defence_balance(&self) -> Result<BalanceView> {
        let history = self.repo.list_defence_balance_history(BALANCE_HISTORY_KEEP).await?;
        let own = self.repo.list_defence_balance_presets().await?;
        Ok(BalanceView {
            balance: self.defence_balance().await?,
            fields: Balance::fields(),
            current_id: history.first().map(|h| h.id),
            history,
            presets: self.balance_presets(own),
        })
    }

    async fn write_defence_balance(&self, balance: &Balance, note: &str, author: &str) -> Result<i64> {
        let text = write_json(balance)?;
        self.repo.upsert_setting("battle_defence_balance", &text).await?;
        self.repo
            .add_defence_balance_history(&text, &clean_line(note, 300), &clean_line(author, 60), changed_numbers(balance), BALANCE_HISTORY_KEEP)
            .await
    }

    pub async fn admin_save_defence_balance(&self, req: SaveBalanceRequest) -> Result<SaveBalanceResult> {
        let parsed = parse_balance(&req.balance).map_err(bad)?;
        let author = req.author.as_deref().filter(|a| !a.trim().is_empty()).unwrap_or("admin");
        let id = self.write_defence_balance(&parsed.balance, &req.note, author).await?;
        Ok(SaveBalanceResult {
            saved: parsed.balance,
            id,
            unknown: parsed.unknown,
            clamped: parsed.clamped,
            warnings: parsed.warnings,
        })
    }

    /// Вернуть числа из записи истории: это новое сохранение, прежняя запись
    /// остаётся.
    pub async fn admin_rollback_defence_balance(&self, id: i64) -> Result<SaveBalanceResult> {
        let raw = self
            .repo
            .get_defence_balance_history(id)
            .await?
            .ok_or_else(|| AppError::NotFound("No such balance record".into()))?;
        let value: serde_json::Value =
            serde_json::from_str(&raw).map_err(|_| AppError::Internal("Balance record will not read".into()))?;
        let parsed = parse_balance(&value).map_err(bad)?;
        let new_id = self.write_defence_balance(&parsed.balance, &format!("rollback to #{id}"), "admin").await?;
        Ok(SaveBalanceResult {
            saved: parsed.balance,
            id: new_id,
            unknown: parsed.unknown,
            clamped: parsed.clamped,
            warnings: parsed.warnings,
        })
    }

    pub async fn admin_defence_balance_record(&self, id: i64) -> Result<Balance> {
        let raw = self
            .repo
            .get_defence_balance_history(id)
            .await?
            .ok_or_else(|| AppError::NotFound("No such balance record".into()))?;
        Ok(serde_json::from_str::<Balance>(&raw)
            .map_err(|_| AppError::Internal("Balance record will not read".into()))?
            .clamped())
    }

    pub async fn admin_save_defence_balance_preset(&self, req: SaveBalancePreset) -> Result<Vec<BalancePresetDto>> {
        let name = clean_line(&req.name, 60);
        if name.is_empty() {
            return Err(bad("badName"));
        }
        let parsed = parse_balance(&req.balance).map_err(bad)?;
        self.repo.save_defence_balance_preset(&name, &write_json(&parsed.balance)?).await?;
        Ok(self.balance_presets(self.repo.list_defence_balance_presets().await?))
    }

    pub async fn admin_delete_defence_balance_preset(&self, id: Uuid) -> Result<Vec<BalancePresetDto>> {
        if !self.repo.delete_defence_balance_preset(id).await? {
            return Err(AppError::NotFound("No such balance preset".into()));
        }
        Ok(self.balance_presets(self.repo.list_defence_balance_presets().await?))
    }

    async fn defence_trees(&self) -> Result<std::collections::HashMap<Uuid, defence_core::tree::Tree>> {
        Ok(self
            .repo
            .list_defence_trees()
            .await?
            .into_iter()
            .filter_map(|(id, raw)| serde_json::from_str(&raw).ok().map(|t| (id, t)))
            .collect())
    }

    async fn defence_xp(&self, user_id: Uuid) -> Result<std::collections::HashMap<Uuid, u32>> {
        Ok(self.repo.defence_levels(user_id).await?.into_iter().map(|(id, xp)| (id, xp.max(0) as u32)).collect())
    }

    /// Карты, которые выходят в «Обороне работы»: те же, что выходят на поле.
    async fn defence_shelf(&self) -> Result<Vec<BattleCardDto>> {
        Ok(self
            .list_battle_cards_public()
            .await?
            .into_iter()
            .filter(crate::battles::can_take_the_field)
            .collect())
    }

    /// Отряд гостя: слаги из настроек, иначе три карты первого ранга.
    fn guest_cards<'a>(settings: &DefenceSettings, shelf: &'a [BattleCardDto]) -> Vec<&'a BattleCardDto> {
        let chosen: Vec<&BattleCardDto> = settings
            .guest_cards
            .iter()
            .filter_map(|slug| shelf.iter().find(|c| &c.slug == slug))
            .collect();
        if chosen.len() == SQUAD {
            return chosen;
        }
        let all: Vec<&BattleCardDto> = shelf.iter().collect();
        guest_squad(&all)
    }

    async fn defence_run_dto(&self, run: &DefenceRun, shelf: Option<&[BattleCardDto]>) -> Result<DefenceRunDto> {
        let squad = read_squad(&run.squad);
        let owned_shelf;
        let shelf = match shelf {
            Some(s) => s,
            None => {
                owned_shelf = self.defence_shelf().await?;
                &owned_shelf
            }
        };
        // Через `State`, а не как есть: партии, сохранённые до того, как зерно
        // стало строкой, хранят его числом, а страница число такой длины
        // читает неточно.
        let state = serde_json::to_value(read_state(run)?)
            .map_err(|_| AppError::Internal("Defence state will not serialise".into()))?;
        let slugs = run_slugs(run, shelf);
        Ok(DefenceRunDto {
            id: run.id,
            figurine_id: run.figurine_id,
            hard: run.hard,
            guest: run.guest,
            status: run.status.clone(),
            state,
            squad: squad.iter().map(SquadSlot::own).collect(),
            squad_slugs: slugs,
            paid_dust: run.paid_dust,
            unlocked: None,
            level_ups: Vec::new(),
            mismatch: false,
        })
    }

    /// Всё для страницы: рубильник, работы, свои карты и уровни, открытое,
    /// незаконченная партия. Без имени — только работы и отряд гостя.
    pub async fn defence_home(&self, user_id: Option<Uuid>) -> Result<DefenceHomeDto> {
        let settings = self.get_defence_settings().await?;
        let shelf = self.defence_shelf().await?;
        let guest = match user_id {
            Some(id) => self.repo.user_is_guest(id).await?,
            None => true,
        };
        let wins = match user_id {
            Some(id) => self.repo.defence_wins(id).await?,
            None => Vec::new(),
        };
        let bests = match user_id {
            Some(id) if !guest => self.repo.defence_bests(id).await?,
            _ => Vec::new(),
        };
        let works = if settings.enabled {
            self.repo
                .list_defence_works()
                .await?
                .into_iter()
                .filter(|w| w.enabled)
                .map(|w| DefenceWorkDto {
                    figurine_id: w.figurine_id,
                    health: w.health,
                    armor: w.armor,
                    material: w.material.clone(),
                    won: wins.contains(&(w.figurine_id, false)),
                    won_hard: wins.contains(&(w.figurine_id, true)),
                    best_endless: bests.iter().find(|(f, _)| *f == w.figurine_id).map(|(_, n)| i32::from(*n)),
                })
                .collect()
        } else {
            Vec::new()
        };
        let bestiary = match user_id {
            Some(id) if !guest => self.repo.defence_bestiary(id).await?,
            _ => Vec::new(),
        };
        let (own_cards, levels, unlocked, current, dust_room) = match user_id {
            Some(id) if !guest => {
                let owned: std::collections::HashSet<Uuid> =
                    self.repo.list_owned_battle_cards(id).await?.into_iter().map(|o| o.card_id).collect();
                let own: Vec<Uuid> =
                    shelf.iter().filter_map(|c| c.id.parse().ok()).filter(|id| owned.contains(id)).collect();
                let xp = self.defence_xp(id).await?;
                let levels = own
                    .iter()
                    .map(|card_id| {
                        let xp = xp.get(card_id).copied().unwrap_or(0);
                        let level = defence_core::tree::level_for(xp);
                        DefenceCardLevel {
                            card_id: *card_id,
                            xp,
                            level,
                            next_xp: (level < defence_core::tree::LEVEL_MAX)
                                .then(|| defence_core::tree::xp_for(level + 1)),
                        }
                    })
                    .collect();
                let unlocked = read_unlocks(&self.repo.defence_unlocks(id).await?);
                let current = match self.repo.find_active_defence_run(id).await? {
                    Some(run) => {
                        let run = self.sync_defence_levels(run, id).await?;
                        Some(self.defence_run_dto(&run, Some(&shelf)).await?)
                    }
                    None => None,
                };
                let room = self.repo.defence_dust_room(id, settings.daily_dust_cap).await?;
                (own, levels, unlocked, current, room)
            }
            Some(id) => {
                let current = match self.repo.find_active_defence_run(id).await? {
                    Some(run) => Some(self.defence_run_dto(&run, Some(&shelf)).await?),
                    None => None,
                };
                (Vec::new(), Vec::new(), Vec::new(), current, 0)
            }
            None => (Vec::new(), Vec::new(), Vec::new(), None, 0),
        };
        Ok(DefenceHomeDto {
            enabled: settings.enabled,
            works,
            guest,
            guest_waves: settings.guest_waves,
            guest_cards: Self::guest_cards(&settings, &shelf).iter().map(|c| c.slug.clone()).collect(),
            own_cards,
            levels,
            unlocked,
            current,
            images: settings.images.clone(),
            daily_dust_cap: settings.daily_dust_cap,
            dust_room,
            bestiary,
        })
    }

    /// Начать партию — или вернуть незаконченную.
    pub async fn start_defence_run(&self, user_id: Uuid, req: StartDefenceRequest) -> Result<DefenceRunDto> {
        if let Some(open) = self.repo.find_active_defence_run(user_id).await? {
            let open = self.sync_defence_levels(open, user_id).await?;
            return self.defence_run_dto(&open, None).await;
        }
        let settings = self.get_defence_settings().await?;
        if !settings.enabled {
            return Err(bad("off"));
        }
        let work = self
            .repo
            .list_defence_works()
            .await?
            .into_iter()
            .find(|w| w.figurine_id == req.figurine_id && w.enabled)
            .ok_or_else(|| AppError::NotFound("No such defence work".into()))?;
        let material = read_material(&work.material).ok_or_else(|| bad("badWork"))?;
        let guest = self.repo.user_is_guest(user_id).await?;
        let shelf = self.defence_shelf().await?;
        let trees = self.defence_trees().await?;
        let tree_of = |c: &BattleCardDto| c.id.parse().ok().and_then(|id: Uuid| trees.get(&id).copied());

        let size = req.squad_size.map_or(SQUAD, usize::from);
        if !(1..=SQUAD).contains(&size) {
            return Err(bad("badSquad"));
        }
        // Места отряда: свои карты по выбору, недостающие — из отряда гостя.
        let mut picked: Vec<(Option<Uuid>, &BattleCardDto)> = Vec::new();
        let (xp, unlocked) = if guest {
            (Default::default(), Vec::new())
        } else {
            let owned: std::collections::HashSet<Uuid> =
                self.repo.list_owned_battle_cards(user_id).await?.into_iter().map(|o| o.card_id).collect();
            let mut seen = std::collections::HashSet::new();
            for id in req.card_ids.iter().copied().filter(|id| seen.insert(*id)) {
                let card = shelf
                    .iter()
                    .find(|c| c.id.parse().ok() == Some(id))
                    .filter(|_| owned.contains(&id))
                    .ok_or_else(|| bad("badSquad"))?;
                picked.push((Some(id), card));
            }
            if picked.len() > size {
                return Err(bad("badSquad"));
            }
            (self.defence_xp(user_id).await?, read_unlocks(&self.repo.defence_unlocks(user_id).await?))
        };
        for c in Self::guest_cards(&settings, &shelf) {
            if picked.len() >= size {
                break;
            }
            if !picked.iter().any(|(_, p)| p.id == c.id) {
                picked.push((None, c));
            }
        }
        if picked.len() < size {
            return Err(bad("noCards"));
        }
        if (req.endless || req.condition.is_some())
            && (guest || (req.endless && !self.repo.defence_wins(user_id).await?.contains(&(work.figurine_id, false))))
        {
            return Err(bad(if req.endless { "endlessClosed" } else { "conditionClosed" }));
        }
        if req.hard && (guest || !self.repo.defence_wins(user_id).await?.contains(&(work.figurine_id, false))) {
            return Err(bad("hardClosed"));
        }

        let squad: Vec<defence_core::Member> = picked
            .iter()
            .map(|(id, c)| {
                let xp = id.and_then(|id| xp.get(&id).copied()).unwrap_or(0);
                member(c, xp, tree_of(c), settings.tree_v2, settings.tree_v3)
            })
            .collect();
        let seed = Uuid::new_v4().as_u128() as u64;
        let setup = Setup {
            seed,
            work: defence_core::WorkSpec { health: work.health, armor: work.armor, material },
            squad,
            waves: (!settings.waves.is_empty()).then(|| settings.waves.clone()),
            balance: self.defence_balance().await?,
            hard: req.hard && !guest,
            endless: req.endless && !guest,
            condition: req.condition.filter(|_| !guest),
            wave_limit: guest.then_some(settings.guest_waves),
            unlocked_items: unlocked
                .iter()
                .filter_map(|u| match u {
                    Unlock::Item(i) => Some(*i),
                    _ => None,
                })
                .collect(),
            unlocked_lands: unlocked
                .iter()
                .filter_map(|u| match u {
                    Unlock::Land(l) => Some(*l),
                    _ => None,
                })
                .collect(),
        };
        let state = defence_core::new_game(&setup);
        let ids: Vec<SquadSlot> = picked
            .iter()
            .map(|(id, c)| SquadSlot { card_id: id.or_else(|| c.id.parse().ok()), loaned: id.is_none() })
            .collect();
        let run = match self
            .repo
            .insert_defence_run(
                user_id,
                work.figurine_id,
                setup.hard,
                guest,
                seed as i64,
                &write_json(&state)?,
                &write_json(&ids)?,
            )
            .await?
        {
            Some(run) => run,
            None => self
                .repo
                .find_active_defence_run(user_id)
                .await?
                .ok_or_else(|| AppError::Internal("Defence run will not start".into()))?,
        };
        Self::log_domain_event("defence_run_started", "defence_run", run.id, "ok");
        self.defence_run_dto(&run, Some(&shelf)).await
    }

    /// Уровень своих карт в незаконченной партии — по всему опыту из базы.
    /// Опыт за волну меняет уровень сразу, а партии, начатые раньше этого
    /// правила, хранят уровень старта. Только между волнами: переигровка
    /// следующей волны начинается с сохранённого здесь состояния.
    async fn sync_defence_levels(&self, run: DefenceRun, user_id: Uuid) -> Result<DefenceRun> {
        if run.guest || run.status != STATUS_ACTIVE {
            return Ok(run);
        }
        let mut state = read_state(&run)?;
        if state.phase != Phase::Ready {
            return Ok(run);
        }
        let xp = self.defence_xp(user_id).await?;
        let before: Vec<u8> = state.squad.iter().map(|f| f.card.level).collect();
        for (slot, s) in read_squad(&run.squad).iter().enumerate() {
            let Some(id) = s.own() else { continue };
            let level = defence_core::tree::level_for(xp.get(&id).copied().unwrap_or(0));
            defence_core::level_up(&mut state, slot as u8, level);
        }
        if state.squad.iter().map(|f| f.card.level).eq(before) {
            return Ok(run);
        }
        let squad = run.squad.clone();
        Ok(self.repo.save_defence_between(&run, &write_json(&state)?, &squad).await?.unwrap_or(run))
    }

    async fn active_defence_run(&self, user_id: Uuid, id: Uuid) -> Result<DefenceRun> {
        let run = self.repo.get_defence_run(id, user_id).await?;
        if run.status != STATUS_ACTIVE {
            return Err(bad("finished"));
        }
        Ok(run)
    }

    /// Команда между волнами: награда, «Магазин», дерево, земля, починка,
    /// лечение, замена помощника.
    pub async fn defence_command(&self, user_id: Uuid, id: Uuid, req: DefenceCommandRequest) -> Result<DefenceRunDto> {
        let run = self.active_defence_run(user_id, id).await?;
        let run = self.sync_defence_levels(run, user_id).await?;
        let state = read_state(&run)?;
        let mut squad = read_squad(&run.squad);
        let shelf = self.defence_shelf().await?;
        let cmd = match (req.command, req.replace) {
            (_, Some(r)) => {
                if run.guest {
                    return Err(bad("guestCannotReplace"));
                }
                let owned = self.repo.list_owned_battle_cards(user_id).await?;
                if !owned.iter().any(|o| o.card_id == r.card_id) || squad.iter().any(|s| s.card_id == Some(r.card_id)) {
                    return Err(bad("badSquad"));
                }
                let card = shelf.iter().find(|c| c.id.parse().ok() == Some(r.card_id)).ok_or_else(|| bad("badSquad"))?;
                let xp = self.defence_xp(user_id).await?.get(&r.card_id).copied().unwrap_or(0);
                let tree = self.defence_trees().await?.get(&r.card_id).copied();
                if let Some(slot) = squad.get_mut(r.slot as usize).filter(|_| r.slot > 0) {
                    *slot = SquadSlot { card_id: Some(r.card_id), loaned: false };
                }
                defence_core::Command::Replace { slot: r.slot, card: member(card, xp, tree, state.squad.first().is_some_and(|f| f.card.is_v2()), state.squad.first().is_some_and(|f| f.card.is_v3())) }
            }
            (Some(defence_core::Command::Replace { .. }), None) => return Err(bad("badCommand")),
            (Some(c), None) => c,
            (None, None) => return Err(bad("badCommand")),
        };
        let (next, _) = defence_core::command(state, &cmd).map_err(bad)?;
        let saved = self
            .repo
            .save_defence_between(&run, &write_json(&next)?, &write_json(&squad)?)
            .await?
            .ok_or_else(|| bad("stale"))?;
        self.defence_run_dto(&saved, Some(&shelf)).await
    }

    /// Конец волны: переиграть запись, записать итог, опыт, а в конце партии —
    /// пыль, победу и открытое печатью.
    pub async fn defence_wave(&self, user_id: Uuid, id: Uuid, req: WaveRequest) -> Result<DefenceRunDto> {
        let run = self.repo.get_defence_run(id, user_id).await?;
        let before = read_state(&run)?;
        // Повтор волны, которая уже записана: ответ на первый запрос
        // потерялся. Переигрывать её по следующей волне нельзя — отдать партию.
        if req.wave.is_some_and(|w| run.status != STATUS_ACTIVE || w < before.wave) {
            return self.defence_run_dto(&run, None).await;
        }
        if run.status != STATUS_ACTIVE {
            return Err(bad("finished"));
        }
        if before.phase != Phase::Ready {
            return Err(bad("notBetweenWaves"));
        }
        let wave = before.wave;
        // Переигровка — до 4 минут шагов с десятками вредителей: на отдельном
        // потоке, чтобы не держать поток, который обслуживает запросы.
        let (start, log) = (before.clone(), req.log.clone());
        let (mut after, events) = tokio::task::spawn_blocking(move || defence_core::replay::play_wave(start, &log))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?
            .map_err(bad)?;
        let won_wave = events.iter().any(|e| matches!(e, defence_core::Event::WaveCleared { .. }));
        let status = match after.phase {
            Phase::Won => STATUS_WON,
            Phase::Lost => STATUS_LOST,
            _ => STATUS_ACTIVE,
        };
        let mismatch = req.browser.work_hp != after.work.hp || req.browser.won != won_wave;
        if mismatch {
            tracing::warn!(
                target: "gotiga_server::domain",
                run = %run.id,
                wave,
                server_hp = after.work.hp,
                browser_hp = req.browser.work_hp,
                "defence replay differs from the browser"
            );
        }

        let squad = read_squad(&run.squad);
        let settings = self.get_defence_settings().await?;
        let own: Vec<Uuid> = squad.iter().filter_map(SquadSlot::own).collect();
        let xp_before = if run.guest { Default::default() } else { self.defence_xp(user_id).await? };
        let gain = if won_wave && !run.guest { defence_core::tree::wave_xp(wave) as i32 } else { 0 };
        let xp: Vec<(Uuid, i32)> = if gain > 0 { own.iter().map(|id| (*id, gain)).collect() } else { Vec::new() };
        let level_ups: Vec<(u8, u8)> = squad
            .iter()
            .enumerate()
            .filter_map(|(slot, s)| {
                let id = s.own()?;
                let old = xp_before.get(&id).copied().unwrap_or(0);
                let (was, now) =
                    (defence_core::tree::level_for(old), defence_core::tree::level_for(old + gain.max(0) as u32));
                (now > was && gain > 0).then_some((slot as u8, now))
            })
            .collect();

        let finished = status != STATUS_ACTIVE;
        let unlock = if status == STATUS_WON && !run.guest {
            next_unlock(&read_unlocks(&self.repo.defence_unlocks(user_id).await?))
        } else {
            None
        };
        // Новый уровень действует сразу: следующие волны партии и ступени
        // дерева уже с ним. Уровень ставится по всему опыту карты, а не только
        // по прибавке, — так догоняют и партии, начатые до этого правила.
        if !run.guest {
            for (slot, s) in squad.iter().enumerate() {
                let Some(id) = s.own() else { continue };
                let total = xp_before.get(&id).copied().unwrap_or(0) + gain.max(0) as u32;
                defence_core::level_up(&mut after, slot as u8, defence_core::tree::level_for(total));
            }
        }
        let state_text = write_json(&after)?;
        let log_text = write_json(&req.log)?;
        let kills = if finished && !run.guest { killed_by_kind(&after) } else { Vec::new() };
        let written = self
            .repo
            .finish_defence_wave(WaveWrite {
                run: &run,
                state: &state_text,
                wave_no: after.wave as i16,
                status,
                log: &log_text,
                steps: req.log.steps as i32,
                work_hp: after.work.hp,
                won_wave,
                mismatch,
                xp: &xp,
                dust: (finished && !run.guest).then_some((after.dust, settings.daily_dust_cap)),
                win: (status == STATUS_WON && !run.guest && !after.endless).then(|| (run.figurine_id, run.hard, unlock.map(|u| u.row()))),
                kills: &kills,
                best: (finished && !run.guest && after.endless).then_some((run.figurine_id, i16::from(after.wave))),
            })
            .await?
            .ok_or_else(|| bad("stale"))?;
        if finished {
            Self::log_domain_event("defence_run_finished", "defence_run", run.id, if status == STATUS_WON { "won" } else { "lost" });
        }
        let mut dto = self.defence_run_dto(&written.run, None).await?;
        dto.unlocked = if written.first_win { unlock } else { None };
        dto.level_ups = level_ups;
        dto.mismatch = mismatch;
        Ok(dto)
    }

    /// Сдать партию: поражение, непотраченная пыль уходит в кошелёк.
    pub async fn abandon_defence_run(&self, user_id: Uuid, id: Uuid) -> Result<DefenceRunDto> {
        let run = self.active_defence_run(user_id, id).await?;
        let state = read_state(&run)?;
        let settings = self.get_defence_settings().await?;
        let done = self
            .repo
            .abandon_defence_run(
                &run,
                state.dust,
                settings.daily_dust_cap,
                &killed_by_kind(&state),
                (state.endless && !run.guest).then_some((run.figurine_id, i16::from(state.wave))),
            )
            .await?
            .ok_or_else(|| bad("stale"))?;
        Self::log_domain_event("defence_run_abandoned", "defence_run", run.id, "lost");
        self.defence_run_dto(&done, None).await
    }

    // ── Админка ──────────────────────────────────────────────────────────────

    /// Все работы: сохранённые числа или предложение сервера по полям работы.
    pub async fn admin_defence_works(&self) -> Result<Vec<AdminDefenceWork>> {
        let saved = self.repo.list_defence_works().await?;
        Ok(self
            .repo
            .list_defence_figurines()
            .await?
            .into_iter()
            .map(|f| {
                let row = saved.iter().find(|w| w.figurine_id == f.id);
                let (health, armor, material) = suggest_numbers(f.material.as_deref(), f.dimensions.as_deref());
                AdminDefenceWork {
                    figurine_id: f.id,
                    name: f.name,
                    slug: f.slug,
                    material_text: f.material,
                    dimensions: f.dimensions,
                    saved: row.is_some(),
                    enabled: row.is_some_and(|r| r.enabled),
                    health: row.map_or(health, |r| r.health),
                    armor: row.map_or(armor, |r| r.armor),
                    material: row.map_or_else(|| material_word(material).to_owned(), |r| r.material.clone()),
                }
            })
            .collect())
    }

    pub async fn admin_save_defence_work(&self, w: SaveDefenceWork) -> Result<Vec<AdminDefenceWork>> {
        if read_material(&w.material).is_none() {
            return Err(bad("badMaterial"));
        }
        let shown = |x: &AdminDefenceWork| serde_json::json!({ "enabled": x.enabled, "health": x.health, "armor": x.armor, "material": x.material });
        let old = self.admin_defence_works().await?.into_iter().find(|x| x.figurine_id == w.figurine_id);
        self.repo
            .upsert_defence_work(&DefenceWorkRow {
                figurine_id: w.figurine_id,
                enabled: w.enabled,
                health: w.health.clamp(20, 1000),
                armor: w.armor.clamp(0, 20),
                material: w.material,
            })
            .await?;
        let works = self.admin_defence_works().await?;
        if let (Some(old), Some(now)) = (old, works.iter().find(|x| x.figurine_id == w.figurine_id)) {
            if !old.saved || shown(&old) != shown(now) {
                self.log_defence_change("work", &now.name, &shown(&old), &shown(now)).await?;
            }
        }
        Ok(works)
    }

    /// Деревья всех карт, что выходят на поле: своё автора или черновик.
    pub async fn admin_defence_trees(&self) -> Result<Vec<AdminDefenceTree>> {
        let trees = self.defence_trees().await?;
        Ok(self
            .defence_shelf()
            .await?
            .iter()
            .filter_map(|c| {
                let id: Uuid = c.id.parse().ok()?;
                let stats = card_stats(c);
                let saved = trees.get(&id).copied();
                Some(AdminDefenceTree {
                    card_id: id,
                    slug: c.slug.clone(),
                    title_ru: c.title_ru.clone(),
                    title_en: c.title_en.clone(),
                    saved: saved.is_some(),
                    tree: saved.unwrap_or_else(|| defence_core::tree::draft(&stats)),
                    actions: defence_core::card::numbers(&defence_core::balance::Balance::default(), &stats).actions,
                })
            })
            .collect())
    }

    pub async fn admin_save_defence_tree(&self, req: SaveDefenceTree) -> Result<Vec<AdminDefenceTree>> {
        let text = match &req.tree {
            Some(t) => Some(write_json(t)?),
            None => None,
        };
        let old = self.admin_defence_trees().await?.into_iter().find(|x| x.card_id == req.card_id);
        self.repo.save_defence_tree(req.card_id, text.as_deref()).await?;
        let trees = self.admin_defence_trees().await?;
        if let (Some(old), Some(now)) = (old, trees.iter().find(|x| x.card_id == req.card_id)) {
            if write_json(&old.tree)? != write_json(&now.tree)? {
                self.log_defence_change("tree", &now.slug, &old.tree, &now.tree).await?;
            }
        }
        Ok(trees)
    }

    /// Проба ботом: средний отряд с полки на выбранном уровне проходит волны
    /// без человека, по зёрнам 1..=n.
    pub async fn admin_defence_probe(&self, req: DefenceProbeRequest) -> Result<DefenceProbeDto> {
        let settings = self.get_defence_settings().await?;
        let balance = match &req.balance {
            Some(draft) => parse_balance(draft).map_err(bad)?.balance,
            None => self.defence_balance().await?,
        };
        let shelf = self.defence_shelf().await?;
        let refs: Vec<&BattleCardDto> = shelf.iter().collect();
        let size = usize::from(req.squad_size).clamp(1, SQUAD);
        let squad = crate::runs::middle_squad(&refs, size);
        if squad.len() < size {
            return Err(bad("noCards"));
        }
        let trees = self.defence_trees().await?;
        let work = match req.figurine_id {
            Some(fid) => self.repo.list_defence_works().await?.into_iter().find(|w| w.figurine_id == fid),
            None => None,
        };
        let spec = work.map_or(defence_core::WorkSpec::default(), |w| defence_core::WorkSpec {
            health: w.health,
            armor: w.armor,
            material: read_material(&w.material).unwrap_or(defence_core::Material::Ceramic),
        });
        let level = req.level.clamp(1, defence_core::tree::LEVEL_MAX);
        let members: Vec<defence_core::Member> = squad
            .iter()
            .map(|c| defence_core::Member {
                stats: card_stats(c),
                level,
                tree: c.id.parse().ok().and_then(|id: Uuid| trees.get(&id).copied()),
                finishes: None,
                pool: false,
            })
            .collect();
        // Волны из запроса проходят те же пределы, что и при сохранении.
        let own = match &req.waves {
            Some(draft) => DefenceSettings { waves: draft.clone(), ..Default::default() }.clamped().waves,
            None => settings.waves.clone(),
        };
        let own_len = own.len();
        let waves = (!own.is_empty()).then_some(own);
        let n = req.seeds.clamp(1, 30) as u64;
        let runs: Vec<defence_core::bot::Report> = tokio::task::spawn_blocking(move || {
            (1..=n)
                .map(|seed| {
                    defence_core::bot::run(&Setup {
                        seed,
                        work: spec,
                        squad: members.clone(),
                        waves: waves.clone(),
                        hard: req.hard,
                        balance: balance.clone(),
                        ..Default::default()
                    })
                })
                .collect()
        })
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        let wave_count = own_len.max(defence_core::waves::built_in().len());
        Ok(DefenceProbeDto {
            squad: squad.iter().map(|c| c.slug.clone()).collect(),
            won: runs.iter().filter(|r| r.won).count() as u32,
            reached: reached(&runs, wave_count),
            runs,
        })
    }
}

/// Слаги карт отряда по местам: свои — по номеру, выданные — по картам в
/// состоянии (у них нет номера, но показатели совпадают с картой гостя).
fn run_slugs(run: &DefenceRun, shelf: &[BattleCardDto]) -> Vec<String> {
    let squad = read_squad(&run.squad);
    let state: Option<State> = serde_json::from_str(&run.state).ok();
    squad
        .iter()
        .enumerate()
        .map(|(slot, s)| match s.card_id {
            Some(id) => shelf.iter().find(|c| c.id.parse().ok() == Some(id)).map(|c| c.slug.clone()),
            // Выданная карта партии, начатой до `SquadSlot`: номера нет, ищется
            // по показателям.
            None => state.as_ref().and_then(|s| s.squad.get(slot)).and_then(|f| {
                shelf.iter().find(|c| card_stats(c) == f.card.stats).map(|c| c.slug.clone())
            }),
        })
        .map(Option::unwrap_or_default)
        .collect()
}
