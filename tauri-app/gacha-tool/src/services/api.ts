/**
 * IPC 适配层：把 Electron 版 window.api.invoke/on 契约映射到 Tauri 2。
 * Rust 侧 ipc_invoke(channel, payload) 与原 IPC 通道一一对应，
 * 因此 views/stores 层代码与 Electron 版 / Wails 版保持一致。
 */
import { invoke as tauriInvoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type {
  IpcChannel, IpcEventChannel, IpcEvents, IpcRequest, IpcResponse,
} from '../shared/types/ipc'

export function invoke<C extends IpcChannel>(channel: C, payload?: IpcRequest<C>): Promise<IpcResponse<C>> {
  // JSON 往返彻底脱去 Vue 响应式代理（IPC 不接受 Proxy）
  const plain = payload === undefined ? null : JSON.parse(JSON.stringify(payload))
  return tauriInvoke('ipc_invoke', { channel, payload: plain }) as unknown as Promise<IpcResponse<C>>
}

export function onEvent<C extends IpcEventChannel>(
  channel: C,
  listener: (payload: IpcEvents[C]) => void,
): () => void {
  const offPromise = listen<IpcEvents[C]>(channel as string, (event) => {
    listener(event.payload)
  })
  // 与 Wails/Electron 版一致返回同步解绑函数：listen 的 promise 稍后 resolve，
  // 若解绑发生在 promise 完成前，等 promise 完成后再真正注销监听。
  let disposed = false
  void offPromise.then((off) => {
    if (disposed) off()
  })
  return () => {
    disposed = true
  }
}

/** 文件拖放：Tauri 原生 DragDrop 事件给出完整路径（Rust 侧转发为 event:fileDrop） */
export function getPathForFile(_file: File): string {
  return ''
}

const debugApi = {
  fontStatus: (): Promise<boolean> => invoke('debug:fontStatus'),
  openFontSettings: (): Promise<void> => invoke('debug:openFontSettings'),
  backupData: (): Promise<string> => invoke('debug:backupData'),
  restoreData: (filePath: string): Promise<void> => invoke('debug:restoreData', { filePath }),
  clearData: (): Promise<void> => invoke('debug:clearData'),
  paths: (): Promise<{ config: string; database: string; root: string }> => invoke('debug:paths'),
}

if (typeof window !== 'undefined') {
  window.api = { invoke, on: onEvent, getPathForFile, debug: debugApi }
}

export { debugApi as api }
