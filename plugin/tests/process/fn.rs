use super::*;

#[tokio::test]
async fn test_process_plugin_create_stop_restart_and_invalid() {
    if var("HQS_PROCESS_SUBPROC").is_ok() {
        return;
    }
    let exe: PathBuf = current_exe().expect("current exe");
    let temp_dir: TempDir = TempDir::new().expect("temp dir");
    let pid_path: String = temp_dir
        .path()
        .join("test.pid")
        .to_string_lossy()
        .to_string();
    let stop_out: Output = Command::new(&exe)
        .arg("stop")
        .env("HQS_PROCESS_SUBPROC", "stop")
        .env("HQS_PROCESS_PID", &pid_path)
        .output()
        .expect("spawn stop");
    assert!(stop_out.status.success(), "{stop_out:?}");
    let restart_out: Output = Command::new(&exe)
        .arg("restart")
        .env("HQS_PROCESS_SUBPROC", "restart")
        .env("HQS_PROCESS_PID", &pid_path)
        .output()
        .expect("spawn restart");
    assert!(restart_out.status.success(), "{restart_out:?}");
    let invalid_out: Output = Command::new(&exe)
        .arg("process_subproc_invalid_cmd")
        .env("HQS_PROCESS_SUBPROC", "invalid")
        .env("HQS_PROCESS_PID", &pid_path)
        .output()
        .expect("spawn invalid");
    assert!(invalid_out.status.success(), "{invalid_out:?}");
    if args().count() < 2 {
        let called: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        let flag: Arc<AtomicBool> = called.clone();
        ProcessPlugin::create(&pid_path, move || {
            let inner: Arc<AtomicBool> = flag.clone();
            async move {
                inner.store(true, Ordering::SeqCst);
            }
        })
        .await;
        assert!(called.load(Ordering::SeqCst));
    }
}

#[tokio::test]
async fn stop() {
    if var("HQS_PROCESS_SUBPROC").as_deref() != Ok("stop") {
        return;
    }
    let pid_path: String = var("HQS_PROCESS_PID").expect("pid path");
    ProcessPlugin::create(&pid_path, || async {}).await;
}

#[tokio::test]
async fn restart() {
    if var("HQS_PROCESS_SUBPROC").as_deref() != Ok("restart") {
        return;
    }
    let pid_path: String = var("HQS_PROCESS_PID").expect("pid path");
    let called: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let flag: Arc<AtomicBool> = called.clone();
    ProcessPlugin::create(&pid_path, move || {
        let inner: Arc<AtomicBool> = flag.clone();
        async move {
            inner.store(true, Ordering::SeqCst);
        }
    })
    .await;
    assert!(called.load(Ordering::SeqCst));
}

#[tokio::test]
async fn process_subproc_invalid_cmd() {
    if var("HQS_PROCESS_SUBPROC").as_deref() != Ok("invalid") {
        return;
    }
    let pid_path: String = var("HQS_PROCESS_PID").expect("pid path");
    ProcessPlugin::create(&pid_path, || async {}).await;
}
