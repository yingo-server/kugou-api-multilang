//! 六种签名算法 — 对应 KuGouMusicApi/util/helper.js
//!
//! 盐值与拼接顺序逐字对照源码；验收以 vectors/golden.json 为准。

use crate::aes::md5_hex;
use serde_json::Value;

pub const SALT_WEB: &str = "NVPh5oo715z5DIWAeQlhMDsWXXQV4hwt";
pub const SALT_ANDROID: &str = "OIlwieks28dk2k092lksi2UIkp";
pub const SALT_ANDROID_LITE: &str = "LnT6xpN3khm36zse0QzvmgTZ3waWdRSA";
pub const SALT_REGISTER: &str = "1014";
pub const SALT_SIGN_KEY: &str = "57ae12eb6890223e355ccfcb74edf70d";
pub const SALT_SIGN_KEY_LITE: &str = "185672dd44712f60bb1736df5a377e82";

pub const APPID: u32 = 1005;
pub const LITE_APPID: u32 = 3116;
pub const CLIENTVER: u32 = 20489;
pub const LITE_CLIENTVER: u32 = 11621;

/// Web 签名：md5(salt + sort("k=v")串 + body + salt)
pub fn signature_web_params(params: &Value, data: Option<&str>) -> String {
    let s = concat_sorted_pairs(params, false);
    md5_hex(format!("{SALT_WEB}{s}{}{SALT_WEB}", data.unwrap_or("")).as_bytes())
}

/// Android 签名（标准版或概念版）：md5(salt + sort("k=v")串 + body + salt)，
/// 值为对象时 JSON.stringify。
pub fn signature_android_params(params: &Value, data: Option<&str>, lite: bool) -> String {
    let salt = if lite {
        SALT_ANDROID_LITE
    } else {
        SALT_ANDROID
    };
    let s = concat_sorted_pairs(params, true);
    md5_hex(format!("{salt}{s}{}{salt}", data.unwrap_or("")).as_bytes())
}

/// 设备注册签名：值排序拼接，md5("1014" + values + "1014")
pub fn signature_register_params(params: &Value) -> String {
    let mut vals: Vec<String> = params
        .as_object()
        .map(|o| o.values().map(json_scalar_to_string).collect::<Vec<_>>())
        .unwrap_or_default();
    vals.sort();
    md5_hex(format!("{SALT_REGISTER}{}{SALT_REGISTER}", vals.join("")).as_bytes())
}

/// signKey：md5(hash + salt + appid + mid + userid)
pub fn sign_key(hash: &str, mid: &str, userid: &str, appid: u32, lite: bool) -> String {
    let salt = if lite {
        SALT_SIGN_KEY_LITE
    } else {
        SALT_SIGN_KEY
    };
    let appid = if lite && appid == APPID {
        LITE_APPID
    } else {
        appid
    };
    md5_hex(format!("{hash}{salt}{appid}{mid}{userid}").as_bytes())
}

/// signParamsKey：md5(appid + 盐 + clientver + clienttime_ms)
pub fn sign_params_key(clienttime_ms: u64, lite: bool) -> String {
    let salt = if lite {
        SALT_ANDROID_LITE
    } else {
        SALT_ANDROID
    };
    let (appid, ver) = if lite {
        (LITE_APPID, LITE_CLIENTVER)
    } else {
        (APPID, CLIENTVER)
    };
    md5_hex(format!("{appid}{salt}{ver}{clienttime_ms}").as_bytes())
}

/// 按 key 字母序拼 "k=v" 连续串；stringify=true 时对象值 JSON 化
fn concat_sorted_pairs(params: &Value, stringify: bool) -> String {
    let pairs: Vec<(String, String)> = params
        .as_object()
        .map(|o| {
            o.iter()
                .map(|(k, v)| {
                    let val = if stringify && (v.is_object() || v.is_array()) {
                        serde_json::to_string(v).unwrap_or_default()
                    } else {
                        json_scalar_to_string(v)
                    };
                    (k.clone(), val)
                })
                .collect()
        })
        .unwrap_or_default();
    // 对齐 helper.js：JS 是对 "k=v" 完整串排序（Object.keys(...).map(...).sort()），
    // 不是对 key 排序——key 前缀场景下结果不同
    let mut kv: Vec<String> = pairs.into_iter().map(|(k, v)| format!("{k}={v}")).collect();
    kv.sort();
    kv.join("")
}

fn json_scalar_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Object(_) | Value::Array(_) => serde_json::to_string(v).unwrap_or_default(),
        other => other.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn web_signature_matches_oracle() {
        let p = json!({"appid":1001,"clientver":11430,"mid":"x","dfid":"-","uuid":"-","clienttime":1700000000});
        assert_eq!(
            signature_web_params(&p, None),
            "49fe867a331ad724d93122546d1c00ae"
        );
    }

    #[test]
    fn web_signature_with_body_matches_oracle() {
        let p = json!({"a":1,"b":"hello","c":"中文"});
        assert_eq!(
            signature_web_params(&p, Some(r#"{"body":true}"#)),
            "ee29b2b74baedcd5f8f072a03083e56b"
        );
    }

    #[test]
    fn android_signature_matches_oracle() {
        let p = json!({"appid":1001,"clientver":11430,"mid":"abc","dfid":"-","clienttime":1700000000,"hash":"2B9F770516C05517A2EDD07AE0E39743"});
        assert_eq!(
            signature_android_params(&p, None, false),
            "052a67e1a16f703a4eff97570472cc80"
        );
    }

    #[test]
    fn android_nested_matches_oracle() {
        let p = json!({"x":1,"y":{"k":"v"},"z":2});
        assert_eq!(
            signature_android_params(&p, Some("POSTBODY"), false),
            "195a5210eaa137badaa3eae6bb89aa69"
        );
    }

    #[test]
    fn register_signature_matches_oracle() {
        let p = json!({"b":"2","a":"1","c":"3"});
        assert_eq!(
            signature_register_params(&p),
            "a7836eb68ad8a7b16376d2f1b49bee53"
        );
    }

    #[test]
    fn sign_key_matches_oracle() {
        assert_eq!(
            sign_key(
                "2B9F770516C05517A2EDD07AE0E39743",
                "mid_value",
                "12345",
                1001,
                false
            ),
            "011451f5caf195699c3e07aef7f8d5b8"
        );
    }

    #[test]
    fn sign_params_key_matches_oracle() {
        assert_eq!(
            sign_params_key(1700000000, false),
            "a1f65b6a8fe7e191521406ce8661ae02"
        );
    }
}

/// signParams：通用 sign 签名（盐 + key+value 无等号拼接 + data + 尾盐）
/// 对照 helper.js: `cryptoMd5(paramsString + data + str)`，paramsString = sort(key+value).join('')
pub fn sign_params(params: &Value, data: Option<&str>) -> String {
    const SALT: &str = "R6snCXJgbCaj9WFRJKefTMIFp0ey6Gza";
    let mut pairs: Vec<String> = params
        .as_object()
        .map(|o| {
            o.iter()
                .map(|(k, v)| format!("{k}{}", json_scalar_to_string(v)))
                .collect()
        })
        .unwrap_or_default();
    pairs.sort();
    md5_hex(format!("{}{}{}", pairs.join(""), data.unwrap_or(""), SALT).as_bytes())
}

/// signCloudKey：云盘接口密钥签名
/// 对照 helper.js: `cryptoMd5("musicclound" + hash + pid + str)`
pub fn sign_cloud_key(hash: &str, pid: &str) -> String {
    const SALT: &str = "ebd1ac3134c880bda6a2194537843caa0162e2e7";
    md5_hex(format!("musicclound{hash}{pid}{SALT}").as_bytes())
}

/// 概念版固定盐签名（无论 process.env.platform 始终用 lite 盐）
/// 对照 helper.js: signatureConceptAndroidParams —— 与 android 同算法但盐固定为 lite
pub fn signature_concept_android_params(params: &Value, data: Option<&str>) -> String {
    let s = concat_sorted_pairs(params, true);
    md5_hex(
        format!(
            "{SALT_ANDROID_LITE}{s}{}{SALT_ANDROID_LITE}",
            data.unwrap_or("")
        )
        .as_bytes(),
    )
}

#[cfg(test)]
mod golden_tests {
    use super::*;
    use serde_json::json;

    const GOLDEN: &str = include_str!("../../../vectors/golden.json");

    fn golden() -> serde_json::Value {
        serde_json::from_str(GOLDEN).expect("golden.json valid")
    }

    /// 黄金向量参数化：所有测试期望值从 vectors/golden.json 读取，杜绝双份维护漂移
    #[test]
    fn all_golden_vectors_match() {
        let g = golden();
        let get = |k: &str| {
            g.get(k)
                .and_then(|v| v.as_str())
                .expect("golden key")
                .to_string()
        };

        assert_eq!(
            get("web_1"),
            signature_web_params(
                &json!({"appid":1001,"clientver":11430,"mid":"x","dfid":"-","uuid":"-","clienttime":1700000000}),
                None
            )
        );
        assert_eq!(
            get("android_1"),
            signature_android_params(
                &json!({"appid":1001,"clientver":11430,"mid":"abc","dfid":"-","clienttime":1700000000,"hash":"2B9F770516C05517A2EDD07AE0E39743"}),
                None,
                false
            )
        );
        assert_eq!(
            get("register_1"),
            signature_register_params(&json!({"b":"2","a":"1","c":"3"}))
        );
        assert_eq!(
            get("signkey_1"),
            sign_key(
                "2B9F770516C05517A2EDD07AE0E39743",
                "mid_value",
                "12345",
                1001,
                false
            )
        );
        assert_eq!(get("signparamskey_1"), sign_params_key(1700000000, false));
        assert_eq!(
            get("signParams_1"),
            sign_params(&json!({"a":"1","b":"2"}), None)
        );
        assert_eq!(
            get("signParams_2"),
            sign_params(&json!({"hash":"ABC","mid":"m"}), Some("BODY"))
        );
        assert_eq!(get("signCloudKey_1"), sign_cloud_key("ABC123", "2"));
        assert_eq!(
            get("concept_1"),
            signature_concept_android_params(&json!({"a":1,"b":"x"}), Some("BODY"))
        );
        assert_eq!(
            get("mid_1"),
            crate::calculate_mid("0f607264fc6318a92b9e13c65db7cd3c")
        );
        assert_eq!(get("md5_cn"), crate::aes::md5_hex("周杰伦".as_bytes()));
        assert_eq!(
            get("aes_enc_hex"),
            crate::aes::aes_cbc_encrypt_hex(get("aes_plain").as_bytes(), get("aes_key").as_str())
                .expect("aes")
        );
    }
}
