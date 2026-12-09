use crate::domain::model::{DailyUsage, QuotaLoadState, QuotaSnapshot};

pub const HISTORY_VERSION: u32 = 1;

/// 历史存储的同步接口。网络请求层只依赖它，测试可替换成内存实现。
pub trait HistoryStore: Send + Sync {
    /// 启动恢复：只读取热点窗口，冷历史不加载。
    fn restore(&self, provider_id: &str) -> Option<QuotaSnapshot>;
    /// 合并一次成功的查询结果，并整理成卡片快照。
    fn merge(&self, snapshot: &QuotaSnapshot) -> Option<QuotaSnapshot>;
    /// 记录一次失败的查询：保留历史并把空档标记为不确定。
    fn mark_failure(&self, provider_id: &str, message: &str) -> Option<QuotaSnapshot>;
    /// 一轮刷新批量提交，避免每个供应商各写一次盘。
    fn apply(&self, snapshots: &[QuotaSnapshot]) -> Vec<QuotaSnapshot> {
        snapshots
            .iter()
            .map(|snapshot| match &snapshot.state {
                QuotaLoadState::Error(message) => self
                    .mark_failure(&snapshot.provider_id, message)
                    .unwrap_or_else(|| snapshot.clone()),
                _ => self.merge(snapshot).unwrap_or_else(|| snapshot.clone()),
            })
            .collect()
    }
    /// 只在用户主动查看更早历史时读取冷数据。
    fn restore_archive(&self, _provider_id: &str) -> Vec<DailyUsage> {
        Vec::new()
    }
}

pub struct NoHistory;

impl HistoryStore for NoHistory {
    fn restore(&self, _provider_id: &str) -> Option<QuotaSnapshot> {
        None
    }
    fn merge(&self, snapshot: &QuotaSnapshot) -> Option<QuotaSnapshot> {
        Some(snapshot.clone())
    }
    fn mark_failure(&self, _provider_id: &str, _message: &str) -> Option<QuotaSnapshot> {
        None
    }
}
