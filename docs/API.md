# API 端点参考（全量 246）

> 本文件由 `dev-tools/gen_api_docs.py` 从 `spec/endpoints.json` + `spec/requests.json` 自动生成，请勿手改。

## 怎么调用

所有端点通过统一的 `KgClient` 调用，返回统一信封 `KgResponse<T>`：

```rust
// 1) 模板驱动（225 个端点，含 6 个多操作端点）
let mut inputs = serde_json::Map::new();
inputs.insert("keyword".into(), serde_json::json!("周杰伦"));
let resp = client.call_endpoint("search", inputs)?;

// 2) 类型化方法（常用端点，返回统一模型）
let songs = client.search_songs("周杰伦", 1, 30)?;

// 3) 多操作端点：先查操作名，再传 operation 输入
let ops = KgClient::endpoint_operations("listen_together_chat");
// -> ["send", "history"]
```

| 调用方式 | 数量 | 说明 |
|---|---:|---|
| 模板驱动 `call_endpoint(name, inputs)` | 225 | 参数名 = 下表「输入」列 |
| 手写适配器（SDK 方法，含 1 个未实现） | 21 | 见「手写适配器」章节 |
| **合计** | **246** | 其中 3 个 `stability: developing` |

说明列标记：
- `✅ verified` — 真实网关实测通过（oracle 记录）
- `[developing]` — 响应带 `stability: "developing"` 元数据，协议可能变更
- `手写` — 非模板驱动，需用对应 SDK 方法

---

## 分类汇总

| 分类 | 端点数 |
|---|---:|
| [`ai`](#ai) | 2 |
| [`album`](#album) | 5 |
| [`artist`](#artist) | 10 |
| [`audio`](#audio) | 5 |
| [`blacklist`](#blacklist) | 2 |
| [`brush`](#brush) | 1 |
| [`captcha`](#captcha) | 1 |
| [`comment`](#comment) | 12 |
| [`discovery`](#discovery) | 6 |
| [`effects`](#effects) | 6 |
| [`everyday`](#everyday) | 4 |
| [`favorite`](#favorite) | 1 |
| [`fm`](#fm) | 4 |
| [`get`](#get) | 3 |
| [`home`](#home) | 1 |
| [`images`](#images) | 2 |
| [`import`](#import) | 1 |
| [`ip`](#ip) | 5 |
| [`kmr`](#kmr) | 1 |
| [`krm`](#krm) | 1 |
| [`lastest`](#lastest) | 1 |
| [`listen`](#listen) | 5 |
| [`login`](#login) | 15 |
| [`longaudio`](#longaudio) | 9 |
| [`lyric`](#lyric) | 1 |
| [`mv`](#mv) | 2 |
| [`pc`](#pc) | 1 |
| [`personal`](#personal) | 1 |
| [`playhistory`](#playhistory) | 1 |
| [`playlist`](#playlist) | 16 |
| [`privilege`](#privilege) | 1 |
| [`rank`](#rank) | 5 |
| [`recommend`](#recommend) | 1 |
| [`register`](#register) | 1 |
| [`scene`](#scene) | 8 |
| [`search`](#search) | 7 |
| [`server`](#server) | 1 |
| [`sheet`](#sheet) | 6 |
| [`sidedt`](#sidedt) | 1 |
| [`singer`](#singer) | 1 |
| [`song`](#song) | 10 |
| [`team`](#team) | 6 |
| [`theme`](#theme) | 4 |
| [`top`](#top) | 6 |
| [`user`](#user) | 32 |
| [`verify`](#verify) | 1 |
| [`video`](#video) | 5 |
| [`youth`](#youth) | 22 |
| [`yueku`](#yueku) | 3 |

---

## ai

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `ai_recommend` | 模板 | `POST /recommend` → `songlistairec.kugou.com` | `userid`、`album_audio_id` | 需/涉及：cookie/参数: KUGOU_API_MID, userid |
| `ai_recommend_song` | 模板 | `POST /concepts/v1/ai/recommend_song` | `source`、`pagesize`、`page` | - |

## album

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `album` | 模板 | `POST /v1/album` → `kmr.service.kugou.com` | `album_id`、`dfid`、`userid`、`token`、`fields` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid |
| `album_detail` | 模板 | `POST /kmr/v2/albums` → `openapi.kugou.com` | `is_buy`、`id` | ✅ verified；oracle 实测通；Album::from_album_detail |
| `album_dycover` | 模板 | `GET /v2/album/audio?${query.join(` → `https://kmrcdn.service.kugou.com` | `album_audio_id`、`album_id`、`query` | - |
| `album_shop` | 模板 | `GET /zhuanjidata/v3/album_shop_v2/get_classify_data` | (无) | - |
| `album_songs` | 模板 | `POST /v1/album_audio/lite` → `openapi.kugou.com` | `is_buy`、`page`、`pagesize`、`id` | - |

## artist

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `artist_albums` | 模板 | `POST /kmr/v1/author/albums` → `openapi.kugou.com` | `pagesize`、`page`、`sort`、`id` | - |
| `artist_audios` | 模板 | `POST /kmr/v1/audio_group/author` → `openapi.kugou.com` | `pagesize`、`page`、`sort`、`id` | 需/涉及：cookie/参数: KUGOU_API_MID |
| `artist_audios_new` | 模板 | `GET /openapi/kmr/v2/audio_group/author` → `https://gateway.kugou.com` | `sort`、`page`、`pagesize`、`id` | - |
| `artist_detail` | 模板 | `POST /kmr/v3/author` → `openapi.kugou.com` | `id` | - |
| `artist_follow` | 模板 | `POST /followservice/v3/follow_singer` | `token`、`userid`、`id` | 需/涉及：cookie/参数: token, userid |
| `artist_follow_newsongs` | 模板 | `POST /feed/v1/follow/newsong_album_list` | `last_album_id`、`pagesize`、`opt_sort` | - |
| `artist_honour` | 模板 | `POST /v1/query_singer_honour_detail` → `http://h5activity.kugou.com` | `pagesize`、`page`、`id` | - |
| `artist_lists` | 模板 | `GET /ocean/v6/singer/list` | `musician`、`sextypes`、`type`、`hotsize` | - |
| `artist_unfollow` | 模板 | `POST /followservice/v3/unfollow_singer` | `token`、`userid`、`id` | 需/涉及：cookie/参数: token, userid |
| `artist_videos` | 模板 | `GET /kmr/v1/author/videos` → `https://openapicdn.kugou.com` | `tag`、`id`、`pagesize`、`page` | - |

## audio

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `audio` | 模板 | `POST /v1/audio/audio` → `kmr.service.kugou.com` | `hash`、`dfid`、`userid`、`token` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid |
| `audio_accompany_matching` | 模板 | `GET /sing7/accompanywan/json/v2/cdn/optimal_matching_accompany_2_listen.do` → `https://nsongacsing.kugou.com` | `mixId`、`fileName`、`hash` | - |
| `audio_ktv_total` | 模板 | `GET /sing7/listenguide/json/v2/cdn/listenguide/get_total_opus_num_v02.do` → `https://acsing.service.kugou.com` | `songId`、`singerName`、`songHash` | - |
| `audio_match` | 模板 | `POST /fingerprint.service/v1/music_trackid_mulit` | `userid`、`data` | 需/涉及：cookie/参数: userid |
| `audio_related` | 模板 | `GET ` → `https://listkmrp3cdnretry.kugou.com` | `show_detail`、`album_audio_id`、`page`、`pagesize`、`show_type`、`sort`、`type` | - |

## blacklist

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `blacklist` | 模板 | `POST /v1/edit_list_items` → `https://relationuser.kugou.com` | `token`、`userid`、`label`、`items`、`hash`、`name`、`mixsongid`、`singerid`、`source`、`isDelete`、`moduleId` | 需/涉及：cookie/参数: token, userid |
| `blacklist_list` | 模板 | `POST /v2/get_list_items` → `https://relationuser.kugou.com` | `token`、`userid`、`label`、`source`、`page`、`pagesize`、`moduleId` | 需/涉及：cookie/参数: token, userid |

## brush

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `brush` | 模板 | `POST /genesisapi/v1/newepoch_song_rec/feed` | `userid`、`vipType`、`song_pool_id`、`mode` | 需/涉及：cookie/参数: KUGOU_API_MID, userid, vip_type |

## captcha

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `captcha_sent` | 模板 | `POST /v7/send_mobile_code` → `http://login.user.kugou.com` | `mobile` | 需/涉及：cookie/参数: KUGOU_API_MID |

## comment

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `comment_album` | 模板 | `POST /m.comment.service/v1/cmtlist` | `id`、`page`、`pagesize`、`show_classify`、`show_hotword_list` | - |
| `comment_album_send` | 模板 | `POST /index.php` → `m.comment.service.kugou.com` | `content`、`album_id`、`special_id`、`childrenid`、`id`、`name`、`album_name`、`childrenname` | 上行路径需手填 |
| `comment_count` | 模板 | `GET /index.php` → `sum.comment.service.kugou.com` | `hash`、`special_id` | - |
| `comment_floor` | 模板 | `POST /mcomment/v1/hot_replylist` | `resource_type`、`resourceType`、`code`、`special_id`、`page`、`pagesize`、`show_classify`、`show_hotword_list`、`tid`、`mixsongid` | 上行路径需手填 |
| `comment_floor_send` | 模板 | `POST /index.php` → `m.comment.service.kugou.com` | `code`、`resource_type`、`resourceType`、`content`、`special_id`、`childrenid`、`id`、`tid`、`name`、`song_name`、`album_name`、`playlist_name`、`childrenname` | 上行路径需手填 |
| `comment_music` | 模板 | `POST /mcomment/v1/cmtlist` | `mixsongid`、`page`、`pagesize`、`show_classify`、`show_hotword_list` | - |
| `comment_music_classify` | 模板 | `POST /mcomment/v1/cmt_classify_list` | `mixsongid`、`page`、`pagesize`、`type_id`、`sort` | - |
| `comment_music_del` | 模板 | `GET /index.php` → `m.comment.service.kugou.com` | `cid`、`comment_id`、`mixsongid`、`album_audio_id`、`special_id`、`childrenid` | 上行路径需手填 |
| `comment_music_hotword` | 模板 | `POST /mcomment/v1/get_hot_word` | `mixsongid`、`page`、`pagesize`、`hot_word` | - |
| `comment_music_send` | 模板 | `POST /index.php` → `m.comment.service.kugou.com` | `content`、`mixsongid`、`album_audio_id`、`special_id`、`childrenid`、`id`、`name`、`song_name`、`childrenname` | 上行路径需手填 |
| `comment_playlist` | 模板 | `POST /m.comment.service/v1/cmtlist` | `id`、`page`、`pagesize`、`show_classify`、`show_hotword_list` | - |
| `comment_playlist_send` | 模板 | `POST /index.php` → `m.comment.service.kugou.com` | `content`、`playlist_id`、`special_id`、`childrenid`、`id`、`name`、`playlist_name`、`childrenname` | 上行路径需手填 |

## discovery

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `discovery_card_channel` | 模板 | `GET ` | `bi_index`、`label`、`u_info` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `discovery_card_lab` | 模板 | `GET ` | (无) | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `discovery_card_longaudio` | 模板 | `POST ` | `album_playlist` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `discovery_card_recommend` | 模板 | `POST /card/v1/pxy/${batchEndpoint}` | `cards`、`source_mixsong`、`card_size`、`endpoint`、`full`、`tagid`、`u_info`、`page`、`bi_index`、`label`、`album_playlist`、`ufeature`、`parse` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `discovery_card_single` | 模板 | `GET ` | `card_id`、`source_mixsong`、`tagid`、`u_info`、`pagesize`、`page`、`bi_index`、`label`、`album_playlist` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `discovery_card_tag` | 模板 | `GET ` | `source_mixsong`、`tagid`、`u_info` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |

## effects

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `effects_artist` | 模板 | `GET /api/v3/sound/list` → `http://mobilecdngz.kugou.com` | `pagesize`、`page` | - |
| `effects_brand` | 模板 | `GET /api/v5/earphone/get_brand` → `http://mobilecdngz.kugou.com` | `pagesize`、`page` | - |
| `effects_brand_detail` | 模板 | `GET /api/v5/earphone/get_model` → `http://mobilecdngz.kugou.com` | `brand_id`、`pagesize`、`page` | - |
| `effects_car_brand` | 模板 | `GET /api/v5/car_sound/get_brand` → `http://mobilecdngz.kugou.com` | (无) | - |
| `effects_car_brand_lists` | 模板 | `GET /api/v3/sound/list` → `http://mobilecdngz.kugou.com` | `pagesize`、`page`、`rel_id` | - |
| `effects_match` | 模板 | `GET /api/v5/earphone/match` → `http://mobilecdngz.kugou.com` | (无) | - |

## everyday

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `everyday_friend` | 模板 | `POST /sing7/relation/json/v3/friend_rec_by_using_song_list` → `https://acsing.service.kugou.com` | (无) | - |
| `everyday_history` | 模板 | `POST /everyday/api/v1/get_history` → `everydayrec.service.kugou.com` | `mode`、`platform`、`history_name`、`date` | - |
| `everyday_recommend` | 模板 | `POST /everyday_song_recommend` → `everydayrec.service.kugou.com` | `platform` | - |
| `everyday_style_recommend` | 模板 | `POST /everydayrec.service/everyday_style_recommend` | `platform`、`tagids` | - |

## favorite

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `favorite_count` | 模板 | `GET /count/v1/audio/mget_collect` | `mixsongids` | - |

## fm

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `fm_class` | 模板 | `POST /v1/class_fm_song` → `fm.service.kugou.com` | `userid` | 需/涉及：cookie/参数: KUGOU_API_MID, userid |
| `fm_image` | 模板 | `POST /v1/fm_info` → `fm.service.kugou.com` | `dfid`、`userid`、`token`、`fmid` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid |
| `fm_recommend` | 模板 | `POST /v1/rcmd_list` → `fm.service.kugou.com` | `dfid` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid |
| `fm_songs` | 模板 | `POST /v1/app_song_list_offset` → `fm.service.kugou.com` | `userid`、`fmid`、`type`、`offset`、`size`、`fmtype`、`fmoffset`、`fmsize` | 需/涉及：cookie/参数: KUGOU_API_MID, userid |

## get

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `get_mode_info` | 模板 | `GET /api/v5/earphone/get_model_info` → `http://mobileservice.kugou.com` | `model_id`、`page`、`pagesize` | - |
| `get_model` | 模板 | `GET /ocean/v6/sound/list` | `page`、`pagesize`、`sort` | - |
| `get_verify_info` | 模板 | `POST /verifyservice/v3/get_verify_info` | `userid`、`eventid`、`platid` | 需/涉及：cookie/参数: userid |

## home

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `home_discover` | 模板 | `POST /homediscoverrec/v1/client/home_discover_rec` | `userid`、`go_ky_extra`、`support`、`recall_type`、`today_play_num`、`pagesize` | 需/涉及：cookie/参数: userid |

## images

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `images` | 模板 | `GET /container/v2/image?${query.join(` → `https://expendablekmr.kugou.com` | `hash`、`album_id`、`album_audio_id`、`count` | - |
| `images_audio` | 模板 | `GET /v2/author_image/audio?${query.join(` → `https://expendablekmr.kugou.com` | `hash`、`audio_id`、`album_audio_id`、`filename`、`count` | - |

## import

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `import_playlist` | 模板 | `GET /assetservice/import/v1/add_task`<br>`GET /assetservice/import/v1/submit_img`<br>`GET /assetservice/import/v1/task_count` | `body`、`operation`；**operation**: `add_task` / `query_task` / `query_task_status` / `submit_img` / `task_count` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, uuid |

## ip

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `ip` | 模板 | `POST /openapi/v1/ip/${type}` | `id`、`page`、`pagesize`、`type` | - |
| `ip_dateil` | 模板 | `POST /openapi/v1/ip` | `id` | - |
| `ip_playlist` | 模板 | `POST /ocean/v6/pubsongs/list_info_for_ip` | `id`、`page`、`pagesize` | - |
| `ip_zone` | 模板 | `GET /v1/zone/index` → `yuekucategory.kugou.com` | (无) | - |
| `ip_zone_home` | 模板 | `GET /v1/zone/home` → `yuekucategory.kugou.com` | `id` | - |

## kmr

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `kmr_audio_mv` | 模板 | `POST /kmr/v1/audio/mv` → `openapi.kugou.com` | `album_audio_id`、`fields` | - |

## krm

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `krm_audio` | 模板 | `POST /kmr/v2/audio` → `openapi.kugou.com` | `album_audio_id`、`fields` | - |

## lastest

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `lastest_songs_listen` | 模板 | `POST /playque/devque/v1/get_latest_songs` | `token`、`userid`、`pagesize` | 需/涉及：cookie/参数: token, userid |

## listen

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `listen_together_chat` | 模板 | `POST /rmservice/v1/group/chat`<br>`POST /rmservice/v1/group/msg_history` | `operation`；**operation**: `history` / `send` | - |
| `listen_together_discovery` | 模板 | `GET /v1/search/channel` → `https://concepts.kugou.com`<br>`GET /v1/kugroup/square` → `https://concepts.kugou.com`<br>`GET /v1/genting/square` → `https://concepts.kugou.com` | `operation`；**operation**: `channel_search` / `genting_recommend` / `genting_square` / `genting_streamers` / `kugroup_square` / `kugroup_streamers` / `privilege` / `recent_rooms` | - |
| `listen_together_music` | 模板 | `GET /youth/v1/genting/history`<br>`GET /youth/v2/genting/recommend`<br>`GET /youth/v1/genting/get_musicroom_info` | `operation`；**operation**: `detail` / `history` / `initialize` / `list` / `members` / `music_add` / `order_song` / `playback_url` / `player_operation` / `playlist` / `recent_playlist` / `remove_song` / `song_order_list` / `switch_song` / `sync_player` | - |
| `listen_together_room` | 模板 | `POST /rmservice/v1/group/create`<br>`POST /rmservice/v1/group/info`<br>`POST /rmservice/v1/group/update_info` | `operation`；**operation**: `check_minor` / `create` / `join` / `state` / `update_chat` | - |
| `listen_together_study` | 模板 | `GET /v1/study/user_create_room_list`<br>`GET /youth/v1/room/delete_room`<br>`GET /v1/room/get_room_list_by_tag` | `operation`；**operation**: `configure` / `created_rooms` / `delete_created_room` / `detail` / `list` / `members` / `playlist` / `sync_player` | - |

## login

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `login` | 模板 | `POST /v9/login_by_pwd` → `login.user.kugou.com` | `password`、`code`、`username` | 需/涉及：登录流程；cookie/参数: KUGOU_API_DEV, push |
| `login_cellphone` | 模板 | `POST /v7/login_by_verifycode` → `https://loginserviceretry.kugou.com` | `mobile`、`code`、`userid` | 需/涉及：登录流程；cookie/参数: KUGOU_API_DEV, KUGOU_API_GUID, KUGOU_API_MAC, dfid, push |
| `login_device` | 模板 | `POST /v2/get_dev` → `https://userinfoservice.kugou.com` | `token`、`userid` | 需/涉及：cookie/参数: token, userid |
| `login_device_kick` | 模板 | `GET /loginservice/v1/dev_logout` | `token`、`userid`、`mid`、`dfid`、`uuid`、`t_mid`、`t`、`t_appid`、`t_clientver` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, uuid |
| `login_openplat` | 手写 | `POST /v6/login_by_openplat` → `login.user.kugou.com` | - | `login_openplat(...)`；需/涉及：登录流程；微信；直连；cookie/参数: KUGOU_API_DEV, KUGOU_API_GUID, KUGOU_API_MAC, push |
| `login_qq` | 模板 | `POST /v6/login_by_openplat` → `login.user.kugou.com` | `openid`、`access_token` | 需/涉及：登录流程；cookie/参数: KUGOU_API_DEV, KUGOU_API_GUID, KUGOU_API_MAC, push |
| `login_qq_qr_check` | 手写 | `POST /v6/login_by_openplat` → `login.user.kugou.com` | - | `[developing]`；`login_qq_qr_check(params)  [developing]`；需/涉及：登录流程；QQ；直连；cookie/参数: KUGOU_API_DEV, KUGOU_API_GUID, KUGOU_API_MAC, includes, push |
| `login_qq_qr_create` | 手写 | - | - | `[developing]`；`login_qq_qr_create()  [developing]`；上行路径需手填；需/涉及：QQ；直连 |
| `login_qr_authorize` | 模板 | `GET /v2/scan` | `qrcode`、`appid`、`plat` | 需/涉及：cookie/参数: token, userid |
| `login_qr_check` | 模板 | `GET /v2/get_userinfo_qrcode` → `https://login-user.kugou.com` | `key` | 需/涉及：cookie/参数: KUGOU_API_DEV, push |
| `login_qr_create` | 手写 | - | - | `login_qr_create(key)`；上行路径需手填；需/涉及：二维码 |
| `login_qr_key` | 模板 | `GET /v2/qrcode` → `https://login-user.kugou.com` | `type` | - |
| `login_token` | 模板 | `POST /v5/login_by_token` → `http://login.user.kugou.com` | `token`、`userid` | 需/涉及：登录流程；cookie/参数: KUGOU_API_DEV, KUGOU_API_GUID, KUGOU_API_MAC, dfid, push, t1, token, userid |
| `login_wx_check` | 手写 | - | - | `login_wx_check(uuid)`；上行路径需手填；需/涉及：直连 |
| `login_wx_create` | 手写 | `GET https://api.weixin.qq.com/cgi-bin/token`<br>`GET https://api.weixin.qq.com/cgi-bin/ticket/getticket`<br>`GET https://open.weixin.qq.com/connect/sdk/qrconnect` | - | `login_wx_create(...)`；需/涉及：微信；直连 |

## longaudio

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `longaudio_album_audios` | 模板 | `POST /longaudio/v2/album_audios` → `openapi.kugou.com` | `album_id`、`page`、`pagesize` | - |
| `longaudio_album_detail` | 模板 | `POST /openapi/v2/broadcast` | `album_id` | - |
| `longaudio_album_list` | 模板 | `GET /longaudio/v1/album/list` | `gender`、`sort`、`tag_id`、`status`、`page`、`page_size` | - |
| `longaudio_daily_recommend` | 模板 | `POST /longaudio/v1/home_new/daily_recommend` | `pagesize`、`page` | - |
| `longaudio_rank_recommend` | 模板 | `GET /longaudio/v1/home_new/rank_card_recommend` | (无) | - |
| `longaudio_search` | 模板 | `GET /complexsearch/v4/search/song` | `page`、`pagesize`、`userid`、`keywords`、`keyword` | 需/涉及：cookie/参数: userid |
| `longaudio_tag_list` | 模板 | `GET /v3/list_audiobook_tags` → `longaudio.kugou.com` | (无) | - |
| `longaudio_vip_recommend` | 模板 | `POST /longaudio/v1/home_new/vip_select_recommend` | (无) | - |
| `longaudio_week_recommend` | 模板 | `POST /longaudio/v1/home_new/week_new_albums_recommend` | (无) | - |

## lyric

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `lyric` | 模板 | `GET /download` → `https://lyrics.kugou.com` | `client`、`id`、`accesskey`、`decode`、`fmt` | ✅ verified；实测通；直连 lyrics.kugou.com/download；需 id+accesskey(来自 search_lyric)；decode=1 返回 decodeContent(LRC文本) |

## mv

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `mv_collect` | 模板 | `POST /v1/collect` → `https://collectservice.kugou.com` | `userid`、`token`、`mid`、`dfid`、`id` | 需/涉及：cookie/参数: dfid, mid, token, userid |
| `mv_collect_del` | 模板 | `POST /v1/cancel_collect` → `https://collectservice.kugou.com` | `userid`、`token`、`mid`、`dfid`、`id` | 需/涉及：cookie/参数: dfid, mid, token, userid |

## pc

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `pc_diantai` | 模板 | `POST /v3/pc_diantai` → `https://adservice.kugou.com` | `userid` | 需/涉及：cookie/参数: userid |

## personal

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `personal_fm` | 模板 | `POST /v2/personal_recommend` → `persnfm.service.kugou.com` | `userid`、`token`、`vipType`、`action`、`song_pool_id`、`platform`、`remain_songcnt`、`is_overplay`、`mode`、`hash`、`songid`、`playtime`、`cur_mark` | 需/涉及：cookie/参数: KUGOU_API_MID, token, userid, vip_type |

## playhistory

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `playhistory_upload` | 模板 | `POST /playhistory/v1/upload_songs` | `userid`、`token`、`mxid`、`time`、`pc` | 需/涉及：cookie/参数: token, userid |

## playlist

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `playlist_add` | 模板 | `POST /cloudlist.service/v5/add_list` | `userid`、`token`、`name`、`type`、`source`、`list_create_userid`、`list_create_listid`、`list_create_gid`、`is_pri` | 需/涉及：云歌单AES；cookie/参数: token, userid |
| `playlist_del` | 模板 | `POST /v2/delete_list` → `cloudlist.service.kugou.com` | `userid`、`token`、`listid` | 需/涉及：云歌单AES；cookie/参数: token, userid |
| `playlist_detail` | 模板 | `POST /v3/get_list_info` → `pubsongs.kugou.com` | `ids`、`userid`、`token` | 需/涉及：cookie/参数: token, userid |
| `playlist_effect` | 模板 | `POST /pubsongs/v1/get_sound_effect_list` | `page`、`pagesize` | - |
| `playlist_pic` | 手写 | `GET /v1/modify_list_pic` | - | `playlist_pic(total_ver, data)`；需/涉及：云歌单AES |
| `playlist_pic_upload` | 手写 | `POST /stream.php` → `http://imgphp.kugou.com/imageupload` | - | `playlist_pic_upload(...)`；需/涉及：直连 |
| `playlist_share_official` | 模板 | `GET /app` → `http://t.service.kugou.com/` | `id`、`type`、`userid` | 需/涉及：cookie/参数: userid |
| `playlist_similar` | 模板 | `POST /pubsongs/v1/kmr_get_similar_lists` | `ids`、`userid` | 需/涉及：cookie/参数: userid |
| `playlist_sort` | 手写 | `GET /v1/modify_list_sort` | - | `playlist_sort(total_ver, data)`；需/涉及：云歌单AES |
| `playlist_tags` | 模板 | `POST /pubsongs/v1/get_tags_by_type` | (无) | - |
| `playlist_track_all` | 模板 | `GET /pubsongs/v2/get_other_list_file_nofilt` → `pubsongscdn.kugou.com` | `pagesize`、`page`、`id` | - |
| `playlist_track_all_new` | 模板 | `POST /v4/get_list_all_file_v3` → `cloudlist.service.kugou.com` | `userid`、`token`、`listid`、`type`、`page`、`pagesize` | 需/涉及：云歌单AES；cookie/参数: token, userid |
| `playlist_tracks_add` | 模板 | `POST /cloudlist.service/v6/add_song` | `userid`、`token`、`data`、`listid` | 需/涉及：云歌单AES；cookie/参数: token, userid |
| `playlist_tracks_del` | 模板 | `POST /v4/delete_songs` → `cloudlist.service.kugou.com` | `userid`、`token`、`fileids`、`listid` | 需/涉及：云歌单AES；cookie/参数: token, userid |
| `playlist_tracks_sort` | 手写 | `GET /v1/modify_song_sort` | - | `playlist_tracks_sort(...)`；需/涉及：云歌单AES |
| `playlist_update` | 手写 | `GET /v1/modify_list` | - | `playlist_update(&PlaylistUpdateOptions)`；需/涉及：云歌单AES |

## privilege

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `privilege_lite` | 模板 | `POST /v2/get_res_privilege/lite` → `media.store.kugou.com` | `hash`、`album_id`、`album_audio_id`、`qualities` | - |

## rank

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `rank_audio` | 模板 | `POST /openapi/kmr/v2/rank/audio` | `pagesize`、`rank_cid`、`page`、`rankid` | - |
| `rank_info` | 模板 | `GET /ocean/v6/rank/info` | `rank_cid`、`rankid`、`album_img`、`zone` | - |
| `rank_list` | 模板 | `GET /ocean/v6/rank/list` | `withsong` | ✅ verified |
| `rank_top` | 模板 | `GET /mobileservice/api/v5/rank/rec_rank_list` | (无) | - |
| `rank_vol` | 模板 | `GET /ocean/v6/rank/vol` | `rank_cid`、`rankid` | - |

## recommend

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `recommend_songs` | 模板 | `POST /everyday_song_recommend` → `everydayrec.service.kugou.com` | `platform`、`userid` | 需/涉及：cookie/参数: userid |

## register

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `register_dev` | 模板 | `POST /risk/v3/r_register_dev` → `https://userservice.kugou.com` | `userid`、`token`、`availableRamSize`、`availableRomSize`、`availableSDSize`、`basebandVer`、`batteryLevel`、`batteryStatus`、`brand`、`buildSerial`、`device`、`imei`、`imsi`、`manufacturer`、`uuid`、`accelerometer`、`accelerometerValue`、`gravity`、`gravityValue`、`gyroscope`、`gyroscopeValue`、`light`、`lightValue`、`magnetic`、`magneticValue`、`orientation`、`orientationValue`、`pressure`、`pressureValue`、`step_counter`、`step_counterValue`、`temperature`、`temperatureValue` | 需/涉及：cookie/参数: KUGOU_API_GUID, push, token, userid |

## scene

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `scene_audio_list` | 模板 | `POST /scene/v1/scene/audio_list` | `userid`、`token`、`id`、`module_id`、`tag`、`page`、`pagesize` | 需/涉及：cookie/参数: token, userid |
| `scene_collection_list` | 模板 | `POST /scene/v1/distribution/collection_list` | `userid`、`token`、`tag_id`、`page`、`pagesize` | 需/涉及：cookie/参数: token, userid |
| `scene_lists` | 模板 | `GET /scene/v1/scene/list` | (无) | - |
| `scene_lists_v2` | 模板 | `POST /scene/v1/scene/list_v2` | `userid`、`id`、`page`、`pagesize`、`sort` | 需/涉及：cookie/参数: userid |
| `scene_module` | 模板 | `POST /scene/v1/scene/module` | `id` | - |
| `scene_module_info` | 模板 | `GET /scene/v1/scene/module_info` | `id`、`module_id` | - |
| `scene_music` | 模板 | `POST /genesisapi/v1/scene_music/rec_music` | `id`、`page`、`pagesize` | - |
| `scene_video_list` | 模板 | `POST /scene/v1/distribution/video_list` | `userid`、`token`、`tag_id`、`page`、`pagesize` | 需/涉及：cookie/参数: token, userid |

## search

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `search` | 模板 | `GET /v2/search/song` → `complexsearch.kugou.com`<br>`GET /v1/search/album` → `complexsearch.kugou.com`<br>`GET /v1/search/${type}` → `complexsearch.kugou.com` | `keywords`、`keyword`、`page`、`pagesize`、`iscorrection`、`privilegefilter`、`area_code`、`tag`、`category`、`sorttype`、`searchsong`、`type` | ✅ verified；oracle 实测通；响应 PascalCase；Song::from_search_item 映射 |
| `search_complex` | 模板 | `GET /v6/search/complex` → `https://complexsearch.kugou.com` | `page`、`pagesize`、`keywords` | - |
| `search_default` | 模板 | `POST /searchnofocus/v1/search_no_focus_word` | `userid`、`vip_type` | 需/涉及：cookie/参数: userid, vip_type |
| `search_hot` | 模板 | `GET /api/v3/search/hot_tab` → `msearch.kugou.com` | (无) | - |
| `search_lyric` | 模板 | `GET /v1/search` → `https://lyrics.kugou.com` | `album_audio_id`、`hash`、`keywords`、`duration`、`man` | ✅ verified；实测通；直连 lyrics.kugou.com/v1/search，无签名(clearDefaultParams+notSign)；返回 candidates[].accesskey |
| `search_mixed` | 模板 | `GET /v3/search/mixed` → `complexsearch.kugou.com` | `area_code`、`iscorrection`、`cursor`、`clientver`、`vip_status`、`keyword` | 需/涉及：cookie/参数: vip_type |
| `search_suggest` | 模板 | `GET /v2/getSearchTip` → `searchtip.kugou.com` | `keywords`、`albumTipCount`、`correctTipCount`、`mvTipCount`、`musicTipCount` | - |

## server

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `server_now` | 模板 | `POST /v1/server_now` → `usercenter.kugou.com` | `userid`、`token` | 需/涉及：cookie/参数: token, userid |

## sheet

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `sheet_collection` | 模板 | `GET /miniyueku/v1/opern_square/get_home_module_config` | `position` | - |
| `sheet_detail` | 模板 | `GET /opern/v1/detail/info` | `id` | - |
| `sheet_explore` | 模板 | `POST /opern/v1/home/get_rec_opern` | `pagesize`、`page`、`instruments`、`tagid`、`level` | - |
| `sheet_rank` | 模板 | `POST /opern/v1/home/get_rank_opern` | `pagesize`、`page`、`level`、`instruments`、`tagid` | - |
| `sheet_song` | 模板 | `GET /opern/v1/detail/song_info` | `level`、`album_audio_id`、`instruments` | - |
| `sheet_tags` | 模板 | `GET /opern/v1/home/get_tags` | (无) | - |

## sidedt

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `sidedt` | 模板 | `POST /v4/verify_user_info` → `https://verifyservice.kugou.com` | `userid`、`dfid`、`mid` | 上行路径需手填；需/涉及：cookie/参数: KUGOU_API_MID, KUGOU_API_WEBGL, dfid, userid |

## singer

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `singer_list` | 模板 | `GET /ocean/v6/singer/list` | `hotsize`、`sextype`、`type` | - |

## song

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `song_auth` | 模板 | `GET /v1/authorization` → `trackercdngz.kugou.com` | `hash`、`auth`、`album_audio_id` | 需/涉及：cookie/参数: auth |
| `song_barrage` | 模板 | `GET /index.php` → `m.comment.service.kugou.com` | `special_id`、`childrenid`、`id`、`hash`、`schash`、`extdata` | 上行路径需手填 |
| `song_barrage_send` | 模板 | `POST /index.php` → `m.comment.service.kugou.com` | `content`、`special_id`、`childrenid`、`id`、`name`、`song_name`、`childrenname`、`hash`、`schash`、`extdata` | 上行路径需手填 |
| `song_climax` | 模板 | `GET /v1/audio_climax/audio` → `https://expendablekmrcdn.kugou.com` | `hash` | ✅ verified；实测通；raw 透传 |
| `song_ranking` | 模板 | `GET /grow/v1/song_ranking/play_page/ranking_info` | `album_audio_id` | - |
| `song_ranking_filter` | 模板 | `GET /grow/v1/song_ranking/unlock/v2/ranking_filter` | `album_audio_id`、`page`、`pagesize` | - |
| `song_url` | 模板 | `GET /v5/url` → `trackercdn.kugou.com` | `quality`、`hash`、`free_part`、`ppage_id`、`album_id`、`album_audio_id` | - |
| `song_url_auth` | 模板 | `GET /tracker/v5/url` | `quality`、`hash`、`open_time`、`auth`、`ppage_id`、`album_id`、`album_audio_id` | - |
| `song_url_auth_merge` | 模板 | `GET /v1/authorization` → `trackercdngz.kugou.com`<br>`GET /tracker/v5/url` | `hash`、`album_audio_id`、`auth` | 上行路径需手填；需/涉及：cookie/参数: auth |
| `song_url_new` | 模板 | `POST /v6/priv_url` → `tracker.kugou.com` | `quality`、`vip_token`、`token`、`userid`、`dfid`、`vipType`、`free_part`、`album_audio_id`、`hash` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, vip_token, vip_type |

## team

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `team_history` | 模板 | `GET /youth/v1/ut/get_team_record` | `token`、`userid`、`mid`、`dfid`、`uuid`、`page`、`page_size` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, uuid |
| `team_join` | 模板 | `POST /youth/v1/ut/join_team` | `token`、`userid`、`mid`、`dfid`、`uuid`、`team_code` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, uuid |
| `team_my` | 模板 | `POST /youth/v1/ut/create_team` | `token`、`userid`、`mid`、`dfid`、`uuid`、`period_id` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, uuid |
| `team_my_info` | 模板 | `GET /youth/v1/ut/get_my_team_info` | `token`、`userid`、`mid`、`dfid`、`uuid`、`period_id` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, uuid |
| `team_my_status` | 模板 | `GET /youth/v1/ut/get_user_status` | `token`、`userid`、`mid`、`dfid`、`uuid`、`period_id` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, uuid |
| `team_period_info` | 模板 | `GET /youth/v1/ut/get_period_info` | `token`、`userid`、`mid`、`dfid`、`uuid` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, uuid |

## theme

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `theme_music` | 模板 | `POST /everydayrec.service/v1/mul_theme_category_recommend` | `ids`、`userid` | 需/涉及：cookie/参数: userid |
| `theme_music_detail` | 模板 | `POST /everydayrec.service/v1/theme_category_recommend` | `id`、`userid` | 需/涉及：cookie/参数: userid |
| `theme_playlist` | 模板 | `POST /v2/getthemelist` → `everydayrec.service.kugou.com` | `userid` | 需/涉及：cookie/参数: userid |
| `theme_playlist_track` | 模板 | `POST /v2/gettheme_songidlist` → `everydayrec.service.kugou.com` | `userid`、`theme_id` | 需/涉及：cookie/参数: userid |

## top

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `top_album` | 模板 | `POST /musicadservice/v1/mobile_newalbum_sp` | `token`、`page`、`pagesize` | 需/涉及：cookie/参数: token |
| `top_card` | 模板 | `POST /singlecardrec.service/v1/single_card_recommend` | `dfid`、`userid`、`card_id` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, userid |
| `top_card_youth` | 模板 | `POST youth/v1/song/${reqUrl}` | `card_id`、`tagid`、`pagesize` | - |
| `top_ip` | 模板 | `POST /v1/daily_recommend` → `http://musicadservice.kugou.com` | (无) | - |
| `top_playlist` | 模板 | `POST /v2/special_recommend` → `specialrec.service.kugou.com` | `withtag`、`withsong`、`sort`、`category_id`、`userid`、`module_id`、`page`、`pagesize` | 需/涉及：cookie/参数: KUGOU_API_MID, userid |
| `top_song` | 模板 | `POST /musicadservice/container/v1/newsong_publish` | `type`、`userid`、`page`、`pagesize` | 需/涉及：cookie/参数: userid |

## user

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `user_batch_union_vipinfo` | 手写 | `POST /v2/batch_union_vipinfo` → `https://kugouvip.kugou.com` | - | `user_batch_union_vipinfo(&[i64])`；需/涉及：cookie/参数: appid, token, userid |
| `user_batch_union_vipinfo_v1` | 手写 | `POST /kugouvip/v1/batch_union_vipinfo` | - | `user_batch_union_vipinfo_v1(...)`；需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `user_cloud` | 模板 | `POST /v1/get_list` → `https://mcloudservice.kugou.com` | `userid`、`token`、`page`、`pagesize` | 需/涉及：cookie/参数: KUGOU_API_MID, token, userid |
| `user_cloud_del` | 模板 | `POST /v1/del_files` → `https://mcloudservice.kugou.com` | `userid`、`token`、`appid`、`clientver`、`fileids`、`fileid`、`kv_ids`、`kv_id`、`album_audio_ids`、`album_audio_id`、`mixid`、`mix_id` | 需/涉及：cookie/参数: KUGOU_API_MID, token, userid |
| `user_cloud_match` | 模板 | `POST /v2/album_audio/audio` → `kmr.service.kugou.com` | `appid`、`clientver`、`hash`、`filename`、`data`、`album_audio_ids`、`album_audio_id`、`mixid`、`mix_id`、`dfid`、`mid` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid |
| `user_cloud_upload` | 手写 | `POST /v1/add_files` → `https://mcloudservice.kugou.com` | - | `[developing]`；`user_cloud_upload(...)  [developing]`；需/涉及：直连；cookie/参数: KUGOU_API_GUID, KUGOU_API_MID, dfid, token, userid |
| `user_cloud_url` | 模板 | `GET /bsstrackercdngz/v2/query_musicclound_url` | `hash`、`album_audio_id`、`audio_id`、`name` | - |
| `user_detail` | 模板 | `POST /v3/get_my_info` → `usercenter.kugou.com` | `token`、`userid` | 需/涉及：cookie/参数: token, userid |
| `user_fans` | 模板 | `POST /v2/fans_list` → `https://relationuser.kugou.com` | `token`、`userid`、`mid`、`dfid` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid |
| `user_follow` | 模板 | `POST /v4/follow_list` → `relationuser.kugou.com` | `token`、`userid` | 需/涉及：cookie/参数: token, userid |
| `user_follow_add` | 模板 | `POST /v2/follow` → `relation.user.kugou.com` | `tuid`、`t_userid`、`token`、`userid`、`mid`、`dfid`、`source` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid |
| `user_follow_chat` | 模板 | `POST /v1/chat/send` → `msg.mobile.kugou.com` | `tag`、`tuid`、`token`、`userid`、`mid`、`dfid`、`uuid`、`msgtype`、`alert`、`nickname`、`source`、`follow_source`、`nt`、`location`、`groupid`、`url`、`data`、`imgFile`、`is_original`、`isOriginal`、`extendname`、`bss_auth_url`、`bssAuthUrl`、`width`、`height`、`original_size`、`originalSize`、`thumbUrl`、`timelen`、`fakeid`、`source_path`、`ingress`、`retry` | 需/涉及：直连；cookie/参数: KUGOU_API_MID, dfid, token, userid |
| `user_follow_del` | 模板 | `POST /v1/unfollow` → `relationuser.kugou.com` | `tuid`、`t_userid`、`token`、`userid`、`mid`、`dfid`、`source` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid |
| `user_follow_message` | 模板 | `GET /msg.mobile/v3/msgtag/history` | `userid`、`tag`、`id`、`maxid`、`pagesize` | 需/涉及：cookie/参数: userid |
| `user_friends` | 模板 | `POST /v1/friends_list` → `https://relationuser.kugou.com` | `token`、`userid`、`mid`、`dfid` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid |
| `user_grade_info` | 模板 | `POST /v2/get_grade_info` → `http://userinfo.user.kugou.com` | `token`、`userid`、`mid`、`uuid`、`dfid`、`type`、`d_sec`、`diff_sec`、`y_type`、`m_type` | 需/涉及：cookie/参数: KUGOU_API_GUID, KUGOU_API_MID, dfid, mid, token, userid, uuid |
| `user_history` | 模板 | `POST /playhistory/v1/get_songs` | `userid`、`token`、`bp` | 需/涉及：cookie/参数: token, userid |
| `user_info` | 模板 | `POST /v1/get_my_userinfo` → `http://relation.user.kugou.com` | `token`、`userid`、`mid` | 需/涉及：cookie/参数: KUGOU_API_MID, mid, token, userid |
| `user_listen` | 模板 | `POST /v2/get_list` → `https://listenservice.kugou.com` | `token`、`userid`、`type` | 需/涉及：cookie/参数: token, userid |
| `user_listen_report` | 手写 | `GET ` → `http://d.kugou.com` | - | `— 未实现（有状态遥测会话机，见 README）`；需/涉及：cookie/参数: KUGOU_API_DEV, KUGOU_API_GUID, KUGOU_API_MID, mid, token, userid, uuid |
| `user_playlist` | 模板 | `POST /v7/get_all_list` → `cloudlist.service.kugou.com` | `userid`、`token`、`page`、`pagesize` | 需/涉及：云歌单AES；cookie/参数: token, userid |
| `user_preference` | 模板 | `POST /userpreferservice/v1/get_user_conf` → `https://gateway.kugou.com` | `token`、`userid`、`mid`、`uuid`、`dfid` | 需/涉及：cookie/参数: KUGOU_API_GUID, KUGOU_API_MID, dfid, mid, token, userid, uuid |
| `user_preference_update` | 手写 | `POST /userpreferservice/v1/update_user_conf` → `https://gateway.kugou.com` | - | `user_preference_update(...)`；需/涉及：cookie/参数: KUGOU_API_GUID, KUGOU_API_MID, dfid, mid, token, userid, uuid |
| `user_purchased_albums` | 模板 | `POST /openapi/v1/copyright/get_album_goods` | `page`、`pagesize` | 需/涉及：cookie/参数: token, userid |
| `user_purchased_songs` | 模板 | `POST /openapi/copyright/v1/audio/get_goods` | `page`、`pagesize` | 需/涉及：cookie/参数: token, userid |
| `user_update` | 手写 | `POST /v1/update_userinfo` → `http://update.user.kugou.com` | - | `user_update(...)`；需/涉及：cookie/参数: KUGOU_API_MID, token, userid |
| `user_update_avatar` | 手写 | - | - | `user_update_avatar(...)`；上行路径需手填；需/涉及：直连 |
| `user_verify` | 模板 | `GET /v1/user_verify` → `trackercdngz.kugou.com` | (无) | 需/涉及：cookie/参数: push |
| `user_video_collect` | 模板 | `POST /collectservice/v2/collect_list_mixvideo` | `token`、`userid`、`page`、`pagesize` | 需/涉及：cookie/参数: token, userid |
| `user_video_love` | 模板 | `GET /m.comment.service/v1/get_user_like_video` | `userid`、`pagesize` | 需/涉及：cookie/参数: userid |
| `user_vip_detail` | 模板 | `GET /v1/get_union_vip` → `https://kugouvip.kugou.com` | (无) | - |
| `user_visitors` | 手写 | `POST /v2/get_visitors` → `http://usercenter.kugou.com` | - | `user_visitors(...)`；需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid |

## verify

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `verify_user_info` | 模板 | `POST /v4/verify_user_info` → `https://verifyservice.kugou.com` | `v_type`、`userid`、`eventid`、`platid`、`sid`、`edt`、`verifycode` | 需/涉及：cookie/参数: userid |

## video

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `video_barrage` | 模板 | `GET /index.php` → `m.comment.service.kugou.com` | `video_id`、`childrenid`、`id`、`hash`、`mvhash`、`extdata` | 上行路径需手填 |
| `video_barrage_send` | 模板 | `GET /index.php` → `m.comment.service.kugou.com` | `content`、`video_id`、`childrenid`、`id`、`name`、`video_name`、`childrenname`、`hash`、`mvhash`、`extdata` | 上行路径需手填 |
| `video_detail` | 模板 | `POST /v1/video` → `kmr.service.kugou.com` | `token`、`id` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token |
| `video_privilege` | 模板 | `POST /v1/get_video_privilege` → `media.store.kugou.com` | `hash` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, token, userid, vip_type |
| `video_url` | 模板 | `GET /v2/interface/index` → `trackermv.kugou.com` | `hash` | - |

## youth

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `youth_channel_all` | 模板 | `GET /youth/v2/channel/channel_all_list` | `page`、`pagesize` | - |
| `youth_channel_amway` | 模板 | `GET /youth/api/amway/v2/index` | `global_collection_id` | - |
| `youth_channel_detail` | 模板 | `POST /youth/api/channel/v1/channel_list_by_id` | `global_collection_id` | - |
| `youth_channel_similar` | 模板 | `POST /youth/v1/channel/get_friendly_channel` | `vip_type`、`channel_id` | 需/涉及：cookie/参数: vip_type |
| `youth_channel_song` | 模板 | `GET /youth/api/channel/v1/channel_get_song_audit_passed` | `global_collection_id`、`pagesize`、`page` | - |
| `youth_channel_song_detail` | 模板 | `GET /youth/v2/post/get_song_detail` | `global_collection_id`、`fileid` | - |
| `youth_channel_song_list` | 模板 | `GET /api/channel/v1/channel_get_song_list` → `https://youth.kugou.com` | `global_collection_id`、`pagesize`、`page` | - |
| `youth_channel_sub` | 模板 | `GET /youth/v1/channel${t === 0 ? ` | `t`、`global_collection_id` | - |
| `youth_day_vip` | 模板 | `POST /youth/v1/recharge/receive_vip_listen_song` | `receive_day` | - |
| `youth_day_vip_upgrade` | 模板 | `POST /youth/v1/listen_song/upgrade_vip_reward` | `userid` | 需/涉及：cookie/参数: userid |
| `youth_dynamic` | 模板 | `GET /youth/v3/user/get_dynamic` | (无) | - |
| `youth_dynamic_recent` | 模板 | `GET /youth/v3/user/recent_dynamic` | (无) | - |
| `youth_listen_level_rank` | 模板 | `POST /v1/youth/get_rank_list` → `userinfoservice.kugou.com` | `userid`、`token`、`rank_type`、`page`、`page_size`、`p`、`params`、`mid`、`dfid`、`kg_devid` | 需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `youth_listen_rank` | 模板 | `POST /v3/get_list` → `https://listenservice.kugou.com` | `userid`、`token`、`dfid`、`mid`、`type` | 上行路径需手填；需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `youth_listen_rank_total` | 模板 | `POST /v3/get_listen_total` → `https://listenservice.kugou.com` | `userid`、`token`、`mid`、`dfid` | 上行路径需手填；需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `youth_listen_song` | 模板 | `POST /youth/v2/report/listen_song` | `mixsongid` | - |
| `youth_month_vip_record` | 模板 | `GET /youth/v1/activity/get_month_vip_record` | (无) | - |
| `youth_playhistory_get` | 手写 | `GET /playhistory/youth/v1/get_songs` → `https://gateway.kugou.com` | - | `youth_playhistory_get(Option<&str>)`；需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `youth_playhistory_upload` | 手写 | `POST /playhistory/youth/v1/upload_songs` → `https://gateway.kugou.com` | - | `youth_playhistory_upload(&[Value])`；需/涉及：cookie/参数: KUGOU_API_MID, dfid, mid, token, userid |
| `youth_union_vip` | 模板 | `GET /v1/get_union_vip` → `https://kugouvip.kugou.com` | (无) | - |
| `youth_user_song` | 模板 | `GET /youth/v1/get_user_song_public` | `type`、`userid`、`pagesize`、`page` | - |
| `youth_vip` | 模板 | `POST /youth/v1/ad/play_report` | (无) | - |

## yueku

| 端点 | 方式 | HTTP | 输入 | 备注 |
|---|---|---|---|---|
| `yueku` | 模板 | `GET /v1/yueku/recommend_v2` → `service.mobile.kugou.com` | (无) | - |
| `yueku_banner` | 模板 | `POST /ads.gateway/v3/listen_banner` | `userid` | 需/涉及：cookie/参数: userid |
| `yueku_fm` | 模板 | `GET /v1/time_fm_info` → `fm.service.kugou.com` | (无) | - |

---

## 手写适配器（21 个）

| 端点 | SDK 方法 | 说明 |
|---|---|---|
| `login_openplat` | `login_openplat(...)` | 未实测（oracle 20010/风控/需登录态） |
| `login_qq_qr_check` | `login_qq_qr_check(params)  [developing]` | 未实测（oracle 20010/风控/需登录态） |
| `login_qq_qr_create` | `login_qq_qr_create()  [developing]` | 未实测（oracle 20010/风控/需登录态） |
| `login_qr_create` | `login_qr_create(key)` | 未实测（oracle 20010/风控/需登录态） |
| `login_wx_check` | `login_wx_check(uuid)` | 未实测（oracle 20010/风控/需登录态） |
| `login_wx_create` | `login_wx_create(...)` | 未实测（oracle 20010/风控/需登录态） |
| `playlist_pic` | `playlist_pic(total_ver, data)` | 未实测（oracle 20010/风控/需登录态） |
| `playlist_pic_upload` | `playlist_pic_upload(...)` | 未实测（oracle 20010/风控/需登录态） |
| `playlist_sort` | `playlist_sort(total_ver, data)` | 未实测（oracle 20010/风控/需登录态） |
| `playlist_tracks_sort` | `playlist_tracks_sort(...)` | 未实测（oracle 20010/风控/需登录态） |
| `playlist_update` | `playlist_update(&PlaylistUpdateOptions)` | 未实测（oracle 20010/风控/需登录态） |
| `user_batch_union_vipinfo` | `user_batch_union_vipinfo(&[i64])` | 未实测（oracle 20010/风控/需登录态） |
| `user_batch_union_vipinfo_v1` | `user_batch_union_vipinfo_v1(...)` | 未实测（oracle 20010/风控/需登录态） |
| `user_cloud_upload` | `user_cloud_upload(...)  [developing]` | 未实测（oracle 20010/风控/需登录态） |
| `user_listen_report` | `— 未实现（有状态遥测会话机，见 README）` | 未实测（oracle 20010/风控/需登录态） |
| `user_preference_update` | `user_preference_update(...)` | 未实测（oracle 20010/风控/需登录态） |
| `user_update` | `user_update(...)` | 未实测（oracle 20010/风控/需登录态） |
| `user_update_avatar` | `user_update_avatar(...)` | 未实测（oracle 20010/风控/需登录态） |
| `user_visitors` | `user_visitors(...)` | 未实测（oracle 20010/风控/需登录态） |
| `youth_playhistory_get` | `youth_playhistory_get(Option<&str>)` | 未实测（oracle 20010/风控/需登录态） |
| `youth_playhistory_upload` | `youth_playhistory_upload(&[Value])` | 未实测（oracle 20010/风控/需登录态） |

## 类型化方法（最常用，返回统一模型）

```rust
client.search_songs(keyword, page, pagesize)      // -> Song
client.song_detail(hash)                           // -> Song
client.album_detail(id)                            // -> Album
client.song_url(hash, quality)                     // -> PlayUrl
client.rank_list()                                 // -> Value
client.lyric_search(keyword) / lyric_get(id, accesskey) // -> Lyric
client.login_qr_key() / login_qr_check(key)       // -> Credential
client.login_token(token) / login_cellphone(mobile, code) / login_password(user, pwd)
client.register_dev() / generate_simulate()
```

完整方法签名见 `crates/kg-sdk/src/lib.rs`。

