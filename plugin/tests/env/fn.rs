use super::*;

struct EnvSandbox {
    previous_cwd: PathBuf,
    saved_vars: Vec<(String, Option<String>)>,
}

const ALL_ENV_KEYS: [&str; 19] = [
    ENV_KEY_DB_CONNECTION_TIMEOUT_MILLIS,
    ENV_KEY_DB_RETRY_INTERVAL_MILLIS,
    ENV_KEY_MYSQL,
    ENV_KEY_POSTGRESQL,
    ENV_KEY_REDIS,
    ENV_KEY_GPT_API_URL,
    ENV_KEY_GPT_MODEL,
    ENV_KEY_SERVER_PORT,
    ENV_KEY_SERVER_HOST,
    ENV_KEY_SERVER_BUFFER,
    ENV_KEY_SERVER_LOG_SIZE,
    ENV_KEY_SERVER_LOG_DIR,
    ENV_KEY_SERVER_INNER_PRINT,
    ENV_KEY_SERVER_INNER_LOG,
    ENV_KEY_SERVER_NODELAY,
    ENV_KEY_SERVER_TTI,
    ENV_KEY_SERVER_PID_FILE_PATH,
    ENV_KEY_SERVER_REQUEST_HTTP_READ_TIMEOUT_MS,
    ENV_KEY_SERVER_REQUEST_MAX_BODY_SIZE,
];

impl EnvSandbox {
    fn enter(dir: &Path) -> Self {
        let previous_cwd: PathBuf = current_dir().expect("cwd");
        let mut saved_vars: Vec<(String, Option<String>)> = Vec::new();
        for key in ALL_ENV_KEYS {
            saved_vars.push((key.to_string(), var(key).ok()));
            unsafe {
                remove_var(key);
            }
        }
        set_current_dir(dir).expect("set cwd");
        Self {
            previous_cwd,
            saved_vars,
        }
    }

    fn clear_all(&self) {
        for key in ALL_ENV_KEYS {
            unsafe {
                remove_var(key);
            }
        }
    }
}

impl Drop for EnvSandbox {
    fn drop(&mut self) {
        let _: Result<(), io::Error> = set_current_dir(&self.previous_cwd);
        for (key, value) in &self.saved_vars {
            unsafe {
                match value {
                    Some(v) => set_var(key, v),
                    None => remove_var(key),
                }
            }
        }
    }
}

fn env_dir_rel() -> &'static str {
    if cfg!(debug_assertions) {
        "resources/env/dev"
    } else {
        "resources/env/release"
    }
}

fn docker_dir_rel() -> &'static str {
    if cfg!(debug_assertions) {
        "resources/docker/dev"
    } else {
        "resources/docker/release"
    }
}

fn write_env_file(root: &Path, content: &str) {
    let dir: PathBuf = root.join(env_dir_rel());
    create_dir_all(&dir).expect("create env dir");
    write(dir.join("server.env"), content).expect("write server.env");
}

fn write_docker_file(root: &Path, content: &str) {
    let dir: PathBuf = root.join(docker_dir_rel());
    create_dir_all(&dir).expect("create docker dir");
    write(dir.join("server_docker_compose.yml"), content).expect("write compose");
}

fn base_valid_env(inner_print: &str, inner_log: &str, nodelay: &str, zero_ports: bool) -> String {
    let mysql_port: u16 = if zero_ports { 0 } else { 3307 };
    let pg_port: u16 = if zero_ports { 0 } else { 5433 };
    let redis_port: u16 = if zero_ports { 0 } else { 6380 };
    let gpt_url: &str = "api.example.com";
    format!(
        "DB_CONNECTION_TIMEOUT_MILLIS=200\n\
DB_RETRY_INTERVAL_MILLIS=50\n\
GPT_API_URL={gpt_url}\n\
GPT_MODEL=gpt-test\n\
MYSQL='[{{\"name\":\"mysql_default\",\"host\":\"127.0.0.1\",\"port\":{mysql_port},\"database\":\"app_mysql\",\"username\":\"u1\",\"password\":\"p1\"}}]'\n\
POSTGRESQL='[{{\"name\":\"postgres_default\",\"host\":\"127.0.0.1\",\"port\":{pg_port},\"database\":\"app_pg\",\"username\":\"u2\",\"password\":\"p2\"}}]'\n\
REDIS='[{{\"name\":\"redis_default\",\"host\":\"127.0.0.1\",\"port\":{redis_port},\"username\":\"ruser\",\"password\":\"p3\"}}]'\n\
SERVER_PORT=8080\n\
SERVER_HOST=127.0.0.1\n\
SERVER_BUFFER=8192\n\
SERVER_LOG_SIZE=1024\n\
SERVER_LOG_DIR=./tmp_logs\n\
SERVER_INNER_PRINT={inner_print}\n\
SERVER_INNER_LOG={inner_log}\n\
SERVER_NODELAY={nodelay}\n\
SERVER_TTI=120\n\
SERVER_PID_FILE_PATH=./tmp.pid\n\
SERVER_REQUEST_HTTP_READ_TIMEOUT_MS=5000\n\
SERVER_REQUEST_MAX_BODY_SIZE=65536\n"
    )
}

#[test]
fn test_instance_connection_urls_and_env_config_lookups() {
    let mut mysql: MySqlInstanceConfig = MySqlInstanceConfig::default();
    mysql
        .set_name(String::from("m1"))
        .set_host(String::from("127.0.0.1"))
        .set_port(3306)
        .set_database(String::from("shop"))
        .set_username(String::from("root"))
        .set_password(String::from("secret"));
    assert_eq!(
        mysql.get_connection_url(),
        "mysql://root:secret@127.0.0.1:3306/shop"
    );
    assert_eq!(mysql.get_admin_url(), "mysql://root:secret@127.0.0.1:3306");
    let mut pg: PostgreSqlInstanceConfig = PostgreSqlInstanceConfig::default();
    pg.set_name(String::from("p1"))
        .set_host(String::from("127.0.0.1"))
        .set_port(5432)
        .set_database(String::from("shop"))
        .set_username(String::from("pguser"))
        .set_password(String::from("pgpass"));
    assert_eq!(
        pg.get_connection_url(),
        "postgres://pguser:pgpass@127.0.0.1:5432/shop"
    );
    assert_eq!(
        pg.get_admin_url(),
        "postgres://pguser:pgpass@127.0.0.1:5432/postgres"
    );
    let mut redis_no_user: RedisInstanceConfig = RedisInstanceConfig::default();
    redis_no_user
        .set_name(String::from("r1"))
        .set_host(String::from("127.0.0.1"))
        .set_port(6379)
        .set_username(String::new())
        .set_password(String::from("rpass"));
    assert_eq!(
        redis_no_user.get_connection_url(),
        "redis://:rpass@127.0.0.1:6379"
    );
    let mut redis_with_user: RedisInstanceConfig = redis_no_user.clone();
    redis_with_user.set_username(String::from("acluser"));
    assert_eq!(
        redis_with_user.get_connection_url(),
        "redis://acluser:rpass@127.0.0.1:6379"
    );
    let empty_cfg: EnvConfig = EnvConfig::default();
    assert!(empty_cfg.get_mysql_instance("m1").is_none());
    assert!(empty_cfg.get_postgresql_instance("p1").is_none());
    assert!(empty_cfg.get_redis_instance("r1").is_none());
    assert!(empty_cfg.get_default_mysql_instance().is_none());
    assert!(empty_cfg.get_default_postgresql_instance().is_none());
    assert!(empty_cfg.get_default_redis_instance().is_none());
    let mut cfg: EnvConfig = EnvConfig::default();
    cfg.set_mysql_instances(vec![mysql])
        .set_postgresql_instances(vec![pg])
        .set_redis_instances(vec![redis_with_user]);
    assert!(cfg.get_mysql_instance("m1").is_some());
    assert!(cfg.get_mysql_instance("missing").is_none());
    assert!(cfg.get_postgresql_instance("p1").is_some());
    assert!(cfg.get_postgresql_instance("missing").is_none());
    assert!(cfg.get_redis_instance("r1").is_some());
    assert!(cfg.get_redis_instance("missing").is_none());
    assert!(cfg.get_default_mysql_instance().is_some());
    assert!(cfg.get_default_postgresql_instance().is_some());
    assert!(cfg.get_default_redis_instance().is_some());
}

#[tokio::test]
async fn test_env_config_load_success_docker_compose_and_error_paths() {
    let _lock: RwLockWriteGuard<'_, ()> = env_async_lock().write().await;
    ensure_global_env_loaded();
    let temp: TempDir = TempDir::new().expect("temp dir");
    let sandbox: EnvSandbox = EnvSandbox::enter(temp.path());
    assert!(EnvConfig::load().is_err());
    write_env_file(temp.path(), &base_valid_env("true", "false", "1", false));
    sandbox.clear_all();
    let explicit: EnvConfig = EnvConfig::load().expect("explicit load");
    assert_eq!(explicit.get_mysql_instances()[0].get_port(), 3307);
    assert_eq!(explicit.get_postgresql_instances()[0].get_port(), 5433);
    assert_eq!(explicit.get_redis_instances()[0].get_port(), 6380);
    assert!(explicit.get_server_inner_print());
    assert!(!explicit.get_server_inner_log());
    assert_eq!(explicit.get_server_nodelay(), Some(true));
    write_env_file(temp.path(), &base_valid_env("0", "1", "false", true));
    sandbox.clear_all();
    let fallback_defaults: EnvConfig = EnvConfig::load().expect("default port fallback");
    assert_eq!(fallback_defaults.get_mysql_instances()[0].get_port(), 3306);
    assert_eq!(
        fallback_defaults.get_postgresql_instances()[0].get_port(),
        5432
    );
    assert_eq!(fallback_defaults.get_redis_instances()[0].get_port(), 6379);
    assert!(!fallback_defaults.get_server_inner_print());
    assert!(fallback_defaults.get_server_inner_log());
    assert_eq!(fallback_defaults.get_server_nodelay(), Some(false));
    write_docker_file(temp.path(), "not: [valid: yaml");
    sandbox.clear_all();
    let bad_yaml: EnvConfig = EnvConfig::load().expect("invalid yaml falls back");
    assert_eq!(bad_yaml.get_mysql_instances()[0].get_port(), 3306);
    let compose_yaml: &str = concat!(
        "services:\n",
        "  mysql:\n",
        "    environment:\n",
        "      MYSQL_DATABASE: comp_my\n",
        "      MYSQL_USER: comp_mu\n",
        "      MYSQL_PASSWORD: comp_mp\n",
        "    ports:\n",
        "      - '13306:3306'\n",
        "  postgresql:\n",
        "    environment:\n",
        "      POSTGRES_DB: comp_pg\n",
        "      POSTGRES_USER: comp_pu\n",
        "      POSTGRES_PASSWORD: comp_pp\n",
        "    ports:\n",
        "      - '15432:5432'\n",
        "  redis:\n",
        "    command: redis-server --requirepass comp_rp\n",
        "    ports:\n",
        "      - '16379:6379'\n",
    );
    write_docker_file(temp.path(), compose_yaml);
    sandbox.clear_all();
    let from_compose: EnvConfig = EnvConfig::load().expect("compose port merge");
    assert_eq!(from_compose.get_mysql_instances()[0].get_port(), 13306);
    assert_eq!(from_compose.get_postgresql_instances()[0].get_port(), 15432);
    assert_eq!(from_compose.get_redis_instances()[0].get_port(), 16379);
    let error_cases: [&str; 13] = [
        "",
        "MYSQL=invalid_json\n",
        "MYSQL='[]'\n",
        "MYSQL='[]'\nPOSTGRESQL=invalid_json\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS=invalid_json\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=bad\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\nSERVER_PORT=bad\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\nSERVER_PORT=80\nSERVER_HOST=127.0.0.1\nSERVER_BUFFER=bad\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\nSERVER_PORT=80\nSERVER_HOST=127.0.0.1\nSERVER_BUFFER=1\nSERVER_LOG_SIZE=1\nSERVER_LOG_DIR=.\nSERVER_INNER_PRINT=maybe\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\nSERVER_PORT=80\nSERVER_HOST=127.0.0.1\nSERVER_BUFFER=1\nSERVER_LOG_SIZE=1\nSERVER_LOG_DIR=.\nSERVER_INNER_PRINT=true\nSERVER_INNER_LOG=true\nSERVER_NODELAY=true\nSERVER_TTI=bad\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\nSERVER_PORT=80\n",
    ];
    for case in error_cases {
        write_env_file(temp.path(), case);
        sandbox.clear_all();
        assert!(
            EnvConfig::load().is_err(),
            "expected error for case: {case}"
        );
    }
    let missing_cases: [&str; 4] = [
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\nSERVER_PORT=80\nSERVER_HOST=127.0.0.1\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\nSERVER_PORT=80\nSERVER_HOST=127.0.0.1\nSERVER_BUFFER=1\nSERVER_LOG_SIZE=1\nSERVER_LOG_DIR=.\n",
        "MYSQL='[]'\nPOSTGRESQL='[]'\nREDIS='[]'\nDB_CONNECTION_TIMEOUT_MILLIS=1\nDB_RETRY_INTERVAL_MILLIS=1\nSERVER_PORT=80\nSERVER_HOST=127.0.0.1\nSERVER_BUFFER=1\nSERVER_LOG_SIZE=1\nSERVER_LOG_DIR=.\nSERVER_INNER_PRINT=true\nSERVER_INNER_LOG=true\nSERVER_NODELAY=true\n",
    ];
    for case in missing_cases {
        write_env_file(temp.path(), case);
        sandbox.clear_all();
        assert!(
            EnvConfig::load().is_err(),
            "expected missing error for case"
        );
    }
    write_env_file(temp.path(), &base_valid_env("true", "false", "1", false));
    sandbox.clear_all();
    assert_eq!(
        EnvPlugin::try_load_config().expect_err("second load fails"),
        GLOBAL_ENV_INIT_ERROR
    );
    EnvConfig::log_config();
    assert!(AutoCreationConfig::validate().is_ok());
    assert_eq!(
        AutoCreationConfig::for_plugin("MySQL").get_database_name(),
        "app_mysql"
    );
    assert_eq!(
        AutoCreationConfig::for_plugin("PostgreSQL").get_database_name(),
        "app_pg"
    );
    assert_eq!(
        AutoCreationConfig::for_plugin("Redis").get_database_name(),
        DEFAULT_REDIS_DATABASE_NAME
    );
    assert_eq!(
        AutoCreationConfig::for_plugin("Other").get_database_name(),
        UNKNOWN_DATABASE_NAME
    );
    assert!(
        AutoCreationConfig::for_plugin("MySQL")
            .get_connection_info()
            .contains("app_mysql")
    );
    assert!(
        AutoCreationConfig::for_plugin("PostgreSQL")
            .get_connection_info()
            .contains("app_pg")
    );
    assert!(
        AutoCreationConfig::for_plugin("Redis")
            .get_connection_info()
            .contains("127.0.0.1:")
    );
    assert_eq!(
        AutoCreationConfig::for_plugin("Other").get_connection_info(),
        UNKNOWN_DATABASE_NAME
    );
    assert!(DatabasePlugin::initialize_auto_creation().await.is_err());
}
