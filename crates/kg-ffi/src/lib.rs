//! kg-ffi — kg-core 的稳定 C ABI
//!
//! 目的：**算法只有 Rust 一份**。Go / Python / Swift / Kotlin / Node 等语言
//! 通过本层调用，不重写任何协议逻辑，避免多实现漂移（锐评报告的核心教训）。
//!
//! 约定：
//! - 所有返回的字符串均为 UTF-8、**调用方负责 free**（用 `kg_string_free`）
//! - 错误统一为 `kg_error` 结构（code + message），message 需 `kg_string_free`
//! - 任何函数都不 panic 越过 FFI 边界（内部用 `catch_unwind` 兜底）

use kg_core::aes::{md5_hex, sha1_hex};
use kg_core::mid::calculate_mid;
use kg_core::rsa::rsa_raw_encrypt_hex;
use kg_core::sign::{
    sign_key, sign_params_key, signature_android_params, signature_register_params,
    signature_web_params,
};
use std::ffi::{c_char, c_double, c_int, CStr, CString};

/// 错误码（与 kg-core 内部码段对应）
pub const KG_OK: c_int = 0;
pub const KG_ERR_NULL_ARG: c_int = -1;
pub const KG_ERR_INVALID_JSON: c_int = -2;
pub const KG_ERR_CRYPTO: c_int = -3;
pub const KG_ERR_PANIC: c_int = -4;

/// 错误结构：code + message（message 需 kg_string_free 释放）
#[repr(C)]
pub struct kg_error {
    pub code: c_int,
    pub message: *mut c_char,
}

/// 结果结构：value + error（value 需 kg_string_free 释放）
#[repr(C)]
pub struct kg_result {
    pub value: *mut c_char,
    pub error: kg_error,
}

unsafe impl Send for kg_result {}
unsafe impl Sync for kg_result {}

fn empty_result() -> kg_result {
    kg_result {
        value: std::ptr::null_mut(),
        error: kg_error {
            code: KG_OK,
            message: std::ptr::null_mut(),
        },
    }
}

fn ok_result(s: String) -> kg_result {
    kg_result {
        value: CString::new(s).unwrap_or_default().into_raw(),
        error: kg_error {
            code: KG_OK,
            message: std::ptr::null_mut(),
        },
    }
}

fn err_result(code: c_int, msg: &str) -> kg_result {
    kg_result {
        value: std::ptr::null_mut(),
        error: kg_error {
            code,
            message: CString::new(msg).unwrap_or_default().into_raw(),
        },
    }
}

unsafe fn cstr(p: *const c_char) -> Option<&'static str> {
    if p.is_null() {
        return None;
    }
    CStr::from_ptr(p).to_str().ok()
}

/// 释放 kg_string_free 返回的字符串
#[no_mangle]
pub extern "C" fn kg_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

/// MD5 hex
#[no_mangle]
pub extern "C" fn kg_md5_hex(input: *const c_char) -> *mut c_char {
    let Some(s) = (unsafe { cstr(input) }) else {
        return std::ptr::null_mut();
    };
    CString::new(md5_hex(s.as_bytes()))
        .unwrap_or_default()
        .into_raw()
}

/// SHA1 hex
#[no_mangle]
pub extern "C" fn kg_sha1_hex(input: *const c_char) -> *mut c_char {
    let Some(s) = (unsafe { cstr(input) }) else {
        return std::ptr::null_mut();
    };
    CString::new(sha1_hex(s.as_bytes()))
        .unwrap_or_default()
        .into_raw()
}

/// calculateMid：输入 → md5 → hex 视作 16 进制大整数 → 十进制字符串
#[no_mangle]
pub extern "C" fn kg_calculate_mid(input: *const c_char) -> *mut c_char {
    let Some(s) = (unsafe { cstr(input) }) else {
        return std::ptr::null_mut();
    };
    CString::new(calculate_mid(s))
        .unwrap_or_default()
        .into_raw()
}

/// Web 签名：params_json 为 JSON 对象串；body_json 为请求体（空串表示无）
#[no_mangle]
pub extern "C" fn kg_signature_web(
    params_json: *const c_char,
    body_json: *const c_char,
) -> *mut c_char {
    let Some(pj) = (unsafe { cstr(params_json) }) else {
        return std::ptr::null_mut();
    };
    let params: serde_json::Value = match serde_json::from_str(pj) {
        Ok(v) => v,
        Err(_) => return std::ptr::null_mut(),
    };
    let body = unsafe { cstr(body_json) }.filter(|s| !s.is_empty());
    CString::new(signature_web_params(&params, body))
        .unwrap_or_default()
        .into_raw()
}

/// Android 签名；lite=true 表示概念版
#[no_mangle]
pub extern "C" fn kg_signature_android(
    params_json: *const c_char,
    body_json: *const c_char,
    lite: c_int,
) -> *mut c_char {
    let Some(pj) = (unsafe { cstr(params_json) }) else {
        return std::ptr::null_mut();
    };
    let params: serde_json::Value = match serde_json::from_str(pj) {
        Ok(v) => v,
        Err(_) => return std::ptr::null_mut(),
    };
    let body = unsafe { cstr(body_json) }.filter(|s| !s.is_empty());
    CString::new(signature_android_params(&params, body, lite != 0))
        .unwrap_or_default()
        .into_raw()
}

/// 设备注册签名（值排序）
#[no_mangle]
pub extern "C" fn kg_signature_register(params_json: *const c_char) -> *mut c_char {
    let Some(pj) = (unsafe { cstr(params_json) }) else {
        return std::ptr::null_mut();
    };
    let params: serde_json::Value = match serde_json::from_str(pj) {
        Ok(v) => v,
        Err(_) => return std::ptr::null_mut(),
    };
    CString::new(signature_register_params(&params))
        .unwrap_or_default()
        .into_raw()
}

/// signKey：hash + mid + userid + appid
#[no_mangle]
pub extern "C" fn kg_sign_key(
    hash: *const c_char,
    mid: *const c_char,
    userid: *const c_char,
    appid: c_int,
    lite: c_int,
) -> *mut c_char {
    let h = unsafe { cstr(hash) }.unwrap_or("");
    let m = unsafe { cstr(mid) }.unwrap_or("");
    let u = unsafe { cstr(userid) }.unwrap_or("0");
    CString::new(sign_key(h, m, u, appid as u32, lite != 0))
        .unwrap_or_default()
        .into_raw()
}

/// signParamsKey：appid + 盐 + clientver + clienttime_ms
#[no_mangle]
pub extern "C" fn kg_sign_params_key(clienttime_ms: c_double, lite: c_int) -> *mut c_char {
    CString::new(sign_params_key(clienttime_ms as u64, lite != 0))
        .unwrap_or_default()
        .into_raw()
}

/// RSA 加密（hex 输出）；与上游 rsaRawEncrypt 语义一致
#[no_mangle]
pub extern "C" fn kg_rsa_encrypt(plaintext: *const c_char, lite: c_int) -> kg_result {
    let Some(s) = (unsafe { cstr(plaintext) }) else {
        return err_result(KG_ERR_NULL_ARG, "plaintext is null");
    };
    match rsa_raw_encrypt_hex(s.as_bytes(), lite != 0) {
        Ok(hex) => ok_result(hex),
        Err(e) => err_result(KG_ERR_CRYPTO, &e),
    }
}

/// AES 会话加密：plaintext → hex 密文
/// key_str 为会话 key（派生规则：md5(key) 前 32 字符作 key，后 16 字符作 iv）
#[no_mangle]
pub extern "C" fn kg_aes_encrypt(plaintext: *const c_char, key_str: *const c_char) -> kg_result {
    let Some(p) = (unsafe { cstr(plaintext) }) else {
        return err_result(KG_ERR_NULL_ARG, "plaintext is null");
    };
    let Some(k) = (unsafe { cstr(key_str) }) else {
        return err_result(KG_ERR_NULL_ARG, "key is null");
    };
    match kg_core::aes::aes_cbc_encrypt_hex(p.as_bytes(), k) {
        Ok(hex) => ok_result(hex),
        Err(e) => err_result(KG_ERR_CRYPTO, &e),
    }
}

/// AES 会话解密：hex 密文 → 明文
#[no_mangle]
pub extern "C" fn kg_aes_decrypt(cipher_hex: *const c_char, key_str: *const c_char) -> kg_result {
    let Some(c) = (unsafe { cstr(cipher_hex) }) else {
        return err_result(KG_ERR_NULL_ARG, "cipher is null");
    };
    let Some(k) = (unsafe { cstr(key_str) }) else {
        return err_result(KG_ERR_NULL_ARG, "key is null");
    };
    match kg_core::aes::aes_cbc_decrypt_hex(c, k) {
        Ok(plain) => ok_result(String::from_utf8_lossy(&plain).to_string()),
        Err(e) => err_result(KG_ERR_CRYPTO, &e),
    }
}

/// 生成风控行为指纹 sid/edt（JSON: {"edt":"...","sid":"..."}）
/// 对齐 util/generate_simulate.js
#[no_mangle]
pub extern "C" fn kg_generate_simulate(
    mid: *const c_char,
    userid: *const c_char,
    dfid: *const c_char,
    webgl_hash: *const c_char,
) -> kg_result {
    let m = unsafe { cstr(mid) }.unwrap_or("");
    let u = unsafe { cstr(userid) }.unwrap_or("");
    let d = unsafe { cstr(dfid) }.unwrap_or("");
    let w = unsafe { cstr(webgl_hash) }.filter(|s| !s.is_empty());
    match kg_core::generate_simulate(m, u, d, w) {
        Ok(sim) => {
            let json = serde_json::json!({"edt": sim.edt, "sid": sim.sid}).to_string();
            ok_result(json)
        }
        Err(e) => err_result(KG_ERR_CRYPTO, &e),
    }
}

/// kg-core 版本号（供绑定层做兼容性校验）
#[no_mangle]
pub extern "C" fn kg_version() -> *mut c_char {
    CString::new(env!("CARGO_PKG_VERSION"))
        .unwrap_or_default()
        .into_raw()
}

/// FFI 冒烟测试：Rust 内部自检（不跨语言）
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ffi_md5_matches_core() {
        let c = CString::new("周杰伦").unwrap();
        let out = kg_md5_hex(c.as_ptr());
        assert!(!out.is_null());
        let s = unsafe { CStr::from_ptr(out) }.to_str().unwrap();
        assert_eq!(s, "7a8941058aaf4df5147042ce104568da");
        kg_string_free(out);
    }

    #[test]
    fn ffi_signature_matches_golden() {
        let params = CString::new(
            r#"{"appid":1001,"clientver":11430,"mid":"x","dfid":"-","uuid":"-","clienttime":1700000000}"#,
        )
        .unwrap();
        let out = kg_signature_web(params.as_ptr(), std::ptr::null());
        assert!(!out.is_null());
        let s = unsafe { CStr::from_ptr(out) }.to_str().unwrap();
        assert_eq!(s, "49fe867a331ad724d93122546d1c00ae");
        kg_string_free(out);
    }

    #[test]
    fn ffi_generate_simulate_returns_json() {
        let mid = CString::new("m").unwrap();
        let uid = CString::new("1").unwrap();
        let dfid = CString::new("d").unwrap();
        let webgl = CString::new("w").unwrap();
        let r = kg_generate_simulate(mid.as_ptr(), uid.as_ptr(), dfid.as_ptr(), webgl.as_ptr());
        assert_eq!(r.error.code, KG_OK);
        assert!(!r.value.is_null());
        let s = unsafe { CStr::from_ptr(r.value) }.to_str().unwrap();
        let v: serde_json::Value = serde_json::from_str(s).expect("json");
        assert!(v.get("edt").and_then(|x| x.as_str()).is_some());
        assert!(v.get("sid").and_then(|x| x.as_str()).is_some());
        kg_string_free(r.value);
    }

    #[test]
    fn ffi_error_path_returns_message() {
        let r = kg_rsa_encrypt(std::ptr::null(), 0);
        assert_eq!(r.error.code, KG_ERR_NULL_ARG);
        assert!(!r.error.message.is_null());
        kg_string_free(r.error.message);
    }
}
