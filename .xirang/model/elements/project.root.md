---
entity: element-declaration
identity: project.root
kind: project
parent: null
title: CC Switch Fork
summary: Web-first configuration management for supported AI developer tools, officially delivered as a single-binary Web runtime with a retained Tauri compatibility and local-development path.
---

## Requirements

### Requirement: Web-First Official Delivery

系统 SHALL 将单二进制 Web runtime 作为唯一的正式 GitHub Release 交付物；保留的 Tauri 桌面端用于本地开发、功能兼容和共享逻辑复用，不作为本 fork 的主发布目标。

#### Scenario: Publishing a tagged release

- **WHEN** 项目为版本标签生成正式 Release
- **THEN** 发布流程仅产出并发布 Web runtime 资产
- **AND** 每个资产在一个可执行文件中包含后端服务与前端资源

### Requirement: Shared Runtime Architecture

系统 SHALL 让 Web runtime 与保留的桌面端复用同一业务核心，并通过各自宿主适配层暴露能力，不得把两者演化为两套独立业务系统。

#### Scenario: Adding a host-independent business capability

- **WHEN** 新增供应商、模型、配置或数据管理能力
- **THEN** 可复用业务逻辑进入共享核心边界
- **AND** Web 与桌面宿主分别注册所需调用入口

### Requirement: Release Material Scope

项目 SHALL 使发布与维护资料聚焦功能、安装、使用和交付，不引入赞助商、广告、推广链接或伙伴横幅。

#### Scenario: Synchronizing upstream release documentation

- **WHEN** 维护者合并或更新上游发布资料
- **THEN** 仅保留与本 fork 产品和发布相关的内容
- **AND** 排除赞助、广告和推广材料
