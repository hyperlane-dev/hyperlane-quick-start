use super::*;

#[test]
fn test_file_logger_zero_limit_is_disable() {
    let logger: FileLogger = FileLogger::new("./logs", 0);
    assert!(logger.is_disable());
    assert!(!logger.is_enable());
}

#[test]
fn test_file_logger_non_zero_limit_is_enable() {
    let logger: FileLogger = FileLogger::new("./logs", 1024);
    assert!(logger.is_enable());
    assert!(!logger.is_disable());
}

#[test]
fn test_file_logger_new_keeps_path_and_limit() {
    let logger: FileLogger = FileLogger::new("/var/log/app", 2048);
    assert_eq!(logger.get_path().as_str(), "/var/log/app");
    assert_eq!(logger.get_limit_file_size(), 2048);
    assert_eq!(logger.get_trace_dir().as_str(), "trace");
    assert_eq!(logger.get_error_dir().as_str(), "error");
}

#[test]
fn test_file_logger_default_uses_default_dir() {
    assert_eq!(FileLogger::default().get_path().as_str(), "./logs");
}

#[test]
fn test_common_log_prefixes_and_terminates_each_line() {
    let logged: String = FileLogger::common_log("first\nsecond");
    let lines: Vec<&str> = logged.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].ends_with(" first"));
    assert!(lines[1].ends_with(" second"));
    assert!(logged.ends_with('\n'));
}

#[test]
fn test_common_log_of_empty_is_empty() {
    assert!(FileLogger::common_log("").is_empty());
}

#[test]
fn test_log_handler_matches_common_log() {
    assert_eq!(
        FileLogger::log_handler("payload"),
        FileLogger::common_log("payload")
    );
}

#[test]
fn test_file_logger_writes_all_levels_rotates_and_skips_when_disabled() {
    let temp_dir: TempDir = TempDir::new().expect("temp dir");
    let base: String = temp_dir.path().to_string_lossy().to_string();
    let disabled: FileLogger = FileLogger::new(&base, 0);
    disabled.trace("skip", FileLogger::log_handler);
    disabled.debug("skip", FileLogger::log_handler);
    disabled.info("skip", FileLogger::log_handler);
    disabled.warn("skip", FileLogger::log_handler);
    disabled.error("skip", FileLogger::log_handler);
    let entries_before: usize = read_dir(temp_dir.path()).expect("read dir").count();
    assert_eq!(entries_before, 0);
    let active: FileLogger = FileLogger::new(&base, 16);
    active.trace("trace-entry-1234567890", FileLogger::log_handler);
    active.trace("trace-rotated-entry", FileLogger::log_handler);
    active.debug("debug-entry", FileLogger::log_handler);
    active.info("info-entry", FileLogger::log_handler);
    active.warn("warn-entry", FileLogger::log_handler);
    active.error("error-entry", FileLogger::log_handler);
    let trace_dir: PathBuf = temp_dir.path().join("trace");
    assert!(trace_dir.is_dir());
    let mut date_dirs: Vec<PathBuf> = Vec::new();
    for entry in read_dir(&trace_dir).expect("read trace dir").flatten() {
        date_dirs.push(entry.path());
    }
    assert_eq!(date_dirs.len(), 1);
    let date_dir: &Path = &date_dirs[0];
    let log_files_count: usize = read_dir(date_dir).expect("read date dir").count();
    assert!(log_files_count >= 2);
    write(date_dir.join("README"), b"x").expect("write no-dot file");
    write(date_dir.join("ignore.txt"), b"x").expect("write ignore");
    write(date_dir.join("bad.notnum.log"), b"x").expect("write bad");
    let day_name: String = date_dir
        .file_name()
        .expect("date dir name")
        .to_string_lossy()
        .to_string();
    write(
        date_dir.join(format!("{day_name}.7.log")),
        b"0123456789abcdef0123456789",
    )
    .expect("write idx 7");
    let mut slashed: FileLogger = FileLogger::new(format!("{base}/"), 16);
    slashed.set_trace_dir(String::from("/trace/"));
    slashed.trace("after-idx-7-rotation", FileLogger::log_handler);
    slashed.set_debug_dir(String::new());
    slashed.debug("root-dir-entry", FileLogger::log_handler);
    let mut has_idx_8: bool = false;
    for entry in read_dir(date_dir).expect("read rotated dir").flatten() {
        if entry.file_name().to_string_lossy().contains(".8.log") {
            let content: String = read_to_string(entry.path()).expect("read idx 8");
            assert!(content.contains("after-idx-7-rotation"));
            has_idx_8 = true;
        }
    }
    assert!(has_idx_8);
    let info_dir: PathBuf = temp_dir.path().join("info");
    assert!(info_dir.is_dir());
    let mut found_info: bool = false;
    for day_entry in read_dir(&info_dir).expect("read info dir").flatten() {
        for log_entry in read_dir(day_entry.path()).expect("read info day").flatten() {
            let info_content: String = read_to_string(log_entry.path()).expect("read info log");
            if info_content.contains("info-entry") {
                found_info = true;
            }
        }
    }
    assert!(found_info);
}

#[test]
fn test_global_logger_init_levels_enabled_and_flush() {
    let _lock: MutexGuard<'_, ()> = LOGGER_INIT_LOCK.lock().expect("logger lock");
    let temp_dir: TempDir = TempDir::new().expect("temp dir");
    let file_logger: FileLogger = FileLogger::new(temp_dir.path().to_string_lossy(), 4096);
    if !LOGGER_INITIALIZED.swap(true, Ordering::SeqCst) {
        Logger::init(LevelFilter::Trace, file_logger);
    }
    let logger_ref: &Logger = &Logger;
    set_max_level(LevelFilter::Warn);
    let debug_meta: Metadata<'_> = Metadata::builder().level(Level::Debug).target("t").build();
    let warn_meta: Metadata<'_> = Metadata::builder().level(Level::Warn).target("t").build();
    assert!(!logger_ref.enabled(&debug_meta));
    assert!(logger_ref.enabled(&warn_meta));
    let skipped_record: Record<'_> = Record::builder()
        .metadata(debug_meta)
        .args(format_args!("should skip"))
        .build();
    logger_ref.log(&skipped_record);
    set_max_level(LevelFilter::Trace);
    let levels: [Level; 5] = [
        Level::Trace,
        Level::Debug,
        Level::Info,
        Level::Warn,
        Level::Error,
    ];
    for level in levels {
        let meta: Metadata<'_> = Metadata::builder()
            .level(level)
            .target("target_mod")
            .build();
        let record_with_file: Record<'_> = Record::builder()
            .metadata(meta.clone())
            .file(Some("test.rs"))
            .line(Some(10))
            .args(format_args!("msg with file"))
            .build();
        logger_ref.log(&record_with_file);
        let record_target_only: Record<'_> = Record::builder()
            .metadata(meta)
            .args(format_args!("msg target only"))
            .build();
        logger_ref.log(&record_target_only);
    }
    logger_ref.flush();
    Logger::log_trace("direct trace");
    Logger::log_debug("direct debug");
    Logger::log_info("direct info");
    Logger::log_warn("direct warn");
    Logger::log_error("direct error");
    assert!(temp_dir.path().join("trace").is_dir());
    assert!(temp_dir.path().join("debug").is_dir());
    assert!(temp_dir.path().join("info").is_dir());
    assert!(temp_dir.path().join("warn").is_dir());
    assert!(temp_dir.path().join("error").is_dir());
}
