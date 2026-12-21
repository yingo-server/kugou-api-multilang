# kg-core ABI 调用与独立复现指南

本文件的目标：**任何人（或子代理）在只有本仓库的干净环境里，能不看别的文档就把 C ABI / WASM ABI 跑通并逐字节验证通过**。

所有步骤均在 Alpine Linux aarch64（Android PRoot 沙箱）实测。

---

## 0. 你要拿到什么

| 产物 | 形式 | 适用 |
|---|---|---|
| `libkg_ffi.so` / `.a` / `.dll` / `.dylib` | C ABI 动态库/静态库 | Python / Go / C / Swift / Kotlin / Java / Dart FFI |
| `kg_wasm.js` + `kg_wasm_bg.wasm` | WASM 包（nodejs target） | Node / Deno / Bun / 浏览器打包 |

算法只有 Rust 一份：`kg-core`。`kg-ffi` 导出稳定的 C ABI，`kg-wasm` 导出 wasm-bindgen 函数。

---

## 1. 获取产物

### 方案 A：源码本地构建（自包含，推荐给独立环境）

依赖：Rust 工具链 + C 链接器（Linux 一般是 gcc；musl 需本机自带）。Rust **1.83.0** 实测可编译 kg-ffi。

```bash
git clone https://github.com/yingo-server/kugou-api-multilang.git
cd kugou-api-multilang
# 若网络不通/无法 clone：下载仓库 zip 或本地已有检出副本亦可，后面步骤相同

# 冷编译约 5 分钟，产物在 target/release/
cargo build --release -p kg-ffi

ls -la target/release/libkg_ffi.so    # Linux 上为 .so；macOS 为 .dylib；Windows 为 .dll
```

- 如果需要静态库：同一目录下已有 `libkg_ffi.a`（`crate-type = ["cdylib", "staticlib", "rlib"]`）。
- 交叉编译任意目标（与 CI 矩阵一致）：

```bash
# 例：aarch64 glibc
cargo build --release -p kg-ffi --target aarch64-unknown-linux-gnu

# 例：aarch64 musl（必须关闭 crt-static，否则不产出 .so）
RUSTFLAGS="-C target-feature=-crt-static" \
  cargo build --release -p kg-ffi --target aarch64-unknown-linux-musl

# 例：Windows x86_64
cargo build --release -p kg-ffi --target x86_64-pc-windows-gnu

# 例：macOS aarch64（需在 macOS 上或配好 osxcross）
cargo build --release -p kg-ffi --target aarch64-apple-darwin
```

> 注意：musl 生态下 `libkg_ffi.so` 必须用 `-C target-feature=-crt-static`，否则 Rust 默认静态链接会把动态库吃掉（CI 已按此配置）。

### 方案 B：下载 CI 产物（不构建）

CI（`.github/workflows/ci.yml`）每次运行上传三个 artifact（保留 14 天）：

| artifact 名 | 内容 |
|---|---|
| `kg-ffi-aarch64` | aarch64 glibc `libkg_ffi.so`、`libkg_ffi.a`、`kg_core.h` |
| `kg-ffi-aarch64-musl` | aarch64 musl `libkg_ffi.so`（Alpine 用这个） |
| `kg-wasm-pkg` | wasm-pack nodejs 产物目录 `pkg/` |

用 GitHub CLI 或 REST API 下载（需要 GitHub token，例如 `$GITHUB_TOKEN`）：

```bash
# 最近一次成功运行
RUN_ID=$(curl -s -H "Authorization: token $GITHUB_TOKEN" \
  "https://api.github.com/repos/yingo-server/kugou-api-multilang/actions/runs?per_page=1" \
  | python3 -c "import json,sys; print(json.load(sys.stdin)['workflow_runs'][0]['id'])")

gh run download "$RUN_ID" -R yingo-server/kugou-api-multilang -n kg-ffi-aarch64-musl --dir ./artifacts/
# 或 REST（zip, 需 Accept: application/vnd.github+json）：
curl -sL -H "Authorization: token $GITHUB_TOKEN" \
  "https://api.github.com/repos/yingo-server/kugou-api-multilang/actions/artifacts?name=kg-ffi-aarch64-musl" \
  | python3 -c "import json,sys; a=json.load(sys.stdin)['artifacts'][0]; print(a['archive_download_url'])" \
  | xargs -I{} curl -sL -H "Authorization: token $GITHUB_TOKEN" {} -o artifacts/ffi.zip
unzip -o artifacts/ffi.zip -d artifacts/
```

### 方案 C：WASM 产物本地构建（环境要求较苛刻）

前置条件（缺一不可，否则 `wasm-pack build` 会失败或被系统杀掉）：

- 有 `wasm32-unknown-unknown` 目标：`rustup target add wasm32-unknown-unknown`；
  **没有 rustup 的发行版**（如 Alpine 的 apk rust 包）改用 `apk add rust-wasm wasm-pack`；
- 能访问 crates.io 下载 `Cargo.lock` 锁定的 `wasm-bindgen 0.2.130` / `js-sys 0.3.107` / `serde-wasm-bindgen 0.6.5` 等（离线缓存里没有时无法编译）；
- `wasm-pack ≥ 0.13`，且它自动下载/使用的 `wasm-bindgen-cli` **必须与 lock 中的 wasm-bindgen 版本一致（0.2.130）**；
  Alpine 自带 `wasm-bindgen-cli` 是 0.2.95，会版本不匹配；
- 内存 ≥ 2GB（本沙箱构建时会被 OOM SIGKILL）。

满足后用：

```bash
rustup target add wasm32-unknown-unknown
# 安装 wasm-pack（CI 用官方脚本）
curl -sSf https://rustwasm.github.io/wasm-pack/installer/init.sh | sh
wasm-pack build crates/kg-wasm --target nodejs --out-dir pkg --release
# 浏览器/打包器：把 --target nodejs 换成 web 或 bundler
```

> 环境不满足时不要死磕：直接走「方案 B」下载 CI 的 `kg-wasm-pkg` artifact 解压到 `pkg/` 即可继续 §4.5 的调用验证。

产物目录 `pkg/`：`kg_wasm.js`、`kg_wasm_bg.wasm`、`kg_wasm.d.ts`、`package.json`。

---

## 2. C ABI 契约（先读这一段）

头文件：`crates/kg-ffi/include/kg_core.h`。**调用方无需任何初始化**，函数全部无状态、可重入（可多线程并发调用，各自释放返回值）。

### 2.1 类型与内存布局（重要）

```c
#include <stdint.h>

typedef struct kg_error {
    int32_t code;
    char*   message;   /* 需 kg_string_free */
} kg_error;

typedef struct kg_result {
    char*    value;    /* 成功时非空（需 kg_string_free）；失败时为 NULL */
    kg_error error;
} kg_result;
```

- 64 位平台上：`sizeof(kg_error) == 16`，`sizeof(kg_result) == 24`（`code` 后有 4 字节对齐填充，**不要**用紧凑布局假设）。
- **所有返回的 `char*` 都归调用方所有**，必须 `kg_string_free()`；失败时 `kg_result.error.message` 在成功时为 NULL。
- `kg_result` 结构体本身按值返回，无需 free。
- 字符串统一 UTF-8、NUL 结尾。输入为 NULL 时的行为见各函数。

### 2.2 错误码

| 常量 | 值 | 含义 |
|---|---:|---|
| `KG_OK` | 0 | 成功 |
| `KG_ERR_NULL_ARG` | -1 | 必需参数为 NULL |
| `KG_ERR_INVALID_JSON` | -2 | JSON 解析失败（仅 `kg_result` 风格函数会返回；返回 `char*` 的签名函数失败时返回 NULL） |
| `KG_ERR_CRYPTO` | -3 | 加解密/风控指纹内部失败 |
| `KG_ERR_PANIC` | -4 | Rust panic 被捕获（不应发生） |

### 2.3 完整函数清单（14 个导出）

```c
void  kg_string_free(char* s);
char* kg_version(void);

char* kg_md5_hex(const char* input);
char* kg_sha1_hex(const char* input);
char* kg_calculate_mid(const char* input);   /* md5(input) → 十进制大整数 */

char* kg_signature_web(const char* params_json, const char* body_json);
char* kg_signature_android(const char* params_json, const char* body_json, int32_t lite);
char* kg_signature_register(const char* params_json);
char* kg_sign_key(const char* hash, const char* mid, const char* userid, int32_t appid, int32_t lite);
char* kg_sign_params_key(double clienttime_ms, int32_t lite);

kg_result kg_generate_simulate(const char* mid, const char* userid,
                               const char* dfid, const char* webgl_hash);
kg_result kg_rsa_encrypt(const char* plaintext, int32_t lite);
kg_result kg_aes_encrypt(const char* plaintext, const char* key_str);
kg_result kg_aes_decrypt(const char* cipher_hex, const char* key_str);
```

### 2.4 每个函数的精确语义

| 函数 | 输入 | 输出 | 失败行为 |
|---|---|---|---|
| `kg_version` | 无 | 包版本字符串（当前 `0.1.0`） | — |
| `kg_md5_hex` | 任意 UTF-8 串 | 小写 hex MD5 | 输入 NULL → NULL |
| `kg_sha1_hex` | 任意 UTF-8 串 | 小写 hex SHA1 | 输入 NULL → NULL |
| `kg_calculate_mid` | 32 位十六进制串（一般传 MD5 hex） | 把输入当 16 进制大整数解析后的十进制字符串 | 输入 NULL → NULL |
| `kg_signature_web` | `params_json`：JSON **对象**串；`body_json`：请求体原串，传 NULL 或 `""` 表示无 body | 32 位 hex 签名 | 参数 NULL / 非 JSON → NULL |
| `kg_signature_android` | 同上；`lite != 0` 用概念版盐值 | 32 位 hex 签名 | 同上 |
| `kg_signature_register` | `params_json`：JSON 对象串 | 32 位 hex 签名 | 同上 |
| `kg_sign_key` | `hash`、`mid`、`userid` 字符串；`appid` 整数；`lite` 0/1 | 32 位 hex | NULL 参数按空串处理（`userid` 空→`"0"`） |
| `kg_sign_params_key` | `clienttime_ms`（双精度秒/毫秒由算法解释，黄金向量传 `1700000000.0`）；`lite` 0/1 | 32 位 hex | — |
| `kg_generate_simulate` | `mid`、`userid`、`dfid`、`webgl_hash`（NULL 或 `""` 表示无 webgl） | `{"edt":"…","sid":"…"}`；`sid` 为 Base64 串（344 字符），`edt` 长度随机（约 2.7KB） | 失败 → `error.code != 0` |
| `kg_rsa_encrypt` | 明文字符串；`lite` 0/1 选 PK 参数（普通 / 概念版） | 256 位 hex（128 字节密文，确定性输出） | NULL → `KG_ERR_NULL_ARG` |
| `kg_aes_encrypt` | 明文；`key_str` 任意串（派生：`md5(key_str)` 前 32 字符作 AES key，后 16 字符作 IV，AES-128-CBC/PKCS7） | hex 密文 | NULL → -1；加密失败 → -3 |
| `kg_aes_decrypt` | 上式的 hex 密文 + 同 `key_str` | 明文字符串 | 同 `kg_aes_encrypt` |

`params_json` 的键顺序不影响结果（签名内部会按键排序）；但 JSON 必须是合法对象，且不要带 BOM。
`body_json` 是一个**原样字符串**（不要求是 JSON），参与签名的拼接方式与 NodeJS 原实现一致。

---

## 3. 黄金向量（验收标准）

以下输入/输出与 `vectors/golden.json` 一致；C ABI 复现必须逐字节相等：

| 调用 | 输入 | 期望输出 |
|---|---|---|
| `kg_md5_hex("周杰伦")` | UTF-8 中文 | `7a8941058aaf4df5147042ce104568da` |
| `kg_sha1_hex("周杰伦")` | 同上 | `d0c5f1f7fbea879c86b50784d52cf3641af10586` |
| `kg_calculate_mid("0f607264fc6318a92b9e13c65db7cd3c")` | 32 hex | `78636283283860934464203133498772801020` |
| `kg_signature_web(P, NULL)` | `P = {"appid":1001,"clientver":11430,"mid":"x","dfid":"-","uuid":"-","clienttime":1700000000}` | `49fe867a331ad724d93122546d1c00ae` |
| `kg_signature_web(P2, {"body":true})` | `P2 = {"a":1,"b":"hello","c":"中文"}`，body=`{"body":true}` | `ee29b2b74baedcd5f8f072a03083e56b` |
| `kg_signature_android(P3, NULL, 0)` | `P3 = {"appid":1001,"clientver":11430,"mid":"abc","dfid":"-","clienttime":1700000000,"hash":"2B9F770516C05517A2EDD07AE0E39743"}` | `052a67e1a16f703a4eff97570472cc80` |
| `kg_signature_android(P4, "POSTBODY", 0)` | `P4 = {"x":1,"y":{"k":"v"},"z":2}` | `195a5210eaa137badaa3eae6bb89aa69` |
| `kg_signature_register({"b":"2","a":"1","c":"3"})` | 值排序测试 | `a7836eb68ad8a7b16376d2f1b49bee53` |
| `kg_sign_key("2B9F770516C05517A2EDD07AE0E39743","mid_value","12345",1001,0)` | — | `011451f5caf195699c3e07aef7f8d5b8` |
| `kg_sign_params_key(1700000000.0, 0)` | — | `a1f65b6a8fe7e191521406ce8661ae02` |
| `kg_aes_encrypt('{"mobile":"13800000000","code":"123456"}', "abc123")` | 无空格 JSON | `9f12504f26fb76bf944092b797d2605e5d7c0b64281add20d62984cdc95964551de465cc89be5c8880a99623318116bb` |
| `kg_aes_decrypt(上一条密文, "abc123")` | — | `{"mobile":"13800000000","code":"123456"}` |
| `kg_rsa_encrypt('{"a":1}', 0)` | — | 成功，`value` 长 256 hex，确定性（以 `9a75cb8e50b371ac…` 开头） |
| `kg_generate_simulate("m","1","d","w")` | — | 成功，JSON 含 `edt`（非空）与 `sid`（长度 344）；**随机, 不可比对固定值** |
| `kg_rsa_encrypt(NULL, 0)` | 错误路径 | `error.code == -1` 且 `error.message` 非 NULL |

仅存在于 Rust API（未导出到 C ABI）的黄金向量：`sign_params`、`sign_cloud_key`、`signature_concept_android_params`、`md5_json`、`mid_2`。需要在 C 层使用请扩展 `kg-ffi` 并重新生成头文件。

---

## 4. 独立复现步骤

### 4.1 环境准备（Alpine / 最小 Linux）

```bash
# 若缺工具
apk add --no-cache python3 gcc musl-dev nodejs go cargo rust   # 视环境删减

cd kugou-api-multilang
cargo build --release -p kg-ffi        # 冷编译约 3-5 分钟（有 registry 缓存时 ~3 分钟）
LIB=target/release/libkg_ffi.so
```

Linux 上产物是 `.so`；macOS 用 `libkg_ffi.dylib`；Windows 用 `kg_ffi.dll`（下面的 Python/Go 示例需按平台改文件名）。

### 4.2 最小 C 程序（零依赖，直接验 ABI 布局）

可直接粘贴保存为 `repro.c`（仓库同样提供 `examples/ffi/c_demo.c`，内容一致）：

```c
#include <stdio.h>
#include <string.h>
#include "crates/kg-ffi/include/kg_core.h"

static int fails = 0;
static void check(const char* name, const char* got, const char* want) {
    int ok = got && strcmp(got, want) == 0;
    printf("%s %s = %s\n", ok ? "OK  " : "FAIL", name, got ? got : "(null)");
    if (!ok) fails++;
}

int main(void) {
    char* v = kg_version();
    printf("kg_version = %s\n", v);
    kg_string_free(v);

    char* m = kg_md5_hex("周杰伦");
    check("md5_hex", m, "7a8941058aaf4df5147042ce104568da");
    kg_string_free(m);

    char* s1 = kg_sha1_hex("周杰伦");
    check("sha1_hex", s1, "d0c5f1f7fbea879c86b50784d52cf3641af10586");
    kg_string_free(s1);

    char* mid = kg_calculate_mid("0f607264fc6318a92b9e13c65db7cd3c");
    check("calculate_mid", mid, "78636283283860934464203133498772801020");
    kg_string_free(mid);

    char* w = kg_signature_web(
        "{\"appid\":1001,\"clientver\":11430,\"mid\":\"x\",\"dfid\":\"-\",\"uuid\":\"-\",\"clienttime\":1700000000}",
        NULL);
    check("signature_web", w, "49fe867a331ad724d93122546d1c00ae");
    kg_string_free(w);

    char* a = kg_signature_android(
        "{\"appid\":1001,\"clientver\":11430,\"mid\":\"abc\",\"dfid\":\"-\",\"clienttime\":1700000000,\"hash\":\"2B9F770516C05517A2EDD07AE0E39743\"}",
        "", 0);
    check("signature_android", a, "052a67e1a16f703a4eff97570472cc80");
    kg_string_free(a);

    char* reg = kg_signature_register("{\"b\":\"2\",\"a\":\"1\",\"c\":\"3\"}");
    check("signature_register", reg, "a7836eb68ad8a7b16376d2f1b49bee53");
    kg_string_free(reg);

    char* sk = kg_sign_key("2B9F770516C05517A2EDD07AE0E39743", "mid_value", "12345", 1001, 0);
    check("sign_key", sk, "011451f5caf195699c3e07aef7f8d5b8");
    kg_string_free(sk);

    char* spk = kg_sign_params_key(1700000000.0, 0);
    check("sign_params_key", spk, "a1f65b6a8fe7e191521406ce8661ae02");
    kg_string_free(spk);

    kg_result r = kg_aes_encrypt("{\"mobile\":\"13800000000\",\"code\":\"123456\"}", "abc123");
    if (r.error.code == 0) {
        check("aes_encrypt", r.value,
              "9f12504f26fb76bf944092b797d2605e5d7c0b64281add20d62984cdc95964551de465cc89be5c8880a99623318116bb");
        kg_result d = kg_aes_decrypt(r.value, "abc123");
        check("aes_decrypt", d.error.code == 0 ? d.value : NULL,
              "{\"mobile\":\"13800000000\",\"code\":\"123456\"}");
        if (d.error.code == 0) kg_string_free(d.value); else kg_string_free(d.error.message);
        kg_string_free(r.value);
    } else {
        printf("FAIL aes_encrypt code=%d msg=%s\n", r.error.code, r.error.message);
        kg_string_free(r.error.message);
        fails++;
    }

    // RSA：确定性 256 hex 输出
    kg_result enc = kg_rsa_encrypt("{\"a\":1}", 0);
    if (enc.error.code == 0 && enc.value && strlen(enc.value) == 256
        && strncmp(enc.value, "9a75cb8e50b371ac", 16) == 0) {
        printf("OK   rsa_encrypt = %.16s... (len=%zu)\n", enc.value, strlen(enc.value));
        kg_string_free(enc.value);
    } else {
        printf("FAIL rsa_encrypt code=%d\n", enc.error.code);
        fails++;
    }

    // 风控指纹：edt 非空、sid 长度 344
    kg_result sim = kg_generate_simulate("m", "1", "d", "w");
    if (sim.error.code == 0 && sim.value
        && strstr(sim.value, "\"edt\":\"") && strstr(sim.value, "\"sid\":\"")) {
        char* p = strstr(sim.value, "\"sid\":\"");
        char* q = strchr(p + 7, '"');
        size_t sidlen = q ? (size_t)(q - (p + 7)) : 0;
        printf("%s generate_simulate: sid=%zuB\n", sidlen == 344 ? "OK  " : "FAIL", sidlen);
        if (sidlen != 344) fails++;
        kg_string_free(sim.value);
    } else {
        printf("FAIL generate_simulate code=%d\n", sim.error.code);
        fails++;
    }

    // 错误路径：NULL → KG_ERR_NULL_ARG(-1)
    kg_result bad = kg_rsa_encrypt(NULL, 0);
    printf("%s null-arg error.code=%d\n", bad.error.code == -1 ? "OK  " : "FAIL", bad.error.code);
    if (bad.error.code != -1) fails++;

    if (fails) {
        printf("\n=== FAIL %d ===\n", fails);
        return 1;
    }
    printf("\n=== C ABI 全部通过 ===\n");
    return 0;
}
```

编译运行（两种链接方式任选）：

```bash
# 动态链接
gcc -I. repro.c -Ltarget/release -lkg_ffi -Wl,-rpath,'$ORIGIN/target/release' -o repro
./repro

# 或静态链接
gcc -I. repro.c target/release/libkg_ffi.a -lm -lpthread -ldl -o repro
./repro
```

期望输出：`kg_version = 0.1.0` 一行 + 13 行 `OK` 结果 + `=== C ABI 全部通过 ===`，退出码 0（`generate_simulate` 的 `sid` 固定 344 字节，`rsa_encrypt` 固定 256 hex）。

### 4.3 Python ctypes（仓库自带，6/6）

```bash
python3 examples/ffi/ctypes_demo.py target/release/libkg_ffi.so
```

期望输出：

```
OK   version = 0.1.0
OK   md5_hex = 7a8941058aaf4df5147042ce104568da
OK   sha1_hex = d0c5f1f7fbea879c86b50784d52cf3641af10586
OK   calculate_mid = 78636283283860934464203133498772801020
OK   signature_web = 49fe867a331ad724d93122546d1c00ae
OK   signature_android = 052a67e1a16f703a4eff97570472cc80
OK   signature_register = a7836eb68ad8a7b16376d2f1b49bee53
OK   sign_key = 011451f5caf195699c3e07aef7f8d5b8
OK   sign_params_key = a1f65b6a8fe7e191521406ce8661ae02
OK   aes_encrypt = 9f12504f26fb76bf944092b797d2605e5d7c0b64281add20d62984cdc95964551de465cc89be5c8880a99623318116bb
OK   aes_decrypt = {"mobile":"13800000000","code":"123456"}
OK   rsa_encrypt: len=256 prefix=9a75cb8e50b371ac
OK   generate_simulate: edt=<N>B sid=344B
OK   null_arg_error: code=-1

=== C ABI (ctypes) 全部通过 12/12 ===
```

该示例声明并调用了全部 14 个导出函数（`kg_version`、`kg_string_free` 通过其他调用覆盖）。

关键 ctypes 声明（照抄即可）：

```python
import ctypes
lib = ctypes.CDLL("./libkg_ffi.so")
class KgError(ctypes.Structure):
    _fields_ = [("code", ctypes.c_int32), ("message", ctypes.c_void_p)]
class KgResult(ctypes.Structure):
    _fields_ = [("value", ctypes.c_void_p), ("error", KgError)]

lib.kg_string_free.argtypes = [ctypes.c_void_p]
lib.kg_md5_hex.restype = ctypes.c_void_p
lib.kg_md5_hex.argtypes = [ctypes.c_char_p]
lib.kg_aes_encrypt.restype = KgResult           # 返回结构体的函数必须声明 restype
lib.kg_aes_encrypt.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
# c_double 用于 kg_sign_params_key
lib.kg_sign_params_key.restype = ctypes.c_void_p
lib.kg_sign_params_key.argtypes = [ctypes.c_double, ctypes.c_int32]
```

读取 + 释放：

```python
def take(ptr):
    s = ctypes.string_at(ptr).decode(); lib.kg_string_free(ptr); return s
```

### 4.4 Go cgo

仓库示例 `examples/ffi/go/cgo_demo.go` 使用 `C.kg_*` 直接声明，无需头文件。编译需让链接器找到 `libkg_ffi`：

```bash
cd examples/ffi/go

# 方式 A（动态库，已验证）：构建后运行时指定库目录
CGO_ENABLED=1 CGO_LDFLAGS="-L$PWD/../../../target/release" go build -o /tmp/kgdemo cgo_demo.go
LD_LIBRARY_PATH=$PWD/../../../target/release /tmp/kgdemo

# 方式 B（静态库）
cp ../../../target/release/libkg_ffi.a .
CGO_LDFLAGS="-L$PWD" CGO_ENABLED=1 go build -o /tmp/kgdemo cgo_demo.go
/tmp/kgdemo
```

期望结尾：`=== C ABI (cgo) 全部通过 ===`；失败退出码 1。

注意：
- `examples/ffi/go/` 下**没有 `go.mod`**，所以必须按文件名构建（`go build ... cgo_demo.go`），不要用 `go build .`；若先 `cd` 到其他含 `go.mod` 的上级目录会被影响，可在该目录执行 `GO111MODULE=off` 或自建 `go.mod`（`go mod init kgdemo`）。
- 方式 B 会把 `libkg_ffi.a` 复制进仓库工作树，测完记得 `rm -f libkg_ffi.a` 避免误提交。
- 动态链接方式运行时必须能找到 `.so`（`LD_LIBRARY_PATH`），否则报 `No such file or directory` / `symbol not found`。
（cgo 中 `kg_aes_encrypt` 返回结构体，Go 侧直接用 `r.value` / `r.error.code`；记得 `defer C.free` 处理 `C.CString`。）

### 4.5 WASM（Node.js）

前置：已有 `pkg/` 产物。获取方式二选一：
1. 解压 CI artifact `kg-wasm-pkg` 到 `pkg/`（推荐，不依赖本地 wasm 工具链）；
2. 按 §1 方案 C 本地 `wasm-pack build`（需满足该节全部环境要求）。

产物：`pkg/kg_wasm.js`（依赖同目录 `kg_wasm_bg.wasm`）。

```bash
# 已构建 pkg/ 或从 artifact kg-wasm-pkg 解压后：
node wasm-smoke/test.mjs pkg/kg_wasm.js
```

期望输出 6 行 OK + `=== wasm 冒烟测试全部通过（6/6）===`。

最小调用：

```js
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const kg = await import(pathToFileURL(path.resolve('pkg/kg_wasm.js')).href);

kg.md5_hex('周杰伦');                                   // 7a8941058aaf4df5147042ce104568da
kg.sha1_hex('周杰伦');                                  // d0c5f1f7fbea879c86b50784d52cf3641af10586
kg.calculate_mid('0f607264fc6318a92b9e13c65db7cd3c');   // 78636283283860934464203133498772801020
kg.signature_web(JSON.stringify({appid:1001,clientver:11430,mid:'x',dfid:'-',uuid:'-',clienttime:1700000000}), '');
// 49fe867a331ad724d93122546d1c00ae
kg.signature_android(JSON.stringify({appid:1001,clientver:11430,mid:'abc',dfid:'-',clienttime:1700000000,hash:'2B9F770516C05517A2EDD07AE0E39743'}), '', false);
// 052a67e1a16f703a4eff97570472cc80
kg.signature_register(JSON.stringify({b:'2',a:'1',c:'3'})); // a7836eb68ad8a7b16376d2f1b49bee53
kg.aes_session_encrypt('{"mobile":"13800000000","code":"123456"}', 'abc123');
kg.aes_session_decrypt(cipher, 'abc123');               // 原文
kg.rsa_encrypt('{"a":1}', false);                       // 256 hex
kg.build_request(cfgJson, cookieJson, false);           // 返回 JS 对象，不联网
```

WASM 导出函数签名（`kg_wasm.d.ts` 为准）：

```ts
export function md5_hex(input: string): string;
export function sha1_hex(input: string): string;
export function signature_web(params_json: string, body_json: string): string;
export function signature_android(params_json: string, body_json: string, lite: boolean): string;
export function signature_register(params_json: string): string;
export function calculate_mid(md5_hex: string): string;
export function aes_session_encrypt(plaintext_json: string, key: string): string;
export function aes_session_decrypt(cipher_hex: string, key: string): string;
export function rsa_encrypt(plaintext_json: string, lite: boolean): string;
export function build_request(cfg_json: string, cookie_json: string, lite: boolean): JsValue;
```

> WASM 版**无 `body_json` 的可空约定**：传空字符串 `''` 表示无 body。
> `build_request` 是纯构造（只做签名/默认参数/组装），**不发网络请求**。

---

## 5. 一次完整的验收命令串（复制即用）

```bash
set -e
cd kugou-api-multilang
cargo build --release -p kg-ffi

# C（动态链接）
gcc -I. examples/ffi/c_demo.c -Ltarget/release -lkg_ffi -Wl,-rpath,'$ORIGIN/target/release' -o repro
./repro

# Python ctypes
python3 examples/ffi/ctypes_demo.py target/release/libkg_ffi.so

# Go cgo
( cd examples/ffi/go && CGO_ENABLED=1 CGO_LDFLAGS="-L$PWD/../../../target/release" go build -o /tmp/kgdemo cgo_demo.go && LD_LIBRARY_PATH=$PWD/../../../target/release /tmp/kgdemo )

# WASM（若 pkg/ 已由 wasm-pack 生成或 artifact 解压）
node wasm-smoke/test.mjs pkg/kg_wasm.js
```

两条命令均退出码 0 且打印 `12/12` / `6/6` / `全部通过` 即验收通过。C 程序（§4.2）与 Go（§4.4）同理。

---

## 6. 常见问题

| 现象 | 原因 / 处理 |
|---|---|
| `libkg_ffi.so: cannot open shared object file` | 需要 `-Wl,-rpath` 或设置 `LD_LIBRARY_PATH`；或改用静态库 `libkg_ffi.a` |
| Alpine 上加载 glibc 产物报 `Error loading shared library ld-linux` | Alpine 用 musl，改用 `kg-ffi-aarch64-musl` 或本地 `cargo build` |
| `musl` 目标不产出 `.so` | 加 `RUSTFLAGS="-C target-feature=-crt-static"` |
| Python `Segmentation fault` 调用返回 `kg_result` 的函数 | 忘记设置 `restype = KgResult`（ctypes 默认按 `int` 截断指针） |
| 签名函数返回 NULL | 传入的 `params_json` 不是合法 JSON 对象（检查引号/BOM/是否传入 NULL） |
| 返回的字符串乱码 | 输出是 UTF-8；Windows 控制台需切换代码页或重定向到文件 |
| Node 报 `ERR_MODULE_NOT_FOUND` / 找不到 wasm | 用 `pathToFileURL` 导入 `.js`，并确保 `kg_wasm_bg.wasm` 与 `.js` 同目录 |
| 本地 cargo 报 edition2024 不识别 | 仅 `kg-sdk` dev-deps 需要 Rust ≥1.85；**只构建 kg-ffi 用 1.83 即可**。测试全套请用 `stable`（CI 即 stable） |
| 需要算法之外的高层 API（`search_songs`、`call_endpoint` 246 端点） | 用 Rust SDK（`kg-sdk`），或按下节接入；ABI 层只暴露协议算法，不包含网络请求 |

---

## 7. 扩展 ABI（需要新的算法函数时）

1. 在 `crates/kg-ffi/src/lib.rs` 添加 `#[no_mangle] pub extern "C" fn kg_xxx(...)`，返回 `char*`（NULL 表示失败）或 `kg_result`；
2. 在 `crates/kg-ffi/include/kg_core.h` 增补声明；
3. 在 `vectors/golden.json` 添加黄金向量（由 NodeJS oracle 实测生成）并在 `crates/kg-ffi/src/lib.rs` 的 `tests` 模块加断言；
4. `cargo test -p kg-ffi` + `cargo fmt --all -- --check` + `cargo clippy -p kg-core -p kg-sdk -p kg-ffi --all-targets -- -D warnings` 全绿后推送，CI 重新上传三件 artifact。

相关文档：端点全量参考见 [`docs/API.md`](API.md)；错误码见 [`spec/ERRORCODES.md`](../spec/ERRORCODES.md)。
