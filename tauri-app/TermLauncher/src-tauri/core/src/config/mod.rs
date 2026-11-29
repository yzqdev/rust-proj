//! 配置层：默认工作区、版本迁移、宽松 JSON 预处理与 JSON 存取。

pub mod defaults;
pub mod lenient;
mod migrator;
mod store;

pub use store::ConfigStore;
