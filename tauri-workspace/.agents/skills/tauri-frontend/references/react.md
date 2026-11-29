# React 集成

## 一、创建与接入

```powershell
pnpm add react react-dom react-router-dom zustand
pnpm add -D @vitejs/plugin-react typescript @types/react @types/react-dom
```

```ts
// vite.config.ts
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1420, strictPort: true, watch: { ignored: ["**/src-tauri/**"] } },
});
```

## 二、函数组件与 Hooks

```tsx
import { useEffect, useMemo, useState } from "react";
import { listNotes, type NoteDto } from "@/api/notes";

export function NoteList() {
  const [notes, setNotes] = useState<NoteDto[]>([]);
  const [keyword, setKeyword] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let cancelled = false;
    setLoading(true);
    listNotes()
      .then((data) => {
        if (!cancelled) setNotes(data);
      })
      .catch((e) => {
        if (!cancelled) setError(e instanceof Error ? e.message : String(e));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, []);

  const filtered = useMemo(
    () => notes.filter((n) => n.title.toLowerCase().includes(keyword.toLowerCase())),
    [notes, keyword],
  );

  if (loading) return <p>加载中…</p>;
  if (error) return <p className="text-red-500">{error}</p>;

  return (
    <div>
      <input value={keyword} onChange={(e) => setKeyword(e.target.value)} />
      <ul>
        {filtered.map((n) => (
          <li key={n.id}>{n.title}</li>
        ))}
      </ul>
    </div>
  );
}
```

要点：

- `useEffect` 中调用异步命令时处理卸载竞态（`cancelled` 标志或 `AbortController`）。
- `useMemo` / `useCallback` 只在确有性能问题或引用稳定需求时使用，不要滥用。
- React 18+ 的 StrictMode 在开发环境会重复执行 effect；清理函数必须正确。

## 三、监听后端事件

```tsx
import { useEffect, useState } from "react";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export function useBackendEvent<T>(event: string, initial: T) {
  const [data, setData] = useState<T>(initial);

  useEffect(() => {
    let unlisten: UnlistenFn | undefined;
    let disposed = false;

    listen<T>(event, (e) => setData(e.payload)).then((fn) => {
      if (disposed) fn();
      else unlisten = fn;
    });

    return () => {
      disposed = true;
      unlisten?.();
    };
  }, [event]);

  return data;
}
```

## 四、Zustand

```ts
// src/stores/notes.ts
import { create } from "zustand";
import { listNotes, type NoteDto } from "@/api/notes";

interface NotesState {
  items: NoteDto[];
  loading: boolean;
  error: string | null;
  refresh: () => Promise<void>;
}

export const useNotesStore = create<NotesState>((set) => ({
  items: [],
  loading: false,
  error: null,
  refresh: async () => {
    set({ loading: true, error: null });
    try {
      const items = await listNotes();
      set({ items });
    } catch (e) {
      set({ error: e instanceof Error ? e.message : String(e) });
    } finally {
      set({ loading: false });
    }
  },
}));
```

组件：

```tsx
const { items, loading, refresh } = useNotesStore();
useEffect(() => {
  void refresh();
}, [refresh]);
```

多窗口同样不共享前端 store；通过 Rust 状态与事件同步。

## 五、路由

```tsx
import { createHashRouter, RouterProvider } from "react-router-dom";

const router = createHashRouter([
  { path: "/", element: <Home /> },
  { path: "/settings", element: <Settings /> },
]);

export function App() {
  return <RouterProvider router={router} />;
}
```

桌面应用优先 `createHashRouter`。

## 六、Context

适合主题、当前用户、窗口配置等低频变化数据：

```tsx
const ThemeContext = createContext<"light" | "dark">("light");

export function ThemeProvider({ children }: { children: React.ReactNode }) {
  const [theme, setTheme] = useState<"light" | "dark">("light");
  useEffect(() => {
    document.documentElement.classList.toggle("dark", theme === "dark");
  }, [theme]);
  return <ThemeContext.Provider value={theme}>{children}</ThemeContext.Provider>;
}
```

高频变化或复杂业务状态用 Zustand，避免 Context 引发大面积重渲染。

## 七、组件设计

- 展示组件只接收 props，不直接调用 `invoke`。
- 页面/容器组件负责调用 API 与组合业务。
- 列表使用稳定 `key`，不要用数组索引。
- 大列表用 `@tanstack/react-virtual`。
- 表单校验可以用 Zod + react-hook-form；简单表单不需要引入重型方案。

## 八、测试

React Testing Library + Vitest：

```tsx
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { NoteList } from "@/components/NoteList";

describe("NoteList", () => {
  it("renders notes", () => {
    render(<NoteList notes={[{ id: "1", title: "A", updatedAt: 0 }]} />);
    expect(screen.getByText("A")).toBeTruthy();
  });
});
```

对 Tauri API 的 mock 放在测试 setup 中；组件测试不应依赖真实 WebView。
