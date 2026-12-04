# 酷狗登录凭证统一规范（依据 KuGouMusicApi 源码逆向整理）

> 事实来源：module/login*.js、util/crypto.js、util/helper.js。无真实抓包，
> 所有结论均以原项目"可用"为前提反推。

## 一、凭证统一模型

不同登录路径最终都收敛为**同一套凭证五元组**（源码中各模块以 cookie 形式 push，
字段名完全一致，已逐模块核对）：

```
Credential {
  token      : String   // 核心登录令牌（AES 解密 secu_params 得到，可能为对象或纯字符串）
  userid     : String   // 用户 ID
  vip_type   : Int      // 会员类型（0=非会员）
  vip_token  : String   // 会员令牌
  t1         : String   // 设备绑定令牌（仅 lite 路径参与签名，标准版常为 0/''）
}
```

**统一信封**（覆盖所有登录方式）：
```jsonc
{ "code": 0, "message": "ok", "credential": { token, userid, vip_type, vip_token, t1 }, "raw": {...} }
```
SDK 侧 `client.set_credential(cred)` 后，所有接口自动注入 cookie
（`token/userid/vip_type/vip_token/t1 + dfid/mid`）。

## 二、各登录路径 → 凭证的收敛方式（实测源码逻辑）

| 路径 | 端点 | 凭证获取方式 |
|---|---|---|
| 手机验证码 `login_cellphone` | POST loginserviceretry.kugou.com `/v7/login_by_verifycode` | 响应 `data.secu_params` 用**本机生成的 AES key**（`cryptoAesEncrypt({mobile,code})` 返回的临时 key）解密 → token 对象或字符串 |
| 账号密码 `login` | POST `x-router:login.user.kugou.com` `/v9/login_by_pwd` | 同上，key 来自 `cryptoAesEncrypt({pwd,code})` |
| token 刷新 `login_token` | POST login.user.kugou.com `/v5/login_by_token` | 用固定 AES key `90b8382a1bb4ccdcf063102053fd75b8`（lite: `c24f74ca2820225badc01946dba4fdf7`）解密 `secu_params` |
| 酷狗二维码 `login_qr_*` | login-user.kugou.com `/v2/qrcode` → `/v2/get_userinfo_qrcode` | 轮询 `data.status`：0=过期 1=待扫 2=待确认 **4=成功且 data.token 直接明文返回** |
| QQ 二维码 `login_qq_qr_*` | QQ ptqrlogin 轮询 → 提取 openid/access_token → 酷狗 `/v6/login_by_openplat` | 中间态多（wait/expired/success），最终走 openplat 收敛 |
| 微信 `login_wx_*` / `login_openplat` | 微信 API 换 access_token+openid → 酷狗 `/v6/login_by_openplat`（partnerid=36） | 同密码式：secu_params 解密 |
| 设备注册 `register_dev` | — | 产生 dfid/KUGOU_API_GUID 等**设备凭证**，与用户凭证分开管理 |

## 三、关键陷阱（翻译时必须保留的语义）

1. **secu_params 解密 key 每次调用临时生成**：AES key = `md5(random16).hex`，
   iv = key 后 16 字符；key 经 RSA 包装在 `pk` 参数里发给服务端。**翻译时
   必须完整复刻 cryptoAesEncrypt 三态**（带 key+iv / 不带 key 返回 {str,key} /
   key 为字符串时 key=md5(key)）。
2. **token 解密结果双形态**：可能是 JSON 对象（含 token/userid 等多字段，
   全部并入 cookie）或纯字符串（仅 token）。统一模型需兼容。
3. **QR 轮询状态机**：酷狗 QR(0/1/2/4) 与 QQ QR(wait/expired/成功) 状态语义
   不同，统一为 `{ state: waiting|scanned|authorized|expired, credential? }`。
4. **lite（概念版）差异**：AES key/iv、t1/t2 加密、appid/clientver 全套不同；
   spec 中以 `variant: default|lite` 显式声明，不做运行时魔法切换。
5. **凭证还包含设备层**：dfid（register_dev 返回或随机 24 位）、
   KUGOU_API_GUID/MID（md5→BigInt）、KUGOU_API_DEV/MAC —— 与用户凭证分两组，
   请求时合并注入。

## 四、错误态（来自 ERRORCODES.md，85 个官方码已提取）

登录相关高频码：20014 网络环境登录过多 / 20015 验证码发送过多 / 20017/20018
登录失效 / 20020-20022 验证码与违规词 / 20028 需风控验证（附 edt/sid 指纹）/
30704-30799 登录注册限频系列。统一信封 code 直接沿用官方码 + 官方文案。
