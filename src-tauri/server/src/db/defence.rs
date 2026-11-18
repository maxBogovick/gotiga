//! «Оборона работы»: работы режима, деревья, уровни, партии и записи волн
//! (`defence.rs`, миграция `defence`).

use super::Repository;
use crate::defence::{BalanceHistoryRow, BalancePresetRow, DefenceChangeRow, DefenceRun, DefenceWorkRow};
use crate::error::{AppError, Result};
use uuid::Uuid;

const RUN_COLUMNS: &str =
    "id, user_id, figurine_id, hard, guest, seed, status, wave_no, state, squad, paid_dust, version";

/// Что записать в конце волны одной транзакцией.
pub struct WaveWrite<'a> {
    pub run: &'a DefenceRun,
    pub state: &'a str,
    pub wave_no: i16,
    pub status: &'a str,
    pub log: &'a str,
    pub steps: i32,
    pub work_hp: i32,
    pub won_wave: bool,
    pub mismatch: bool,
    /// Опыт картам: (карта, сколько).
    pub xp: &'a [(Uuid, i32)],
    /// Партия кончилась: пыль в кошелёк (сколько, суточный предел).
    pub dust: Option<(i32, i32)>,
    /// Победа: (работа, хард) и что открыть, если победа первая.
    pub win: Option<(Uuid, bool, Option<(&'a str, String)>)>,
    /// Партия кончилась: сколько побито вредителей каждого вида (вид, число).
    pub kills: &'a [(String, i32)],
    /// Партия с бесконечными волнами кончилась: (работа, сколько волн пройдено).
    pub best: Option<(Uuid, i16)>,
    /// Партия на обычных волнах кончилась: (работа, сколько звёзд набрано).
    pub stars: Option<(Uuid, i16)>,
    /// Партия на харде кончилась: (работа, сколько звёзд набрано, сколько волн пройдено).
    pub hard_best: Option<(Uuid, i16, i16)>,
}

/// Что вышло из записи конца волны.
pub struct WaveWritten {
    pub run: DefenceRun,
    pub paid: Option<i32>,
    /// Победа на этой работе и ступени — первая.
    pub first_win: bool,
}

impl Repository {
    /// Записать сохранение чисел в историю и оставить последние `keep`.
    pub async fn add_defence_balance_history(
        &self,
        balance: &str,
        note: &str,
        author: &str,
        changed: i32,
        keep: i64,
    ) -> Result<i64> {
        let id: i64 = sqlx::query_scalar(
            "INSERT INTO defence_balance_history (balance, note, author, changed)
             VALUES ($1, $2, $3, $4) RETURNING id",
        )
        .bind(balance)
        .bind(note)
        .bind(author)
        .bind(changed)
        .fetch_one(&self.pg_pool)
        .await?;
        sqlx::query(
            "DELETE FROM defence_balance_history
             WHERE id NOT IN (SELECT id FROM defence_balance_history ORDER BY id DESC LIMIT $1)",
        )
        .bind(keep)
        .execute(&self.pg_pool)
        .await?;
        Ok(id)
    }

    /// Записать правку в журнал и оставить последние `keep`.
    pub async fn add_defence_change(&self, section: &str, subject: &str, before: &str, after: &str, keep: i64) -> Result<()> {
        sqlx::query("INSERT INTO defence_changes (section, subject, before_json, after_json) VALUES ($1, $2, $3, $4)")
            .bind(section)
            .bind(subject.chars().take(120).collect::<String>())
            .bind(before)
            .bind(after)
            .execute(&self.pg_pool)
            .await?;
        sqlx::query("DELETE FROM defence_changes WHERE id NOT IN (SELECT id FROM defence_changes ORDER BY id DESC LIMIT $1)")
            .bind(keep)
            .execute(&self.pg_pool)
            .await?;
        Ok(())
    }

    pub async fn list_defence_changes(&self, limit: i64) -> Result<Vec<DefenceChangeRow>> {
        Ok(sqlx::query_as(
            "SELECT id, section, subject, author, created_at, before_json, after_json
             FROM defence_changes ORDER BY id DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(&self.pg_pool)
        .await?)
    }

    pub async fn list_defence_balance_history(&self, limit: i64) -> Result<Vec<BalanceHistoryRow>> {
        Ok(sqlx::query_as(
            "SELECT id, note, author, changed, created_at FROM defence_balance_history
             ORDER BY id DESC LIMIT $1",
        )
        .bind(limit)
        .fetch_all(&self.pg_pool)
        .await?)
    }

    pub async fn get_defence_balance_history(&self, id: i64) -> Result<Option<String>> {
        Ok(sqlx::query_scalar("SELECT balance FROM defence_balance_history WHERE id = $1")
            .bind(id)
            .fetch_optional(&self.pg_pool)
            .await?)
    }

    pub async fn list_defence_balance_presets(&self) -> Result<Vec<BalancePresetRow>> {
        Ok(sqlx::query_as("SELECT id, name, balance, created_at FROM defence_balance_presets ORDER BY name")
            .fetch_all(&self.pg_pool)
            .await?)
    }

    /// Сохранить набор; то же имя перезаписывает прежний.
    pub async fn save_defence_balance_preset(&self, name: &str, balance: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO defence_balance_presets (name, balance) VALUES ($1, $2)
             ON CONFLICT (name) DO UPDATE SET balance = EXCLUDED.balance, created_at = NOW()",
        )
        .bind(name)
        .bind(balance)
        .execute(&self.pg_pool)
        .await?;
        Ok(())
    }

    pub async fn delete_defence_balance_preset(&self, id: Uuid) -> Result<bool> {
        let done = sqlx::query("DELETE FROM defence_balance_presets WHERE id = $1")
            .bind(id)
            .execute(&self.pg_pool)
            .await?;
        Ok(done.rows_affected() > 0)
    }

    pub async fn list_defence_works(&self) -> Result<Vec<DefenceWorkRow>> {
        Ok(sqlx::query_as::<_, DefenceWorkRow>(
            "SELECT figurine_id, enabled, health, armor, material FROM defence_works",
        )
        .fetch_all(&self.pg_pool)
        .await?)
    }

    pub async fn upsert_defence_work(&self, w: &DefenceWorkRow) -> Result<()> {
        sqlx::query(
            "INSERT INTO defence_works (figurine_id, enabled, health, armor, material)
             VALUES ($1, $2, $3, $4, $5)
             ON CONFLICT (figurine_id) DO UPDATE
                SET enabled = EXCLUDED.enabled, health = EXCLUDED.health, armor = EXCLUDED.armor,
                    material = EXCLUDED.material, updated_at = NOW()",
        )
        .bind(w.figurine_id)
        .bind(w.enabled)
        .bind(w.health)
        .bind(w.armor)
        .bind(&w.material)
        .execute(&self.pg_pool)
        .await?;
        Ok(())
    }

    pub async fn defence_levels(&self, user_id: Uuid) -> Result<Vec<(Uuid, i32)>> {
        Ok(sqlx::query_as("SELECT card_id, xp FROM defence_card_levels WHERE user_id = $1")
            .bind(user_id)
            .fetch_all(&self.pg_pool)
            .await?)
    }

    pub async fn defence_unlocks(&self, user_id: Uuid) -> Result<Vec<(String, String)>> {
        Ok(sqlx::query_as("SELECT kind, key FROM defence_unlocks WHERE user_id = $1 ORDER BY created_at")
            .bind(user_id)
            .fetch_all(&self.pg_pool)
            .await?)
    }

    pub async fn defence_wins(&self, user_id: Uuid) -> Result<Vec<(Uuid, bool)>> {
        Ok(sqlx::query_as("SELECT figurine_id, hard FROM defence_wins WHERE user_id = $1")
            .bind(user_id)
            .fetch_all(&self.pg_pool)
            .await?)
    }

    pub async fn find_active_defence_run(&self, user_id: Uuid) -> Result<Option<DefenceRun>> {
        Ok(sqlx::query_as::<_, DefenceRun>(&format!(
            "SELECT {RUN_COLUMNS} FROM defence_runs WHERE user_id = $1 AND status = 'active'"
        ))
        .bind(user_id)
        .fetch_optional(&self.pg_pool)
        .await?)
    }

    pub async fn get_defence_run(&self, id: Uuid, user_id: Uuid) -> Result<DefenceRun> {
        sqlx::query_as::<_, DefenceRun>(&format!(
            "SELECT {RUN_COLUMNS} FROM defence_runs WHERE id = $1 AND user_id = $2"
        ))
        .bind(id)
        .bind(user_id)
        .fetch_optional(&self.pg_pool)
        .await?
        .ok_or_else(|| AppError::NotFound("No such defence run".into()))
    }

    /// Новая партия. `None` — у человека уже есть незаконченная (второй
    /// запрос разом): её читают заново.
    #[allow(clippy::too_many_arguments)]
    pub async fn insert_defence_run(
        &self,
        user_id: Uuid,
        figurine_id: Uuid,
        hard: bool,
        guest: bool,
        seed: i64,
        state: &str,
        squad: &str,
    ) -> Result<Option<DefenceRun>> {
        Ok(sqlx::query_as::<_, DefenceRun>(&format!(
            "INSERT INTO defence_runs (user_id, figurine_id, hard, guest, seed, state, squad)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (user_id) WHERE status = 'active' DO NOTHING
             RETURNING {RUN_COLUMNS}"
        ))
        .bind(user_id)
        .bind(figurine_id)
        .bind(hard)
        .bind(guest)
        .bind(seed)
        .bind(state)
        .bind(squad)
        .fetch_optional(&self.pg_pool)
        .await?)
    }

    /// Состояние после команды между волнами. Только если с прочтения никто
    /// не писал (`version`); иначе `None`.
    pub async fn save_defence_between(
        &self,
        run: &DefenceRun,
        state: &str,
        squad: &str,
    ) -> Result<Option<DefenceRun>> {
        Ok(sqlx::query_as::<_, DefenceRun>(&format!(
            "UPDATE defence_runs SET state = $3, squad = $4, version = version + 1, updated_at = NOW()
              WHERE id = $1 AND version = $2 AND status = 'active'
             RETURNING {RUN_COLUMNS}"
        ))
        .bind(run.id)
        .bind(run.version)
        .bind(state)
        .bind(squad)
        .fetch_optional(&self.pg_pool)
        .await?)
    }

    /// Конец волны одной транзакцией: состояние, запись нажатий, опыт, а если
    /// партия кончилась — пыль в кошелёк, победа и открытое печатью. Повтор
    /// того же запроса находит другую `version` и ничего не пишет (`None`).
    pub async fn finish_defence_wave(&self, w: WaveWrite<'_>) -> Result<Option<WaveWritten>> {
        let mut tx = self.pg_pool.begin().await?;
        let finished = w.status != crate::defence::STATUS_ACTIVE;
        let Some(mut run) = sqlx::query_as::<_, DefenceRun>(&format!(
            "UPDATE defence_runs
                SET state = $3, wave_no = $4, status = $5, version = version + 1, updated_at = NOW(),
                    finished_at = CASE WHEN $6 THEN NOW() ELSE finished_at END
              WHERE id = $1 AND version = $2 AND status = 'active'
             RETURNING {RUN_COLUMNS}"
        ))
        .bind(w.run.id)
        .bind(w.run.version)
        .bind(w.state)
        .bind(w.wave_no)
        .bind(w.status)
        .bind(finished)
        .fetch_optional(&mut *tx)
        .await?
        else {
            return Ok(None);
        };

        sqlx::query(
            "INSERT INTO defence_wave_logs (run_id, wave_no, steps, log, work_hp, won, mismatch)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (run_id, wave_no) DO NOTHING",
        )
        .bind(run.id)
        .bind(w.run.wave_no)
        .bind(w.steps)
        .bind(w.log)
        .bind(w.work_hp)
        .bind(w.won_wave)
        .bind(w.mismatch)
        .execute(&mut *tx)
        .await?;

        for (card_id, xp) in w.xp {
            sqlx::query(
                "INSERT INTO defence_card_levels (user_id, card_id, xp) VALUES ($1, $2, $3)
                 ON CONFLICT (user_id, card_id) DO UPDATE
                    SET xp = defence_card_levels.xp + EXCLUDED.xp, updated_at = NOW()",
            )
            .bind(run.user_id)
            .bind(card_id)
            .bind(xp)
            .execute(&mut *tx)
            .await?;
        }

        let mut first_win = false;
        if let Some((figurine_id, hard, unlock)) = &w.win {
            let res = sqlx::query(
                "INSERT INTO defence_wins (user_id, figurine_id, hard, run_id) VALUES ($1, $2, $3, $4)
                 ON CONFLICT DO NOTHING",
            )
            .bind(run.user_id)
            .bind(figurine_id)
            .bind(hard)
            .bind(run.id)
            .execute(&mut *tx)
            .await?;
            first_win = res.rows_affected() > 0;
            if let (true, Some((kind, key))) = (first_win, unlock) {
                sqlx::query(
                    "INSERT INTO defence_unlocks (user_id, kind, key) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING",
                )
                .bind(run.user_id)
                .bind(kind)
                .bind(key)
                .execute(&mut *tx)
                .await?;
            }
        }

        for (pest, n) in w.kills {
            note_bestiary(&mut tx, run.user_id, pest, *n).await?;
        }
        if let Some((figurine, waves)) = w.best {
            note_best(&mut tx, run.user_id, figurine, waves).await?;
        }
        if let Some((figurine, stars)) = w.stars {
            note_stars(&mut tx, run.user_id, figurine, stars).await?;
        }
        if let Some((figurine, stars, waves)) = w.hard_best {
            note_hard_best(&mut tx, run.user_id, figurine, stars, waves).await?;
        }

        let mut paid = None;
        if let Some((amount, cap)) = w.dust {
            let given = credit_defence_dust(&mut tx, run.user_id, amount, run.id, cap).await?;
            sqlx::query("UPDATE defence_runs SET paid_dust = $2 WHERE id = $1")
                .bind(run.id)
                .bind(given)
                .execute(&mut *tx)
                .await?;
            run.paid_dust = Some(given);
            paid = Some(given);
        }
        tx.commit().await?;
        Ok(Some(WaveWritten { run, paid, first_win }))
    }

    /// Сдать партию: кончается поражением, непотраченная пыль уходит в кошелёк.
    pub async fn abandon_defence_run(
        &self,
        run: &DefenceRun,
        dust: i32,
        cap: i32,
        kills: &[(String, i32)],
        best: Option<(Uuid, i16)>,
        stars: Option<(Uuid, i16)>,
        hard_best: Option<(Uuid, i16, i16)>,
    ) -> Result<Option<DefenceRun>> {
        let mut tx = self.pg_pool.begin().await?;
        let Some(mut done) = sqlx::query_as::<_, DefenceRun>(&format!(
            "UPDATE defence_runs SET status = 'lost', version = version + 1, updated_at = NOW(), finished_at = NOW()
              WHERE id = $1 AND version = $2 AND status = 'active'
             RETURNING {RUN_COLUMNS}"
        ))
        .bind(run.id)
        .bind(run.version)
        .fetch_optional(&mut *tx)
        .await?
        else {
            return Ok(None);
        };
        if !run.guest {
            for (pest, n) in kills {
                note_bestiary(&mut tx, run.user_id, pest, *n).await?;
            }
            if let Some((figurine, waves)) = best {
                note_best(&mut tx, run.user_id, figurine, waves).await?;
            }
            if let Some((figurine, stars)) = stars {
                note_stars(&mut tx, run.user_id, figurine, stars).await?;
            }
            if let Some((figurine, stars, waves)) = hard_best {
                note_hard_best(&mut tx, run.user_id, figurine, stars, waves).await?;
            }
        }
        let given = if run.guest { 0 } else { credit_defence_dust(&mut tx, run.user_id, dust, run.id, cap).await? };
        sqlx::query("UPDATE defence_runs SET paid_dust = $2 WHERE id = $1")
            .bind(run.id)
            .bind(given)
            .execute(&mut *tx)
            .await?;
        done.paid_dust = Some(given);
        tx.commit().await?;
        Ok(Some(done))
    }

    /// Сколько пыли режим ещё может дать человеку сегодня (UTC).
    pub async fn defence_dust_room(&self, user_id: Uuid, daily_cap: i32) -> Result<i32> {
        let (paid,): (Option<i64>,) = sqlx::query_as(DEFENCE_DUST_TODAY)
            .bind(user_id)
            .fetch_one(&self.pg_pool)
            .await?;
        Ok((i64::from(daily_cap) - paid.unwrap_or(0)).clamp(0, i64::from(i32::MAX)) as i32)
    }
}

/// Запомнить лучший результат в бесконечных волнах на работе.
async fn note_best(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    figurine_id: Uuid,
    waves: i16,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO defence_bests (user_id, figurine_id, endless_waves) VALUES ($1, $2, $3)
         ON CONFLICT (user_id, figurine_id) DO UPDATE
            SET endless_waves = GREATEST(defence_bests.endless_waves, EXCLUDED.endless_waves), updated_at = NOW()",
    )
    .bind(user_id)
    .bind(figurine_id)
    .bind(waves.clamp(0, 255))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Запомнить рекорд харда на работе: звёзды за партию и пройденные волны.
async fn note_hard_best(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    figurine_id: Uuid,
    stars: i16,
    waves: i16,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO defence_bests (user_id, figurine_id, hard_stars, hard_waves) VALUES ($1, $2, $3, $4)
         ON CONFLICT (user_id, figurine_id) DO UPDATE
            SET hard_stars = GREATEST(defence_bests.hard_stars, EXCLUDED.hard_stars),
                hard_waves = GREATEST(defence_bests.hard_waves, EXCLUDED.hard_waves),
                updated_at = NOW()",
    )
    .bind(user_id)
    .bind(figurine_id)
    .bind(stars.clamp(0, 255))
    .bind(waves.clamp(0, 255))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Запомнить лучшее число звёзд за партию на работе.
async fn note_stars(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    figurine_id: Uuid,
    stars: i16,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO defence_bests (user_id, figurine_id, stars) VALUES ($1, $2, $3)
         ON CONFLICT (user_id, figurine_id) DO UPDATE
            SET stars = GREATEST(defence_bests.stars, EXCLUDED.stars), updated_at = NOW()",
    )
    .bind(user_id)
    .bind(figurine_id)
    .bind(stars.clamp(0, 255))
    .execute(&mut **tx)
    .await?;
    Ok(())
}

/// Итог оружия одного вида за партию: вид, урон, добитые, выстрелы, подобрано.
pub type WeaponTallyRow = (String, i64, i64, i64, i64);

/// Строка профиля по оружию: вид, всего урона, добитых, выстрелов, подобрано, партий, лучший урон, лучшие добитые.
pub type WeaponStatRow = (String, i64, i64, i64, i64, i32, i32, i32);

/// Прибавить побитых вредителей одного вида человеку.
async fn note_bestiary(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    pest: &str,
    killed: i32,
) -> Result<()> {
    if killed <= 0 {
        return Ok(());
    }
    sqlx::query(
        "INSERT INTO defence_bestiary (user_id, pest, killed) VALUES ($1, $2, $3)
         ON CONFLICT (user_id, pest) DO UPDATE
            SET killed = LEAST(defence_bestiary.killed + EXCLUDED.killed, 1000000000), updated_at = NOW()",
    )
    .bind(user_id)
    .bind(pest.chars().take(24).collect::<String>())
    .bind(killed)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

impl Repository {
    /// Записать итог оружия партии человеку: суммы растут, лучшая партия по виду запоминается.
    pub async fn note_defence_weapon_stats(&self, user_id: Uuid, rows: &[WeaponTallyRow]) -> Result<()> {
        for (kind, damage, kills, fired, taken) in rows {
            if *fired <= 0 && *taken <= 0 && *damage <= 0 {
                continue;
            }
            sqlx::query(
                "INSERT INTO defence_weapon_stats (user_id, kind, damage, kills, fired, taken, games, best_damage, best_kills)
                 VALUES ($1, $2, $3, $4, $5, $6, 1, LEAST($3, 2000000000)::int, LEAST($4, 2000000000)::int)
                 ON CONFLICT (user_id, kind) DO UPDATE SET
                    damage = LEAST(defence_weapon_stats.damage + EXCLUDED.damage, 4000000000000000000),
                    kills = LEAST(defence_weapon_stats.kills + EXCLUDED.kills, 4000000000000000000),
                    fired = LEAST(defence_weapon_stats.fired + EXCLUDED.fired, 4000000000000000000),
                    taken = LEAST(defence_weapon_stats.taken + EXCLUDED.taken, 4000000000000000000),
                    games = LEAST(defence_weapon_stats.games + 1, 1000000000),
                    best_damage = GREATEST(defence_weapon_stats.best_damage, EXCLUDED.best_damage),
                    best_kills = GREATEST(defence_weapon_stats.best_kills, EXCLUDED.best_kills),
                    updated_at = NOW()",
            )
            .bind(user_id)
            .bind(kind.chars().take(24).collect::<String>())
            .bind(*damage)
            .bind(*kills)
            .bind(*fired)
            .bind(*taken)
            .execute(&self.pg_pool)
            .await?;
        }
        Ok(())
    }

    /// Оружие человека для профиля: по убыванию добитых.
    pub async fn defence_weapon_stats(&self, user_id: Uuid) -> Result<Vec<WeaponStatRow>> {
        Ok(sqlx::query_as(
            "SELECT kind, damage, kills, fired, taken, games, best_damage, best_kills
               FROM defence_weapon_stats WHERE user_id = $1 ORDER BY kills DESC, kind",
        )
        .bind(user_id)
        .fetch_all(&self.pg_pool)
        .await?)
    }

    /// Лучшие результаты человека: (работа, волн в бесконечных, звёзд за партию,
    /// звёзд на харде, волн пройдено на харде).
    pub async fn defence_bests(&self, user_id: Uuid) -> Result<Vec<(Uuid, i16, i16, i16, i16)>> {
        Ok(sqlx::query_as("SELECT figurine_id, endless_waves, stars, hard_stars, hard_waves FROM defence_bests WHERE user_id = $1")
            .bind(user_id)
            .fetch_all(&self.pg_pool)
            .await?)
    }

    /// Побитые вредители человека: (вид, сколько).
    pub async fn defence_bestiary(&self, user_id: Uuid) -> Result<Vec<(String, i32)>> {
        Ok(sqlx::query_as("SELECT pest, killed FROM defence_bestiary WHERE user_id = $1 ORDER BY first_at, pest")
            .bind(user_id)
            .fetch_all(&self.pg_pool)
            .await?)
    }
}

const DEFENCE_DUST_TODAY: &str = "SELECT SUM(amount)::bigint FROM battle_wallet_entries
      WHERE user_id = $1 AND currency = 'dust' AND reason = 'defence_run'
        AND created_at >= date_trunc('day', NOW() AT TIME ZONE 'UTC') AT TIME ZONE 'UTC'";

/// Непотраченная пыль партии в кошелёк: не больше остатка суточного предела
/// режима, под замком кошелька (тем же, что у покупки карты и забега). Ключ —
/// номер партии: повтор пишет ноль.
async fn credit_defence_dust(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    user_id: Uuid,
    amount: i32,
    run_id: Uuid,
    daily_cap: i32,
) -> Result<i32> {
    if amount <= 0 || daily_cap <= 0 {
        return Ok(0);
    }
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1::text, 0))")
        .bind(user_id.to_string())
        .execute(&mut **tx)
        .await?;
    let (paid,): (Option<i64>,) = sqlx::query_as(DEFENCE_DUST_TODAY)
        .bind(user_id)
        .fetch_one(&mut **tx)
        .await?;
    let room = (i64::from(daily_cap) - paid.unwrap_or(0)).max(0);
    let give = i64::from(amount).min(room) as i32;
    if give <= 0 {
        return Ok(0);
    }
    let res = sqlx::query(
        "INSERT INTO battle_wallet_entries (user_id, currency, amount, reason, ref_id, idem_key)
         VALUES ($1, 'dust', $2, 'defence_run', $3, $4)
         ON CONFLICT (user_id, idem_key) DO NOTHING",
    )
    .bind(user_id)
    .bind(give)
    .bind(run_id)
    .bind(format!("defence:{run_id}"))
    .execute(&mut **tx)
    .await?;
    Ok(if res.rows_affected() > 0 { give } else { 0 })
}

/// Работа для списка в админке режима.
#[derive(Debug, Clone, sqlx::FromRow)]
pub struct DefenceFigurine {
    pub id: Uuid,
    pub name: String,
    pub slug: Option<String>,
    pub material: Option<String>,
    pub dimensions: Option<String>,
    pub is_visible: bool,
}

impl Repository {
    pub async fn list_defence_figurines(&self) -> Result<Vec<DefenceFigurine>> {
        Ok(sqlx::query_as::<_, DefenceFigurine>(
            "SELECT id, name, slug, material, dimensions, is_visible FROM figurines ORDER BY sort_order, name",
        )
        .fetch_all(&self.pg_pool)
        .await?)
    }

    /// Прошлый выбор в мастере начала партии.
    pub async fn defence_last_choice(&self, user_id: Uuid) -> Result<Option<crate::defence::DefenceLastChoice>> {
        let row: Option<(Option<Uuid>, bool, bool, Option<String>, i16, Vec<Uuid>)> = sqlx::query_as(
            "SELECT figurine_id, hard, endless, condition, squad_size, card_ids FROM defence_last_choice WHERE user_id = $1",
        )
        .bind(user_id)
        .fetch_optional(&self.pg_pool)
        .await?;
        Ok(row.map(|(figurine_id, hard, endless, condition, size, card_ids)| crate::defence::DefenceLastChoice {
            figurine_id,
            hard,
            endless,
            condition,
            squad_size: size.clamp(1, 3) as u8,
            card_ids,
        }))
    }

    pub async fn save_defence_last_choice(
        &self,
        user_id: Uuid,
        figurine_id: Uuid,
        hard: bool,
        endless: bool,
        condition: Option<&str>,
        squad_size: u8,
        card_ids: &[Uuid],
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO defence_last_choice (user_id, figurine_id, hard, endless, condition, squad_size, card_ids)
             VALUES ($1, $2, $3, $4, $5, $6, $7)
             ON CONFLICT (user_id) DO UPDATE SET figurine_id = $2, hard = $3, endless = $4, condition = $5,
                 squad_size = $6, card_ids = $7, updated_at = NOW()",
        )
        .bind(user_id)
        .bind(figurine_id)
        .bind(hard)
        .bind(endless)
        .bind(condition)
        .bind(i16::from(squad_size))
        .bind(card_ids)
        .execute(&self.pg_pool)
        .await?;
        Ok(())
    }
}

impl Repository {
    /// Партия между волнами: записать (или заменить).
    pub async fn save_coop_room(&self, id: Uuid, data: &serde_json::Value) -> Result<()> {
        sqlx::query(
            "INSERT INTO defence_coop_rooms (id, data) VALUES ($1, $2)
             ON CONFLICT (id) DO UPDATE SET data = EXCLUDED.data, updated_at = NOW() WHERE NOT defence_coop_rooms.finished",
        )
        .bind(id)
        .bind(data)
        .execute(&self.pg_pool)
        .await?;
        Ok(())
    }

    pub async fn finish_coop_room(&self, id: Uuid) -> Result<()> {
        sqlx::query("UPDATE defence_coop_rooms SET finished = TRUE, updated_at = NOW() WHERE id = $1").bind(id).execute(&self.pg_pool).await?;
        Ok(())
    }

    /// Незаконченные партии не старше суток: их поднимают после перезапуска.
    pub async fn load_open_coop_rooms(&self) -> Result<Vec<serde_json::Value>> {
        let rows: Vec<(serde_json::Value,)> =
            sqlx::query_as("SELECT data FROM defence_coop_rooms WHERE NOT finished AND updated_at > NOW() - INTERVAL '24 hours'")
                .fetch_all(&self.pg_pool)
                .await?;
        Ok(rows.into_iter().map(|r| r.0).collect())
    }

    /// Итог совместной партии для одного человека: пыль в кошелёк (в пределах суточного
    /// предела режима, ключ — номер партии: повтор ничего не даёт), опыт его карты, победа
    /// (открывает хард и печать, как в одиночной) и рекорд совместной партии. Возвращает
    /// (сколько пыли записано, первая ли это победа на работе).
    #[allow(clippy::too_many_arguments)]
    pub async fn finish_coop_seat(
        &self,
        user_id: Uuid,
        room_id: Uuid,
        dust: i32,
        cap: i32,
        xp: Option<(Uuid, i32)>,
        win: Option<(Uuid, bool, Option<(String, String)>)>,
        best: Option<(Uuid, bool, i16, i16)>,
    ) -> Result<(i32, bool)> {
        let mut tx = self.pg_pool.begin().await?;
        // Одна выплата на человека и партию: повтор (после сбоя или перезапуска) ничего не даёт — ни пыли, ни опыта, ни победы.
        let fresh = sqlx::query("INSERT INTO defence_coop_paid (room_id, user_id) VALUES ($1, $2) ON CONFLICT DO NOTHING")
            .bind(room_id)
            .bind(user_id)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        if fresh == 0 {
            return Ok((0, false));
        }
        let given = credit_defence_dust(&mut tx, user_id, dust, room_id, cap).await?;
        if let Some((card_id, xp)) = xp.filter(|(_, x)| *x > 0) {
            sqlx::query(
                "INSERT INTO defence_card_levels (user_id, card_id, xp) VALUES ($1, $2, $3)
                 ON CONFLICT (user_id, card_id) DO UPDATE
                    SET xp = defence_card_levels.xp + EXCLUDED.xp, updated_at = NOW()",
            )
            .bind(user_id)
            .bind(card_id)
            .bind(xp)
            .execute(&mut *tx)
            .await?;
        }
        let mut first_win = false;
        if let Some((figurine_id, hard, unlock)) = &win {
            let res = sqlx::query("INSERT INTO defence_wins (user_id, figurine_id, hard, run_id) VALUES ($1, $2, $3, $4) ON CONFLICT DO NOTHING")
                .bind(user_id)
                .bind(figurine_id)
                .bind(hard)
                .bind(room_id)
                .execute(&mut *tx)
                .await?;
            first_win = res.rows_affected() > 0;
            if let (true, Some((kind, key))) = (first_win, unlock) {
                sqlx::query("INSERT INTO defence_unlocks (user_id, kind, key) VALUES ($1, $2, $3) ON CONFLICT DO NOTHING")
                    .bind(user_id)
                    .bind(kind)
                    .bind(key)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        if let Some((figurine_id, hard, stars, waves)) = best {
            sqlx::query(
                "INSERT INTO defence_coop_bests (user_id, figurine_id, hard, stars, waves) VALUES ($1, $2, $3, $4, $5)
                 ON CONFLICT (user_id, figurine_id, hard) DO UPDATE
                    SET stars = GREATEST(defence_coop_bests.stars, EXCLUDED.stars),
                        waves = GREATEST(defence_coop_bests.waves, EXCLUDED.waves), updated_at = NOW()",
            )
            .bind(user_id)
            .bind(figurine_id)
            .bind(hard)
            .bind(stars.clamp(0, 255))
            .bind(waves.clamp(0, 255))
            .execute(&mut *tx)
            .await?;
        }
        tx.commit().await?;
        Ok((given, first_win))
    }
}
