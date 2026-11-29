/**
 * 深拷贝 JSON 兼容数据。
 *
 * Vue 的响应式对象是 Proxy，`structuredClone` 无法克隆 Proxy（会抛 DataCloneError），
 * 因此统一使用 JSON 往返。项目中的配置/工作区模型均为 JSON 兼容结构，
 * 可选字段的 `undefined` 会被丢弃（与 Rust 端 Option::None 的落盘行为一致）。
 */
export function cloneData<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}
