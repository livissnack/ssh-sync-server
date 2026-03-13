use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, StatusCode},
    response::IntoResponse,
    routing::{any, post},
    Json, Router,
};
use clap::Parser;
use dav_server::{localfs::LocalFs, DavHandler};
use std::sync::Arc;
use tokio::sync::RwLock;

// 引入 Argon2 安全库
use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use rand_core::OsRng;

#[derive(Parser, Debug)]
#[command(author, version, about = "安全强化版 SSH Sync WebDAV Server")]
struct Args {
    /// 监听地址 (修改缩写为大写 H，避免与 help 的小写 h 冲突)
    #[arg(short = 'H', long, default_value = "0.0.0.0")]
    host: String,

    /// 监听端口
    #[arg(short, long, default_value_t = 8080)]
    port: u16,

    /// WebDAV 用户名
    #[arg(short, long, default_value = "admin")]
    user: String,

    /// 初始密码 (修改缩写为大写 P，避免与 port 的小写 p 冲突)
    #[arg(short = 'P', long, default_value = "password123")]
    pass: String,

    /// 数据存储目录
    #[arg(short, long, default_value = "./storage")]
    dir: String,
}

// --- 2. 全局状态结构 ---
struct AppServerState {
    username: String,
    // 内存中仅保存 Argon2 的哈希字符串
    password_hash: Arc<RwLock<String>>,
    dav_handler: DavHandler,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    // 确保存储目录存在
    std::fs::create_dir_all(&args.dir).expect("无法创建存储目录");

    // 初始密码哈希化
    let initial_hash = hash_password(&args.pass);

    // 初始化 WebDAV 处理器
    let dav_handler = DavHandler::builder()
        .filesystem(LocalFs::new(&args.dir, false, false, false))
        .locksystem(dav_server::memls::MemLs::new())
        .build_handler();

    let shared_state = Arc::new(AppServerState {
        username: args.user.clone(),
        password_hash: Arc::new(RwLock::new(initial_hash)),
        dav_handler,
    });

    // 定义路由
    let app = Router::new()
        // API 接口：支持在运行中修改密码
        .route("/api/update-pass", post(update_password_handler))
        // WebDAV 核心处理：匹配所有路径
        .route("/*path", any(dav_handler_proxy))
        .with_state(shared_state);

    let addr_str = format!("{}:{}", args.host, args.port);
    println!("--------------------------------------------------");
    println!("🚀 SSH-Sync Server 已启动");
    println!("📡 地址: http://{}", addr_str);
    println!("👤 用户: {}", args.user);
    println!("📁 目录: {}", args.dir);
    println!("🛡️  安全: 内存密码已通过 Argon2 脱敏");
    println!("--------------------------------------------------");

    let listener = tokio::net::TcpListener::bind(&addr_str).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

// --- 3. 安全工具函数 ---

/// 使用 Argon2 算法对明文密码进行加盐哈希
fn hash_password(password: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    argon2
        .hash_password(password.as_bytes(), &salt)
        .expect("密码哈希计算失败")
        .to_string()
}

// --- 4. 请求处理器 ---

/// WebDAV 代理处理器：执行 Basic Auth 验证并转发请求给 DavHandler
async fn dav_handler_proxy(
    State(state): State<Arc<AppServerState>>,
    req: Request<Body>,
) -> impl IntoResponse {
    let auth_header = req.headers().get(header::AUTHORIZATION);

    let authenticated = if let Some(auth_val) = auth_header.and_then(|h| h.to_str().ok()) {
        if let Some(base64_data) = auth_val.strip_prefix("Basic ") {
            if let Ok(decoded) = base64::Engine::decode(&base64::prelude::BASE64_STANDARD, base64_data) {
                if let Ok(auth_str) = String::from_utf8(decoded) {
                    if let Some((input_user, input_pass)) = auth_str.split_once(':') {
                        let hash_str = state.password_hash.read().await;
                        let parsed_hash = PasswordHash::new(&hash_str).expect("内存哈希损坏");

                        // 执行 Argon2 验证（防时序攻击）
                        input_user == state.username
                            && Argon2::default()
                                .verify_password(input_pass.as_bytes(), &parsed_hash)
                                .is_ok()
                    } else { false }
                } else { false }
            } else { false }
        } else { false }
    } else { false };

    if !authenticated {
        let mut res = (StatusCode::UNAUTHORIZED, "Unauthorized").into_response();
        res.headers_mut().insert(
            header::WWW_AUTHENTICATE,
            header::HeaderValue::from_static("Basic realm=\"ssh-sync-storage\""),
        );
        return res;
    }

    // 验证通过，交给 DavHandler 处理 WebDAV 协议
    state.dav_handler.handle(req).await.into_response()
}

/// 修改密码 API 处理器
#[derive(serde::Deserialize)]
struct UpdatePassPayload {
    old_pass: String,
    new_pass: String,
}

async fn update_password_handler(
    State(state): State<Arc<AppServerState>>,
    Json(payload): Json<UpdatePassPayload>,
) -> impl IntoResponse {
    let mut current_hash_str = state.password_hash.write().await;
    let parsed_hash = PasswordHash::new(&current_hash_str).unwrap();

    // 1. 验证旧密码
    if Argon2::default()
        .verify_password(payload.old_pass.as_bytes(), &parsed_hash)
        .is_err()
    {
        return (StatusCode::FORBIDDEN, "旧密码错误，修改被拒绝").into_response();
    }

    // 2. 更新为新密码的哈希
    *current_hash_str = hash_password(&payload.new_pass);
    println!("🔐 密码已于运行时通过 API 成功更新");
    (StatusCode::OK, "密码修改成功").into_response()
}