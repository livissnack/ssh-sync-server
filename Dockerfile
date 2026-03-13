# 使用最轻量的 Alpine Linux 作为运行环境
FROM alpine:latest

# 设置工作目录
WORKDIR /app

# 1. 安装运行必要的依赖
# libgcc 和 libstdc++ 是 Rust 二进制文件在某些 Linux 环境下需要的库
# ca-certificates 用于支持 HTTPS 请求
RUN apk add --no-cache ca-certificates libgcc libstdc++

# 2. 下载指定的二进制文件
# 使用 v0.1.1 版本的直接链接
ADD https://github.com/livissnack/ssh-sync-server/releases/download/v0.1.1/ssh-sync-server-linux-x64 /app/ssh-sync-server

# 3. 赋予执行权限
RUN chmod +x /app/ssh-sync-server && mkdir -p /app/storage

# 4. 暴露 WebDAV 默认端口
EXPOSE 59120

# 5. 定义启动命令
# 默认开启主机 0.0.0.0 确保容器外可以访问
ENTRYPOINT ["/app/ssh-sync-server"]

# 默认参数，可以在 docker run 时被覆盖
CMD ["-H", "0.0.0.0", "-p", "59120", "-d", "/app/storage", "-u", "admin", "-P", "password123"]