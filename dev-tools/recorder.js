#!/usr/bin/env node
/**
 * kg-recorder — 用原项目 module 捕获真实请求构造（参数模板）
 *
 * 原理：给每个 module 注入 mock useAxios，传带标记值的 params，
 * 捕获它构造出的 {url, method, params, data, headers, encryptType}，
 * 再把标记值还原成 {input.xxx} 占位符 → 参数模板。
 *
 * 产出：spec/requests.json —— Rust invoke 按模板填参即可，无需重写映射逻辑。
 *
 * 离线运行，不联网（useAxios 被 mock）。
 */
const fs = require('fs');
const path = require('path');

const KG_ROOT = process.argv[2] || '/var/minis/workspace/KuGouMusicApi';
const OUT = process.argv[3] || path.join(__dirname, '../spec/requests.json');
const MOD_DIR = path.join(KG_ROOT, 'module');

// 静音 module 内部日志（如 generate_simulate 的 console.log）
const realLog = console.log;
console.log = () => {};

// 标记前缀：用于从捕获结果中还原出输入字段名
const MARK = '__KGIN__';
const mark = (name) => `${MARK}${name}`;

// 从 module 源码里静态收集 params.xxx / params?.xxx 访问的字段
function collectParamKeys(src) {
  const keys = new Set();
  for (const m of src.matchAll(/params\?\.([A-Za-z_]\w*)/g)) keys.add(m[1]);
  for (const m of src.matchAll(/params\.([A-Za-z_]\w*)/g)) keys.add(m[1]);
  keys.delete('cookie');
  return [...keys];
}

// 递归把标记值还原成 {input.xxx} 占位符（大小写不敏感：module 可能对值做 toLowerCase）
function templatize(value) {
  if (typeof value === 'string') {
    const lower = value.toLowerCase();
    const markLower = MARK.toLowerCase();
    if (lower.startsWith(markLower)) {
      return { __input: lower.slice(markLower.length) };
    }
    if (lower.includes(markLower)) {
      return { __interpolate: lower.replaceAll(markLower, '{') };
    }
    return value;
  }
  if (typeof value === 'number') {
    // 数字无法标记，保留为字面量（默认值/固定值）
    return value;
  }
  if (Array.isArray(value)) return value.map(templatize);
  if (value && typeof value === 'object') {
    const out = {};
    for (const [k, v] of Object.entries(value)) out[k] = templatize(v);
    return out;
  }
  return value;
}

async function main() {

// 从 createDomainHandler({...}) 里提取操作名
function collectOperations(src) {
  const m = src.match(/createDomainHandler\(\{([\s\S]*?)\n\}\)/);
  if (!m) return [];
  const body = m[1];
  const ops = [];
  const re = /^  ([A-Za-z_]\w*): \{/gm;
  let r;
  while ((r = re.exec(body)) !== null) ops.push(r[1]);
  return ops;
}

const results = {};
const files = fs.readdirSync(MOD_DIR).filter((f) => f.endsWith('.js') && !f.startsWith('_'));

let ok = 0;
let failed = 0;
const failures = [];

for (const file of files) {
  const name = file.replace(/\.js$/, '');
  let mod;
  try {
    mod = require(path.join(MOD_DIR, file));
  } catch (e) {
    failures.push([name, 'require: ' + e.message]);
    failed++;
    continue;
  }
  if (typeof mod !== 'function') {
    continue; // 非 handler 模块
  }

  const src = fs.readFileSync(path.join(MOD_DIR, file), 'utf8');
  const keys = collectParamKeys(src);

  // 构造输入：所有参数都给标记值（字符串形式）
  const params = {};
  for (const k of keys) params[k] = mark(k);
  // 类型敏感参数给合理兜底（避免 Number(mark) 变 NaN 而丢失字段）
  // 数值语义字段给数字；但 album_id/hash/album_audio_id 常是逗号列表 → 保持字符串
  for (const k of ['page', 'pagesize', 'duration', 'page_id', 'pid', 'cmd', 'version', 'clientver', 'plat', 'appid', 'mixId', 'songId', 'show_detail', 'tuid', 't_userid', 'listid', 'total_ver', 'mixsongid', 'special_id', 'childrenid', 'songid', 'albumid']) {
    if (k in params) params[k] = 1;
  }
  // 逗号列表字段：给单个标记值即可（split 后仍是标记）
  for (const k of ['album_id', 'hash', 'album_audio_id', 'hashs', 'ids']) {
    if (k in params) params[k] = mark(k);
  }
  if ('type' in params) params.type = 'song';
  if ('quality' in params) params.quality = '128';
  // 特例：发现页卡片需要合法卡片 ID 数组与端点名
  if ('cards' in params) params.cards = [3001];
  if ('endpoint' in params) params.endpoint = 'youth_recommend';
  if ('card_size' in params) params.card_size = 3;
  // 特例：单卡片接口需要合法 card_id
  if ('card_id' in params) params.card_id = 3001;
  params.cookie = {
    dfid: 'DFID',
    KUGOU_API_MID: 'MID',
    token: 'TOKEN',
    userid: 1,
    KUGOU_API_GUID: 'GUID',
    KUGOU_API_DEV: 'DEV',
    KUGOU_API_MAC: 'MAC',
    t1: 'T1',
  };

  const calls = [];
  const mockAxios = (cfg) => {
    if (calls.length < 8) {
      calls.push({
        url: cfg.url,
        method: (cfg.method || 'GET').toUpperCase(),
        base_url: cfg.baseURL || null,
        x_router: cfg.headers?.['x-router'] || null,
        kg_tid: cfg.headers?.['kg-tid'] || null,
        encrypt: cfg.encryptType || 'android',
        clear_default_params: !!cfg.clearDefaultParams,
        raw_params: cfg.params ? templatize(cfg.params) : null,
        raw_data: cfg.data ? templatize(cfg.data) : null,
      });
    }
    // 返回可解析的假响应：让 await 之后的第二次/级联调用也能被捕获
    return Promise.resolve({ status: 200, body: { status: 1, error_code: 0, data: {} }, cookie: [], headers: {} });
  };

  // ---- 工厂模式（createDomainHandler / operation === 'x'）：逐 operation 录制 ----
  let factoryOps = collectOperations(src);
  if (factoryOps.length === 0 && /\boperation\b/.test(src)) {
    // 形如 if (operation === 'add_task')
    const re = /operation\s*===?\s*['"]([\w-]+)['"]/g;
    let m2;
    while ((m2 = re.exec(src)) !== null) factoryOps.push(m2[1]);
    if (factoryOps.length) factoryOps = [...new Set(factoryOps)];
  }
  if (factoryOps.length > 0) {
    const operations = {};
    let opOk = 0;
    for (const op of factoryOps) {
      calls.length = 0;
      try {
        const p2 = { ...params, operation: op };
        const ret2 = mod(p2, mockAxios);
        if (ret2 && typeof ret2.then === 'function') {
          await Promise.race([ret2.catch(() => {}), new Promise((r) => setTimeout(r, 150))]);
        } else {
          await new Promise((r) => setTimeout(r, 5));
        }
        if (calls.length > 0) {
          operations[op] = calls.slice();
          opOk++;
        }
      } catch (e) {
        // 忽略单个 op 失败
      }
    }
    if (opOk > 0) {
      results[name] = { inputs: [...keys, 'operation'], operations, branch: 'operations' };
      ok++;
      continue;
    }
    failures.push([name, 'factory: no operation captured']);
    failed++;
    continue;
  }

  try {
    const ret = mod(params, mockAxios);
    // 编排型 module 会 await 首个调用后再发第二个：等待其完成
    if (ret && typeof ret.then === 'function') {
      await Promise.race([ret.catch(() => {}), new Promise((r) => setTimeout(r, 200))]);
    } else {
      await new Promise((r) => setTimeout(r, 10));
    }
    if (calls.length > 0) {
      results[name] = {
        inputs: keys,
        calls,
        branch: calls.length > 1 ? 'orchestrated' : 'single',
      };
      ok++;
    } else {
      failures.push([name, 'no useAxios call captured']);
      failed++;
    }
  } catch (e) {
    failures.push([name, 'invoke: ' + e.message]);
    failed++;
  }
}

fs.writeFileSync(OUT, JSON.stringify({ generated: new Date().toISOString(), endpoints: results, failures }, null, 2));
realLog(`captured: ${ok}, failed: ${failed}, total modules: ${files.length}`);
if (failures.length) {
  realLog('failures (first 15):');
  failures.slice(0, 15).forEach(([n, r]) => realLog('  ', n, '→', r.slice(0, 80)));
}

}

main();
