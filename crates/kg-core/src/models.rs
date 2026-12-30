//! 统一字段模型 — 把酷狗客户端直出的魔法字段收敛为规范命名
//!
//! 来源映射（实测样本）：
//! - search: PascalCase（SongID/FileHash/HQFileHash/Singers/AlbumID...）
//! - audio/detail 等: snake_case（hash_128/timelength_128/filesize_128...）
//!   音质字段统一竖表化: qualities[] { tier, hash, size, bitrate, need_vip }

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// JSON 数值兼容读取：数字或字符串数字（酷狗响应两种形态并存）
fn num_i64(x: &Value) -> Option<i64> {
    x.as_i64()
        .or_else(|| x.as_str().and_then(|s| s.parse::<i64>().ok()))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Quality {
    pub tier: QualityTier,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate_kbps: Option<i64>,
    #[serde(default)]
    pub need_vip: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ext: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum QualityTier {
    #[default]
    Standard, // 128k
    High,       // 320k
    Super,      // 高码率
    Lossless,   // 无损 flac
    Hires,      // Hi-Res / APE
    Multitrack, // 多音轨（trans_param.hash_multitrack / quality=multitrack）
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Singer {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AlbumRef {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Song {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub hash: String, // 128k hash（播放链接主键）
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub singers: Vec<Singer>,
    #[serde(default)]
    pub album: AlbumRef,
    #[serde(default)]
    pub duration_ms: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publish_date: Option<String>,
    #[serde(default)]
    pub qualities: Vec<Quality>,
    #[serde(default)]
    pub has_mv: bool,
    #[serde(default)]
    pub is_vip: bool,
}

/// 多音轨 hash：search/rank 在 trans_param.hash_multitrack，部分响应在顶层 hash_multitrack
fn multitrack_hash(v: &Value) -> Option<String> {
    v.pointer("/trans_param/hash_multitrack")
        .and_then(|x| x.as_str())
        .or_else(|| v.get("hash_multitrack").and_then(|x| x.as_str()))
        .filter(|x| !x.is_empty())
        .map(String::from)
}

impl Song {
    /// 从 search 响应的单条（PascalCase）转换
    pub fn from_search_item(v: &Value) -> Song {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
        let i = |k: &str| v.get(k).and_then(num_i64).unwrap_or(0);
        let singers = match v.get("Singers") {
            Some(Value::Array(arr)) => arr
                .iter()
                .map(|s| Singer {
                    id: s
                        .get("SingerId")
                        .and_then(num_i64)
                        .or_else(|| s.get("id").and_then(num_i64))
                        .or_else(|| s.get("singer_id").and_then(num_i64))
                        .map(|x| x.to_string())
                        .unwrap_or_default(),
                    name: s
                        .get("SingerName")
                        .and_then(|x| x.as_str())
                        .or_else(|| s.get("name").and_then(|x| x.as_str()))
                        .unwrap_or_default()
                        .to_string(),
                })
                .collect(),
            _ => {
                // oracle 实测：search 响应无 Singers 数组，SingerId 是数组（如 [3520]）
                let sid = v
                    .get("SingerId")
                    .and_then(|x| x.as_array())
                    .and_then(|a| a.first())
                    .and_then(|x| x.as_i64())
                    .or_else(|| v.get("SingerId").and_then(num_i64))
                    .unwrap_or(0);
                vec![Singer {
                    id: sid.to_string(),
                    name: s("SingerName").unwrap_or_default(),
                }]
            }
        };
        let mut qualities = Vec::new();
        for (tier, prefix) in [
            (QualityTier::Standard, ""),
            (QualityTier::High, "HQ"),
            (QualityTier::Super, "Super"),
            (QualityTier::Lossless, "SQ"),
        ] {
            let hash_key = format!("{prefix}FileHash");
            if let Some(h) = s(&hash_key).filter(|x| !x.is_empty()) {
                qualities.push(Quality {
                    tier,
                    hash: Some(h),
                    size_bytes: v
                        .get(format!("{prefix}FileSize").as_str())
                        .and_then(|x| x.as_i64())
                        .or(if prefix.is_empty() {
                            v.get("FileSize").and_then(|x| x.as_i64())
                        } else {
                            None
                        }),
                    bitrate_kbps: v
                        .get(format!("{prefix}Bitrate").as_str())
                        .and_then(|x| x.as_i64())
                        .or(if prefix.is_empty() {
                            v.get("Bitrate").and_then(|x| x.as_i64())
                        } else {
                            None
                        }),
                    need_vip: v
                        .get(format!("{prefix}PayType").as_str())
                        .and_then(|x| x.as_i64())
                        .map(|p| p != 0)
                        .unwrap_or(false),
                    ext: v
                        .get(format!("{prefix}ExtName").as_str())
                        .and_then(|x| x.as_str())
                        .map(String::from)
                        .or(if prefix.is_empty() {
                            v.get("ExtName").and_then(|x| x.as_str()).map(String::from)
                        } else {
                            None
                        }),
                });
            }
        }
        if let Some(h) = multitrack_hash(v) {
            qualities.push(Quality {
                tier: QualityTier::Multitrack,
                hash: Some(h),
                size_bytes: None,
                bitrate_kbps: None,
                need_vip: false,
                ext: None,
            });
        }
        Song {
            id: s("MixSongID")
                .or_else(|| s("SongID"))
                .or_else(|| s("Audioid"))
                .or_else(|| i("ID").to_string().into())
                .unwrap_or_default(),
            hash: s("FileHash").unwrap_or_default(),
            name: s("SongName").or_else(|| s("FileName")).unwrap_or_default(),
            singers,
            album: AlbumRef {
                id: s("AlbumID").unwrap_or_default(),
                name: s("AlbumName").unwrap_or_default(),
                cover: s("AlbumImage").or_else(|| s("Image")),
            },
            duration_ms: i("Duration").max(i("HQDuration")) * 1000,
            publish_date: s("PublishDate").or_else(|| s("PublishTime")),
            qualities,
            has_mv: !s("MvHash").unwrap_or_default().is_empty(),
            is_vip: v
                .get("PayType")
                .and_then(|x| x.as_i64())
                .map(|p| p != 0)
                .unwrap_or(false),
        }
    }

    /// 从 audio/detail 响应的单条（snake_case）转换
    pub fn from_audio_detail(v: &Value) -> Song {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
        let i = |k: &str| {
            v.get(k)
                .and_then(|x| {
                    x.as_i64()
                        .or_else(|| x.as_str().and_then(|s| s.parse::<i64>().ok()))
                })
                .unwrap_or(0)
        };
        let mut qualities = Vec::new();
        for (tier, tag) in [
            (QualityTier::Standard, "128"),
            (QualityTier::High, "320"),
            (QualityTier::Super, "high"),
            (QualityTier::Lossless, "flac"),
            (QualityTier::Hires, "ape"),
        ] {
            let hk = format!("hash_{tag}");
            if let Some(h) = s(&hk).filter(|x| !x.is_empty()) {
                qualities.push(Quality {
                    tier,
                    hash: Some(h),
                    size_bytes: v
                        .get(format!("filesize_{tag}").as_str())
                        .and_then(|x| x.as_i64()),
                    bitrate_kbps: v
                        .get(format!("bitrate_{tag}").as_str())
                        .and_then(|x| x.as_i64()),
                    need_vip: false,
                    ext: None,
                });
            }
        }
        if let Some(h) = multitrack_hash(v) {
            qualities.push(Quality {
                tier: QualityTier::Multitrack,
                hash: Some(h),
                size_bytes: None,
                bitrate_kbps: None,
                need_vip: false,
                ext: None,
            });
        }
        Song {
            id: s("audio_id")
                .or_else(|| i("audio_group_id").to_string().into())
                .unwrap_or_default(),
            hash: s("hash").unwrap_or_default(),
            name: s("audio_name").unwrap_or_default(),
            singers: vec![],
            album: AlbumRef::default(),
            duration_ms: i("timelength"),
            publish_date: None,
            qualities,
            has_mv: false,
            is_vip: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Album {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cover: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publish_date: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub intro: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

impl Album {
    /// 从 album/detail（snake_case）转换
    pub fn from_album_detail(v: &Value) -> Album {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
        Album {
            id: s("album_id").unwrap_or_default(),
            name: s("album_name").unwrap_or_default(),
            author: s("author_name").unwrap_or_default(),
            cover: s("sizable_cover").or_else(|| s("cover")),
            publish_date: s("publish_date").or_else(|| s("_PGpublishDate")),
            intro: s("intro"),
            language: s("language"),
        }
    }

    /// 从 search(album) 响应的单条（PascalCase）转换
    pub fn from_search_item(v: &Value) -> Album {
        let s = |k: &str| v.get(k).and_then(|x| x.as_str()).map(|x| x.to_string());
        Album {
            id: s("AlbumID").or_else(|| s("album_id")).unwrap_or_default(),
            name: s("AlbumName")
                .or_else(|| s("album_name"))
                .unwrap_or_default(),
            author: s("AuthorName")
                .or_else(|| s("author_name"))
                .unwrap_or_default(),
            cover: s("AlbumImage")
                .or_else(|| s("sizable_cover"))
                .or_else(|| s("cover")),
            publish_date: s("PublishDate").or_else(|| s("publish_date")),
            intro: s("intro"),
            language: s("language"),
        }
    }
}

/// 播放链接结果（song_url 统一字段）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlayUrl {
    #[serde(default)]
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fallback_url: Option<String>,
    #[serde(default)]
    pub duration_ms: i64,
    #[serde(default)]
    pub bitrate_kbps: i64,
    #[serde(default)]
    pub size_bytes: i64,
    #[serde(default)]
    pub ext: String,
    /// true = 返回的是试听片段
    #[serde(default)]
    pub is_free_part: bool,
}

/// 歌词统一模型（search_lyric → lyric 两步链路收敛）
/// - search_lyric 返回 candidates[]（含 id/accesskey）
/// - lyric/download 返回 content（base64），fmt=lrc + decode=1 时为纯文本
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Lyric {
    /// 歌词候选 id（candidates[].id）
    #[serde(default)]
    pub id: String,
    /// 下载凭证（candidates[].accesskey）
    #[serde(default)]
    pub accesskey: String,
    /// 歌词内容（lrc 文本；krc 为解密前 base64 密文）
    #[serde(default)]
    pub content: String,
    /// 格式：lrc / krc
    #[serde(default)]
    pub format: String,
}

/// 登录凭证统一模型（见 spec/credential.md）
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Credential {
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub userid: String,
    #[serde(default)]
    pub vip_type: i64,
    #[serde(default)]
    pub vip_token: String,
    #[serde(default)]
    pub t1: String,
    /// 设备层凭证（register_dev 产物）
    #[serde(default)]
    pub dfid: String,
    #[serde(default)]
    pub mid: String,
    #[serde(default)]
    pub guid: String,
}

impl Credential {
    /// secu_params 解密结果（对象或纯字符串双形态）→ Credential 增量更新
    pub fn merge_from_decrypted(&mut self, decrypted: &serde_json::Value) {
        if let Some(obj) = decrypted.as_object() {
            self.token = obj
                .get("token")
                .and_then(|v| v.as_str())
                .unwrap_or(&self.token)
                .to_string();
            if let Some(u) = obj.get("userid").and_then(|v| {
                v.as_i64()
                    .map(|x| x.to_string())
                    .or_else(|| v.as_str().map(String::from))
            }) {
                self.userid = u;
            }
            self.vip_type = obj
                .get("vip_type")
                .and_then(|v| v.as_i64())
                .unwrap_or(self.vip_type);
            self.vip_token = obj
                .get("vip_token")
                .and_then(|v| v.as_str())
                .unwrap_or(&self.vip_token)
                .to_string();
            self.t1 = obj
                .get("t1")
                .and_then(|v| v.as_str())
                .unwrap_or(&self.t1)
                .to_string();
        } else if let Some(tok) = decrypted.as_str() {
            self.token = tok.to_string();
        }
    }
}

/// 二维码轮询统一状态机（酷狗 QR 0/1/2/4 与 QQ wait/expired/success 归一）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum QrState {
    Waiting,
    Scanned,
    Authorized,
    Expired,
}
