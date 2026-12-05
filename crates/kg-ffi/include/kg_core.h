/*
 * kg-core C ABI — 稳定跨语言接口
 *
 * 设计原则：协议算法只有 Rust 一份实现，各语言（Go / Python / Swift / Kotlin / Node）
 * 通过本头文件绑定调用，不重写协议逻辑。
 *
 * 内存约定：
 *   - 所有返回的 char* 均为 UTF-8，调用方必须用 kg_string_free() 释放
 *   - kg_result.value 为结果字符串（成功时非空），kg_result.error.message 为错误信息
 *   - 调用方不需要释放 kg_result 结构本身（栈/内联值传递）
 */
#ifndef KG_CORE_H
#define KG_CORE_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* 错误码 */
#define KG_OK              0
#define KG_ERR_NULL_ARG   -1
#define KG_ERR_INVALID_JSON -2
#define KG_ERR_CRYPTO     -3
#define KG_ERR_PANIC      -4

typedef struct kg_error {
    int32_t code;
    char*   message;   /* 调用方需 kg_string_free */
} kg_error;

typedef struct kg_result {
    char*    value;    /* 成功时的结果字符串（需 kg_string_free） */
    kg_error error;
} kg_result;

/* ---- 内存 ---- */
void kg_string_free(char* s);

/* ---- 基础摘要 ---- */
char* kg_md5_hex(const char* input);
char* kg_sha1_hex(const char* input);
char* kg_calculate_mid(const char* input);   /* md5(input) → 十进制大整数 */
char* kg_version(void);

/* ---- 签名算法（对应上游 util/helper.js）---- */
/* Web 签名：params_json 为 JSON 对象串；body_json 可为 NULL */
char* kg_signature_web(const char* params_json, const char* body_json);

/* Android 签名；lite != 0 表示概念版(lite) */
char* kg_signature_android(const char* params_json, const char* body_json, int32_t lite);

/* 设备注册签名（值排序） */
char* kg_signature_register(const char* params_json);

/* signKey(hash, mid, userid, appid) */
char* kg_sign_key(const char* hash, const char* mid, const char* userid, int32_t appid, int32_t lite);

/* signParamsKey(appid + salt + clientver + clienttime_ms) */
char* kg_sign_params_key(double clienttime_ms, int32_t lite);

/* ---- 风控指纹 ---- */
/* 生成行为指纹 sid/edt，返回 JSON: {"edt":"...","sid":"..."} */
kg_result kg_generate_simulate(const char* mid, const char* userid,
                                const char* dfid, const char* webgl_hash);

/* ---- 加密 ---- */
/* RSA 加密（上游 rsaRawEncrypt 语义），返回 hex */
kg_result kg_rsa_encrypt(const char* plaintext, int32_t lite);

/* AES 会话加解密：key 派生 = md5(key_str) 前32字符作 key / 后16字符作 iv */
kg_result kg_aes_encrypt(const char* plaintext, const char* key_str);
kg_result kg_aes_decrypt(const char* cipher_hex, const char* key_str);

#ifdef __cplusplus
}
#endif

#endif /* KG_CORE_H */
