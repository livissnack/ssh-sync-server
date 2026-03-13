# SSH-Sync Server

[![Rust Build & Release](https://github.com/你的用户名/ssh-sync-server/actions/workflows/linux-build.yml/badge.svg)](https://github.com/你的用户名/ssh-sync-server/actions)
![Platform](https://img.shields.io/badge/platform-Linux-orange)
![License](https://img.shields.io/badge/license-MIT-blue)

一个专为 SSH 客户端打造的轻量级同步后端。基于 **Rust (Axum)** 构建，集成 **WebDAV** 协议，并采用 **Argon2** 算法保障用户凭据安全。

## ✨ 功能特性

* **高性能 WebDAV**: 提供标准接口，无缝支持 SSH 终端配置、服务器列表等数据的同步。
* **金融级加密安全**:
    * **Argon2id**: 密码不以明文存储，采用目前最强的 Argon2 哈希算法，有效防御暴力破解与彩虹表攻击。
    * **防时序攻击**: 验证逻辑经过安全加固，确保攻击者无法通过响应耗时推测密码正确性。
* **运行时管理**: 支持在不重启服务的情况下，通过 API 动态安全地修改同步密码。
* **极度轻量**: 静态编译后的 Linux 二进制文件仅约 10MB，内存占用极低，适合各种云服务器或 NAS 部署。



---

## 🚀 快速开始

### 1. 编译 (Linux)

确保您的环境中已安装 Rust 编译器。

```bash
# 克隆项目
git clone [https://github.com/你的用户名/ssh-sync-server.git](https://github.com/你的用户名/ssh-sync-server.git)
cd ssh-sync-server

# 编译 Release 版本
cargo build --release

# 二进制文件路径: target/release/ssh-sync-server
```

### 2. 运行服务

```bash
./target/release/ssh-sync-server \
  -H 0.0.0.0 \
  -p 8080 \
  -u admin \
  -P "your_strong_password" \
  -d "./storage"
```

### 3. 命令行参数说明

| 参数 | 长参数 | 描述 | 默认值 |
|------|--------|------|--------|
| `-H` | `--host` | 监听地址 | `0.0.0.0` |
| `-p` | `--port` | 监听端口 | `8080` |
| `-u` | `--user` | WebDAV 用户名 | `admin` |
| `-P` | `--pass` | 初始同步密码 | `password123` |
| `-d` | `--dir` | 数据存储目录 | `./storage` |

## 🔒 安全建议

### 动态更新密码

您可以通过 POST 请求在运行期间修改密码。旧密码验证通过后，新密码将通过 Argon2 重新加盐哈希并存入内存。

```bash
curl -X POST [http://127.0.0.1:8080/api/update-pass](http://127.0.0.1:8080/api/update-pass) \
     -H "Content-Type: application/json" \
     -d '{
       "old_pass": "当前旧密码",
       "new_pass": "设置新密码"
     }'
```

## 🛠️ 部署指南

### GitHub Actions

项目已配置自动化工作流。每当您推送一个新的 Tag (如 v1.0.1)，GitHub Actions 会自动触发编译，并将适用于 Linux x64 的二进制文件上传至 Releases 页面。


### Docker 运行
推荐使用 Docker 进行容器化隔离部署：

```bash
# 构建镜像
docker build -t ssh-sync-server .

# 启动容器并持久化数据
docker run -d \
  --name ssh-sync \
  -p 8080:8080 \
  -v /opt/ssh-sync/data:/app/storage \
  ssh-sync-server \
  -u admin -P "YourSecretPassword"
```

## 📄 开源协议

本项目采用 MIT License 许可。


## 💡 建议

为了获得最佳安全性，建议在公网环境下部署时配合 Nginx、Caddy 或 Traefik 反向代理，并开启 HTTPS 强制加密传输。