# Custom Browser

> 100% 自主研发的桌面浏览器 - Rust + C++/Qt6

## 项目状态（如实）

| 模块 | 完成度 | 说明 |
|------|--------|------|
| HTML 解析器 | 🟢 70% | Tokenizer + Tree Builder + DOM，覆盖主要插入模式 |
| URL 解析 | 🟢 90% | 完整 RFC 3986，含 IPv6、规范化 |
| HTTP/1.1 网络栈 | 🟢 85% | 连接池、DNS缓存、分块传输、重定向 |
| HTTPS/TLS | 🟡 80% | rustls集成，证书验证，HSTS |
| Cookie 管理 | 🟢 85% | Set-Cookie解析、SameSite、域名匹配 |
| IPC 通信 | 🟢 80% | 30+消息类型、跨平台通道、单元测试 |
| 数据存储 | 🟡 70% | 书签/历史/缓存管理，AES-256-GCM加密 |
| CSS 解析器 | 🟡 30% | 选择器解析、声明解析、默认样式表 |
| 布局引擎 | 🟡 25% | 块级布局、边距折叠、行内布局基础 |
| JS 引擎 | 🔴 5% | AST/Bytecode框架，QuickJS FFI预留 |
| 渲染引擎 | 🟡 20% | 分块渲染+合成器框架，CPU端tile管理 |
| C++ Qt6 GUI | 🟢 75% | 完整窗口、标签页、设置、书签UI |
| 加密存储 | 🟢 90% | AES-256-GCM（aes-gcm crate） |
| 自动更新 | 🟡 60% | GitHub API检查+SHA256校验+回滚 |

> **🟢 可用  🟡 部分可用  🔴 框架/预留**

## 当前能做什么

- ✅ 解析 HTML 页面并构建 DOM 树
- ✅ 通过 HTTP/1.1 获取网页内容
- ✅ 通过 HTTPS (rustls) 访问加密网站
- ✅ 管理书签（文件夹、搜索、导入导出）
- ✅ 浏览历史（时间过滤、搜索）
- ✅ 多标签页浏览（前进/后退/缩放）
- ✅ 数据本地加密存储（AES-256-GCM）

## 当前不能做什么（已知限制）

- ❌ 执行 JavaScript（QuickJS 集成进行中）
- ❌ 渲染 CSS 样式（解析器可用，布局基础实现）
- ❌ GPU 加速渲染（CPU tile渲染可用）
- ❌ 播放音视频（框架就绪，编解码器待集成）
- ❌ WebSocket/Web Workers（API框架定义完成）

## 技术栈

| 组件 | 技术 |
|------|------|
| 核心引擎 | Rust |
| GUI 层 | C++20 + Qt6 |
| TLS 加密 | rustls + webpki-roots |
| 数据加密 | AES-256-GCM (aes-gcm crate) |
| 构建系统 | CMake + Cargo + Corrosion |

## 快速开始

### 构建
```bash
# 安装依赖: Rust 1.78+, CMake 3.28+, Qt6
cargo build --features tls    # 含HTTPS支持
cargo build                    # 仅HTTP
```

### 运行
```bash
browser --url example.com
browser --private
```

## 项目结构
```
crates/
├── browser-engine/   # 引擎整合 (25模块)
├── netstack/         # 网络栈 (HTTP/HTTPS/DNS/Cookie)
├── html-parser/      # HTML解析器
├── css-parser/       # CSS解析器
├── layout-engine/    # 布局引擎
├── renderer/         # 渲染引擎
├── js-runtime/       # JS运行时(框架)
├── storage/          # 加密存储
├── ipc/              # 进程间通信
├── media/            # 媒体(框架)
└── input/            # 输入系统(框架)
src/                  # C++ Qt6 GUI
processes/            # 3个子进程
```

## 许可证
MIT License

## 致谢
本项目参考了 WHATWG HTML5 规范、W3C CSS 规范、RFC 3986/7230/7231/8446 等标准文档，以及 Servo、Chromium 等开源浏览器的架构设计思想。所有代码均为自主实现，未复制任何第三方浏览器引擎源代码。
