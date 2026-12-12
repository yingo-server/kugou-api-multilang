// wasm 冒烟测试：验证 CI 构建的 kg-wasm (nodejs) 产物在 Node 中可直接运行
//
// 用法：
//   node wasm-smoke/test.mjs <kg-wasm nodejs 产物 index.js>
// 例：
//   node wasm-smoke/test.mjs pkg/kg_wasm.js
//
// 说明：wasm 侧只暴露纯函数（签名/加密），不做网络请求；
// 这是「本机拉产物跑测试、不本地构建」的验证入口。

import assert from 'node:assert';
import { pathToFileURL } from 'node:url';
import { existsSync } from 'node:fs';
import path from 'node:path';

let [pkg] = process.argv.slice(2);
if (!pkg) {
  console.error('用法: node wasm-smoke/test.mjs <kg-wasm nodejs 产物 .js>');
  process.exit(2);
}
// 允许传目录：自动找 kg_wasm.js / index.js
if (existsSync(pkg) && !pkg.endsWith('.js')) {
  for (const cand of ['kg_wasm.js', 'index.js', 'kg-wasm.js']) {
    const p = path.join(pkg, cand);
    if (existsSync(p)) { pkg = p; break; }
  }
}
if (!existsSync(pkg)) {
  console.error('找不到 wasm 产物:', pkg);
  process.exit(2);
}
const kg = await import(pathToFileURL(path.resolve(pkg)).href);

// ---- 1. signature_web（黄金向量：49fe867a...）----
const webParams = JSON.stringify({
  appid: 1001,
  clientver: 11430,
  mid: 'x',
  dfid: '-',
  uuid: '-',
  clienttime: 1700000000,
});
const webSig = kg.signature_web(webParams, '');
assert.equal(webSig, '49fe867a331ad724d93122546d1c00ae', 'signature_web 与黄金向量不一致');
console.log('OK  signature_web =', webSig);

// ---- 2. signature_android（黄金向量：052a67e1...）----
const androidParams = JSON.stringify({
  appid: 1001,
  clientver: 11430,
  mid: 'abc',
  dfid: '-',
  clienttime: 1700000000,
  hash: '2B9F770516C05517A2EDD07AE0E39743',
});
const androidSig = kg.signature_android(androidParams, '', false);
assert.equal(androidSig, '052a67e1a16f703a4eff97570472cc80', 'signature_android 与黄金向量不一致');
console.log('OK  signature_android =', androidSig);

// ---- 3. signature_register（黄金向量：a7836eb6...）----
const regSig = kg.signature_register(JSON.stringify({ b: '2', a: '1', c: '3' }));
assert.equal(regSig, 'a7836eb68ad8a7b16376d2f1b49bee53', 'signature_register 与黄金向量不一致');
console.log('OK  signature_register =', regSig);

// ---- 4. calculate_mid（先 md5 再转十进制；黄金向量 mid_1）----
const mid = kg.calculate_mid('0f607264fc6318a92b9e13c65db7cd3c');
assert.equal(mid, '78636283283860934464203133498772801020', 'calculate_mid 与黄金向量不一致');
console.log('OK  calculate_mid =', mid);

// ---- 5. AES 会话 round-trip（黄金向量 aes_enc_hex）----
const plain = JSON.stringify({ mobile: '13800000000', code: '123456' });
const enc = kg.aes_session_encrypt(plain, 'abc123');
assert.equal(
  enc,
  '9f12504f26fb76bf944092b797d2605e5d7c0b64281add20d62984cdc95964551de465cc89be5c8880a99623318116bb',
  'aes_session_encrypt 与黄金向量不一致'
);
const dec = kg.aes_session_decrypt(enc, 'abc123');
assert.equal(dec, plain, 'AES 会话解密不一致');
console.log('OK  aes session round-trip');

// ---- 6. md5_hex（中文 UTF-8；黄金向量 md5_cn）----
const md5 = kg.md5_hex('周杰伦');
assert.equal(md5, '7a8941058aaf4df5147042ce104568da', 'md5_hex 与黄金向量不一致');
console.log('OK  md5_hex =', md5);

console.log('\n=== wasm 冒烟测试全部通过（6/6）===');
