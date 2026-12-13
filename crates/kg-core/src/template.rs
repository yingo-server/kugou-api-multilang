//! 参数模板引擎 — 由 oracle 录制产出（spec/requests.json）
//!
//! 原项目每个 module 有参数重命名/默认值/条件分支逻辑（67 处重命名、195 端点
//! 带默认值）。手写移植 246 个映射不现实，因此改用「模板」方案：
//! 录制真实 module 构造出的请求 → 标记值还原为占位符 → Rust 填参。
//!
//! 模板格式（recorder.js 产出）：
//! ```json
//! {"__input":"hash"}            → 取 inputs["hash"]
//! {"__interpolate":"{a}-{b}"}   → 拼接替换
//! "字面量" / 1 / true           → 原样保留
//! ```

use crate::request::RequestConfig;
use crate::KgError;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const REQUESTS_JSON: &str = include_str!("../../../spec/requests.json");

#[derive(Debug, Clone)]
pub struct EndpointTemplate {
    pub name: String,
    pub url: String,
    pub method: String,
    pub base_url: Option<String>,
    pub x_router: Option<String>,
    pub kg_tid: Option<String>,
    pub encrypt: String,
    pub clear_default_params: bool,
    pub params: Option<Value>,
    pub data: Option<Value>,
}

fn registry() -> &'static Map<String, Value> {
    static REG: OnceLock<Map<String, Value>> = OnceLock::new();
    REG.get_or_init(|| {
        let v: Value = serde_json::from_str(REQUESTS_JSON).expect("requests.json valid");
        v.get("endpoints")
            .and_then(|e| e.as_object())
            .cloned()
            .unwrap_or_default()
    })
}

/// 模板是否可用（录制成功）
pub fn has_template(endpoint: &str) -> bool {
    registry().contains_key(endpoint)
}

/// 取端点模板
pub fn template(endpoint: &str) -> Result<EndpointTemplate, KgError> {
    template_with_operation(endpoint, None)
}

/// 取端点模板（工厂型端点按 operation 选择动作）
pub fn template_with_operation(
    endpoint: &str,
    operation: Option<&str>,
) -> Result<EndpointTemplate, KgError> {
    let meta = registry().get(endpoint).ok_or_else(|| {
        KgError::missing_param(&format!("端点 {endpoint} 无模板（录制失败或非 HTTP 端点）"))
    })?;

    // 工厂型（createDomainHandler）：operations: { send: [calls], history: [...] }
    let call = if let Some(ops) = meta.get("operations").and_then(|v| v.as_object()) {
        // 选择 operation：显式指定 > 第一个
        let chosen = operation
            .and_then(|op| ops.get(op))
            .or_else(|| ops.values().next());
        chosen
            .and_then(|c| c.as_array())
            .and_then(|a| a.first())
            .cloned()
            .ok_or_else(|| KgError::bad_response(format!("{endpoint} 无可用 operation")))?
    } else {
        meta.get("calls")
            .and_then(|c| c.as_array())
            .and_then(|a| a.first())
            .cloned()
            .ok_or_else(|| KgError::bad_response(format!("{endpoint} 模板无调用记录")))?
    };

    Ok(EndpointTemplate {
        name: endpoint.to_string(),
        url: call
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string(),
        method: call
            .get("method")
            .and_then(|v| v.as_str())
            .unwrap_or("GET")
            .to_uppercase(),
        base_url: call
            .get("base_url")
            .and_then(|v| v.as_str())
            .map(String::from),
        x_router: call
            .get("x_router")
            .and_then(|v| v.as_str())
            .map(String::from),
        kg_tid: call
            .get("kg_tid")
            .and_then(|v| v.as_str())
            .map(String::from),
        encrypt: call
            .get("encrypt")
            .and_then(|v| v.as_str())
            .unwrap_or("android")
            .to_string(),
        clear_default_params: call
            .get("clear_default_params")
            .and_then(|v| v.as_bool())
            .unwrap_or(false),
        params: call.get("raw_params").cloned(),
        data: call.get("raw_data").cloned(),
    })
}

/// 递归填充模板
fn fill(tpl: &Value, inputs: &Map<String, Value>) -> Value {
    match tpl {
        Value::Object(o) => {
            if let Some(input) = o.get("__input") {
                if let Some(name) = input.as_str() {
                    // 原项目常见 keywords/keyword 单复数混用 —— 双向回退
                    if let Some(v) = inputs.get(name) {
                        return v.clone();
                    }
                    let alt = if let Some(stripped) = name.strip_suffix('s') {
                        stripped.to_string()
                    } else {
                        format!("{name}s")
                    };
                    if let Some(v) = inputs.get(&alt) {
                        return v.clone();
                    }
                    return Value::Null;
                }
            }
            if let Some(interp) = o.get("__interpolate") {
                if let Some(s) = interp.as_str() {
                    let mut out = s.to_string();
                    for (k, v) in inputs {
                        let ph = format!("{{{k}}}");
                        let val = match v {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        };
                        out = out.replace(&ph, &val);
                    }
                    return Value::String(out);
                }
            }
            let mut m = Map::new();
            for (k, v) in o {
                let filled = fill(v, inputs);
                // 输入缺失（Null）的字段整体跳过，避免发出空参数
                if !filled.is_null() {
                    m.insert(k.clone(), filled);
                }
            }
            Value::Object(m)
        }
        Value::Array(a) => Value::Array(
            a.iter()
                .map(|v| fill(v, inputs))
                .filter(|v| !v.is_null())
                .collect(),
        ),
        other => other.clone(),
    }
}

/// 用模板构造请求配置
pub fn build_config(endpoint: &str, inputs: &Map<String, Value>) -> Result<RequestConfig, KgError> {
    // 工厂型端点：inputs.operation 选择动作
    let op = inputs.get("operation").and_then(|v| v.as_str());
    let tpl = template_with_operation(endpoint, op)?;

    let params = match &tpl.params {
        Some(Value::Null) | None => Map::new(),
        Some(p) => match fill(p, inputs) {
            Value::Object(m) => m,
            Value::Null => Map::new(),
            other => {
                return Err(KgError::bad_response(format!(
                    "模板 params 非对象: {other}"
                )))
            }
        },
    };

    let data = tpl
        .data
        .as_ref()
        .map(|d| fill(d, inputs))
        .filter(|v| !v.is_null());

    let mut extra_headers = BTreeMap::new();
    if let Some(tid) = &tpl.kg_tid {
        extra_headers.insert("kg-tid".to_string(), tid.clone());
    }

    Ok(RequestConfig {
        base_url: tpl.base_url.unwrap_or_default(),
        url: tpl.url,
        method: tpl.method,
        params,
        data,
        x_router: tpl.x_router,
        web_sign: tpl.encrypt == "web",
        clear_default_params: tpl.clear_default_params,
        extra_headers,
        ..Default::default()
    })
}

/// 列出有模板的端点
pub fn available() -> Vec<String> {
    registry().keys().cloned().collect()
}

/// 端点需要哪些输入参数（来自录制时 collect 的 params 访问字段）
pub fn inputs(endpoint: &str) -> Option<Vec<String>> {
    let meta = registry().get(endpoint)?;
    meta.get("inputs").and_then(|v| v.as_array()).map(|a| {
        a.iter()
            .filter_map(|x| x.as_str().map(String::from))
            .collect()
    })
}

/// 全部端点及其输入参数（用于文档生成）
pub fn all_with_inputs() -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = registry()
        .iter()
        .map(|(name, meta)| {
            let ins = meta
                .get("inputs")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            (name.clone(), ins)
        })
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn template_count_is_high() {
        let n = available().len();
        assert!(n >= 200, "模板数: {n}");
    }

    #[test]
    fn search_template_fills_keyword() {
        let mut inputs = Map::new();
        inputs.insert("keyword".into(), json!("周杰伦"));
        let cfg = build_config("search", &inputs).expect("search template");
        assert_eq!(cfg.url, "/v2/search/song");
        assert_eq!(cfg.x_router.as_deref(), Some("complexsearch.kugou.com"));
        assert_eq!(
            cfg.params.get("keyword").and_then(|v| v.as_str()),
            Some("周杰伦")
        );
        assert_eq!(
            cfg.params.get("platform").and_then(|v| v.as_str()),
            Some("AndroidFilter")
        );
    }

    #[test]
    fn album_detail_post_body_template() {
        let mut inputs = Map::new();
        inputs.insert("id".into(), json!("1406507"));
        let cfg = build_config("album_detail", &inputs).expect("album_detail template");
        assert_eq!(cfg.method, "POST");
        assert_eq!(cfg.url, "/kmr/v2/albums");
        let data = cfg.data.expect("body");
        assert_eq!(
            data.pointer("/data/0/album_id").and_then(|v| v.as_str()),
            Some("1406507")
        );
    }

    #[test]
    fn factory_endpoint_operations() {
        let ops = operations("listen_together_chat");
        assert!(ops.contains(&"send".to_string()), "ops: {ops:?}");
        let mut inputs = Map::new();
        inputs.insert("operation".into(), json!("history"));
        inputs.insert("groupid".into(), json!("123"));
        let cfg = build_config("listen_together_chat", &inputs).expect("history template");
        assert!(cfg.url.contains("msg_history"), "url: {}", cfg.url);
    }

    #[test]
    fn song_url_template_preserves_hash() {
        let mut inputs = Map::new();
        inputs.insert("hash".into(), json!("2B9F770516C05517A2EDD07AE0E39743"));
        let cfg = build_config("song_url", &inputs).expect("song_url template");
        assert_eq!(cfg.url, "/v5/url");
        assert_eq!(
            cfg.params.get("hash").and_then(|v| v.as_str()),
            Some("2B9F770516C05517A2EDD07AE0E39743")
        );
    }
}

/// 工厂型端点的可用操作名
pub fn operations(endpoint: &str) -> Vec<String> {
    registry()
        .get(endpoint)
        .and_then(|m| m.get("operations"))
        .and_then(|o| o.as_object())
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default()
}
