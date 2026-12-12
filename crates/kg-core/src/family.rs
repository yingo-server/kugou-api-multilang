//! 服务族路由 — 上游适配层
//!
//! 酷狗原生 API 三层结构（网关签名族 / 直连域名族 / 第三方协议），
//! 按"上游服务族"适配而非按端点平铺。
//! 端点元数据来自 spec/endpoints.json（静态提取，仅作索引），
//! 每个服务族的真实行为需 oracle 实测验收后标记 verified。

use crate::request::{Client, RequestConfig};
use crate::KgError;
use serde_json::{Map, Value};

pub const ENDPOINTS_JSON: &str = include_str!("../../../spec/endpoints.json");

/// 上游服务族
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Family {
    /// gateway.kugou.com 签名族（x-router 路由，~212 端点）
    Gateway,
    /// 登录族（login-user / loginserviceretry / login.user）
    Login,
    /// 歌词直连（lyrics.kugou.com）
    Lyric,
    /// 云盘直连（mcloudservice，AES 协议）
    Cloud,
    /// MV 收藏（collectservice）
    Collect,
    /// 设备注册（userservice）
    Device,
    /// 上游信息缺失（需人工补 spec）
    Unknown,
}

#[derive(Debug, Clone)]
pub struct EndpointSpec {
    pub name: String,
    pub route: String,
    pub family: Family,
    pub encrypt: String,
    pub x_router: Option<String>,
    /// 清洗后的直连 base URL（网关族为 None）
    pub base_url: Option<String>,
    /// spec 提取的上游路径（直连族用）
    pub upstream_path: Option<String>,
    pub web_sign: bool,
}

/// 全量注册表（name → 原始 spec JSON）
pub fn registry() -> &'static Map<String, Value> {
    use std::sync::OnceLock;
    static REG: OnceLock<Map<String, Value>> = OnceLock::new();
    REG.get_or_init(|| {
        let v: Value = serde_json::from_str(ENDPOINTS_JSON).expect("endpoints.json valid");
        v.get("endpoints")
            .and_then(|e| e.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|e| {
                        e.get("name")
                            .and_then(|n| n.as_str())
                            .map(|n| (n.to_string(), e.clone()))
                    })
                    .collect()
            })
            .unwrap_or_default()
    })
}

fn clean_url(raw: &str) -> String {
    raw.trim_matches(|c| c == '`' || c == '\'' || c == ' ')
        .to_string()
}

/// 端点名 → 服务族 + 上游定位
pub fn resolve(name: &str) -> Result<EndpointSpec, KgError> {
    let meta = registry()
        .get(name)
        .ok_or_else(|| KgError::missing_param(&format!("spec 中不存在端点 {name}")))?;

    let call = meta
        .get("calls")
        .and_then(|c| c.as_array())
        .and_then(|a| a.first())
        .cloned()
        .unwrap_or(Value::Null);

    let raw_base = call.get("base_url").and_then(|b| b.as_str()).map(clean_url);
    let x_router = call
        .get("x_router")
        .and_then(|r| r.as_str())
        .map(String::from);
    let encrypt = call
        .get("encrypt")
        .and_then(|e| e.as_str())
        .unwrap_or("android")
        .to_string();
    let upstream_path = call.get("url").and_then(|u| u.as_str()).map(clean_url);
    let web_sign = encrypt == "web";

    let family = match raw_base.as_deref() {
        Some(b) if b.contains("login") => Family::Login,
        Some(b) if b.contains("lyrics") => Family::Lyric,
        Some(b) if b.contains("mcloud") => Family::Cloud,
        Some(b) if b.contains("collect") => Family::Collect,
        Some(b) if b.contains("userservice") => Family::Device,
        _ if x_router.as_deref() == Some("login.user.kugou.com") => Family::Login,
        _ => Family::Gateway,
    };

    // 网关族无直连 base；x-router 存在时也走网关（base 为空）
    let base_url = match family {
        Family::Gateway | Family::Login if x_router.is_some() => None,
        _ => raw_base.filter(|b| !b.is_empty() && b.contains("kugou.com")),
    };

    Ok(EndpointSpec {
        name: name.to_string(),
        route: format!("/{}", name.replace('_', "/")),
        family,
        encrypt,
        x_router,
        base_url,
        upstream_path,
        web_sign,
    })
}

/// 服务族验收状态（实测后人工更新）
pub fn family_verified(f: Family) -> bool {
    matches!(f, Family::Gateway) // 目前仅 gateway 族经 oracle 实测
}

impl Client<'_> {
    /// 通用 invoke：任意 spec 提取端点。
    /// 网关族走统一签名管线；直连族用 spec 的 base_url + upstream_path。
    /// 模板驱动 invoke（推荐）：用 oracle 录制的参数模板构造请求，
    /// 自动获得原项目 module 里的重命名/默认值/条件分支逻辑。
    /// 覆盖 215/246 端点。
    pub fn invoke_tpl(
        &self,
        endpoint: &str,
        inputs: Map<String, Value>,
    ) -> Result<crate::KgResponse<Value>, KgError> {
        let cfg = crate::template::build_config(endpoint, &inputs)?;
        self.call(cfg)
    }

    /// 无模板端点走元数据推断（原逻辑，参数映射可能不准）
    pub fn invoke(
        &self,
        endpoint: &str,
        params: Map<String, Value>,
    ) -> Result<crate::KgResponse<Value>, KgError> {
        if crate::template::has_template(endpoint) {
            return self.invoke_tpl(endpoint, params);
        }
        let spec = resolve(endpoint)?;

        let cfg = match spec.family {
            Family::Gateway => RequestConfig {
                url: spec.route.clone(),
                x_router: spec.x_router.clone(),
                web_sign: spec.web_sign,
                params,
                ..Default::default()
            },
            Family::Login | Family::Lyric | Family::Cloud | Family::Collect | Family::Device => {
                let base = spec.base_url.clone().ok_or_else(|| {
                    KgError::bad_response(format!("端点 {endpoint} 缺直连 base_url（spec 待补）"))
                })?;
                let path = spec.upstream_path.clone().unwrap_or_default();
                RequestConfig {
                    base_url: base,
                    url: path,
                    web_sign: spec.web_sign,
                    params,
                    ..Default::default()
                }
            }
            Family::Unknown => {
                return Err(KgError::bad_response(format!("端点 {endpoint} 无上游信息")));
            }
        };
        self.call(cfg)
    }

    /// 列出全部可用端点名
    pub fn endpoint_names() -> Vec<String> {
        registry().keys().cloned().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolve_search_is_gateway() {
        let s = resolve("search").unwrap();
        assert_eq!(s.family, Family::Gateway);
        assert_eq!(s.x_router.as_deref(), Some("complexsearch.kugou.com"));
    }

    #[test]
    fn resolve_lyric_is_direct() {
        let s = resolve("lyric").unwrap();
        assert_eq!(s.family, Family::Lyric);
        assert!(s.base_url.as_deref().unwrap().contains("lyrics.kugou.com"));
    }

    #[test]
    fn resolve_unknown_endpoint() {
        assert!(resolve("__no_such__").is_err());
    }

    #[test]
    fn registry_has_200plus() {
        assert!(registry().len() > 200, "registry: {}", registry().len());
    }
}
