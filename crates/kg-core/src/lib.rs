//! kg-core — 酷狗 API 签名与加密核心（纯 Rust，全 CPU 架构）
//!
//! 事实来源：KuGouMusicApi/util/{helper,crypto,request}.js
//! 所有实现以 vectors/golden.json 逐字节比对验收。
//! 无网络依赖：传输由 kg-transport 的 Transport trait 注入。

pub mod aes;
pub mod errors;
pub mod family;
pub mod mid;
pub mod models;
pub mod request;
pub mod rsa;
pub mod sign;
pub mod template;
pub mod simulate;

pub use errors::{KgError, KgResponse, SsaChallenge};
pub use family::{registry, resolve, EndpointSpec, Family};
pub use mid::calculate_mid;
pub use models::{Album, Credential, Lyric, PlayUrl, QrState, Quality, QualityTier, Singer, Song};
pub use request::{Client, CookieJar, RequestConfig};
pub use rsa::rsa_raw_encrypt_hex;
pub use sign::{
    sign_cloud_key, sign_key, sign_params, sign_params_key, signature_android_params,
    signature_concept_android_params, signature_register_params, signature_web_params,
};
pub use simulate::{generate_simulate, Simulate};
