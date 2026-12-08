use super::*;

struct CwdGuard {
    previous: PathBuf,
}

impl CwdGuard {
    fn switch_to(path: &Path) -> Self {
        let previous: PathBuf = current_dir().expect("current dir");
        set_current_dir(path).expect("switch cwd");
        Self { previous }
    }
}

impl Drop for CwdGuard {
    fn drop(&mut self) {
        let _: Result<(), io::Error> = set_current_dir(&self.previous);
    }
}

fn free_local_port() -> u16 {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral");
    listener.local_addr().expect("local addr").port()
}

fn build_env_contents(
    server_port: u16,
    closed_port: u16,
    log_dir: &Path,
    pid_file: &Path,
) -> String {
    let log_dir_str: String = log_dir.to_string_lossy().to_string();
    let pid_str: String = pid_file.to_string_lossy().to_string();
    format!(
        "DB_CONNECTION_TIMEOUT_MILLIS=100\n\
DB_RETRY_INTERVAL_MILLIS=50\n\
GPT_API_URL=\n\
GPT_MODEL=\n\
MYSQL='[{{\"name\":\"mysql_default\",\"host\":\"127.0.0.1\",\"port\":{closed_port},\"database\":\"test_db\",\"username\":\"user\",\"password\":\"pass\"}}]'\n\
POSTGRESQL='[{{\"name\":\"postgres_default\",\"host\":\"127.0.0.1\",\"port\":{closed_port},\"database\":\"test_db\",\"username\":\"user\",\"password\":\"pass\"}}]'\n\
REDIS='[{{\"name\":\"redis_default\",\"host\":\"127.0.0.1\",\"port\":{closed_port},\"username\":\"\",\"password\":\"pass\"}}]'\n\
SERVER_PORT={server_port}\n\
SERVER_HOST=127.0.0.1\n\
SERVER_BUFFER=4096\n\
SERVER_LOG_SIZE=1048576\n\
SERVER_LOG_DIR={log_dir_str}\n\
SERVER_INNER_PRINT=false\n\
SERVER_INNER_LOG=false\n\
SERVER_NODELAY=true\n\
SERVER_TTI=64\n\
SERVER_PID_FILE_PATH={pid_str}\n\
SERVER_REQUEST_HTTP_READ_TIMEOUT_MS=5000\n\
SERVER_REQUEST_MAX_BODY_SIZE=65536\n"
    )
}

#[test]
fn test_bootstrap_full_lifecycle() {
    let runtime_bootstrap: RuntimeBootstrap = RuntimeBootstrap::init();
    let computed: usize = runtime_bootstrap.get_runtime().block_on(async { 40 + 2 });
    assert_eq!(computed, 42);
    let empty_dir: TempDir = TempDir::new().expect("empty temp dir");
    {
        let _guard: CwdGuard = CwdGuard::switch_to(empty_dir.path());
        let missing_res: Result<EnvBootstrap, Box<dyn Any + Send>> =
            catch_unwind(EnvBootstrap::init);
        assert!(missing_res.is_err());
    }
    let temp_dir: TempDir = TempDir::new().expect("temp dir");
    let env_rel: &str = if cfg!(debug_assertions) {
        "resources/env/dev"
    } else {
        "resources/env/release"
    };
    let env_dir: PathBuf = temp_dir.path().join(env_rel);
    create_dir_all(&env_dir).expect("create env dir");
    let log_dir: PathBuf = temp_dir.path().join("logs");
    let pid_file: PathBuf = temp_dir.path().join("server.pid");
    let server_port: u16 = free_local_port();
    let closed_port: u16 = free_local_port();
    let env_content: String = build_env_contents(server_port, closed_port, &log_dir, &pid_file);
    write(env_dir.join("server.env"), env_content).expect("write server.env");
    {
        let _guard: CwdGuard = CwdGuard::switch_to(temp_dir.path());
        let _env_boot: EnvBootstrap = EnvBootstrap::init();
        let duplicate_res: Result<EnvBootstrap, Box<dyn Any + Send>> =
            catch_unwind(EnvBootstrap::init);
        assert!(duplicate_res.is_err());
    }
    let _logger_boot: LoggerBootstrap = LoggerBootstrap::init();
    let env_cfg: &EnvConfig = EnvPlugin::get_or_init();
    assert_eq!(env_cfg.get_server_port(), server_port);
    runtime_bootstrap.get_runtime().block_on(async {
        let cfg_boot: ConfigBootstrap = ConfigBootstrap::init().await;
        assert_eq!(
            cfg_boot.get_server_config().get_address().as_str(),
            format!("127.0.0.1:{server_port}").as_str()
        );
        assert_eq!(cfg_boot.get_server_config().get_ttl(), Some(64));
        assert_eq!(cfg_boot.get_server_config().get_nodelay(), Some(true));
        assert_eq!(cfg_boot.get_request_config().get_max_body_size(), 65536);
        assert_eq!(cfg_boot.get_request_config().get_read_timeout_ms(), 5000);
        let _db_boot: DbBootstrap = DbBootstrap::init().await;
        let blocker: TcpListener =
            TcpListener::bind(format!("127.0.0.1:{server_port}")).expect("bind blocker");
        let _failed_server: ServerBootstrap = ServerBootstrap::init().await;
        drop(blocker);
        let server_task: JoinHandle<ServerBootstrap> = spawn(ServerBootstrap::init());
        let mut connected: Option<TcpStream> = None;
        for _ in 0..40 {
            if let Ok(stream) = TcpStream::connect(format!("127.0.0.1:{server_port}")).await {
                connected = Some(stream);
                break;
            }
            sleep(Duration::from_millis(25)).await;
        }
        let mut client: TcpStream = connected.expect("server accepted connection");
        client
            .write_all(b"GET /favicon.ico HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
            .await
            .expect("write request");
        let mut resp_bytes: Vec<u8> = Vec::new();
        let _n: usize = timeout(Duration::from_secs(3), client.read_to_end(&mut resp_bytes))
            .await
            .expect("read timeout")
            .expect("read response");
        let resp_text: String = String::from_utf8_lossy(&resp_bytes).to_string();
        assert!(resp_text.contains("302"), "expected 302 in {resp_text}");
        assert!(
            resp_text.contains(LOGO_IMG_URL),
            "expected logo redirect in {resp_text}"
        );
        (ShutdownPlugin::get_or_init())().await;
        let _joined: ServerBootstrap = timeout(Duration::from_secs(5), server_task)
            .await
            .expect("server shutdown timeout")
            .expect("server join");
    });
}
