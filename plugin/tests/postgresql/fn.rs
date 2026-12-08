use super::*;

fn pg_instance(name: &str, port: u16) -> PostgreSqlInstanceConfig {
    let mut cfg: PostgreSqlInstanceConfig = PostgreSqlInstanceConfig::default();
    cfg.set_name(name.to_string())
        .set_host(String::from("127.0.0.1"))
        .set_port(usize::from(port))
        .set_database(String::from("app_pg"))
        .set_username(String::from("pguser"))
        .set_password(String::from("pgpass"));
    cfg
}

fn sample_pg_schema() -> DatabaseSchema {
    DatabaseSchema::default()
        .add_table(TableSchema::new(
            vec![],
            String::from("users"),
            String::from("CREATE TABLE users (id INT);"),
        ))
        .add_index(String::from("CREATE INDEX idx_users ON users(id);"))
        .add_constraint(String::from(
            "ALTER TABLE users ADD CONSTRAINT uq UNIQUE(id);",
        ))
        .add_init_data(String::from("INSERT INTO users VALUES (1);"))
}

#[tokio::test]
async fn test_postgresql_plugin_basics_auto_creation_and_cache() {
    let _guard: RwLockReadGuard<'_, ()> = read_env_guard().await;
    assert_eq!(PostgreSqlPlugin::plugin_type(), PluginType::PostgreSQL);
    let _cache_ref: &'static RwLock<HashMap<String, ConnectionCache<DatabaseConnection>>> =
        PostgreSqlPlugin::get_or_init();
    let _default_ac: PostgreSqlAutoCreation = PostgreSqlAutoCreation::default();
    let cfg: PostgreSqlInstanceConfig = pg_instance("pg_test", free_closed_port());
    let creator_plain: PostgreSqlAutoCreation = PostgreSqlAutoCreation::new(cfg.clone());
    assert!(creator_plain.create_database_if_not_exists().await.is_err());
    assert!(creator_plain.create_tables_if_not_exist().await.is_err());
    assert!(creator_plain.init_data().await.is_err());
    assert!(creator_plain.verify_connection().await.is_err());
    let creator_schema: PostgreSqlAutoCreation =
        PostgreSqlAutoCreation::with_schema(cfg.clone(), sample_pg_schema());
    assert!(creator_schema.verify_connection().await.is_err());
    let res_no_schema: Result<AutoCreationResult, AutoCreationError> =
        PostgreSqlPlugin::perform_auto_creation(&cfg, None).await;
    assert!(matches!(
        res_no_schema,
        Err(AutoCreationError::ConnectionFailed(_))
    ));
    let res_with_schema: Result<AutoCreationResult, AutoCreationError> =
        PostgreSqlPlugin::perform_auto_creation(&cfg, Some(sample_pg_schema())).await;
    assert!(matches!(
        res_with_schema,
        Err(AutoCreationError::ConnectionFailed(_))
    ));
    let missing_conn: Result<DatabaseConnection, String> =
        PostgreSqlPlugin::get_connection("pg_does_not_exist", None).await;
    assert!(missing_conn.is_err());
    let cached_missing: Result<DatabaseConnection, String> =
        PostgreSqlPlugin::get_connection("pg_does_not_exist", None).await;
    assert!(cached_missing.is_err());
    sleep(Duration::from_millis(70)).await;
    let retried_missing: Result<DatabaseConnection, String> =
        PostgreSqlPlugin::get_connection("pg_does_not_exist", None).await;
    assert!(retried_missing.is_err());
    let default_conn: Result<DatabaseConnection, String> =
        PostgreSqlPlugin::connection_db(DEFAULT_POSTGRESQL_INSTANCE_NAME, None).await;
    assert!(default_conn.is_err());
}
