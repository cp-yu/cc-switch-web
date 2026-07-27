---
entity: element-declaration
identity: cap.workspace.hermes
kind: capability
parent: dom.workspace
title: Hermes Workspace
summary: Hermes Agent and User memory management with local Dashboard access.
---

## Requirements

### Requirement: Hermes Memory Management

系统 SHALL 支持读取和原子替换 Hermes Agent Memory 与 User Profile Memory，读取各自限制，并在不破坏其他 Hermes 配置字段的情况下切换启用状态。

#### Scenario: Updating Hermes memory

- **WHEN** 用户保存 Agent 或 User memory 内容
- **THEN** 系统原子写入对应 Hermes memory 文件
- **AND** 在目录不存在时创建目录
- **AND** 不修改另一类 memory 或无关 Hermes 配置

#### Scenario: Toggling Hermes memory

- **WHEN** 用户启用或停用一种 Hermes memory
- **THEN** 系统仅更新该 memory 对应的启用字段
- **AND** 保留 memory limits 与其他配置字段

### Requirement: Hermes Dashboard Access

系统 SHALL 支持探测本机 Hermes Dashboard、在服务可达时打开请求页面，并在未运行时通过首选终端启动 `hermes dashboard`。

#### Scenario: Opening a running Dashboard

- **WHEN** 用户请求打开 Hermes Dashboard 且本机服务探测成功
- **THEN** 系统在浏览器打开对应本机地址与可选路径
- **AND** 由 Hermes 自身处理会话认证

#### Scenario: Launching an unavailable Dashboard

- **WHEN** Dashboard 探测失败且用户选择启动
- **THEN** 系统在首选终端非阻塞运行 `hermes dashboard`
- **AND** 用户可在服务就绪后重新打开 Dashboard
