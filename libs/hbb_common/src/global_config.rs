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
    pub const SERVER_KEY: &'static str = "KrwP+vz6z6m5ra6CvF4ORRsi81rSe+ySA++bCfoqtQiM=";
}
