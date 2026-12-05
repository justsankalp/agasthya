//! Minimal GitHub REST client (contents + git trees/blobs) over the browser's fetch.
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::collections::HashMap;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, Request, RequestCache, RequestInit, Response};

const API: &str = "https://api.github.com";
pub const BRANCH: &str = "main";

#[derive(Debug)]
pub enum GhErr {
    /// The file changed on GitHub since we last read it.
    Conflict,
    Auth,
    NotFound,
    Other(String),
}

impl GhErr {
    pub fn msg(&self) -> String {
        match self {
            GhErr::Conflict => "conflict".into(),
            GhErr::Auth => "The access key was refused (expired, revoked or missing permission).".into(),
            GhErr::NotFound => "Data not found, or this access key cannot see it.".into(),
            GhErr::Other(s) => s.clone(),
        }
    }
}

fn js_err(e: JsValue) -> GhErr {
    GhErr::Other(e.as_string().unwrap_or_else(|| "Network error".into()))
}

pub struct Tree {
    pub entries: HashMap<String, (bool, String)>,
}

impl Tree {
    pub fn get(&self, path: &str) -> Option<&str> {
        self.entries.get(path).map(|(_, s)| s.as_str())
    }
}

pub struct Gh {
    repo: String,
    token: String,
}

impl Gh {
    pub fn new(repo: &str, token: &str) -> Self {
        Gh { repo: repo.trim().to_string(), token: token.trim().to_string() }
    }

    async fn call(&self, method: &str, url: &str, body: Option<String>) -> Result<(u16, String), GhErr> {
        let opts = RequestInit::new();
        opts.set_method(method);
        opts.set_cache(RequestCache::NoStore);
        let headers = Headers::new().map_err(js_err)?;
        headers.set("Accept", "application/vnd.github+json").map_err(js_err)?;
        headers.set("Authorization", &format!("Bearer {}", self.token)).map_err(js_err)?;
        if let Some(b) = &body {
            headers.set("Content-Type", "application/json").map_err(js_err)?;
            opts.set_body(&JsValue::from_str(b));
        }
        opts.set_headers(&headers);
        let req = Request::new_with_str_and_init(url, &opts).map_err(js_err)?;
        let win = web_sys::window().ok_or_else(|| GhErr::Other("no window".into()))?;
        let resp: Response = JsFuture::from(win.fetch_with_request(&req))
            .await
            .map_err(|_| GhErr::Other("Network error".into()))?
            .dyn_into()
            .map_err(js_err)?;
        let status = resp.status();
        let text = JsFuture::from(resp.text().map_err(js_err)?).await.map_err(js_err)?.as_string().unwrap_or_default();
        Ok((status, text))
    }

    fn err(status: u16, text: &str) -> GhErr {
        match status {
            401 | 403 => GhErr::Auth,
            404 => GhErr::NotFound,
            409 => GhErr::Conflict,
            422 if text.contains("sha") => GhErr::Conflict,
            _ => GhErr::Other(format!("GitHub error {status}")),
        }
    }

    /// One folder level (or, with `recursive`, everything below it): path -> (is_folder, sha).
    pub async fn tree(&self, reference: &str, recursive: bool) -> Result<Tree, GhErr> {
        let url = format!("{API}/repos/{}/git/trees/{reference}{}", self.repo, if recursive { "?recursive=1" } else { "" });
        let (status, text) = self.call("GET", &url, None).await?;
        if status != 200 {
            return Err(Self::err(status, &text));
        }
        let v: Value = serde_json::from_str(&text).map_err(|e| GhErr::Other(e.to_string()))?;
        let mut entries = HashMap::new();
        for e in v["tree"].as_array().into_iter().flatten() {
            if let (Some(p), Some(s)) = (e["path"].as_str(), e["sha"].as_str()) {
                entries.insert(p.to_string(), (e["type"] == "tree", s.to_string()));
            }
        }
        Ok(Tree { entries })
    }

    pub async fn blob(&self, sha: &str) -> Result<String, GhErr> {
        let url = format!("{API}/repos/{}/git/blobs/{sha}", self.repo);
        let (status, text) = self.call("GET", &url, None).await?;
        if status != 200 {
            return Err(Self::err(status, &text));
        }
        let v: Value = serde_json::from_str(&text).map_err(|e| GhErr::Other(e.to_string()))?;
        decode(v["content"].as_str().unwrap_or(""))
    }

    /// Current (sha, text) of a file, or None if it does not exist.
    pub async fn get_file(&self, path: &str) -> Result<Option<(String, String)>, GhErr> {
        let url = format!("{API}/repos/{}/contents/{path}?ref={BRANCH}", self.repo);
        let (status, text) = self.call("GET", &url, None).await?;
        match status {
            200 => {
                let v: Value = serde_json::from_str(&text).map_err(|e| GhErr::Other(e.to_string()))?;
                Ok(Some((v["sha"].as_str().unwrap_or("").to_string(), decode(v["content"].as_str().unwrap_or(""))?)))
            }
            404 => Ok(None),
            s => Err(Self::err(s, &text)),
        }
    }

    /// Create or update a file (one commit). `sha` must be the current blob sha when updating.
    pub async fn put_file(&self, path: &str, content: &str, sha: Option<&str>, message: &str) -> Result<String, GhErr> {
        let url = format!("{API}/repos/{}/contents/{path}", self.repo);
        let mut body = json!({ "message": message, "content": STANDARD.encode(content.as_bytes()), "branch": BRANCH });
        if let Some(s) = sha {
            body["sha"] = json!(s);
        }
        let (status, text) = self.call("PUT", &url, Some(body.to_string())).await?;
        if status != 200 && status != 201 {
            return Err(Self::err(status, &text));
        }
        let v: Value = serde_json::from_str(&text).map_err(|e| GhErr::Other(e.to_string()))?;
        Ok(v["content"]["sha"].as_str().unwrap_or("").to_string())
    }
}

fn decode(b64: &str) -> Result<String, GhErr> {
    let clean: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = STANDARD.decode(clean).map_err(|e| GhErr::Other(e.to_string()))?;
    String::from_utf8(bytes).map_err(|e| GhErr::Other(e.to_string()))
}
