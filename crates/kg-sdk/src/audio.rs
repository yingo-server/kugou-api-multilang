//! audio 域（长音频/伴奏/KTV/听歌识曲/相关推荐）
//!
//! 对照 module/audio*.js：
//! - audio: 批量 hash 查长音频详情（data 数组 [{hash, audio_id}]）
//! - audio_accompany_matching: 伴奏匹配（mixId/fileName/hash）
//! - audio_ktv_total: KTV 资源统计（songId/singerName/songHash）
//! - audio_match: 听歌识曲（指纹服务 fingerprint.service，POST）
//! - audio_related: 相关歌曲推荐（album_audio_id 分页）

use crate::KgResponse;
use kg_core::request::RequestConfig;
use serde_json::{json, Map, Value};

use super::KgClient;

impl KgClient<'_> {
    /// 长音频批量详情（逗号分隔 hash 列表）
    /// 对照 module/audio.js：data=[{hash, audio_id:0}]，携带 dfid/userid/token
    pub fn audio_detail_batch(&self, hashes: &str) -> Result<KgResponse<Value>, crate::KgError> {
        if hashes.is_empty() {
            return Err(crate::KgError::missing_param("hash"));
        }
        let list: Vec<Value> = hashes
            .split(',')
            .map(|s| json!({"hash": s.trim(), "audio_id": 0}))
            .collect();
        let mut params = Map::new();
        params.insert("data".into(), Value::Array(list));
        // audio.js 用 data 作为 POST body 参数
        let cfg = RequestConfig {
            url: "/audio".into(),
            params,
            ..Default::default()
        };
        self.inner_call(cfg)
    }

    /// 伴奏匹配
    pub fn audio_accompany_matching(
        &self,
        mix_id: i64,
        file_name: &str,
        hash: &str,
    ) -> Result<KgResponse<Value>, crate::KgError> {
        if hash.is_empty() {
            return Err(crate::KgError::missing_param("hash"));
        }
        let mut params = Map::new();
        params.insert("mixId".into(), json!(mix_id));
        params.insert("fileName".into(), json!(file_name));
        params.insert("hash".into(), json!(hash));
        let cfg = RequestConfig {
            url: "/audio/accompany/matching".into(),
            params,
            ..Default::default()
        };
        self.inner_call(cfg)
    }

    /// KTV 资源统计
    pub fn audio_ktv_total(
        &self,
        song_id: i64,
        singer_name: &str,
        song_hash: &str,
    ) -> Result<KgResponse<Value>, crate::KgError> {
        let mut params = Map::new();
        params.insert("songId".into(), json!(song_id));
        params.insert("singerName".into(), json!(singer_name));
        params.insert("songHash".into(), json!(song_hash));
        let cfg = RequestConfig {
            url: "/audio/ktv/total".into(),
            params,
            ..Default::default()
        };
        self.inner_call(cfg)
    }

    /// 听歌识曲（指纹上传，POST /fingerprint.service/v1/music_trackid_mulit）
    /// act_id 由原项目固定：1001/自家客户端上下文
    pub fn audio_match(
        &self,
        fingerprint_params: Value,
    ) -> Result<KgResponse<Value>, crate::KgError> {
        let mut params = Map::new();
        // fingerprint 参数透传（音频指纹串、时长等由调用方按协议提供）
        params.insert("fingerprints".into(), fingerprint_params);
        let cfg = RequestConfig {
            url: "/audio/match".into(),
            params,
            ..Default::default()
        };
        self.inner_call(cfg)
    }

    /// 相关歌曲推荐
    pub fn audio_related(
        &self,
        album_audio_id: i64,
        page: i64,
        pagesize: i64,
    ) -> Result<KgResponse<Value>, crate::KgError> {
        if album_audio_id == 0 {
            return Err(crate::KgError::missing_param("album_audio_id"));
        }
        let mut params = Map::new();
        params.insert("album_audio_id".into(), json!(album_audio_id));
        params.insert("page".into(), json!(page));
        params.insert("pagesize".into(), json!(pagesize));
        let cfg = RequestConfig {
            url: "/audio/related".into(),
            params,
            ..Default::default()
        };
        self.inner_call(cfg)
    }

    // 内部：复用 KgClient::call_raw（lib.rs 已有的私有转发）
    fn inner_call(&self, cfg: RequestConfig) -> Result<KgResponse<Value>, crate::KgError> {
        self.call_raw(cfg)
    }
}
