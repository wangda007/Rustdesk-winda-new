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
| 公钥 key | `KrwP+vz6z6m5ra6CvF4ORRsi81rSe+ySA++bCfoqtQiM=` | 同上 → `SERVER_KEY` |

生效链：`libs/hbb_common/src/config.rs:117-118` 由 `ID_SERVER`/`SERVER_KEY` 派生 `RENDEZVOUS_SERVERS`、`RS_PUB_KEY`；`src/common.rs` 的 `get_api_server_()` 取 `API_SERVER`。`flutter/lib/global_config.dart` 同步成同一套值（该文件目前没有被引用，只是避免两边值不一致被误用）。

优先级说明：本地选项 `custom-rendezvous-server`/`relay-server`/`api-server`/`key`、Windows 的 license 文件名如果非空，仍会优先于写死值（这是官方既有逻辑）。新装机器没有这些值，直接用写死的配置。

### 2. 隐藏「设置 → 网络 → ID/中继服务器」入口

- 桌面：`flutter/lib/desktop/pages/desktop_setting_page.dart` 的 `hideServer` 固定为 `true`。
- 移动端：`flutter/lib/mobile/pages/settings_page.dart` 的 `_hideServer` 固定为 `true`。

只隐藏入口，弹窗与写配置的代码路径都保留（`rustdesk://config` 深链、扫码导入仍能写入，见「已知边界」）。同一页面的「Socks5 代理」「Use WebSocket」入口不受影响。

### 3. 去除的官方限制

| 位置 | 原行为（官方限制） | 现行为 |
| --- | --- | --- |
| `src/common.rs` `key_exchange()` | 服务器只要 X25519 临时公钥最高位为 1 就强制要求 `signed_params`，自建/旧版 hbbs 没有 → 报 `Missing or invalid signed key exchange parameters`，随机约一半 TCP 连接失败；开着 WebSocket（wss 会跳过这段）反而能连 | 只在服务器自己声明 `version > 0` 或带来 `signed_params` 时才校验签名参数，其余按旧版 v0 握手继续。公钥签名照旧校验，两个客户端之间的端到端加密不受影响 |
| `src/common.rs` `using_public_server()` | 没填自定义 ID 服务器＝“在用官方公共服务器”，于是：自定义画质 >100 被压到 50、自定义帧率 >30 被压到 30（`src/client.rs:3378`）、主界面提示“请配置你的服务器” | 恒为 `false`（本版本写死自建服务器），上述钳制与引导都不再出现；设备列表在线刷新按自建节奏（6s） |
| `libs/hbb_common/src/config.rs` `get_rendezvous_servers()` | `custom-rendezvous-server` 只能填一个地址；多地址列表要企业版 `serial > 3` 才生效 | 一个输入里可用 `,` `;` 空格 换行分隔填多个地址，按书写顺序全部使用（`rendezvous_mediator` 本来就给每个地址各起一条连接）；`rendezvous-servers` 不再需要企业版 serial |
| `src/ui_interface.rs` `test_if_valid_server()` | 整串做一次 DNS 解析，填多个地址必然报“无效”（os error 11001） | 逐个地址校验，返回第一个错误；只填一个地址时与原来完全一致 |
| `src/common.rs` `get_custom_rendezvous_server()` | 原样返回，多地址会让派生出的 API/端口变成乱串 | 多地址时取第一个用于 API 服务器、端口推导（这些只接受单个地址） |

多 ID 服务器的写法示例：`81.71.14.125,81.71.14.126:21116`（`get_rendezvous_server()` 单数形式始终返回第一个，端口、key、API 推导语义保持不变）。

### 4. 怎么验证

- 本地已做（Windows MSVC，cargo 1.75，default features）：
  - `cargo test --lib "common::tests::test_secure_tcp"` → 3 passed；其中 legacy 分支现在固定“临时公钥最高位 = 1 且没有 signed_params”，正是原来会失败、现在必须通过的场景；`missing_signature`、`lowered_version` 等仍必须被拒绝。
  - 根 crate 与 `hbb_common` 全量编译通过（`cargo check` / 测试构建）。
- 本地未做：本机没有 `pub get` 产物、也没有 gitignored 的 bridge 生成物，Dart 侧未做本地分析；全平台构建仍按现有流程 `git tag` 触发 GitHub Action。`flutter-build.yml` 的 Windows/macOS 作业会跑 `cargo test --lib`（含上面这三个用例），各平台编译的是同一份代码。
- 真机回归建议：① 登录自建后台、**不开** WebSocket，连续连接 10 次以上（以前会随机失败）；② 用策略/深链下发多个 ID 地址，确认两台设备都能注册上线；③ 检查设置里已经没有 ID/中继服务器入口，且连接地址正确。

### 5. 已知边界（本次没改，需要时再说）

- 自建后台若在 strategy 的 `config_options` 里下发 `custom-rendezvous-server` / `relay-server` / `api-server` / `key`，会覆盖客户端写死值（`src/hbbs_http/sync.rs` 的 `handle_config_options`，官方行为）。
- 老机器上已存在的本地选项（例如以前部署写入的 `key`）优先于写死值；清配置或新装即为写死值。
- 自定义 `websocket-port` 只匹配“单个”已配置服务器（`libs/hbb_common/src/websocket.rs`），多 ID + 自定义 ws 端口属已知限制。
- 开 WebSocket 时对域名端点用 `ws://` 还是 `wss://` 取决于本地 `api-server` 选项是否 https；当前用 IP + http 后台，现状正确，未动。
- 自动更新检查本 fork 已关闭（`src/common.rs` `check_software_update()` 直接返回），更新源仍是官方 `api.rustdesk.com`；若要自建更新源需另开一次改动。
