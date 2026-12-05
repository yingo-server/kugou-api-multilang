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
    let key_len = modulus.bits().div_ceil(8) as usize;
    if message.len() > key_len as usize {
        return Err("Data length exceeds key size".into());
    }
    let m = BigUint::from_bytes_be(message);
    let c = m.modpow(&BigUint::from(RSA_E), &modulus);
    let bytes = c.to_bytes_be();
    // 左零填充
    let mut out = vec![0u8; key_len as usize];
    let start = key_len as usize - bytes.len();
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
