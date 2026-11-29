# 项目骨架与分层示例

## 一、完整目录骨架

```text
my-app/
├── src/                          # 前端
│   ├── api/
│   │   ├── client.ts
│   │   ├── notes.ts
│   │   └── settings.ts
│   ├── components/
│   ├── composables/
│   ├── layouts/
│   │   └── AppShell.vue
│   ├── router/
│   ├── stores/
│   ├── views/
│   ├── styles/
│   └── main.ts
├── src-tauri/
│   ├── Cargo.toml
│   ├── migrations/
│   ├── capabilities/
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   ├── error.rs
│   │   ├── state.rs
│   │   ├── commands/
│   │   ├── services/
│   │   ├── repositories/
│   │   ├── models/
│   │   ├── db/
│   │   └── platform/
│   └── tauri.conf.json
├── package.json
└── vite.config.ts
```

## 二、lib.rs 只做装配

```rust
mod commands;
mod db;
mod error;
mod models;
mod platform;
mod repositories;
mod services;
mod state;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::block_on(async move {
                let pool = db::init(&handle).await?;
                app.manage(state::AppState::new(pool));
                Ok::<_, Box<dyn std::error::Error>>(())
            })
        })
        .invoke_handler(tauri::generate_handler![
            commands::notes::list_notes,
            commands::notes::create_note,
            commands::settings::get_settings,
            commands::settings::save_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

`setup` 中 `block_on` 适合必须完成才能开窗的初始化（数据库迁移）。如果初始化较慢，可先开窗显示加载页，再异步初始化并通知前端。

## 三、state.rs

```rust
use sqlx::SqlitePool;

pub struct AppState {
    pub pool: SqlitePool,
}

impl AppState {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}
```

## 四、models

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub updated_at: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateNoteInput {
    pub title: String,
    pub content: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NoteDto {
    pub id: String,
    pub title: String,
    pub content: String,
    pub updated_at: i64,
}

impl From<Note> for NoteDto {
    fn from(note: Note) -> Self {
        Self {
            id: note.id,
            title: note.title,
            content: note.content,
            updated_at: note.updated_at,
        }
    }
}
```

## 五、repository

```rust
use sqlx::SqlitePool;
use crate::models::Note;

pub async fn list(pool: &SqlitePool, limit: i64) -> Result<Vec<Note>, sqlx::Error> {
    let rows = sqlx::query_as::<_, (String, String, String, i64)>(
        "SELECT id, title, content, updated_at FROM notes ORDER BY updated_at DESC LIMIT ?",
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, title, content, updated_at)| Note { id, title, content, updated_at })
        .collect())
}

pub async fn insert(pool: &SqlitePool, note: &Note) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO notes (id, title, content, updated_at) VALUES (?, ?, ?, ?)",
    )
    .bind(&note.id)
    .bind(&note.title)
    .bind(&note.content)
    .bind(note.updated_at)
    .execute(pool)
    .await?;
    Ok(())
}
```

## 六、service

```rust
use sqlx::SqlitePool;
use crate::error::AppError;
use crate::models::{CreateNoteInput, Note};
use crate::repositories::note_repository;

pub async fn create(pool: &SqlitePool, input: CreateNoteInput) -> Result<Note, AppError> {
    let title = input.title.trim();
    if title.is_empty() {
        return Err(AppError::Invalid("标题不能为空".into()));
    }
    if title.chars().count() > 120 {
        return Err(AppError::Invalid("标题过长".into()));
    }

    let note = Note {
        id: uuid::Uuid::new_v4().to_string(),
        title: title.to_string(),
        content: input.content,
        updated_at: now_ms(),
    };
    note_repository::insert(pool, &note).await?;
    Ok(note)
}

fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}
```

## 七、command

```rust
use tauri::State;
use crate::error::AppError;
use crate::models::{CreateNoteInput, NoteDto};
use crate::services::note_service;
use crate::state::AppState;

#[tauri::command]
pub async fn list_notes(state: State<'_, AppState>) -> Result<Vec<NoteDto>, AppError> {
    let notes = note_service::list(&state.pool, 200).await?;
    Ok(notes.into_iter().map(NoteDto::from).collect())
}

#[tauri::command]
pub async fn create_note(
    state: State<'_, AppState>,
    input: CreateNoteInput,
) -> Result<NoteDto, AppError> {
    let note = note_service::create(&state.pool, input).await?;
    Ok(note.into())
}
```

## 八、错误

```rust
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("参数错误: {0}")]
    Invalid(String),
    #[error("未找到: {0}")]
    NotFound(String),
    #[error("数据库错误: {0}")]
    Db(#[from] sqlx::Error),
    #[error("I/O 错误: {0}")]
    Io(#[from] std::io::Error),
}

impl serde::Serialize for AppError {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}
```

## 九、前端 API 层

```ts
// src/api/notes.ts
import { invoke } from "@tauri-apps/api/core";

export interface NoteDto {
  id: string;
  title: string;
  content: string;
  updatedAt: number;
}

export interface CreateNoteInput {
  title: string;
  content: string;
}

export const listNotes = () => invoke<NoteDto[]>("list_notes");
export const createNote = (input: CreateNoteInput) =>
  invoke<NoteDto>("create_note", { input });
```

```ts
// src/stores/notes.ts（Pinia）
import { defineStore } from "pinia";
import { ref } from "vue";
import { listNotes, createNote, type NoteDto } from "@/api/notes";

export const useNotesStore = defineStore("notes", () => {
  const items = ref<NoteDto[]>([]);
  const loading = ref(false);

  async function refresh() {
    loading.value = true;
    try {
      items.value = await listNotes();
    } finally {
      loading.value = false;
    }
  }

  async function add(title: string, content: string) {
    const note = await createNote({ title, content });
    items.value.unshift(note);
  }

  return { items, loading, refresh, add };
});
```

## 十、测试边界

| 层 | 测试方式 | 是否需要 Tauri |
|---|---|---|
| service | 直接调用，传入内存 SQLite | 不需要 |
| repository | 内存/临时 SQLite | 不需要 |
| command | `tauri::test` mock 或提取纯函数 | 可选 |
| 前端组件 | Vitest + mock API | 不需要 |
| IPC 集成 | 启动应用/端到端脚本 | 需要 |

优先把业务规则放 service，让大部分测试不依赖 Tauri 运行时。

## 十一、大型项目演进

```text
src-tauri/src/
├── domains/
│   ├── notes/
│   │   ├── command.rs
│   │   ├── service.rs
│   │   ├── repository.rs
│   │   └── model.rs
│   ├── billing/
│   └── sync/
├── shared/
│   ├── error.rs
│   ├── db.rs
│   └── platform/
└── lib.rs
```

演进原则：

- 先按业务域分目录，再考虑抽 crate。
- 域之间通过 service 接口或事件交互，不直接访问对方表。
- 可选能力做成独立 crate/插件，避免主工程膨胀。
- 公共基础设施（日志、错误、配置）放 `shared/`，不要复制到每个域。
