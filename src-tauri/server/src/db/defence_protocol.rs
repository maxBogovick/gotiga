//! Протокол боя «Обороны работы»: записи расчётов и итоги проверки
//! (миграция `defence_protocol`, `defence_core::protocol`).

use super::Repository;
use crate::error::Result;
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Сколько записей кладём в базу одним запросом.
const CHUNK: usize = 2000;

/// Запись протокола для вставки: волна, шаг, вид и текст JSON.
pub struct ProtocolInsert {
    pub wave: i16,
    pub tick: i32,
    pub kind: String,
    pub body: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ProtocolRow {
    pub id: i64,
    pub wave: i16,
    pub tick: i32,
    pub kind: String,
    pub body: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ProtocolRunRow {
    pub run_id: Uuid,
    pub status: String,
    pub hard: bool,
    pub guest: bool,
    pub wave_no: i16,
    pub started_at: DateTime<Utc>,
    pub records: i64,
    pub errors: Option<i32>,
    pub warns: Option<i32>,
}

impl Repository {
    /// Дописать записи партии. Вставка идёт кусками по массивам: тысячи строк одним запросом.
    pub async fn add_defence_protocol(&self, run_id: Uuid, recs: &[ProtocolInsert]) -> Result<()> {
        for chunk in recs.chunks(CHUNK) {
            let waves: Vec<i16> = chunk.iter().map(|r| r.wave).collect();
            let ticks: Vec<i32> = chunk.iter().map(|r| r.tick).collect();
            let kinds: Vec<String> = chunk.iter().map(|r| r.kind.clone()).collect();
            let bodies: Vec<String> = chunk.iter().map(|r| r.body.clone()).collect();
            sqlx::query(
                "INSERT INTO defence_protocol (run_id, wave, tick, kind, body)
                 SELECT $1, w, t, k, b::jsonb
                 FROM UNNEST($2::int2[], $3::int4[], $4::text[], $5::text[]) AS u(w, t, k, b)",
            )
            .bind(run_id)
            .bind(waves)
            .bind(ticks)
            .bind(kinds)
            .bind(bodies)
            .execute(&self.pg_pool)
            .await?;
        }
        Ok(())
    }

    /// Все записи партии по порядку: для проверки и выгрузки.
    pub async fn defence_protocol_all(&self, run_id: Uuid) -> Result<Vec<ProtocolRow>> {
        Ok(sqlx::query_as("SELECT id, wave, tick, kind, body::text AS body FROM defence_protocol WHERE run_id = $1 ORDER BY id")
            .bind(run_id)
            .fetch_all(&self.pg_pool)
            .await?)
    }

    /// Записи партии постранично и с отбором по волне, виду и шагам.
    #[allow(clippy::too_many_arguments)]
    pub async fn defence_protocol_page(
        &self,
        run_id: Uuid,
        wave: Option<i16>,
        kind: Option<&str>,
        tick_from: Option<i32>,
        tick_to: Option<i32>,
        after: i64,
        limit: i64,
    ) -> Result<Vec<ProtocolRow>> {
        Ok(sqlx::query_as(
            "SELECT id, wave, tick, kind, body::text AS body FROM defence_protocol
             WHERE run_id = $1 AND id > $2
               AND ($3::int2 IS NULL OR wave = $3)
               AND ($4::text IS NULL OR kind = $4)
               AND ($5::int4 IS NULL OR tick >= $5)
               AND ($6::int4 IS NULL OR tick <= $6)
             ORDER BY id LIMIT $7",
        )
        .bind(run_id)
        .bind(after)
        .bind(wave)
        .bind(kind)
        .bind(tick_from)
        .bind(tick_to)
        .bind(limit)
        .fetch_all(&self.pg_pool)
        .await?)
    }

    /// Партии с протоколом, новые первыми, с итогом последней проверки.
    pub async fn list_defence_protocol_runs(&self, limit: i64) -> Result<Vec<ProtocolRunRow>> {
        Ok(sqlx::query_as(
            "SELECT r.id AS run_id, r.status, r.hard, r.guest, r.wave_no, r.created_at AS started_at,
                    COALESCE(a.records::BIGINT, (SELECT COUNT(*) FROM defence_protocol p WHERE p.run_id = r.id)) AS records,
                    a.errors, a.warns
             FROM defence_runs r
             LEFT JOIN defence_protocol_runs a ON a.run_id = r.id
             WHERE EXISTS (SELECT 1 FROM defence_protocol p WHERE p.run_id = r.id)
             ORDER BY r.created_at DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(&self.pg_pool)
        .await?)
    }

    pub async fn save_defence_protocol_report(&self, run_id: Uuid, records: i32, errors: i32, warns: i32, report: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO defence_protocol_runs (run_id, records, errors, warns, report)
             VALUES ($1, $2, $3, $4, $5::jsonb)
             ON CONFLICT (run_id) DO UPDATE
                SET records = $2, errors = $3, warns = $4, report = $5::jsonb, audited_at = NOW()",
        )
        .bind(run_id)
        .bind(records)
        .bind(errors)
        .bind(warns)
        .bind(report)
        .execute(&self.pg_pool)
        .await?;
        Ok(())
    }

    /// Записи старше `days` суток удаляются вместе с итогами проверки.
    pub async fn prune_defence_protocol(&self, days: i32) -> Result<u64> {
        let gone = sqlx::query("DELETE FROM defence_protocol WHERE created_at < NOW() - make_interval(days => $1)")
            .bind(days)
            .execute(&self.pg_pool)
            .await?
            .rows_affected();
        sqlx::query("DELETE FROM defence_protocol_runs WHERE audited_at < NOW() - make_interval(days => $1)")
            .bind(days)
            .execute(&self.pg_pool)
            .await?;
        Ok(gone)
    }
}
