use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

const LOGIN_WINDOW: &str = "deepseek-login";
const MAIN_WINDOW: &str = "main";
const PLATFORM_URL: &str = "https://platform.deepseek.com/usage";
const TOKEN_EVENT: &str = "deepseek://platform-token";
const LOGIN_CLOSED_EVENT: &str = "deepseek://platform-login-closed";
const POLL_INTERVAL: Duration = Duration::from_millis(800);
const EVAL_TIMEOUT: Duration = Duration::from_secs(3);

static LOGIN_GENERATION: AtomicU64 = AtomicU64::new(0);

const TOKEN_SCRIPT: &str = r#"
(() => {
  const read = (storage) => {
    try {
      return storage.getItem("userToken");
    } catch (_) {
      return null;
    }
  };
  const normalize = (raw) => {
    if (!raw) return null;
    let value = String(raw).trim();
    try {
      const parsed = JSON.parse(value);
      if (typeof parsed === "string") {
        value = parsed;
      } else if (parsed && typeof parsed === "object") {
        const candidate = parsed.value ?? parsed.token ?? parsed.userToken;
        if (typeof candidate !== "string") return null;
        value = candidate;
      } else {
        return null;
      }
    } catch (_) {
      // 原始值本身就是令牌，无需再解析。
    }
    value = String(value).trim();
    if (/^bearer\s+/i.test(value)) {
      value = value.replace(/^bearer\s+/i, "").trim();
    }
    if (!value || /^(null|undefined)$/i.test(value)) return null;
    if (value.startsWith("{") || value.startsWith("[")) return null;
    return value;
  };
  try {
    const token =
      normalize(read(window.localStorage)) ??
      normalize(read(window.sessionStorage));
    return { token: token ?? null };
  } catch (_) {
    return { token: null };
  }
})()
"#;

pub fn open_login(app: &AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(LOGIN_WINDOW) {
        window.show().map_err(|error| error.to_string())?;
        window.set_focus().map_err(|error| error.to_string())?;
        return Ok(());
    }

    let url = tauri::Url::parse(PLATFORM_URL).map_err(|error| error.to_string())?;
    let window = WebviewWindowBuilder::new(app, LOGIN_WINDOW, WebviewUrl::External(url))
        .title("DeepSeek 平台登录")
        .inner_size(1100.0, 800.0)
        .center()
        .resizable(true)
        .build()
        .map_err(|error| error.to_string())?;
    let _ = window.set_focus();

    let generation = LOGIN_GENERATION.fetch_add(1, Ordering::SeqCst) + 1;
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        poll_token(app, generation).await;
    });
    Ok(())
}

pub fn close_login(app: &AppHandle) {
    LOGIN_GENERATION.fetch_add(1, Ordering::SeqCst);
    if let Some(window) = app.get_webview_window(LOGIN_WINDOW) {
        let _ = window.close();
    }
}

async fn poll_token(app: AppHandle, generation: u64) {
    loop {
        if LOGIN_GENERATION.load(Ordering::SeqCst) != generation {
            return;
        }
        let Some(window) = app.get_webview_window(LOGIN_WINDOW) else {
            let _ = app.emit_to(MAIN_WINDOW, LOGIN_CLOSED_EVENT, ());
            return;
        };

        let (sender, receiver) = tokio::sync::oneshot::channel();
        let sender = Arc::new(Mutex::new(Some(sender)));
        let callback_sender = Arc::clone(&sender);
        if window
            .eval_with_callback(TOKEN_SCRIPT, move |raw| {
                let sender = callback_sender.lock().ok().and_then(|mut slot| slot.take());
                if let Some(sender) = sender {
                    let _ = sender.send(raw);
                }
            })
            .is_err()
        {
            tokio::time::sleep(POLL_INTERVAL).await;
            continue;
        }

        if let Ok(Ok(raw)) = tokio::time::timeout(EVAL_TIMEOUT, receiver).await {
            if let Some(token) = parse_token(&raw) {
                let _ = app.emit_to(MAIN_WINDOW, TOKEN_EVENT, token);
                let _ = window.close();
                return;
            }
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

fn parse_token(raw: &str) -> Option<String> {
    let value: serde_json::Value = serde_json::from_str(raw).ok()?;
    let token = match value {
        serde_json::Value::String(inner) => {
            let inner = inner.trim();
            if inner.is_empty() {
                return None;
            }
            match serde_json::from_str::<serde_json::Value>(inner) {
                Ok(serde_json::Value::String(text)) => text,
                Ok(serde_json::Value::Object(map)) => token_from_object(&map)?,
                Ok(_) | Err(_) => inner.to_string(),
            }
        }
        serde_json::Value::Object(map) => token_from_object(&map)?,
        serde_json::Value::Null
        | serde_json::Value::Bool(_)
        | serde_json::Value::Number(_)
        | serde_json::Value::Array(_) => return None,
    };
    normalize_token(&token)
}

fn token_from_object(map: &serde_json::Map<String, serde_json::Value>) -> Option<String> {
    for key in ["token", "value", "userToken"] {
        let Some(value) = map.get(key) else {
            continue;
        };
        if let Some(text) = value.as_str() {
            return Some(text.to_owned());
        }
        if let Some(nested) = value.as_object() {
            if let Some(text) = token_from_object(nested) {
                return Some(text);
            }
        }
    }
    None
}

fn normalize_token(raw: &str) -> Option<String> {
    let value = raw.trim();
    let value = if value
        .as_bytes()
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"bearer "))
    {
        value[7..].trim()
    } else {
        value
    };
    if value.is_empty()
        || value.eq_ignore_ascii_case("null")
        || value.eq_ignore_ascii_case("undefined")
        || value.starts_with('{')
        || value.starts_with('[')
    {
        return None;
    }
    Some(value.to_string())
}

#[cfg(test)]
mod tests {
    use super::parse_token;

    #[test]
    fn parses_object_token() {
        assert_eq!(
            parse_token(r#"{"token":"test-token"}"#).as_deref(),
            Some("test-token")
        );
    }

    #[test]
    fn parses_nested_json_string_token() {
        assert_eq!(
            parse_token(r#""{\"token\":\"test-token\"}""#).as_deref(),
            Some("test-token")
        );
    }

    #[test]
    fn parses_bare_json_string_token() {
        assert_eq!(
            parse_token(r#""test-token""#).as_deref(),
            Some("test-token")
        );
    }

    #[test]
    fn strips_bearer_prefix() {
        assert_eq!(
            parse_token(r#"{"token":"Bearer test-token"}"#).as_deref(),
            Some("test-token")
        );
    }

    #[test]
    fn rejects_storage_wrapper_and_null_like_tokens() {
        assert_eq!(
            parse_token(r#"{"token":"{\"value\":null,\"__version\":\"0\"}"}"#),
            None
        );
        assert_eq!(parse_token(r#"{"token":"null"}"#), None);
        assert_eq!(parse_token(r#"{"token":"undefined"}"#), None);
    }

    #[test]
    fn accepts_object_value_token() {
        assert_eq!(
            parse_token(r#"{"token":{"value":"test-token"}}"#).as_deref(),
            Some("test-token")
        );
    }

    #[test]
    fn rejects_empty_or_missing_token() {
        assert_eq!(parse_token(r#"{"token":null}"#), None);
        assert_eq!(parse_token(r#"{"token":""}"#), None);
        assert_eq!(parse_token(r#"{"token":"   "}"#), None);
        assert_eq!(parse_token(""), None);
        assert_eq!(parse_token("not-json"), None);
    }
}
