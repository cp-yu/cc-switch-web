---
entity: element-declaration
identity: cap.proxy.control
kind: capability
parent: dom.proxy
title: Proxy Control
summary: Proxy lifecycle, configuration, status, and isolated application takeover control.
---

## Requirements

### Requirement: Proxy Lifecycle Control

系统 SHALL 支持启动和停止代理服务，并暴露当前运行状态与配置快照。

#### Scenario: Starting the proxy server

- **WHEN** 用户启动代理服务
- **THEN** 系统以当前配置启动代理任务
- **AND** 状态查询显示代理为运行中

### Requirement: Per-App Takeover Control

系统 SHALL 允许为每个受支持应用单独配置代理接管状态。

#### Scenario: Enabling takeover for one application

- **WHEN** 用户为某个应用启用代理接管
- **THEN** 系统仅更新该应用的接管状态
- **AND** 不改变其他应用的接管配置
