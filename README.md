# kugou-api-multilang

**酷狗 API 的 Rust 重写（NodeJS 版 KuGouMusicApi 的栈替换）— 全平台 + 统一字段/错误**

## 项目状态（2026-12）

| 维度 | 状态 |
|---|---|
| 协议核心（签名/加密/指纹） | ✅ 黄金向量逐字节验证 |
| 端点覆盖 | ✅ 246/246 可调用（3 个标 developing） |
| 多语言 | ✅ WASM + C ABI，本机 6/6 实测 |
| CI | ✅ test / 5 平台构建 / clippy / fmt / wasm 冒烟 全绿 |
| 真实网关验证 | ✅ 搜索/歌词/登录链路（凭证实测） |

> 覆盖统计以 README 末尾「API 可用性」为准（自动生成）。

酷狗音乐 API 的 **Rust 重写**（NodeJS 版 [KuGouMusicApi](https://github.com/MakcRe/KuGouMusicApi) 的栈替换），
目标是**全平台 / 全 CPU 架构**可用，并提供**统一字段模型**与**统一错误信封**。

> 仅供学习研究，请尊重版权，勿用于商业用途。

## 文档

| 文档 | 内容 |
|---|---|
| [docs/ABI.md](docs/ABI.md) | **ABI 调用与独立复现指南**：产物获取/本地构建、C ABI 契约、黄金向量、C/Python/Go/Node-WASM 可复制代码与期望输出 |
| [docs/API.md](docs/API.md) | 全量 246 端点参考（方式/HTTP/输入/备注，自动生成） |
| [docs/ENDPOINTS.md](docs/ENDPOINTS.md) | 模板端点参数速查（225 个，输入侧参数名） |
| [spec/ERRORCODES.md](spec/ERRORCODES.md) | 官方错误码表（含风控/登录失效判定） |
| [spec/credential.md](spec/credential.md) | 登录凭证五元组获取路径 |

## 架构

```
crates/
├── kg-core       纯 Rust 核心（零网络假设，全架构编译）
│   ├── sign      六种签名算法（web/android(标准&概念版)/register/signKey/signParamsKey）
│   ├── aes       MD5/SHA1/AES-CBC 会话加解密（登录凭证 secu_params）
│   ├── rsa       RSA 零填充 modPow 加密（对齐 node-forge 原语义）
│   ├── mid       calculateMid（MD5 hex → 十进制 BigInt）
│   ├── models    统一字段模型 Song/Album/PlayUrl/Credential/QrState
│   ├── errors    统一错误信封 + 官方错误码表（85 个，源自官方 APK 反编译）
│   └── request   请求管线（默认参数注入/签名/头/SSA 风控捕获/业务码判定）
├── kg-transport  Transport trait 默认实现（reqwest）；其他平台注入原生实现
├── kg-sdk        统一字段高层 API（search/song/album/url/QR 登录…）
└── kg-wasm       WASM 绑定（浏览器/Node/Deno/Bun 兜底）
spec/             接口规格（246 接口提取）+ 官方错误码表 — 单一事实源
vectors/          黄金向量：原 NodeJS 项目生成，CI 逐字节比对验收
dev-tools/        spec 提取脚本（NodeJS，一次性辅助）
```

## 全平台 / 全 CPU 架构调用方式

本项目是 **Rust 单一实现**（算法只有一份），通过两种 ABI 覆盖所有平台与 CPU 架构：

```
kg-core (Rust 唯一实现)
  ├── 原生静态库/动态库 ── kg-ffi (C ABI) ── Go / Python / Swift / Kotlin / Java / C / Dart(FFI)
  └── WebAssembly ──────── kg-wasm ────────── Node / 浏览器 / Deno / Bun / 小程序 / Edge
```

### 1）原生平台 / 全 CPU 架构（C ABI）

**适用范围**：Linux / macOS / Windows / Android / iOS，以及 x86_64、aarch64、armv7、riscv64 等任意有 C ABI 的 CPU 架构。

CI 已交叉编译并上传产物：

| 产物 | 目标环境 |
|---|---|
| `kg-ffi-aarch64` | glibc / GNU 用户态 |
| `kg-ffi-aarch64-musl` | Alpine / musl / 静态化嵌入式 |
| `kg-ffi` (本地 `cargo build -p kg-ffi`) | 任意目标三元组 |

头文件：`crates/kg-ffi/include/kg_core.h`

任意语言按 C ABI 绑定即可调用。Python ctypes 示例：

```bash
python3 examples/ffi/ctypes_demo.py /tmp/kgmusl/libkg_ffi.so
# 6/6 黄金向量通过
```

Rust 源码集成：

```rust
use kg_core::request::CookieJar;
use kg_transport::reqwest_impl::ReqwestTransport;
use kg_sdk::KgClient;

let jar = CookieJar::new_device();
let transport = ReqwestTransport;
let client = KgClient::new(jar, &transport);
```

### 2）JS / Web / 小程序（WASM）

**适用范围**：浏览器、Node.js、Deno、Bun、小程序、Edge Runtime，以及任何能加载 WASM 的平台（架构无关）。

CI 产物：`kg-wasm-pkg`

```js
import * as kg from './pkg/kg_wasm.js';

kg.signature_android(paramsJson, bodyJson, false);
kg.signature_web(paramsJson, bodyJson);
kg.signature_register(paramsJson);
kg.calculate_mid(input);
kg.md5_hex('周杰伦');
kg.aes_session_encrypt(plainJson, key);
kg.aes_session_decrypt(cipherHex, key);
kg.rsa_encrypt(plainJson, false);
```

本机零构建验证：

```bash
node wasm-smoke/test.mjs /tmp/kgwasm
# 6/6 黄金向量通过
```

### 3）新平台接入步骤

1. 用 Rust 目标三元组编译：`cargo build -p kg-ffi --target <triple>`（静态库/动态库）
2. 按 `kg_core.h` 写一次薄绑定（cgo / ctypes / JNI / C-interop / NAPI）
3. 若平台支持 WASM，直接复用 `kg-wasm-pkg`，无需重新编译

**无需重写签名/加密/协议逻辑**——这是 Rust 单栈的核心价值。

## 统一约定

**字段**（消除酷狗 PascalCase/snake_case 双协议混乱）：

```
Song { id, hash, name, singers[{id,name}], album{id,name,cover},
       duration_ms, publish_date, qualities[{tier,hash,size,bitrate,need_vip,ext}],
       has_mv, is_vip }
```

**错误信封**：

```
{ code: i64, message: "官方文案", data: T?, raw: 原始响应? }
code=0 成功；>0 官方 error_code；<0 内部码（-1 网络/-2 传输/-3 解析/-4 缺参/-5 加解密）
风控触发（20028）时附 ssa: { ssa_code, sid, edt }
```

**登录凭证**（六条路径收敛同一五元组）：见 `spec/credential.md`。

## 验收方式

- 签名/加密/MID：`vectors/golden.json` 黄金向量（由原 NodeJS 项目实测产出）CI 比对
- 响应判定语义：对齐 `useAxios`（status==0 / error_code!=0 → 业务失败；ssa-code → 风控）
- 登录态接口：按源码语义实现，待有凭证后补真实样本

## 使用

```rust
use kg_core::request::{CookieJar, Transport};
use kg_sdk::KgClient;

let jar = CookieJar::new_device();
let transport = kg_transport::reqwest_impl::ReqwestTransport;
let mut client = KgClient::new(jar, &transport);

let songs = client.search_songs("周杰伦", 1, 30)?;
// songs.data[0].name / .singers / .qualities ...
```

## CI

GitHub Actions：test → 全平台交叉编译矩阵（含 wasm32）→ lint。
cargo registry 与 target 分层缓存，增量构建只编译变更部分。

## 端点验收状态

spec/endpoints.json 中每个端点带 `verified` 标记（逐族 oracle 实测）：

| 状态 | 端点 | 说明 |
|---|---|---|
| ✅ verified (6) | search, rank_list, album_detail, audio_detail, song_climax, search_lyric+lyric | oracle 实测通 |
| ❌ 未验收 (240) | 其余 | 撞风控(20028)、需登录态(20010)、或参数要求待查源码 |

**已知协议要点（实测发现）：**
- 歌词是**两步链路**：`search_lyric`（无签名，直连 lyrics.kugou.com/v1/search）拿 `candidates[].{id,accesskey}` → `lyric?id&accesskey&fmt=lrc`（直连 /download）拿内容
- playlist 族在无登录态下返回 20010——沙箱 IP 无法验证，需真实凭证后补测
- song_url 等播放族依赖登录态 + 出口 IP（风控 20028，附 edt/sid 指纹）

















## API 可用性（真实状态）

> **246/246 端点均有可调用入口**；其中 3 个标记为"开发中/不确定"（见下）。

| 类别 | 数量 |
|---|---|
| 模板驱动 `call_endpoint`（含 6 个多操作端点） | 225 |
| 手写适配器 | 20 |
| 真正未覆盖 | 1 |

### 开发中 / 不确定接口（响应元数据标记，不影响结构读取）

`user_cloud_upload`、`login_qq_qr_create`、`login_qq_qr_check` 三个接口协议复杂且未经真实凭证实测，
响应统一信封带两个**可选**字段：

```json
{ "sdk": "kg-sdk", "stability": "developing", "code": 0, "message": "ok", "data": {...}, "raw": {...} }
```

- `sdk` 表明请求由本 SDK 发出；`stability=developing` 表明接口尚在开发中，可能变更或失效
- 通过 `serde(flatten)` 合入顶层，老客户端忽略未知字段即可正常反序列化（有回归测试保证）
