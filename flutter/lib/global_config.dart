// global_config.dart 全局自定义服务配置的类
//
// 与 libs/hbb_common/src/global_config.rs 保持一致；实际生效的是 Rust 那份
// （config.rs 由它派生 RENDEZVOUS_SERVERS / RS_PUB_KEY，get_api_server_ 取 API_SERVER），
// 本文件目前没有被引用，只是给 Dart 侧留一份同值参考，改一处必须同步另一处。
class GlobalServerConfig {
  static const String ID_SERVER = '81.71.14.125';
  static const String RELAY_SERVER = '';
  static const String API_SERVER = 'http://81.71.14.125:8089';
  static const String SERVER_KEY = 'KrwP+vz6z6m5ra6CvF4ORRsi81rSe+ySA++bCfoqtQiM=';
}
