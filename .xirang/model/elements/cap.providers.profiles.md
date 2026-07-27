---
entity: element-declaration
identity: cap.providers.profiles
kind: capability
parent: dom.providers
title: Provider Profiles
summary: Shared project profiles that snapshot and apply scoped provider and associated asset state.
---

## Requirements

### Requirement: Managed Profile Catalog

系统 SHALL 维护跨受支持应用作用域共享的 Profile 实体，并支持列出、创建、重命名和删除；各作用域的当前 Profile 指针 SHALL 独立维护。

#### Scenario: Creating a profile from one scope

- **WHEN** 用户在受支持的应用作用域中创建 Profile
- **THEN** 系统创建共享 Profile 实体并保存该作用域的当前状态
- **AND** 不为其他作用域伪造快照或改变其当前 Profile 指针

### Requirement: Scoped Configuration Snapshots

系统 SHALL 以应用作用域分别快照活动供应商、已启用 MCP、Skills 与 Prompt，并严格区分“该作用域从未捕获”与“捕获结果为空”。

#### Scenario: Applying an uncaptured scope

- **WHEN** 用户尝试在尚未被某 Profile 捕获的作用域应用该 Profile
- **THEN** 系统不清空该作用域当前配置
- **AND** 保持其他已捕获作用域的快照不变

### Requirement: Profile Application

系统 SHALL 在切换 Profile 前保存当前 Profile 的同作用域状态，再仅对目标作用域应用目标快照；单项失败 SHALL 作为 warning 汇总并继续其他项，不执行整体回滚。

#### Scenario: Switching between profiles

- **WHEN** 用户在一个作用域从当前 Profile 切换到目标 Profile
- **THEN** 系统先重拍当前 Profile 的该作用域快照
- **AND** 使用受管 Provider、MCP、Skills 与 Prompt 操作应用目标状态
- **AND** 返回所有未能应用的项目而不撤销已成功项目

### Requirement: Clear Active Profile Marker

系统 SHALL 允许清除某一作用域的当前 Profile 标记而不修改该作用域的任何生效配置。

#### Scenario: Leaving profile mode

- **WHEN** 用户选择不在当前作用域使用 Profile
- **THEN** 系统仅清除该作用域的当前 Profile 标识
- **AND** 保留现有供应商和资产配置
