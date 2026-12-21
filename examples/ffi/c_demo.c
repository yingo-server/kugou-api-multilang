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
