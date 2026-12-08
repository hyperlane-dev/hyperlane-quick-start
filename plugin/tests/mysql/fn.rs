use super::*;

fn mysql_instance(name: &str, port: u16) -> MySqlInstanceConfig {
    let mut cfg: MySqlInstanceConfig = MySqlInstanceConfig::default();
    cfg.set_name(name.to_string())
        .set_host(String::from("127.0.0.1"))
        .set_port(usize::from(port))
        .set_database(String::from("app_mysql"))
        .set_username(String::from("myuser"))
        .set_password(String::from("mypass"));
    cfg
}

fn sample_mysql_schema() -> DatabaseSchema {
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
async fn test_mysql_plugin_basics_auto_creation_and_cache() {
    let _guard: RwLockReadGuard<'_, ()> = read_env_guard().await;
    assert_eq!(MySqlPlugin::plugin_type(), PluginType::MySQL);
    let _cache_ref: &'static RwLock<HashMap<String, ConnectionCache<DatabaseConnection>>> =
        MySqlPlugin::get_or_init();
    let _default_ac: MySqlAutoCreation = MySqlAutoCreation::default();
    let cfg: MySqlInstanceConfig = mysql_instance("my_test", free_closed_port());
    let creator_plain: MySqlAutoCreation = MySqlAutoCreation::new(cfg.clone());
    assert!(creator_plain.create_database_if_not_exists().await.is_err());
    assert!(creator_plain.create_tables_if_not_exist().await.is_err());
    assert!(creator_plain.init_data().await.is_err());
    assert!(creator_plain.verify_connection().await.is_err());
    let creator_schema: MySqlAutoCreation =
        MySqlAutoCreation::with_schema(cfg.clone(), sample_mysql_schema());
    assert!(creator_schema.verify_connection().await.is_err());
    let res_no_schema: Result<AutoCreationResult, AutoCreationError> =
        MySqlPlugin::perform_auto_creation(&cfg, None).await;
    assert!(matches!(
        res_no_schema,
        Err(AutoCreationError::ConnectionFailed(_))
    ));
    let res_with_schema: Result<AutoCreationResult, AutoCreationError> =
        MySqlPlugin::perform_auto_creation(&cfg, Some(sample_mysql_schema())).await;
    assert!(matches!(
        res_with_schema,
        Err(AutoCreationError::ConnectionFailed(_))
    ));
    let missing_conn: Result<DatabaseConnection, String> =
        MySqlPlugin::get_connection("my_does_not_exist", None).await;
    assert!(missing_conn.is_err());
    let cached_missing: Result<DatabaseConnection, String> =
        MySqlPlugin::get_connection("my_does_not_exist", None).await;
    assert!(cached_missing.is_err());
    sleep(Duration::from_millis(70)).await;
    let retried_missing: Result<DatabaseConnection, String> =
        MySqlPlugin::get_connection("my_does_not_exist", None).await;
    assert!(retried_missing.is_err());
    let default_conn: Result<DatabaseConnection, String> =
        MySqlPlugin::connection_db(DEFAULT_MYSQL_INSTANCE_NAME, None).await;
    assert!(default_conn.is_err());
}
