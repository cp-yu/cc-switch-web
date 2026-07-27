---
entity: element-declaration
identity: cap.runtime.web
kind: capability
parent: dom.runtime
title: Web Runtime Delivery
summary: Official single-binary delivery of the embedded SPA, APIs, authentication, and browser SQL transfer.
---

## Requirements

### Requirement: Embedded SPA Delivery

系统 SHALL 在 Web runtime 中交付嵌入式前端资源，并为 SPA 路由提供回退行为。

#### Scenario: Serving the Web UI

- **WHEN** 用户访问 Web runtime 根路径或任意前端路由
- **THEN** 系统返回嵌入的前端资源或 `index.html`
- **AND** 非 API 路由使用 SPA 回退逻辑

### Requirement: API And Port Availability

系统 SHALL 暴露 HTTP 与 WebSocket API；回环地址 MAY 在明确启用自动选端口时选择可用端口，非回环地址 SHALL 保持配置的 host/port 稳定并在端口不可用时明确失败。

#### Scenario: Starting on an occupied loopback port

- **WHEN** Web runtime 使用回环地址启动、请求端口已占用且自动选端口已启用
- **THEN** 系统选择后续可用端口启动
- **AND** 输出实际访问地址

#### Scenario: Starting on an occupied remote-access port

- **WHEN** Web runtime 使用非回环地址启动且请求端口已占用
- **THEN** 系统启动失败并明确说明端口不可用
- **AND** 不静默切换到其他端口

### Requirement: Authenticated Web SQL Transfer Surface

系统 SHALL 在 Web runtime 同源 HTTP 服务面提供 SQL 上传与下载入口，使浏览器通过与 Web UI 相同的 host/port 完成配置导入导出；当 Web 访问认证已启用时，这些入口 SHALL 受同一会话认证保护。

#### Scenario: Transferring SQL through an authenticated Web runtime

- **WHEN** Web 访问认证已启用且已认证用户从 Web UI 上传或下载 SQL 备份
- **THEN** 系统在同一 host/port 接收上传或返回下载响应
- **AND** 流程不要求服务器本机路径或桌面对话框
- **AND** 未认证请求被拒绝

### Requirement: Optional Web Access Authentication

系统 SHALL 支持通过 bcrypt 密码哈希配置启用 Web 访问认证，并使用 HttpOnly、SameSite=Strict 的限时会话 Cookie；无认证配置时 SHALL 保持本地向后兼容的未认证模式。

#### Scenario: Accessing a password-protected runtime

- **WHEN** Web runtime 检测到有效密码哈希配置
- **THEN** 系统要求登录后访问受保护界面和 SQL 传输入口
- **AND** 不存储或回传原始密码
