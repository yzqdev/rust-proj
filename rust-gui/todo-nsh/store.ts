// The app's state: its signal stays private, pages read and change it through these functions.
// Tasks are loaded from and saved to NSH's per-app Storage.
import { signal, Storage } from "nsh";

export interface Task {
  id: number;
  title: string;
  done: boolean;
}

const STORAGE_KEY = "todos";

const tasks = signal<Task[]>([]);
let nextId = 1;

function persist() {
  void Storage.setItem(STORAGE_KEY, JSON.stringify(tasks()));
}

/** Load saved tasks once; a damaged or missing entry starts an empty list. */
export let loadTasks: () => Promise<void>;
{
  let loading: Promise<void> | null = null;
  loadTasks = () => {
    if (!loading) {
      loading = (async () => {
        try {
          const raw = await Storage.getItem(STORAGE_KEY);
          if (raw !== null) {
            const saved = JSON.parse(raw) as Task[];
            if (Array.isArray(saved)) {
              tasks.set(saved);
              nextId = saved.reduce((max, task) => Math.max(max, task.id), 0) + 1;
              return;
            }
          }
        } catch {
          // A damaged or unavailable storage entry falls back to an empty list.
        }
        tasks.set([]);
      })();
    }
    return loading;
  };
}

/** Every task (tracked where it is read). */
export const allTasks = () => tasks();

/** One task, or undefined once it is removed (tracked where it is read). */
export const taskById = (id: number) => tasks().find((task) => task.id === id);

/** Adds a task; a blank title adds nothing. */
export function addTask(title: string) {
  const trimmed = title.trim();
  if (!trimmed) return;
  tasks.update((list) => [...list, { id: nextId++, title: trimmed, done: false }]);
  persist();
}

/** Sets whether a task is done: a new array, a new object for the changed task. */
export function setTaskDone(id: number, done: boolean) {
  tasks.update((list) => list.map((task) => (task.id === id ? { ...task, done } : task)));
  persist();
}

/** Removes a task. */
export function removeTask(id: number) {
  tasks.update((list) => list.filter((task) => task.id !== id));
  persist();
}

/** Counts tasks that are still open (tracked where it is read). */
export const openCount = () => tasks().filter((task) => !task.done).length;
