---
entity: element-declaration
identity: cap.settings.s3-sync
kind: capability
parent: dom.settings
title: S3 Synchronization
summary: Manifest-based configuration and skill synchronization through AWS S3 and S3-compatible storage.
---

## Requirements

### Requirement: S3 Connection And Settings

系统 SHALL 支持配置、校验和测试 AWS S3 或 S3-compatible endpoint，并在未显式修改密钥时保留已存储的 Secret Access Key。

#### Scenario: Saving and testing S3 settings

- **WHEN** 用户保存包含 bucket、region、凭据与可选 endpoint 的 S3 设置
- **THEN** 系统校验并持久化设置
- **AND** 可通过 bucket 连接测试返回明确结果
- **AND** 空白但未触碰的 secret 不覆盖已有值

### Requirement: Manifest-Based Snapshot Synchronization

系统 SHALL 以版本化 manifest 管理数据库 SQL 与 Skills 压缩包；上传 SHALL 先写 artifacts 再写 manifest，下载 SHALL 在应用前验证协议兼容性、大小限制与内容摘要。

#### Scenario: Uploading a snapshot

- **WHEN** 用户上传当前配置到 S3
- **THEN** 系统先上传数据库和 Skills artifacts
- **AND** 最后上传 manifest 作为远端快照完成标志

#### Scenario: Downloading a snapshot

- **WHEN** 用户从 S3 下载远端快照
- **THEN** 系统先读取 manifest 并验证兼容性
- **AND** 验证每个 artifact 的大小与摘要后再恢复本地数据
- **AND** 缺失、超限或不匹配的 artifact 不得污染本地状态

### Requirement: Serialized And Automatic Sync

系统 SHALL 串行执行 S3 同步操作，并可在启用自动同步时合并本地数据库变更后上传；失败状态 SHALL 被持久化且不阻止后续变更重试。

#### Scenario: Concurrent sync requests

- **WHEN** 手动或自动同步在另一同步尚未完成时触发
- **THEN** 系统等待同一全局同步锁
- **AND** 不并发修改同一远端快照

### Requirement: Remote Sync Backend Exclusivity

系统 SHALL 保证 S3 同步与 WebDAV 同步不会同时启用。

#### Scenario: Enabling S3 while WebDAV is active

- **WHEN** 用户确认启用 S3 同步且 WebDAV 当前已启用
- **THEN** 系统禁用 WebDAV 同步后启用 S3
- **AND** 仅保留一个活动远端同步后端
