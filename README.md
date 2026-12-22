<p align="center">
  <a href="https://fzf54122.github.io/beacon/"><img src="https://img.shields.io/badge/Product%20page-Beacon-a6c7fa?style=flat-square" alt="Beacon product page"></a>
  <a href="https://github.com/fzf54122/beacon/actions"><img src="https://img.shields.io/github/actions/workflow/status/fzf54122/beacon/beacon-pages.yml?style=flat-square&label=Pages" alt="GitHub Pages deployment status"></a>
  <a href="https://github.com/fzf54122/beacon/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-MIT-2ea043?style=flat-square" alt="MIT license"></a>
</p>

# Beacon

**官方更新，变化有据可查。**

Beacon 是一个本地优先的 Rust 变化雷达：订阅 AI 模型、API 和开发工具的官方更新源，把新增内容、实质修订、证据摘录和影响信号放在同一条变化卡片里。

[产品页](https://fzf54122.github.io/beacon/) · [快速开始](#快速开始) · [核心能力](#核心能力) · [开发与验证](#开发与验证) · [作品集](https://fzf54122.github.io/)

## 项目定位

Beacon 不把抓取数量当成价值，也不把模型生成的结论伪装成原文事实。它优先解决一个具体问题：当你同时使用多家 AI 模型、API 和开发工具时，不必逐个打开公告站点，也能快速知道哪些官方变化值得核对。

每条变化尽量回答三个问题：

1. **发生了什么**：保留官方标题、链接、摘录和发布时间信号。
2. **为什么值得看**：用确定性规则标注类别、影响等级和建议动作；证据不足时显示待确认。
3. **依据在哪里**：保留原文证据、来源状态和内容修订历史。

## 核心能力

| 能力 | 说明 |
| --- | --- |
| 官方来源优先 | 默认使用经过验证的 RSS / Atom release feed；普通 HTML 候选源明确停用，不会假装解析成功。 |
| 变化检测 | 首次检查建立基线；后续检查去重，识别新增条目和实质内容修订。 |
| 证据化卡片 | 显示原文标题、摘录、来源链接、发布时间、分类、影响等级和建议动作。 |
| 关注对象 | 配置模型、API 或工具名称；命中后显示关联信号，不做无证据的确定性推断。 |
| 来源健康 | 保存每次运行的成功、部分成功或失败结果；单个来源失败不阻塞其他来源。 |
| 本地优先 | 订阅、变化记录、阅读状态和运行历史保存在本机 JSON 文件，不要求账号或云端服务。 |

## 快速开始

需要 Rust 1.85 或更新版本：

```bash
git clone https://github.com/fzf54122/beacon.git
cd beacon
cargo run --release --locked
```

打开 <http://127.0.0.1:8765>。

数据默认保存在 `~/.local/share/change-radar/store.json`。可以通过环境变量调整：

```bash
CHANGE_RADAR_DATA=/absolute/path/store.json cargo run --release --locked
BEACON_NO_SCHEDULER=1 cargo run --release --locked
BEACON_POLL_MINUTES=360 cargo run --release --locked
```

应用只监听 `127.0.0.1`。GitHub Pages 产品页是静态介绍页，不会运行本机服务，也不会上传或展示你的本地变化记录。

## 项目结构

```text
src/
├── domain/          变化检测、规则分类、持久化模型与不变量
├── application/     应用用例与端口
├── adapters/        来源目录、抓取、时钟和 JSON 存储适配器
├── scheduler.rs     低频本地定时检查
├── main.rs          loopback HTTP 服务与 API 组合根
└── ui/              本地浏览器界面
site/                GitHub Pages 静态产品页
docs/                发布范围与恢复说明
```

## 开发与验证

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo build --release --locked
```

## 当前边界

当前 1.0 核心包含 RSS / Atom 监测、HTTPS 限制、响应体上限、ETag、首次基线、去重、修订历史、影响评估、来源健康、单源重试、JSON 备份校验和本地 UI。

有意不包含：

- 通用 HTML 爬虫或绕过登录、验证码、付费墙；
- 云账号、遥测、远程存储或自动通知；
- 自动 LLM 摘要；
- 发行版安装包和跨平台预编译二进制；
- 原计划中的 Rattle proof。当前实现使用 Rust，这是在 Rattle 技术闸门无法运行后明确授权的替代方案。

## 许可证

MIT
