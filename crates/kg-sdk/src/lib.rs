//! kg-sdk — 统一字段 SDK 门面
//!
//! 提供统一字段（models::Song/Album/PlayUrl/Credential）+ 统一错误信封的
//! 高层 API。接口规格由 spec/endpoints.json 驱动（include_str! 编译期内嵌）。
//! 传输由调用方注入（原生 Transport trait），kg-transport 提供默认 reqwest 实现。

use kg_core::models::{Album, Credential, PlayUrl, QrState, Song};
use kg_core::request::{Client, CookieJar, RequestConfig};
use kg_core::KgResponse;
use serde_json::{json, Value};
use std::collections::BTreeMap;

pub const ENDPOINTS_JSON: &str = include_str!("../../../spec/endpoints.json");
pub const ERRORS_JSON: &str = include_str!("../../../spec/errors.json");

pub use kg_core::KgError;

/// 规格表（编译期嵌入，运行时只读）
pub fn endpoints() -> &'static Value {
    use std::sync::OnceLock;
    static ENDPOINTS: OnceLock<Value> = OnceLock::new();
    ENDPOINTS.get_or_init(|| serde_json::from_str(ENDPOINTS_JSON).expect("endpoints.json valid"))
}

/// 高层客户端：注入 Transport，暴露统一字段 API
pub struct KgClient<'a> {
    inner: Client<'a>,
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
        let cfg = RequestConfig {
            url: "/search".into(),
            x_router: Some("complexsearch.kugou.com".into()),
            params,
            ..Default::default()
        };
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
