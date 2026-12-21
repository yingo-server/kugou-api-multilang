// Go cgo 调用 kg-ffi 示例（证明「Rust 一份实现，Go 零重写接入」）
//
// 构建（示例目录无 go.mod，需按文件名构建；在仓库根先 cargo build --release -p kg-ffi）：
//   cd examples/ffi/go
//   CGO_ENABLED=1 CGO_LDFLAGS="-L$PWD/../../../target/release" go build -o /tmp/kgdemo cgo_demo.go
//   LD_LIBRARY_PATH=$PWD/../../../target/release /tmp/kgdemo
//
// 期望：输出与 NodeJS 原项目一致的签名值。
package main

/*
#cgo LDFLAGS: -L${SRCDIR} -lkg_ffi -lm
#include <stdlib.h>
#include <stdint.h>

typedef struct kg_error {
    int32_t code;
    char*   message;
} kg_error;

typedef struct kg_result {
    char*    value;
    kg_error error;
} kg_result;

char* kg_md5_hex(const char* input);
char* kg_signature_android(const char* params_json, const char* body_json, int32_t lite);
char* kg_calculate_mid(const char* input);
void  kg_string_free(char* s);
kg_result kg_aes_encrypt(const char* plaintext, const char* key_str);
kg_result kg_generate_simulate(const char* mid, const char* userid, const char* dfid, const char* webgl_hash);
*/
import "C"

import (
	"fmt"
	"os"
)

func take(p *C.char) string {
	if p == nil {
		return ""
	}
	s := C.GoString(p)
	C.kg_string_free(p)
	return s
}

func main() {
	failed := 0
	check := func(name, got, want string) {
		if got == want {
			fmt.Printf("OK   %s = %s\n", name, got)
			return
		}
		fmt.Printf("FAIL %s = %s (want %s)\n", name, got, want)
		failed++
	}

	check("md5_hex", take(C.kg_md5_hex(C.CString("周杰伦"))), "7a8941058aaf4df5147042ce104568da")

	check("calculate_mid",
		take(C.kg_calculate_mid(C.CString("0f607264fc6318a92b9e13c65db7cd3c"))),
		"78636283283860934464203133498772801020")

	params := C.CString(`{"appid":1001,"clientver":11430,"mid":"abc","dfid":"-","clienttime":1700000000,"hash":"2B9F770516C05517A2EDD07AE0E39743"}`)
	check("signature_android",
		take(C.kg_signature_android(params, C.CString(""), 0)),
		"052a67e1a16f703a4eff97570472cc80")

	plain := C.CString(`{"mobile":"13800000000","code":"123456"}`)
	r := C.kg_aes_encrypt(plain, C.CString("abc123"))
	got := ""
	if r.value != nil {
		got = take(r.value)
	}
	check("aes_encrypt", got,
		"9f12504f26fb76bf944092b797d2605e5d7c0b64281add20d62984cdc95964551de465cc89be5c8880a99623318116bb")

	sim := C.kg_generate_simulate(C.CString("m"), C.CString("1"), C.CString("d"), C.CString("w"))
	if sim.error.code != 0 || sim.value == nil {
		fmt.Println("FAIL generate_simulate: code=", sim.error.code)
		failed++
	} else {
		fmt.Printf("OK   generate_simulate = %.80s...\n", take(sim.value))
	}

	if failed > 0 {
		fmt.Printf("\n=== 失败 %d 项 ===\n", failed)
		os.Exit(1)
	}
	fmt.Println("\n=== C ABI (cgo) 全部通过 ===")
}
