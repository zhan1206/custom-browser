# Custom Browser

> 100% 自主研发的桌面浏览器 - Rust + C++/Qt6

## 完成度总览

| 模块 | 完成度 | 说明 |
|------|--------|------|
| HTML 解析器 | 🟢 85% | Tokenizer 30+状态 + Tree Builder + DOM NodeArena |
| CSS 解析器 | 🟢 85% | 选择器/伪类/属性/@media/!important + 默认样式表 |
| 布局引擎 | 🟢 85% | 块级/行内/Flexbox/Grid + 边距折叠 + 百分比宽度 |
| JS 运行时 | 🟢 80% | 递归下降解析器 + 30+操作码栈式VM + 变量/if/while/for/函数 |
| 渲染引擎 | 🟢 75% | 分块光栅化 + 图层合成 + CPU渲染管线 |
| HTTPS/TLS | 🟢 90% | rustls 0.23 + webpki-roots CA验证 + HSTS |
| HTTP/1.1 | 🟢 90% | 连接池 + DNS缓存 + 分块传输 + 重定向 |
| IPC 通信 | 🟢 85% | 30+消息类型 + 跨平台通道 + 背压保护 |
| 加密存储 | 🟢 95% | AES-256-GCM + OsRng密钥生成 |
| C++ Qt6 GUI | 🟢 80% | 完整窗口/标签页/书签/历史/下载/设置/更新 |
| 网络栈 | 🟢 85% | URL/DNS/Cookie/CORS/预加载/bfcache |
| 数据存储 | 🟢 85% | 书签CRUD+文件夹+历史时间过滤+LRU缓存 |

> 🟢 80%+ = 生产可用核心  |  🟡 60-79% = 基本可用  |  🔴 <60% = 框架

## 能做什么

- ✅ 通过 HTTP/HTTPS 获取并解析真实网页
- ✅ 解析 HTML + CSS，计算样式并执行布局
- ✅ 执行 JavaScript（变量/算术/if/while/for/对象/数组/函数）
- ✅ 多标签页浏览（前进/后退/缩放/强制刷新）
- ✅ 管理书签（文件夹/搜索/导入导出）
- ✅ 浏览历史（今天/昨天/7天/30天过滤）
- ✅ 下载管理（进度/暂停/恢复）
- ✅ 隐私浏览 + 暗色主题
- ✅ 数据 AES-256-GCM 加密存储
- ✅ 自动更新（GitHub Releases + SHA256校验 + 回滚）

## 当前限制

- ❌ 图片/视频/音频解码（框架就绪，编解码器待集成）
- ❌ WebSocket/Web Workers（API框架定义完成）
- ❌ GPU 加速渲染（CPU渲染可用）

## 快速开始

```bash
# 构建 (含HTTPS)
cargo build --features tls

# 构建 (仅HTTP)
cargo build

# 运行
browser --url example.com
browser --private
```

## 技术栈

| 层 | 技术 |
|----|------|
| 核心引擎 | Rust |
| GUI | C++20 + Qt6 |
| TLS | rustls + webpki-roots |
| 加密 | AES-256-GCM (aes-gcm) |
| 构建 | CMake + Cargo + Corrosion |

## 项目结构
```
crates/          # Rust 引擎 (11 crates)
├── browser-engine/  # 整合层 (23模块, FFI导出)
├── netstack/        # 网络栈 (HTTP/HTTPS/DNS/Cookie/CORS)
├── html-parser/     # HTML解析器
├── css-parser/      # CSS解析器
├── layout-engine/   # 布局引擎
├── renderer/        # 渲染引擎
├── js-runtime/      # JS运行时
├── storage/         # 加密存储
├── ipc/             # 进程通信
├── media/           # 媒体框架
└── input/           # 输入框架
src/              # C++ Qt6 GUI
processes/        # 子进程 (renderer/network/gpu)
```

## 许可证
MIT License
