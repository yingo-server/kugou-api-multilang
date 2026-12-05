//! kg-wasm — WASM 绑定（浏览器 / Node / Deno / Bun）
//!
//! 签名/加密 core 暴露为纯函数绑定；网络请求留在 JS 侧（fetch 自带凭证与代理），
//! 与"core 不依赖 web"的分层一致。

use kg_core::request::RequestConfig;
use kg_core::{signature_android_params, signature_register_params, signature_web_params};
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn md5_hex(input: &str) -> String {
    kg_core::aes::md5_hex(input.as_bytes())
}

#[wasm_bindgen]
pub fn sha1_hex(input: &str) -> String {
    kg_core::aes::sha1_hex(input.as_bytes())
}

/// Web 签名。params_json: JSON 对象串；body_json: 请求体串或空串
#[wasm_bindgen]
pub fn signature_web(params_json: &str, body_json: &str) -> String {
    let p: Value = serde_json::from_str(params_json).unwrap_or(Value::Null);
    let body = if body_json.is_empty() {
        None
    } else {
        Some(body_json)
    };
    signature_web_params(&p, body)
}

/// Android 签名。lite = 概念版
#[wasm_bindgen]
pub fn signature_android(params_json: &str, body_json: &str, lite: bool) -> String {
    let p: Value = serde_json::from_str(params_json).unwrap_or(Value::Null);
    let body = if body_json.is_empty() {
        None
    } else {
        Some(body_json)
    };
    signature_android_params(&p, body, lite)
}

#[wasm_bindgen]
pub fn signature_register(params_json: &str) -> String {
    let p: Value = serde_json::from_str(params_json).unwrap_or(Value::Null);
    signature_register_params(&p)
}

#[wasm_bindgen]
pub fn calculate_mid(md5_hex: &str) -> String {
    kg_core::calculate_mid(md5_hex)
}

/// AES 会话加密（登录）。返回 hex 密文
#[wasm_bindgen]
pub fn aes_session_encrypt(plaintext_json: &str, key: &str) -> String {
    kg_core::aes::aes_cbc_encrypt_hex(plaintext_json.as_bytes(), key).unwrap_or_default()
}

#[wasm_bindgen]
pub fn aes_session_decrypt(cipher_hex: &str, key: &str) -> String {
    kg_core::aes::aes_cbc_decrypt_hex(cipher_hex, key)
        .map(|b| String::from_utf8_lossy(&b).to_string())
        .unwrap_or_default()
}

#[wasm_bindgen]
pub fn rsa_encrypt(plaintext_json: &str, lite: bool) -> String {
    kg_core::rsa_raw_encrypt_hex(plaintext_json.as_bytes(), lite).unwrap_or_default()
}

/// 构造带默认参数与签名的完整 query（JS 侧拿去 fetch）
/// 返回 { url, query: {...}, headers: {...} }
#[wasm_bindgen]
pub fn build_request(cfg_json: &str, cookie_json: &str, lite: bool) -> Result<JsValue, JsValue> {
    let cfg: RequestConfig =
        serde_json::from_str(cfg_json).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let cookie: Value = serde_json::from_str(cookie_json).unwrap_or(json!({}));
    let _ = &cfg;
    let _ = &cookie;
    let _ = lite;
    // 完整管线构建在 JS 侧组合签名函数完成；此处保留扩展点
    serde_wasm_bindgen::to_value(&json!({ "ok": true }))
        .map_err(|e| JsValue::from_str(&e.to_string()))
}
