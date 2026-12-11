<script setup lang="ts">
import { ref, computed, watch, onMounted, onBeforeUnmount, nextTick } from 'vue';
import { listen } from '@tauri-apps/api/event';
import { open as openDialog, save as saveDialog } from '@tauri-apps/plugin-dialog';
import { readTextFile, writeTextFile } from '@tauri-apps/plugin-fs';
import { api } from './api';
import { DEFAULT_SETTINGS } from './types';
import type { AppSettings, NotePage, NotesData, RecycleItem, SearchHit } from './types';
import Modal from './components/Modal.vue';
import InputDialog from './components/InputDialog.vue';
import FindReplace from './components/FindReplace.vue';
import TextProcess from './components/TextProcess.vue';
import SearchPanel from './components/SearchPanel.vue';
import RecycleBin from './components/RecycleBin.vue';
import SettingsPanel from './components/SettingsPanel.vue';
import TabList from './components/TabList.vue';

// ---------- 状态 ----------
const data = ref<NotesData>({ pages: [], recycleBin: [] });
const settings = ref<AppSettings>({ ...DEFAULT_SETTINGS });
const selectedId = ref<string>('');
const status = ref('就绪');
const menuOpen = ref('');
const editor = ref<HTMLTextAreaElement | null>(null);
const lineNoBar = ref<HTMLDivElement | null>(null);
const dirty = ref(false);
const saveTimer = ref<number | undefined>(undefined);
const showSettings = ref(false);
const showFind = ref(false);
const showTextProcess = ref(false);
const showSearch = ref(false);
const showRecycle = ref(false);
const showTabList = ref(false);
const showFont = ref(false);
const showInput = ref<{ title: string; value: string; kind: string } | null>(null);
const showShortcut = ref(false);
const showAbout = ref(false);
const showReminders = ref(false);
const upcoming = ref<any[]>([]);
const searchTerm = ref('');
const searchHits = ref<SearchHit[]>([]);
const dataDir = ref('');
const shortcutDraft = ref('');

const currentPage = computed(() => data.value.pages.find(p => p.id === selectedId.value) || data.value.pages[0]);
const displayTitle = (p: NotePage) => `${p.pinned ? '★ ' : ''}${p.readOnly ? '🔒 ' : ''}${p.title}`;
const editorText = computed({
  get: () => currentPage.value?.content ?? '',
  set: (v: string) => {
    if (!currentPage.value || currentPage.value.readOnly) return;
    currentPage.value.content = v;
    currentPage.value.updatedAt = new Date().toISOString();
    status.value = `${v.length} 字符`;
    markDirty();
  },
});
const lineNumbers = computed(() => {
  if (!settings.value.showLineNumbers) return [];
  const n = editorText.value.split('\n').length;
  return Array.from({ length: Math.max(1, n) }, (_, i) => i + 1);
});

// ---------- 持久化 ----------
function markDirty() {
  dirty.value = true;
  if (saveTimer.value) window.clearTimeout(saveTimer.value);
  saveTimer.value = window.setTimeout(() => { void saveNow(); }, 1200);
}
async function saveNow() {
  if (!dirty.value) return;
  dirty.value = false;
  try { await api.saveData(data.value); } catch (e) { status.value = `保存失败: ${e}`; }
}
async function persistSettings() {
  try {
    await api.saveSettings(settings.value);
    await api.setAutostart(settings.value.startWithWindows).catch(() => {});
  } catch (e) { status.value = `设置保存失败: ${e}`; }
}

// ---------- 页面操作 ----------
function newPage(): NotePage {
  const p: NotePage = {
    id: crypto.randomUUID().replace(/-/g, ''),
    title: '新页面', content: '', readOnly: false, pinned: false,
    order: data.value.pages.length ? Math.max(...data.value.pages.map(x => x.order)) + 1 : 0,
    updatedAt: new Date().toISOString(),
  };
  data.value.pages.push(p);
  selectedId.value = p.id;
  markDirty();
  return p;
}
function closeCurrent(choice: 'recycle' | 'delete' | 'cancel') {
  const p = currentPage.value;
  if (!p) return;
  if (data.value.pages.length === 1) {
    p.content = ''; p.title = '新页面'; markDirty(); return;
  }
  if (choice === 'recycle') {
    data.value.recycleBin.unshift({ id: p.id, title: p.title, content: p.content, deletedAt: new Date().toISOString() });
  }
  if (choice === 'recycle' || choice === 'delete') {
    const idx = data.value.pages.findIndex(x => x.id === p.id);
    data.value.pages.splice(idx, 1);
    selectedId.value = data.value.pages[0]?.id ?? '';
    markDirty();
  }
}
function tryClosePage() {
  const p = currentPage.value;
  if (!p) return;
  if (!p.content.trim()) { closeCurrent('delete'); return; }
  showInput.value = { title: '关闭页面：1=移至回收站  2=直接删除  3=取消', value: '1', kind: 'closeChoice' };
}
function undoText() {
  editor.value?.focus();
  document.execCommand('undo');
  if (editor.value) editorText.value = editor.value.value;
}
function redoText() {
  editor.value?.focus();
  document.execCommand('redo');
  if (editor.value) editorText.value = editor.value.value;
}
function displayTitleOf(p: NotePage) { return `${p.pinned ? '★ ' : ''}${p.readOnly ? '🔒 ' : ''}${p.title}`; }
function movePage(delta: number) {
  const p = currentPage.value;
  if (!p) return;
  const idx = data.value.pages.findIndex(x => x.id === p.id);
  const target = idx + delta;
  if (target < 0 || target >= data.value.pages.length) return;
  reorder(idx, target);
}
function reorder(from: number, to: number) {
  const [p] = data.value.pages.splice(from, 1);
  data.value.pages.splice(to, 0, p);
  data.value.pages.forEach((x, i) => { x.order = i; });
  markDirty();
}
function restorePage(item: RecycleItem) {
  const p: NotePage = {
    id: crypto.randomUUID().replace(/-/g, ''),
    title: item.title, content: item.content, readOnly: false, pinned: false,
    order: data.value.pages.length, updatedAt: new Date().toISOString(),
  };
  data.value.pages.push(p);
  data.value.recycleBin = data.value.recycleBin.filter(x => x.id !== item.id);
  selectedId.value = p.id;
  markDirty();
}
function purgePage(id: string) {
  data.value.recycleBin = data.value.recycleBin.filter(x => x.id !== id);
  markDirty();
}

// ---------- 编辑器交互 ----------
function onEditorKeydown(e: KeyboardEvent) {
  const ta = editor.value;
  if (!ta) return;
  const ctrl = e.ctrlKey || e.metaKey;
  if (ctrl && e.key === 'Enter') {
    e.preventDefault();
    const target = selectedText() || currentLine(ta);
    const result = api.evaluate(target);
    result.then(v => {
      status.value = `计算: ${target} = ${v}`;
      if (selectedText()) replaceSelection(v);
      else if (currentPage.value) currentPage.value.content = replaceLine(ta, v);
      markDirty();
    });
    return;
  }
  if (ctrl && (e.key === 'f' || e.key === 'F')) { e.preventDefault(); showFind.value = true; return; }
  if (ctrl && (e.key === 'h' || e.key === 'H')) { e.preventDefault(); showFind.value = true; return; }
  if (ctrl && (e.key === 'e' || e.key === 'E')) {
    e.preventDefault();
    api.insertReminderText(settings.value.reminderMinutes).then(v => insertAtCursor(v));
    return;
  }
  if (e.key === 'Tab') {
    e.preventDefault();
    if (e.shiftKey) outdent(ta); else indent(ta);
    return;
  }
  if (e.key === 'Enter') {
    e.preventDefault();
    continueLine(ta);
    return;
  }
  if (ctrl && (e.key === 'Backspace' || e.key === 'Delete')) {
    e.preventDefault();
    deleteWord(ta, e.key === 'Backspace');
    return;
  }
}
function selectedText() {
  const ta = editor.value;
  return ta ? ta.value.slice(ta.selectionStart, ta.selectionEnd) : '';
}
function replaceSelection(text: string) {
  const ta = editor.value;
  if (!ta) return;
  const start = ta.selectionStart, end = ta.selectionEnd;
  ta.value = ta.value.slice(0, start) + text + ta.value.slice(end);
  ta.setSelectionRange(start + text.length, start + text.length);
  editorText.value = ta.value;
}
function insertAtCursor(text: string) {
  const ta = editor.value;
  if (!ta) return;
  const pos = ta.selectionStart;
  ta.value = ta.value.slice(0, pos) + text + ta.value.slice(ta.selectionEnd);
  ta.setSelectionRange(pos + text.length, pos + text.length);
  editorText.value = ta.value;
}
function currentLine(ta: HTMLTextAreaElement) {
  const start = ta.value.lastIndexOf('\n', ta.selectionStart - 1) + 1;
  const endIdx = ta.value.indexOf('\n', ta.selectionStart);
  const end = endIdx === -1 ? ta.value.length : endIdx;
  return ta.value.slice(start, end);
}
function replaceLine(ta: HTMLTextAreaElement, value: string) {
  const start = ta.value.lastIndexOf('\n', ta.selectionStart - 1) + 1;
  const endIdx = ta.value.indexOf('\n', ta.selectionStart);
  const end = endIdx === -1 ? ta.value.length : endIdx;
  const next = ta.value.slice(0, start) + value + ta.value.slice(end);
  ta.value = next;
  editorText.value = next;
  return next;
}
function indent(ta: HTMLTextAreaElement) {
  const s = ta.selectionStart, e = ta.selectionEnd;
  const next = ta.value.slice(0, s) + '    ' + ta.value.slice(e);
  ta.value = next; ta.setSelectionRange(s + 4, s + 4); editorText.value = next;
}
function outdent(ta: HTMLTextAreaElement) {
  const s = ta.selectionStart;
  const lineStart = ta.value.lastIndexOf('\n', s - 1) + 1;
  const line = ta.value.slice(lineStart, s);
  if (!line.startsWith('    ')) return;
  const next = ta.value.slice(0, lineStart) + line.slice(4) + ta.value.slice(s);
  ta.value = next; ta.setSelectionRange(Math.max(lineStart, s - 4), Math.max(lineStart, s - 4)); editorText.value = next;
}
function continueLine(ta: HTMLTextAreaElement) {
  const s = ta.selectionStart;
  const lineStart = ta.value.lastIndexOf('\n', s - 1) + 1;
  const line = ta.value.slice(lineStart, s);
  const indentMatch = line.match(/^(\s*)/);
  const prefix = indentMatch ? indentMatch[1] : '';
  const listMatch = line.match(/^(\s*)([-*+] |\d+[.)] )/);
  let insert = '\n' + prefix;
  if (listMatch && line.trim() !== listMatch[2].trim()) insert = '\n' + listMatch[1] + listMatch[2];
  const next = ta.value.slice(0, s) + insert + ta.value.slice(ta.selectionEnd);
  ta.value = next;
  ta.setSelectionRange(s + insert.length, s + insert.length);
  editorText.value = next;
}
function deleteWord(ta: HTMLTextAreaElement, backward: boolean) {
  const s = ta.selectionStart;
  let start = s, end = ta.selectionEnd;
  const isWord = (c: string) => /[\w\u4e00-\u9fff]/.test(c);
  if (backward) {
    while (start > 0 && !isWord(ta.value[start - 1])) start--;
    while (start > 0 && isWord(ta.value[start - 1])) start--;
  } else {
    while (end < ta.value.length && !isWord(ta.value[end])) end++;
    while (end < ta.value.length && isWord(ta.value[end])) end++;
  }
  const next = ta.value.slice(0, start) + ta.value.slice(end);
  ta.value = next; ta.setSelectionRange(start, start); editorText.value = next;
}
function onMouseUp() {
  if (!settings.value.quickCopy) return;
  const sel = selectedText();
  if (!sel) return;
  navigator.clipboard.writeText(sel).catch(() => {});
}

// ---------- 查找替换 ----------
function doFind(term: string, backward: boolean, matchCase: boolean) {
  const ta = editor.value;
  if (!ta || !term) return;
  const source = matchCase ? ta.value : ta.value.toLowerCase();
  const needle = matchCase ? term : term.toLowerCase();
  const from = backward ? ta.selectionStart - 1 : ta.selectionEnd;
  let idx = backward ? source.lastIndexOf(needle, Math.max(0, from)) : source.indexOf(needle, from);
  if (idx === -1) idx = backward ? source.lastIndexOf(needle) : source.indexOf(needle);
  if (idx === -1) { status.value = '未找到'; return; }
  ta.focus();
  ta.setSelectionRange(idx, idx + term.length);
  const line = ta.value.slice(0, idx).split('\n').length;
  status.value = `找到：第 ${line} 行`;
}
function doReplace(term: string, replacement: string, all: boolean, matchCase: boolean) {
  const ta = editor.value;
  if (!ta || !term) return;
  if (all) {
    const flags = matchCase ? 'g' : 'gi';
    const re = new RegExp(term.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'), flags);
    const next = ta.value.replace(re, replacement);
    ta.value = next; editorText.value = next;
    status.value = '已全部替换';
  } else {
    if (selectedText() === term || (!matchCase && selectedText().toLowerCase() === term.toLowerCase())) {
      replaceSelection(replacement);
    }
    doFind(term, false, matchCase);
  }
}

// ---------- 菜单动作 ----------
function toggleMenu(name: string) { menuOpen.value = menuOpen.value === name ? '' : name; }
async function loadFromFile() {
  const path = await openDialog({ filters: [{ name: '文本文件', extensions: ['txt', 'md', 'log'] }] });
  if (!path) return;
  try {
    const text = await readTextFile(path as string);
    const name = (path as string).split(/[\\/]/).pop() || '导入文件';
    const p = newPage(); p.title = name; p.content = text; markDirty();
  } catch (e) { status.value = `读取失败: ${e}`; }
}
async function exportCurrent() {
  const p = currentPage.value;
  if (!p) return;
  const path = await saveDialog({ defaultPath: `${p.title}.txt`, filters: [{ name: '文本文件', extensions: ['txt'] }] });
  if (!path) return;
  try { await writeTextFile(path as string, p.content); status.value = '已导出'; }
  catch (e) { status.value = `导出失败: ${e}`; }
}
async function exportAll() {
  const path = await saveDialog({ defaultPath: 'QuickNote-全部.txt', filters: [{ name: '文本文件', extensions: ['txt'] }] });
  if (!path) return;
  try {
    const text = await api.exportAll(data.value);
    await writeTextFile(path as string, text);
    status.value = '已全部导出';
  } catch (e) { status.value = `导出失败: ${e}`; }
}
async function doSearch(term: string) {
  searchTerm.value = term;
  if (!term.trim()) { searchHits.value = []; return; }
  searchHits.value = await api.searchPages(term, data.value);
}
function jumpToHit(h: SearchHit) {
  const p = data.value.pages.find(x => x.id === h.pageId);
  if (!p) return;
  selectedId.value = p.id;
  showSearch.value = false;
  nextTick(() => {
    const ta = editor.value;
    if (!ta) return;
    const lines = ta.value.split('\n');
    let pos = 0;
    for (let i = 0; i < h.line - 1 && i < lines.length; i++) pos += lines[i].length + 1;
    ta.focus(); ta.setSelectionRange(pos, pos);
    const lineHeight = parseFloat(getComputedStyle(ta).lineHeight) || 18;
    ta.scrollTop = Math.max(0, (h.line - 3) * lineHeight);
  });
}
function computeExpr() {
  const ta = editor.value;
  if (!ta) return;
  const target = selectedText() || currentLine(ta);
  api.evaluate(target).then(v => {
    status.value = `计算: ${target} = ${v}`;
    if (selectedText()) replaceSelection(v);
    else if (currentPage.value) currentPage.value.content = replaceLine(ta, v);
    markDirty();
  });
}
function insertReminder() {
  api.insertReminderText(settings.value.reminderMinutes).then(insertAtCursor);
}
async function showUpcoming() {
  upcoming.value = await api.upcomingReminders();
  showReminders.value = true;
}
function setTabShortcut() {
  const p = currentPage.value;
  if (!p) return;
  showShortcut.value = true;
  shortcutDraft.value = '';
}
async function applyShortcut() {
  const p = currentPage.value;
  if (!p || !shortcutDraft.value) return;
  for (const [combo, id] of Object.entries(settings.value.tabShortcuts)) if (id === p.id) delete settings.value.tabShortcuts[combo];
  settings.value.tabShortcuts[shortcutDraft.value] = p.id;
  await persistSettings();
  showShortcut.value = false;
  status.value = `已设置快捷键 ${shortcutDraft.value}`;
}
function opener() { return settings.value.tabPosition === 'Left' ? 'Left' : 'Top'; }

// ---------- 全局快捷键 ----------
function onGlobalKeydown(e: KeyboardEvent) {
  const ta = editor.value;
  const typing = ta && document.activeElement === ta;
  if (e.key === 'Escape') {
    if (menuOpen.value) { menuOpen.value = ''; return; }
    if (!typing) { api.hideWindow(); return; }
  }
  if (e.altKey && !e.ctrlKey && e.key.toLowerCase() === 'd') {
    e.preventDefault(); showTabList.value = true; return;
  }
  if (e.ctrlKey && e.shiftKey && e.key.toLowerCase() === 'f') {
    e.preventDefault(); showSearch.value = true; return;
  }
  if (e.key === 'F10') {
    e.preventDefault();
    settings.value.tabPosition = settings.value.tabPosition === 'Top' ? 'Left' : 'Top';
    void persistSettings();
    return;
  }
  if (typing) return;
  const ctrl = e.ctrlKey ? 'Ctrl+' : e.altKey ? 'Alt+' : '';
  const combo = ctrl + e.key.toLowerCase();
  const target = settings.value.tabShortcuts[combo];
  if (target) {
    e.preventDefault();
    selectedId.value = target;
  } else if (/^ctrl+\d$/.test(combo)) {
    const idx = parseInt(combo.slice(5), 10);
    if (data.value.pages[idx]) { e.preventDefault(); selectedId.value = data.value.pages[idx].id; }
  }
}

// ---------- 生命周期 ----------
let unsubscribers: Array<() => void> = [];
onMounted(async () => {
  try {
    data.value = await api.loadData();
    settings.value = await api.loadSettings();
    dataDir.value = await api.appDataDir();
    if (!data.value.pages.length) data.value.pages.push({
      id: crypto.randomUUID().replace(/-/g, ''), title: '新页面', content: '',
      readOnly: false, pinned: false, order: 0, updatedAt: new Date().toISOString(),
    });
    selectedId.value = data.value.pages[0].id;
    void api.setGlobalHotkey(settings.value.hotkeyMods, settings.value.hotkeyKey);
  } catch (e) { status.value = `初始化失败: ${e}`; }

  window.addEventListener('keydown', onGlobalKeydown);
  window.addEventListener('beforeunload', () => { void saveNow(); });

  unsubscribers.push(await listen('hotkey-activated', () => { void api.toggleWindow(); }));
  unsubscribers.push(await listen('tray-new-page', () => { newPage(); void api.showWindow(); }));
  unsubscribers.push(await listen('corner-triggered', () => { void api.toggleWindow(); }));
  unsubscribers.push(await listen('clipboard-new-text', (event) => {
    const p = data.value.pages.find(x => x.title === '剪贴板收集') || (() => {
      const np = newPage(); np.title = '剪贴板收集'; return np;
    })();
    p.content = `[${new Date().toLocaleString('zh-CN')}]\n${event.payload}\n\n${p.content}`;
    p.updatedAt = new Date().toISOString();
    markDirty();
    status.value = '已收集剪贴板内容';
  }));
  unsubscribers.push(await listen('reminder-triggered', (event) => {
    const list = event.payload as Array<{ pageId: string; text: string }>;
    void api.showWindow();
    for (const item of list) window.alert(`⏰ QuickNote 提醒\n\n${item.text}`);
  }));
});
onBeforeUnmount(() => {
  window.removeEventListener('keydown', onGlobalKeydown);
  unsubscribers.forEach(fn => fn());
  if (saveTimer.value) window.clearTimeout(saveTimer.value);
  void saveNow();
});
</script>

<template>
  <div class="qn-app" :style="{ opacity: settings.opacity }">
    <!-- 菜单栏 -->
    <div class="qn-menu-bar" @click="menuOpen = ''">
      <div class="qn-menu-item" @click.stop="toggleMenu('file')"><button>文件</button>
        <div v-if="menuOpen === 'file'" class="qn-dropdown">
          <button @click="newPage(); menuOpen=''">新建页面 <span class="shortcut">双击空白</span></button>
          <button @click="loadFromFile(); menuOpen=''">从文件载入</button>
          <button @click="exportCurrent(); menuOpen=''">导出当前页</button>
          <button @click="exportAll(); menuOpen=''">全部导出</button>
          <div class="sep"></div>
          <button @click="showRecycle=true; menuOpen=''">回收站</button>
          <button @click="api.exitApp(); menuOpen=''">退出</button>
        </div>
      </div>
      <div class="qn-menu-item" @click.stop="toggleMenu('edit')"><button>编辑</button>
        <div v-if="menuOpen === 'edit'" class="qn-dropdown">
          <button @click="editor?.focus(); undoText(); menuOpen=''">撤销 <span class="shortcut">Ctrl+Z</span></button>
          <button @click="editor?.focus(); redoText(); menuOpen=''">重做 <span class="shortcut">Ctrl+Y</span></button>
          <button @click="editor?.select(); menuOpen=''">全选 <span class="shortcut">Ctrl+A</span></button>
          <div class="sep"></div>
          <button @click="showFind=true; menuOpen=''">查找 / 替换 <span class="shortcut">Ctrl+F</span></button>
          <button @click="showSearch=true; menuOpen=''">全局搜索 <span class="shortcut">Ctrl+Shift+F</span></button>
          <button @click="showInput={title:'跳转到行',value:'1',kind:'gotoLine'}; menuOpen=''">跳转到行</button>
        </div>
      </div>
      <div class="qn-menu-item" @click.stop="toggleMenu('format')"><button>格式</button>
        <div v-if="menuOpen === 'format'" class="qn-dropdown">
          <button :class="{checked: settings.showLineNumbers}" @click="settings.showLineNumbers=!settings.showLineNumbers; persistSettings(); menuOpen=''">显示行号</button>
          <button :class="{checked: settings.wordWrap}" @click="settings.wordWrap=!settings.wordWrap; persistSettings(); menuOpen=''">自动换行</button>
          <button @click="showFont=true; menuOpen=''">字体…</button>
        </div>
      </div>
      <div class="qn-menu-item" @click.stop="toggleMenu('tools')"><button>工具</button>
        <div v-if="menuOpen === 'tools'" class="qn-dropdown">
          <button @click="computeExpr(); menuOpen=''">计算表达式 <span class="shortcut">Ctrl+Enter</span></button>
          <button @click="showTextProcess=true; menuOpen=''">文本处理</button>
          <button @click="showUpcoming(); menuOpen=''">提醒列表</button>
          <button @click="insertReminder(); menuOpen=''">插入提醒 <span class="shortcut">Ctrl+E</span></button>
          <div class="sep"></div>
          <button :class="{checked: settings.startWithWindows}" @click="settings.startWithWindows=!settings.startWithWindows; persistSettings(); menuOpen=''">开机自动运行</button>
          <button @click="showInput={title:'窗口透明度 (0.2-1)',value:String(settings.opacity),kind:'opacity'}; menuOpen=''">窗口透明度</button>
          <button :class="{checked: settings.clipboardCollect}" @click="settings.clipboardCollect=!settings.clipboardCollect; persistSettings(); menuOpen=''">剪贴板收集</button>
          <button :class="{checked: settings.quickCopy}" @click="settings.quickCopy=!settings.quickCopy; persistSettings(); menuOpen=''">便捷复制</button>
          <button :class="{checked: settings.triggerCorner}" @click="settings.triggerCorner=!settings.triggerCorner; persistSettings(); menuOpen=''">触发角</button>
          <button @click="showSettings=true; menuOpen=''">设置…</button>
        </div>
      </div>
      <div class="qn-menu-item" @click.stop="toggleMenu('help')"><button>帮助</button>
        <div v-if="menuOpen === 'help'" class="qn-dropdown">
          <button @click="showAbout=true; menuOpen=''">关于 QuickNote</button>
        </div>
      </div>
    </div>

    <!-- 主体：标签栏 + 编辑区 -->
    <div class="qn-main" :class="'tab-' + opener()">
      <div class="qn-tabs"
           :class="{ left: settings.tabPosition === 'Left' }"
           @dblclick.self="newPage()">
        <div v-for="(p, i) in data.pages" :key="p.id"
             class="qn-tab" :class="{ active: p.id === selectedId }"
             @click="selectedId = p.id"
             @dblclick="showInput={title:'重命名页面',value:p.title,kind:'rename'}"
             @contextmenu.prevent="selectedId=p.id; menuOpen='tab'"
             :title="displayTitleOf(p)">
          {{ displayTitleOf(p) }}
        </div>
        <div v-if="menuOpen === 'tab'" class="qn-dropdown tab-context" @click="menuOpen=''">
          <button @click="showInput={title:'重命名页面',value:currentPage?.title||'',kind:'rename'}">重命名</button>
          <button @click="currentPage && ((currentPage.readOnly = !currentPage.readOnly), markDirty())">{{ currentPage?.readOnly ? '解锁' : '锁定' }}</button>
          <button @click="currentPage && ((currentPage.pinned = !currentPage.pinned), markDirty())">{{ currentPage?.pinned ? '取消置顶' : '置顶标记' }}</button>
          <button @click="movePage(-1)">左移</button>
          <button @click="movePage(1)">右移</button>
          <button @click="setTabShortcut">设置快捷键</button>
          <div class="sep"></div>
          <button @click="tryClosePage">关闭页面</button>
        </div>
      </div>
      <div class="qn-editor-wrap">
        <div v-show="settings.showLineNumbers" ref="lineNoBar" class="qn-line-nos">
          <div v-for="n in lineNumbers" :key="n">{{ n }}</div>
        </div>
        <textarea ref="editor" class="qn-editor"
                  :value="editorText"
                  :readonly="currentPage?.readOnly"
                  :wrap="settings.wordWrap ? 'soft' : 'off'"
                  :style="{ fontFamily: settings.fontName + ', Consolas, monospace', fontSize: settings.fontSize + 'px' }"
                  spellcheck="false"
                  @input="editorText = ($event.target as HTMLTextAreaElement).value"
                  @keydown="onEditorKeydown"
                  @mouseup="onMouseUp"
                  @scroll="lineNoBar && (lineNoBar.scrollTop = ($event.target as HTMLTextAreaElement).scrollTop)"></textarea>
        <div v-if="!editorText" class="qn-placeholder">
          Ctrl+Enter 计算表达式 · @提醒 yyyy-MM-dd HH:mm 内容 · 双击页签重命名 · 双击空白处新建
        </div>
      </div>
    </div>

    <!-- 状态栏 -->
    <div class="qn-status">
      <span>{{ status }}</span>
      <span>Alt+Z 显示/隐藏</span>
    </div>

    <!-- 对话框 -->
    <InputDialog v-if="showInput" :title="showInput.title" :value="showInput.value"
                 @close="showInput=null"
                 @ok="(v) => {
                   const kind = showInput!.kind;
                   if (kind==='rename' && currentPage) { currentPage.title=v; markDirty(); }
                   else if (kind==='gotoLine' && editor) {
                     const lines=editor.value.split('\n'); let pos=0;
                     for(let i=0;i<Math.max(0,parseInt(v)-1)&&i<lines.length;i++) pos+=lines[i].length+1;
                     editor.focus(); editor.setSelectionRange(pos,pos);
                     editor.scrollTop=Math.max(0,(parseInt(v)-3)*18);
                   }
                   else if (kind==='opacity') { settings.opacity=Math.min(1,Math.max(0.2,parseFloat(v)||1)); persistSettings(); }
                   else if (kind==='closeChoice') { closeCurrent(v==='1'?'recycle':v==='2'?'delete':'cancel'); }
                   showInput=null;
                 }" />
    <FindReplace v-if="showFind" @close="showFind=false" @find="doFind" @replace="doReplace" />
    <TextProcess v-if="showTextProcess" :text="editorText" @close="showTextProcess=false"
                 @append="(t) => { editorText = editorText + t; showTextProcess=false; }" />
    <SearchPanel v-if="showSearch" :term="searchTerm" :hits="searchHits"
                 @update:term="doSearch" @jump="jumpToHit" @close="showSearch=false" />
    <RecycleBin v-if="showRecycle" :items="data.recycleBin" @close="showRecycle=false"
                @restore="restorePage" @purge="purgePage" />
    <SettingsPanel v-if="showSettings" :settings="settings" @close="showSettings=false"
                   @save="(s) => { settings=s; persistSettings(); showSettings=false; }" />
    <TabList v-if="showTabList" :pages="data.pages" @close="showTabList=false"
             @pick="(p) => { selectedId=p.id; showTabList=false; }" />
    <Modal v-if="showFont" title="字体" @close="showFont=false">
      <template #body>
        <div class="qn-field"><label>字体名称</label><input type="text" v-model="settings.fontName" /></div>
        <div class="qn-field"><label>字号</label><input type="number" min="6" max="72" v-model.number="settings.fontSize" /></div>
      </template>
      <template #foot><button class="primary" @click="persistSettings(); showFont=false">确定</button></template>
    </Modal>
    <Modal v-if="showShortcut" title="设置页面快捷键（如 Ctrl+1）" @close="showShortcut=false">
      <template #body>
        <input type="text" v-model="shortcutDraft" placeholder="按下组合键后输入，如 Ctrl+1"
               @keydown.prevent.stop="shortcutDraft = (($event.ctrlKey?'Ctrl+':($event.altKey?'Alt+':'')) + $event.key.toLowerCase())" />
      </template>
      <template #foot><button @click="showShortcut=false">取消</button><button class="primary" @click="applyShortcut">确定</button></template>
    </Modal>
    <Modal v-if="showAbout" title="关于 QuickNote" @close="showAbout=false">
      <template #body>
        <p>QuickNote 1.0.0 — Tauri 2 + Vue 3 + Rust + SQLite</p>
        <p style="color:var(--muted)">数据目录：{{ dataDir }}</p>
      </template>
      <template #foot><button class="primary" @click="showAbout=false">确定</button></template>
    </Modal>
    <Modal v-if="showReminders" title="提醒列表" @close="showReminders=false">
      <template #body>
        <div v-if="!upcoming.length" style="color:var(--muted)">暂无待触发提醒</div>
        <div v-for="(r,i) in upcoming" :key="i" style="padding:4px 0">{{ r.time }} — {{ r.text }}</div>
      </template>
      <template #foot><button class="primary" @click="showReminders=false">确定</button></template>
    </Modal>
  </div>
</template>

<style scoped>
.qn-app { height: 100%; display: flex; flex-direction: column; background: var(--bg); }
.qn-main { flex: 1; display: flex; min-height: 0; }
.qn-main.tab-Left { flex-direction: row; }
.qn-main.tab-Top { flex-direction: column; }
.qn-tabs { display: flex; background: var(--bg-alt); border-bottom: 1px solid var(--border); overflow-x: auto; min-height: 30px; position: relative; }
.qn-tabs.left { flex-direction: column; width: 130px; border-bottom: none; border-right: 1px solid var(--border); overflow-y: auto; overflow-x: hidden; }
.qn-tab { padding: 5px 14px; border-right: 1px solid var(--border); cursor: pointer; white-space: nowrap; max-width: 180px; overflow: hidden; text-overflow: ellipsis; }
.qn-tab.active { background: #fff; color: var(--accent); font-weight: 600; border-bottom: 2px solid var(--accent); }
.qn-tabs.left .qn-tab { border-right: none; border-bottom: 1px solid var(--border); }
.qn-tabs.left .qn-tab.active { border-bottom: none; border-left: 2px solid var(--accent); }
.tab-context { top: 28px; left: 8px; }
.qn-editor-wrap { flex: 1; display: flex; min-height: 0; position: relative; }
.qn-line-nos { width: 48px; flex: none; background: var(--bg-alt); border-right: 1px solid var(--border); overflow: hidden; text-align: right; padding: 8px 6px 8px 0; color: var(--muted); font-family: Consolas, monospace; font-size: 12px; line-height: 1.5; user-select: none; }
.qn-line-nos > div { height: 18px; }
.qn-editor { flex: 1; border: none; outline: none; resize: none; padding: 8px; background: transparent; line-height: 18px; white-space: pre; overflow: auto; tab-size: 4; }
.qn-placeholder { position: absolute; top: 10px; left: 60px; color: #b0bab9; pointer-events: none; font-size: 12px; }
.qn-status { display: flex; justify-content: space-between; padding: 3px 10px; background: var(--bg-alt); border-top: 1px solid var(--border); color: var(--muted); font-size: 11px; }
</style>
