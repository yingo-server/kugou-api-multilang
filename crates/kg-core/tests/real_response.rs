//! 真实响应回放测试 — 用 oracle 采集的样本验证统一字段映射
//!
//! 样本来源：NodeJS 原项目（KuGouMusicApi）实测响应，2026-12-05 采集。
//! 避免 MockTransport 自造响应「自己测自己」的同义反复问题。

use kg_core::models::{Album, Song};

const SEARCH_RAW: &str = include_str!("fixtures/search_song.raw.json");
const AUDIO_DETAIL_RAW: &str = include_str!("fixtures/audio_detail.raw.json");
const ALBUM_DETAIL_RAW: &str = include_str!("fixtures/album_detail.raw.json");

#[test]
fn search_real_responsemaps_correctly() {
    let v: serde_json::Value = serde_json::from_str(SEARCH_RAW).expect("valid search fixture");
    let lists = v
        .get("data")
        .and_then(|d| d.get("lists"))
        .and_then(|l| l.as_array())
        .expect("search data.lists");
    assert!(!lists.is_empty());
    let first = &lists[0];
    let song = Song::from_search_item(first);

    // 真实样本断言（这些字段在 106 个原始字段中真实存在）
    assert!(!song.name.is_empty(), "歌名不应为空");
    assert!(!song.hash.is_empty(), "128k hash 不应为空");
    assert!(song.duration_ms > 0, "P1-3: 时长应为正毫秒数");
    assert!(!song.singers.is_empty(), "P1-4: 歌手不应为空");
    assert!(
        !song.singers[0].id.is_empty(),
        "P1-4: 歌手 id 应解析（SingerId 可能是数组）"
    );
    assert!(!song.album.id.is_empty(), "专辑 id 不应为空");
    assert!(!song.qualities.is_empty(), "应解析出音质条目");
    assert!(
        song.qualities
            .iter()
            .any(|q| q.hash.as_deref() == Some(song.hash.as_str())),
        "standard 音质 hash 应等于 song.hash"
    );
    println!(
        "搜索样本: {} / {} / {} ms / {} 音质",
        song.name,
        song.singers[0].name,
        song.duration_ms,
        song.qualities.len()
    );

    // 多音轨：trans_param.hash_multitrack → QualityTier::Multitrack
    use kg_core::models::QualityTier;
    let mt_hash = first
        .pointer("/trans_param/hash_multitrack")
        .and_then(|x| x.as_str())
        .expect("search fixture 应含 trans_param.hash_multitrack");
    let mt = song
        .qualities
        .iter()
        .find(|q| q.tier == QualityTier::Multitrack)
        .expect("应解析出 Multitrack 音质条目");
    assert_eq!(
        mt.hash.as_deref(),
        Some(mt_hash),
        "多音轨 hash 应与 trans_param 一致"
    );
}

#[test]
fn audio_detail_real_response_maps_string_numbers() {
    let v: serde_json::Value = serde_json::from_str(AUDIO_DETAIL_RAW).expect("valid audio fixture");
    let item = v.pointer("/data/0").expect("audio data[0]");
    let song = Song::from_audio_detail(item);

    // P1-3: timelength 是字符串 "189440"，必须解析成毫秒
    assert!(song.duration_ms > 0, "P1-3: timelength 字符串应解析为数字");
    assert!(!song.hash.is_empty());
    assert!(
        !song.qualities.is_empty(),
        "应解析出 hash_128/hash_320 等音质"
    );
    println!(
        "audio_detail 样本: hash={} duration={} qualities={}",
        song.hash,
        song.duration_ms,
        song.qualities.len()
    );
}

#[test]
fn album_detail_real_response_maps_all_fields() {
    let v: serde_json::Value = serde_json::from_str(ALBUM_DETAIL_RAW).expect("valid album fixture");
    let item = v.pointer("/data/0").expect("album data[0]");
    let album = Album::from_album_detail(item);

    assert!(!album.id.is_empty());
    assert!(!album.name.is_empty());
    assert!(album.cover.is_some(), "sizable_cover 应解析");
    println!(
        "专辑样本: {} / {} / {}",
        album.id,
        album.name,
        album.cover.unwrap_or_default()
    );
}

#[test]
fn multitrack_hash_from_trans_param_or_top_level() {
    use kg_core::models::QualityTier;
    let nested = serde_json::json!({
        "SongName": "x", "FileHash": "H128", "MixSongID": 1,
        "trans_param": {"hash_multitrack": "MT_NESTED"}
    });
    let s = Song::from_search_item(&nested);
    assert_eq!(
        s.qualities
            .iter()
            .find(|q| q.tier == QualityTier::Multitrack)
            .and_then(|q| q.hash.as_deref()),
        Some("MT_NESTED")
    );

    let flat = serde_json::json!({"audio_name": "x", "hash": "H128", "hash_multitrack": "MT_FLAT"});
    let s2 = Song::from_audio_detail(&flat);
    assert_eq!(
        s2.qualities
            .iter()
            .find(|q| q.tier == QualityTier::Multitrack)
            .and_then(|q| q.hash.as_deref()),
        Some("MT_FLAT")
    );
}
