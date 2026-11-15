//! Протокол боя «Обороны работы»: запись расчётов партии в базу и проверка
//! записанного (`defence_core::protocol`, `defence_core::audit`).
//!
//! Принцип: протокол ничего не решает и игре не мешает. Любая ошибка записи
//! только попадает в журнал сервера; запрос игрока от этого не падает.

use super::*;
use crate::db::defence_protocol::{ProtocolInsert, ProtocolRow, ProtocolRunRow};
use crate::defence::DefenceRun;
use defence_core::audit;
use defence_core::batch;
use defence_core::one_by_one;
use defence_core::protocol::{self, PageStats, Rec, Recorder};
use defence_core::{Command, Event, State};
use serde::{Deserialize, Serialize};

/// Сколько суток хранится протокол.
const KEEP_DAYS: i32 = 14;
/// Сколько записей отдаёт один запрос постраничного чтения.
const PAGE_MAX: i64 = 1000;
/// Партий в одном пакетном прогоне не больше этого: прогон идёт на потоке запроса.
pub const BATCH_MAX: u64 = 60;
/// Номер первой партии прогона не больше этого: дальше номер партии переполнял бы зерно.
pub const BATCH_FROM_MAX: u64 = 1_000_000_000;
/// Тот же предел для тестов, не открывая `defence_protocol` целиком.
pub const BATCH_MAX_FOR_TESTS: u64 = BATCH_MAX;
/// Столько отпечатков со страницы читается: волна не длиннее 4 минут.
const HASHES_MAX: usize = 400;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolRunDto {
    pub run_id: Uuid,
    pub status: String,
    pub hard: bool,
    pub guest: bool,
    pub wave_no: i16,
    pub started_at: DateTime<Utc>,
    pub records: i64,
    /// Итог последней проверки; `None` — партию ещё не проверяли.
    pub errors: Option<i32>,
    pub warns: Option<i32>,
}

impl From<ProtocolRunRow> for ProtocolRunDto {
    fn from(r: ProtocolRunRow) -> Self {
        Self {
            run_id: r.run_id,
            status: r.status,
            hard: r.hard,
            guest: r.guest,
            wave_no: r.wave_no,
            started_at: r.started_at,
            records: r.records,
            errors: r.errors,
            warns: r.warns,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolReportDto {
    pub run_id: Uuid,
    pub records: usize,
    /// Записи, которые не прочитались (старый формат или порча).
    pub unreadable: usize,
    pub report: audit::Report,
    /// Разбор для человека: вердикт, выводы, волны, карты, ход здоровья.
    pub analysis: defence_core::analysis::Analysis,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolRecordsDto {
    /// Записи как есть, с номером `id` для постраничного чтения.
    pub items: Vec<serde_json::Value>,
    /// Номер, с которого читать дальше; `None` — конец.
    pub next: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProtocolRecordsQuery {
    pub wave: Option<i16>,
    pub kind: Option<String>,
    pub tick_from: Option<i32>,
    pub tick_to: Option<i32>,
    pub after: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProtocolBotRunRequest {
    pub game: u64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProtocolBatchRequest {
    pub games: u64,
    pub from: u64,
}

impl Default for ProtocolBatchRequest {
    fn default() -> Self {
        Self { games: 30, from: 0 }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtocolOneByOneDto {
    pub upgrades: Vec<one_by_one::Probe>,
    pub items: Vec<one_by_one::Check>,
    pub rewards: Vec<one_by_one::Check>,
    pub boosts: Vec<one_by_one::Check>,
    /// Каждое оружие на первом и третьем уровне.
    pub weapons: Vec<one_by_one::Check>,
    /// Сколько проверок не прошло.
    pub failed: usize,
}

fn insert_of(r: &Rec) -> Option<ProtocolInsert> {
    let v = serde_json::to_value(r).ok()?;
    let kind = v.get("kind")?.as_str()?.to_string();
    Some(ProtocolInsert { wave: i16::from(r.wave), tick: i32::try_from(r.tick).unwrap_or(i32::MAX), kind, body: v.to_string() })
}

/// Страница присылает отпечатки и числа кадров: всё, что от неё пришло, приводится в разумные пределы.
fn sanitize_page(mut p: PageStats) -> PageStats {
    let finite = |v: f32| if v.is_finite() { v.clamp(0.0, 100_000.0) } else { 0.0 };
    p.avg_ms = finite(p.avg_ms);
    p.p95_ms = finite(p.p95_ms);
    p.wasm = p.wasm.chars().take(64).collect();
    p.hashes.truncate(HASHES_MAX);
    p.hashes.retain(|h| h.len() <= 20 && h.bytes().all(|b| b.is_ascii_digit()));
    p
}

/// Первый шаг, на котором отпечаток страницы разошёлся с серверным.
fn first_divergence(page: &[String], server: &[u64]) -> Option<u32> {
    page.iter()
        .zip(server)
        .position(|(p, s)| p.parse::<u64>().ok() != Some(*s))
        .map(|i| (i as u32 + 1) * protocol::SNAPSHOT_EVERY)
}

impl AppService {
    /// Записать кусок протокола; ошибка записи не доходит до игрока.
    pub(super) async fn protocol_write(&self, run_id: Uuid, recs: &[Rec]) {
        let rows: Vec<ProtocolInsert> = recs.iter().filter_map(insert_of).collect();
        if rows.is_empty() {
            return;
        }
        if let Err(e) = self.repo.add_defence_protocol(run_id, &rows).await {
            tracing::warn!(target: "gotiga_server::domain", run = %run_id, error = %e, "defence protocol was not written");
        }
    }

    /// Начало партии: кто в отряде и числа, по которым проверка считает сама.
    pub(super) async fn protocol_start(&self, run: &DefenceRun, state: &State) {
        let mut rec = Recorder::new();
        rec.start(state);
        self.protocol_write(run.id, &rec.recs).await;
        if let Err(e) = self.repo.prune_defence_protocol(KEEP_DAYS).await {
            tracing::warn!(target: "gotiga_server::domain", error = %e, "defence protocol was not pruned");
        }
    }

    /// Команда между волнами с состоянием до и после.
    pub(super) async fn protocol_command(&self, run_id: Uuid, before: &State, cmd: &Command, after: &State, events: &[Event]) {
        let mut rec = Recorder::new();
        rec.command(before, cmd, Ok((after, events)));
        self.protocol_write(run_id, &rec.recs).await;
    }

    /// Конец партии: итог проверки в базу. Идёт отдельной задачей: ответ игроку не ждёт чтения всех записей.
    pub(super) fn protocol_finish(&self, run_id: Uuid) {
        let service = self.clone();
        tokio::spawn(async move {
            if let Err(e) = service.defence_protocol_report(run_id).await {
                tracing::warn!(target: "gotiga_server::domain", run = %run_id, error = ?e, "defence protocol was not audited");
            }
        });
    }

    /// Волна, переигранная с протоколом: записи шагов и данные страницы.
    pub(super) async fn protocol_wave(
        &self,
        run_id: Uuid,
        mut rec: Recorder,
        wave: u8,
        page: Option<PageStats>,
        browser_hp: i32,
        server_hp: i32,
        mismatch: bool,
    ) {
        let mut p = sanitize_page(page.unwrap_or_default());
        p.diverged_at = first_divergence(&p.hashes, &rec.digests);
        p.mismatch = mismatch;
        p.browser_work_hp = browser_hp;
        p.server_work_hp = server_hp;
        // Отпечатки в базе не нужны: расхождение уже найдено.
        p.hashes.clear();
        rec.page(wave, p);
        let recs = rec.take();
        self.protocol_write(run_id, &recs).await;
    }

    // ── Админка ──────────────────────────────────────────────────────────

    pub async fn admin_defence_protocol_runs(&self) -> Result<Vec<ProtocolRunDto>> {
        Ok(self.repo.list_defence_protocol_runs(100).await?.into_iter().map(Into::into).collect())
    }

    fn parse_rows(rows: &[ProtocolRow]) -> (Vec<Rec>, usize) {
        let mut recs = Vec::with_capacity(rows.len());
        let mut bad = 0;
        for r in rows {
            match serde_json::from_str::<Rec>(&r.body) {
                Ok(rec) => recs.push(rec),
                Err(_) => bad += 1,
            }
        }
        (recs, bad)
    }

    /// Проверить партию: записи читаются по порядку, итог сохраняется.
    pub async fn defence_protocol_report(&self, run_id: Uuid) -> Result<ProtocolReportDto> {
        let rows = self.repo.defence_protocol_all(run_id).await?;
        if rows.is_empty() {
            return Err(AppError::NotFound("No protocol for this run".into()));
        }
        let (recs, unreadable) = tokio::task::spawn_blocking(move || Self::parse_rows(&rows))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))?;
        let total = recs.len();
        let (report, analysis) = tokio::task::spawn_blocking(move || {
            let report = audit::audit(&recs);
            let analysis = defence_core::analysis::analyze(&recs, &report);
            (report, analysis)
        })
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        let (errors, warns) = (report.errors() as i32, report.warns() as i32);
        let text = serde_json::to_string(&report).map_err(|e| AppError::Internal(e.to_string()))?;
        self.repo.save_defence_protocol_report(run_id, total as i32, errors, warns, &text).await?;
        Ok(ProtocolReportDto { run_id, records: total, unreadable, report, analysis })
    }

    pub async fn admin_defence_protocol_records(&self, run_id: Uuid, q: ProtocolRecordsQuery) -> Result<ProtocolRecordsDto> {
        let limit = q.limit.unwrap_or(200).clamp(1, PAGE_MAX);
        let kind = q.kind.as_deref().filter(|k| k.len() <= 20 && k.bytes().all(|b| b.is_ascii_alphanumeric()));
        let rows = self
            .repo
            .defence_protocol_page(run_id, q.wave, kind, q.tick_from, q.tick_to, q.after.unwrap_or(0), limit + 1)
            .await?;
        let more = rows.len() as i64 > limit;
        let next = more.then(|| rows[limit as usize - 1].id);
        let items = rows
            .into_iter()
            .take(limit as usize)
            .filter_map(|r| {
                let mut v: serde_json::Value = serde_json::from_str(&r.body).ok()?;
                v.as_object_mut()?.insert("id".into(), r.id.into());
                Some(v)
            })
            .collect();
        Ok(ProtocolRecordsDto { items, next })
    }

    /// Записи партии строками NDJSON: их читает `defence-audit check` и любая выборка.
    pub async fn admin_defence_protocol_export(&self, run_id: Uuid) -> Result<String> {
        let rows = self.repo.defence_protocol_all(run_id).await?;
        if rows.is_empty() {
            return Err(AppError::NotFound("No protocol for this run".into()));
        }
        let mut out = String::new();
        for r in rows {
            out.push_str(&r.body);
            out.push('\n');
        }
        Ok(out)
    }

    /// Пакетный прогон бота: партии с протоколом и проверкой, сводка по улучшениям.
    /// Играет по сохранённым числам баланса: правка чисел видна в находках.
    pub async fn admin_defence_protocol_batch(&self, req: ProtocolBatchRequest) -> Result<batch::Summary> {
        let games = req.games.clamp(1, BATCH_MAX);
        let from = req.from.min(BATCH_FROM_MAX);
        let balance = self.defence_balance().await?;
        tokio::task::spawn_blocking(move || batch::run_with(&balance, from, games, |_, _, _| {}))
            .await
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    /// Одна партия бота с разбором: чтобы увидеть, как выглядит отчёт, не играя самому.
    pub async fn admin_defence_protocol_bot_run(&self, game: u64) -> Result<ProtocolReportDto> {
        let balance = self.defence_balance().await?;
        let game = game.min(BATCH_FROM_MAX);
        let (name, recs, report, analysis) = tokio::task::spawn_blocking(move || {
            let (res, recs, report, _) = batch::play_with(game, &balance);
            let analysis = defence_core::analysis::analyze(&recs, &report);
            (res.name, recs, report, analysis)
        })
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;
        tracing::debug!(target: "gotiga_server::domain", game = %name, "defence bot run analysed");
        Ok(ProtocolReportDto { run_id: Uuid::nil(), records: recs.len(), unreadable: 0, report, analysis })
    }

    /// Проверка по одному: улучшения, предметы, награды и усиления.
    /// Числа берутся сохранённые в админке: правка баланса не должна сделать улучшение мёртвым.
    pub async fn admin_defence_protocol_one_by_one(&self) -> Result<ProtocolOneByOneDto> {
        let balance = self.defence_balance().await?;
        tokio::task::spawn_blocking(move || {
            let upgrades = one_by_one::probe_all_with(&balance);
            let (items, rewards, boosts) = (one_by_one::probe_items_with(&balance), one_by_one::probe_rewards_with(&balance), one_by_one::probe_boosts_with(&balance));
            let weapons = one_by_one::probe_weapons_with(&balance);
            let failed = upgrades.iter().filter(|p| !p.ok).count()
                + [&items, &rewards, &boosts, &weapons].iter().map(|v| v.iter().filter(|c| !c.ok).count()).sum::<usize>();
            ProtocolOneByOneDto { upgrades, items, rewards, boosts, weapons, failed }
        })
        .await
        .map_err(|e| AppError::Internal(e.to_string()))
    }
}
