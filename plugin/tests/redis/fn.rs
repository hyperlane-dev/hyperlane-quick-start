use super::*;

#[derive(Clone, Copy)]
enum MockRedisMode {
    HealthyFresh,
    HealthyExisting,
    BadPong,
    PingError,
    InfoError,
    ExistsError,
    SetErrorFirst,
    SetErrorSecond,
    AuthError,
    GenericAuthError,
    Hang,
}

struct MockRedisServer {
    port: u16,
    stop: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Drop for MockRedisServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        let _: Result<net::TcpStream, io::Error> =
            net::TcpStream::connect(("127.0.0.1", self.port));
        if let Some(handle) = self.handle.take() {
            let _: Result<(), Box<dyn Any + Send>> = handle.join();
        }
    }
}

fn read_resp_command(reader: &mut io::BufReader<net::TcpStream>) -> Option<Vec<String>> {
    let mut header: String = String::new();
    let n: usize = reader.read_line(&mut header).ok()?;
    if n == 0 {
        return None;
    }
    let trimmed: &str = header.trim();
    if let Some(count_str) = trimmed.strip_prefix('*') {
        let count: usize = count_str.parse::<usize>().ok()?;
        let mut parts: Vec<String> = Vec::with_capacity(count);
        for _ in 0..count {
            let mut len_line: String = String::new();
            let read_len: usize = reader.read_line(&mut len_line).ok()?;
            if read_len == 0 {
                return None;
            }
            let bulk_len: usize = len_line.trim().strip_prefix('$')?.parse::<usize>().ok()?;
            let mut buf: Vec<u8> = vec![0u8; bulk_len + 2];
            reader.read_exact(&mut buf).ok()?;
            parts.push(String::from_utf8_lossy(&buf[..bulk_len]).to_string());
        }
        Some(parts)
    } else {
        Some(
            trimmed
                .split_whitespace()
                .map(|part: &str| part.to_string())
                .collect(),
        )
    }
}

fn handle_mock_redis_client(socket: net::TcpStream, mode: MockRedisMode) {
    let _: Result<(), io::Error> = socket.set_read_timeout(Some(Duration::from_millis(500)));
    if matches!(mode, MockRedisMode::Hang) {
        thread::sleep(Duration::from_millis(350));
        return;
    }
    let mut reader: io::BufReader<net::TcpStream> = io::BufReader::new(socket);
    let mut set_count: usize = 0;
    while let Some(cmd) = read_resp_command(&mut reader) {
        if cmd.is_empty() {
            continue;
        }
        let op: String = cmd[0].to_ascii_uppercase();
        let reply: Vec<u8> = match op.as_str() {
            "AUTH" => match mode {
                MockRedisMode::AuthError => b"-NOAUTH authentication failed\r\n".to_vec(),
                MockRedisMode::GenericAuthError => b"-ERR generic auth error\r\n".to_vec(),
                _ => b"+OK\r\n".to_vec(),
            },
            "PING" => match mode {
                MockRedisMode::BadPong => b"+NOT_PONG\r\n".to_vec(),
                MockRedisMode::PingError => b"-ERR ping failed\r\n".to_vec(),
                MockRedisMode::AuthError => b"-NOAUTH authentication failed\r\n".to_vec(),
                _ => b"+PONG\r\n".to_vec(),
            },
            "INFO" => match mode {
                MockRedisMode::InfoError => b"-ERR info failed\r\n".to_vec(),
                _ => {
                    let payload: &str = "redis_version:7.2.0\r\n";
                    format!("${}\r\n{payload}\r\n", payload.len()).into_bytes()
                }
            },
            "EXISTS" => match mode {
                MockRedisMode::ExistsError => b"-ERR exists failed\r\n".to_vec(),
                MockRedisMode::HealthyExisting => b":1\r\n".to_vec(),
                _ => b":0\r\n".to_vec(),
            },
            "SET" => {
                set_count += 1;
                match mode {
                    MockRedisMode::SetErrorFirst if set_count == 1 => {
                        b"-ERR set1 failed\r\n".to_vec()
                    }
                    MockRedisMode::SetErrorSecond if set_count == 2 => {
                        b"-ERR set2 failed\r\n".to_vec()
                    }
                    _ => b"+OK\r\n".to_vec(),
                }
            }
            _ => b"+OK\r\n".to_vec(),
        };
        if reader.get_mut().write_all(&reply).is_err() {
            break;
        }
    }
}

fn spawn_mock_redis_on(listener: net::TcpListener, mode: MockRedisMode) -> MockRedisServer {
    let port: u16 = listener.local_addr().expect("addr").port();
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let stop_flag: Arc<AtomicBool> = stop.clone();
    let handle: thread::JoinHandle<()> = thread::spawn(move || {
        let mut children: Vec<thread::JoinHandle<()>> = Vec::new();
        while !stop_flag.load(Ordering::SeqCst) {
            let accepted: Result<(net::TcpStream, SocketAddr), io::Error> = listener.accept();
            if stop_flag.load(Ordering::SeqCst) {
                break;
            }
            if let Ok((socket, _)) = accepted {
                children.push(thread::spawn(move || {
                    handle_mock_redis_client(socket, mode);
                }));
            }
        }
        for child in children {
            let _: Result<(), Box<dyn Any + Send>> = child.join();
        }
    });
    MockRedisServer {
        port,
        stop,
        handle: Some(handle),
    }
}

fn spawn_mock_redis(mode: MockRedisMode) -> MockRedisServer {
    let listener: net::TcpListener = net::TcpListener::bind("127.0.0.1:0").expect("bind");
    spawn_mock_redis_on(listener, mode)
}

fn redis_instance(name: &str, port: u16, password: &str) -> RedisInstanceConfig {
    let mut cfg: RedisInstanceConfig = RedisInstanceConfig::default();
    cfg.set_name(name.to_string())
        .set_host(String::from("127.0.0.1"))
        .set_port(usize::from(port))
        .set_username(String::new())
        .set_password(password.to_string());
    cfg
}

#[tokio::test]
async fn test_redis_plugin_basics_and_healthy_auto_creation() {
    let _guard: RwLockReadGuard<'_, ()> = read_env_guard().await;
    assert_eq!(RedisPlugin::plugin_type(), PluginType::Redis);
    let _cache_ref: &'static RwLock<RedisConnectionMap> = RedisPlugin::get_or_init();
    let _default_ac: RedisAutoCreation = RedisAutoCreation::default();
    let fresh_server: MockRedisServer = spawn_mock_redis(MockRedisMode::HealthyFresh);
    let fresh_cfg: RedisInstanceConfig = redis_instance("redis_fresh", fresh_server.port, "secret");
    let fresh_res: AutoCreationResult =
        RedisPlugin::perform_auto_creation(&fresh_cfg, Some(DatabaseSchema::default()))
            .await
            .expect("fresh redis auto creation");
    assert!(!fresh_res.get_database_created());
    assert_eq!(fresh_res.get_tables_created().len(), 2);
    assert!(!fresh_res.has_errors());
    let creator: RedisAutoCreation = RedisAutoCreation::new(fresh_cfg.clone());
    assert!(creator.init_data().await.is_ok());
    let existing_server: MockRedisServer = spawn_mock_redis(MockRedisMode::HealthyExisting);
    let existing_cfg: RedisInstanceConfig =
        redis_instance("redis_existing", existing_server.port, "secret");
    let existing_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&existing_cfg, None)
        .await
        .expect("existing redis auto creation");
    assert!(existing_res.get_tables_created().is_empty());
    assert!(!existing_res.has_errors());
}

#[tokio::test]
async fn test_redis_auto_creation_error_and_timeout_branches() {
    let _guard: RwLockReadGuard<'_, ()> = read_env_guard().await;
    let closed_port: u16 = free_closed_port();
    let closed_cfg: RedisInstanceConfig = redis_instance("redis_closed", closed_port, "secret");
    let closed_err: AutoCreationError = RedisPlugin::perform_auto_creation(&closed_cfg, None)
        .await
        .expect_err("closed port fails");
    assert!(matches!(closed_err, AutoCreationError::ConnectionFailed(_)));
    let bad_pong: MockRedisServer = spawn_mock_redis(MockRedisMode::BadPong);
    let bad_pong_cfg: RedisInstanceConfig = redis_instance("redis_pong", bad_pong.port, "secret");
    assert!(
        RedisPlugin::perform_auto_creation(&bad_pong_cfg, None)
            .await
            .is_err()
    );
    let ping_err: MockRedisServer = spawn_mock_redis(MockRedisMode::PingError);
    let ping_err_cfg: RedisInstanceConfig = redis_instance("redis_ping", ping_err.port, "secret");
    assert!(
        RedisPlugin::perform_auto_creation(&ping_err_cfg, None)
            .await
            .is_err()
    );
    let auth_err: MockRedisServer = spawn_mock_redis(MockRedisMode::AuthError);
    let auth_cfg: RedisInstanceConfig = redis_instance("redis_auth", auth_err.port, "secret");
    let auth_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&auth_cfg, None)
        .await
        .expect("auth error continues with recorded errors");
    assert!(auth_res.has_errors());
    let gen_auth_err: MockRedisServer = spawn_mock_redis(MockRedisMode::GenericAuthError);
    let gen_auth_cfg: RedisInstanceConfig =
        redis_instance("redis_gen_auth", gen_auth_err.port, "secret");
    let gen_auth_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&gen_auth_cfg, None)
        .await
        .expect("generic auth error continues");
    assert!(gen_auth_res.has_errors());
    let info_err: MockRedisServer = spawn_mock_redis(MockRedisMode::InfoError);
    let info_cfg: RedisInstanceConfig = redis_instance("redis_info", info_err.port, "secret");
    let info_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&info_cfg, None)
        .await
        .expect("info error continues");
    assert!(info_res.has_errors());
    let exists_err: MockRedisServer = spawn_mock_redis(MockRedisMode::ExistsError);
    let exists_cfg: RedisInstanceConfig = redis_instance("redis_exists", exists_err.port, "secret");
    let exists_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&exists_cfg, None)
        .await
        .expect("exists error continues");
    assert!(exists_res.has_errors());
    let set1_err: MockRedisServer = spawn_mock_redis(MockRedisMode::SetErrorFirst);
    let set1_cfg: RedisInstanceConfig = redis_instance("redis_set1", set1_err.port, "secret");
    let set1_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&set1_cfg, None)
        .await
        .expect("set1 error continues");
    assert!(set1_res.has_errors());
    let set2_err: MockRedisServer = spawn_mock_redis(MockRedisMode::SetErrorSecond);
    let set2_cfg: RedisInstanceConfig = redis_instance("redis_set2", set2_err.port, "secret");
    let set2_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&set2_cfg, None)
        .await
        .expect("set2 error continues");
    assert!(set2_res.has_errors());
    let hang_server: MockRedisServer = spawn_mock_redis(MockRedisMode::Hang);
    let hang_cfg: RedisInstanceConfig = redis_instance("redis_hang", hang_server.port, "secret");
    let hang_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&hang_cfg, None)
        .await
        .expect("timeout continues");
    assert!(hang_res.has_errors());
    let mut bad_url_cfg: RedisInstanceConfig = redis_instance("redis_bad_url", 6379, "secret");
    bad_url_cfg.set_host(String::from("bad host name"));
    let bad_url_res: AutoCreationResult = RedisPlugin::perform_auto_creation(&bad_url_cfg, None)
        .await
        .expect("invalid url error continues");
    assert!(bad_url_res.has_errors());
    let missing_conn: Result<Arc<RwLock<Connection>>, String> =
        RedisPlugin::get_connection("redis_does_not_exist", None).await;
    assert!(missing_conn.is_err());
    let cached_missing: Result<Arc<RwLock<Connection>>, String> =
        RedisPlugin::get_connection("redis_does_not_exist", None).await;
    assert!(cached_missing.is_err());
    sleep(Duration::from_millis(70)).await;
    let retried_missing: Result<Arc<RwLock<Connection>>, String> =
        RedisPlugin::get_connection("redis_does_not_exist", None).await;
    assert!(retried_missing.is_err());
    let default_conn: Result<Arc<RwLock<Connection>>, String> =
        RedisPlugin::connection_db(DEFAULT_REDIS_INSTANCE_NAME, None).await;
    assert!(default_conn.is_err());
}

#[tokio::test]
async fn test_redis_connection_db_live_auth_hang_and_bad_url() {
    let _guard: RwLockReadGuard<'_, ()> = read_env_guard().await;
    let live_listener: net::TcpListener = REDIS_LIVE_LISTENER
        .get()
        .expect("live listener slot")
        .lock()
        .expect("live lock")
        .take()
        .expect("live listener");
    let _live_srv: MockRedisServer =
        spawn_mock_redis_on(live_listener, MockRedisMode::HealthyFresh);
    let conn1: Arc<RwLock<Connection>> = RedisPlugin::get_connection("redis_live", None)
        .await
        .expect("live redis get_connection");
    let conn2: Arc<RwLock<Connection>> = RedisPlugin::get_connection("redis_live", None)
        .await
        .expect("cached live redis get_connection");
    assert!(Arc::ptr_eq(&conn1, &conn2));
    let bad_url_res: Result<Arc<RwLock<Connection>>, String> =
        RedisPlugin::connection_db("redis_bad_url", None).await;
    assert!(bad_url_res.is_err());
    let auth_listener: net::TcpListener = REDIS_AUTH_LISTENER
        .get()
        .expect("auth listener slot")
        .lock()
        .expect("auth lock")
        .take()
        .expect("auth listener");
    let _auth_srv: MockRedisServer = spawn_mock_redis_on(auth_listener, MockRedisMode::AuthError);
    let auth_res: Result<Arc<RwLock<Connection>>, String> =
        RedisPlugin::connection_db("redis_auth", None).await;
    assert!(auth_res.is_err());
    let hang_listener: net::TcpListener = REDIS_HANG_LISTENER
        .get()
        .expect("hang listener slot")
        .lock()
        .expect("hang lock")
        .take()
        .expect("hang listener");
    let _hang_srv: MockRedisServer = spawn_mock_redis_on(hang_listener, MockRedisMode::Hang);
    let hang_res: Result<Arc<RwLock<Connection>>, String> =
        RedisPlugin::connection_db("redis_hang", None).await;
    assert!(hang_res.is_err());
}
