pub(crate) const AUTH_ERROR: &str = "DeepSeek 平台令牌认证失败，请重新登录获取";
pub(crate) const NETWORK_ERROR: &str = "无法连接 DeepSeek 平台用量接口，请检查网络";
pub(crate) const RESPONSE_ERROR: &str = "DeepSeek 平台用量响应格式异常";
pub(crate) const FALLBACK_SUFFIX: &str = "，已回退到 API Key 余额数据";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlatformError {
    MissingToken,
    Auth,
    Network,
    Http(u16),
    InvalidResponse,
}

impl PlatformError {
    pub(crate) fn message(self) -> String {
        match self {
            Self::MissingToken => "未填写 DeepSeek 平台 User Token".to_string(),
            Self::Auth => AUTH_ERROR.to_string(),
            Self::Network => NETWORK_ERROR.to_string(),
            Self::Http(status) => format!("DeepSeek 平台用量接口返回 HTTP {status}"),
            Self::InvalidResponse => RESPONSE_ERROR.to_string(),
        }
    }
}
