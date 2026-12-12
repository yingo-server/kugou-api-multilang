# kugou-api-multilang

酷狗音乐 API 的 **Rust 重写**（NodeJS 版 [KuGouMusicApi](https://github.com/MakcRe/KuGouMusicApi) 的栈替换），
目标是**全平台 / 全 CPU 架构**可用，并提供**统一字段模型**与**统一错误信封**。

> 仅供学习研究，请尊重版权，勿用于商业用途。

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

## 全平台覆盖

| 平台 | 方式 |
|---|---|
| Linux / Windows / macOS（x86_64、aarch64） | `cargo build` |
| Android (JNI) / iOS (FFI) | kg-core 静态链接 |
| 嵌入式（armv7/riscv） | 纯标准算法，无平台假设 |
| 浏览器 / Node / Deno / Bun / 小程序 | kg-wasm |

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

> 直接回答“是否全部 API 可用”：**217/246 端点有可调用模板（88%）**，不是全部。

| 类别 | 数量 | 说明 |
|---|---|---|
| 模板驱动可调用 | 217 | oracle 录制真实 module 构造出的请求，`client.call_endpoint(name, inputs)` 直接用 |
| 未覆盖 | 29 | 云歌单 AES 协议族 / 第三方登录(QQ/微信) / 多步编排，需专门适配器 |
| 经真实网关实测通过 | 6+ | search / rank / album_detail / audio_detail / 歌词两步链路 |

### 模板方案

原项目每个 module 有 **67 处参数重命名**、**195 端点带默认值**、**25 个带条件分支**——手写 246 个映射必错。
改用 oracle 录制：NodeJS 原项目自己跑每个 module（mock HTTP），捕获真实构造的 `{url, method, params, data, headers}`，
标记值还原为占位符 → `spec/requests.json`。

Rust 端只做模板填充：**只映射输入参数名与调用路径，响应原样透传（raw），不做任何加工**。

### 未覆盖的 29 个（需专门实现）

- `discovery_card_recommend`
- `discovery_card_single`
- `import_playlist`
- `listen_together_chat`
- `listen_together_discovery`
- `listen_together_music`
- `listen_together_room`
- `listen_together_study`
- `login_openplat`
- `login_qq_qr_check`
- `login_qq_qr_create`
- `login_qr_create`
- `login_wx_check`
- `login_wx_create`
- `playlist_pic`
- `playlist_pic_upload`
- `playlist_sort`
- `playlist_tracks_sort`
- `playlist_update`
- `user_batch_union_vipinfo`
- `user_batch_union_vipinfo_v1`
- `user_cloud_upload`
- `user_listen_report`
- `user_preference_update`
- `user_update`
- `user_update_avatar`
- `user_visitors`
- `youth_playhistory_get`
- `youth_playhistory_upload`


## 跨语言接入（Rust 一份实现）

| 语言 | 方式 | 示例 |
|---|---|---|
| JS/TS/Node/Deno/Bun | wasm 产物（CI artifact `kg-wasm-pkg`） | `node wasm-smoke/test.mjs <pkg目录>` |
| Python | ctypes 加载 `libkg_ffi.so` | `examples/ffi/ctypes_demo.py` |
| Go | cgo 链接 `libkg_ffi.a` | `examples/ffi/go/cgo_demo.go` |
| C/C++ | 直接 include `kg_core.h` | `crates/kg-ffi/include/kg_core.h` |
| Swift/Kotlin | C interop / JNI | 同一 C ABI |

本机验证（不本地构建）：下载 CI artifact `kg-ffi-aarch64`，`apk add gcompat` 后
`python3 examples/ffi/ctypes_demo.py libkg_ffi.so`，6 项黄金向量应全通过。

## 参数速查

全部端点的输入参数见 [`docs/ENDPOINTS.md`](docs/ENDPOINTS.md)（由录制自动生成）。
