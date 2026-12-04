#!/usr/bin/env node
/**
 * kg-extract (dev tool) — 从 KuGouMusicApi/module/*.js 提取接口规格
 * 产出 spec/endpoints.json + spec/errors.json
 * 离线运行，仅静态分析源码。
 */
const fs = require('fs');
const path = require('path');

const MOD_DIR = process.argv[2] || path.join(__dirname, '../../KuGouMusicApi/module');
const OUT_DIR = process.argv[3] || path.join(__dirname, '../../spec');
fs.mkdirSync(OUT_DIR, { recursive: true });

const files = fs.readdirSync(MOD_DIR).filter(f => f.endsWith('.js') && !f.startsWith('_'));
const endpoints = [];

for (const file of files) {
  const name = file.replace(/\.js$/, '');
  const src = fs.readFileSync(path.join(MOD_DIR, file), 'utf8');
  const ep = {
    name,
    route: '/' + name.replace(/_/g, '/'),
    domains: name.split('_')[0],
    complexity: 'static',
    calls: [],
    params: [...new Set([...src.matchAll(/params\??\.(\w+)/g)].map(m => m[1]))].sort(),
    cookie_fields: [...new Set([...src.matchAll(/cookie\??\.(\w+)/g)].map(m => m[1]))].sort(),
    uses_cloud_request: /createCloudRequest|cloudlist/.test(src),
    uses_qrcode: /require\('qrcode'\)/.test(src),
    uses_axios_direct: /require\('axios'\)/.test(src),
    uses_weixin: /api\.weixin\.qq\.com/.test(src),
    uses_qq_ptlogin: /ptlogin2\.qq\.com/.test(src),
    notes: [],
  };

  // 抓取每个 useAxios 调用块的关键字段（含 createCloudRequest）
  const callRe = /useAxios\(\{([\s\S]*?)\n\s{4,6}\}\)/g;
  let m, callIdx = 0;
  while ((m = callRe.exec(src)) !== null) {
    const body = m[1];
    const pick = (re) => { const r = body.match(re); return r ? r[1].trim() : null; };
    const urlRaw = pick(/url:\s*(`[^`]*`|'[^']*'|"[^"]*")/);
    const method = pick(/method:\s*'(\w+)'/) || 'GET';
    const enc = pick(/encryptType:\s*'(\w+)'/) || 'android';
    const router = pick(/'x-router':\s*'([^']+)'/);
    const baseURL = pick(/baseURL:\s*(`[^`]*`|'[^']*')/);
    const call = {
      index: callIdx++,
      url: urlRaw ? urlRaw.replace(/^`|`$/g, '') : null,
      method: method.toUpperCase(),
      encrypt: enc,
      x_router: router,
      base_url: baseURL ? baseURL.replace(/^`|`$/g, '').replace(/'/g, '') : null,
      is_get: /method:\s*'GET'/i.test(body),
      has_data: /data:/.test(body),
      has_response_type_arraybuffer: /arraybuffer/.test(body),
    };
    ep.calls.push(call);
  }

  // 复杂度判定：多调用 / 条件分支密集 / 特殊依赖
  const branchCount = (src.match(/\bif\b/g) || []).length;
  if (ep.calls.length > 2 || branchCount > 10 || ep.uses_cloud_request ||
      ep.uses_weixin || ep.uses_qq_ptlogin || ep.uses_axios_direct ||
      /secu_params|cryptoAesDecrypt/.test(src)) {
    ep.complexity = 'complex';
  }
  if (/secu_params/.test(src)) ep.notes.push('credential_aes_session');
  if (/secu_params/.test(src)) ep.credential_flow = true;
  if (/login_by_openplat/.test(src)) ep.notes.push('openplat');
  if (/qrcode|get_userinfo_qrcode/.test(src) && /^login_qr/.test(name)) ep.notes.push('qr_poll');
  endpoints.push(ep);
}

const summary = {
  total: endpoints.length,
  static: endpoints.filter(e => e.complexity === 'static').length,
  complex: endpoints.filter(e => e.complexity === 'complex').length,
  credential_flows: endpoints.filter(e => e.credential_flow).length,
  by_domain: endpoints.reduce((acc, e) => { acc[e.domains] = (acc[e.domains] || 0) + 1; return acc; }, {}),
};

fs.writeFileSync(path.join(OUT_DIR, 'endpoints.json'), JSON.stringify({ summary, endpoints }, null, 2));
console.log('extracted:', JSON.stringify(summary));

// ---- errors.json：从 ERRORCODES.md 提取错误码表 ----
const errMd = fs.readFileSync(path.join(MOD_DIR, '../docs/ERRORCODES.md'), 'utf8');
const errors = {};
for (const line of errMd.split('\n')) {
  const m = line.match(/^\|\s*(\d+)\s*\|\s*([^|]+?)\s*\|\s*([^|]+?)\s*\|/);
  if (m) errors[m[1]] = { message: m[2], scenario: m[3] };
}
fs.writeFileSync(path.join(OUT_DIR, 'errors.json'), JSON.stringify(errors, null, 2));
console.log('errors:', Object.keys(errors).length);
