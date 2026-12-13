//! 请求管线 — 对齐 util/request.js 的 useAxios 语义
//!
//! 流程：cookie 提取设备标识 → 注入默认参数 → 签名 → 固定头 → 发送 →
//! SSA 风控捕获（ssa-code 响应头 → sid/edt 由上游透传）→ 业务码判定。
//! HTTP 由 Transport trait 抽象（core 零网络假设，全架构可用）。

use crate::aes::md5_hex;
use crate::errors::{judge_upstream, KgError, KgResponse, SsaChallenge};
use crate::mid::calculate_mid;
use crate::models::Credential;
use crate::rsa::rsa_raw_encrypt_hex;
use crate::sign::{signature_android_params, signature_web_params, APPID, CLIENTVER};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

/// 传输抽象：各平台可注入原生实现（reqwest/URLSession/OkHttp/fetch/嵌入式）
pub trait Transport: Send + Sync {
    /// 返回 (状态码, 响应头小写键映射, 响应体字节)
    fn send(
        &self,
        method: &str,
        url: &str,
        headers: &BTreeMap<String, String>,
        query: &BTreeMap<String, String>,
        body: Option<&[u8]>,
    ) -> Result<HttpResponse, KgError>;
}

pub struct HttpResponse {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

/// 会话凭证 + 设备标识容器
#[derive(Debug, Clone, Default)]
pub struct CookieJar {
    pub credential: Credential,
    /// 任意附加 cookie（登录流程中间态等）
    pub extra: BTreeMap<String, String>,
}

impl CookieJar {
    /// 设备指纹：guid 随机（8 段×4 hex，对齐 util.js getGuid）→ md5 → mid（BigInt 十进制）
    pub fn new_device() -> Self {
        let guid = random_guid();
        Self::from_guid(&guid)
    }
    pub fn from_guid(guid: &str) -> Self {
        let g = md5_hex(guid.as_bytes());
        CookieJar {
            credential: Credential {
                mid: calculate_mid(&g),
                guid: g,
                ..Default::default()
            },
            extra: BTreeMap::new(),
        }
    }
    pub fn set_credential(&mut self, c: Credential) {
        self.credential = c;
    }
}

fn random_guid() -> String {
    // 对齐 util.js getGuid：8-4-4-4-12 hex 段
    use rand::Rng;
    let mut r = rand::thread_rng();
    let mut seg = |n: usize| {
        (0..n)
            .map(|_| format!("{:x}", r.gen_range(0u8..16)))
            .collect::<String>()
    };
    format!(
        "{}{}-{}-{}-{}-{}{}{}",
        seg(4),
        seg(4),
        seg(4),
        seg(4),
        seg(4),
        seg(4),
        seg(4),
        seg(4)
    )
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct RequestConfig {
    pub base_url: String,
    pub url: String,
    pub method: String,
    /// 业务参数（不含默认注入项）
    pub params: Map<String, Value>,
    /// 请求体（POST JSON）
    pub data: Option<Value>,
    /// x-router 路由头
    pub x_router: Option<String>,
    /// web 签名（默认 android）
    pub web_sign: bool,
    /// 跳过签名（对应上游 options.notSignature）
    pub not_signature: bool,
    /// 清空默认参数注入（对应上游 clearDefaultParams：直连类接口只发业务参数）
    pub clear_default_params: bool,
    /// 生成 key 参数（对应上游 encryptKey: signKey(hash,mid,userid,appid)）
    pub encrypt_key: bool,
    /// 追加头
    pub extra_headers: BTreeMap<String, String>,
    /// 原样请求体（用于签名依赖键序的场景，优先于 data）
    pub raw_body: Option<String>,
    /// 原样二进制请求体（图片/文件上传，优先级最高）
    pub raw_body_bytes: Option<Vec<u8>>,
}

pub const DEFAULT_BASE_URL: &str = "https://gateway.kugou.com";
pub const DEFAULT_UA: &str = "Android15-1070-11083-46-0-DiscoveryDRADProtocol-wifi";

/// API 客户端
pub struct Client<'a> {
    pub jar: CookieJar,
    pub transport: &'a dyn Transport,
    pub base_url: String,
    pub lite: bool,
}

impl<'a> Client<'a> {
    pub fn new(jar: CookieJar, transport: &'a dyn Transport) -> Self {
        Client {
            jar,
            transport,
            base_url: DEFAULT_BASE_URL.into(),
            lite: false,
        }
    }

    /// 发起请求并产出统一信封。错误语义对齐 useAxios：
    /// 网络/解析失败 → KgError；业务失败（status==0 / error_code!=0）→ 官方码；
    /// ssa-code 响应头 → 附带风控挑战。
    pub fn call(&self, cfg: RequestConfig) -> Result<KgResponse<Value>, KgError> {
        let method = if cfg.method.is_empty() {
            "GET".to_string()
        } else {
            cfg.method.to_uppercase()
        };
        let (url, headers, query, body) = self.build(cfg)?;
        let resp = self
            .transport
            .send(&method, &url, &headers, &query, body.as_deref())?;
        self.handle(resp)
    }

    /// 构造签名参数与请求（对齐 createRequest）
    #[allow(clippy::type_complexity)]
    pub fn build(
        &self,
        cfg: RequestConfig,
    ) -> Result<
        (
            String,
            BTreeMap<String, String>,
            BTreeMap<String, String>,
            Option<Vec<u8>>,
        ),
        KgError,
    > {
        let jar = &self.jar;
        let dfid = jar
            .extra
            .get("dfid")
            .cloned()
            .or_else(|| jar.extra.get("KUGOU_API_GUID").cloned())
            .unwrap_or_else(|| "-".into());
        let mid = jar.credential.mid.clone();
        let clienttime = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        // 默认参数注入（clear_default_params=true 时只发业务参数，对齐上游 clearDefaultParams）
        let mut params = Map::new();
        if !cfg.clear_default_params {
            params.insert("dfid".into(), json!(dfid));
            params.insert("mid".into(), json!(mid));
            params.insert("uuid".into(), json!("-"));
            let (appid, clientver) = if self.lite {
                (crate::sign::LITE_APPID, crate::sign::LITE_CLIENTVER)
            } else {
                (APPID, CLIENTVER)
            };
            params.insert("appid".into(), json!(appid));
            params.insert("clientver".into(), json!(clientver));
            params.insert("clienttime".into(), json!(clienttime));
            if !jar.credential.token.is_empty() {
                params.insert("token".into(), json!(jar.credential.token));
            }
            if !jar.credential.userid.is_empty() && jar.credential.userid != "0" {
                params.insert("userid".into(), json!(jar.credential.userid));
            }
        }
        for (k, v) in &cfg.params {
            params.insert(k.clone(), v.clone());
        }

        // encryptKey 机制（对齐上游 options.encryptKey → params.key = signKey(hash,mid,userid,appid)）
        if cfg.encrypt_key {
            let appid = if self.lite {
                crate::sign::LITE_APPID
            } else {
                APPID
            };
            let hash = params
                .get("hash")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            params.insert(
                "key".into(),
                json!(crate::sign::sign_key(
                    &hash,
                    &mid,
                    &jar.credential.userid,
                    appid,
                    self.lite
                )),
            );
        }

        // 签名
        let body_str = cfg.data.as_ref().map(|d| d.to_string());
        if !cfg.not_signature && !params.contains_key("signature") {
            let sig = if cfg.web_sign {
                signature_web_params(&Value::Object(params.clone()), body_str.as_deref())
            } else {
                signature_android_params(
                    &Value::Object(params.clone()),
                    body_str.as_deref(),
                    self.lite,
                )
            };
            params.insert("signature".into(), json!(sig));
        }

        // 头
        let mut headers = BTreeMap::new();
        headers.insert("User-Agent".into(), DEFAULT_UA.into());
        headers.insert("dfid".into(), dfid.clone());
        headers.insert("mid".into(), mid.clone());
        headers.insert("clienttime".into(), clienttime.to_string());
        headers.insert("kg-rc".into(), "1".into());
        headers.insert("kg-thash".into(), "5d816a0".into());
        headers.insert("kg-rec".into(), "1".into());
        headers.insert("kg-rf".into(), "B9EDA08A64250DEFFBCADDEE00F8F25F".into());
        if let Some(router) = &cfg.x_router {
            headers.insert("x-router".into(), router.clone());
        }
        for (k, v) in &cfg.extra_headers {
            headers.insert(k.clone(), v.clone());
        }

        // 登录态凭证 cookie（token/userid 由服务端透传场景）
        if !jar.credential.token.is_empty() {
            let cookie = format!(
                "token={};userid={};vip_type={};vip_token={}",
                jar.credential.token,
                jar.credential.userid,
                jar.credential.vip_type,
                jar.credential.vip_token
            );
            headers.insert("Cookie".into(), cookie);
        }

        // query 组装
        let mut query = BTreeMap::new();
        for (k, v) in &params {
            query.insert(k.clone(), value_to_query_string(v));
        }

        let base = if cfg.base_url.is_empty() {
            self.base_url.clone()
        } else {
            cfg.base_url.clone()
        };
        let url = format!("{}{}", base, cfg.url);

        let body = match &cfg.raw_body_bytes {
            Some(bytes) => Some(bytes.clone()),
            None => match &cfg.raw_body {
                Some(raw) => Some(raw.clone().into_bytes()),
                None => cfg.data.as_ref().map(|d| d.to_string().into_bytes()),
            },
        };
        Ok((url, headers, query, body))
    }

    /// 响应处理：SSA 捕获 + 业务判定（对齐 createRequest 尾部）
    pub fn handle(&self, resp: HttpResponse) -> Result<KgResponse<Value>, KgError> {
        let ssa_code = resp
            .headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case("ssa-code"))
            .map(|(_, v)| v.clone());

        let parsed: Value = serde_json::from_slice(&resp.body)
            .map_err(|_| KgError::bad_response("响应不是有效 JSON"))?;

        judge_upstream(&parsed).map_err(|e| {
            // 风控：上游行为是「主动生成」sid/edt 行为指纹并附在响应里
            // （util/request.js → generateSimulate），此处对齐：优先用响应自带的，
            // 缺失则本地生成一份
            if let Some(code) = &ssa_code {
                let mut sid = parsed.get("sid").and_then(|v| v.as_str()).map(String::from);
                let mut edt = parsed.get("edt").and_then(|v| v.as_str()).map(String::from);
                if sid.is_none() || edt.is_none() {
                    if let Ok(sim) = crate::simulate::generate_simulate(
                        &self.jar.credential.mid,
                        &self.jar.credential.userid,
                        self.jar.extra.get("dfid").map(|s| s.as_str()).unwrap_or(""),
                        self.jar.extra.get("KUGOU_API_WEBGL").map(|s| s.as_str()),
                    ) {
                        sid = sid.or(Some(sim.sid));
                        edt = edt.or(Some(sim.edt));
                    }
                }
                e.with_ssa(SsaChallenge {
                    ssa_code: code.clone(),
                    sid,
                    edt,
                })
            } else {
                e
            }
        })?;

        // QR 授权收敛由调用方通过 models::Credential::merge_from_decrypted 处理
        Ok(KgResponse::ok(parsed.clone()).with_raw(parsed))
    }

    /// 登录会话加密三件套（对齐 login_*.js）：
    /// 返回 (params_hex, 临时key, pk_hex)
    pub fn login_session_encrypt(
        &self,
        payload: &Value,
    ) -> Result<(String, String, String), KgError> {
        use rand::Rng;
        let mut r = rand::thread_rng();
        // 对齐 util.js randomString（小写字母数字）
        let temp_key: String = (0..16)
            .map(|_| {
                let set = b"abcdefghijklmnopqrstuvwxyz0123456789";
                set[r.gen_range(0..set.len())] as char
            })
            .collect();
        // 原实现：tempKey=random16 → key=md5(tempKey).hex(32) → iv=key 后16；key 参数对外暴露 tempKey
        let plain = serde_json::to_string(payload).map_err(|e| KgError::crypto(e.to_string()))?;
        let params_hex = crate::aes::aes_cbc_encrypt_hex(plain.as_bytes(), &temp_key)
            .map_err(KgError::crypto)?;
        let pk_payload = json!({"clienttime_ms": std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0), "key": temp_key});
        let pk_hex = rsa_raw_encrypt_hex(
            serde_json::to_string(&pk_payload)
                .map_err(|e| KgError::crypto(e.to_string()))?
                .as_bytes(),
            self.lite,
        )
        .map_err(KgError::crypto)?;
        Ok((params_hex, temp_key, pk_hex))
    }

    /// secu_params 解密（对齐 login 模块：AES(key=md5(session_key).hex) 解密）
    pub fn decrypt_secu_params(
        &self,
        secu_params_hex: &str,
        session_key: &str,
    ) -> Result<Value, KgError> {
        let plain = crate::aes::aes_cbc_decrypt_hex(secu_params_hex, session_key)
            .map_err(KgError::crypto)?;
        let s = String::from_utf8(plain).map_err(|_| KgError::crypto("utf8"))?;
        Ok(serde_json::from_str(&s).unwrap_or(Value::String(s)))
    }
}

fn value_to_query_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Object(_) | Value::Array(_) => serde_json::to_string(v).unwrap_or_default(),
        other => other.to_string(),
    }
}

/// 云歌单协议配置（对齐 util/request.js CLOUDLIST_CONF）
pub struct CloudListConf {
    pub appid: u32,
    pub clientver: u32,
    pub appkey: &'static str,
}

pub const CLOUDLIST_DEFAULT: CloudListConf = CloudListConf {
    appid: 1005,
    clientver: 20489,
    appkey: "OIlwieks28dk2k092lksi2UIkp",
};

impl Client<'_> {
    /// 云歌单服务请求（cloudlist.service.kugou.com 专用加密协议）
    ///
    /// 对齐 util/request.js createCloudRequest：
    /// 1. aes = 6 位随机；md5(aes) 前 16 字符作 AES key、后 16 作 iv
    /// 2. key = md5(appid + appkey + clientver + clienttime)
    /// 3. p = HEX(RSAES-PKCS1-V1_5(JSON({aes, uid, token}))).toUpperCase()
    /// 4. body = AES-CBC(JSON(data))，响应 AES 解密
    pub fn cloud_call(&self, url: &str, data: &Value) -> Result<KgResponse<Value>, KgError> {
        let conf = if self.lite {
            // 概念版配置（appkey 与 lite 保持一致）
            CloudListConf {
                appid: crate::sign::LITE_APPID,
                clientver: crate::sign::LITE_CLIENTVER,
                appkey: "LnT6xpN3khm36zse0QzvmgTZ3waWdRSA",
            }
        } else {
            CLOUDLIST_DEFAULT
        };
        let jar = &self.jar;
        let mid = jar.credential.mid.clone();
        let dfid = jar.extra.get("dfid").cloned().unwrap_or_else(|| "-".into());
        let userid = jar.credential.userid.clone();
        let token = jar.credential.token.clone();

        // 1. 随机 aes 与 MD5 派生
        const ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";
        use rand::Rng;
        let mut rng = rand::thread_rng();
        let aes: String = (0..6)
            .map(|_| ALPHABET[rng.gen_range(0..ALPHABET.len())] as char)
            .collect();
        let md5 = crate::aes::md5_hex(aes.as_bytes());
        let aes_key = &md5[0..16];
        let aes_iv = &md5[16..32];

        // 2. key 签名
        let clienttime = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let key = crate::aes::md5_hex(
            format!(
                "{}{}{}{}",
                conf.appid, conf.appkey, conf.clientver, clienttime
            )
            .as_bytes(),
        )
        .to_lowercase();

        // 3. portrait（RSA 包装会话串）
        let portrait_plain = json!({ "aes": aes, "uid": userid, "token": token }).to_string();
        let portrait = crate::rsa::rsa_pkcs1v15_encrypt_hex(portrait_plain.as_bytes(), self.lite)
            .map_err(KgError::crypto)?
            .to_uppercase();

        // 4. body AES 加密
        let body_plain = data.to_string();
        let body = crate::aes::aes_cbc_encrypt_raw(
            body_plain.as_bytes(),
            aes_key.as_bytes(),
            aes_iv.as_bytes(),
        )
        .map_err(KgError::crypto)?;

        // 请求头（对齐 createCloudRequest）
        let mut headers = BTreeMap::new();
        headers.insert(
            "Content-Type".to_string(),
            "application/json;charset=utf-8".to_string(),
        );
        headers.insert(
            "x-router".to_string(),
            "cloudlist.service.kugou.com".to_string(),
        );
        headers.insert("dfid".to_string(), dfid);
        headers.insert("clienttime".to_string(), clienttime.to_string());
        headers.insert("mid".to_string(), mid.clone());
        headers.insert("kg-rc".to_string(), "1".to_string());
        headers.insert("kg-thash".to_string(), "5d816a0".to_string());
        headers.insert("kg-rec".to_string(), "1".to_string());
        headers.insert(
            "kg-rf".to_string(),
            "B9EDA08A64250DEFFBCADDEE00F8F25F".to_string(),
        );

        let mut query = BTreeMap::new();
        query.insert("appid".to_string(), conf.appid.to_string());
        query.insert("clientver".to_string(), conf.clientver.to_string());
        query.insert("mid".to_string(), mid);
        query.insert("clienttime".to_string(), clienttime.to_string());
        query.insert("key".to_string(), key);
        query.insert("dfid".to_string(), "-".to_string());
        query.insert("p".to_string(), portrait);

        let full_url = format!("{}{}", DEFAULT_BASE_URL, url);
        let resp = self
            .transport
            .send("POST", &full_url, &headers, &query, Some(&body))?;

        // 响应 AES 解密（失败则按 UTF-8 原文处理）
        let text = match crate::aes::aes_cbc_decrypt_raw(
            &resp.body,
            aes_key.as_bytes(),
            aes_iv.as_bytes(),
        ) {
            Ok(plain) => String::from_utf8_lossy(&plain).to_string(),
            Err(_) => String::from_utf8_lossy(&resp.body).to_string(),
        };
        let parsed: Value = serde_json::from_str(&text)
            .map_err(|_| KgError::bad_response("云歌单响应解密后非 JSON"))?;
        judge_upstream(&parsed)?;
        Ok(KgResponse::ok(parsed.clone()).with_raw(parsed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Credential;

    struct FakeTransport;
    impl Transport for FakeTransport {
        fn send(
            &self,
            _m: &str,
            _u: &str,
            _h: &BTreeMap<String, String>,
            _q: &BTreeMap<String, String>,
            _b: Option<&[u8]>,
        ) -> Result<HttpResponse, KgError> {
            Ok(HttpResponse {
                status: 200,
                headers: BTreeMap::new(),
                body: br#"{"status":1,"error_code":0,"data":{"info":"ok"}}"#.to_vec(),
            })
        }
    }

    #[test]
    fn pipeline_ok_and_judgement() {
        let jar = CookieJar::from_guid("test-guid");
        let client = Client::new(jar, &FakeTransport);
        let cfg = RequestConfig {
            url: "/v2/search/song".into(),
            x_router: Some("complexsearch.kugou.com".into()),
            ..Default::default()
        };
        let out = client.call(cfg).unwrap();
        assert_eq!(out.code, 0);
        assert!(out.raw.is_some());
    }

    #[test]
    fn judgement_business_error() {
        let v: Value =
            serde_json::from_str(r#"{"status":0,"error_code":20018,"errmsg":"x"}"#).unwrap();
        let e = judge_upstream(&v).unwrap_err();
        assert_eq!(e.code, 20018);
        assert_eq!(e.message, "登录信息失效，请重新登录");
    }

    #[test]
    fn credential_merge_dual_form() {
        let mut c = Credential::default();
        c.merge_from_decrypted(
            &json!({"token":"T","userid":123,"vip_type":2,"vip_token":"VT","t1":"X"}),
        );
        assert_eq!(c.token, "T");
        assert_eq!(c.userid, "123");
        assert_eq!(c.vip_type, 2);
        let mut c2 = Credential::default();
        c2.merge_from_decrypted(&json!("plain-token"));
        assert_eq!(c2.token, "plain-token");
    }
}
