-- InkNote 工作空间 v1：知识库/文件夹/文档/任务/标签/资源/链接 + FTS5 全文索引
-- 幂等写法：对全新库建表，对原 Drizzle 库为 no-op。

CREATE TABLE IF NOT EXISTS `spaces` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`name` text DEFAULT '' NOT NULL,
	`icon` text DEFAULT '📁' NOT NULL,
	`created_at` integer DEFAULT 0 NOT NULL
);

CREATE TABLE IF NOT EXISTS `folders` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`space_id` integer DEFAULT 0 NOT NULL,
	`parent_id` integer,
	`name` text DEFAULT '' NOT NULL,
	`sort_order` integer DEFAULT 0 NOT NULL,
	`created_at` integer DEFAULT 0 NOT NULL
);

CREATE TABLE IF NOT EXISTS `docs` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`space_id` integer DEFAULT 0 NOT NULL,
	`folder_id` integer,
	`title` text DEFAULT '未命名' NOT NULL,
	`content` text DEFAULT '' NOT NULL,
	`favorite` integer DEFAULT 0 NOT NULL,
	`pinned` integer DEFAULT 0 NOT NULL,
	`created_at` integer DEFAULT 0 NOT NULL,
	`updated_at` integer DEFAULT 0 NOT NULL
);

CREATE TABLE IF NOT EXISTS `doc_versions` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`doc_id` integer DEFAULT 0 NOT NULL,
	`title` text DEFAULT '' NOT NULL,
	`content` text DEFAULT '' NOT NULL,
	`created_at` integer DEFAULT 0 NOT NULL
);

CREATE TABLE IF NOT EXISTS `tags` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`name` text DEFAULT '' NOT NULL,
	`color` text DEFAULT '#4c6ef5' NOT NULL
);

CREATE TABLE IF NOT EXISTS `doc_tags` (
	`doc_id` integer NOT NULL,
	`tag_id` integer NOT NULL,
	PRIMARY KEY(`doc_id`, `tag_id`)
);

CREATE TABLE IF NOT EXISTS `tasks` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`title` text DEFAULT '' NOT NULL,
	`notes` text DEFAULT '' NOT NULL,
	`status` text DEFAULT 'todo' NOT NULL,
	`priority` integer DEFAULT 1 NOT NULL,
	`due_date` integer,
	`parent_id` integer,
	`doc_id` integer,
	`sort_order` integer DEFAULT 0 NOT NULL,
	`created_at` integer DEFAULT 0 NOT NULL,
	`updated_at` integer DEFAULT 0 NOT NULL,
	`completed_at` integer
);

CREATE TABLE IF NOT EXISTS `task_tags` (
	`task_id` integer NOT NULL,
	`tag_id` integer NOT NULL,
	PRIMARY KEY(`task_id`, `tag_id`)
);

CREATE TABLE IF NOT EXISTS `resources` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`name` text DEFAULT '' NOT NULL,
	`rel_path` text DEFAULT '' NOT NULL,
	`mime` text DEFAULT '' NOT NULL,
	`size` integer DEFAULT 0 NOT NULL,
	`kind` text DEFAULT 'file' NOT NULL,
	`created_at` integer DEFAULT 0 NOT NULL
);

CREATE TABLE IF NOT EXISTS `doc_resources` (
	`doc_id` integer NOT NULL,
	`resource_id` integer NOT NULL,
	PRIMARY KEY(`doc_id`, `resource_id`)
);

CREATE TABLE IF NOT EXISTS `links` (
	`id` integer PRIMARY KEY AUTOINCREMENT NOT NULL,
	`from_doc_id` integer NOT NULL,
	`to_doc_id` integer NOT NULL
);

-- FTS5 全文索引（external content + 触发器同步）
CREATE VIRTUAL TABLE IF NOT EXISTS `docs_fts` USING fts5(title, content, content='docs', content_rowid='id');

CREATE TRIGGER IF NOT EXISTS docs_fts_insert AFTER INSERT ON docs BEGIN
	INSERT INTO docs_fts(rowid, title, content) VALUES (new.id, new.title, new.content);
END;

CREATE TRIGGER IF NOT EXISTS docs_fts_delete AFTER DELETE ON docs BEGIN
	INSERT INTO docs_fts(docs_fts, rowid, title, content) VALUES ('delete', old.id, old.title, old.content);
END;

CREATE TRIGGER IF NOT EXISTS docs_fts_update AFTER UPDATE ON docs BEGIN
	INSERT INTO docs_fts(docs_fts, rowid, title, content) VALUES ('delete', old.id, old.title, old.content);
	INSERT INTO docs_fts(rowid, title, content) VALUES (new.id, new.title, new.content);
END;

CREATE VIRTUAL TABLE IF NOT EXISTS `tasks_fts` USING fts5(title, notes, content='tasks', content_rowid='id');

CREATE TRIGGER IF NOT EXISTS tasks_fts_insert AFTER INSERT ON tasks BEGIN
	INSERT INTO tasks_fts(rowid, title, notes) VALUES (new.id, new.title, new.notes);
END;

CREATE TRIGGER IF NOT EXISTS tasks_fts_delete AFTER DELETE ON tasks BEGIN
	INSERT INTO tasks_fts(tasks_fts, rowid, title, notes) VALUES ('delete', old.id, old.title, old.notes);
END;

CREATE TRIGGER IF NOT EXISTS tasks_fts_update AFTER UPDATE ON tasks BEGIN
	INSERT INTO tasks_fts(tasks_fts, rowid, title, notes) VALUES ('delete', old.id, old.title, old.notes);
	INSERT INTO tasks_fts(rowid, title, notes) VALUES (new.id, new.title, new.notes);
END;
