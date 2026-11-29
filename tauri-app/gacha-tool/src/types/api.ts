import type {
  IpcChannel, IpcEventChannel, IpcEvents, IpcRequest, IpcResponse,
} from '../shared/types/ipc'

export interface Api {
  invoke<C extends IpcChannel>(channel: C, payload?: IpcRequest<C>): Promise<IpcResponse<C>>
  on<C extends IpcEventChannel>(channel: C, listener: (payload: IpcEvents[C]) => void): () => void
  getPathForFile(file: File): string
  debug: {
    fontStatus(): Promise<boolean>
    openFontSettings(): Promise<void>
    backupData(): Promise<string>
    restoreData(filePath: string): Promise<void>
    clearData(): Promise<void>
    paths(): Promise<{ config: string; database: string; root: string }>
  }
}

declare global {
  interface Window {
    api: Api
  }
}

export {}
