use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Lightweight, non-secret local productivity statistics persisted to
/// `%APPDATA%\FlowingPen\stats.json`. Contains zero transcripts or API keys.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct DictationStats {
    pub total_dictations: u64,
    pub total_words: u64,
    pub last_dictation_date: Option<String>,
    pub streak_days: u64,
}

/// Counts whitespace-separated words in `text`.
pub fn count_words(text: &str) -> u64 {
    text.split_whitespace().count() as u64
}

/// Converts a Unix timestamp in seconds to a UTC `(year, month, day)` string (`YYYY-MM-DD`).
/// Uses Howard Hinnant's civil-from-days algorithm with zero extra crate dependencies.
pub fn unix_secs_to_utc_date(secs: u64) -> String {
    let z = (secs / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}-{d:02}")
}

pub fn today_utc_date() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    unix_secs_to_utc_date(secs)
}

fn parse_date_to_days(date: &str) -> Option<i64> {
    let mut parts = date.trim().split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: u32 = parts.next()?.parse().ok()?;
    let d: u32 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = (y_adj - era * 400) as u64;
    let mp = if m > 2 { m - 3 } else { m + 9 } as u64;
    let doy = (153 * mp + 2) / 5 + d as u64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe as i64 - 719_468)
}

/// Updates `stats` for a completed dictation on `date` (`YYYY-MM-DD`).
/// - Same day: keeps `streak_days` unchanged (at least 1).
/// - Next day: increments `streak_days`.
/// - Missed day (or first dictation): resets `streak_days` to 1.
pub fn record_dictation_on(stats: &mut DictationStats, text: &str, date: &str) {
    let words = count_words(text);
    if words == 0 {
        return;
    }
    stats.total_dictations = stats.total_dictations.saturating_add(1);
    stats.total_words = stats.total_words.saturating_add(words);

    match stats.last_dictation_date.as_deref() {
        Some(prev) if prev == date => {
            if stats.streak_days == 0 {
                stats.streak_days = 1;
            }
        }
        Some(prev) => {
            let diff = match (parse_date_to_days(prev), parse_date_to_days(date)) {
                (Some(p), Some(c)) => c - p,
                _ => -1,
            };
            if diff == 1 {
                stats.streak_days = stats.streak_days.max(1).saturating_add(1);
            } else {
                stats.streak_days = 1;
            }
        }
        None => {
            stats.streak_days = 1;
        }
    }

    stats.last_dictation_date = Some(date.to_string());
}

pub fn stats_path() -> Result<PathBuf> {
    let cfg = crate::config::config_path()?;
    let parent = cfg
        .parent()
        .context("Failed to resolve FlowingPen config directory")?;
    Ok(parent.join("stats.json"))
}

pub fn load_stats_at(path: &Path) -> DictationStats {
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<DictationStats>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_stats_at(path: &Path, stats: &DictationStats) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create {}", parent.display()))?;
    }
    let json = serde_json::to_string_pretty(stats).context("Failed to serialize stats")?;
    let tmp_path = path.with_extension("json.tmp");
    fs::write(&tmp_path, json)
        .with_context(|| format!("Failed to write {}", tmp_path.display()))?;
    fs::rename(&tmp_path, path)
        .with_context(|| format!("Failed to finalize {}", path.display()))?;
    Ok(())
}

pub fn load_stats() -> DictationStats {
    stats_path().map(|p| load_stats_at(&p)).unwrap_or_default()
}

pub fn save_stats(stats: &DictationStats) -> Result<()> {
    let path = stats_path()?;
    save_stats_at(&path, stats)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_words_handles_blank_and_spacing() {
        assert_eq!(count_words(""), 0);
        assert_eq!(count_words("   \n\t "), 0);
        assert_eq!(count_words("hello world"), 2);
        assert_eq!(count_words("  one   two\nthree  "), 3);
    }

    #[test]
    fn streak_rollover_handles_same_next_and_missed_days() {
        let mut s = DictationStats::default();
        record_dictation_on(&mut s, "first test sentence", "2026-12-20");
        assert_eq!(s.total_dictations, 1);
        assert_eq!(s.total_words, 3);
        assert_eq!(s.streak_days, 1);
        assert_eq!(s.last_dictation_date.as_deref(), Some("2026-12-20"));

        // Same day: increments dictations/words, streak stays 1.
        record_dictation_on(&mut s, "two words", "2026-12-20");
        assert_eq!(s.total_dictations, 2);
        assert_eq!(s.total_words, 5);
        assert_eq!(s.streak_days, 1);

        // Next day: streak increments to 2.
        record_dictation_on(&mut s, "next day", "2026-12-21");
        assert_eq!(s.streak_days, 2);
        assert_eq!(s.total_dictations, 3);

        // Missed a day: streak resets to 1.
        record_dictation_on(&mut s, "after gap", "2026-12-24");
        assert_eq!(s.streak_days, 1);
        assert_eq!(s.total_dictations, 4);
    }

    #[test]
    fn stats_save_load_and_reset_round_trip() {
        let tmp = std::env::temp_dir().join(format!(
            "flowing-pen-stats-test-{}.json",
            std::process::id()
        ));
        let _ = fs::remove_file(&tmp);

        let mut s = DictationStats::default();
        record_dictation_on(&mut s, "hello flowing pen", "2026-12-24");
        save_stats_at(&tmp, &s).expect("save stats");
        let loaded = load_stats_at(&tmp);
        assert_eq!(loaded, s);

        let reset = DictationStats::default();
        save_stats_at(&tmp, &reset).expect("save reset stats");
        assert_eq!(load_stats_at(&tmp), DictationStats::default());
        let _ = fs::remove_file(&tmp);
    }
}
