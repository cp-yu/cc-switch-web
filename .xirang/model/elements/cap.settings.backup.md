---
entity: element-declaration
identity: cap.settings.backup
kind: capability
parent: dom.settings
title: Settings Backup
summary: SQL configuration transfer and managed database backup lifecycle across runtime hosts.
---

## Requirements

### Requirement: Config Import Export

系统 SHALL 支持通过桌面本机路径和 Web 浏览器上传下载两类自然交互完成同一格式的 SQL 配置备份与恢复。

#### Scenario: Exporting configuration to a desktop path

- **WHEN** 桌面端用户导出当前配置
- **THEN** 系统生成 SQL 导出文件并写入用户选择的本机路径
- **AND** 返回导出结果与文件位置

#### Scenario: Exporting configuration from the Web runtime

- **WHEN** 已认证 Web 用户导出当前配置
- **THEN** 系统通过同源 Web 服务返回与桌面格式一致的 SQL 文件
- **AND** 流程不要求服务器本机路径或桌面保存对话框

#### Scenario: Importing a configuration backup

- **WHEN** 用户通过桌面路径或 Web 上传提交 SQL 备份
- **THEN** 系统仅接受由 CC Switch 导出的 SQL 备份
- **AND** 在导入前创建安全备份
- **AND** 在导入后刷新后续配置读取状态

### Requirement: Database Backup Lifecycle

系统 SHALL 支持创建、列出、重命名、删除和恢复数据库备份。

#### Scenario: Restoring from a backup

- **WHEN** 用户选择已有备份进行恢复
- **THEN** 系统执行恢复流程
- **AND** 后续配置读取基于恢复后的数据状态
