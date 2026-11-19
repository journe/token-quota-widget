use super::fetch_provider;
use super::http::HttpClient;
use crate::config::WidgetConfig;
use crate::domain::model::QuotaSnapshot;
use std::sync::Arc;

pub struct QuotaRepository {
    client: Arc<dyn HttpClient>,
}

impl QuotaRepository {
    pub fn new(client: Arc<dyn HttpClient>) -> Self {
        Self { client }
    }

    pub fn refresh_all(&self, config: &WidgetConfig) -> Vec<QuotaSnapshot> {
        let normalized = config.normalized();
        let ids = normalized
            .providers
            .iter()
            .map(|provider| provider.id.clone())
            .collect::<Vec<_>>();
        let client = Arc::clone(&self.client);

        std::thread::scope(|scope| {
            let handles = normalized
                .providers
                .iter()
                .map(|provider| {
                    let client = Arc::clone(&client);
                    scope.spawn(move || fetch_provider(client.as_ref(), provider))
                })
                .collect::<Vec<_>>();
            handles
                .into_iter()
                .zip(ids)
                .map(|(handle, provider_id)| {
                    handle
                        .join()
                        .unwrap_or_else(|_| QuotaSnapshot::error(provider_id, "网络请求失败"))
                })
                .collect()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::QuotaLoadState;
    use crate::provider::http::HttpClient;
    use crate::provider::testing::FakeClient;

    fn config(providers: &str) -> WidgetConfig {
        crate::config::parse_config(&format!(
            r#"{{"refreshIntervalMinutes":5,"providers":[{providers}]}}"#
        ))
        .expect("配置应可解析")
    }

    #[test]
    fn keeps_config_order_and_isolates_failures() {
        let client = FakeClient::new()
            .route("api.one", 200, r#"{"remaining":10}"#)
            .route("api.two", 401, "")
            .route("api.three", 200, r#"{"remaining":30}"#);
        let shared: Arc<dyn HttpClient> = Arc::new(client);
        let repository = QuotaRepository::new(shared);
        let snapshots = repository.refresh_all(&config(
            r#"
            {"id":"one","name":"A","type":"onetoken","baseUrl":"https://api.one","endpoint":"/q","apiKey":"k"},
            {"id":"two","name":"B","type":"onetoken","baseUrl":"https://api.two","endpoint":"/q","apiKey":"k"},
            {"id":"three","name":"C","type":"onetoken","baseUrl":"https://api.three","endpoint":"/q","apiKey":"k"},
            {"id":"off","name":"D","type":"onetoken","baseUrl":"https://api.off","endpoint":"/q","apiKey":"k","enabled":false}
            "#,
        ));
        assert_eq!(
            snapshots
                .iter()
                .map(|item| item.provider_id.as_str())
                .collect::<Vec<_>>(),
            vec!["one", "two", "three"]
        );
        assert_eq!(snapshots[0].state, QuotaLoadState::Success);
        assert_eq!(
            snapshots[1].state,
            QuotaLoadState::Error("认证失败，请检查 API Key".into())
        );
        assert_eq!(snapshots[2].remaining_amount, Some(30.0));
    }

    #[test]
    fn reports_unknown_provider_type() {
        let client: Arc<dyn HttpClient> = Arc::new(FakeClient::new());
        let repository = QuotaRepository::new(client);
        let snapshots =
            repository.refresh_all(&config(r#"{"id":"x","name":"X","type":"unknown"}"#));
        assert_eq!(
            snapshots[0].state,
            QuotaLoadState::Error("未知供应商类型：unknown".into())
        );
    }
}
