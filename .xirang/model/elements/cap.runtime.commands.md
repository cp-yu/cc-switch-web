---
entity: element-declaration
identity: cap.runtime.commands
kind: capability
parent: dom.runtime
title: Runtime Command Surface
summary: Host-adapted backend commands that expose shared business capabilities to the frontend.
---

## Requirements

### Requirement: Registered Backend Commands

系统 SHALL 暴露统一命名的后端命令，使前端可以通过稳定调用面访问核心功能，并以可消费形式接收结果或错误。

#### Scenario: Invoking a backend command from the UI

- **WHEN** 前端调用一个已公开的后端命令
- **THEN** 当前运行时将请求路由到对应实现
- **AND** 结果或错误通过宿主适配的传输返回

### Requirement: Cross-Domain Command Composition

系统 SHALL 允许运行时命令面组合 Providers、Assets、Proxy、Workspace 与 Settings 等域的能力。

#### Scenario: Loading a feature panel

- **WHEN** 某个功能面板初始化并需要多个后端命令
- **THEN** 运行时能够顺序或并行调用相关命令
- **AND** 保持跨域数据读取的一致入口

### Requirement: Web-Compatible Command Synchronization

系统 SHALL 独立维护 Tauri command 注册与 Web RPC 注册，并保证所有被判定为 Web-compatible 的业务命令同时存在于两侧及 Web dispatch；桌面认证流程和纯桌面 UI 操作 MAY 保持宿主专用语义。

#### Scenario: Adding a configuration management command

- **WHEN** Tauri 端新增供应商、模型、配置或数据管理命令
- **THEN** 系统评估并将 Web-compatible 命令同步到 Web RPC 清单和 dispatch
- **AND** 为宿主差异保留明确的 desktop-only 分类或 Web 兼容行为
