use super::*;

fn try_table(name: &str, dependencies: Vec<&str>) -> TableSchema {
    TableSchema::new(
        dependencies
            .iter()
            .map(|dep: &&str| String::from(*dep))
            .collect(),
        name.to_string(),
        format!("CREATE TABLE {name} (id INT);"),
    )
}

fn try_names(tables: Vec<&TableSchema>) -> Vec<String> {
    tables
        .iter()
        .map(|table: &&TableSchema| table.get_name().clone())
        .collect()
}

#[test]
fn test_ordered_tables_puts_ready_tables_first() {
    let schema: DatabaseSchema = DatabaseSchema::default()
        .add_table(try_table("users", vec![]))
        .add_table(try_table("sessions", vec!["users"]));
    let names: Vec<String> = try_names(schema.ordered_tables());
    assert_eq!(names, vec![String::from("users"), String::from("sessions")]);
}

#[test]
fn test_ordered_tables_orders_by_dependency_not_declaration() {
    let schema: DatabaseSchema = DatabaseSchema::default()
        .add_table(try_table("sessions", vec!["users"]))
        .add_table(try_table("users", vec![]));
    let names: Vec<String> = try_names(schema.ordered_tables());
    let users_at: usize = names
        .iter()
        .position(|name: &String| name.as_str() == "users")
        .expect("users present");
    let sessions_at: usize = names
        .iter()
        .position(|name: &String| name.as_str() == "sessions")
        .expect("sessions present");
    assert!(users_at < sessions_at);
}

#[test]
fn test_ordered_tables_sorts_a_transitive_chain() {
    let schema: DatabaseSchema = DatabaseSchema::default()
        .add_table(try_table("c", vec!["b"]))
        .add_table(try_table("a", vec![]))
        .add_table(try_table("b", vec!["a"]));
    assert_eq!(
        try_names(schema.ordered_tables()),
        vec![String::from("a"), String::from("b"), String::from("c")]
    );
}

#[test]
fn test_ordered_tables_survives_a_dependency_cycle() {
    let schema: DatabaseSchema = DatabaseSchema::default()
        .add_table(try_table("a", vec!["b"]))
        .add_table(try_table("b", vec!["a"]));
    let names: Vec<String> = try_names(schema.ordered_tables());
    assert_eq!(names.len(), 2);
    let unique: HashSet<&String> = names.iter().collect();
    assert_eq!(unique.len(), 2);
}

#[test]
fn test_ordered_tables_appends_tables_with_unknown_dependency() {
    let schema: DatabaseSchema =
        DatabaseSchema::default().add_table(try_table("a", vec!["missing_table"]));
    assert_eq!(try_names(schema.ordered_tables()), vec![String::from("a")]);
}

#[test]
fn test_ordered_tables_of_empty_schema_is_empty() {
    assert!(DatabaseSchema::default().ordered_tables().is_empty());
}

#[test]
fn test_ordered_tables_returns_each_table_once() {
    let schema: DatabaseSchema = DatabaseSchema::default()
        .add_table(try_table("a", vec![]))
        .add_table(try_table("b", vec![]))
        .add_table(try_table("c", vec![]));
    let names: Vec<String> = try_names(schema.ordered_tables());
    assert_eq!(names.len(), 3);
    let unique: HashSet<&String> = names.iter().collect();
    assert_eq!(unique.len(), 3);
}

#[test]
fn test_schema_builders_and_table_with_dependency() {
    let table: TableSchema = try_table("orders", vec![]).with_dependency(String::from("users"));
    assert_eq!(table.get_dependencies(), &vec![String::from("users")]);
    let schema: DatabaseSchema = DatabaseSchema::default()
        .add_table(table)
        .add_index(String::from("CREATE INDEX idx_orders ON orders(id);"))
        .add_constraint(String::from("ALTER TABLE orders ADD CONSTRAINT fk;"))
        .add_init_data(String::from("INSERT INTO orders VALUES (1);"));
    assert_eq!(schema.get_tables().len(), 1);
    assert_eq!(schema.get_indexes().len(), 1);
    assert_eq!(schema.get_constraints().len(), 1);
    assert_eq!(schema.get_init_data().len(), 1);
}

#[test]
fn test_has_changes_and_has_errors() {
    assert!(!AutoCreationResult::default().has_changes());
    assert!(!AutoCreationResult::default().has_errors());
    let mut db_created: AutoCreationResult = AutoCreationResult::default();
    db_created.set_database_created(true);
    assert!(db_created.has_changes());
    let mut table_created: AutoCreationResult = AutoCreationResult::default();
    table_created.set_tables_created(vec![String::from("users")]);
    assert!(table_created.has_changes());
    let mut err_only: AutoCreationResult = AutoCreationResult::default();
    err_only.set_errors(vec![String::from("permission denied")]);
    assert!(!err_only.has_changes());
    assert!(err_only.has_errors());
}

#[test]
fn test_plugin_type_display_and_from_str() {
    assert_eq!(PluginType::MySQL.to_string(), MYSQL_DISPLAY_NAME);
    assert_eq!(PluginType::PostgreSQL.to_string(), POSTGRESQL_DISPLAY_NAME);
    assert_eq!(PluginType::Redis.to_string(), REDIS_DISPLAY_NAME);
    assert_eq!(
        PluginType::from_str("MySQL").expect("mysql"),
        PluginType::MySQL
    );
    assert_eq!(
        PluginType::from_str("PostgreSQL").expect("pg"),
        PluginType::PostgreSQL
    );
    assert_eq!(
        PluginType::from_str("Redis").expect("redis"),
        PluginType::Redis
    );
    assert!(PluginType::from_str("postgresql").is_err());
    assert!(PluginType::from_str("POSTGRESQL").is_err());
}

#[test]
fn test_is_plugin_enabled_and_for_plugin() {
    assert!(AutoCreationConfig::for_plugin("MySQL").is_plugin_enabled());
    assert!(AutoCreationConfig::for_plugin("PostgreSQL").is_plugin_enabled());
    assert!(AutoCreationConfig::for_plugin("Redis").is_plugin_enabled());
    assert!(!AutoCreationConfig::for_plugin("mongodb").is_plugin_enabled());
    assert!(!AutoCreationConfig::for_plugin("").is_plugin_enabled());
    assert!(!AutoCreationConfig::for_plugin("mysql").is_plugin_enabled());
    let config: PluginAutoCreationConfig = AutoCreationConfig::for_plugin("Redis");
    assert_eq!(config.get_plugin_name().as_str(), "Redis");
}

#[test]
fn test_auto_creation_error_display_should_continue_and_user_message() {
    let cases: [(AutoCreationError, bool, &str, &str); 5] = [
        (
            AutoCreationError::InsufficientPermissions(String::from("no grant")),
            true,
            "no grant",
            "Insufficient permissions no grant",
        ),
        (
            AutoCreationError::ConnectionFailed(String::from("refused")),
            false,
            "refused",
            "Connection failed refused",
        ),
        (
            AutoCreationError::SchemaError(String::from("bad ddl")),
            true,
            "bad ddl",
            "Schema error bad ddl",
        ),
        (
            AutoCreationError::Timeout(String::from("5s elapsed")),
            true,
            "5s elapsed",
            "Timeout 5s elapsed",
        ),
        (
            AutoCreationError::DatabaseError(String::from("io fail")),
            true,
            "io fail",
            "Database error io fail",
        ),
    ];
    for (err, expected_continue, expected_msg, expected_display) in cases {
        assert_eq!(err.should_continue(), expected_continue);
        assert_eq!(err.user_message(), expected_msg);
        assert_eq!(err.to_string(), expected_display);
    }
}

#[test]
fn test_connection_cache_expiry_and_retry() {
    let fresh_err: ConnectionCache<String> = ConnectionCache::new(Err(String::from("refused")));
    assert!(!fresh_err.is_expired(Duration::from_secs(60)));
    assert!(!fresh_err.should_retry(Duration::from_secs(60)));
    assert!(fresh_err.is_expired(Duration::from_nanos(0)));
    assert!(fresh_err.should_retry(Duration::from_nanos(0)));
    let ok_cache: ConnectionCache<String> = ConnectionCache::new(Ok(String::from("connected")));
    assert!(!ok_cache.should_retry(Duration::from_nanos(0)));
    assert_eq!(
        ok_cache.try_get_result().clone().expect("cached success"),
        String::from("connected")
    );
}

#[tokio::test]
async fn test_database_plugin_timeout_and_retry_env_parsing() {
    let _lock: RwLockWriteGuard<'_, ()> = env_async_lock().write().await;
    ensure_global_env_loaded();
    let prev_timeout: Option<String> = var(ENV_KEY_DB_CONNECTION_TIMEOUT_MILLIS).ok();
    let prev_retry: Option<String> = var(ENV_KEY_DB_RETRY_INTERVAL_MILLIS).ok();
    unsafe {
        set_var(ENV_KEY_DB_CONNECTION_TIMEOUT_MILLIS, "250");
        set_var(ENV_KEY_DB_RETRY_INTERVAL_MILLIS, "75");
    }
    assert_eq!(
        DatabasePlugin::get_connection_timeout_duration(),
        Duration::from_millis(250)
    );
    assert_eq!(
        DatabasePlugin::get_retry_duration(),
        Duration::from_millis(75)
    );
    unsafe {
        set_var(ENV_KEY_DB_CONNECTION_TIMEOUT_MILLIS, "not-a-number");
        set_var(ENV_KEY_DB_RETRY_INTERVAL_MILLIS, "not-a-number");
    }
    let bad_timeout: Result<Duration, Box<dyn Any + Send>> =
        catch_unwind(DatabasePlugin::get_connection_timeout_duration);
    assert!(bad_timeout.is_err());
    let bad_retry: Result<Duration, Box<dyn Any + Send>> =
        catch_unwind(DatabasePlugin::get_retry_duration);
    assert!(bad_retry.is_err());
    unsafe {
        match prev_timeout {
            Some(val) => set_var(ENV_KEY_DB_CONNECTION_TIMEOUT_MILLIS, val),
            None => remove_var(ENV_KEY_DB_CONNECTION_TIMEOUT_MILLIS),
        }
        match prev_retry {
            Some(val) => set_var(ENV_KEY_DB_RETRY_INTERVAL_MILLIS, val),
            None => remove_var(ENV_KEY_DB_RETRY_INTERVAL_MILLIS),
        }
    }
}

#[tokio::test]
async fn test_auto_creation_logger_methods() {
    AutoCreationLogger::log_auto_creation_start(PluginType::MySQL, "app_db").await;
    let ok_res: AutoCreationResult = AutoCreationResult::default();
    AutoCreationLogger::log_auto_creation_complete(PluginType::PostgreSQL, &ok_res).await;
    let mut warn_res: AutoCreationResult = AutoCreationResult::default();
    warn_res.set_errors(vec![String::from("warn1"), String::from("warn2")]);
    AutoCreationLogger::log_auto_creation_complete(PluginType::Redis, &warn_res).await;
    let err: AutoCreationError = AutoCreationError::Timeout(String::from("slow"));
    AutoCreationLogger::log_auto_creation_error(&err, "probe", PluginType::MySQL, Some("db")).await;
    AutoCreationLogger::log_auto_creation_error(&err, "probe", PluginType::MySQL, None).await;
    AutoCreationLogger::log_connection_verification(PluginType::PostgreSQL, "db", true, None).await;
    AutoCreationLogger::log_connection_verification(
        PluginType::PostgreSQL,
        "db",
        false,
        Some("boom"),
    )
    .await;
    AutoCreationLogger::log_connection_verification(PluginType::PostgreSQL, "db", false, None)
        .await;
    AutoCreationLogger::log_database_created("db", PluginType::MySQL).await;
    AutoCreationLogger::log_database_exists("db", PluginType::PostgreSQL).await;
    AutoCreationLogger::log_table_created("users", "db", PluginType::MySQL).await;
    AutoCreationLogger::log_table_exists("users", "db", PluginType::PostgreSQL).await;
    AutoCreationLogger::log_tables_created(&[], "db", PluginType::Redis).await;
    let created: Vec<String> = vec![String::from("users"), String::from("posts")];
    AutoCreationLogger::log_tables_created(&created, "db", PluginType::MySQL).await;
}
