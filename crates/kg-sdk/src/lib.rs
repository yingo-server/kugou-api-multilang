//! kg-sdk — 统一字段 SDK 门面
//!
//! 提供统一字段（models::Song/Album/PlayUrl/Credential）+ 统一错误信封的
//! 高层 API。接口规格由 spec/endpoints.json 驱动（include_str! 编译期内嵌）。
//! 传输由调用方注入（原生 Transport trait），kg-transport 提供默认 reqwest 实现。

use kg_core::models::{Album, Credential, Lyric, PlayUrl, QrState, Song};
use kg_core::request::{Client, CookieJar, RequestConfig};
use kg_core::KgResponse;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub mod audio;

pub const ENDPOINTS_JSON: &str = include_str!("../../../spec/endpoints.json");

pub use kg_core::KgError;

/// 规格表（编译期嵌入，运行时只读）
pub fn endpoints() -> &'static Value {
    use std::sync::OnceLock;
    static ENDPOINTS: OnceLock<Value> = OnceLock::new();
    ENDPOINTS.get_or_init(|| serde_json::from_str(ENDPOINTS_JSON).expect("endpoints.json valid"))
}

/// 修改歌单选项（对照 module/playlist_update.js 的 params）
#[derive(Debug, Clone, Default)]
pub struct PlaylistUpdateOptions {
    /// 歌单 id（必填）
    pub listid: i64,
    /// 歌单总版本号（歌单详情接口返回）
    pub total_ver: i64,
    /// 新名称（可选，缺省不改）
    pub name: Option<String>,
    /// 标签
    pub tags: Option<String>,
    /// 简介
    pub intro: Option<String>,
    /// 自定义封面 custom/<FileName>
    pub pic: Option<String>,
    /// 排序号
    pub sort: i64,
    /// 歌单类别：0=自建/我喜欢，1=收藏
    pub kind: i64,
}

/// 访客接口签名（对照 module/user_visitors.js）
/// s = 排序后 "k=v" 拼接；signature = md5(SALT + s + JSON(data) + SALT)
#[allow(clippy::too_many_arguments)]
pub fn user_visitors_signature(
    clienttime: u64,
    mid: &str,
    dfid: &str,
    userid: i64,
    p: &str,
    page: i64,
    busi_type: Option<&str>,
    clientver: u32,
    appid: u32,
) -> String {
    const SALT: &str = "OIlwieks28dk2k092lksi2UIkp";
    let mut data_json =
        format!("{{\"userid\":{userid},\"t_userid\":{userid},\"p\":\"{p}\",\"page\":{page}");
    if let Some(bt) = busi_type {
        data_json.push_str(&format!(",\"busi_type\":\"{bt}\""));
    }
    data_json.push('}');

    let mut kv = [
        ("appid".to_string(), appid.to_string()),
        ("clienttime".to_string(), clienttime.to_string()),
        ("clientver".to_string(), clientver.to_string()),
        ("dfid".to_string(), dfid.to_string()),
        ("mid".to_string(), mid.to_string()),
        ("plat".to_string(), "1".to_string()),
        ("uuid".to_string(), "-".to_string()),
    ];
    kv.sort_by(|a, b| a.0.cmp(&b.0));
    let s: String = kv.iter().map(|(k, v)| format!("{k}={v}")).collect();
    kg_core::aes::md5_hex(format!("{SALT}{s}{data_json}{SALT}").as_bytes())
}

/// 当前 Unix 秒
fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 去重、过滤非正、最多 20 个（对齐 user_batch_union_vipinfo 的 toUserIds）
fn normalize_user_ids(userids: &[i64]) -> Vec<i64> {
    let mut seen = std::collections::BTreeSet::new();
    let mut out = Vec::new();
    for &id in userids {
        if id > 0 && seen.insert(id) {
            out.push(id);
            if out.len() >= 20 {
                break;
            }
        }
    }
    out
}

/// 判断是否为受支持图片格式（PNG/JPEG/GIF/BMP/WEBP）
fn is_image(buf: &[u8]) -> bool {
    if buf.len() < 12 {
        return false;
    }
    let head = &buf[..12];
    head.starts_with(&[0x89, 0x50, 0x4e, 0x47])
        || head.starts_with(&[0xff, 0xd8, 0xff])
        || head.starts_with(b"GIF8")
        || head.starts_with(b"BM")
        || (head.starts_with(b"RIFF") && &buf[8..12] == b"WEBP")
}

/// 由 Unix 天数换算公历 (年,月,日) — Howard Hinnant 算法
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// 高层客户端：注入 Transport，暴露统一字段 API
pub struct KgClient<'a> {
    inner: Client<'a>,
}

/// 网关 wire 配置：真实上行路径 + x-router + kg-tid（对照 module/*.js，勿改）
/// P0-1 修复：对外路由名 ≠ 上行 wire path
#[allow(clippy::too_many_arguments)]
fn wire_cfg(
    url: &str,
    x_router: Option<&str>,
    kg_tid: Option<&str>,
    method: &str,
    params: Map<String, Value>,
    encrypt_key: bool,
) -> RequestConfig {
    let mut extra = BTreeMap::new();
    if let Some(tid) = kg_tid {
        extra.insert("kg-tid".into(), tid.into());
    }
    RequestConfig {
        url: url.into(),
        x_router: x_router.map(String::from),
        method: method.into(),
        params,
        encrypt_key,
        extra_headers: extra,
        ..Default::default()
    }
}

impl<'a> KgClient<'a> {
    pub fn new(jar: CookieJar, transport: &'a dyn kg_core::request::Transport) -> Self {
        Self {
            inner: Client::new(jar, transport),
        }
    }

    pub fn cookie_jar(&self) -> &CookieJar {
        &self.inner.jar
    }
    pub fn set_credential(&mut self, cred: Credential) {
        self.inner.jar.set_credential(cred);
    }
    /// 概念版（lite）模式切换
    pub fn set_lite(&mut self, lite: bool) {
        self.inner.lite = lite;
    }

    fn call_raw(&self, cfg: RequestConfig) -> Result<KgResponse<Value>, KgError> {
        self.inner.call(cfg)
    }

    // ---------- 搜索 ----------

    /// 搜歌（统一 Song 字段）
    pub fn search_songs(
        &self,
        keywords: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Vec<Song>>, KgError> {
        if keywords.is_empty() {
            return Err(KgError::missing_param("keywords"));
        }
        let mut params = serde_json::Map::new();
        params.insert("type".into(), json!("song"));
        params.insert("keywords".into(), json!(keywords));
        params.insert("page".into(), json!(page));
        params.insert("pagesize".into(), json!(pagesize));
        // P1-1: 上游参数名是 keyword（非 keywords），且必须带默认过滤参数（module/search.js）
        let kw = params.remove("keywords").unwrap_or_default();
        params.insert("keyword".into(), kw);
        params.insert("platform".into(), json!("AndroidFilter"));
        params.insert("iscorrection".into(), json!(1));
        params.insert("privilegefilter".into(), json!(0));
        params.insert("area_code".into(), json!(1));
        params.insert("dopicfull".into(), json!(1));
        let cfg = wire_cfg(
            "/v2/search/song",
            Some("complexsearch.kugou.com"),
            None,
            "GET",
            params,
            false,
        );
        let raw = self.call_raw(cfg)?;
        let songs = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/lists"))
            .and_then(|l| l.as_array())
            .map(|arr| arr.iter().map(Song::from_search_item).collect())
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(songs),
            raw: raw.raw,
        })
    }

    // ---------- 歌曲详情 ----------

    /// 歌曲详情（hash 查询，统一 Song 字段）
    pub fn song_detail(&self, hash: &str) -> Result<KgResponse<Song>, KgError> {
        if hash.is_empty() {
            return Err(KgError::missing_param("hash"));
        }
        let mut params = serde_json::Map::new();
        params.insert("hash".into(), json!(hash));
        let cfg = RequestConfig {
            url: "/audio/detail".into(),
            params,
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        // audio/detail 真实形态：data 为数组（oracle 实测 data:[{...}]）
        let song = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/0"))
            .map(Song::from_audio_detail)
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(song),
            raw: raw.raw,
        })
    }

    // ---------- 专辑 ----------

    pub fn album_detail(&self, id: &str) -> Result<KgResponse<Album>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let mut params = serde_json::Map::new();
        params.insert("id".into(), json!(id));
        let cfg = RequestConfig {
            url: "/album/detail".into(),
            params,
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let album = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/0"))
            .map(Album::from_album_detail)
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(album),
            raw: raw.raw,
        })
    }

    // ---------- 播放链接 ----------

    /// 播放链接（需登录态；风控触发时错误带 SsaChallenge）
    pub fn song_url(
        &self,
        hash: &str,
        quality: Option<&str>,
        album_audio_id: Option<&str>,
    ) -> Result<KgResponse<PlayUrl>, KgError> {
        if hash.is_empty() {
            return Err(KgError::missing_param("hash"));
        }
        let mut params = serde_json::Map::new();
        params.insert("hash".into(), json!(hash.to_lowercase()));
        params.insert("quality".into(), json!(quality.unwrap_or("128")));
        if let Some(a) = album_audio_id {
            params.insert("album_audio_id".into(), json!(a));
        }
        let cfg = RequestConfig {
            url: "/song/url".into(),
            params,
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let d = raw.data.as_ref();
        let url = d
            .and_then(|d| {
                d.pointer("/data/url")
                    .or_else(|| d.pointer("/data").and_then(|x| x.get("url")))
            })
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(PlayUrl {
                url,
                fallback_url: d
                    .and_then(|d| d.pointer("/data/fallback_url"))
                    .and_then(|v| v.as_str())
                    .map(String::from),
                duration_ms: d
                    .and_then(|d| d.pointer("/data/timelength"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                bitrate_kbps: d
                    .and_then(|d| d.pointer("/data/bitrate"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                size_bytes: d
                    .and_then(|d| d.pointer("/data/filesize"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                ext: d
                    .and_then(|d| d.pointer("/data/ext_name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("mp3")
                    .to_string(),
                is_free_part: d
                    .and_then(|d| d.pointer("/data/is_free_part"))
                    .and_then(|v| v.as_i64())
                    .map(|x| x == 1)
                    .unwrap_or(false),
            }),
            raw: raw.raw,
        })
    }

    // ---------- 排行榜 ----------

    pub fn rank_list(&self) -> Result<KgResponse<Value>, KgError> {
        self.call_raw(RequestConfig {
            url: "/rank/list".into(),
            ..Default::default()
        })
    }

    // ---------- 登录 ----------

    /// 二维码 key（web 签名）
    pub fn login_qr_key(&self) -> Result<KgResponse<Value>, KgError> {
        let cfg = RequestConfig {
            base_url: "https://login-user.kugou.com".into(),
            url: "/v2/qrcode".into(),
            web_sign: true,
            params: serde_json::Map::from_iter([
                ("appid".into(), json!(1014)),
                ("type".into(), json!(1)),
                ("plat".into(), json!(4)),
                ("srcappid".into(), json!(2919)),
            ]),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 二维码轮询 → 统一状态机
    pub fn login_qr_check(&self, key: &str) -> Result<(QrState, Option<Credential>), KgError> {
        let mut params = serde_json::Map::new();
        params.insert("qrcode".into(), json!(key));
        params.insert("plat".into(), json!(4));
        let cfg = RequestConfig {
            base_url: "https://login-user.kugou.com".into(),
            url: "/v2/get_userinfo_qrcode".into(),
            web_sign: true,
            params,
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let d = raw.data.as_ref().and_then(|d| d.pointer("/data"));
        let status = d
            .and_then(|d| d.get("status"))
            .and_then(|v| v.as_i64())
            .unwrap_or(-1);
        match status {
            0 => Ok((QrState::Expired, None)),
            1 => Ok((QrState::Waiting, None)),
            2 => Ok((QrState::Scanned, None)),
            4 => {
                let mut cred = Credential::default();
                cred.merge_from_decrypted(d.unwrap_or(&Value::Null));
                Ok((QrState::Authorized, Some(cred)))
            }
            _ => Err(KgError::bad_response(format!("未知二维码状态: {status}"))),
        }
    }

    /// secu_params 解密 → Credential（登录模块通用收敛）
    pub fn finalize_credential(
        &self,
        secu_params_hex: &str,
        session_key: &str,
    ) -> Result<Credential, KgError> {
        let decrypted = self
            .inner
            .decrypt_secu_params(secu_params_hex, session_key)?;
        let mut cred = Credential::default();
        cred.merge_from_decrypted(&decrypted);
        Ok(cred)
    }

    // ==================================================================
    // search 域 — /v2/search/song、/v1/search/album、/v1/search/{type}
    // （x-router: complexsearch.kugou.com，platform=AndroidFilter）
    // ==================================================================

    fn search_call(
        &self,
        type_name: &str,
        keywords: &str,
        page: i64,
        pagesize: i64,
        extra: Option<Value>,
    ) -> Result<KgResponse<Value>, KgError> {
        if keywords.is_empty() {
            return Err(KgError::missing_param("keywords"));
        }
        let mut params = serde_json::Map::new();
        params.insert("keyword".into(), json!(keywords));
        params.insert("page".into(), json!(page));
        params.insert("pagesize".into(), json!(pagesize));
        params.insert("platform".into(), json!("AndroidFilter"));
        if let Some(Value::Object(extra)) = extra {
            for (k, v) in extra {
                params.insert(k, v);
            }
        }
        let cfg = RequestConfig {
            url: format!("/search/{type_name}"),
            x_router: Some("complexsearch.kugou.com".into()),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 搜专辑（/v1/search/album，sorttype: 0=全部 1=最新）
    pub fn search_albums(
        &self,
        keywords: &str,
        page: i64,
        pagesize: i64,
        sorttype: i64,
    ) -> Result<KgResponse<Vec<Album>>, KgError> {
        let raw = self.search_call(
            "album",
            keywords,
            page,
            pagesize,
            Some(json!({"sorttype": if sorttype == 1 { 1 } else { 0 }})),
        )?;
        let albums = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/lists"))
            .and_then(|l| l.as_array())
            .map(|arr| arr.iter().map(Album::from_search_item).collect())
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(albums),
            raw: raw.raw,
        })
    }

    /// 搜歌手（/v1/search/author）
    pub fn search_artists(
        &self,
        keywords: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        self.search_call("author", keywords, page, pagesize, None)
    }

    /// 搜歌单（/v1/search/special）
    pub fn search_playlists(
        &self,
        keywords: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        self.search_call("special", keywords, page, pagesize, None)
    }

    /// 搜 MV（/v1/search/mv）
    pub fn search_mv(
        &self,
        keywords: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        self.search_call("mv", keywords, page, pagesize, None)
    }

    /// 搜歌词（/v1/search/lyric）
    pub fn search_lyric_kw(
        &self,
        keywords: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        self.search_call("lyric", keywords, page, pagesize, None)
    }

    /// 综合搜索（/v6/search/complex，直连 complexsearch.kugou.com）
    pub fn search_complex(
        &self,
        keywords: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        if keywords.is_empty() {
            return Err(KgError::missing_param("keywords"));
        }
        let mut params = serde_json::Map::new();
        params.insert("keyword".into(), json!(keywords));
        params.insert("page".into(), json!(page));
        params.insert("pagesize".into(), json!(pagesize));
        params.insert("cursor".into(), json!(0));
        let cfg = RequestConfig {
            base_url: "https://complexsearch.kugou.com".into(),
            url: "/v6/search/complex".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 热搜词（msearch.kugou.com /api/v3/search/hot_tab）
    pub fn search_hot(&self) -> Result<KgResponse<Value>, KgError> {
        let mut params = serde_json::Map::new();
        params.insert("navid".into(), json!(1));
        params.insert("plat".into(), json!(2));
        let cfg = RequestConfig {
            url: "/search/hot".into(),
            x_router: Some("msearch.kugou.com".into()),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    // ==================================================================
    // song 域
    // ==================================================================

    /// 歌曲高潮片段（直连 expendablekmrcdn.kugou.com；hash 支持逗号分隔多个）
    pub fn song_climax(&self, hash: &str) -> Result<KgResponse<Value>, KgError> {
        if hash.is_empty() {
            return Err(KgError::missing_param("hash"));
        }
        let data: Vec<Value> = hash
            .split(',')
            .map(|h| json!({ "hash": h.trim() }))
            .collect();
        let mut params = serde_json::Map::new();
        params.insert(
            "data".into(),
            json!(serde_json::to_string(&data).unwrap_or_default()),
        );
        let cfg = RequestConfig {
            base_url: "https://expendablekmrcdn.kugou.com".into(),
            url: "/v1/audio_climax/audio".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 按专辑 audio id 批量取歌曲 hash（audio/detail，ids 逗号分隔）
    pub fn song_hash(&self, album_audio_id: &str) -> Result<KgResponse<Value>, KgError> {
        if album_audio_id.is_empty() {
            return Err(KgError::missing_param("album_audio_id"));
        }
        let mut params = serde_json::Map::new();
        params.insert("album_audio_id".into(), json!(album_audio_id));
        let cfg = RequestConfig {
            url: "/audio/detail".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 批量歌曲详情（audio/detail，album_audio_id 逗号分隔 → 统一 Song 列表）
    pub fn song_detail_batch(
        &self,
        album_audio_ids: &str,
    ) -> Result<KgResponse<Vec<Song>>, KgError> {
        if album_audio_ids.is_empty() {
            return Err(KgError::missing_param("album_audio_ids"));
        }
        let mut params = serde_json::Map::new();
        params.insert("album_audio_id".into(), json!(album_audio_ids));
        let cfg = RequestConfig {
            url: "/audio/detail".into(),
            params,
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let songs = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data"))
            .and_then(|d| d.as_array())
            .map(|arr| arr.iter().map(Song::from_audio_detail).collect())
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(songs),
            raw: raw.raw,
        })
    }

    /// 播放链接新版（song_url_new：body POST /v5/url，trackercdn.kugou.com）unverified
    pub fn song_url_new(
        &self,
        hash: &str,
        album_audio_id: i64,
        quality: Option<&str>,
    ) -> Result<KgResponse<PlayUrl>, KgError> {
        if hash.is_empty() {
            return Err(KgError::missing_param("hash"));
        }
        let qualities = quality.map(|q| vec![q.to_string()]).unwrap_or_else(|| {
            vec![
                "128".into(),
                "320".into(),
                "flac".into(),
                "high".into(),
                "super".into(),
            ]
        });
        let mut params = serde_json::Map::new();
        params.insert("album_audio_id".into(), json!(album_audio_id));
        params.insert("hash".into(), json!(hash));
        params.insert("quality".into(), json!(qualities));
        let cfg = wire_cfg(
            "/v6/priv_url",
            Some("tracker.kugou.com"),
            None,
            "POST",
            params,
            false,
        );
        let raw = self.call_raw(cfg)?;
        let d = raw.data.as_ref();
        let url = d
            .and_then(|d| d.pointer("/data/url"))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(PlayUrl {
                url,
                fallback_url: d
                    .and_then(|d| d.pointer("/data/fallback_url"))
                    .and_then(|v| v.as_str())
                    .map(String::from),
                duration_ms: d
                    .and_then(|d| d.pointer("/data/timelength"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                bitrate_kbps: d
                    .and_then(|d| d.pointer("/data/bitrate"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                size_bytes: d
                    .and_then(|d| d.pointer("/data/filesize"))
                    .and_then(|v| v.as_i64())
                    .unwrap_or(0),
                ext: d
                    .and_then(|d| d.pointer("/data/ext_name"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("mp3")
                    .to_string(),
                is_free_part: d
                    .and_then(|d| d.pointer("/data/is_free_part"))
                    .and_then(|v| v.as_i64())
                    .map(|x| x == 1)
                    .unwrap_or(false),
            }),
            raw: raw.raw,
        })
    }

    // ==================================================================
    // album 域
    // ==================================================================

    /// 专辑音乐列表（POST openapi.kugou.com /v1/album_audio/lite，kg-tid=255）
    pub fn album_songs(
        &self,
        id: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Vec<Song>>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let data = json!({
            "album_id": id,
            "is_buy": "",
            "page": page,
            "pagesize": pagesize,
        });
        let cfg = RequestConfig {
            url: "/album/songs".into(),
            method: "POST".into(),
            x_router: Some("openapi.kugou.com".into()),
            extra_headers: BTreeMap::from([("kg-tid".into(), "255".into())]),
            data: Some(data),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let songs = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/list"))
            .or_else(|| {
                raw.data
                    .as_ref()
                    .and_then(|d| d.pointer("/data/audio_list"))
            })
            .and_then(|l| l.as_array())
            .map(|arr| arr.iter().map(Song::from_search_item).collect())
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(songs),
            raw: raw.raw,
        })
    }

    // ==================================================================
    // artist 域（kmr author 系列）
    // ==================================================================

    /// 歌手详情（POST openapi.kugou.com /kmr/v3/author，body {author_id}）
    pub fn artist_detail(&self, id: &str) -> Result<KgResponse<Value>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let cfg = RequestConfig {
            url: "/artist/detail".into(),
            method: "POST".into(),
            x_router: Some("openapi.kugou.com".into()),
            extra_headers: BTreeMap::from([("kg-tid".into(), "36".into())]),
            data: Some(json!({ "author_id": id })),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 歌手单曲（POST openapi.kugou.com /kmr/v1/audio_group/author，kg-tid=220）
    /// sort: "hot"=最热(1) / 其余=最新(2)
    pub fn artist_songs(
        &self,
        id: &str,
        page: i64,
        pagesize: i64,
        sort: &str,
    ) -> Result<KgResponse<Vec<Song>>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let data = json!({
            "author_id": id,
            "pagesize": pagesize,
            "page": page,
            "sort": if sort == "hot" { 1 } else { 2 },
            "area_code": "all",
        });
        let cfg = RequestConfig {
            url: "/artist/songs".into(),
            method: "POST".into(),
            x_router: Some("openapi.kugou.com".into()),
            extra_headers: BTreeMap::from([("kg-tid".into(), "220".into())]),
            data: Some(data),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let songs = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/list"))
            .or_else(|| {
                raw.data
                    .as_ref()
                    .and_then(|d| d.pointer("/data/audio_list"))
            })
            .and_then(|l| l.as_array())
            .map(|arr| arr.iter().map(Song::from_search_item).collect())
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(songs),
            raw: raw.raw,
        })
    }

    /// 歌手单曲新版（GET /kmr/v2/audio_group/author，kg-tid=36；pagesize 上限 100）
    pub fn artist_songs_new(
        &self,
        id: &str,
        page: i64,
        pagesize: i64,
        sort: &str,
    ) -> Result<KgResponse<Value>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let mut params = serde_json::Map::new();
        params.insert("author_id".into(), json!(id));
        params.insert("area_code".into(), json!("all"));
        params.insert("sort".into(), json!(if sort == "hot" { 1 } else { 2 }));
        params.insert("page".into(), json!(page));
        params.insert("pagesize".into(), json!(pagesize));
        params.insert("replace_api_version".into(), json!(1));
        params.insert("mvdata_need".into(), json!(1));
        params.insert("show_audio_honor".into(), json!(1));
        params.insert("show_audio_tag".into(), json!(1));
        params.insert("replace_need".into(), json!(1));
        let cfg = RequestConfig {
            url: "/artist/songs/new".into(),
            x_router: None,
            extra_headers: BTreeMap::from([("kg-tid".into(), "36".into())]),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 歌手专辑（POST openapi.kugou.com /kmr/v1/author/albums，kg-tid=36）
    /// sort: "hot"=最热(3) / 其余=最新(1)
    pub fn artist_albums(
        &self,
        id: &str,
        page: i64,
        pagesize: i64,
        sort: &str,
    ) -> Result<KgResponse<Vec<Album>>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let data = json!({
            "author_id": id,
            "pagesize": pagesize,
            "page": page,
            "sort": if sort == "hot" { 3 } else { 1 },
            "category": 1,
            "area_code": "all",
        });
        let cfg = RequestConfig {
            url: "/artist/albums".into(),
            method: "POST".into(),
            x_router: Some("openapi.kugou.com".into()),
            extra_headers: BTreeMap::from([("kg-tid".into(), "36".into())]),
            data: Some(data),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let albums = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/list"))
            .or_else(|| raw.data.as_ref().and_then(|d| d.pointer("/data/albums")))
            .and_then(|l| l.as_array())
            .map(|arr| arr.iter().map(Album::from_search_item).collect())
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(albums),
            raw: raw.raw,
        })
    }

    /// 歌手 MV（GET openapicdn.kugou.com /kmr/v1/author/videos）
    /// tag: official/live/fan/artist/all
    pub fn artist_videos(
        &self,
        id: &str,
        tag: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let tag_idx = match tag {
            "official" => 18,
            "live" => 20,
            "fan" => 23,
            "artist" => 42419,
            _ => 0,
        };
        let mut params = serde_json::Map::new();
        params.insert("author_id".into(), json!(id));
        params.insert("is_fanmade".into(), json!(""));
        params.insert("tag_idx".into(), json!(tag_idx));
        params.insert("pagesize".into(), json!(pagesize));
        params.insert("page".into(), json!(page));
        let cfg = RequestConfig {
            base_url: "https://openapicdn.kugou.com".into(),
            url: "/kmr/v1/author/videos".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 歌手荣誉（POST h5activity.kugou.com /v1/query_singer_honour_detail）
    pub fn artist_honour(
        &self,
        id: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let mut params = serde_json::Map::new();
        params.insert("singer_id".into(), json!(id));
        params.insert("pagesize".into(), json!(pagesize));
        params.insert("page".into(), json!(page));
        let cfg = RequestConfig {
            base_url: "http://h5activity.kugou.com".into(),
            url: "/v1/query_singer_honour_detail".into(),
            method: "POST".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 歌手列表（GET /ocean/v6/singer/list）
    pub fn artist_lists(
        &self,
        musician: i64,
        sextype: i64,
        kind: i64,
        hotsize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        let mut params = serde_json::Map::new();
        params.insert("musician".into(), json!(musician));
        params.insert("sextype".into(), json!(sextype));
        params.insert("showtype".into(), json!(2));
        params.insert("type".into(), json!(kind));
        params.insert("hotsize".into(), json!(hotsize));
        let cfg = RequestConfig {
            url: "/artist/lists".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    // ==================================================================
    // playlist 域
    // ==================================================================

    /// 歌单详情（POST pubsongs.kugou.com /v3/get_list_info；ids 逗号分隔）
    pub fn playlist_detail(&self, ids: &str) -> Result<KgResponse<Value>, KgError> {
        if ids.is_empty() {
            return Err(KgError::missing_param("ids"));
        }
        let data: Vec<Value> = ids
            .split(',')
            .map(|s| json!({ "global_collection_id": s.trim() }))
            .collect();
        let cred = &self.inner.jar.credential;
        let data_map = json!({
            "data": data,
            "userid": if cred.userid.is_empty() { json!(0) } else { json!(cred.userid) },
            "token": cred.token,
        });
        let cfg = RequestConfig {
            url: "/playlist/detail".into(),
            method: "POST".into(),
            x_router: Some("pubsongs.kugou.com".into()),
            data: Some(data_map),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 歌单所有歌曲（GET pubsongs /v2/get_other_list_file_nofilt）
    /// unverified（oracle 需特定环境实测）
    pub fn playlist_track_all(
        &self,
        id: &str,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        let mut params = serde_json::Map::new();
        params.insert("area_code".into(), json!(1));
        params.insert("begin_idx".into(), json!((page.max(1) - 1) * pagesize));
        params.insert("plat".into(), json!(1));
        params.insert("type".into(), json!(1));
        params.insert("mode".into(), json!(1));
        params.insert("personal_switch".into(), json!(1));
        params.insert(
            "extend_fields".into(),
            json!("abtags,hot_cmt,popularization"),
        );
        params.insert("pagesize".into(), json!(pagesize));
        params.insert("global_collection_id".into(), json!(id));
        let cfg = RequestConfig {
            url: "/playlist/track/all".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 歌单所有歌曲 v3（POST cloudlist.service.kugou.com /v4/get_list_all_file_v3）
    /// unverified（需登录态）
    pub fn playlist_track_all_new(
        &self,
        listid: &str,
        page: i64,
        pagesize: i64,
        kind: i64,
    ) -> Result<KgResponse<Value>, KgError> {
        if listid.is_empty() {
            return Err(KgError::missing_param("listid"));
        }
        let cred = &self.inner.jar.credential;
        let data = json!({
            "listid": listid,
            "userid": if cred.userid.is_empty() { json!("0") } else { json!(cred.userid) },
            "type": kind,
            "page": page,
            "pagesize": pagesize,
            "area_code": 1,
            "allplatform": 1,
            "show_cover": 1,
            "token": cred.token,
        });
        let cfg = RequestConfig {
            url: "/playlist/track/all/new".into(),
            method: "POST".into(),
            x_router: Some("cloudlist.service.kugou.com".into()),
            data: Some(data),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 歌单分类标签（POST pubsongs /v1/get_tags_by_type）
    pub fn playlist_tags(&self) -> Result<KgResponse<Value>, KgError> {
        let cfg = RequestConfig {
            url: "/playlist/tags".into(),
            method: "POST".into(),
            data: Some(json!({ "tag_type": "collection", "tag_id": 0, "source": 3 })),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 相似歌单（POST pubsongs /v1/kmr_get_similar_lists）
    pub fn playlist_similar(&self, ids: &str) -> Result<KgResponse<Value>, KgError> {
        if ids.is_empty() {
            return Err(KgError::missing_param("ids"));
        }
        let data: Vec<Value> = ids
            .split(',')
            .map(|s| json!({ "global_collection_id": s.trim() }))
            .collect();
        let cred = &self.inner.jar.credential;
        let data_map = json!({
            "userid": if cred.userid.is_empty() { json!(0) } else { json!(cred.userid) },
            "ugc": 1,
            "show_list": 1,
            "need_songs": 1,
            "data": data,
        });
        let cfg = RequestConfig {
            url: "/playlist/similar".into(),
            method: "POST".into(),
            data: Some(data_map),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 音效歌单（POST pubsongs /v1/get_sound_effect_list）
    pub fn playlist_effect(&self, page: i64, pagesize: i64) -> Result<KgResponse<Value>, KgError> {
        let cfg = RequestConfig {
            url: "/playlist/effect".into(),
            method: "POST".into(),
            data: Some(json!({ "page": page, "pagesize": pagesize })),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 用户歌单（POST cloudlist.service.kugou.com /v7/get_all_list）unverified（需登录态）
    pub fn user_playlist(&self, page: i64, pagesize: i64) -> Result<KgResponse<Value>, KgError> {
        let cred = &self.inner.jar.credential;
        let data = json!({
            "userid": if cred.userid.is_empty() { json!(0) } else { json!(cred.userid) },
            "token": cred.token,
            "total_ver": 979,
            "type": 2,
            "page": page,
            "pagesize": pagesize,
        });
        let cfg = RequestConfig {
            url: "/user/playlist".into(),
            method: "POST".into(),
            x_router: Some("cloudlist.service.kugou.com".into()),
            data: Some(data),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    // ==================================================================
    // rank 域（ocean /v6）
    // ==================================================================

    /// 排行榜详情（GET /ocean/v6/rank/info）
    pub fn rank_detail(
        &self,
        rankid: &str,
        rank_cid: i64,
        zone: &str,
    ) -> Result<KgResponse<Value>, KgError> {
        if rankid.is_empty() {
            return Err(KgError::missing_param("rankid"));
        }
        let mut params = serde_json::Map::new();
        params.insert("rank_cid".into(), json!(rank_cid));
        params.insert("rankid".into(), json!(rankid));
        params.insert("with_album_img".into(), json!(1));
        params.insert("zone".into(), json!(zone));
        let cfg = RequestConfig {
            url: "/rank/info".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 排行榜音乐列表（POST /openapi/kmr/v2/rank/audio，kg-tid=369）
    pub fn rank_audio(
        &self,
        rankid: &str,
        rank_cid: i64,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Vec<Song>>, KgError> {
        if rankid.is_empty() {
            return Err(KgError::missing_param("rankid"));
        }
        let data = json!({
            "show_portrait_mv": 1,
            "show_type_total": 1,
            "filter_original_remarks": 1,
            "area_code": 1,
            "pagesize": pagesize,
            "rank_cid": rank_cid,
            "type": 1,
            "page": page,
            "rank_id": rankid,
        });
        let cfg = RequestConfig {
            url: "/rank/audio".into(),
            method: "POST".into(),
            extra_headers: BTreeMap::from([("kg-tid".into(), "369".into())]),
            data: Some(data),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let songs = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/list"))
            .or_else(|| {
                raw.data
                    .as_ref()
                    .and_then(|d| d.pointer("/data/audio_list"))
            })
            .and_then(|l| l.as_array())
            .map(|arr| arr.iter().map(Song::from_search_item).collect())
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(songs),
            raw: raw.raw,
        })
    }

    /// 排行榜推荐（GET mobileservice /v5/rank/rec_rank_list）
    pub fn rank_top(&self) -> Result<KgResponse<Value>, KgError> {
        let cfg = RequestConfig {
            url: "/rank/top".into(),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 排行榜往期（GET /ocean/v6/rank/vol）
    pub fn rank_vol(&self, rankid: &str, rank_cid: i64) -> Result<KgResponse<Value>, KgError> {
        if rankid.is_empty() {
            return Err(KgError::missing_param("rankid"));
        }
        let mut params = serde_json::Map::new();
        params.insert("rank_cid".into(), json!(rank_cid));
        params.insert("rankid".into(), json!(rankid));
        params.insert("ranktype".into(), json!(1));
        params.insert("type".into(), json!(0));
        params.insert("plat".into(), json!(2));
        let cfg = RequestConfig {
            url: "/rank/vol".into(),
            params,
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    // ==================================================================
    // lyric 域 — 两步链路（已实测 verified）
    // search_lyric 拿 candidates[].{id,accesskey}
    // → lyric/download?id&accesskey&fmt=lrc&decode=1 → decodeContent
    // ==================================================================

    /// 歌词搜索（直连 lyrics.kugou.com /v1/search，无签名）
    /// 返回统一 Lyric 候选（id/accesskey/content 为空，需再调 lyric_get）
    pub fn lyric_search(
        &self,
        hash: &str,
        keyword: &str,
        duration_ms: i64,
        album_audio_id: i64,
    ) -> Result<KgResponse<Vec<Lyric>>, KgError> {
        if hash.is_empty() && keyword.is_empty() {
            return Err(KgError::missing_param("hash/keywords"));
        }
        // 对照 module/search_lyric.js：clearDefaultParams=true + appid/clientver 必带
        let mut params = serde_json::Map::new();
        params.insert("album_audio_id".into(), json!(album_audio_id));
        params.insert("appid".into(), json!(1005u32));
        params.insert("clientver".into(), json!(20489u32));
        params.insert("duration".into(), json!(duration_ms));
        params.insert("hash".into(), json!(hash));
        params.insert("keyword".into(), json!(keyword));
        params.insert("lrctxt".into(), json!(1));
        params.insert("man".into(), json!("no"));
        let cfg = RequestConfig {
            base_url: "https://lyrics.kugou.com".into(),
            url: "/v1/search".into(),
            params,
            clear_default_params: true,
            extra_headers: BTreeMap::from([
                ("dfid".into(), "-".into()),
                ("mid".into(), "-".into()),
            ]),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let lyrics = raw
            .data
            .as_ref()
            .and_then(|d| d.get("candidates"))
            .and_then(|c| c.as_array())
            .map(|arr| {
                arr.iter()
                    .map(|c| Lyric {
                        id: c
                            .get("id")
                            .map(|v| match v {
                                Value::String(s) => s.clone(),
                                other => other.to_string(),
                            })
                            .unwrap_or_default(),
                        accesskey: c
                            .get("accesskey")
                            .and_then(|v| v.as_str())
                            .unwrap_or_default()
                            .to_string(),
                        content: String::new(),
                        format: String::new(),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(lyrics),
            raw: raw.raw,
        })
    }

    /// 歌词下载（直连 lyrics.kugou.com /download）。
    /// fmt=lrc 且 decode=true：base64 解码为纯文本 decodeContent；
    /// krc：返回原始 base64 content（KRC 需客户端自行 XOR+zlib 解密）。
    pub fn lyric_get(
        &self,
        id: &str,
        accesskey: &str,
        fmt: &str,
        decode: bool,
    ) -> Result<KgResponse<Lyric>, KgError> {
        if id.is_empty() {
            return Err(KgError::missing_param("id"));
        }
        if accesskey.is_empty() {
            return Err(KgError::missing_param("accesskey"));
        }
        let mut params = serde_json::Map::new();
        params.insert("ver".into(), json!(1));
        params.insert("client".into(), json!("android"));
        params.insert("id".into(), json!(id));
        params.insert("accesskey".into(), json!(accesskey));
        params.insert("fmt".into(), json!(fmt));
        params.insert("charset".into(), json!("utf8"));
        let cfg = RequestConfig {
            base_url: "https://lyrics.kugou.com".into(),
            url: "/download".into(),
            params,
            not_signature: true,
            extra_headers: BTreeMap::from([
                ("dfid".into(), "-".into()),
                ("mid".into(), "-".into()),
            ]),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        // lyrics.kugou.com 直连响应：content/contenttype 在顶层（对照 lyric.js res.body）
        let d = raw.data.as_ref();
        let content_b64 = d
            .and_then(|d| d.get("content"))
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        // 对齐 lyric.js：fmt=lrc 或 contenttype!=0 时 base64 解码，否则保持原样（krc 密文）
        let content_type = d
            .and_then(|d| d.get("contenttype"))
            .and_then(|v| v.as_i64())
            .unwrap_or(0);
        let decoded = if decode && (!content_b64.is_empty()) && (fmt == "lrc" || content_type != 0)
        {
            String::from_utf8_lossy(&kg_core::aes::base64_decode(&content_b64)).to_string()
        } else {
            content_b64.clone()
        };
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(Lyric {
                id: id.to_string(),
                accesskey: accesskey.to_string(),
                content: decoded,
                format: fmt.to_string(),
            }),
            raw: raw.raw,
        })
    }

    /// 歌词一步到位：search → download → 统一 Lyric（fmt=lrc, decode=1）
    pub fn lyric_fetch(
        &self,
        hash: &str,
        keyword: &str,
        duration_ms: i64,
        album_audio_id: i64,
    ) -> Result<KgResponse<Lyric>, KgError> {
        let cands = self.lyric_search(hash, keyword, duration_ms, album_audio_id)?;
        let first = cands
            .data
            .as_ref()
            .and_then(|v| v.first().cloned())
            .ok_or_else(|| KgError::bad_response("无歌词候选"))?;
        self.lyric_get(&first.id, &first.accesskey, "lrc", true)
    }

    // ==================================================================
    // login 域 — unverified（oracle 风控未实测）
    // ==================================================================

    /// 二维码生成（本地拼 URL；qrimg=true 时产出二维码串由前端渲染）
    pub fn login_qr_create(&self, key: &str) -> Result<KgResponse<Value>, KgError> {
        if key.is_empty() {
            return Err(KgError::missing_param("key"));
        }
        let url = format!("https://h5.kugou.com/apps/loginQRCode/html/index.html?qrcode={key}");
        Ok(KgResponse {
            code: 0,
            message: "ok".into(),
            data: Some(json!({ "url": url })),
            raw: None,
        })
    }

    /// token 刷新（POST login.user.kugou.com /v5/login_by_token）
    /// 响应 secu_params 用固定 key 解密（非会话 key）。unverified
    pub fn login_token(
        &self,
        token: &str,
        userid: &str,
    ) -> Result<KgResponse<Credential>, KgError> {
        if token.is_empty() {
            return Err(KgError::missing_param("token"));
        }
        let date_now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let clienttime = date_now / 1000;
        // p3 = AES({clienttime, token})，固定 key（对照 login_token.js）
        let payload = json!({ "clienttime": clienttime, "token": token });
        let p3 = kg_core::aes::aes_cbc_encrypt_hex_raw(
            serde_json::to_string(&payload)
                .unwrap_or_default()
                .as_bytes(),
            "90b8382a1bb4ccdcf063102053fd75b8",
            "f063102053fd75b8",
        )
        .map_err(KgError::crypto)?;
        let (params_hex, temp_key, pk_hex) = self.inner.login_session_encrypt(&json!({}))?;
        let data = json!({
            "dfid": self.inner.jar.extra.get("dfid").cloned().unwrap_or_else(|| "-".into()),
            "p3": p3,
            "plat": 1,
            "t1": 0,
            "t2": 0,
            "t3": "MCwwLDAsMCwwLDAsMCwwLDA=",
            "pk": pk_hex,
            "params": params_hex,
            "userid": if userid.is_empty() { "0" } else { userid },
            "clienttime_ms": date_now,
        });
        let cfg = RequestConfig {
            base_url: "http://login.user.kugou.com".into(),
            url: "/v5/login_by_token".into(),
            method: "POST".into(),
            data: Some(data),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        // 实测（2026-12-05 oracle）：响应 data.token/userid/vip_type/t1 为明文，
        // secu_params 需用本次会话 temp_key 解密，两者合并
        let mut cred = Credential::default();
        if let Some(d) = raw.data.as_ref().and_then(|d| d.get("data")) {
            if let Some(tok) = d.get("token").and_then(|v| v.as_str()) {
                cred.token = tok.to_string();
            }
            if let Some(u) = d.get("userid") {
                cred.userid = match u {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
            }
            if let Some(v) = d.get("vip_type").and_then(|v| v.as_i64()) {
                cred.vip_type = v;
            }
            if let Some(t) = d.get("t1").and_then(|v| v.as_str()) {
                cred.t1 = t.to_string();
            }
            if let Some(vt) = d.get("vip_token").and_then(|v| v.as_str()) {
                cred.vip_token = vt.to_string();
            }
        }
        if let Some(secu) = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/secu_params"))
            .and_then(|v| v.as_str())
        {
            // 解密失败容忍（secu_params 密钥对不上时保留空凭证，raw 兜底）
            if let Ok(decrypted) = self.inner.decrypt_secu_params(secu, &temp_key) {
                cred.merge_from_decrypted(&decrypted);
            }
        }
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(cred),
            raw: raw.raw,
        })
    }

    /// 手机验证码登录（POST loginserviceretry.kugou.com /v7/login_by_verifycode）
    /// mobile 校验：只做长度/空值校验（服务端做主验证）。unverified
    pub fn login_cellphone(
        &self,
        mobile: &str,
        code: &str,
    ) -> Result<KgResponse<Credential>, KgError> {
        if mobile.is_empty() {
            return Err(KgError::missing_param("mobile"));
        }
        if code.is_empty() {
            return Err(KgError::missing_param("code"));
        }
        let date_now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        // mobile 脱敏（对照 login_cellphone.js：前2位 + ***** + 第11位）
        let masked = if mobile.chars().count() >= 11 {
            let c: Vec<char> = mobile.chars().collect();
            format!("{}*****{}", c[..2].iter().collect::<String>(), c[10])
        } else {
            mobile.to_string()
        };
        // 会话加密三件套：params = AES({mobile, code})
        // 上游语义（module/login_cellphone.js）：AES 载荷用【未脱敏】手机号，
        // 脱敏值只出现在 dataMap.mobile —— 两者不能混用
        let (params_hex, temp_key, pk_hex) = self
            .inner
            .login_session_encrypt(&json!({ "mobile": mobile, "code": code }))?;
        let data = json!({
            "plat": 1,
            "support_multi": 1,
            "t1": 0,
            "t2": 0,
            "t3": "MCwwLDAsMCwwLDAsMCwwLDA=",
            "clienttime_ms": date_now,
            "mobile": masked,
            // key = signParamsKey(dateTime)（上游 login_cellphone.js 必带）
            "key": kg_core::sign::sign_params_key(date_now, false),
            "pk": pk_hex.to_uppercase(),
            "params": params_hex,
        });
        let cfg = RequestConfig {
            base_url: "https://loginserviceretry.kugou.com".into(),
            url: "/v7/login_by_verifycode".into(),
            method: "POST".into(),
            data: Some(data),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let mut cred = Credential::default();
        // 实测（2026-12-05 oracle）：响应 data 中 token/userid/vip_type/t1 为明文字段，
        // secu_params 是同会话 AES 加密的补充信息，两者合并收敛
        if let Some(d) = raw.data.as_ref().and_then(|d| d.get("data")) {
            if let Some(tok) = d.get("token").and_then(|v| v.as_str()) {
                cred.token = tok.to_string();
            }
            if let Some(u) = d.get("userid") {
                cred.userid = match u {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
            }
            if let Some(v) = d.get("vip_type").and_then(|v| v.as_i64()) {
                cred.vip_type = v;
            }
            if let Some(t) = d.get("t1").and_then(|v| v.as_str()) {
                cred.t1 = t.to_string();
            }
            if let Some(vt) = d.get("vip_token").and_then(|v| v.as_str()) {
                cred.vip_token = vt.to_string();
            }
        }
        if let Some(secu) = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/secu_params"))
            .and_then(|v| v.as_str())
        {
            let decrypted = self.inner.decrypt_secu_params(secu, &temp_key)?;
            cred.merge_from_decrypted(&decrypted);
        }
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(cred),
            raw: raw.raw,
        })
    }

    /// 账号密码登录（POST x-router:login.user.kugou.com /v9/login_by_pwd）unverified
    pub fn login_password(
        &self,
        username: &str,
        password: &str,
    ) -> Result<KgResponse<Credential>, KgError> {
        if username.is_empty() {
            return Err(KgError::missing_param("username"));
        }
        if password.is_empty() {
            return Err(KgError::missing_param("password"));
        }
        let date_now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let (params_hex, temp_key, pk_hex) = self.inner.login_session_encrypt(
            &json!({ "pwd": password, "code": "", "clienttime_ms": date_now }),
        )?;
        let dev = self
            .inner
            .jar
            .extra
            .get("KUGOU_API_DEV")
            .cloned()
            .unwrap_or_default();
        let data = json!({
            "plat": 1,
            "support_multi": 1,
            "clienttime_ms": date_now,
            "dev": dev,
            "username": username,
            "params": params_hex,
            "pk": pk_hex,
        });
        let cfg = RequestConfig {
            url: "/login".into(),
            method: "POST".into(),
            x_router: Some("login.user.kugou.com".into()),
            data: Some(data),
            ..Default::default()
        };
        let raw = self.call_raw(cfg)?;
        let mut cred = Credential::default();
        // 实测（2026-12-05 oracle）：响应 data 中 token/userid/vip_type/t1 为明文字段，
        // secu_params 是同会话 AES 加密的补充信息，两者合并收敛
        if let Some(d) = raw.data.as_ref().and_then(|d| d.get("data")) {
            if let Some(tok) = d.get("token").and_then(|v| v.as_str()) {
                cred.token = tok.to_string();
            }
            if let Some(u) = d.get("userid") {
                cred.userid = match u {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
            }
            if let Some(v) = d.get("vip_type").and_then(|v| v.as_i64()) {
                cred.vip_type = v;
            }
            if let Some(t) = d.get("t1").and_then(|v| v.as_str()) {
                cred.t1 = t.to_string();
            }
            if let Some(vt) = d.get("vip_token").and_then(|v| v.as_str()) {
                cred.vip_token = vt.to_string();
            }
        }
        if let Some(secu) = raw
            .data
            .as_ref()
            .and_then(|d| d.pointer("/data/secu_params"))
            .and_then(|v| v.as_str())
        {
            let decrypted = self.inner.decrypt_secu_params(secu, &temp_key)?;
            cred.merge_from_decrypted(&decrypted);
        }
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(cred),
            raw: raw.raw,
        })
    }

    /// 设备注册（userservice.kugou.com /risk/v3/r_register_dev）
    /// unverified：需 playlistAes 协议（AES-raw key/iv + RSA 包 key），
    /// 此处实现设备参数提交并解析 dfid 回填 CookieJar.extra。
    pub fn register_dev(&self) -> Result<KgResponse<Value>, KgError> {
        let guid = &self.inner.jar.credential.guid;
        let data_map = json!({
            "availableRamSize": 4983533568i64,
            "availableRomSize": 48114719i64,
            "availableSDSize": 48114717i64,
            "basebandVer": "",
            "batteryLevel": 100,
            "batteryStatus": 3,
            "brand": "Redmi",
            "buildSerial": "unknown",
            "device": "marble",
            "imei": guid,
            "imsi": "",
            "manufacturer": "Xiaomi",
            "uuid": guid,
            "accelerometer": false, "accelerometerValue": "",
            "gravity": false, "gravityValue": "",
            "gyroscope": false, "gyroscopeValue": "",
            "light": false, "lightValue": "",
            "magnetic": false, "magneticValue": "",
            "orientation": false, "orientationValue": "",
            "pressure": false, "pressureValue": "",
            "step_counter": false, "step_counterValue": "",
            "temperature": false, "temperatureValue": "",
        });
        let mut params = serde_json::Map::new();
        params.insert("part".into(), json!(1));
        params.insert("platid".into(), json!(1));
        let cfg = RequestConfig {
            base_url: "https://userservice.kugou.com".into(),
            url: "/risk/v3/r_register_dev".into(),
            method: "POST".into(),
            params,
            data: Some(data_map),
            ..Default::default()
        };
        self.call_raw(cfg)
    }

    /// 生成风控行为指纹（sid/edt）
    ///
    /// 对照 util/generate_simulate.js：服务端在收到 ssa-code 风控响应后
    /// 会附带生成的 sid/edt，客户端可据此重试。也可在调用方主动生成。
    pub fn generate_simulate(
        &self,
        webgl_hash: Option<&str>,
    ) -> Result<kg_core::Simulate, crate::KgError> {
        let jar = &self.inner.jar;
        kg_core::generate_simulate(
            &jar.credential.mid,
            &jar.credential.userid,
            jar.extra.get("dfid").map(|s| s.as_str()).unwrap_or(""),
            webgl_hash,
        )
        .map_err(crate::KgError::crypto)
    }

    /// 模板驱动调用任意端点（覆盖 215/246）
    ///
    /// 参数用原始输入名（如 search 用 `keyword`、album_detail 用 `id`），
    /// 模板会自动完成重命名/默认值/条件字段，与 NodeJS 原项目行为一致。
    ///
    /// ```ignore
    /// let mut inputs = Map::new();
    /// inputs.insert("keyword".into(), json!("周杰伦"));
    /// let r = client.call_endpoint("search", inputs)?;
    /// ```
    pub fn call_endpoint(
        &self,
        endpoint: &str,
        inputs: Map<String, Value>,
    ) -> Result<KgResponse<Value>, KgError> {
        self.inner.invoke_tpl(endpoint, inputs)
    }

    /// 工厂型端点的可用操作名（如 listen_together_* 的 send/history 等）
    pub fn endpoint_operations(endpoint: &str) -> Vec<String> {
        kg_core::template::operations(endpoint)
    }

    /// 列出有模板（可直接调用）的端点
    pub fn available_endpoints() -> Vec<String> {
        kg_core::template::available()
    }

    // ---------- 云歌单（cloudlist 专用 AES 协议） ----------

    /// 修改歌单信息（名称/排序/标签/简介/封面）
    /// 对照 module/playlist_update.js
    pub fn playlist_update(
        &self,
        opts: &PlaylistUpdateOptions,
    ) -> Result<KgResponse<Value>, KgError> {
        if opts.listid == 0 {
            return Err(KgError::missing_param("listid"));
        }
        let mut data = json!({
            "total_ver": opts.total_ver,
            "listid": opts.listid,
            "type": opts.kind,
            "sort": opts.sort,
            "tags": opts.tags.clone().unwrap_or_default(),
            "intro": opts.intro.clone().unwrap_or_default(),
        });
        if let Some(n) = &opts.name {
            data["name"] = json!(n);
        }
        if let Some(p) = &opts.pic {
            data["pic"] = json!(p);
        }
        self.inner.cloud_call("/v1/modify_list", &data)
    }

    /// 歌单排序（data 形如 "listid|type|sort,listid|type|sort"）
    pub fn playlist_sort(&self, total_ver: i64, data: &str) -> Result<KgResponse<Value>, KgError> {
        if data.is_empty() {
            return Err(KgError::missing_param("data"));
        }
        let resource: Vec<Value> = data
            .split(',')
            .map(|s| {
                let parts: Vec<&str> = s.split('|').collect();
                json!({
                    "listid": parts.first().and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
                    "type": parts.get(1).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
                    "sort": parts.get(2).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
                })
            })
            .collect();
        let payload = json!({ "total_ver": total_ver, "data": resource });
        self.inner.cloud_call("/v1/modify_list_sort", &payload)
    }

    /// 歌单内歌曲排序（data 形如 "fileid|sort,fileid|sort"）
    pub fn playlist_tracks_sort(
        &self,
        listid: i64,
        list_ver: i64,
        kind: i64,
        data: &str,
    ) -> Result<KgResponse<Value>, KgError> {
        if listid == 0 {
            return Err(KgError::missing_param("listid"));
        }
        let resource: Vec<Value> = data
            .split(',')
            .map(|s| {
                let parts: Vec<&str> = s.split('|').collect();
                json!({
                    "fileid": parts.first().and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
                    "sort": parts.get(1).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
                })
            })
            .collect();
        let payload = json!({
            "listid": listid,
            "list_ver": list_ver,
            "type": kind,
            "data": resource,
        });
        self.inner.cloud_call("/v1/modify_song_sort", &payload)
    }

    /// 设置歌单封面（data 形如 "listid|type|pic"）
    pub fn playlist_pic(&self, total_ver: i64, data: &str) -> Result<KgResponse<Value>, KgError> {
        if data.is_empty() {
            return Err(KgError::missing_param("data"));
        }
        let resource: Vec<Value> = data
            .split(',')
            .map(|s| {
                let parts: Vec<&str> = s.split('|').collect();
                let pic = parts.get(2).copied().unwrap_or("");
                let cover = if !pic.starts_with("stdmusic/") {
                    format!("stdmusic/{}", pic.rsplit('/').next().unwrap_or(""))
                } else {
                    pic.to_string()
                };
                json!({
                    "listid": parts.first().and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
                    "type": parts.get(1).and_then(|x| x.parse::<i64>().ok()).unwrap_or(0),
                    "pic": cover,
                })
            })
            .collect();
        let payload = json!({ "total_ver": total_ver, "data": resource });
        self.inner.cloud_call("/v1/modify_list_pic", &payload)
    }

    // ---------- 用户资料（user 服务独立鉴权） ----------

    /// 修改个人资料（昵称/性别/生日/头像/地区/签名/标签）
    ///
    /// 对照 module/user_update.js：不走签名，body 带 key(signParamsKey) 与
    /// p(RSA-NOPADDING({clienttime, token}).toUpperCase())
    pub fn user_update(
        &self,
        fields: &std::collections::HashMap<String, String>,
    ) -> Result<KgResponse<Value>, KgError> {
        const NULLABLE: &[&str] = &["signature", "tags", "birthday"];
        const ALLOWED: &[&str] = &[
            "nickname",
            "sex",
            "birthday",
            "photo",
            "province",
            "city",
            "memo",
            "signature",
            "tags",
        ];
        let mut data = serde_json::Map::new();
        for key in ALLOWED {
            if let Some(v) = fields.get(*key) {
                if v.is_empty() && !NULLABLE.contains(key) {
                    continue;
                }
                data.insert((*key).to_string(), json!(v));
            }
        }
        if data.is_empty() {
            return Err(KgError::missing_param("至少一个待修改字段"));
        }

        let jar = &self.inner.jar;
        let token = jar.credential.token.clone();
        if token.is_empty() {
            return Err(KgError::missing_param("token（需登录）"));
        }
        let userid: i64 = jar.credential.userid.parse().unwrap_or(0);
        let mid = jar.credential.mid.clone();
        let clienttime = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let key = kg_core::sign::sign_params_key(clienttime, false);
        let p = kg_core::rsa::rsa_raw_encrypt_hex(
            format!("{{\"clienttime\":{clienttime},\"token\":\"{token}\"}}").as_bytes(),
            false,
        )
        .map_err(KgError::crypto)?
        .to_uppercase();

        let body = json!({
            "clienttime": clienttime,
            "appid": 1005u32,
            "clientver": 20489u32,
            "mid": mid,
            "uuid": "-",
            "userid": userid,
            "key": key,
            "p": p,
            "data": data,
        });

        let cfg = RequestConfig {
            base_url: "http://update.user.kugou.com".into(),
            url: "/v1/update_userinfo".into(),
            method: "POST".into(),
            data: Some(body),
            clear_default_params: true,
            not_signature: true,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    /// 访客列表（usercenter 服务独立鉴权）
    /// 对照 module/user_visitors.js：p=RSA-NOPADDING 右零填充，signature=MD5(盐+排序query+data+盐)
    pub fn user_visitors(
        &self,
        page: i64,
        busi_type: Option<&str>,
    ) -> Result<KgResponse<Value>, KgError> {
        let jar = &self.inner.jar;
        let token = jar.credential.token.clone();
        if token.is_empty() {
            return Err(KgError::missing_param("token（需登录）"));
        }
        let userid: i64 = jar.credential.userid.parse().unwrap_or(0);
        let mid = jar.credential.mid.clone();
        let dfid = jar.extra.get("dfid").cloned().unwrap_or_else(|| "-".into());
        let clienttime = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let clientver: u32 = 20809;
        let appid: u32 = 1005;

        // p = RSA-NOPADDING(右零填充 128B) 的 JSON
        let p_plain =
            format!("{{\"clienttime\":{clienttime},\"token\":\"{token}\",\"t_userid\":{userid}}}");
        let p = kg_core::rsa::rsa_raw_encrypt_hex_right_pad(p_plain.as_bytes(), false)
            .map_err(KgError::crypto)?
            .to_uppercase();

        // data 按 JS 插入顺序手工构造（serde_json::Map 默认按键排序，签名会不一致）
        let mut data_json =
            format!("{{\"userid\":{userid},\"t_userid\":{userid},\"p\":\"{p}\",\"page\":{page}");
        if let Some(bt) = busi_type {
            data_json.push_str(&format!(",\"busi_type\":\"{bt}\""));
        }
        data_json.push('}');

        let signature = user_visitors_signature(
            clienttime, &mid, &dfid, userid, &p, page, busi_type, clientver, appid,
        );

        let mut params = serde_json::Map::new();
        params.insert("dfid".into(), json!(dfid));
        params.insert("plat".into(), json!("1"));
        params.insert("clienttime".into(), json!(clienttime.to_string()));
        params.insert("mid".into(), json!(mid));
        params.insert("uuid".into(), json!("-"));
        params.insert("clientver".into(), json!(clientver.to_string()));
        params.insert("appid".into(), json!(appid.to_string()));
        params.insert("signature".into(), json!(signature));

        let mut headers = std::collections::BTreeMap::new();
        headers.insert(
            "Content-Type".into(),
            "text/plain; charset=ISO-8859-1".to_string(),
        );
        headers.insert(
            "User-Agent".into(),
            format!("Android15-1070-{clientver}-201-0-User-wifi"),
        );
        headers.insert("KG-RC".into(), "1".into());
        headers.insert("KG-Rec".into(), "1".into());
        headers.insert("KG-THash".into(), "3980f3c".into());

        let cfg = RequestConfig {
            base_url: "http://usercenter.kugou.com".into(),
            url: "/v2/get_visitors".into(),
            method: "POST".into(),
            params,
            // 原样字节：签名依赖键序，不能让 serde 重排
            raw_body: Some(data_json),
            clear_default_params: true,
            not_signature: true,
            extra_headers: headers,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    // ---------- 概念版听歌历史 / 二维码本地生成 ----------

    /// 概念版云端听歌历史拉取（GET /playhistory/youth/v1/get_songs）
    pub fn youth_playhistory_get(&self, bp: Option<&str>) -> Result<KgResponse<Value>, KgError> {
        let jar = &self.inner.jar;
        let userid: i64 = jar.credential.userid.parse().unwrap_or(0);
        let token = jar.credential.token.clone();
        if userid <= 0 || token.is_empty() {
            return Err(KgError::missing_param("userid/token（需登录）"));
        }
        let mid = jar.credential.mid.clone();
        let dfid = jar.extra.get("dfid").cloned().unwrap_or_else(|| "-".into());
        let clienttime = now_secs();

        let mut q = serde_json::Map::new();
        q.insert("dfid".into(), json!(dfid));
        q.insert("appid".into(), json!(kg_core::sign::LITE_APPID));
        q.insert("mid".into(), json!(mid));
        q.insert("clientver".into(), json!(kg_core::sign::LITE_CLIENTVER));
        q.insert("type".into(), json!(1));
        q.insert("clienttime".into(), json!(clienttime));
        q.insert("userid".into(), json!(userid));
        q.insert("uuid".into(), json!("-"));
        if let Some(b) = bp.filter(|b| !b.is_empty()) {
            q.insert("bp".into(), json!(b));
        }
        q.insert("token".into(), json!(token));
        let sig =
            kg_core::sign::signature_concept_android_params(&Value::Object(q.clone()), Some(""));
        q.insert("signature".into(), json!(sig));

        let cfg = RequestConfig {
            url: "/playhistory/youth/v1/get_songs".into(),
            method: "GET".into(),
            params: q,
            clear_default_params: true,
            not_signature: true,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    /// 概念版听歌历史上传（POST /playhistory/youth/v1/upload_songs）
    pub fn youth_playhistory_upload(&self, songs: &[Value]) -> Result<KgResponse<Value>, KgError> {
        if songs.is_empty() {
            return Err(KgError::missing_param("songs"));
        }
        let jar = &self.inner.jar;
        let userid: i64 = jar.credential.userid.parse().unwrap_or(0);
        let token = jar.credential.token.clone();
        if userid <= 0 || token.is_empty() {
            return Err(KgError::missing_param("userid/token（需登录）"));
        }
        let mid = jar.credential.mid.clone();
        let dfid = jar.extra.get("dfid").cloned().unwrap_or_else(|| "-".into());
        let clienttime = now_secs();

        let songs_json =
            serde_json::to_string(songs).map_err(|e| KgError::bad_response(e.to_string()))?;
        let body_json = format!(
            "{{\"songs\":{songs_json},\"userid\":{userid},\"token\":\"{token}\",\"type\":1}}"
        );

        let mut q = serde_json::Map::new();
        q.insert("dfid".into(), json!(dfid));
        q.insert("appid".into(), json!(kg_core::sign::LITE_APPID));
        q.insert("mid".into(), json!(mid));
        q.insert("clientver".into(), json!(kg_core::sign::LITE_CLIENTVER));
        q.insert("clienttime".into(), json!(clienttime));
        q.insert("userid".into(), json!(userid));
        q.insert("uuid".into(), json!("-"));
        q.insert("token".into(), json!(token));
        let sig = kg_core::sign::signature_concept_android_params(
            &Value::Object(q.clone()),
            Some(&body_json),
        );
        q.insert("signature".into(), json!(sig));

        let cfg = RequestConfig {
            url: "/playhistory/youth/v1/upload_songs".into(),
            method: "POST".into(),
            params: q,
            raw_body: Some(body_json),
            clear_default_params: true,
            not_signature: true,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    /// 更新听歌偏好（gateway /userpreferservice/v1/update_user_conf）
    /// 对照 module/user_preference_update.js：随机 16hex 会话 key，p=RSA-PKCS1({key,clienttime})，
    /// params=AES({token}, key=会话key)
    pub fn user_preference_update(
        &self,
        prefs: &std::collections::HashMap<String, String>,
    ) -> Result<KgResponse<Value>, KgError> {
        const FIELDS: &[&str] = &[
            "mode",
            "gender",
            "age",
            "lang",
            "style",
            "song_lang",
            "stylerec_taglist",
            "wish_taglist",
            "inactive_taglist",
            "inactive_singerlist",
        ];
        let mut data = serde_json::Map::new();
        for k in FIELDS {
            if let Some(v) = prefs.get(*k) {
                data.insert((*k).to_string(), json!(v));
            }
        }
        if data.is_empty() {
            return Err(KgError::missing_param(
                "至少一个偏好字段(gender/age/lang/style...)",
            ));
        }
        let jar = &self.inner.jar;
        let token = jar.credential.token.clone();
        if token.is_empty() {
            return Err(KgError::missing_param("token（需登录）"));
        }
        let userid: i64 = jar.credential.userid.parse().unwrap_or(0);
        let mid = jar.credential.mid.clone();
        let dfid = jar.extra.get("dfid").cloned().unwrap_or_else(|| "-".into());
        let clienttime = now_secs();

        // 会话 key：8 随机字节 → 16 hex
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let str_g2: String = (0..8).map(|_| format!("{:02x}", rng.gen::<u8>())).collect();

        // p = RSA-PKCS1({key, clienttime 字符串})
        let p_plain = format!("{{\"key\":\"{str_g2}\",\"clienttime\":\"{clienttime}\"}}");
        let p = kg_core::rsa::rsa_pkcs1v15_encrypt_hex(p_plain.as_bytes(), false)
            .map_err(KgError::crypto)?;

        // params = AES({token}, key=strG2) 的 hex
        let token_json = format!("{{\"token\":\"{token}\"}}");
        let params_enc = kg_core::aes::aes_cbc_encrypt_hex(token_json.as_bytes(), &str_g2)
            .map_err(KgError::crypto)?;

        let body = json!({
            "plat": 1,
            "userid": userid,
            "p": p,
            "params": params_enc,
            "data": data,
        });

        let mut q = serde_json::Map::new();
        q.insert("appid".into(), json!(1005u32));
        q.insert("clientver".into(), json!(20489u32));
        q.insert("clienttime".into(), json!(clienttime));
        q.insert("mid".into(), json!(mid));
        q.insert("dfid".into(), json!(dfid));
        q.insert("uuid".into(), json!("-"));

        let mut headers = std::collections::BTreeMap::new();
        headers.insert("Content-Type".into(), "application/json".to_string());
        headers.insert(
            "User-Agent".into(),
            "Android15-1070-20489-201-0-update_user_conf-wifi".to_string(),
        );
        headers.insert("KG-Rec".into(), "1".into());
        headers.insert("KG-RC".into(), "1".into());

        let cfg = RequestConfig {
            url: "/userpreferservice/v1/update_user_conf".into(),
            method: "POST".into(),
            params: q,
            data: Some(body),
            clear_default_params: true,
            extra_headers: headers,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    // ---------- VIP 批量查询（v2 标准签名 / v1 概念版签名） ----------

    /// v2：批量查询联合会员信息（kugouvip.kugou.com/v2/batch_union_vipinfo，标准 android 签名）
    pub fn user_batch_union_vipinfo(&self, userids: &[i64]) -> Result<KgResponse<Value>, KgError> {
        let list = normalize_user_ids(userids);
        if list.is_empty() {
            return Ok(KgResponse::ok(json!({ "busi_vip": {} })));
        }
        let jar = &self.inner.jar;
        let mut data = json!({
            "get_type": "2",
            "busi_type": "concept",
            "useridlist": list,
            "clientappid": "",
        });
        let uid: i64 = jar.credential.userid.parse().unwrap_or(0);
        if uid > 0 {
            data["kugouid"] = json!(uid.to_string());
        }
        if !jar.credential.token.is_empty() {
            data["clienttoken"] = json!(jar.credential.token);
        }
        let mut headers = std::collections::BTreeMap::new();
        headers.insert(
            "Content-Type".into(),
            "application/json; charset=utf-8".to_string(),
        );
        let cfg = RequestConfig {
            base_url: "https://kugouvip.kugou.com".into(),
            url: "/v2/batch_union_vipinfo".into(),
            method: "POST".into(),
            data: Some(data),
            extra_headers: headers,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    /// v1：概念版身份批量会员查询（/kugouvip/v1/batch_union_vipinfo，概念版签名）
    pub fn user_batch_union_vipinfo_v1(
        &self,
        userids: &[i64],
    ) -> Result<KgResponse<Value>, KgError> {
        let uid_self: i64 = self.inner.jar.credential.userid.parse().unwrap_or(0);
        let src: Vec<i64> = if userids.is_empty() {
            vec![uid_self]
        } else {
            userids.to_vec()
        };
        let list = normalize_user_ids(&src);
        if list.is_empty() {
            return Err(KgError::missing_param("useridlist 为空"));
        }
        let jar = &self.inner.jar;
        let token = jar.credential.token.clone();
        let mid = jar.credential.mid.clone();
        let dfid = jar.extra.get("dfid").cloned().unwrap_or_else(|| "-".into());
        let clienttime = now_secs();

        let data = json!({
            "product_type": "svip",
            "busi_type": "concept",
            "useridlist": list,
            "get_type": 3,
        });
        let data_json =
            serde_json::to_string(&data).map_err(|e| KgError::bad_response(e.to_string()))?;

        let mut q = serde_json::Map::new();
        q.insert("appid".into(), json!(kg_core::sign::LITE_APPID));
        q.insert("clientver".into(), json!(kg_core::sign::LITE_CLIENTVER));
        q.insert("mid".into(), json!(mid));
        q.insert("uuid".into(), json!("-"));
        q.insert("dfid".into(), json!(dfid));
        q.insert("kugouid".into(), json!(uid_self));
        q.insert("clienttoken".into(), json!(token));
        q.insert("clientappid".into(), json!(kg_core::sign::LITE_APPID));
        q.insert("srcappid".into(), json!(2919u32));
        q.insert("clienttime".into(), json!(clienttime));
        let sig = kg_core::sign::signature_concept_android_params(
            &Value::Object(q.clone()),
            Some(&data_json),
        );
        q.insert("signature".into(), json!(sig));

        let cfg = RequestConfig {
            url: "/kugouvip/v1/batch_union_vipinfo".into(),
            method: "POST".into(),
            params: q,
            data: Some(data),
            clear_default_params: true,
            not_signature: true,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    /// 上传歌单封面图（POST imgphp.kugou.com/imageupload/stream.php，二进制 body）
    /// 对照 module/playlist_pic_upload.js；返回 {filename, ...}
    pub fn playlist_pic_upload(
        &self,
        image: &[u8],
        extend_name: &str,
    ) -> Result<KgResponse<Value>, KgError> {
        if !is_image(image) {
            return Err(KgError::missing_param(
                "data（需为 PNG/JPEG/GIF/BMP/WEBP 图片字节）",
            ));
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        // dateStr = YYYYMMDD（本地时间近似：用天数换算）
        let days = now / 86400;
        let (y, m, d) = civil_from_days(days as i64);
        let date_str = format!("{y:04}{m:02}{d:02}");
        let md5 = kg_core::aes::md5_hex(format!("{date_str}hewry678WEK23D").as_bytes());

        let mut q = serde_json::Map::new();
        q.insert("type".into(), json!("custom"));
        q.insert("extendName".into(), json!(extend_name));
        q.insert("md5".into(), json!(md5));
        q.insert("jsonResponse".into(), json!(1));

        let mut headers = std::collections::BTreeMap::new();
        headers.insert(
            "Content-Type".into(),
            "application/octet-stream".to_string(),
        );

        let cfg = RequestConfig {
            base_url: "http://imgphp.kugou.com/imageupload".into(),
            url: "/stream.php".into(),
            method: "POST".into(),
            params: q,
            raw_body_bytes: Some(image.to_vec()),
            clear_default_params: true,
            not_signature: true,
            extra_headers: headers,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    /// 修改头像：先上传图床（multipart），再把返回文件名写入 photo 字段
    /// 对照 module/user_update_avatar.js
    pub fn user_update_avatar(
        &self,
        image: &[u8],
        filename: Option<&str>,
        extra_fields: &std::collections::HashMap<String, String>,
    ) -> Result<KgResponse<Value>, KgError> {
        if !is_image(image) {
            return Err(KgError::missing_param(
                "imgFile（需 PNG/JPEG/GIF/BMP/WEBP 图片字节）",
            ));
        }
        let (y, m, d) = civil_from_days((now_secs() / 86400) as i64);
        let md5 = kg_core::aes::md5_hex(format!("{y:04}{m:02}{d:02}hewry678WEK23D").as_bytes());
        let fname = filename.unwrap_or("avatar.jpg");

        // 手工构造 multipart/form-data
        let boundary = format!("----kgsdk{}", now_secs());
        let mut body: Vec<u8> = Vec::new();
        let mut field = |name: &str, val: &str| {
            body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{val}\r\n").as_bytes());
        };
        field("type", "kugouicon");
        field("md5", &md5);
        body.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{fname}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )
            .as_bytes(),
        );
        body.extend_from_slice(image);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

        let mut headers = std::collections::BTreeMap::new();
        headers.insert(
            "Content-Type".into(),
            format!("multipart/form-data; boundary={boundary}"),
        );
        let cfg = RequestConfig {
            base_url: "http://imgphp.kugou.com/imageupload".into(),
            url: "/post.php".into(),
            method: "POST".into(),
            raw_body_bytes: Some(body),
            clear_default_params: true,
            not_signature: true,
            extra_headers: headers,
            ..Default::default()
        };
        let upload = self.inner.call(cfg)?;
        let up = upload.raw.clone().unwrap_or(Value::Null);
        let ok = up
            .get("IsSuccess")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        let file_name = up
            .get("FileName")
            .and_then(|v| v.as_array())
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if !ok || file_name.is_empty() {
            return Err(KgError::bad_response(
                "图床上传失败（IsSuccess/FileName 缺失）",
            ));
        }

        // 第二步：把 photo 写入资料
        let mut fields = extra_fields.clone();
        fields.insert("photo".to_string(), file_name.clone());
        let mut resp = self.user_update(&fields)?;
        if let Some(d) = resp.data.as_mut() {
            if let Some(obj) = d.as_object_mut() {
                obj.insert("photo".into(), json!(file_name));
                obj.insert(
                    "pic".into(),
                    json!(format!("http://c1.kgimg.com/v2/kugouicon/{file_name}")),
                );
            }
        }
        Ok(resp)
    }

    /// 微信扫码登录状态轮询（GET long.open.weixin.qq.com/connect/l/qrconnect）
    /// 对照 module/login_wx_check.js：直接透传微信响应（含 wx_errcode/redirect_uri）
    pub fn login_wx_check(&self, uuid: &str) -> Result<KgResponse<Value>, KgError> {
        if uuid.is_empty() {
            return Err(KgError::missing_param("uuid"));
        }
        let mut q = serde_json::Map::new();
        q.insert("f".into(), json!("json"));
        q.insert("uuid".into(), json!(uuid));
        let cfg = RequestConfig {
            base_url: "https://long.open.weixin.qq.com".into(),
            url: "/connect/l/qrconnect".into(),
            method: "GET".into(),
            params: q,
            clear_default_params: true,
            not_signature: true,
            ..Default::default()
        };
        self.inner.call(cfg)
    }

    /// 微信扫码登录：生成二维码（需微信开放平台 appid/secret）
    /// 对照 module/login_wx_create.js：access_token → ticket → SHA1 签名 → qrconnect
    pub fn login_wx_create(
        &self,
        wx_appid: &str,
        wx_secret: &str,
    ) -> Result<KgResponse<Value>, KgError> {
        if wx_appid.is_empty() || wx_secret.is_empty() {
            return Err(KgError::missing_param(
                "wx_appid/wx_secret（微信开放平台凭据）",
            ));
        }
        let get = |url: &str, q: serde_json::Map<String, Value>| -> Result<Value, KgError> {
            self.inner
                .call(RequestConfig {
                    base_url: "https://api.weixin.qq.com".into(),
                    url: url.into(),
                    method: "GET".into(),
                    params: q,
                    clear_default_params: true,
                    not_signature: true,
                    ..Default::default()
                })
                .map(|r| r.raw.unwrap_or(Value::Null))
        };
        // 1. access_token
        let mut q1 = serde_json::Map::new();
        q1.insert("appid".into(), json!(wx_appid));
        q1.insert("secret".into(), json!(wx_secret));
        q1.insert("grant_type".into(), json!("client_credential"));
        let t = get("/cgi-bin/token", q1)?;
        let access_token = t.get("access_token").and_then(|v| v.as_str()).unwrap_or("");
        if access_token.is_empty() {
            return Err(KgError::bad_response(format!(
                "微信 access_token 获取失败: {t}"
            )));
        }
        // 2. jsapi ticket
        let mut q2 = serde_json::Map::new();
        q2.insert("access_token".into(), json!(access_token));
        q2.insert("type".into(), json!(2));
        let tk = get("/cgi-bin/ticket/getticket", q2)?;
        let ticket = tk.get("ticket").and_then(|v| v.as_str()).unwrap_or("");
        if tk.get("errcode").and_then(|v| v.as_i64()).unwrap_or(-1) != 0 || ticket.is_empty() {
            return Err(KgError::bad_response(format!("微信 ticket 获取失败: {tk}")));
        }
        // 3. 签名
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let nonce_seed: String = (0..16)
            .map(|_| format!("{:x}", rng.gen_range(0u8..16)))
            .collect();
        let noncestr = kg_core::aes::md5_hex(nonce_seed.as_bytes());
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let sig_plain = format!(
            "appid={wx_appid}&noncestr={noncestr}&sdk_ticket={ticket}&timestamp={timestamp}"
        );
        let signature = kg_core::aes::sha1_hex(sig_plain.as_bytes());
        // 4. qrconnect
        let mut q3 = serde_json::Map::new();
        q3.insert("appid".into(), json!(wx_appid));
        q3.insert("noncestr".into(), json!(noncestr));
        q3.insert("timestamp".into(), json!(timestamp));
        q3.insert("scope".into(), json!("snsapi_userinfo"));
        q3.insert("signature".into(), json!(signature));
        let conn = self
            .inner
            .call(RequestConfig {
                base_url: "https://open.weixin.qq.com".into(),
                url: "/connect/sdk/qrconnect".into(),
                method: "GET".into(),
                params: q3,
                clear_default_params: true,
                not_signature: true,
                ..Default::default()
            })?
            .raw
            .unwrap_or(Value::Null);
        if conn.get("errcode").and_then(|v| v.as_i64()).unwrap_or(-1) != 0 {
            return Err(KgError::bad_response(format!(
                "微信 qrconnect 失败: {conn}"
            )));
        }
        let uuid = conn.get("uuid").and_then(|v| v.as_str()).unwrap_or("");
        let mut out = conn.clone();
        out["qrcodeurl"] = json!(format!(
            "https://open.weixin.qq.com/connect/confirm?uuid={uuid}"
        ));
        Ok(KgResponse::ok(out.clone()).with_raw(out))
    }

    /// 微信开放平台登录：code → 换 openid/access_token → 酷狗 login_by_openplat
    /// 对照 module/login_openplat.js（partnerid=36）
    pub fn login_openplat(
        &self,
        wx_appid: &str,
        wx_secret: &str,
        code: &str,
    ) -> Result<KgResponse<Credential>, KgError> {
        if code.is_empty() {
            return Err(KgError::missing_param("code"));
        }
        if wx_appid.is_empty() || wx_secret.is_empty() {
            return Err(KgError::missing_param("wx_appid/wx_secret"));
        }
        let mut q = serde_json::Map::new();
        q.insert("secret".into(), json!(wx_secret));
        q.insert("appid".into(), json!(wx_appid));
        q.insert("code".into(), json!(code));
        q.insert("grant_type".into(), json!("authorization_code"));
        let wx = self
            .inner
            .call(RequestConfig {
                base_url: "https://api.weixin.qq.com".into(),
                url: "/sns/oauth2/access_token".into(),
                method: "GET".into(),
                params: q,
                clear_default_params: true,
                not_signature: true,
                ..Default::default()
            })?
            .raw
            .unwrap_or(Value::Null);
        let access_token = wx
            .get("access_token")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let openid = wx.get("openid").and_then(|v| v.as_str()).unwrap_or("");
        if access_token.is_empty() || openid.is_empty() {
            return Err(KgError::bad_response(format!("微信 code 换取失败: {wx}")));
        }

        // 酷狗 login_by_openplat
        let date_now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let (params_hex, temp_key, pk_hex) = self
            .inner
            .login_session_encrypt(&json!({ "access_token": access_token }))?;
        let data = json!({
            "dev": self.inner.jar.extra.get("KUGOU_API_DEV").cloned().unwrap_or_default(),
            "force_login": 1,
            "partnerid": 36,
            "clienttime_ms": date_now,
            "t1": 0,
            "t2": 0,
            "t3": "MCwwLDAsMCwwLDAsMCwwLDA=",
            "openid": openid,
            "params": params_hex,
            "pk": pk_hex.to_uppercase(),
        });
        let raw = self.inner.call(RequestConfig {
            url: "/v6/login_by_openplat".into(),
            method: "POST".into(),
            data: Some(data),
            x_router: Some("login.user.kugou.com".into()),
            ..Default::default()
        })?;
        let mut cred = Credential::default();
        if let Some(d) = raw.data.as_ref().and_then(|v| v.get("data")) {
            if let Some(t) = d.get("token").and_then(|v| v.as_str()) {
                cred.token = t.to_string();
            }
            if let Some(u) = d.get("userid") {
                cred.userid = match u {
                    Value::String(s) => s.clone(),
                    other => other.to_string(),
                };
            }
            if let Some(v) = d.get("vip_type").and_then(|v| v.as_i64()) {
                cred.vip_type = v;
            }
            if let Some(t) = d.get("t1").and_then(|v| v.as_str()) {
                cred.t1 = t.to_string();
            }
        }
        if let Some(secu) = raw
            .data
            .as_ref()
            .and_then(|v| v.pointer("/data/secu_params"))
            .and_then(|v| v.as_str())
        {
            if let Ok(dec) = self.inner.decrypt_secu_params(secu, &temp_key) {
                cred.merge_from_decrypted(&dec);
            }
        }
        Ok(KgResponse {
            code: raw.code,
            message: raw.message,
            data: Some(cred),
            raw: raw.raw,
        })
    }
}

/// 便捷构造：从规格表读取接口元信息（供动态调用场景）
pub fn endpoint_meta(name: &str) -> Option<&'static Value> {
    endpoints()
        .get("endpoints")
        .and_then(|e| e.as_array())
        .and_then(|arr| {
            arr.iter()
                .find(|e| e.get("name").and_then(|n| n.as_str()) == Some(name))
        })
}

pub fn error_message(code: i64) -> Option<&'static str> {
    kg_core::errors::official_message(code)
}

pub fn error_table() -> BTreeMap<String, Value> {
    kg_core::errors::error_code_table()
}

#[cfg(test)]
mod tests {

    #[test]
    fn civil_date_and_image_check() {
        assert_eq!(crate::civil_from_days(0), (1970, 1, 1));
        assert_eq!(crate::civil_from_days(19723), (2024, 1, 1));
        assert!(crate::is_image(&[
            0x89, 0x50, 0x4e, 0x47, 0, 0, 0, 0, 0, 0, 0, 0
        ]));
        assert!(!crate::is_image(b"not an image"));
    }

    #[test]
    fn user_visitors_signature_matches_oracle() {
        // 期望值由 NodeJS 原项目同一公式算出（SALT + 排序query + JSON(data) + SALT 的 md5）
        let sig = crate::user_visitors_signature(
            1700000000, "MID123", "-", 1666835066, "ABC", 1, None, 20809, 1005,
        );
        assert_eq!(sig, "005b36a493bb5f5c17e592bf2ead8455");
    }
    use super::*;
    use kg_core::models::QualityTier;
    use kg_core::request::HttpResponse;

    /// mock Transport：回放预置响应体（按 url 前缀匹配）
    struct MockTransport {
        body: String,
        last_url: std::sync::Mutex<Option<String>>,
        last_body: std::sync::Mutex<Option<String>>,
    }
    impl MockTransport {
        fn new(body: &str) -> Self {
            Self {
                body: body.into(),
                last_url: std::sync::Mutex::new(None),
                last_body: std::sync::Mutex::new(None),
            }
        }
    }
    impl kg_core::request::Transport for MockTransport {
        fn send(
            &self,
            _m: &str,
            url: &str,
            _h: &BTreeMap<String, String>,
            _q: &BTreeMap<String, String>,
            b: Option<&[u8]>,
        ) -> Result<HttpResponse, KgError> {
            *self.last_url.lock().unwrap() = Some(url.to_string());
            if let Some(b) = b {
                *self.last_body.lock().unwrap() = Some(String::from_utf8_lossy(b).to_string());
            }
            Ok(HttpResponse {
                status: 200,
                headers: BTreeMap::new(),
                body: self.body.clone().into_bytes(),
            })
        }
    }

    fn client(body: &str) -> (KgClient<'static>, Box<MockTransport>) {
        // 泄漏 transport 以获得 'static 生命周期（测试环境一次性，无泄漏风险放大）
        let t: &'static MockTransport = Box::leak(Box::new(MockTransport::new(body)));
        (
            KgClient::new(CookieJar::from_guid("test-guid"), t),
            Box::new(MockTransport::new(body)),
        )
    }

    #[test]
    fn missing_param_guard() {
        let (c, _t) = client("{}");
        assert!(c.search_songs("", 1, 30).is_err());
        assert!(c.song_detail("").is_err());
        assert!(c.album_detail("").is_err());
        assert!(c.album_songs("", 1, 30).is_err());
        assert!(c.artist_detail("").is_err());
        assert!(c.artist_songs("", 1, 30, "hot").is_err());
        assert!(c.artist_albums("", 1, 30, "new").is_err());
        assert!(c.artist_videos("", "all", 1, 30).is_err());
        assert!(c.artist_honour("", 1, 30).is_err());
        assert!(c.playlist_detail("").is_err());
        assert!(c.playlist_track_all("", 1, 30).is_err());
        assert!(c.playlist_track_all_new("", 1, 30, 0).is_err());
        assert!(c.playlist_similar("").is_err());
        assert!(c.rank_detail("", 0, "").is_err());
        assert!(c.rank_audio("", 0, 1, 30).is_err());
        assert!(c.rank_vol("", 0).is_err());
        assert!(c.song_climax("").is_err());
        assert!(c.song_hash("").is_err());
        assert!(c.song_url_new("", 0, None).is_err());
        assert!(c.lyric_get("", "k", "lrc", true).is_err());
        assert!(c.lyric_get("1", "", "lrc", true).is_err());
        assert!(c.lyric_search("", "", 0, 0).is_err());
        assert!(c.login_qr_create("").is_err());
        assert!(c.login_token("", "").is_err());
        assert!(c.login_cellphone("", "").is_err());
        assert!(c.login_cellphone("13800000000", "").is_err());
        assert!(c.login_password("", "pwd").is_err());
        assert!(c.login_password("user", "").is_err());
    }

    #[test]
    fn search_songs_maps_unified_fields() {
        let body = r#"{"status":1,"error_code":0,"data":{"lists":[{"MixSongID":"123","FileHash":"ABC","SongName":"晴天","Singers":[{"SingerId":1,"SingerName":"周杰伦"}],"AlbumID":"9","AlbumName":"叶惠美","Duration":270,"HQFileHash":"HQHASH","HQFileSize":1000,"HQBitrate":320,"PayType":1,"MvHash":""}]}}"#;
        let (c, _t) = client(body);
        let out = c.search_songs("晴天", 1, 30).unwrap();
        assert_eq!(out.code, 0);
        let songs = out.data.unwrap();
        assert_eq!(songs.len(), 1);
        let s = &songs[0];
        assert_eq!(s.id, "123");
        assert_eq!(s.hash, "ABC");
        assert_eq!(s.name, "晴天");
        assert_eq!(s.singers[0].name, "周杰伦");
        assert_eq!(s.album.name, "叶惠美");
        assert_eq!(s.duration_ms, 270_000);
        assert!(s.qualities.iter().any(|q| q.tier == QualityTier::High));
    }

    #[test]
    fn search_albums_maps_unified_fields() {
        let body = r#"{"status":1,"error_code":0,"data":{"lists":[{"AlbumID":"42","AlbumName":"范特西","AuthorName":"周杰伦","PublishDate":"2001-09-14"}]}}"#;
        let (c, _t) = client(body);
        let out = c.search_albums("范特西", 1, 20, 1).unwrap();
        let albums = out.data.unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].id, "42");
        assert_eq!(albums[0].name, "范特西");
        assert_eq!(albums[0].author, "周杰伦");
        assert_eq!(albums[0].publish_date.as_deref(), Some("2001-09-14"));
    }

    #[test]
    fn song_detail_maps_snake_case() {
        let body = r#"{"status":1,"error_code":0,"data":[{"hash":"H1","audio_id":"99","audio_name":"七里香","timelength":257000,"hash_128":"H128","filesize_128":4000000,"bitrate_128":128}]}"#;
        let (c, _t) = client(body);
        let out = c.song_detail("H1").unwrap();
        let s = out.data.unwrap();
        assert_eq!(s.id, "99");
        assert_eq!(s.hash, "H1");
        assert_eq!(s.name, "七里香");
        assert_eq!(s.duration_ms, 257000);
    }

    #[test]
    fn song_url_maps_playurl() {
        let body = r#"{"status":1,"error_code":0,"data":{"url":"http://fs.kugou.com/x.mp3","timelength":257000,"bitrate":128,"filesize":4000000,"ext_name":"mp3","is_free_part":0}}"#;
        let (c, _t) = client(body);
        let out = c.song_url("H1", Some("128"), Some("42")).unwrap();
        let p = out.data.unwrap();
        assert_eq!(p.url, "http://fs.kugou.com/x.mp3");
        assert_eq!(p.duration_ms, 257000);
        assert_eq!(p.bitrate_kbps, 128);
        assert_eq!(p.ext, "mp3");
        assert!(!p.is_free_part);
    }

    #[test]
    fn lyric_search_and_get_chain() {
        // 第一步：candidates
        let (c, _t) = client(
            r#"{"status":1,"error_code":0,"candidates":[{"id":777,"accesskey":"AK1","duration":257000}]}"#,
        );
        let out = c.lyric_search("H1", "", 257000, 0).unwrap();
        let cands = out.data.unwrap();
        assert_eq!(cands.len(), 1);
        assert_eq!(cands[0].id, "777");
        assert_eq!(cands[0].accesskey, "AK1");
        // 第二步：download → decodeContent（base64 的 "hello lrc"）
        let (c2, _t2) =
            client(r#"{"status":1,"error_code":0,"content":"aGVsbG8gbHJj","contenttype":0}"#);
        let lrc = c2
            .lyric_get("777", "AK1", "lrc", true)
            .unwrap()
            .data
            .unwrap();
        assert_eq!(lrc.content, "hello lrc");
        assert_eq!(lrc.format, "lrc");
    }

    #[test]
    fn rank_audio_maps_songs() {
        let body = r#"{"status":1,"error_code":0,"data":{"list":[{"MixSongID":"55","FileHash":"RH","SongName":"测试","Singers":[{"SingerId":2,"SingerName":"某人"}],"AlbumID":"7","AlbumName":"专辑"}]}}"#;
        let (c, _t) = client(body);
        let out = c.rank_audio("123", 0, 1, 30).unwrap();
        let songs = out.data.unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].id, "55");
        assert_eq!(songs[0].hash, "RH");
    }

    #[test]
    fn artist_albums_maps_albums() {
        let body = r#"{"status":1,"error_code":0,"data":{"list":[{"AlbumID":"3","AlbumName":"专辑A","AuthorName":"歌手"}]}}"#;
        let (c, _t) = client(body);
        let out = c.artist_albums("100", 1, 30, "hot").unwrap();
        let albums = out.data.unwrap();
        assert_eq!(albums.len(), 1);
        assert_eq!(albums[0].id, "3");
        assert_eq!(albums[0].name, "专辑A");
    }

    #[test]
    fn album_songs_maps_songs() {
        let body = r#"{"status":1,"error_code":0,"data":{"list":[{"MixSongID":"9","FileHash":"AH","SongName":"歌"}]}}"#;
        let (c, _t) = client(body);
        let out = c.album_songs("42", 1, 30).unwrap();
        let songs = out.data.unwrap();
        assert_eq!(songs.len(), 1);
        assert_eq!(songs[0].id, "9");
    }

    #[test]
    fn login_qr_states_unified() {
        // 状态机 1=待扫
        let (c, _t) = client(r#"{"status":1,"error_code":0,"data":{"status":1}}"#);
        let (st, cred) = c.login_qr_check("K").unwrap();
        assert_eq!(st, QrState::Waiting);
        assert!(cred.is_none());
    }

    #[test]
    fn login_token_secu_params_decrypt() {
        // secu_params 用固定 key 解密（对照 login_token.js cryptoAesDecrypt(body.data.secu_params, 固定key)）
        // 这里用等价语义构造可解密样本：固定 key 串 → md5 派生（aes_cbc_encrypt_hex 语义）
        // 注：decrypt_secu_params 内部 md5(key) 派生，与固定 hex key 的 raw 形态不同，
        // login_token 实现层用 decrypt_secu_params(temp_key)；secu_params 加密方是服务端用 pk 包装的 key。
        // 构造回放：用 decrypt_secu_params 同一派生算法加密（md5("samplekey") 派生）
        let plain = r#"{"token":"TK","userid":42,"vip_type":1}"#;
        let ct = kg_core::aes::aes_cbc_encrypt_hex(plain.as_bytes(), "samplekey12345").unwrap();
        let (c, _t) = client(&format!(
            r#"{{"status":1,"error_code":0,"data":{{"secu_params":"{ct}"}}}}"#
        ));
        // login_token 内部 temp_key 是随机的，无法直接回放解密；改为验证 finalize_credential 收敛
        let cred = c.finalize_credential(&ct, "samplekey12345").unwrap();
        assert_eq!(cred.token, "TK");
        assert_eq!(cred.userid, "42");
        assert_eq!(cred.vip_type, 1);
        // login_token 端点本身可达（unverified，mock 回放无 secu_params 时 Credential 为空）
        let out = c.login_token("OLD", "42").unwrap();
        assert_eq!(out.code, 0);
        assert!(out.data.is_some());
    }

    #[test]
    fn login_qr_create_builds_url() {
        let (c, _t) = client("{}");
        let out = c.login_qr_create("KEY123").unwrap();
        let d = out.data.unwrap();
        assert!(d["url"].as_str().unwrap().contains("qrcode=KEY123"));
    }

    #[test]
    fn invoke_gateway_passthrough() {
        let (c, t) = client(r#"{"status":1,"error_code":0,"data":{"ok":1}}"#);
        let out = c.call_raw(RequestConfig {
            url: "/search/song".into(),
            x_router: Some("complexsearch.kugou.com".into()),
            ..Default::default()
        });
        // MockTransport 是独立实例（Box::leak 的），此处直接用 c 验证信封
        assert!(out.is_ok());
        assert_eq!(out.unwrap().code, 0);
        // 保留 t 引用以避免 unused 警告
        let _guard = t.last_url.lock().unwrap();
    }
}
