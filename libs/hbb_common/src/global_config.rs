// libs/hbb_common/src/global_config.rs
// 全局服务器配置文件
//
// 这里写死的值会编译进所有平台（Windows / macOS / Linux / Android / iOS 共用同一份 Rust 代码，
// `config.rs` 由这些常量派生 RENDEZVOUS_SERVERS 与 RS_PUB_KEY，`common.rs::get_api_server_`
// 取 API_SERVER），客户端不再依赖用户填写。

/// 全局服务器配置常量
pub struct GlobalServerConfig;

impl GlobalServerConfig {
    /// ID 服务器地址
    pub const ID_SERVER: &'static str = "81.71.14.125";
    /// 中继服务器地址，留空表示用 ID 服务器（hbbs）下发的中继，不自定义中继
    pub const RELAY_SERVER: &'static str = "";
    /// API 服务器地址（自建后台，端口 8089）
    pub const API_SERVER: &'static str = "http://81.71.14.125:8089";
    /// 服务器公钥
    ///
    /// 必须是 hbbs 数据目录里 `id_ed25519.pub` 的内容：44 个字符的 base64（解码后正好 32 字节）。
    /// 多一个字符、少一个字符都会让 `get_rs_pk()` 解析失败，症状是"连不上"并报
    /// `invalid public key from rendezvous server` / `Key 不匹配`，看不出是配置写错了。
    /// 本文件下面的 `test_server_key_is_a_valid_ed25519_public_key` 会在 `cargo test` 里钉住这点。
    pub const SERVER_KEY: &'static str = "KrwP+v6z6m5ra6CvF4ORRsi81rSe+ySA++bCfoqtQiM=";

    /// 这四项常量是否优先于本机已有配置。
    ///
    /// `true`（本项目当前的选择）：`custom-rendezvous-server`、`relay-server`、`api-server`、`key`
    /// 一律以编译期常量为准，**本机里任何旧配置都被忽略** —— 包括以前在这台机器上装过官方客户端
    /// 或别的定制版留下的残留。真实踩过：残留的 `key` 会盖掉写死值，症状就是"连不上"，
    /// 而把配置入口隐藏之后用户在界面上也没法再改回来。
    ///
    /// 改成 `false` 就恢复官方行为：本机配置、以及 Windows 上 exe 文件名里的 license 仍然可以覆盖。
    pub const LOCK_SERVER_OPTIONS: bool = true;
}

/// 返回 `Some(常量值)` 表示这一项以编译期常量为准，调用方应直接用它、不要再读本机配置
/// （见 [`GlobalServerConfig::LOCK_SERVER_OPTIONS`]）。
///
/// `relay-server` 的常量是空串且仍然返回 `Some("")`：那是刻意表示"用 hbbs 下发的中继"，
/// 同样要压过本机残留的旧中继地址。
pub fn forced_option(key: &str) -> Option<&'static str> {
    if !GlobalServerConfig::LOCK_SERVER_OPTIONS {
        return None;
    }
    use GlobalServerConfig as G;
    match key {
        "custom-rendezvous-server" if !G::ID_SERVER.is_empty() => Some(G::ID_SERVER),
        "api-server" if !G::API_SERVER.is_empty() => Some(G::API_SERVER),
        "key" if !G::SERVER_KEY.is_empty() => Some(G::SERVER_KEY),
        // 空串也是有意义的答案：不自定义中继
        "relay-server" => Some(G::RELAY_SERVER),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        base64::{engine::general_purpose::STANDARD, Engine as _},
        config::Config,
        sodiumoxide::crypto::sign,
    };

    /// 这几个常量会被编进所有平台的二进制里，写错的症状是"连不上"，而且日志里看不出是配置的问题。
    /// 真实踩过一次：key 多复制了一个字符（45 位，不是 4 的倍数），`get_rs_pk()` 解析失败，
    /// 所有设备连接都报 `invalid public key from rendezvous server` / `Key 不匹配`。
    #[test]
    fn test_server_key_is_a_valid_ed25519_public_key() {
        assert_eq!(
            GlobalServerConfig::SERVER_KEY.len() % 4,
            0,
            "SERVER_KEY 长度必须是 4 的倍数（44 个字符）；现在是 {} 个字符",
            GlobalServerConfig::SERVER_KEY.len()
        );
        let bytes = STANDARD
            .decode(GlobalServerConfig::SERVER_KEY.trim())
            .expect("SERVER_KEY 必须是合法 base64，内容取 hbbs 的 id_ed25519.pub");
        assert_eq!(
            bytes.len(),
            32,
            "SERVER_KEY 解码后必须是 32 字节的 Ed25519 公钥，现在是 {} 字节",
            bytes.len()
        );
        assert!(
            sign::PublicKey::from_slice(&bytes).is_some(),
            "SERVER_KEY 必须能作为 Ed25519 公钥被解析"
        );
    }

    /// 写死的地址必须是"一个干净的地址"：不能带空格、换行或多个地址混在一起。
    #[test]
    fn test_server_addresses_are_one_clean_token_each() {
        for (name, value) in [
            ("ID_SERVER", GlobalServerConfig::ID_SERVER),
            ("API_SERVER", GlobalServerConfig::API_SERVER),
            ("RELAY_SERVER", GlobalServerConfig::RELAY_SERVER),
        ] {
            assert_eq!(value.trim(), value, "{name} 不能带首尾空格");
            assert!(
                value.split_whitespace().count() <= 1,
                "{name} 不能含空白字符"
            );
        }
        assert!(!GlobalServerConfig::ID_SERVER.is_empty(), "ID_SERVER 不能为空");
        // 这两条是本项目刻意的选择：中继留空＝用 hbbs 下发的中继；API 用自建后台的地址。
        assert!(
            GlobalServerConfig::RELAY_SERVER.is_empty(),
            "RELAY_SERVER 留空才是用 hbbs 下发的中继"
        );
        assert!(
            GlobalServerConfig::API_SERVER.starts_with("http://")
                || GlobalServerConfig::API_SERVER.starts_with("https://"),
            "API_SERVER 必须是带协议的 URL"
        );
    }

    /// 写死 = 强制：本机残留（别的客户端留下的旧 ID 服务器）一律不生效。
    #[test]
    fn test_local_stale_server_options_are_ignored() {
        let stale = Config::get_option("custom-rendezvous-server");
        Config::set_option(
            "custom-rendezvous-server".to_owned(),
            "192.0.2.99".to_owned(),
        );
        assert_eq!(
            Config::get_rendezvous_servers(),
            vec![GlobalServerConfig::ID_SERVER.to_owned()],
            "本机残留的旧 ID 服务器不能盖掉写死的值"
        );
        assert!(
            Config::get_rendezvous_server().starts_with(GlobalServerConfig::ID_SERVER),
            "单个地址的读取同样要用写死值（允许后面补端口）"
        );
        Config::set_option("custom-rendezvous-server".to_owned(), stale);
    }

    /// `forced_option` 是本机配置被忽略的唯一判据，四个 key 都要在。
    #[test]
    fn test_forced_option_covers_the_four_server_options() {
        assert_eq!(
            forced_option("custom-rendezvous-server"),
            Some(GlobalServerConfig::ID_SERVER)
        );
        assert_eq!(forced_option("api-server"), Some(GlobalServerConfig::API_SERVER));
        assert_eq!(forced_option("key"), Some(GlobalServerConfig::SERVER_KEY));
        // 空串同样要覆盖，否则本机残留的旧中继会被误用
        assert_eq!(forced_option("relay-server"), Some(""));
        // 其它配置项不受影响
        assert_eq!(forced_option("allow-websocket"), None);
        assert_eq!(forced_option("custom-image-quality"), None);
    }
}
