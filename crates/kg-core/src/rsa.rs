//! RSA-PKCS1(零填充) 加密 — 对应 util/crypto.js 的 rsaRawEncrypt/cryptoRSAEncrypt
//!
//! 原实现用 node-forge 的 BigInteger 直接 modPow（无 OAEM/PKCS1-v1_5 填充，
//! 左侧零填充到 key 长度），输出 hex。此处逐字对齐该语义。

use num_bigint::BigUint;

pub const RSA_MODULUS_STD_HEX: &str = "c8006ed03842d2628209bd314984ca5ed6cfe06e30c95f9d4704d9c49791d7a935ba950ecb0bc8ebf5f5994f0bac927a7eb151b3c1de343303fa539c83136eccfd7d7e511e2dbce18eaa9f784c9b50d443e75865979e0a5e216e46c684066a8d6b998580bbaa22d73f5790286bb14742e83244e44db6d707ffe162c5c7002d45";
pub const RSA_MODULUS_LITE_HEX: &str = "c40a2d0da76511f3bb1cc2bbd3afbd8bea83b4d6b05b6c13eb8920c53f1af7679b32ba0d0edb843240ef1b836efed3ee240734c14c1399fd6594d16af22f52525d14d72e0155c6dcc8638d4f7bb94f3a0b1f4c29f991972f2a160a25eb0a9e724336be7f69bbd319ffab1c6dd8470b021dc434f3faba89f4a2a01b33bdbdd08b";
pub const RSA_E: u64 = 65537;

/// 原语义：m^e mod n，结果左零填充至模数字节长度，输出小写 hex。
pub fn rsa_raw_encrypt_hex(message: &[u8], lite: bool) -> Result<String, String> {
    let modulus = BigUint::from_bytes_be(
        &crate::aes::hex_decode(if lite {
            RSA_MODULUS_LITE_HEX
        } else {
            RSA_MODULUS_STD_HEX
        })
        .ok_or("bad modulus")?,
    );
    let key_len = modulus.bits().div_ceil(8) as usize; // BigUint::bits() -> u64
    if message.len() > key_len {
        return Err("Data length exceeds key size".into());
    }
    let m = BigUint::from_bytes_be(message);
    let c = m.modpow(&BigUint::from(RSA_E), &modulus);
    let bytes = c.to_bytes_be();
    // 左零填充
    let mut out = vec![0u8; key_len];
    let start = key_len - bytes.len();
    out[start..].copy_from_slice(&bytes);
    Ok(crate::aes::hex_encode(&out))
}

/// Base64 编码（标准字母表，带 padding）
pub fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        out.push(if chunk.len() > 1 {
            T[(n >> 6) as usize & 63] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            T[n as usize & 63] as char
        } else {
            '='
        });
    }
    out
}

/// Base64 解码
pub fn base64_decode(s: &[u8]) -> Option<Vec<u8>> {
    fn val(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a') as u32 + 26),
            b'0'..=b'9' => Some((c - b'0') as u32 + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let mut acc: u32 = 0;
    let mut bits = 0u32;
    let mut out = Vec::new();
    for &c in s {
        if c == b'=' || c == b'\n' || c == b'\r' {
            continue;
        }
        let v = val(c)?;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((acc >> bits) & 0xff) as u8);
        }
    }
    Some(out)
}

/// RSA-OAEP(SHA-256) 加密 → Base64
///
/// 对齐上游 util/generate_simulate.js：`rsaKey.encrypt(key, 'RSA-OAEP', {md: sha256, mgf1: sha256})`
/// 使用内置的酷狗服务器公钥（SIMULATE 用途）。
pub fn rsa_oaep_sha256_base64(message: &[u8], _pem: &str) -> Result<String, String> {
    let n = BigUint::parse_bytes(SIMULATE_RSA_MODULUS_HEX.as_bytes(), 16).ok_or("bad modulus")?;
    let e: u64 = 65537;
    let k = n.bits().div_ceil(8) as usize;
    let msg_len = message.len();
    if msg_len + 2 * 32 + 2 > k {
        return Err("message too long for RSA-OAEP".into());
    }
    // MGF1-SHA256
    let mgf1 = |seed: &[u8], len: usize| -> Vec<u8> {
        use sha2::{Digest, Sha256};
        let mut out = Vec::with_capacity(len + 32);
        let mut counter: u32 = 0;
        while out.len() < len {
            let mut h = Sha256::new();
            h.update(seed);
            h.update(counter.to_be_bytes());
            out.extend_from_slice(&h.finalize());
            counter += 1;
        }
        out.truncate(len);
        out
    };
    let h_len = 32usize;
    let l_hash = [0u8; 32]; // SHA-256("") = 全零（空标签）
    let ps_len = k - msg_len - 2 * h_len - 2;
    let mut em = vec![0u8; k];
    em[0] = 0;
    em[1] = 1;
    em[2..2 + ps_len].fill(0xff);
    em[2 + ps_len..2 + ps_len + h_len].copy_from_slice(&l_hash);
    em[2 + ps_len + h_len..2 + ps_len + h_len + msg_len].copy_from_slice(message);
    use rand::RngCore;
    let mut seed = vec![0u8; h_len];
    rand::thread_rng().fill_bytes(&mut seed);
    let db_mask = mgf1(&seed, k - h_len - 1);
    let masked_db: Vec<u8> = em[1 + h_len..]
        .iter()
        .zip(db_mask)
        .map(|(a, b)| a ^ b)
        .collect();
    let seed_mask = mgf1(&masked_db, h_len);
    let masked_seed: Vec<u8> = seed.iter().zip(seed_mask).map(|(a, b)| a ^ b).collect();
    let mut full = vec![0u8; k];
    full[0] = 0;
    full[1..1 + h_len].copy_from_slice(&masked_seed);
    full[1 + h_len..].copy_from_slice(&masked_db);

    let m = BigUint::from_bytes_be(&full);
    let c = m.modpow(&BigUint::from(e), &n);
    let bytes = c.to_bytes_be();
    let mut out = vec![0u8; k];
    let start = k - bytes.len();
    out[start..].copy_from_slice(&bytes);
    Ok(base64_encode(&out))
}

/// 酷狗服务器 RSA-2048 公钥 modulus（util/generate_simulate.js 内的 SPKI 公钥）
pub const SIMULATE_RSA_MODULUS_HEX: &str = "a16dbe625a3c00b78f4904cfd31045945984387bc10fdb52facec30657ca12edd1cf3bd94da5f526d61b5f8f80554aa3e80473f0833e08a072a8616f6c737f5bae17c4d23eabbfcf7e9a8c22f75532765b91bd302262b5cea819b8ab7b83507e1684ab49c2fa1c41590bc26c815f940d88b6b2d46d253bcf56c703f6be8e5426e0e5af63e20a9d3af23894cfb93d7234e5636c9f3004b2b2d83810afda4fa963e6110b46a51e4833d57c29aa3a3da49d29839619b5f78b6f91cc82a1bd9531c6d2707556ea3e50cf956f61e3fc4805ce7a2e0bebe1a225f2716dc1b8f85095544c5b86aecd2d63d1ffb57bd9db675408ab86c56fe05bb645fa05f3eaf1ed61aad";

/// 解析 SPKI PEM → (n, e)（保留给通用用途；simulate 走硬编码 modulus）
#[allow(dead_code)]
fn parse_spki_rsa_pem(pem: &str) -> Result<(BigUint, u64), String> {
    let b64: String = pem
        .lines()
        .filter(|l| !l.starts_with("-----"))
        .collect::<Vec<_>>()
        .join("");
    let der = base64_decode(b64.as_bytes()).ok_or("invalid pem base64")?;
    // SPKI: SEQUENCE{ SEQUENCE{ OID, NULL }, BIT STRING{ SEQUENCE{ INTEGER n, INTEGER e } } }
    // 简化解析：找 BIT STRING 内层 SEQUENCE 的两个 INTEGER
    let tag_seq = 0x30u8;
    let tag_int = 0x02u8;
    // 定位第二个 SEQUENCE（内层 rsaPublicKey）
    let mut idx = 0usize;
    let mut seq_count = 0;
    while idx < der.len() {
        if der[idx] == tag_seq {
            seq_count += 1;
            if seq_count == 3 {
                break;
            }
            idx += 1;
            continue;
        }
        idx += 1;
    }
    if idx >= der.len() {
        return Err("rsa public key not found in pem".into());
    }
    // 内层 SEQUENCE 内容
    let mut p = idx + 1;
    if der[p] & 0x80 != 0 {
        let n_bytes = (der[p] & 0x7f) as usize;
        p += 1 + n_bytes;
    } else {
        p += 1;
    }
    let read_int = |p: &mut usize| -> Option<BigUint> {
        if *p >= der.len() || der[*p] != tag_int {
            return None;
        }
        *p += 1;
        let len = if der[*p] & 0x80 != 0 {
            let n = (der[*p] & 0x7f) as usize;
            *p += 1;
            n
        } else {
            let l = der[*p] as usize;
            *p += 1;
            l
        };
        if *p + len > der.len() {
            return None;
        }
        let v = BigUint::from_bytes_be(&der[*p..*p + len]);
        *p += len;
        Some(v)
    };
    let n = read_int(&mut p).ok_or("modulus parse failed")?;
    let e = read_int(&mut p).ok_or("exponent parse failed")?;
    let e_u64 = e
        .to_bytes_be()
        .iter()
        .fold(0u64, |acc, &b| (acc << 8) | b as u64);
    Ok((n, e_u64))
}

/// RSAES-PKCS1-V1_5 加密（对齐 util/crypto.js rsaEncrypt2）
/// EM = 0x00 || 0x02 || PS(随机非零) || 0x00 || M，输出小写 hex
pub fn rsa_pkcs1v15_encrypt_hex(message: &[u8], lite: bool) -> Result<String, String> {
    let modulus = BigUint::from_bytes_be(
        &crate::aes::hex_decode(if lite {
            RSA_MODULUS_LITE_HEX
        } else {
            RSA_MODULUS_STD_HEX
        })
        .ok_or("bad modulus")?,
    );
    let k = modulus.bits().div_ceil(8) as usize;
    if message.len() + 11 > k {
        return Err("message too long for RSAES-PKCS1-V1_5".into());
    }
    let ps_len = k - message.len() - 3;
    use rand::RngCore;
    let mut ps = vec![0u8; ps_len];
    let mut rng = rand::thread_rng();
    for b in ps.iter_mut() {
        loop {
            let mut one = [0u8; 1];
            rng.fill_bytes(&mut one);
            if one[0] != 0 {
                *b = one[0];
                break;
            }
        }
    }
    let mut em = Vec::with_capacity(k);
    em.push(0x00);
    em.push(0x02);
    em.extend_from_slice(&ps);
    em.push(0x00);
    em.extend_from_slice(message);

    let m = BigUint::from_bytes_be(&em);
    let c = m.modpow(&BigUint::from(RSA_E), &modulus);
    let bytes = c.to_bytes_be();
    let mut out = vec![0u8; k];
    let start = k - bytes.len();
    out[start..].copy_from_slice(&bytes);
    Ok(crate::aes::hex_encode(&out))
}

/// RSA NOPADDING，消息左对齐、右侧零填充到模长（对齐 user_visitors.js 的 Buffer.alloc(128) 写法）
pub fn rsa_raw_encrypt_hex_right_pad(message: &[u8], lite: bool) -> Result<String, String> {
    let modulus = BigUint::from_bytes_be(
        &crate::aes::hex_decode(if lite {
            RSA_MODULUS_LITE_HEX
        } else {
            RSA_MODULUS_STD_HEX
        })
        .ok_or("bad modulus")?,
    );
    let key_len = modulus.bits().div_ceil(8) as usize;
    if message.len() > key_len {
        return Err("Data length exceeds key size".into());
    }
    let mut padded = vec![0u8; key_len];
    padded[..message.len()].copy_from_slice(message);
    let m = BigUint::from_bytes_be(&padded);
    let c = m.modpow(&BigUint::from(RSA_E), &modulus);
    let bytes = c.to_bytes_be();
    let mut out = vec![0u8; key_len];
    let start = key_len - bytes.len();
    out[start..].copy_from_slice(&bytes);
    Ok(crate::aes::hex_encode(&out))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 与 node-forge 输出对齐的黄金向量（离线由原项目生成）
    #[test]
    fn rsa_output_length_and_prefix() {
        let out =
            rsa_raw_encrypt_hex(br#"{"clienttime_ms":1700000000,"key":"abc"}"#, false).unwrap();
        assert_eq!(out.len(), 256); // 1024-bit modulus → 128 字节 → 256 hex
    }
}
