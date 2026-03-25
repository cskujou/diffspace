# Diffspace

[English Version](README.md)


一个本地文本与目录差异比对工具，提供 Web 界面。

[![CI](https://github.com/diffspace/diffspace/actions/workflows/ci.yml/badge.svg)](https://github.com/diffspace/diffspace/actions/workflows/ci.yml)

## 功能特性

- **目录比对**：比较两个目录并可视化差异
- **文件比对**：查看文件间的逐行差异
- **镜像模式**：自动选择两侧对应文件
- **基准模式**：以某一空间为基准，隐藏额外文件
- **主题系统**：浅色/深色主题，7 种主题色
- **拖放支持**：拖放文件夹或文件创建空间

## 快速开始

### 环境要求

- Rust 1.75+
- Node.js 18+
- npm 9+

### 编译与运行

```bash
# 克隆仓库
git clone https://github.com/diffspace/diffspace.git
cd diffspace

# 编译项目
cargo build --release

# 运行应用
cargo run -- --port 3000
```

或使用编译好的二进制文件：

```bash
./target/release/diffspace --port 3000
```

### 前端开发

```bash
# 安装依赖
cd frontend
npm install

# 启动开发服务器
npm run dev

# 构建生产版本
npm run build
```

## 使用方法

### 命令行

```bash
# 启动 GUI，手动选择空间
diffspace

# 启动并指定一个目录作为 Space A
diffspace /path/to/dir1

# 启动并指定两个目录，自动比对
diffspace /path/to/dir1 /path/to/dir2

# 启动并指定文件
diffspace file1.txt file2.txt
```

### Web 界面

1. 在浏览器中打开 `http://127.0.0.1:3000`
2. 拖放文件夹或文件创建空间
3. 从两侧面板选择 Space A 和 Space B
4. 点击"对比"或使用自动对比
5. 浏览目录树并查看文件差异

### 主题与模式

- **浅色/深色主题**：点击标题栏中的主题按钮切换
- **主题色**：点击颜色按钮更换主题色（灰、白、粉、蓝、绿、黄、紫）
- **镜像模式**：开关自动选择对应文件
- **基准模式**：选择 A 或 B 作为基准，隐藏额外项

## 项目结构

```
diffspace/
├── src/                    # Rust 后端
│   ├── main.rs            # 入口
│   ├── server.rs          # HTTP 服务器
│   ├── space.rs           # 空间管理
│   ├── scanner.rs         # 目录扫描
│   ├── comparator.rs      # 目录比对
│   ├── diff.rs            # 文本差异算法
│   ├── file_reader.rs     # 文件内容读取
│   └── logger.rs           # 结构化日志
├── frontend/              # React 前端
│   ├── src/
│   │   ├── components/    # React 组件
│   │   ├── store.ts       # Zustand 状态管理
│   │   └── index.css      # 样式
├── scripts/               # 代码质量脚本
├── .github/workflows/     # CI 配置
└── LICENSE                # MIT 许可证
```

## 技术栈

- **后端**：Rust + Axum + tokio + similar
- **前端**：React 18 + TypeScript + Zustand + Vite
- **样式**：CSS Variables

## 代码质量

```bash
# 一键检查所有代码
bash scripts/check.sh

# 格式化代码
bash scripts/format.sh

# 单独检查
bash scripts/check-rust-fmt.sh
bash scripts/check-rust-clippy.sh
bash scripts/check-frontend-ts.sh
bash scripts/check-frontend-lint.sh
```

## 许可证

MIT 许可证 - 详见 [LICENSE](LICENSE)。
