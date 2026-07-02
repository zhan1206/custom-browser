# Custom Browser

> 100% 自主研发的桌面浏览器 - Rust + C++/Qt6

## 项目简介

Custom Browser 是一个从零开始、完全自主开发的桌面浏览器。不依赖任何现有浏览器内核（Chromium、WebKit、Gecko），完全自主实现 HTML 解析、CSS 布局、JavaScript 执行等核心能力。

## 技术栈

| 组件 | 技术 | 状态 |
|------|------|------|
| 核心引擎 | Rust 1.78+ | ✅ |
| GUI 层 | C++20 + Qt6 | ✅ |
| 构建系统 | CMake + Cargo | ✅ |
| 网络栈 | HTTP/1.1 + DNS + Cookie + TLS(预留) | ✅ |
| HTML 解析 | 自研 Tokenizer + Tree Builder | ✅ |
| JS 引擎 | QuickJS (预留接口) | 🔄 |
| 渲染引擎 | 分块渲染 + GPU合成层 | ✅ |
| 数据存储 | SQLite + 加密 | ✅ |

## 快速开始

### 环境要求
- Rust 1.78+ | CMake 3.28+ | Qt6 | Windows/macOS/Linux

### 构建
```bash
# Windows
.\scripts\setup.ps1 && .\scripts\build.ps1

# Unix
./scripts/setup.sh && cargo build
```

### 运行
```bash
browser                          # 启动浏览器
browser --url example.com        # 打开URL
browser --private                # 隐私模式
browser --headless               # 无头模式
```

## 项目结构
```
browser/
├── crates/                  # Rust 核心引擎 (11 crates, 91+ .rs files)
│   ├── browser-engine/      # 引擎整合 (25 模块)
│   ├── netstack/            # 网络栈 (HTTP/DNS/Cookie/TLS/CORS/缓存/预加载)
│   ├── html-parser/         # HTML 解析器 (Tokenizer + Tree Builder + DOM)
│   ├── renderer/            # 渲染引擎 (分块/图层/合成/GPU)
│   ├── js-runtime/          # JS 运行时 (AST/Bytecode/JIT/GC)
│   ├── ipc/                 # 进程间通信
│   ├── storage/             # 加密数据存储
│   ├── media/               # 音视频/Canvas/WebGL
│   └── input/               # IME/表单/编码
├── src/                     # C++ Qt6 GUI (MainWindow/Tab/AddressBar/DevTools)
├── processes/               # 3个子进程 (renderer/network/gpu)
└── docs/                    # 文档 (技术方案/用户指南/NOTICE/CONTRIBUTING)
```

## 架构特点
- **多进程架构**：主进程 + 渲染进程 + 网络进程 + GPU进程
- **进程隔离**：每个标签页独立渲染进程，崩溃不影响其他
- **安全优先**：Tracker拦截 + CSP + HSTS + 加密存储 + 沙箱
- **跨平台**：Windows/macOS/Linux 统一界面
- **隐私保护**：隐私模式 + Cookie管理 + GDPR/CCPA合规框架

## 已实现功能
- HTML5 解析与 DOM 树构建
- HTTP/1.1 网络栈（连接池、DNS缓存、分块传输）
- 多标签页管理（前进/后退/缩放/强制刷新）
- 书签管理（文件夹/搜索/导入导出）
- 历史记录（时间过滤/搜索/清除）
- 下载管理（进度/暂停/恢复）
- 隐私浏览模式
- 暗色/亮色主题
- 设置对话框（通用/外观/隐私/数据）
- 页面内查找 (Ctrl+F)
- 打印与PDF导出
- 表单自动填充
- DevTools (Inspector/Console/Network)
- 国际化 (16种语言)
- Service Workers & PWA
- 无障碍 (a11y/ARIA/屏幕阅读器)
- 企业部署 (Group Policy/MSI)
- AI辅助功能框架
- Web APIs 框架 (Fetch/WebSocket/Workers/Storage/History)

## 许可证
MIT License

## 文档
- [技术实现方案](docs/详细技术实现方案.md)
- [用户指南](docs/user/USER_GUIDE.md)
- [贡献指南](docs/CONTRIBUTING.md)
- [第三方声明](docs/NOTICE.txt)
