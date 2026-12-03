//! 工作台 / 日历 / 存储统计聚合查询。

use std::path::Path;

use chrono::{Local, TimeZone};
use rusqlite::{params, Connection};

use crate::db::{db_file_size, dir_size};
use crate::error::AppResult;
use crate::models::{CalendarRangeData, DashboardData, DashboardStats, DocSummary, StorageStats, Task};
use crate::repo::docs::{list_docs, ListOptions};
use crate::repo::tasks::{attach_tags, count_tasks, tags_of, tasks_in_range};

fn all_tasks(conn: &Connection) -> AppResult<Vec<Task>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, notes, status, priority, due_date, parent_id, doc_id, created_at, updated_at, completed_at FROM tasks",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(Task {
            id: r.get(0)?,
            title: r.get(1)?,
            notes: r.get(2)?,
            status: r.get(3)?,
            priority: r.get(4)?,
            due_date: r.get(5)?,
            parent_id: r.get(6)?,
            doc_id: r.get(7)?,
            created_at: r.get(8)?,
            updated_at: r.get(9)?,
            completed_at: r.get(10)?,
            tags: Vec::new(),
            children: Vec::new(),
        })
    })?;
    let mut tasks: Vec<Task> = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let tag_map = tags_of(conn, tasks.iter().map(|t| t.id).collect::<Vec<_>>().as_slice())?;
    attach_tags(&mut tasks, &tag_map);
    Ok(tasks)
}

pub fn dashboard(conn: &Connection) -> AppResult<DashboardData> {
    let (task_total, task_done) = count_tasks(conn)?;

    let now = Local::now();
    let today = now.date_naive();
    let day_start = Local
        .from_local_datetime(&today.and_hms_opt(0, 0, 0).unwrap())
        .unwrap()
        .timestamp_millis();
    let day_end = day_start + 86_400_000 - 1;

    let task_rows = all_tasks(conn)?;

    let mut today_tasks: Vec<Task> = task_rows
        .iter()
        .filter(|t| t.due_date.is_some() && t.status != "done" && t.due_date.unwrap() >= day_start && t.due_date.unwrap() <= day_end)
        .cloned()
        .collect();
    today_tasks.sort_by(|a, b| b.priority.cmp(&a.priority));

    let mut upcoming: Vec<Task> = task_rows
        .iter()
        .filter(|t| t.due_date.is_some() && t.status != "done" && t.due_date.unwrap() > day_end && t.due_date.unwrap() <= day_end + 7 * 86_400_000)
        .cloned()
        .collect();
    upcoming.sort_by_key(|t| t.due_date.unwrap_or(0));
    upcoming.truncate(8);

    let mut recent_done: Vec<Task> = task_rows
        .iter()
        .filter(|t| t.status == "done" && t.completed_at.is_some())
        .cloned()
        .collect();
    recent_done.sort_by(|a, b| b.completed_at.unwrap_or(0).cmp(&a.completed_at.unwrap_or(0)));
    recent_done.truncate(5);

    let count = |table: &str| -> AppResult<i64> {
        let c: i64 = conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))?;
        Ok(c)
    };

    Ok(DashboardData {
        stats: DashboardStats {
            docs: count("docs")?,
            tasks: task_total,
            done_tasks: task_done,
            resources: count("resources")?,
            spaces: count("spaces")?,
        },
        recent_docs: list_docs(conn, &ListOptions::default())?.into_iter().take(6).collect(),
        favorite_docs: list_docs(
            conn,
            &ListOptions { favorite: true, ..Default::default() },
        )?
        .into_iter()
        .take(6)
        .collect(),
        today_tasks,
        upcoming_tasks: upcoming,
        recent_done,
    })
}

pub fn calendar_range(conn: &Connection, start_day: i64, end_day: i64) -> AppResult<CalendarRangeData> {
    let task_rows = tasks_in_range(conn, start_day, end_day)?;

    let mut stmt = conn.prepare(
        "SELECT id, space_id, folder_id, title, favorite, pinned, created_at, updated_at FROM docs WHERE created_at >= ?1 AND created_at <= ?2 ORDER BY created_at DESC",
    )?;
    let note_rows: Vec<DocSummary> = stmt
        .query_map(params![start_day, end_day], |r| {
            Ok(DocSummary {
                id: r.get(0)?,
                space_id: r.get(1)?,
                folder_id: r.get(2)?,
                title: r.get(3)?,
                favorite: r.get::<_, i64>(4)? == 1,
                pinned: r.get::<_, i64>(5)? == 1,
                created_at: r.get(6)?,
                updated_at: r.get(7)?,
                tags: None,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(CalendarRangeData { tasks: task_rows, notes: note_rows })
}

pub fn storage_stats(db_path: &Path, attachments_dir: &Path, backups_dir: &Path, conn: &Connection) -> AppResult<StorageStats> {
    let integrity: String = conn.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))?;
    Ok(StorageStats {
        db_size: db_file_size(db_path),
        attachments_size: dir_size(attachments_dir),
        backups_size: dir_size(backups_dir),
        integrity,
    })
}
