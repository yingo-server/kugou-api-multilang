//! 真实端到端验证（需要网络 + 有效凭证）
//!
//! 凭证来源：`.env.credential`（KUGOU_TOKEN / KUGOU_USERID / KUGOU_VIP_TYPE / KUGOU_VIP_TOKEN / KUGOU_T1）
//! 运行：`cargo test -p kg-sdk --features live --test live -- --ignored --nocapture`
//!
//! 注意：会真实请求酷狗网关，请控制频率（RPM ≤ 100，单端点单次）。

use kg_core::models::Credential;
use kg_core::request::CookieJar;
use kg_sdk::KgClient;
use std::collections::BTreeMap;

/// 风控/环境受限错误 → 打印说明并跳过（不作为测试失败）
/// GitHub Actions 出口 IP 信誉低，带登录态请求常触发 20028，属环境限制非代码缺陷
fn skip_if_risk_controlled<T>(result: Result<T, kg_sdk::KgError>) -> Option<T> {
    match result {
        Ok(v) => Some(v),
        // 20000~39999 均为官方业务错误码（风控/限频/登录态），属服务端/环境拒绝，非实现缺陷
        Err(e) if (20000..40000).contains(&e.code) => {
            println!(
                "SKIP: 服务端拒绝 (code={}) — CI 出口 IP 环境限制: {}",
                e.code, e.message
            );
            None
        }
        Err(e) => panic!("真实错误: {e}"),
    }
}

fn load_credential() -> Option<Credential> {
    // 优先环境变量（CI 注入），其次本地 .env.credential 文件（git 已忽略）
    let map: BTreeMap<String, String> = std::env::vars()
        .filter(|(k, _)| k.starts_with("KUGOU_"))
        .collect();
    let map = if map.contains_key("KUGOU_TOKEN") {
        map
    } else {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.env.credential");
        let text = std::fs::read_to_string(path).ok()?;
        text.lines()
            .filter_map(|l| l.split_once('='))
            .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
            .collect()
    };
    let token = map.get("KUGOU_TOKEN")?.clone();
    if token.is_empty() {
        return None;
    }
    Some(Credential {
        token,
        userid: map.get("KUGOU_USERID").cloned().unwrap_or_default(),
        vip_type: map
            .get("KUGOU_VIP_TYPE")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
        vip_token: map.get("KUGOU_VIP_TOKEN").cloned().unwrap_or_default(),
        t1: map.get("KUGOU_T1").cloned().unwrap_or_default(),
        dfid: String::new(),
        mid: String::new(),
        guid: String::new(),
    })
}

/// 游客搜索：验证 wire path 修复（P0-1：应为 /v2/search/song）与统一字段映射
#[test]
#[ignore = "需要网络"]
fn live_search_songs() {
    let jar = CookieJar::new_device();
    let transport = kg_transport::reqwest_impl::ReqwestTransport;
    let client = KgClient::new(jar, &transport);

    let resp = client
        .search_songs("周杰伦", 1, 5)
        .expect("search should succeed");
    assert_eq!(resp.code, 0);
    let songs = resp.data.expect("data");
    assert!(!songs.is_empty(), "应有搜索结果");
    let s = &songs[0];
    println!("song: id={} name={} hash={}", s.id, s.name, s.hash);
    println!("  singers: {:?}", s.singers);
    println!("  album: {:?}", s.album);
    println!("  duration_ms: {}", s.duration_ms);
    println!("  qualities: {:?}", s.qualities);
    assert!(!s.name.is_empty(), "歌名不应为空");
    assert!(!s.hash.is_empty(), "hash 不应为空");
    assert!(s.duration_ms > 0, "时长应为毫秒且 > 0（P1-3 修复验证）");
    assert!(!s.singers.is_empty(), "歌手不应为空（P1-4 修复验证）");
}

/// 带真实凭证的搜索：验证凭证注入 + VIP 视角数据
#[test]
#[ignore = "需要网络与有效凭证"]
fn live_search_with_credential() {
    let cred = load_credential().expect("需 .env.credential");
    let mut jar = CookieJar::new_device();
    jar.set_credential(cred);
    let transport = kg_transport::reqwest_impl::ReqwestTransport;
    let client = KgClient::new(jar, &transport);

    let resp = match skip_if_risk_controlled(client.search_songs("晴天", 1, 3)) {
        Some(r) => r,
        None => return,
    };
    assert_eq!(resp.code, 0);
    let songs = resp.data.expect("data");
    assert!(!songs.is_empty());
    println!("带凭证搜索: {} 首，首曲 {}", songs.len(), songs[0].name);
    let has_lossless = songs.iter().any(|s| {
        s.qualities
            .iter()
            .any(|q| q.tier == kg_core::models::QualityTier::Lossless)
    });
    println!("  含无损音质条目: {}", has_lossless);
}

/// 歌词两步链路（实测通过的链路，回归验证）
#[test]
#[ignore = "需要网络"]
fn live_lyric_two_step() {
    let jar = CookieJar::new_device();
    let transport = kg_transport::reqwest_impl::ReqwestTransport;
    let client = KgClient::new(jar, &transport);

    let cands = client
        .lyric_search("2B9F770516C05517A2EDD07AE0E39743", "晴天", 250000, 0)
        .expect("lyric_search");
    let first = cands
        .data
        .and_then(|d| d.first().cloned())
        .expect("应有候选歌词");
    println!(
        "lyric candidate: id={} accesskey={}",
        first.id, first.accesskey
    );

    let lyric = client
        .lyric_get(&first.id, &first.accesskey, "lrc", true)
        .expect("lyric_get");
    let l = lyric.data.expect("lyric data");
    assert!(!l.content.is_empty(), "歌词内容不应为空");
    println!(
        "歌词前 80 字: {}",
        l.content.chars().take(80).collect::<String>()
    );
}

/// 登录刷新（验证凭证链路与明文解析）
#[test]
#[ignore = "需要网络与有效凭证"]
fn live_login_token_refresh() {
    let cred = load_credential().expect("需 .env.credential");
    let jar = CookieJar::new_device();
    let transport = kg_transport::reqwest_impl::ReqwestTransport;
    let client = KgClient::new(jar, &transport);

    let resp = match skip_if_risk_controlled(client.login_token(&cred.token, &cred.userid)) {
        Some(r) => r,
        None => return,
    };
    assert_eq!(resp.code, 0);
    let c = resp.data.expect("credential");
    assert!(!c.token.is_empty(), "应返回 token");
    assert!(!c.userid.is_empty(), "应返回 userid");
    println!(
        "刷新成功: userid={} vip_type={} token_len={}",
        c.userid,
        c.vip_type,
        c.token.len()
    );
}
