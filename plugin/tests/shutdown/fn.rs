use super::*;

#[tokio::test]
async fn test_shutdown_plugin_default_and_custom_hook() {
    let default_hook: Arc<dyn FutureFn<()>> = ShutdownPlugin::get_init();
    default_hook().await;
    let invoked: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let invoked_clone: Arc<AtomicBool> = invoked.clone();
    let custom_hook: Arc<dyn FutureFn<()>> = Arc::new(move || {
        let flag: Arc<AtomicBool> = invoked_clone.clone();
        Box::pin(async move {
            flag.store(true, Ordering::SeqCst);
        })
    });
    ShutdownPlugin::set(&custom_hook);
    let stored: &'static Arc<dyn FutureFn<()>> = ShutdownPlugin::get_or_init();
    stored().await;
    assert!(invoked.load(Ordering::SeqCst));
}
