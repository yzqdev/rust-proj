use crate::models::{NotePage, ReminderEntry, SearchHit};
use chrono::{Local, NaiveDateTime};

pub fn search(pages: &[NotePage], term: &str) -> Vec<SearchHit> {
    if term.trim().is_empty() { return Vec::new(); }
    let needle = term.to_lowercase();
    let mut hits = Vec::new();
    for p in pages {
        let mut page_hits = 0;
        for (i, line) in p.content.lines().enumerate() {
            if line.to_lowercase().contains(&needle) {
                let idx = line.to_lowercase().find(&needle).unwrap();
                let start = idx.saturating_sub(20);
                let end = (idx + needle.len() + 60).min(line.len());
                hits.push(SearchHit {
                    page_id: p.id.clone(),
                    page_title: p.title.clone(),
                    line: (i + 1) as i32,
                    snippet: line[start..end].to_string(),
                });
                page_hits += 1;
                if page_hits >= 50 || hits.len() >= 200 { return hits; }
            }
        }
    }
    hits
}

/// 扫描所有页面的 @提醒 / @remind 标记。
pub fn refresh_reminders(pages: &[NotePage], existing: &[ReminderEntry]) -> Vec<ReminderEntry> {
    let mut entries = Vec::new();
    for p in pages {
        for line in p.content.lines() {
            if let Some((text, time)) = parse_reminder(line, &p.title) {
                let triggered = existing
                    .iter()
                    .any(|e| e.page_id == p.id && e.time == time && e.text == text && e.triggered);
                entries.push(ReminderEntry { page_id: p.id.clone(), text, time, triggered });
            }
        }
    }
    entries
}

fn parse_reminder(line: &str, page_title: &str) -> Option<(String, String)> {
    let lower = line.to_lowercase();
    let marker_pos = lower.find("@提醒").or_else(|| lower.find("@remind"))?;
    let rest = &line[marker_pos..];
    let parts: Vec<&str> = rest.split_whitespace().collect();
    if parts.len() < 3 { return None; }
    let date = parts.get(1)?.replace('/', "-");
    let time_str = parts.get(2)?;
    let datetime = format!("{date} {time_str}");
    let parsed = NaiveDateTime::parse_from_str(&datetime, "%Y-%m-%d %H:%M:%S")
        .or_else(|_| NaiveDateTime::parse_from_str(&datetime, "%Y-%m-%d %H:%M"))
        .ok()?;
    let text = if parts.len() > 3 {
        parts[3..].join(" ")
    } else {
        page_title.to_string()
    };
    Some((text, parsed.format("%Y-%m-%d %H:%M:%S").to_string()))
}

pub fn due_reminders(entries: &[ReminderEntry]) -> Vec<ReminderEntry> {
    let now = Local::now();
    entries
        .iter()
        .filter(|e| {
            if e.triggered { return false; }
            NaiveDateTime::parse_from_str(&e.time, "%Y-%m-%d %H:%M:%S")
                .map(|t| t <= now.naive_local())
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

pub fn upcoming(entries: &[ReminderEntry]) -> Vec<ReminderEntry> {
    let now = Local::now();
    let mut result: Vec<_> = entries
        .iter()
        .filter(|e| {
            if e.triggered { return false; }
            NaiveDateTime::parse_from_str(&e.time, "%Y-%m-%d %H:%M:%S")
                .map(|t| t > now.naive_local())
                .unwrap_or(false)
        })
        .cloned()
        .collect();
    result.sort_by(|a, b| a.time.cmp(&b.time));
    result
}
