<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { ElMessage } from 'element-plus'
import { Coin, Document } from '@element-plus/icons-vue'
import { invoke } from '../../services/api'
import type { SqlResult } from '../../shared/types/ipc'

interface DemoOp { label: string; sql: string }
const groups: Array<{ label: string; ops: DemoOp[] }> = [
  { label: '数据准备', ops: [
    { label: '初始化演示库', sql: 'DROP TABLE IF EXISTS Products;\nDROP TABLE IF EXISTS Categories;\nCREATE TABLE Categories (Id INTEGER PRIMARY KEY, Name TEXT NOT NULL);\nCREATE TABLE Products (Id INTEGER PRIMARY KEY, Name TEXT NOT NULL, CategoryId INTEGER, Price REAL NOT NULL, Stock INTEGER NOT NULL);' },
    { label: '重置演示数据', sql: 'DROP TABLE IF EXISTS OrderItems;\nDROP TABLE IF EXISTS Products;\nDROP TABLE IF EXISTS Categories;' },
  ] },
  { label: '查询操作', ops: [
    { label: '全表查询', sql: 'SELECT * FROM Products;' },
    { label: '条件查询 WHERE', sql: 'SELECT * FROM Products WHERE Price > 100;' },
    { label: '排序 ORDER BY', sql: 'SELECT Id, Name, Price FROM Products ORDER BY Price DESC;' },
    { label: '分页 LIMIT / OFFSET', sql: 'SELECT * FROM Products LIMIT 2 OFFSET 1;' },
    { label: '聚合 GROUP BY', sql: 'SELECT CategoryId, COUNT(*) AS Total FROM Products GROUP BY CategoryId;' },
    { label: '多表连接 JOIN', sql: 'SELECT p.Name, c.Name AS Category FROM Products p JOIN Categories c ON p.CategoryId = c.Id;' },
    { label: '子查询', sql: 'SELECT Name FROM Products WHERE CategoryId IN (SELECT Id FROM Categories WHERE Name = "角色");' },
  ] },
  { label: '写入操作', ops: [
    { label: '插入单条 INSERT', sql: "INSERT INTO Products (Name, CategoryId, Price, Stock) VALUES ('测试角色', 1, 160, 3);" },
    { label: '批量插入', sql: "INSERT INTO Products (Name, CategoryId, Price, Stock) VALUES ('A', 2, 10, 1), ('B', 2, 20, 2);" },
    { label: '更新 UPDATE', sql: 'UPDATE Products SET Stock = Stock + 1 WHERE Id = 1;' },
    { label: '删除 DELETE', sql: 'DELETE FROM Products WHERE Name = "测试角色";' },
  ] },
  { label: '事务', ops: [
    { label: '事务提交 COMMIT', sql: 'BEGIN; UPDATE Products SET Price = Price + 1 WHERE Id = 1; COMMIT;' },
    { label: '事务回滚 ROLLBACK', sql: 'BEGIN; UPDATE Products SET Price = Price - 1 WHERE Id = 1; ROLLBACK;' },
  ] },
  { label: '索引 / 元数据', ops: [
    { label: '创建索引 CREATE INDEX', sql: 'CREATE INDEX IF NOT EXISTS idx_products_name ON Products(Name);' },
    { label: '表列表 sqlite_master', sql: "SELECT name FROM sqlite_master WHERE type = 'table';" },
    { label: 'PRAGMA', sql: 'PRAGMA table_info(Products);' },
  ] },
]

const sql = ref('SELECT * FROM Products;')
const result = ref<SqlResult | null>(null)
const running = ref(false)
const currentLabel = ref('初始化演示库')

onMounted(() => {
  sql.value = groups[0].ops[0].sql
  void invoke('sql:initDemo')
  // 初始化后展示全表数据，但 SQL 框与当前操作保留初始化语句（与演示参考图一致）
  void execute('SELECT * FROM Products;')
})

async function execute(text: string): Promise<void> {
  running.value = true
  try { result.value = await invoke('sql:execute', { sql: text }) }
  finally { running.value = false }
}

function runOp(op: DemoOp): void {
  currentLabel.value = op.label
  sql.value = op.sql
  void execute(op.sql)
}

async function reset(): Promise<void> {
  currentLabel.value = '重置演示数据'
  sql.value = groups[0].ops[1].sql
  await invoke('sql:resetDemo')
  await execute('SELECT * FROM Products;')
  ElMessage.success('演示数据库已重置')
}

const statusText = computed(() => {
  if (!result.value) return ''
  const r = result.value
  return `查询返回 ${r.rows.length} 行，耗时 ${r.elapsedMs.toFixed(0)} ms${r.changes ? ` · 影响 ${r.changes} 行` : ''}`
})
</script>

<template>
  <div class="page-container">
    <div class="sqlite-title"><el-icon><Coin /></el-icon>SQLite 操作演示</div>

    <div class="sqlite-demo">
      <!-- 左侧分组操作 -->
      <aside class="sqlite-side app-card p-2">
        <template v-for="group in groups" :key="group.label">
          <div class="sqlite-group-label">{{ group.label }}</div>
          <button
            v-for="op in group.ops"
            :key="op.label"
            class="sqlite-op"
            :class="{ active: currentLabel === op.label }"
            @click="runOp(op)"
          >{{ op.label }}</button>
        </template>
      </aside>

      <!-- 右侧 SQL + 结果 -->
      <section class="min-w-0">
        <div class="sqlite-current">
          <el-icon><Document /></el-icon>当前操作：<b>{{ currentLabel }}</b>
        </div>
        <pre class="sqlite-sql">{{ sql }}</pre>

        <div class="app-card overflow-hidden">
          <el-alert v-if="result?.error" :title="result.error" type="error" show-icon class="m-3" />
          <el-table v-else-if="result?.columns.length" :data="result.rows" size="small" max-height="420" v-loading="running">
            <el-table-column v-for="col in result.columns" :key="col" :prop="col" :label="col" min-width="120" />
          </el-table>
          <div v-else-if="result" class="p-6 text-center text-xs text-[var(--app-muted)]">执行完成，无返回行</div>
        </div>

        <div class="sqlite-status">{{ statusText }} | 演示库已初始化/重置</div>

        <div class="sqlite-input-row">
          <el-input v-model="sql" type="textarea" :rows="2" placeholder="输入自定义 SQL，例如 SELECT * FROM Categories;" />
          <el-button type="primary" :loading="running" @click="execute(sql)">执行</el-button>
        </div>
      </section>
    </div>
  </div>
</template>
