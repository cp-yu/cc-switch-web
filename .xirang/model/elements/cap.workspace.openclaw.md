---
entity: element-declaration
identity: cap.workspace.openclaw
kind: capability
parent: dom.workspace
title: OpenClaw Runtime
summary: OpenClaw model, agent, environment, tool, and configuration-health management.
---

## Requirements

### Requirement: OpenClaw Runtime Configuration

系统 SHALL 支持读取与更新 OpenClaw 默认模型、模型目录、Agent 默认值、环境变量和工具配置。

#### Scenario: Updating OpenClaw defaults

- **WHEN** 用户修改 OpenClaw 默认模型或 Agent 默认值
- **THEN** 系统持久化对应配置
- **AND** 后续读取返回更新后的结果

### Requirement: OpenClaw Health Inspection

系统 SHALL 支持扫描 OpenClaw 运行时配置健康状态，并暴露可定位问题的警告信息。

#### Scenario: Scanning OpenClaw health

- **WHEN** 用户打开 OpenClaw 运行时页面或主动触发健康扫描
- **THEN** 系统返回配置健康警告列表
- **AND** 保留足够信息帮助定位问题
