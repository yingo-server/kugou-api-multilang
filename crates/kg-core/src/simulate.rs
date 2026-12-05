//! 风控行为指纹生成 — sid / edt
//!
//! 对照上游 util/generate_simulate.js（351 行）：
//! 明文 `mid=..;userid=..;dfid=..;webgl=..;webdriver=0;ts=..;data=..`
//! → AES-128-CBC(key=md5(random16)[:16], iv="kugousecurity123") → EDT(Base64)
//! → RSA-OAEP(SHA-256) 加密 AES key → SID(Base64)
//!
//! data 字段是行为事件序列（鼠标贝塞尔轨迹 + 滚动 + 窗口事件 + 哨兵记录）。

use crate::aes::md5_hex;
use rand::Rng;
use serde::{Deserialize, Serialize};

/// 固定 IV（与浏览器端 WASM 硬编码一致）
pub const SIMULATE_IV: &str = "kugousecurity123";

/// 酷狗服务器 RSA-2048 公钥（SPKI/PEM），用于 RSA-OAEP SHA-256 加密 AES key
pub const SIMULATE_PUBLIC_KEY_PEM: &str = "-----BEGIN PUBLIC KEY-----\nMIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAoW2+Ylo8ALePSQTP0xBF\nlFmEOHvBD9tS+s7DBlfKEu3RzzvZTaX1JtYbX4+AVUqj6ARz8IM+CKByqGFvbHN/\nW64XxNI+q7z36ajCL3VTJ2W5G9MCJitc6oGbire4NQfhaEq0nC+hxBWQvCbIFflA\n2ItrLUbSU7z1bHA/a+jlQm4OWvY+IKnTryOJTPuT1yNOVjbJ8wBLKy2DgQr9pPqW\nPmEQtGpR5IM9V8Kao6PaSdKYOWGbX3i2+RzIKhvZUxxtJwdVbqPlDPlW9h4/xIBc\n56Lgvr4aIl8nFtwbj4UJVUTFuGrs0tY9H/tXvZ22dUCKuGxW/gW7ZF+gXz6vHtYa\nrQIDAQAB\n-----END PUBLIC KEY-----";

/// 生成的指纹
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Simulate {
    /// AES-128-CBC 加密后的行为数据（Base64）
    pub edt: String,
    /// RSA-OAEP 加密后的 AES key（Base64）
    pub sid: String,
}

/// [min, max] 闭区间随机整数（对齐 JS ri()）
fn ri(rng: &mut impl Rng, min: i64, max: i64) -> i64 {
    if max <= min {
        return min;
    }
    rng.gen_range(min..=max)
}

fn f3(t: i64, i: i64, x: i64, y: i64) -> String {
    format!("3,{t},{i},{x},{y}")
}
fn f5(t: i64, i: i64) -> String {
    format!("5,{t},{i}")
}
fn f6(t: i64, i: i64, x: i64, y: i64) -> String {
    format!("6,{t},{i},{x},{y}")
}
fn fs3(sentinel: i64, i: i64, x: i64, y: i64) -> String {
    format!("3,{sentinel},{i},{x},{y}")
}
fn fs5(sentinel: i64, i: i64) -> String {
    format!("5,{sentinel},{i}")
}
fn fs6(sentinel: i64, i: i64, x: i64, y: i64) -> String {
    format!("6,{sentinel},{i},{x},{y}")
}

/// 三阶贝塞尔鼠标轨迹（对齐 JS bezierPath）
fn bezier_path(rng: &mut impl Rng, sx: f64, sy: f64, ex: f64, ey: f64, n: i64) -> Vec<(f64, f64)> {
    let c1x = sx + (ex - sx) * 0.3 + ri(rng, -80, 80) as f64;
    let c1y = sy + (ey - sy) * 0.2 + ri(rng, -60, 60) as f64;
    let c2x = sx + (ex - sx) * 0.7 + ri(rng, -60, 60) as f64;
    let c2y = sy + (ey - sy) * 0.8 + ri(rng, -40, 40) as f64;

    let mut pts = Vec::with_capacity((n + 1) as usize);
    for i in 0..=n {
        let t = i as f64 / n as f64;
        let u = 1.0 - t;
        let x = u * u * u * sx + 3.0 * u * u * t * c1x + 3.0 * u * t * t * c2x + t * t * t * ex;
        let y = u * u * u * sy + 3.0 * u * u * t * c1y + 3.0 * u * t * t * c2y + t * t * t * ey;
        let jitter = (3.0 - t * 2.5).max(0.5);
        let jx = (rng.gen::<f64>() - 0.5) * jitter;
        let jy = (rng.gen::<f64>() - 0.5) * jitter;
        pts.push((x + jx, y + jy));
    }
    pts
}

/// 生成 EDT 的 data 字段（行为事件序列）
fn generate_edt_data(
    rng: &mut impl Rng,
    sentinel: i64,
    start_x: i64,
    start_y: i64,
    end_x: i64,
    end_y: i64,
    mouse_points: i64,
) -> String {
    let mut entries: Vec<String> = Vec::new();
    let mut ts: i64 = 0;
    let mut ei: i64 = 0;

    // 初始化：两个 type-5 零事件
    entries.push(f5(0, 0));
    entries.push(fs5(sentinel, 0));
    entries.push(f5(0, 0));
    entries.push(fs5(sentinel, 0));

    // 窗口事件（type 6）
    ts += ri(rng, 5, 20);
    entries.push(f6(ts, ei, 750, 500));
    entries.push(fs6(sentinel, ei, 750, 500));
    ei += 1;

    // 滚动事件（type 5）× 3
    for _ in 0..3 {
        ts += ri(rng, 80, 600);
        entries.push(f5(ts, ei));
        entries.push(fs5(sentinel, ei));
        ei += 1;
    }

    // 鼠标轨迹（type 3）
    let path = bezier_path(
        rng,
        start_x as f64,
        start_y as f64,
        end_x as f64,
        end_y as f64,
        mouse_points,
    );
    let mut si: i64 = 0;
    for (i, (x, y)) in path.iter().enumerate() {
        ts += ri(rng, 8, 50);
        let rx = x.round() as i64;
        let ry = y.round() as i64;
        entries.push(f3(ts, si, rx, ry));
        entries.push(fs3(sentinel, si, rx, ry));

        if i > 0 && i % 12 == 0 {
            ts += ri(rng, 20, 60);
            entries.push(f5(ts, ei));
            entries.push(fs5(sentinel, ei));
            ei += 1;
        }
        si = (si + 1) % 2;
    }

    // 结束事件
    ts += ri(rng, 5, 30);
    entries.push(f3(ts, 1, end_x + ri(rng, -5, 5), end_y + ri(rng, -5, 5)));
    entries.push(fs3(sentinel, 1, end_x, end_y));

    entries.join(":")
}

/// 生成随机 16 位小写字母数字串（对齐 util.js randomString）
fn random_string16(rng: &mut impl Rng) -> String {
    const SET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    (0..16)
        .map(|_| SET[rng.gen_range(0..SET.len())] as char)
        .collect()
}

/// 生成 sid / edt 行为指纹
///
/// - `mid` / `userid` / `dfid`：设备与用户标识
/// - `webgl_hash`：WebGL 指纹哈希（可选，缺省用随机 uint64）
pub fn generate_simulate(
    mid: &str,
    userid: &str,
    dfid: &str,
    webgl_hash: Option<&str>,
) -> Result<Simulate, String> {
    let mut rng = rand::thread_rng();

    // 哨兵值：每次调用重新生成
    let sentinel = 0xffff_ffff - ri(&mut rng, 0, 19);

    // AES-128 key：md5(random16) 前 16 字符
    let key = md5_hex(random_string16(&mut rng).as_bytes())[..16].to_string();

    // 鼠标轨迹参数随机化
    let points = ri(&mut rng, 30, 60);
    let start_x = ri(&mut rng, 200, 600);
    let start_y = ri(&mut rng, 200, 500);
    let end_x = ri(&mut rng, 500, 700);
    let end_y = ri(&mut rng, 80, 150);

    let webgl = match webgl_hash {
        Some(h) if !h.is_empty() => h.to_string(),
        _ => {
            // 无 WebGL 环境时用随机 uint64 模拟（对齐 util.js generateWebGLHash 的 Node 分支）
            let hi = rng.gen::<u32>() as u64;
            let lo = rng.gen::<u32>() as u64;
            (hi << 32 | lo).to_string()
        }
    };

    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let data = generate_edt_data(&mut rng, sentinel, start_x, start_y, end_x, end_y, points);
    let plaintext = format!(
        "mid={};userid={};dfid={};webgl={};webdriver=0;ts={};data={}",
        if mid.is_empty() { "0" } else { mid },
        if userid.is_empty() { "0" } else { userid },
        if dfid.is_empty() { "0" } else { dfid },
        webgl,
        ts,
        data
    );

    // 第 1 步：AES-128-CBC(key=16 字符 ASCII, iv="kugousecurity123") → EDT(Base64)
    let edt = crate::aes::aes_cbc_encrypt_base64(
        plaintext.as_bytes(),
        key.as_bytes(),
        SIMULATE_IV.as_bytes(),
    )
    .map_err(|e| format!("aes encrypt failed: {e}"))?;

    // 第 2 步：RSA-OAEP(SHA-256) 加密 AES key → SID(Base64)
    let sid = crate::rsa::rsa_oaep_sha256_base64(key.as_bytes(), SIMULATE_PUBLIC_KEY_PEM)
        .map_err(|e| format!("rsa oaep failed: {e}"))?;

    Ok(Simulate { edt, sid })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulate_shape_is_valid() {
        let s = generate_simulate("mid1", "123", "dfid1", Some("webglhash")).unwrap();
        assert!(!s.edt.is_empty());
        assert!(!s.sid.is_empty());
        // SID 是 RSA-2048 密文 → Base64 长度固定 344
        assert_eq!(s.sid.len(), 344, "sid: {}", s.sid);
        assert!(s.edt.len() > 100);
    }

    #[test]
    fn event_sequence_format() {
        let mut rng = rand::thread_rng();
        let d = generate_edt_data(&mut rng, 12345, 200, 200, 500, 100, 30);
        assert!(d.contains(':'));
        assert!(d.starts_with("5,0,0:"));
        assert!(d.contains("6,"));
        assert!(d.contains("3,"));
    }
}
