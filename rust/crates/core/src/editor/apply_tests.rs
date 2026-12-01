use super::*;
use crate::config::CustomJsonMapping;

fn provider(id: &str) -> ProviderConfig {
    ProviderConfig {
        id: id.into(),
        name: id.into(),
        provider_type: "custom-json".into(),
        base_url: "https://api.example.com".into(),
        endpoint: "/quota".into(),
        api_key: "local-key".into(),
        enabled: true,
        mapping: CustomJsonMapping::default(),
        ..ProviderConfig::default()
    }
}

fn draft() -> ProviderDraft {
    let source = ProviderConfig {
        name: "新供应商".into(),
        mapping: CustomJsonMapping {
            remaining_path: Some("data.remaining".into()),
            ..CustomJsonMapping::default()
        },
        ..provider("")
    };
    ProviderDraft::from_provider(&source)
}

#[test]
fn upsert_appends_provider_with_generated_id() {
    let providers = vec![provider("existing")];
    let next = upsert_provider(&providers, &draft(), None).expect("应可添加");
    assert_eq!(next.len(), 2);
    assert_eq!(next[1].name, "新供应商");
    assert_eq!(next[1].id, "api-example-com-lkey");
    assert_eq!(next[1].provider_type, "custom-json");
}

#[test]
fn upsert_edit_keeps_id_and_position() {
    let providers = vec![provider("a"), provider("b")];
    let mut edit = draft();
    edit.name = "修改后".into();
    let next = upsert_provider(&providers, &edit, Some("b")).expect("应可修改");
    assert_eq!(next[0].id, "a");
    assert_eq!(next[1].id, "b");
    assert_eq!(next[1].name, "修改后");
}

#[test]
fn upsert_edit_rejects_unknown_provider() {
    let error = upsert_provider(&[provider("a")], &draft(), Some("missing")).unwrap_err();
    assert_eq!(error, "供应商不存在，可能已被删除");
}

#[test]
fn upsert_rejects_incomplete_and_duplicate_ids() {
    let incomplete = ProviderDraft::default();
    assert_eq!(
        upsert_provider(&[], &incomplete, None).unwrap_err(),
        "请填写全部必填字段"
    );
    let mut duplicate = draft();
    duplicate.id = "a".into();
    assert_eq!(
        upsert_provider(&[provider("a")], &duplicate, None).unwrap_err(),
        "供应商 id 已存在，请修改名称或 API Key"
    );
}

#[test]
fn remove_provider_only_drops_matching_id() {
    let next = remove_provider(&[provider("a"), provider("b")], "a");
    assert_eq!(next.len(), 1);
    assert_eq!(next[0].id, "b");
}

#[test]
fn move_provider_reorders_and_ignores_out_of_range() {
    let providers = vec![provider("a"), provider("b"), provider("c")];
    let next = move_provider(&providers, 2, 0).expect("应可移动");
    let ids = next.iter().map(|item| item.id.as_str()).collect::<Vec<_>>();
    assert_eq!(ids, vec!["c", "a", "b"]);
    assert!(move_provider(&providers, 9, 0).is_none());
    let unchanged = move_provider(&providers, 1, 1).expect("原地不动");
    assert_eq!(unchanged.len(), 3);
}

#[test]
fn upsert_config_generates_id_and_keeps_editing_id() {
    let existing = vec![provider("old")];
    let new_provider = ProviderConfig {
        name: "新".into(),
        base_url: "https://b.example.com".into(),
        api_key: "key-wxyz".into(),
        ..provider("")
    };
    let added = upsert_config(&existing, new_provider, None).expect("应可新增");
    assert_eq!(added.len(), 2);
    assert_eq!(added[1].id, "b-example-com-wxyz");
    assert_eq!(added[1].name, "新");

    let edited = ProviderConfig {
        id: "ignored".into(),
        name: "改名".into(),
        ..added[0].clone()
    };
    let updated = upsert_config(&added, edited, Some("old")).expect("应可修改");
    assert_eq!(updated[0].id, "old");
    assert_eq!(updated[0].name, "改名");
}

#[test]
fn upsert_config_rejects_duplicate_id() {
    let existing = vec![provider("dup")];
    let duplicate = provider("dup");
    assert_eq!(
        upsert_config(&existing, duplicate, None).unwrap_err(),
        "供应商 id 已存在，请修改名称或 API Key"
    );
}
