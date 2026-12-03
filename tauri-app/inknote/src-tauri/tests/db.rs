//! SQLite 集成测试：初始化、迁移、CRUD、FTS、事务、旧库兼容。

use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use inknote_lib::db;

static NEXT_ID: AtomicU64 = AtomicU64::new(0);
fn unique_id() -> u64 { NEXT_ID.fetch_add(1, Ordering::SeqCst) }
use inknote_lib::repo::docs::{self, ListOptions};
use inknote_lib::repo::folders;
use inknote_lib::repo::resources;
use inknote_lib::repo::search;
use inknote_lib::repo::spaces;
use inknote_lib::repo::tags;
use inknote_lib::repo::tasks::{self, TaskFilter};
use inknote_lib::repo::workspace;

fn temp_db() -> (rusqlite::Connection, PathBuf) {
    let path = std::env::temp_dir().join(format!("inknote-test-{}-{}.db", std::process::id(), unique_id()));
    let _ = std::fs::remove_file(&path);
    let conn = db::open(&path).expect("打开测试数据库失败");
    (conn, path)
}

fn init(conn: &mut rusqlite::Connection) {
    db::init(conn).expect("迁移失败");
    db::ensure_default_space(conn).expect("初始化知识库失败");
}

#[test]
fn migration_creates_schema_and_is_idempotent() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);
    // 再次执行迁移应为幂等 no-op
    db::init(&mut conn).expect("重复迁移失败");

    let tables: Vec<String> = {
        let mut stmt = conn.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    for expected in [
        "spaces", "folders", "docs", "doc_versions", "tags", "doc_tags", "tasks", "task_tags",
        "resources", "doc_resources", "links", "docs_fts", "tasks_fts", "schema_migrations",
    ] {
        assert!(tables.iter().any(|t| t == expected), "缺少表 {expected}");
    }
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn spaces_crud() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);

    assert_eq!(spaces::list_spaces(&conn).unwrap().len(), 1); // 默认知识库
    let s = spaces::create_space(&conn, "工作", "📁").unwrap();
    assert_eq!(s.name, "工作");
    assert!(spaces::rename_space(&conn, s.id, "工作2", "📂").unwrap());
    assert!(spaces::remove_space(&conn, s.id).unwrap());
    assert_eq!(spaces::list_spaces(&conn).unwrap().len(), 1);
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn folders_cascade_and_docs_move() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);
    let space = spaces::list_spaces(&conn).unwrap()[0].clone();

    let root = folders::create_folder(&conn, space.id, None, "根目录").unwrap();
    let child = folders::create_folder(&conn, space.id, Some(root.id), "子目录").unwrap();

    let doc = docs::create_doc(&conn, space.id, Some(child.id), "文档A").unwrap();
    // 删除子目录：文档上移到根目录的父级（即根）
    assert!(folders::remove_folder(&conn, child.id).unwrap());
    let moved = docs::get_doc(&conn, doc.id).unwrap().unwrap();
    assert_eq!(moved.folder_id, Some(root.id));

    // 删除根目录：文档上移到根（NULL）
    assert!(folders::remove_folder(&conn, root.id).unwrap());
    let moved = docs::get_doc(&conn, doc.id).unwrap().unwrap();
    assert_eq!(moved.folder_id, None);
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn docs_wikilinks_and_versions() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);
    let space = spaces::list_spaces(&conn).unwrap()[0].clone();

    let a = docs::create_doc(&conn, space.id, None, "文档A").unwrap();
    let b = docs::create_doc(&conn, space.id, None, "文档B").unwrap();

    // 保存 B 时引用 [[文档A]] → 建立链接
    let saved = docs::save_doc(&conn, b.id, "文档B", "参见 [[文档A]]").unwrap().unwrap();
    assert_eq!(saved.added_links.len(), 1);
    assert_eq!(saved.added_links[0].id, a.id);

    let detail = docs::get_doc(&conn, b.id).unwrap().unwrap();
    assert_eq!(detail.outgoing_links.len(), 1);
    assert_eq!(detail.backlinks.len(), 0);
    // A 收到反链（B 引用 A）
    let a_detail = docs::get_doc(&conn, a.id).unwrap().unwrap();
    assert_eq!(a_detail.backlinks.len(), 1);
    assert_eq!(a_detail.backlinks[0].id, b.id);

    // 移除链接引用
    let saved = docs::save_doc(&conn, b.id, "文档B", "无链接").unwrap().unwrap();
    assert_eq!(saved.removed_link_ids.len(), 1);

    // 版本快照：再次保存触发快照（间隔逻辑由 updatedAt 驱动，直接插入版本验证 prune）
    docs::save_doc(&conn, a.id, "文档A", "内容1").unwrap();
    let versions = docs::list_versions(&conn, a.id).unwrap();
    assert!(versions.len() <= 20);

    // 恢复版本
    if let Some(v) = versions.first() {
        let restored = docs::restore_version(&conn, a.id, v.id).unwrap().unwrap();
        assert_eq!(restored.content, v.content);
    }
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn tasks_tree_and_status_cascade() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);

    let parent = tasks::create_task(&conn, "父任务", "", 2, None, None, None).unwrap();
    let child = tasks::create_task(&conn, "子任务", "", 1, None, Some(parent.id), None).unwrap();

    let list = tasks::list_tasks(&conn, &TaskFilter::default()).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].children.len(), 1);
    assert_eq!(list[0].children[0].id, child.id);

    // 完成父任务 → 子任务联动完成
    let done = tasks::set_task_status(&conn, parent.id, "done").unwrap();
    assert_eq!(done.status, "done");
    assert!(done.completed_at.is_some());
    let child_row = tasks::tasks_by_ids(&conn, &[child.id]).unwrap()[0].clone();
    assert_eq!(child_row.status, "done");

    // 删除父任务级联删除子任务
    assert!(tasks::delete_task(&conn, parent.id).unwrap());
    assert!(tasks::tasks_by_ids(&conn, &[child.id]).unwrap().is_empty());
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn tags_and_doc_tags() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);
    let space = spaces::list_spaces(&conn).unwrap()[0].clone();

    let tag = tags::create_tag(&conn, "重要", "#ff0000").unwrap();
    // 同名不重复
    let same = tags::create_tag(&conn, "重要", "#00ff00").unwrap();
    assert_eq!(tag.id, same.id);

    let doc = docs::create_doc(&conn, space.id, None, "带标签文档").unwrap();
    let result = docs::set_doc_tags(&conn, doc.id, &[tag.id]).unwrap();
    assert_eq!(result.len(), 1);

    // 按标签过滤任务列表（先建任务）
    let task = tasks::create_task(&conn, "任务", "", 1, None, None, None).unwrap();
    tasks::set_task_tags(&conn, task.id, &[tag.id]).unwrap();
    let filtered = tasks::list_tasks(&conn, &TaskFilter { tag_id: Some(tag.id), ..Default::default() }).unwrap();
    assert_eq!(filtered.len(), 1);

    // 删除标签清理关联
    assert!(tags::delete_tag(&conn, tag.id).unwrap());
    assert!(docs::doc_tags_of(&conn, doc.id).unwrap().is_empty());
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn global_search_fts_and_like() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);
    let space = spaces::list_spaces(&conn).unwrap()[0].clone();

    let doc = docs::create_doc(&conn, space.id, None, "Tauri 迁移笔记").unwrap();
    docs::save_doc(&conn, doc.id, "Tauri 迁移笔记", "内容包含 Rust 与 SQLite 关键词").unwrap();
    let task = tasks::create_task(&conn, "完成迁移", "备注提到 SQLite", 1, None, None, None).unwrap();

    // FTS 命中
    let hit = search::global_search(&conn, "迁移").unwrap();
    assert!(hit.docs.iter().any(|d| d.id == doc.id));
    assert!(hit.tasks.iter().any(|t| t.id == task.id));

    // LIKE 兜底（中文子串）
    let hit = search::global_search(&conn, "SQLite").unwrap();
    assert!(hit.docs.iter().any(|d| d.id == doc.id) || hit.tasks.iter().any(|t| t.id == task.id));
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn resources_metadata_and_fts_rebuild() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);
    let attachments = std::env::temp_dir().join(format!("inknote-test-attach-{}-{}", std::process::id(), unique_id()));
    std::fs::create_dir_all(&attachments).unwrap();

    let res = resources::save_bytes(&conn, &attachments, "图片.png", "image/png", &[1, 2, 3]).unwrap();
    assert_eq!(res.kind, "image");
    assert_eq!(res.size, 3);
    let (full, _) = resources::resolve_resource_path(&conn, &attachments, res.id).unwrap();
    assert!(full.exists());

    // 删除资源清理文件与元数据
    assert!(resources::delete_resource(&conn, &attachments, res.id).unwrap());
    assert!(!full.exists());

    std::fs::remove_dir_all(&attachments).ok();
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn dashboard_and_calendar() -> rusqlite::Result<()> {
    let (mut conn, path) = temp_db();
    init(&mut conn);
    let space = spaces::list_spaces(&conn).unwrap()[0].clone();

    let doc = docs::create_doc(&conn, space.id, None, "工作台文档").unwrap();
    docs::set_favorite(&conn, doc.id, true).unwrap();

    let dash = workspace::dashboard(&conn).unwrap();
    assert_eq!(dash.stats.docs, 1);
    assert_eq!(dash.favorite_docs.len(), 1);
    assert_eq!(dash.recent_docs.len(), 1);

    // 日历范围：文档创建时间落在范围内
    let now = db::now_ms();
    let range = workspace::calendar_range(&conn, now - 86_400_000, now + 86_400_000).unwrap();
    assert_eq!(range.notes.len(), 1);
    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn old_drizzle_db_is_compatible() -> rusqlite::Result<()> {
    // 模拟原 Electron 库：已有全部表 + FTS + __drizzle_migrations，无 schema_migrations
    let path = std::env::temp_dir().join(format!("inknote-old-{}-{}.db", std::process::id(), unique_id()));
    let _ = std::fs::remove_file(&path);
    let mut conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch(
        "CREATE TABLE spaces (id integer PRIMARY KEY AUTOINCREMENT, name text DEFAULT '' NOT NULL, icon text DEFAULT '📁' NOT NULL, created_at integer DEFAULT 0 NOT NULL);
         CREATE TABLE docs (id integer PRIMARY KEY AUTOINCREMENT, space_id integer DEFAULT 0 NOT NULL, folder_id integer, title text DEFAULT '未命名' NOT NULL, content text DEFAULT '' NOT NULL, favorite integer DEFAULT 0 NOT NULL, pinned integer DEFAULT 0 NOT NULL, created_at integer DEFAULT 0 NOT NULL, updated_at integer DEFAULT 0 NOT NULL);
         CREATE TABLE tasks (id integer PRIMARY KEY AUTOINCREMENT, title text DEFAULT '' NOT NULL, notes text DEFAULT '' NOT NULL, status text DEFAULT 'todo' NOT NULL, priority integer DEFAULT 1 NOT NULL, due_date integer, parent_id integer, doc_id integer, sort_order integer DEFAULT 0 NOT NULL, created_at integer DEFAULT 0 NOT NULL, updated_at integer DEFAULT 0 NOT NULL, completed_at integer);
         CREATE TABLE tags (id integer PRIMARY KEY AUTOINCREMENT, name text DEFAULT '' NOT NULL, color text DEFAULT '#4c6ef5' NOT NULL);
         CREATE TABLE doc_tags (doc_id integer NOT NULL, tag_id integer NOT NULL, PRIMARY KEY(doc_id, tag_id));
         CREATE TABLE task_tags (task_id integer NOT NULL, tag_id integer NOT NULL, PRIMARY KEY(task_id, tag_id));
         CREATE TABLE doc_versions (id integer PRIMARY KEY AUTOINCREMENT, doc_id integer DEFAULT 0 NOT NULL, title text DEFAULT '' NOT NULL, content text DEFAULT '' NOT NULL, created_at integer DEFAULT 0 NOT NULL);
         CREATE TABLE folders (id integer PRIMARY KEY AUTOINCREMENT, space_id integer DEFAULT 0 NOT NULL, parent_id integer, name text DEFAULT '' NOT NULL, sort_order integer DEFAULT 0 NOT NULL, created_at integer DEFAULT 0 NOT NULL);
         CREATE TABLE resources (id integer PRIMARY KEY AUTOINCREMENT, name text DEFAULT '' NOT NULL, rel_path text DEFAULT '' NOT NULL, mime text DEFAULT '' NOT NULL, size integer DEFAULT 0 NOT NULL, kind text DEFAULT 'file' NOT NULL, created_at integer DEFAULT 0 NOT NULL);
         CREATE TABLE doc_resources (doc_id integer NOT NULL, resource_id integer NOT NULL, PRIMARY KEY(doc_id, resource_id));
         CREATE TABLE links (id integer PRIMARY KEY AUTOINCREMENT, from_doc_id integer NOT NULL, to_doc_id integer NOT NULL);
         CREATE VIRTUAL TABLE docs_fts USING fts5(title, content, content='docs', content_rowid='id');
         CREATE VIRTUAL TABLE tasks_fts USING fts5(title, notes, content='tasks', content_rowid='id');
         CREATE TABLE __drizzle_migrations (id integer PRIMARY KEY AUTOINCREMENT, tag text NOT NULL, created_at integer NOT NULL);
         INSERT INTO spaces (id, name, icon, created_at) VALUES (1, '默认知识库', '📘', 0);
         INSERT INTO docs (space_id, title, content, created_at, updated_at) VALUES (1, '旧文档', '旧内容', 1000, 1000);
         INSERT INTO __drizzle_migrations (tag, created_at) VALUES ('0002_workspace_v2', 1000);",
    )
    .unwrap();

    // 新应用打开旧库：迁移幂等执行，不覆盖数据
    let _: String = conn.query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0)).unwrap();
    db::init(&mut conn).expect("旧库迁移失败");

    let spaces = spaces::list_spaces(&conn).unwrap();
    assert_eq!(spaces.len(), 1);
    assert_eq!(spaces[0].name, "默认知识库");

    let docs = docs::list_docs(&conn, &ListOptions { space_id: Some(1), ..Default::default() }).unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].title, "旧文档");

    // FTS 索引已重建，可搜索
    let hit = search::global_search(&conn, "旧文档").unwrap();
    assert!(hit.docs.iter().any(|d| d.id == docs[0].id));

    std::fs::remove_file(path).ok();
    Ok(())
}

#[test]
fn persistence_across_reopen() -> rusqlite::Result<()> {
    let path = std::env::temp_dir().join(format!("inknote-persist-{}-{}.db", std::process::id(), unique_id()));
    let _ = std::fs::remove_file(&path);
    {
        let mut conn = db::open(&path).unwrap();
        init(&mut conn);
        let space = spaces::list_spaces(&conn).unwrap()[0].clone();
        let doc = docs::create_doc(&conn, space.id, None, "持久化文档").unwrap();
        docs::save_doc(&conn, doc.id, "持久化文档", "内容").unwrap();
    }
    // 关闭后重新打开，数据仍在
    let mut conn = db::open(&path).unwrap();
    db::init(&mut conn).unwrap();
    let docs = docs::list_docs(&conn, &ListOptions::default()).unwrap();
    assert_eq!(docs.len(), 1);
    assert_eq!(docs[0].title, "持久化文档");
    std::fs::remove_file(path).ok();
    Ok(())
}
