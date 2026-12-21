#!/usr/bin/env python3
"""从 spec/endpoints.json + spec/requests.json 生成 docs/API.md（246 端点全量参考）。

用法:
    python3 dev-tools/gen_api_docs.py
"""
import json
import pathlib
import re
from collections import defaultdict

ROOT = pathlib.Path(__file__).resolve().parent.parent
SPEC = ROOT / "spec"
OUT = ROOT / "docs" / "API.md"

# 手写适配器 → SDK 方法名（未在模板里的 21 个端点）
MANUAL = {
    "login_qr_create": "login_qr_create(key)",
    "login_wx_check": "login_wx_check(uuid)",
    "login_wx_create": "login_wx_create(...)",
    "login_openplat": "login_openplat(...)",
    "login_qq_qr_create": "login_qq_qr_create()  [developing]",
    "login_qq_qr_check": "login_qq_qr_check(params)  [developing]",
    "playlist_update": "playlist_update(&PlaylistUpdateOptions)",
    "playlist_sort": "playlist_sort(total_ver, data)",
    "playlist_tracks_sort": "playlist_tracks_sort(...)",
    "playlist_pic": "playlist_pic(total_ver, data)",
    "playlist_pic_upload": "playlist_pic_upload(...)",
    "user_update": "user_update(...)",
    "user_visitors": "user_visitors(...)",
    "user_preference_update": "user_preference_update(...)",
    "user_update_avatar": "user_update_avatar(...)",
    "user_batch_union_vipinfo": "user_batch_union_vipinfo(&[i64])",
    "user_batch_union_vipinfo_v1": "user_batch_union_vipinfo_v1(...)",
    "user_cloud_upload": "user_cloud_upload(...)  [developing]",
    "youth_playhistory_get": "youth_playhistory_get(Option<&str>)",
    "youth_playhistory_upload": "youth_playhistory_upload(&[Value])",
    "user_listen_report": "— 未实现（有状态遥测会话机，见 README）",
}

DEVELOPING = {"user_cloud_upload", "login_qq_qr_create", "login_qq_qr_check"}


def wire_of(ep, req):
    """返回 [(method, url, x_router, base_url)]"""
    out = []
    for w in ep.get("wire") or []:
        out.append((w.get("method") or "-", w.get("url") or "", w.get("x_router"), w.get("base_url")))
    if not out and req:
        for c in req.get("calls") or []:
            out.append((c.get("method") or "-", c.get("url") or "", c.get("x_router"), c.get("base_url")))
    return out


def auth_hint(ep, req):
    hints = []
    if ep.get("credential_flow"):
        hints.append("登录流程")
    if ep.get("uses_qrcode"):
        hints.append("二维码")
    if ep.get("uses_cloud_request"):
        hints.append("云歌单AES")
    if ep.get("uses_weixin"):
        hints.append("微信")
    if ep.get("uses_qq_ptlogin"):
        hints.append("QQ")
    if ep.get("uses_axios_direct"):
        hints.append("直连")
    cf = ep.get("cookie_fields") or []
    if cf:
        hints.append("cookie/参数: " + ", ".join(sorted(set(cf))))
    return "；".join(hints)


def esc(s):
    return str(s).replace("|", "\\|").replace("\n", " ")


def main():
    eps = json.loads((SPEC / "endpoints.json").read_text())["endpoints"]
    reqs = json.loads((SPEC / "requests.json").read_text())["endpoints"]
    by_name = {e["name"]: e for e in eps}

    groups = defaultdict(list)
    for e in eps:
        groups[e.get("domains") or "other"].append(e)

    lines = []
    ap = lines.append
    ap("# API 端点参考（全量 246）")
    ap("")
    ap("> 本文件由 `dev-tools/gen_api_docs.py` 从 `spec/endpoints.json` + `spec/requests.json` 自动生成，请勿手改。")
    ap("")
    ap("## 怎么调用")
    ap("")
    ap("所有端点通过统一的 `KgClient` 调用，返回统一信封 `KgResponse<T>`：")
    ap("")
    ap("```rust")
    ap("// 1) 模板驱动（225 个端点，含 6 个多操作端点）")
    ap('let mut inputs = serde_json::Map::new();')
    ap('inputs.insert("keyword".into(), serde_json::json!("周杰伦"));')
    ap('let resp = client.call_endpoint("search", inputs)?;')
    ap("")
    ap("// 2) 类型化方法（常用端点，返回统一模型）")
    ap('let songs = client.search_songs("周杰伦", 1, 30)?;')
    ap("")
    ap("// 3) 多操作端点：先查操作名，再传 operation 输入")
    ap('let ops = KgClient::endpoint_operations("listen_together_chat");')
    ap('// -> ["send", "history"]')
    ap("```")
    ap("")
    ap("| 调用方式 | 数量 | 说明 |")
    ap("|---|---:|---|")
    ap("| 模板驱动 `call_endpoint(name, inputs)` | %d | 参数名 = 下表「输入」列 |" % sum(1 for e in eps if e["name"] in reqs))
    ap("| 手写适配器（SDK 方法，含 1 个未实现） | %d | 见「手写适配器」章节 |" % sum(1 for e in eps if e["name"] not in reqs))
    ap("| **合计** | **%d** | 其中 3 个 `stability: developing` |" % len(eps))
    ap("")
    ap("说明列标记：")
    ap("- `✅ verified` — 真实网关实测通过（oracle 记录）")
    ap("- `[developing]` — 响应带 `stability: \"developing\"` 元数据，协议可能变更")
    ap("- `手写` — 非模板驱动，需用对应 SDK 方法")
    ap("")
    ap("---")
    ap("")
    ap("## 分类汇总")
    ap("")
    ap("| 分类 | 端点数 |")
    ap("|---|---:|")
    for g in sorted(groups):
        ap("| [`%s`](#%s) | %d |" % (g, g.lower().replace(" ", "-"), len(groups[g])))
    ap("")
    ap("---")
    ap("")

    for g in sorted(groups):
        ap("## %s" % g)
        ap("")
        ap("| 端点 | 方式 | HTTP | 输入 | 备注 |")
        ap("|---|---|---|---|---|")
        for e in sorted(groups[g], key=lambda x: x["name"]):
            name = e["name"]
            req = reqs.get(name)
            ws = wire_of(e, req)
            if ws:
                http = "<br>".join(
                    "`%s %s`%s" % (m, u, (" → `%s`" % (xr or bu)) if (xr or bu) else "")
                    for m, u, xr, bu in ws[:3]
                )
            else:
                http = "-"
            if name in MANUAL:
                mode = "手写"
                inputs = "-"
            elif req is not None:
                mode = "模板"
                ins = req.get("inputs") or []
                ops = sorted((req.get("operations") or {}).keys())
                inputs = "、".join("`%s`" % i for i in ins) if ins else "(无)"
                if ops:
                    inputs += "；**operation**: " + " / ".join("`%s`" % o for o in ops)
            else:
                mode = "-"
                inputs = "、".join("`%s`" % p for p in (e.get("params") or []) if p != "cookie") or "-"
            notes = []
            if e.get("verified"):
                notes.append("✅ verified")
            if name in DEVELOPING:
                notes.append("`[developing]`")
            if name in MANUAL:
                notes.append("`%s`" % MANUAL[name])
            if e.get("wire_status") == "manual_required":
                notes.append("上行路径需手填")
            note = e.get("note") or ""
            if note and "未实测" not in note:
                notes.append(esc(note))
            ah = auth_hint(e, req)
            if ah:
                notes.append("需/涉及：" + esc(ah))
            ap("| `%s` | %s | %s | %s | %s |" % (name, mode, http, esc(inputs), "；".join(notes) or "-"))
        ap("")

    ap("---")
    ap("")
    ap("## 手写适配器（%d 个）" % sum(1 for e in eps if e["name"] not in reqs))
    ap("")
    ap("| 端点 | SDK 方法 | 说明 |")
    ap("|---|---|---|")
    for e in sorted(eps, key=lambda x: x["name"]):
        if e["name"] not in reqs:
            ap("| `%s` | `%s` | %s |" % (e["name"], MANUAL.get(e["name"], "-"), esc(e.get("note") or "-")))
    ap("")
    ap("## 类型化方法（最常用，返回统一模型）")
    ap("")
    ap("```rust")
    ap("client.search_songs(keyword, page, pagesize)      // -> Song")
    ap("client.song_detail(hash)                           // -> Song")
    ap("client.album_detail(id)                            // -> Album")
    ap("client.song_url(hash, quality)                     // -> PlayUrl")
    ap("client.rank_list()                                 // -> Value")
    ap("client.lyric_search(keyword) / lyric_get(id, accesskey) // -> Lyric")
    ap("client.login_qr_key() / login_qr_check(key)       // -> Credential")
    ap("client.login_token(token) / login_cellphone(mobile, code) / login_password(user, pwd)")
    ap("client.register_dev() / generate_simulate()")
    ap("```")
    ap("")
    ap("完整方法签名见 `crates/kg-sdk/src/lib.rs`。")
    ap("")

    OUT.write_text("\n".join(lines) + "\n")
    print("wrote", OUT, len(lines), "lines")


if __name__ == "__main__":
    main()
