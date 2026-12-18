# 二开说明
    1.最新版基础版已经准备完毕，可通过github 编译出全部平台的客户端：
    2.编译步骤 ：git tag 打标签 
            git tag vx.x.x   
            git push origin vx.x.x
    然后就在github  已经在编译了，编译完成后在仓库傍边的Release tag  点进去就有都编译好的了，直接下载即可 

## 最新版dev通用--采用这个分支 :已经做了 ：关闭自动更新、整理好github 所有版本打包报错

## 本次改动：写死服务配置 + 去除官方限制（分支 dev-user42）

所有改动都不带平台分支（Rust 编译期常量 / 两端共用 Dart），Windows、macOS、Linux、Android、iOS、Web 编译的是同一份逻辑。

### 1. 写死的服务配置（编译进客户端，用户不再需要填）

| 项 | 值 | 位置 |
| --- | --- | --- |
| ID 服务器 | `81.71.14.125` | `libs/hbb_common/src/global_config.rs` → `ID_SERVER` |
| 中继服务器 | 留空（用 hbbs 下发的中继） | 同上 → `RELAY_SERVER = ""` |
| API 服务器 | `http://81.71.14.125:8089` | 同上 → `API_SERVER` |
| 公钥 key | `KrwP+v6z6m5ra6CvF4ORRsi81rSe+ySA++bCfoqtQiM=` | 同上 → `SERVER_KEY` |

生效链：`libs/hbb_common/src/config.rs:117-118` 由 `ID_SERVER`/`SERVER_KEY` 派生 `RENDEZVOUS_SERVERS`、`RS_PUB_KEY`；`src/common.rs` 的 `get_api_server_()` 取 `API_SERVER`。`flutter/lib/global_config.dart` 同步成同一套值（该文件目前没有被引用，只是避免两边值不一致被误用）。

**写死 = 强制（本机任何旧配置都无效）**：`GlobalServerConfig::LOCK_SERVER_OPTIONS = true` 时，
`global_config::forced_option(key)` 对 `custom-rendezvous-server` / `api-server` / `key` / `relay-server`
四项返回编译期常量，读取这几项的地方一律以它为准，不再读本机配置，也不看 Windows 的 exe 文件名 license：

| 生效点 | 文件 |
| --- | --- |
| 被控端注册地址 / 主控端连接目标 | `libs/hbb_common/src/config.rs` 的 `get_rendezvous_server()`、`get_rendezvous_servers()` |
| key（握手与 licence_key 都用它） | `src/common.rs::get_key()` |
| 后台地址（注册、审计、心跳、地址簿） | `src/common.rs::get_api_server_()` |
| 中继 | `src/rendezvous_mediator.rs::get_relay_server()`（常量为空＝用 hbbs 下发的中继） |

为什么必须强制：这台机器以前装过别的客户端，本机配置里留着旧 `key`，按官方逻辑它会盖掉写死值，
症状就是"连不上"（`invalid public key from rendezvous server` / `Key 不匹配`）；而配置入口已经隐藏，
用户在界面上也改不回来。`relay-server` 的常量是空串同样要覆盖，否则残留的旧中继会被误用。
要把行为改回官方（本机配置可覆盖），只改 `LOCK_SERVER_OPTIONS = false` 一处即可。

回归测试：`libs/hbb_common/src/global_config.rs`（4 项钉子 + 本机残留被忽略）、
`src/common.rs` 的 `locked_server_config_tests`（残留 key/API/ID 都不生效）。

顺带说明：`libs/hbb_common/src/websocket.rs` 的 `test_check_ws` 已标 `#[ignore]`——它假设"用户可自配
ID 服务器"，写死之后这个前提不再成立（与本仓库把 `test_is_public_…` 标 ignore 是同样处理）。

如果不想依赖强制，只想手工清干净一台旧机器的残留配置（Windows，做前请先退出客户端与被控端服务）：

```powershell
taskkill /f /im rustdesk.exe
ren "$env:APPDATA\RustDesk" RustDesk_bak                                  # 用户配置（RustDesk2.toml 里的 key=…）
ren "C:\ProgramData\RustDesk" RustDesk_bak                                # 被控端服务配置（若存在）
reg export "HKCU\Software\RustDesk" "$env:USERPROFILE\Desktop\rdr-hkcu.reg" /y
reg delete  "HKCU\Software\RustDesk" /f
reg export "HKLM\Software\RustDesk" "$env:USERPROFILE\Desktop\rdr-hklm.reg" /y   # 安装版可能有
reg delete  "HKLM\Software\RustDesk" /f
# 服务与安装残留（卸载没清干净时）
sc query RustDesk
```

另外：exe 文件名里带 `host=…`/`key=…` 或 `-licensed-…` 也会带进配置（本项目已经忽略它们），
但为了避免误解，发布时请仍用普通文件名 `rustdesk-<版本>-<架构>.exe`。

**key 怎么取、怎么核对（这次踩过坑，记下来）**：`SERVER_KEY` 必须是 hbbs 数据目录里 `id_ed25519.pub` 的内容，
也就是 hbbs 启动日志里 `Key:` 那一行；正确长度是 **44 个字符**（base64，解码 32 字节）。上一版我按提供的字符串写死，
结果多了一个字符（45 位，不是 4 的倍数）→ base64 解析失败 → 所有连接报
`invalid public key from rendezvous server`（或 `Key 不匹配`），而且看不出是 key 写错了。
现在 `libs/hbb_common/src/global_config.rs` 里加了 `cargo test` 钉子（长度/可解码/32 字节/能当 Ed25519 公钥），
复制错会在编译测试阶段就失败。核对方法：

```bash
cat <hbbs 数据目录>/id_ed25519.pub          # 与 global_config.rs 的 SERVER_KEY 必须逐字一致
```

### 2. 隐藏「设置 → 网络 → ID/中继服务器」入口

- 桌面：`flutter/lib/desktop/pages/desktop_setting_page.dart` 的 `hideServer` 固定为 `true`。
- 移动端：`flutter/lib/mobile/pages/settings_page.dart` 的 `_hideServer` 固定为 `true`。

只隐藏入口，弹窗与写配置的代码路径都保留（`rustdesk://config` 深链、扫码导入仍能写入，见「已知边界」）。同一页面的「Socks5 代理」「Use WebSocket」入口不受影响。

### 3. 去除的官方限制

| 位置 | 原行为（官方限制） | 现行为 |
| --- | --- | --- |
| `src/common.rs` `key_exchange()` | 服务器只要 X25519 临时公钥最高位为 1 就强制要求 `signed_params`，自建/旧版 hbbs 没有 → 报 `Missing or invalid signed key exchange parameters`，随机约一半 TCP 连接失败；开着 WebSocket（wss 会跳过这段）反而能连 | 只在服务器自己声明 `version > 0` 或带来 `signed_params` 时才校验签名参数，其余按旧版 v0 握手继续。公钥签名照旧校验，两个客户端之间的端到端加密不受影响 |
| `src/common.rs` `key_exchange()` 等服务器主动发的第一条消息 | 用的是 `READ_TIMEOUT`(18s)。本项目在用的 rustdesk-server 1.1.x 里**完全没有 KeyExchange 这条代码路径**（`grep KeyExchange` 在 rustdesk-server 的 src 下零命中，hbbs 和 hbbr 都不会发），于是 TCP 连上后永远等不到 → 每条连接先卡满 18 秒再失败：`Failed to secure tcp: deadline has elapsed`；勾上 WebSocket 就正常（wss 已加密，`secure_tcp_impl` 上面直接返回） | 只等一个很短的宽限期 `KX_FIRST_MSG_TIMEOUT_MS`（默认 3s，写在代码里并注释了原因），等不到就与"服务器先发了别的/连接已断开"同等处理：按旧版明文继续。WebRTC 那条路保持严格（不能把 offer 明文发出去，自动降级成普通打洞，行为与之前一致）。以后换成支持握手的新服务端，这段只会等几十毫秒，不会误伤 |
| `src/common.rs` `using_public_server()` | 没填自定义 ID 服务器＝“在用官方公共服务器”，于是：自定义画质 >100 被压到 50、自定义帧率 >30 被压到 30（`src/client.rs:3378`）、主界面提示“请配置你的服务器” | 恒为 `false`（本版本写死自建服务器），上述钳制与引导都不再出现；设备列表在线刷新按自建节奏（6s） |
| `libs/hbb_common/src/config.rs` `get_rendezvous_servers()` | `custom-rendezvous-server` 只能填一个地址；多地址列表要企业版 `serial > 3` 才生效 | 一个输入里可用 `,` `;` 空格 换行分隔填多个地址，按书写顺序全部使用（`rendezvous_mediator` 本来就给每个地址各起一条连接）；`rendezvous-servers` 不再需要企业版 serial |
| `src/ui_interface.rs` `test_if_valid_server()` | 整串做一次 DNS 解析，填多个地址必然报“无效”（os error 11001） | 逐个地址校验，返回第一个错误；只填一个地址时与原来完全一致 |
| `src/common.rs` `get_custom_rendezvous_server()` | 原样返回，多地址会让派生出的 API/端口变成乱串 | 多地址时取第一个用于 API 服务器、端口推导（这些只接受单个地址） |

多 ID 服务器的写法示例：`81.71.14.125,81.71.14.126:21116`（`get_rendezvous_server()` 单数形式始终返回第一个，端口、key、API 推导语义保持不变）。

### 4. 怎么验证

- 本地已做（Windows MSVC，cargo 1.75，default features）：
  - `cargo test --lib "common::tests::test_secure_tcp"` → 通过。覆盖：legacy 分支固定"临时公钥最高位 = 1 且没有 signed_params"（原来会失败）；`missing_signature`、`lowered_version` 等仍必须被拒绝；**服务器完全不发 KeyExchange 时 `secure_tcp` 不报错且不等满 18 秒**（`test_secure_tcp_tolerates_a_server_that_never_sends_the_exchange`），而 `secure_tcp_required`（WebRTC）仍然拒绝。
  - 写死配置：`cargo test -p hbb_common --lib -- global_config::` → 4 passed（key 合法性、地址合法性、本机残留被忽略、`forced_option` 覆盖面）；`cargo test --lib locked_server_config` → 1 passed（残留 key/API/ID 都不生效）。
  - 根 crate 与 `hbb_common` 全量编译通过（`cargo check` / 测试构建）；`cargo test -p hbb_common --lib` → 108 passed / 1 ignored（那条 `test_check_ws` 的前提是"用户可自配服务器"，写死后不再成立，按本仓库既有做法标 `#[ignore]` 并写明原因）。
- 本地未做：本机没有 `pub get` 产物、也没有 gitignored 的 bridge 生成物，Dart 侧未做本地分析；全平台构建仍按现有流程 `git tag` 触发 GitHub Action。`flutter-build.yml` 的 Windows/macOS 作业会跑 `cargo test --lib`（含上面这三个用例），各平台编译的是同一份代码。
- 真机回归建议：① 登录自建后台、**不开** WebSocket，连续连接 10 次以上（以前会随机失败）；② 用策略/深链下发多个 ID 地址，确认两台设备都能注册上线；③ 检查设置里已经没有 ID/中继服务器入口，且连接地址正确。

### 5. 已知边界（本次没改，需要时再说）

- 后台仍可能往本机写入这几项（`src/hbbs_http/sync.rs` 的 `handle_config_options`），但**已经不影响行为**：`GlobalServerConfig::LOCK_SERVER_OPTIONS = true` 时这几项一律以编译期常量为准（`global_config::forced_option`），写和读分离。
- 自定义 `websocket-port` 只匹配“单个”已配置服务器（`libs/hbb_common/src/websocket.rs`），多 ID + 自定义 ws 端口属已知限制。
- 开 WebSocket 时对**域名**端点用 `ws://` 还是 `wss://` 仍取决于本机 `api-server` 选项是否是 https（`libs/hbb_common/src/websocket.rs` 直接读原始 option，没走写死的解析）；我们的 ID 服务器是 IP，走 `ws://`，与当前部署一致，所以未动。如果以后改成域名 + https 反代，需要一起调整这里。
- 自动更新检查本 fork 已关闭（`src/common.rs` `check_software_update()` 直接返回），更新源仍是官方 `api.rustdesk.com`；若要自建更新源需另开一次改动。
