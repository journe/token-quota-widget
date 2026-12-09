//! 本地用量历史：按天保存不可变的可靠数据，当天数据单独覆盖。
//!
//! 每个供应商独立成簿：最近 30 天保存在 `recent.json`，
//! 更早日期追加到 `archive.ndjson`；常规启动与刷新不读取冷历史。
//! 合并规则：接口成功返回后，只追加本地没有的日期；
//! 已结束日期的数据以第一次成功获取的为准，不重复覆盖写入。

mod file_store;
mod json;
mod merge;
mod model;
mod store;
mod view;

pub use file_store::FileHistoryStore;
pub use merge::MergeReport;
pub use model::{DayUsageRecord, HistoryFile, LiveRecord, PlainRecord, ProviderHistory};
pub use store::{HistoryStore, NoHistory};
pub use view::{today, unavailable_notice, HISTORY_WINDOW_DAYS};

#[cfg(test)]
mod tests;
