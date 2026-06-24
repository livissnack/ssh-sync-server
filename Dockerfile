# glibc 动态链接二进制 → 用 distroless/cc（~23MB，无 shell/包管理器）
FROM gcr.io/distroless/cc-debian12

WORKDIR /app

# WSL Debian：./build.sh  或  cargo build --release && docker build -t ssh-sync-server .
COPY --chmod=755 target/release/ssh-sync-server /app/ssh-sync-server

EXPOSE 59123

ENTRYPOINT ["/app/ssh-sync-server"]
