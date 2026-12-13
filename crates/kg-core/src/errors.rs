//! 统一错误层 — 对齐原项目捕获语义 + 官方错误码文案
//!
//! 原项目语义（util/request.js）：
//! - HTTP/网络异常 → status=502, body={status:0, msg:e}
//! - 响应 status==0 或 error_code!=0 → status=502（业务失败）
//! - 响应头含 ssa-code → 风控二次验证，附加 edt/sid 指纹
//! - 成功 → status=200
//!   统一信封把这些收敛为 { code, message, data, raw }。

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const ERROR_CODES_JSON: &str = include_str!("../../../spec/errors.json");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct KgError {
    /// 官方 error_code；网络/解析类错误使用内部码段（负数）
    pub code: i64,
    /// 官方客户端文案（来自 ERRORCODES.md）或内部描述
    pub message: String,
    /// 风控二次验证：sid/edt 指纹（原项目 generateSimulate 产物透传）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssa: Option<SsaChallenge>,
}

/// 响应元数据：不影响结构读取的可选标记
///
/// 通过 serde `flatten` 合入顶层，老客户端忽略未知字段即可正常反序列化。
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct KgMeta {
    /// SDK 标识：值固定 `"kg-sdk"`，表明该请求由此 SDK 发出
    #[serde(rename = "sdk", skip_serializing_if = "Option::is_none")]
    pub sdk: Option<String>,
    /// 接口稳定性：`"developing"` 表示开发中、未经真实验证，可能变更或失效
    #[serde(rename = "stability", skip_serializing_if = "Option::is_none")]
    pub stability: Option<String>,
}

impl KgMeta {
    pub fn is_empty(&self) -> bool {
        self.sdk.is_none() && self.stability.is_none()
    }
    /// SDK 发出的请求（默认标记）
    pub fn sdk() -> Self {
        Self {
            sdk: Some("kg-sdk".into()),
            stability: None,
        }
    }
    /// 开发中/不确定接口的标记（与 SDK 标记叠加）
    pub fn developing(mut self) -> Self {
        self.stability = Some("developing".into());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SsaChallenge {
    pub ssa_code: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edt: Option<String>,
}

/// 内部错误码段（负数，与官方正数码位隔离）
pub mod internal {
    pub const NETWORK: i64 = -1;
    pub const TRANSPORT: i64 = -2;
    pub const BAD_RESPONSE: i64 = -3;
    pub const MISSING_PARAM: i64 = -4;
    pub const CRYPTO: i64 = -5;
}

pub fn error_code_table() -> BTreeMap<String, serde_json::Value> {
    serde_json::from_str(ERROR_CODES_JSON).expect("errors.json valid")
}

pub fn official_message(code: i64) -> Option<&'static str> {
    // 高频码的静态映射（全表见 errors.json / error_code_table()）
    match code {
        20014 => Some("当前网络环境登录次数过多，请更换网络环境后重试"),
        20015 => Some("验证码发送次数过多，请明天重试"),
        20017 => Some("登录信息失效"),
        20018 => Some("登录信息失效，请重新登录"),
        20020 => Some("验证码失效"),
        20021 => Some("验证码错误"),
        20022 => Some("您输入的内容包含违规词汇，请检查"),
        20028 => Some("请先通过验证 / 操作过于频繁，稍后再试"),
        20030 => Some("试听/播放次数已用尽"),
        34102 => Some("当前版本过低，不支持此功能，请升级到最新版本"),
        34105 => Some("账号已冻结"),
        30704 | 30705 => Some("网络环境不佳，请稍后再试"),
        30706 => Some("登录失败次数太多，请明天重试"),
        30786 => Some("密码错误次数达到上限，请明天再试"),
        30799 => Some("手机号当天操作次数达到上限，请明天再试"),
        _ => None,
    }
}

impl KgError {
    pub fn network(detail: impl Into<String>) -> Self {
        Self {
            code: internal::NETWORK,
            message: format!("网络错误: {}", detail.into()),
            ssa: None,
        }
    }
    pub fn transport(detail: impl Into<String>) -> Self {
        Self {
            code: internal::TRANSPORT,
            message: format!("传输层错误: {}", detail.into()),
            ssa: None,
        }
    }
    pub fn bad_response(detail: impl Into<String>) -> Self {
        Self {
            code: internal::BAD_RESPONSE,
            message: format!("响应解析失败: {}", detail.into()),
            ssa: None,
        }
    }
    pub fn missing_param(name: &str) -> Self {
        Self {
            code: internal::MISSING_PARAM,
            message: format!("缺少必填参数: {name}"),
            ssa: None,
        }
    }
    pub fn crypto(detail: impl Into<String>) -> Self {
        Self {
            code: internal::CRYPTO,
            message: format!("加解密错误: {}", detail.into()),
            ssa: None,
        }
    }
    /// 官方业务错误码（status==0 / error_code!=0 时）
    pub fn official(code: i64, fallback: &str) -> Self {
        Self {
            code,
            message: official_message(code).unwrap_or(fallback).to_string(),
            ssa: None,
        }
    }
    pub fn with_ssa(mut self, ssa: SsaChallenge) -> Self {
        self.ssa = Some(ssa);
        self
    }
}

impl std::fmt::Display for KgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)?;
        if self.ssa.is_some() {
            write!(f, "（需风控验证）")?;
        }
        Ok(())
    }
}

impl std::error::Error for KgError {}

/// 统一成功信封
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KgResponse<T> {
    pub code: i64, // 0 = 成功
    pub message: String,
    pub data: Option<T>,
    /// 原始响应透传（字段统一层的兜底）
    pub raw: Option<serde_json::Value>,
    /// 可选元数据（serde flatten，不影响现有字段读取）
    #[serde(flatten, skip_serializing_if = "KgMeta::is_empty")]
    pub meta: KgMeta,
}

impl<T> KgResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            code: 0,
            message: "ok".into(),
            data: Some(data),
            raw: None,
            meta: KgMeta::sdk(),
        }
    }
    pub fn with_raw(mut self, raw: serde_json::Value) -> Self {
        self.raw = Some(raw);
        self
    }
    pub fn err(e: KgError) -> Self {
        Self {
            code: e.code,
            message: e.message,
            data: None,
            raw: None,
            meta: KgMeta::sdk(),
        }
    }
    /// 标记接口为开发中/未经真实验证（响应元数据，不影响字段读取）
    pub fn developing(mut self) -> Self {
        self.meta = self.meta.developing();
        self
    }
}

/// 原项目 useAxios 判定逻辑的对齐实现：
/// status==0 或 error_code 非 0 → 业务失败（502 语义）
pub fn judge_upstream(body: &serde_json::Value) -> Result<(), KgError> {
    let status = body.get("status").and_then(|v| v.as_i64());
    if status == Some(0) {
        let code = body.get("error_code").and_then(|v| v.as_i64()).unwrap_or(0);
        let msg = body
            .get("errmsg")
            .or_else(|| body.get("error"))
            .or_else(|| body.get("msg"))
            .and_then(|v| v.as_str())
            .unwrap_or("未知错误");
        return Err(KgError::official(code, msg));
    }
    if let Some(ec) = body.get("error_code").and_then(|v| v.as_i64()) {
        if ec != 0 {
            let msg = body
                .get("errmsg")
                .or_else(|| body.get("error"))
                .and_then(|v| v.as_str())
                .unwrap_or("未知错误");
            return Err(KgError::official(ec, msg));
        }
    }
    Ok(())
}

#[cfg(test)]
mod meta_tests {
    use super::*;

    #[test]
    fn meta_flatten_does_not_break_existing_fields() {
        let r = KgResponse::ok(42);
        let json = serde_json::to_value(&r).expect("serialize");
        assert_eq!(json["code"], 0);
        assert_eq!(json["data"], 42);
        assert_eq!(json["sdk"], "kg-sdk");

        let back: KgResponse<i32> = serde_json::from_value(json).expect("deserialize");
        assert_eq!(back.code, 0);
        assert_eq!(back.data, Some(42));

        // 老响应（无 meta）仍可正常读取
        let legacy = serde_json::json!({"code":0,"message":"ok","data":7,"raw":null});
        let parsed: KgResponse<i32> = serde_json::from_value(legacy).expect("legacy shape");
        assert_eq!(parsed.data, Some(7));

        // developing 标记
        let dev = KgResponse::ok(1).developing();
        let j = serde_json::to_value(dev).unwrap();
        assert_eq!(j["stability"], "developing");
    }
}
