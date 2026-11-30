use super::http::{HttpClient, HttpRequest, HttpResponse};
use std::sync::Mutex;

#[derive(Clone)]
struct Route {
    pattern: String,
    response: HttpResponse,
}

struct ErrorRoute {
    pattern: String,
    message: String,
}

pub struct FakeClient {
    routes: Vec<Route>,
    errors: Vec<ErrorRoute>,
    requests: Mutex<Vec<HttpRequest>>,
}

impl Default for FakeClient {
    fn default() -> Self {
        Self::new()
    }
}

impl FakeClient {
    pub fn new() -> Self {
        Self {
            routes: Vec::new(),
            errors: Vec::new(),
            requests: Mutex::new(Vec::new()),
        }
    }

    pub fn route(
        mut self,
        pattern: impl Into<String>,
        status: u16,
        body: impl Into<String>,
    ) -> Self {
        self.routes.push(Route {
            pattern: pattern.into(),
            response: HttpResponse {
                status,
                body: body.into(),
            },
        });
        self
    }

    pub fn error(mut self, pattern: impl Into<String>, message: impl Into<String>) -> Self {
        self.errors.push(ErrorRoute {
            pattern: pattern.into(),
            message: message.into(),
        });
        self
    }

    pub fn requests(&self) -> Vec<HttpRequest> {
        self.requests.lock().expect("请求记录锁有效").clone()
    }
}

impl HttpClient for FakeClient {
    fn execute(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
        self.requests
            .lock()
            .expect("请求记录锁有效")
            .push(request.clone());
        let full_url = request.full_url();
        let matches = |pattern: &str| full_url.contains(pattern) || request.url.contains(pattern);
        if let Some(error) = self.errors.iter().find(|route| matches(&route.pattern)) {
            return Err(error.message.clone());
        }
        if let Some(route) = self.routes.iter().find(|route| matches(&route.pattern)) {
            return Ok(route.response.clone());
        }
        Ok(HttpResponse {
            status: 404,
            body: String::new(),
        })
    }
}
