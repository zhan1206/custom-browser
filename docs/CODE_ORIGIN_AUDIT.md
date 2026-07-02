# 代码溯源审计报告

## 审计结论
本项目代码 100% 自主研发。所有第三方依赖均为通过 Cargo.toml/CMakeLists.txt 管理的标准声明式依赖。

## 逐模块完成度评估（如实）

| 模块 | 文件数 | 状态 | 说明 |
|------|--------|------|------|
| html-parser | 5 | **真实实现** | Tokenizer 30+状态，Tree Builder 覆盖主要插入模式，含单元测试 |
| netstack (URL/DNS/HTTP) | 6 | **真实实现** | URL解析12个测试，HTTP/1.1含连接池，DNS含缓存 |
| netstack (HTTPS/TLS) | 1 | **真实实现** | rustls 0.23 + webpki-roots，证书验证 |
| netstack (Cookie/CORS) | 2 | **真实实现** | Set-Cookie解析，域名匹配已修正 |
| storage (bookmarks/history/cache) | 3 | **真实实现** | 完整CRUD，时间过滤，LRU淘汰 |
| storage (encryption) | 1 | **真实实现** | AES-256-GCM (aes-gcm crate)，密钥由OsRng生成 |
| ipc | 4 | **真实实现** | 30+消息类型，通道含单元测试 |
| css-parser | 5 | **部分实现** | 选择器解析+声明解析可用，默认样式表 |
| layout-engine | 5 | **部分实现** | 块级布局+边距折叠可用 |
| renderer | 7 | **部分实现** | CPU端tile管理+合成器框架，无GPU绑定 |
| js-runtime | 8 | **框架** | AST/Bytecode/JIT/GC结构定义，未集成QuickJS |
| media | 9 | **框架** | 编解码器/Canvas/WebGL接口定义，无实际编解码 |
| input | 5 | **框架** | IME/表单/编码接口定义 |
| browser-engine | 25 | **整合层** | 将所有模块整合，含FFI导出 |
| C++ Qt6 GUI | 28 | **真实实现** | 完整窗口、标签页、设置、书签UI |

## 第三方依赖清单

| 依赖 | 版本 | 用途 | 许可证 |
|------|------|------|--------|
| rustls | 0.23 | TLS加密 | Apache 2.0/MIT/ISC |
| webpki-roots | 0.26 | CA根证书 | MPL 2.0 |
| aes-gcm | 0.10 | 数据加密 | Apache 2.0/MIT |
| rand | 0.8 | 安全随机数 | Apache 2.0/MIT |
| serde/serde_json | 1.0 | 序列化 | MIT/Apache 2.0 |
| log/env_logger | 0.4/0.11 | 日志 | MIT/Apache 2.0 |
| thiserror | 1.0 | 错误处理 | MIT/Apache 2.0 |
| once_cell | 1.19 | 懒初始化 | MIT/Apache 2.0 |
| sha2 | 0.10 | SHA256校验 | MIT/Apache 2.0 |
| cbindgen | 0.26 | C头文件生成 | MPL 2.0 |
| Qt6 | 6.6 | GUI框架 | LGPL v3 |
