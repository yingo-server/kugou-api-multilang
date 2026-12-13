# 端点参数速查

模板可调用 224 个 + 云歌单 4 个 = 228/246；未覆盖 18 个。

## `ai_recommend`
`POST /recommend` · x-router: `songlistairec.kugou.com`

参数: `userid`, `album_audio_id`

## `ai_recommend_song`
`POST /concepts/v1/ai/recommend_song`

参数: `source`, `pagesize`, `page`

## `album`
`POST /v1/album` · x-router: `kmr.service.kugou.com`

参数: `album_id`, `dfid`, `userid`, `token`, `fields`

## `album_detail`
`POST /kmr/v2/albums` · x-router: `openapi.kugou.com`

参数: `is_buy`, `id`

## `album_dycover`
`GET /v2/album/audio?appid=1005&clientver=20489&data=%5B%7B%22album_audio_id%22%3Anull%7D%5D&isCdn=1&query=__KGIN__query`

参数: `album_audio_id`, `album_id`, `query`

## `album_shop`
`GET /zhuanjidata/v3/album_shop_v2/get_classify_data`

参数: 无（直接调用）

## `album_songs`
`POST /v1/album_audio/lite` · x-router: `openapi.kugou.com`

参数: `is_buy`, `page`, `pagesize`, `id`

## `artist_albums`
`POST /kmr/v1/author/albums` · x-router: `openapi.kugou.com`

参数: `pagesize`, `page`, `sort`, `id`

## `artist_audios`
`POST /kmr/v1/audio_group/author` · x-router: `openapi.kugou.com`

参数: `pagesize`, `page`, `sort`, `id`

## `artist_audios_new`
`GET /openapi/kmr/v2/audio_group/author`

参数: `sort`, `page`, `pagesize`, `id`

## `artist_detail`
`POST /kmr/v3/author` · x-router: `openapi.kugou.com`

参数: `id`

## `artist_follow`
`POST /followservice/v3/follow_singer`

参数: `token`, `userid`, `id`

## `artist_follow_newsongs`
`POST /feed/v1/follow/newsong_album_list`

参数: `last_album_id`, `pagesize`, `opt_sort`

## `artist_honour`
`POST /v1/query_singer_honour_detail`

参数: `pagesize`, `page`, `id`

## `artist_lists`
`GET /ocean/v6/singer/list`

参数: `musician`, `sextypes`, `type`, `hotsize`

## `artist_unfollow`
`POST /followservice/v3/unfollow_singer`

参数: `token`, `userid`, `id`

## `artist_videos`
`GET /kmr/v1/author/videos`

参数: `tag`, `id`, `pagesize`, `page`

## `audio`
`POST /v1/audio/audio` · x-router: `kmr.service.kugou.com`

参数: `hash`, `dfid`, `userid`, `token`

## `audio_accompany_matching`
`GET /sing7/accompanywan/json/v2/cdn/optimal_matching_accompany_2_listen.do`

参数: `mixId`, `fileName`, `hash`

## `audio_ktv_total`
`GET /sing7/listenguide/json/v2/cdn/listenguide/get_total_opus_num_v02.do`

参数: `songId`, `singerName`, `songHash`

## `audio_match`
`POST /fingerprint.service/v1/music_trackid_mulit`

参数: `userid`, `data`

## `audio_related`
`GET /v3/album_audio/related`

参数: `show_detail`, `album_audio_id`, `page`, `pagesize`, `show_type`, `sort`, `type`

## `blacklist`
`POST /v1/edit_list_items`

参数: `token`, `userid`, `label`, `items`, `hash`, `name`, `mixsongid`, `singerid`, `source`, `isDelete`, `moduleId`

## `blacklist_list`
`POST /v2/get_list_items`

参数: `token`, `userid`, `label`, `source`, `page`, `pagesize`, `moduleId`

## `brush`
`POST /genesisapi/v1/newepoch_song_rec/feed`

参数: `userid`, `vipType`, `song_pool_id`, `mode`

## `captcha_sent`
`POST /v7/send_mobile_code`

参数: `mobile`

## `comment_album`
`POST /m.comment.service/v1/cmtlist`

参数: `id`, `page`, `pagesize`, `show_classify`, `show_hotword_list`

## `comment_album_send`
`POST /index.php` · x-router: `m.comment.service.kugou.com`

参数: `content`, `album_id`, `special_id`, `childrenid`, `id`, `name`, `album_name`, `childrenname`

## `comment_count`
`GET /index.php` · x-router: `sum.comment.service.kugou.com`

参数: `hash`, `special_id`

## `comment_floor`
`POST /mcomment/v1/hot_replylist`

参数: `resource_type`, `resourceType`, `code`, `special_id`, `page`, `pagesize`, `show_classify`, `show_hotword_list`, `tid`, `mixsongid`

## `comment_floor_send`
`POST /index.php` · x-router: `m.comment.service.kugou.com`

参数: `code`, `resource_type`, `resourceType`, `content`, `special_id`, `childrenid`, `id`, `tid`, `name`, `song_name`, `album_name`, `playlist_name`, `childrenname`

## `comment_music`
`POST /mcomment/v1/cmtlist`

参数: `mixsongid`, `page`, `pagesize`, `show_classify`, `show_hotword_list`

## `comment_music_classify`
`POST /mcomment/v1/cmt_classify_list`

参数: `mixsongid`, `page`, `pagesize`, `type_id`, `sort`

## `comment_music_del`
`GET /index.php` · x-router: `m.comment.service.kugou.com`

参数: `cid`, `comment_id`, `mixsongid`, `album_audio_id`, `special_id`, `childrenid`

## `comment_music_hotword`
`POST /mcomment/v1/get_hot_word`

参数: `mixsongid`, `page`, `pagesize`, `hot_word`

## `comment_music_send`
`POST /index.php` · x-router: `m.comment.service.kugou.com`

参数: `content`, `mixsongid`, `album_audio_id`, `special_id`, `childrenid`, `id`, `name`, `song_name`, `childrenname`

## `comment_playlist`
`POST /m.comment.service/v1/cmtlist`

参数: `id`, `page`, `pagesize`, `show_classify`, `show_hotword_list`

## `comment_playlist_send`
`POST /index.php` · x-router: `m.comment.service.kugou.com`

参数: `content`, `playlist_id`, `special_id`, `childrenid`, `id`, `name`, `playlist_name`, `childrenname`

## `discovery_card_channel`
`POST /youth/api/channel/v3/get_featured_channel`

参数: `bi_index`, `label`, `u_info`

## `discovery_card_lab`
`GET /youth/v1/song/lab_feature_list`

参数: 无（直接调用）

## `discovery_card_longaudio`
`POST /youth/v1/song/longaudio_recommend`

参数: `album_playlist`

## `discovery_card_recommend`
`POST /card/v1/pxy/youth_recommend`

参数: `cards`, `source_mixsong`, `card_size`, `endpoint`, `full`, `tagid`, `u_info`, `page`, `bi_index`, `label`, `album_playlist`, `ufeature`, `parse`

## `discovery_card_single`
`POST /youth/v1/song/single_card_recommend`

参数: `card_id`, `source_mixsong`, `tagid`, `u_info`, `pagesize`, `page`, `bi_index`, `label`, `album_playlist`

## `discovery_card_tag`
`POST /youth/v1/song/tag_card_recommend`

参数: `source_mixsong`, `tagid`, `u_info`

## `effects_artist`
`GET /api/v3/sound/list`

参数: `pagesize`, `page`

## `effects_brand`
`GET /api/v5/earphone/get_brand`

参数: `pagesize`, `page`

## `effects_brand_detail`
`GET /api/v5/earphone/get_model`

参数: `brand_id`, `pagesize`, `page`

## `effects_car_brand`
`GET /api/v5/car_sound/get_brand`

参数: 无（直接调用）

## `effects_car_brand_lists`
`GET /api/v3/sound/list`

参数: `pagesize`, `page`, `rel_id`

## `effects_match`
`GET /api/v5/earphone/match`

参数: 无（直接调用）

## `everyday_friend`
`POST /sing7/relation/json/v3/friend_rec_by_using_song_list`

参数: 无（直接调用）

## `everyday_history`
`POST /everyday/api/v1/get_history` · x-router: `everydayrec.service.kugou.com`

参数: `mode`, `platform`, `history_name`, `date`

## `everyday_recommend`
`POST /everyday_song_recommend` · x-router: `everydayrec.service.kugou.com`

参数: `platform`

## `everyday_style_recommend`
`POST /everydayrec.service/everyday_style_recommend`

参数: `platform`, `tagids`

## `favorite_count`
`GET /count/v1/audio/mget_collect`

参数: `mixsongids`

## `fm_class`
`POST /v1/class_fm_song` · x-router: `fm.service.kugou.com`

参数: `userid`

## `fm_image`
`POST /v1/fm_info` · x-router: `fm.service.kugou.com`

参数: `dfid`, `userid`, `token`, `fmid`

## `fm_recommend`
`POST /v1/rcmd_list` · x-router: `fm.service.kugou.com`

参数: `dfid`

## `fm_songs`
`POST /v1/app_song_list_offset` · x-router: `fm.service.kugou.com`

参数: `userid`, `fmid`, `type`, `offset`, `size`, `fmtype`, `fmoffset`, `fmsize`

## `get_mode_info`
`GET /api/v5/earphone/get_model_info`

参数: `model_id`, `page`, `pagesize`

## `get_model`
`GET /ocean/v6/sound/list`

参数: `page`, `pagesize`, `sort`

## `get_verify_info`
`POST /verifyservice/v3/get_verify_info`

参数: `userid`, `eventid`, `platid`

## `home_discover`
`POST /homediscoverrec/v1/client/home_discover_rec`

参数: `userid`, `go_ky_extra`, `support`, `recall_type`, `today_play_num`, `pagesize`

## `images`
`GET /container/v2/image?album_image_type=-3&appid=1005&author_image_type=3%2C4%2C5&clientver=20489&count=__KGIN__count&data=%5B%7B%22album_id%22%3A%22__KGIN__album_id%22%2C%22hash%22%3A%22__KGIN__hash%22%2C%22album_audio_id%22%3A%22__KGIN__album_audio_id%22%7D%5D&isCdn=1&publish_time=1`

参数: `hash`, `album_id`, `album_audio_id`, `count`

## `images_audio`
`GET /v2/author_image/audio?appid=1005&clientver=20489&count=__KGIN__count&data=%5B%7B%22audio_id%22%3A%22__KGIN__audio_id%22%2C%22hash%22%3A%22__KGIN__hash%22%2C%22album_audio_id%22%3A%22__KGIN__album_audio_id%22%2C%22filename%22%3A%22__KGIN__filename%22%7D%5D&isCdn=1&publish_time=1&show_authors=1`

参数: `hash`, `audio_id`, `album_audio_id`, `filename`, `count`

## `ip`
`POST /openapi/v1/ip/audios`

参数: `id`, `page`, `pagesize`, `type`

## `ip_dateil`
`POST /openapi/v1/ip`

参数: `id`

## `ip_playlist`
`POST /ocean/v6/pubsongs/list_info_for_ip`

参数: `id`, `page`, `pagesize`

## `ip_zone`
`GET /v1/zone/index` · x-router: `yuekucategory.kugou.com`

参数: 无（直接调用）

## `ip_zone_home`
`GET /v1/zone/home` · x-router: `yuekucategory.kugou.com`

参数: `id`

## `kmr_audio_mv`
`POST /kmr/v1/audio/mv` · x-router: `openapi.kugou.com`

参数: `album_audio_id`, `fields`

## `krm_audio`
`POST /kmr/v2/audio` · x-router: `openapi.kugou.com`

参数: `album_audio_id`, `fields`

## `lastest_songs_listen`
`POST /playque/devque/v1/get_latest_songs`

参数: `token`, `userid`, `pagesize`

## `listen_together_chat`（多操作）

- **history** — `POST /rmservice/v1/group/msg_history`
- **send** — `POST /rmservice/v1/group/chat`

参数: `operation`（必填，取上面操作名）

## `listen_together_discovery`（多操作）

- **channel_search** — `GET /v1/search/channel`
- **genting_recommend** — `POST /v1/genting/recommend`
- **genting_square** — `GET /v1/genting/square`
- **genting_streamers** — `GET /v1/genting/get_streamer_list`
- **kugroup_square** — `GET /v1/kugroup/square`
- **kugroup_streamers** — `GET /v1/kugroup/get_streamer_list`
- **privilege** — `GET /v1/privilege/operate`
- **recent_rooms** — `GET /v3/user/recent_room_dynamic`

参数: `operation`（必填，取上面操作名）

## `listen_together_music`（多操作）

- **detail** — `GET /youth/v1/genting/get_musicroom_info`
- **history** — `GET /youth/v1/genting/history`
- **initialize** — `POST /youth/v1/genting/init_musicroom`
- **list** — `POST /youth/v2/genting/recommend`
- **members** — `GET /youth/v1/genting/get_musicroom_member`
- **music_add** — `POST /youth/v1/genting/music_add`
- **order_song** — `POST /youth/v1/genting/order_song`
- **playback_url** — `POST /youth/v1/genting/music_reqcmd`
- **player_operation** — `POST /youth/v1/genting/music_player_opr`
- **playlist** — `POST /youth/v1/genting/music_fetch_list`
- **recent_playlist** — `POST /youth/v1/genting/music_recent_list`
- **remove_song** — `POST /youth/v1/genting/remove_song`
- **song_order_list** — `GET /youth/v1/genting/song_order_list`
- **switch_song** — `POST /youth/v1/genting/music_sw`
- **sync_player** — `POST /youth/v1/genting/music_sync_player`

参数: `operation`（必填，取上面操作名）

## `listen_together_room`（多操作）

- **check_minor** — `GET /v1/risk/check_minor`
- **create** — `POST /rmservice/v1/group/create`
- **join** — `POST /rmservice/v1/group/join`
- **state** — `POST /rmservice/v1/group/info`
- **update_chat** — `POST /rmservice/v1/group/update_info`

参数: `operation`（必填，取上面操作名）

## `listen_together_study`（多操作）

- **configure** — `POST /v1/user/make_room`
- **created_rooms** — `GET /v1/study/user_create_room_list`
- **delete_created_room** — `DELETE /youth/v1/room/delete_room`
- **detail** — `GET /v1/room/get_room_detail`
- **list** — `GET /v1/room/get_room_list_by_tag`
- **members** — `GET /v1/room/get_member_list`
- **playlist** — `POST /v1/music/fetch_list`
- **sync_player** — `POST /v1/music/sync_player`

参数: `operation`（必填，取上面操作名）

## `login`
`POST /v9/login_by_pwd` · x-router: `login.user.kugou.com`

参数: `password`, `code`, `username`

## `login_cellphone`
`POST /v7/login_by_verifycode`

参数: `mobile`, `code`, `userid`

## `login_device`
`POST /v2/get_dev`

参数: `token`, `userid`

## `login_device_kick`
`GET /loginservice/v1/dev_logout`

参数: `token`, `userid`, `mid`, `dfid`, `uuid`, `t_mid`, `t`, `t_appid`, `t_clientver`

## `login_qq`
`POST /v6/login_by_openplat` · x-router: `login.user.kugou.com`

参数: `openid`, `access_token`

## `login_qr_authorize`
`POST /v2/scan`

参数: `qrcode`, `appid`, `plat`

## `login_qr_check`
`GET /v2/get_userinfo_qrcode`

参数: `key`

## `login_qr_key`
`GET /v2/qrcode`

参数: `type`

## `login_token`
`POST /v5/login_by_token`

参数: `token`, `userid`

## `longaudio_album_audios`
`POST /longaudio/v2/album_audios` · x-router: `openapi.kugou.com`

参数: `album_id`, `page`, `pagesize`

## `longaudio_album_detail`
`POST /openapi/v2/broadcast`

参数: `album_id`

## `longaudio_album_list`
`GET /longaudio/v1/album/list`

参数: `gender`, `sort`, `tag_id`, `status`, `page`, `page_size`

## `longaudio_daily_recommend`
`POST /longaudio/v1/home_new/daily_recommend`

参数: `pagesize`, `page`

## `longaudio_rank_recommend`
`GET /longaudio/v1/home_new/rank_card_recommend`

参数: 无（直接调用）

## `longaudio_search`
`GET /complexsearch/v4/search/song`

参数: `page`, `pagesize`, `userid`, `keywords`, `keyword`

## `longaudio_tag_list`
`GET /v3/list_audiobook_tags` · x-router: `longaudio.kugou.com`

参数: 无（直接调用）

## `longaudio_vip_recommend`
`POST /longaudio/v1/home_new/vip_select_recommend`

参数: 无（直接调用）

## `longaudio_week_recommend`
`POST /longaudio/v1/home_new/week_new_albums_recommend`

参数: 无（直接调用）

## `lyric`
`GET /download`

参数: `client`, `id`, `accesskey`, `decode`, `fmt`

## `mv_collect`
`POST /v1/collect`

参数: `userid`, `token`, `mid`, `dfid`, `id`

## `mv_collect_del`
`POST /v1/cancel_collect`

参数: `userid`, `token`, `mid`, `dfid`, `id`

## `pc_diantai`
`POST /v3/pc_diantai`

参数: `userid`

## `personal_fm`
`POST /v2/personal_recommend` · x-router: `persnfm.service.kugou.com`

参数: `userid`, `token`, `vipType`, `action`, `song_pool_id`, `platform`, `remain_songcnt`, `is_overplay`, `mode`, `hash`, `songid`, `playtime`, `cur_mark`

## `playhistory_upload`
`POST /playhistory/v1/upload_songs`

参数: `userid`, `token`, `mxid`, `time`, `pc`

## `playlist_add`
`POST /cloudlist.service/v5/add_list`

参数: `userid`, `token`, `name`, `type`, `source`, `list_create_userid`, `list_create_listid`, `list_create_gid`, `is_pri`

## `playlist_del`
`POST /v2/delete_list` · x-router: `cloudlist.service.kugou.com`

参数: `userid`, `token`, `listid`

## `playlist_detail`
`POST /v3/get_list_info` · x-router: `pubsongs.kugou.com`

参数: `ids`, `userid`, `token`

## `playlist_effect`
`POST /pubsongs/v1/get_sound_effect_list`

参数: `page`, `pagesize`

## `playlist_share_official`
`GET /app`

参数: `id`, `type`, `userid`

## `playlist_similar`
`POST /pubsongs/v1/kmr_get_similar_lists`

参数: `ids`, `userid`

## `playlist_tags`
`POST /pubsongs/v1/get_tags_by_type`

参数: 无（直接调用）

## `playlist_track_all`
`GET /pubsongs/v2/get_other_list_file_nofilt`

参数: `pagesize`, `page`, `id`

## `playlist_track_all_new`
`POST /v4/get_list_all_file_v3` · x-router: `cloudlist.service.kugou.com`

参数: `userid`, `token`, `listid`, `type`, `page`, `pagesize`

## `playlist_tracks_add`
`POST /cloudlist.service/v6/add_song`

参数: `userid`, `token`, `data`, `listid`

## `playlist_tracks_del`
`POST /v4/delete_songs` · x-router: `cloudlist.service.kugou.com`

参数: `userid`, `token`, `fileids`, `listid`

## `privilege_lite`
`POST /v2/get_res_privilege/lite` · x-router: `media.store.kugou.com`

参数: `hash`, `album_id`, `album_audio_id`, `qualities`

## `rank_audio`
`POST /openapi/kmr/v2/rank/audio`

参数: `pagesize`, `rank_cid`, `page`, `rankid`

## `rank_info`
`GET /ocean/v6/rank/info`

参数: `rank_cid`, `rankid`, `album_img`, `zone`

## `rank_list`
`GET /ocean/v6/rank/list`

参数: `withsong`

## `rank_top`
`GET /mobileservice/api/v5/rank/rec_rank_list`

参数: 无（直接调用）

## `rank_vol`
`GET /ocean/v6/rank/vol`

参数: `rank_cid`, `rankid`

## `recommend_songs`
`POST /everyday_song_recommend` · x-router: `everydayrec.service.kugou.com`

参数: `platform`, `userid`

## `register_dev`
`POST /risk/v3/r_register_dev`

参数: `userid`, `token`, `availableRamSize`, `availableRomSize`, `availableSDSize`, `basebandVer`, `batteryLevel`, `batteryStatus`, `brand`, `buildSerial`, `device`, `imei`, `imsi`, `manufacturer`, `uuid`, `accelerometer`, `accelerometerValue`, `gravity`, `gravityValue`, `gyroscope`, `gyroscopeValue`, `light`, `lightValue`, `magnetic`, `magneticValue`, `orientation`, `orientationValue`, `pressure`, `pressureValue`, `step_counter`, `step_counterValue`, `temperature`, `temperatureValue`

## `scene_audio_list`
`POST /scene/v1/scene/audio_list`

参数: `userid`, `token`, `id`, `module_id`, `tag`, `page`, `pagesize`

## `scene_collection_list`
`POST /scene/v1/distribution/collection_list`

参数: `userid`, `token`, `tag_id`, `page`, `pagesize`

## `scene_lists`
`GET /scene/v1/scene/list`

参数: 无（直接调用）

## `scene_lists_v2`
`POST /scene/v1/scene/list_v2`

参数: `userid`, `id`, `page`, `pagesize`, `sort`

## `scene_module`
`POST /scene/v1/scene/module`

参数: `id`

## `scene_module_info`
`GET /scene/v1/scene/module_info`

参数: `id`, `module_id`

## `scene_music`
`POST /genesisapi/v1/scene_music/rec_music`

参数: `id`, `page`, `pagesize`

## `scene_video_list`
`POST /scene/v1/distribution/video_list`

参数: `userid`, `token`, `tag_id`, `page`, `pagesize`

## `search`
`GET /v2/search/song` · x-router: `complexsearch.kugou.com`

参数: `keywords`, `keyword`, `page`, `pagesize`, `iscorrection`, `privilegefilter`, `area_code`, `tag`, `category`, `sorttype`, `searchsong`, `type`

## `search_complex`
`GET /v6/search/complex`

参数: `page`, `pagesize`, `keywords`

## `search_default`
`POST /searchnofocus/v1/search_no_focus_word`

参数: `userid`, `vip_type`

## `search_hot`
`GET /api/v3/search/hot_tab` · x-router: `msearch.kugou.com`

参数: 无（直接调用）

## `search_lyric`
`GET /v1/search`

参数: `album_audio_id`, `hash`, `keywords`, `duration`, `man`

## `search_mixed`
`GET /v3/search/mixed` · x-router: `complexsearch.kugou.com`

参数: `area_code`, `iscorrection`, `cursor`, `clientver`, `vip_status`, `keyword`

## `search_suggest`
`GET /v2/getSearchTip` · x-router: `searchtip.kugou.com`

参数: `keywords`, `albumTipCount`, `correctTipCount`, `mvTipCount`, `musicTipCount`

## `server_now`
`POST /v1/server_now` · x-router: `usercenter.kugou.com`

参数: `userid`, `token`

## `sheet_collection`
`GET /miniyueku/v1/opern_square/get_home_module_config`

参数: `position`

## `sheet_detail`
`GET /opern/v1/detail/info`

参数: `id`

## `sheet_explore`
`POST /opern/v1/home/get_rec_opern`

参数: `pagesize`, `page`, `instruments`, `tagid`, `level`

## `sheet_rank`
`POST /opern/v1/home/get_rank_opern`

参数: `pagesize`, `page`, `level`, `instruments`, `tagid`

## `sheet_song`
`GET /opern/v1/detail/song_info`

参数: `level`, `album_audio_id`, `instruments`

## `sheet_tags`
`GET /opern/v1/home/get_tags`

参数: 无（直接调用）

## `sidedt`
`POST /v4/verify_user_info`

参数: `userid`, `dfid`, `mid`

## `singer_list`
`GET /ocean/v6/singer/list`

参数: `hotsize`, `sextype`, `type`

## `song_auth`
`GET /v1/authorization` · x-router: `trackercdngz.kugou.com`

参数: `hash`, `auth`, `album_audio_id`

## `song_barrage`
`GET /index.php` · x-router: `m.comment.service.kugou.com`

参数: `special_id`, `childrenid`, `id`, `hash`, `schash`, `extdata`

## `song_barrage_send`
`POST /index.php` · x-router: `m.comment.service.kugou.com`

参数: `content`, `special_id`, `childrenid`, `id`, `name`, `song_name`, `childrenname`, `hash`, `schash`, `extdata`

## `song_climax`
`GET /v1/audio_climax/audio`

参数: `hash`

## `song_ranking`
`GET /grow/v1/song_ranking/play_page/ranking_info`

参数: `album_audio_id`

## `song_ranking_filter`
`GET /grow/v1/song_ranking/unlock/v2/ranking_filter`

参数: `album_audio_id`, `page`, `pagesize`

## `song_url`
`GET /v5/url` · x-router: `trackercdn.kugou.com`

参数: `quality`, `hash`, `free_part`, `ppage_id`, `album_id`, `album_audio_id`

## `song_url_auth`
`GET /tracker/v5/url`

参数: `quality`, `hash`, `open_time`, `auth`, `ppage_id`, `album_id`, `album_audio_id`

## `song_url_auth_merge`
`GET /v1/authorization` · x-router: `trackercdngz.kugou.com`

参数: `hash`, `album_audio_id`, `auth`

## `song_url_new`
`POST /v6/priv_url` · x-router: `tracker.kugou.com`

参数: `quality`, `vip_token`, `token`, `userid`, `dfid`, `vipType`, `free_part`, `album_audio_id`, `hash`

## `team_history`
`GET /youth/v1/ut/get_team_record`

参数: `token`, `userid`, `mid`, `dfid`, `uuid`, `page`, `page_size`

## `team_join`
`POST /youth/v1/ut/join_team`

参数: `token`, `userid`, `mid`, `dfid`, `uuid`, `team_code`

## `team_my`
`POST /youth/v1/ut/create_team`

参数: `token`, `userid`, `mid`, `dfid`, `uuid`, `period_id`

## `team_my_info`
`GET /youth/v1/ut/get_my_team_info`

参数: `token`, `userid`, `mid`, `dfid`, `uuid`, `period_id`

## `team_my_status`
`GET /youth/v1/ut/get_user_status`

参数: `token`, `userid`, `mid`, `dfid`, `uuid`, `period_id`

## `team_period_info`
`GET /youth/v1/ut/get_period_info`

参数: `token`, `userid`, `mid`, `dfid`, `uuid`

## `theme_music`
`POST /everydayrec.service/v1/mul_theme_category_recommend`

参数: `ids`, `userid`

## `theme_music_detail`
`POST /everydayrec.service/v1/theme_category_recommend`

参数: `id`, `userid`

## `theme_playlist`
`POST /v2/getthemelist` · x-router: `everydayrec.service.kugou.com`

参数: `userid`

## `theme_playlist_track`
`POST /v2/gettheme_songidlist` · x-router: `everydayrec.service.kugou.com`

参数: `userid`, `theme_id`

## `top_album`
`POST /musicadservice/v1/mobile_newalbum_sp`

参数: `token`, `page`, `pagesize`

## `top_card`
`POST /singlecardrec.service/v1/single_card_recommend`

参数: `dfid`, `userid`, `card_id`

## `top_card_youth`
`POST youth/v1/song/single_card_recommend`

参数: `card_id`, `tagid`, `pagesize`

## `top_ip`
`POST /v1/daily_recommend`

参数: 无（直接调用）

## `top_playlist`
`POST /v2/special_recommend` · x-router: `specialrec.service.kugou.com`

参数: `withtag`, `withsong`, `sort`, `category_id`, `userid`, `module_id`, `page`, `pagesize`

## `top_song`
`POST /musicadservice/container/v1/newsong_publish`

参数: `type`, `userid`, `page`, `pagesize`

## `user_cloud`
`POST /v1/get_list`

参数: `userid`, `token`, `page`, `pagesize`

## `user_cloud_del`
`POST /v1/del_files`

参数: `userid`, `token`, `appid`, `clientver`, `fileids`, `fileid`, `kv_ids`, `kv_id`, `album_audio_ids`, `album_audio_id`, `mixid`, `mix_id`

## `user_cloud_match`
`POST /v2/album_audio/audio` · x-router: `kmr.service.kugou.com`

参数: `appid`, `clientver`, `hash`, `filename`, `data`, `album_audio_ids`, `album_audio_id`, `mixid`, `mix_id`, `dfid`, `mid`

## `user_cloud_url`
`GET /bsstrackercdngz/v2/query_musicclound_url`

参数: `hash`, `album_audio_id`, `audio_id`, `name`

## `user_detail`
`POST /v3/get_my_info` · x-router: `usercenter.kugou.com`

参数: `token`, `userid`

## `user_fans`
`POST /v2/fans_list`

参数: `token`, `userid`, `mid`, `dfid`

## `user_follow`
`POST /v4/follow_list` · x-router: `relationuser.kugou.com`

参数: `token`, `userid`

## `user_follow_add`
`POST /v2/follow` · x-router: `relation.user.kugou.com`

参数: `tuid`, `t_userid`, `token`, `userid`, `mid`, `dfid`, `source`

## `user_follow_chat`
`POST /v1/chat/send` · x-router: `msg.mobile.kugou.com`

参数: `tag`, `tuid`, `token`, `userid`, `mid`, `dfid`, `uuid`, `msgtype`, `alert`, `nickname`, `source`, `follow_source`, `nt`, `location`, `groupid`, `url`, `data`, `imgFile`, `is_original`, `isOriginal`, `extendname`, `bss_auth_url`, `bssAuthUrl`, `width`, `height`, `original_size`, `originalSize`, `thumbUrl`, `timelen`, `fakeid`, `source_path`, `ingress`, `retry`

## `user_follow_del`
`POST /v1/unfollow` · x-router: `relationuser.kugou.com`

参数: `tuid`, `t_userid`, `token`, `userid`, `mid`, `dfid`, `source`

## `user_follow_message`
`GET /msg.mobile/v3/msgtag/history`

参数: `userid`, `tag`, `id`, `maxid`, `pagesize`

## `user_friends`
`POST /v1/friends_list`

参数: `token`, `userid`, `mid`, `dfid`

## `user_grade_info`
`POST /v2/get_grade_info`

参数: `token`, `userid`, `mid`, `uuid`, `dfid`, `type`, `d_sec`, `diff_sec`, `y_type`, `m_type`

## `user_history`
`POST /playhistory/v1/get_songs`

参数: `userid`, `token`, `bp`

## `user_info`
`POST /v1/get_my_userinfo`

参数: `token`, `userid`, `mid`

## `user_listen`
`POST /v2/get_list`

参数: `token`, `userid`, `type`

## `user_playlist`
`POST /v7/get_all_list` · x-router: `cloudlist.service.kugou.com`

参数: `userid`, `token`, `page`, `pagesize`

## `user_preference`
`POST /userpreferservice/v1/get_user_conf`

参数: `token`, `userid`, `mid`, `uuid`, `dfid`

## `user_purchased_albums`
`POST /openapi/v1/copyright/get_album_goods`

参数: `page`, `pagesize`

## `user_purchased_songs`
`POST /openapi/copyright/v1/audio/get_goods`

参数: `page`, `pagesize`

## `user_verify`
`GET /v1/user_verify` · x-router: `trackercdngz.kugou.com`

参数: 无（直接调用）

## `user_video_collect`
`POST /collectservice/v2/collect_list_mixvideo`

参数: `token`, `userid`, `page`, `pagesize`

## `user_video_love`
`GET /m.comment.service/v1/get_user_like_video`

参数: `userid`, `pagesize`

## `user_vip_detail`
`GET /v1/get_union_vip`

参数: 无（直接调用）

## `verify_user_info`
`POST /v4/verify_user_info`

参数: `v_type`, `userid`, `eventid`, `platid`, `sid`, `edt`, `verifycode`

## `video_barrage`
`GET /index.php` · x-router: `m.comment.service.kugou.com`

参数: `video_id`, `childrenid`, `id`, `hash`, `mvhash`, `extdata`

## `video_barrage_send`
`GET /index.php` · x-router: `m.comment.service.kugou.com`

参数: `content`, `video_id`, `childrenid`, `id`, `name`, `video_name`, `childrenname`, `hash`, `mvhash`, `extdata`

## `video_detail`
`POST /v1/video` · x-router: `kmr.service.kugou.com`

参数: `token`, `id`

## `video_privilege`
`POST /v1/get_video_privilege` · x-router: `media.store.kugou.com`

参数: `hash`

## `video_url`
`GET /v2/interface/index` · x-router: `trackermv.kugou.com`

参数: `hash`

## `youth_channel_all`
`GET /youth/v2/channel/channel_all_list`

参数: `page`, `pagesize`

## `youth_channel_amway`
`GET /youth/api/amway/v2/index`

参数: `global_collection_id`

## `youth_channel_detail`
`POST /youth/api/channel/v1/channel_list_by_id`

参数: `global_collection_id`

## `youth_channel_similar`
`POST /youth/v1/channel/get_friendly_channel`

参数: `vip_type`, `channel_id`

## `youth_channel_song`
`GET /youth/api/channel/v1/channel_get_song_audit_passed`

参数: `global_collection_id`, `pagesize`, `page`

## `youth_channel_song_detail`
`GET /youth/v2/post/get_song_detail`

参数: `global_collection_id`, `fileid`

## `youth_channel_song_list`
`GET /api/channel/v1/channel_get_song_list`

参数: `global_collection_id`, `pagesize`, `page`

## `youth_channel_sub`
`POST /youth/v1/channel_subscribe`

参数: `t`, `global_collection_id`

## `youth_day_vip`
`POST /youth/v1/recharge/receive_vip_listen_song`

参数: `receive_day`

## `youth_day_vip_upgrade`
`POST /youth/v1/listen_song/upgrade_vip_reward`

参数: `userid`

## `youth_dynamic`
`GET /youth/v3/user/get_dynamic`

参数: 无（直接调用）

## `youth_dynamic_recent`
`GET /youth/v3/user/recent_dynamic`

参数: 无（直接调用）

## `youth_listen_level_rank`
`POST /v1/youth/get_rank_list` · x-router: `userinfoservice.kugou.com`

参数: `userid`, `token`, `rank_type`, `page`, `page_size`, `p`, `params`, `mid`, `dfid`, `kg_devid`

## `youth_listen_rank`
`POST /v3/get_list`

参数: `userid`, `token`, `dfid`, `mid`, `type`

## `youth_listen_rank_total`
`POST /v3/get_listen_total`

参数: `userid`, `token`, `mid`, `dfid`

## `youth_listen_song`
`POST /youth/v2/report/listen_song`

参数: `mixsongid`

## `youth_month_vip_record`
`GET /youth/v1/activity/get_month_vip_record`

参数: 无（直接调用）

## `youth_union_vip`
`GET /v1/get_union_vip`

参数: 无（直接调用）

## `youth_user_song`
`GET /youth/v1/get_user_song_public`

参数: `type`, `userid`, `pagesize`, `page`

## `youth_vip`
`POST /youth/v1/ad/play_report`

参数: 无（直接调用）

## `yueku`
`GET /v1/yueku/recommend_v2` · x-router: `service.mobile.kugou.com`

参数: 无（直接调用）

## `yueku_banner`
`POST /ads.gateway/v3/listen_banner`

参数: `userid`

## `yueku_fm`
`GET /v1/time_fm_info` · x-router: `fm.service.kugou.com`

参数: 无（直接调用）

## 未覆盖（需专门适配器）

- `import_playlist`：no useAxios call captured
- `login_openplat`：no useAxios call captured
- `login_qq_qr_check`：no useAxios call captured
- `login_qq_qr_create`：no useAxios call captured
- `login_qr_create`：no useAxios call captured
- `login_wx_check`：no useAxios call captured
- `login_wx_create`：no useAxios call captured
- `playlist_pic_upload`：no useAxios call captured
- `user_batch_union_vipinfo`：no useAxios call captured
- `user_batch_union_vipinfo_v1`：no useAxios call captured
- `user_cloud_upload`：no useAxios call captured
- `user_listen_report`：no useAxios call captured
- `user_preference_update`：no useAxios call captured
- `user_update`：no useAxios call captured
- `user_update_avatar`：no useAxios call captured
- `user_visitors`：invoke: error:1E08010C:DECODER routines::unsupported
- `youth_playhistory_get`：no useAxios call captured
- `youth_playhistory_upload`：no useAxios call captured