mod database;
mod env;
mod logger;
mod mysql;
mod postgresql;
mod process;
mod redis;
mod shutdown;

use super::{
    common::*, database::*, env::*, logger::*, mysql::*, postgresql::*, process::*, redis::*,
    shutdown::*, *,
};

use std::{
    any::Any,
    collections::HashSet,
    env::{args, current_dir, current_exe, remove_var, set_current_dir, set_var, var},
    fs::{create_dir_all, read_dir, read_to_string, write},
    io::{self, BufRead, Read, Write},
    net::{self, SocketAddr},
    panic::catch_unwind,
    path::{Path, PathBuf},
    process::{Command, Output},
    str::FromStr,
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::Duration,
};

use ::redis::Connection;
use hyperlane::tokio::{
    sync::{self, RwLock, RwLockReadGuard, RwLockWriteGuard},
    time::sleep,
};
use log::{Level, LevelFilter, Log, Metadata, Record, set_max_level};
use tempfile::TempDir;

static ENV_LOADED: AtomicBool = AtomicBool::new(false);
static LOGGER_INIT_LOCK: Mutex<()> = Mutex::new(());
static LOGGER_INITIALIZED: AtomicBool = AtomicBool::new(false);
static ENV_ASYNC_LOCK: OnceLock<sync::RwLock<()>> = OnceLock::new();
static REDIS_LIVE_LISTENER: OnceLock<Mutex<Option<net::TcpListener>>> = OnceLock::new();
static REDIS_AUTH_LISTENER: OnceLock<Mutex<Option<net::TcpListener>>> = OnceLock::new();
static REDIS_HANG_LISTENER: OnceLock<Mutex<Option<net::TcpListener>>> = OnceLock::new();

fn env_async_lock() -> &'static sync::RwLock<()> {
    ENV_ASYNC_LOCK.get_or_init(|| sync::RwLock::new(()))
}

fn free_closed_port() -> u16 {
    let listener: net::TcpListener = net::TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.local_addr().expect("addr").port()
}

fn ensure_global_env_loaded() {
    if ENV_LOADED.load(Ordering::SeqCst) {
        return;
    }
    let temp: TempDir = TempDir::new().expect("temp dir");
    let env_rel: &str = if cfg!(debug_assertions) {
        "resources/env/dev"
    } else {
        "resources/env/release"
    };
    let env_dir: PathBuf = temp.path().join(env_rel);
    create_dir_all(&env_dir).expect("create env dir");
    let closed_port: u16 = free_closed_port();
    let live_listener: net::TcpListener = net::TcpListener::bind("127.0.0.1:0").expect("bind live");
    let live_port: u16 = live_listener.local_addr().expect("live addr").port();
    let auth_listener: net::TcpListener = net::TcpListener::bind("127.0.0.1:0").expect("bind auth");
    let auth_port: u16 = auth_listener.local_addr().expect("auth addr").port();
    let hang_listener: net::TcpListener = net::TcpListener::bind("127.0.0.1:0").expect("bind hang");
    let hang_port: u16 = hang_listener.local_addr().expect("hang addr").port();
    let _: Result<(), Mutex<Option<net::TcpListener>>> =
        REDIS_LIVE_LISTENER.set(Mutex::new(Some(live_listener)));
    let _: Result<(), Mutex<Option<net::TcpListener>>> =
        REDIS_AUTH_LISTENER.set(Mutex::new(Some(auth_listener)));
    let _: Result<(), Mutex<Option<net::TcpListener>>> =
        REDIS_HANG_LISTENER.set(Mutex::new(Some(hang_listener)));
    let gpt_url: &str = "api.example.com";
    let env_text: String = format!(
        "DB_CONNECTION_TIMEOUT_MILLIS=200\n\
DB_RETRY_INTERVAL_MILLIS=50\n\
GPT_API_URL={gpt_url}\n\
GPT_MODEL=gpt-test\n\
MYSQL='[{{\"name\":\"mysql_default\",\"host\":\"127.0.0.1\",\"port\":{closed_port},\"database\":\"app_mysql\",\"username\":\"u1\",\"password\":\"p1\"}}]'\n\
POSTGRESQL='[{{\"name\":\"postgres_default\",\"host\":\"127.0.0.1\",\"port\":{closed_port},\"database\":\"app_pg\",\"username\":\"u2\",\"password\":\"p2\"}}]'\n\
REDIS='[{{\"name\":\"redis_default\",\"host\":\"127.0.0.1\",\"port\":{closed_port},\"username\":\"\",\"password\":\"p3\"}},{{\"name\":\"redis_live\",\"host\":\"127.0.0.1\",\"port\":{live_port},\"username\":\"\",\"password\":\"p3\"}},{{\"name\":\"redis_auth\",\"host\":\"127.0.0.1\",\"port\":{auth_port},\"username\":\"\",\"password\":\"p3\"}},{{\"name\":\"redis_hang\",\"host\":\"127.0.0.1\",\"port\":{hang_port},\"username\":\"\",\"password\":\"p3\"}},{{\"name\":\"redis_bad_url\",\"host\":\"bad host name\",\"port\":6379,\"username\":\"\",\"password\":\"p3\"}}]'\n\
SERVER_PORT=8080\n\
SERVER_HOST=127.0.0.1\n\
SERVER_BUFFER=8192\n\
SERVER_LOG_SIZE=1024\n\
SERVER_LOG_DIR=./tmp_logs\n\
SERVER_INNER_PRINT=true\n\
SERVER_INNER_LOG=false\n\
SERVER_NODELAY=true\n\
SERVER_TTI=120\n\
SERVER_PID_FILE_PATH=./tmp.pid\n\
SERVER_REQUEST_HTTP_READ_TIMEOUT_MS=5000\n\
SERVER_REQUEST_MAX_BODY_SIZE=65536\n"
    );
    write(env_dir.join("server.env"), env_text).expect("write server.env");
    let prev_cwd: PathBuf = current_dir().expect("cwd");
    set_current_dir(temp.path()).expect("set cwd");
    let res: Result<(), String> = EnvPlugin::try_load_config();
    let _: Result<(), io::Error> = set_current_dir(&prev_cwd);
    if !ENV_LOADED.swap(true, Ordering::SeqCst) {
        assert!(res.is_ok(), "initial global env load failed: {res:?}");
    }
    unsafe {
        set_var(ENV_KEY_DB_CONNECTION_TIMEOUT_MILLIS, "200");
        set_var(ENV_KEY_DB_RETRY_INTERVAL_MILLIS, "50");
    }
}

async fn read_env_guard() -> RwLockReadGuard<'static, ()> {
    if !ENV_LOADED.load(Ordering::SeqCst) {
        let _write: RwLockWriteGuard<'_, ()> = env_async_lock().write().await;
        ensure_global_env_loaded();
    }
    env_async_lock().read().await
}
