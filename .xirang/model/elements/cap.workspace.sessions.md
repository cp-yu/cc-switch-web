---
entity: element-declaration
identity: cap.workspace.sessions
kind: capability
parent: dom.workspace
title: Session Management
summary: Session browsing, message inspection, terminal access, and lifecycle cleanup.
---

## Requirements

### Requirement: Session Browsing

系统 SHALL 支持列出会话并读取指定会话的消息内容。

#### Scenario: Opening a session history

- **WHEN** 用户选择一个已存在会话
- **THEN** 系统返回该会话的元数据与消息记录
- **AND** 保持消息顺序与关联上下文

### Requirement: Session Terminal Access

系统 SHALL 支持为选定会话启动对应终端，并支持删除一个或多个会话。

#### Scenario: Launching a session terminal

- **WHEN** 用户为某个会话打开终端
- **THEN** 系统启动对应终端会话
- **AND** 终端上下文绑定到所选会话

#### Scenario: Deleting sessions

- **WHEN** 用户确认删除选定会话
- **THEN** 系统移除对应会话记录
- **AND** 后续列表不再返回已删除会话
