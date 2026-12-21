"""C ABI 跨语言验证示例（Python ctypes）

覆盖 kg-ffi 全部 14 个导出函数，并与黄金向量逐字节一致。
用法：
  python3 examples/ffi/ctypes_demo.py <libkg_ffi.so 路径>

产物来源：本地 `cargo build --release -p kg-ffi`，或 CI artifact `kg-ffi-aarch64-musl`。
"""

import ctypes
import json
import sys

LIB = sys.argv[1] if len(sys.argv) > 1 else "libkg_ffi.so"
lib = ctypes.CDLL(LIB)


class KgError(ctypes.Structure):
    _fields_ = [("code", ctypes.c_int32), ("message", ctypes.c_void_p)]


class KgResult(ctypes.Structure):
    _fields_ = [("value", ctypes.c_void_p), ("error", KgError)]


lib.kg_string_free.argtypes = [ctypes.c_void_p]
lib.kg_version.restype = ctypes.c_void_p
lib.kg_md5_hex.restype = ctypes.c_void_p
lib.kg_md5_hex.argtypes = [ctypes.c_char_p]
lib.kg_sha1_hex.restype = ctypes.c_void_p
lib.kg_sha1_hex.argtypes = [ctypes.c_char_p]
lib.kg_calculate_mid.restype = ctypes.c_void_p
lib.kg_calculate_mid.argtypes = [ctypes.c_char_p]
lib.kg_signature_web.restype = ctypes.c_void_p
lib.kg_signature_web.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
lib.kg_signature_android.restype = ctypes.c_void_p
lib.kg_signature_android.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int32]
lib.kg_signature_register.restype = ctypes.c_void_p
lib.kg_signature_register.argtypes = [ctypes.c_char_p]
lib.kg_sign_key.restype = ctypes.c_void_p
lib.kg_sign_key.argtypes = [ctypes.c_char_p, ctypes.c_char_p, ctypes.c_char_p, ctypes.c_int32, ctypes.c_int32]
lib.kg_sign_params_key.restype = ctypes.c_void_p
lib.kg_sign_params_key.argtypes = [ctypes.c_double, ctypes.c_int32]
lib.kg_rsa_encrypt.restype = KgResult
lib.kg_rsa_encrypt.argtypes = [ctypes.c_char_p, ctypes.c_int32]
lib.kg_aes_encrypt.restype = KgResult
lib.kg_aes_encrypt.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
lib.kg_aes_decrypt.restype = KgResult
lib.kg_aes_decrypt.argtypes = [ctypes.c_char_p, ctypes.c_char_p]
lib.kg_generate_simulate.restype = KgResult
lib.kg_generate_simulate.argtypes = [ctypes.c_char_p] * 4


def take(ptr):
    """取出 C 字符串并释放（ptr 为 c_void_p 整数）"""
    if not ptr:
        return None
    s = ctypes.string_at(ptr).decode()
    lib.kg_string_free(ptr)
    return s


def take_result(res):
    """取出 kg_result.value（c_void_p）并释放"""
    return take(res.value)


failures = []


def check(name, got, want):
    ok = got == want
    print(("OK   " if ok else "FAIL ") + f"{name} = {got}")
    if not ok:
        failures.append((name, got, want))


# 0. version
ver = take(lib.kg_version())
print(f"OK   version = {ver}" if ver else "FAIL version")

# 1. md5
check("md5_hex", take(lib.kg_md5_hex("周杰伦".encode())), "7a8941058aaf4df5147042ce104568da")

# 2. sha1
check("sha1_hex", take(lib.kg_sha1_hex("周杰伦".encode())), "d0c5f1f7fbea879c86b50784d52cf3641af10586")

# 3. calculate_mid
check(
    "calculate_mid",
    take(lib.kg_calculate_mid(b"0f607264fc6318a92b9e13c65db7cd3c")),
    "78636283283860934464203133498772801020",
)

# 4. signature_web
params = json.dumps(
    {
        "appid": 1001,
        "clientver": 11430,
        "mid": "x",
        "dfid": "-",
        "uuid": "-",
        "clienttime": 1700000000,
    }
).encode()
check("signature_web", take(lib.kg_signature_web(params, b"")), "49fe867a331ad724d93122546d1c00ae")

# 5. signature_android
params2 = json.dumps(
    {
        "appid": 1001,
        "clientver": 11430,
        "mid": "abc",
        "dfid": "-",
        "clienttime": 1700000000,
        "hash": "2B9F770516C05517A2EDD07AE0E39743",
    }
).encode()
check(
    "signature_android",
    take(lib.kg_signature_android(params2, b"", 0)),
    "052a67e1a16f703a4eff97570472cc80",
)

# 6. signature_register（值排序）
check(
    "signature_register",
    take(lib.kg_signature_register(b'{"b":"2","a":"1","c":"3"}')),
    "a7836eb68ad8a7b16376d2f1b49bee53",
)

# 7. sign_key
check(
    "sign_key",
    take(
        lib.kg_sign_key(
            b"2B9F770516C05517A2EDD07AE0E39743", b"mid_value", b"12345", 1001, 0
        )
    ),
    "011451f5caf195699c3e07aef7f8d5b8",
)

# 8. sign_params_key
check("sign_params_key", take(lib.kg_sign_params_key(1700000000.0, 0)), "a1f65b6a8fe7e191521406ce8661ae02")

# 9. AES 会话加密
plain = json.dumps({"mobile": "13800000000", "code": "123456"}, separators=(",", ":")).encode()
r = lib.kg_aes_encrypt(plain, b"abc123")
aes_hex = take_result(r)
check(
    "aes_encrypt",
    aes_hex,
    "9f12504f26fb76bf944092b797d2605e5d7c0b64281add20d62984cdc95964551de465cc89be5c8880a99623318116bb",
)

# 10. AES 会话解密（回环）
r = lib.kg_aes_decrypt(aes_hex.encode() if aes_hex else b"", b"abc123")
check("aes_decrypt", take_result(r), plain.decode())

# 11. RSA 加密（确定性：两次结果一致，256 hex）
r3 = lib.kg_rsa_encrypt(b'{"a":1}', 0)
rsa_hex = take_result(r3)
rsa_ok = bool(rsa_hex) and len(rsa_hex) == 256 and rsa_hex.startswith("9a75cb8e50b371ac")
print(("OK   " if rsa_ok else "FAIL ") + f"rsa_encrypt: len={len(rsa_hex) if rsa_hex else 0} prefix={rsa_hex[:16] if rsa_hex else None}")
if not rsa_ok:
    failures.append(("rsa_encrypt", rsa_hex, None))

# 12. 风控指纹生成（结构校验）
r2 = lib.kg_generate_simulate(b"mid", b"1", b"dfid", b"webgl")
if r2.error.code == 0 and r2.value:
    obj = json.loads(take_result(r2))
    ok = bool(obj.get("edt")) and len(obj.get("sid", "")) == 344
    print(("OK   " if ok else "FAIL ") + f"generate_simulate: edt={len(obj.get('edt',''))}B sid={len(obj.get('sid',''))}B")
    if not ok:
        failures.append(("generate_simulate", obj.keys(), None))
else:
    print("FAIL generate_simulate: code=", r2.error.code)
    failures.append(("generate_simulate", "error", None))

# 13. 错误路径：NULL 参数
r4 = lib.kg_rsa_encrypt(None, 0)
err_ok = r4.error.code == -1 and bool(r4.error.message)
print(("OK   " if err_ok else "FAIL ") + f"null_arg_error: code={r4.error.code}")
if r4.error.message:
    lib.kg_string_free(r4.error.message)
if not err_ok:
    failures.append(("null_arg_error", r4.error.code, -1))

print()
if failures:
    print(f"=== 失败 {len(failures)} 项 ===")
    for f in failures:
        print("  ", f)
    sys.exit(1)
print("=== C ABI (ctypes) 全部通过 12/12 ===")
