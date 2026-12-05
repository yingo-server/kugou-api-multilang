//! calculateMid — MD5 hex 视作 16 进制大整数转十进制字符串
//! 对应 KuGouMusicApi/util/util.js 的 calculateMid。

use crate::aes::md5_hex;
use num_bigint::BigUint;

/// 对齐 util.js calculateMid：先对输入做 MD5，再把 MD5 hex 视作 16 进制大整数转十进制
pub fn calculate_mid(input: &str) -> String {
    let digest = md5_hex(input.as_bytes());
    let n = BigUint::parse_bytes(digest.as_bytes(), 16).expect("valid md5 hex");
    n.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mid_matches_oracle() {
        assert_eq!(
            calculate_mid("0f607264fc6318a92b9e13c65db7cd3c"),
            "78636283283860934464203133498772801020"
        );
        assert_eq!(
            calculate_mid("d41d8cd98f00b204e9800998ecf8427e"),
            "155177442137388262567021009751983555670"
        );
    }
}
