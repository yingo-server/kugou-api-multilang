//! MD5 / SHA1 / AES-CBC（凭证会话）原语
//!
//! 对应 KuGouMusicApi/util/crypto.js 的 cryptoMd5 / cryptoSha1 /
//! cryptoAesEncrypt / cryptoAesDecrypt。
//! key 派生规则：key = md5(key_str).hex（32字符），iv = key 末 16 字符；
//! AES-128-CBC + PKCS7，密文 hex。

use md5::{Digest, Md5};

pub fn md5_hex(data: &[u8]) -> String {
    let mut h = Md5::default();
    h.update(data);
    let out = h.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// 对象输入时先 JSON.stringify（与 JS cryptoMd5 行为一致）
pub fn md5_value(data: &serde_json::Value) -> String {
    let buf: Vec<u8> = if data.is_object() || data.is_array() {
        serde_json::to_string(data).unwrap_or_default().into_bytes()
    } else {
        data.as_str().unwrap_or_default().as_bytes().to_vec()
    };
    md5_hex(&buf)
}

pub fn sha1_hex(data: &[u8]) -> String {
    use sha1::Sha1;
    let mut h = Sha1::default();
    h.update(data);
    let out = h.finalize();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

/// 会话 AES 加密（登录凭证用）。
/// 输入明文字节 + key 字符串：真实 key = md5(key_str).hex，iv = 真实 key 末 16 字符。
/// 返回 hex 密文。
pub fn aes_cbc_encrypt_hex(plaintext: &[u8], key_str: &str) -> Result<String, String> {
    let real_key = md5_hex(key_str.as_bytes());
    let iv = &real_key[16..];
    let ct = aes_cbc(plaintext, real_key.as_bytes(), iv.as_bytes(), true)
        .map_err(|e| format!("aes encrypt: {e}"))?;
    Ok(hex_encode(&ct))
}

/// 原始 key/iv AES-128-CBC + PKCS7 加密，hex 输出。
/// 对齐 login_token.js：key/iv 为固定 hex 字符串（非 md5 派生）。
pub fn aes_cbc_encrypt_hex_raw(
    plaintext: &[u8],
    key_hex: &str,
    iv_hex: &str,
) -> Result<String, String> {
    let ct = aes_cbc(plaintext, key_hex.as_bytes(), iv_hex.as_bytes(), true)
        .map_err(|e| format!("aes encrypt: {e}"))?;
    Ok(hex_encode(&ct))
}

/// 会话 AES 解密（secu_params 用）。输入 hex 密文 + key 字符串。
pub fn aes_cbc_decrypt_hex(hex_ct: &str, key_str: &str) -> Result<Vec<u8>, String> {
    let ct = hex_decode(hex_ct).ok_or("invalid hex")?;
    let real_key = md5_hex(key_str.as_bytes());
    let iv = &real_key[16..];
    aes_cbc(&ct, real_key.as_bytes(), iv.as_bytes(), false)
}

/// AES-128-CBC + PKCS7（encrypt=true 加密 / false 解密并去填充）
fn aes_cbc(data: &[u8], key: &[u8], iv: &[u8], encrypt: bool) -> Result<Vec<u8>, String> {
    use aes::cipher::block_padding::Pkcs7;
    use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
    type Enc = cbc::Encryptor<aes::Aes256>;
    type Dec = cbc::Decryptor<aes::Aes256>;
    if encrypt {
        Ok(Enc::new_from_slices(key, iv)
            .map_err(|e| e.to_string())?
            .encrypt_padded_vec_mut::<Pkcs7>(data))
    } else {
        Dec::new_from_slices(key, iv)
            .map_err(|e| e.to_string())?
            .decrypt_padded_vec_mut::<Pkcs7>(data)
            .map_err(|e| e.to_string())
    }
}

#[allow(clippy::manual_is_multiple_of)]
pub(crate) fn hex_decode(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

pub(crate) fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// base64 解码（歌词 content 用；无外部依赖，手写标准表）
pub fn base64_decode(input: &str) -> Vec<u8> {
    const TABLE: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let mut buf: u32 = 0;
    let mut bits = 0u32;
    for c in input.bytes() {
        if c == b'=' || c.is_ascii_whitespace() {
            continue;
        }
        let v = match TABLE.iter().position(|&t| t == c) {
            Some(p) => p as u32,
            None => continue,
        };
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    out
}

/// AES-CBC 加密（显式 key/iv 字节，PKCS7），输出 Base64
/// 对齐 util/generate_simulate.js：AES-128-CBC(key=16 字符 ASCII, iv="kugousecurity123")
pub fn aes_cbc_encrypt_base64(plaintext: &[u8], key: &[u8], iv: &[u8]) -> Result<String, String> {
    let ct = aes_cbc_raw(plaintext, key, iv, true)?;
    Ok(crate::rsa::base64_encode(&ct))
}

/// AES-CBC 解密（显式 key/iv 字节），Base64 输入输出
pub fn aes_cbc_decrypt_base64(cipher_b64: &[u8], key: &[u8], iv: &[u8]) -> Result<String, String> {
    let ct = crate::rsa::base64_decode(cipher_b64).ok_or("invalid base64")?;
    let pt = aes_cbc_raw(&ct, key, iv, false)?;
    Ok(String::from_utf8_lossy(&pt).to_string())
}

/// 显式 key/iv 的 AES-CBC（key 长度决定 AES-128/192/256）
fn aes_cbc_raw(data: &[u8], key: &[u8], iv: &[u8], encrypt: bool) -> Result<Vec<u8>, String> {
    use aes::cipher::block_padding::Pkcs7;
    use aes::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
    match key.len() {
        16 => {
            type Enc = cbc::Encryptor<aes::Aes128>;
            type Dec = cbc::Decryptor<aes::Aes128>;
            if encrypt {
                Ok(Enc::new_from_slices(key, iv)
                    .map_err(|e| e.to_string())?
                    .encrypt_padded_vec_mut::<Pkcs7>(data))
            } else {
                Dec::new_from_slices(key, iv)
                    .map_err(|e| e.to_string())?
                    .decrypt_padded_vec_mut::<Pkcs7>(data)
                    .map_err(|e| e.to_string())
            }
        }
        32 => {
            type Enc = cbc::Encryptor<aes::Aes256>;
            type Dec = cbc::Decryptor<aes::Aes256>;
            if encrypt {
                Ok(Enc::new_from_slices(key, iv)
                    .map_err(|e| e.to_string())?
                    .encrypt_padded_vec_mut::<Pkcs7>(data))
            } else {
                Dec::new_from_slices(key, iv)
                    .map_err(|e| e.to_string())?
                    .decrypt_padded_vec_mut::<Pkcs7>(data)
                    .map_err(|e| e.to_string())
            }
        }
        _ => Err(format!("unsupported key length: {}", key.len())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn md5_matches_oracle() {
        assert_eq!(
            md5_hex("周杰伦".as_bytes()),
            "7a8941058aaf4df5147042ce104568da"
        );
    }

    #[test]
    fn aes_session_roundtrip() {
        let plain = br#"{"mobile":"13800000000","code":"123456"}"#;
        let ct = aes_cbc_encrypt_hex(plain, "abc123").unwrap();
        assert_eq!(
            ct,
            "9f12504f26fb76bf944092b797d2605e5d7c0b64281add20d62984cdc95964551de465cc89be5c8880a99623318116bb"
        );
        let pt = aes_cbc_decrypt_hex(&ct, "abc123").unwrap();
        assert_eq!(
            String::from_utf8(pt).unwrap(),
            String::from_utf8_lossy(plain)
        );
    }
}

/// AES-CBC 加密（显式 key/iv 字节，PKCS7），返回原始密文字节
/// 云歌单协议：key=aesKey(16 ASCII), iv=aesIv(16 ASCII)
pub fn aes_cbc_encrypt_raw(plaintext: &[u8], key: &[u8], iv: &[u8]) -> Result<Vec<u8>, String> {
    aes_cbc_raw(plaintext, key, iv, true)
}

/// AES-CBC 解密（显式 key/iv 字节，PKCS7），返回原始明文字节
pub fn aes_cbc_decrypt_raw(cipher: &[u8], key: &[u8], iv: &[u8]) -> Result<Vec<u8>, String> {
    aes_cbc_raw(cipher, key, iv, false)
}
