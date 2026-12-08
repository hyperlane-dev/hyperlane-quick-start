use super::*;

#[test]
fn test_log_level_filter_matches_profile() {
    if cfg!(debug_assertions) {
        assert_eq!(LOG_LEVEL_FILTER, LevelFilter::Trace);
    } else {
        assert_eq!(LOG_LEVEL_FILTER, LevelFilter::Info);
    }
}

#[test]
fn test_logo_img_url_is_https_png() {
    assert!(LOGO_IMG_URL.starts_with("https://"));
    assert!(LOGO_IMG_URL.ends_with(".png"));
}

#[test]
fn test_framework_cache_header_constants() {
    assert_eq!(
        DEFAULT_CACHE_CONTROL_STATIC_ASSETS,
        "public, max-age=31536000, immutable"
    );
    assert_eq!(DEFAULT_CACHE_CONTROL_SHORT_TERM, "public, max-age=3600");
    assert_eq!(DEFAULT_EXPIRES_FAR_FUTURE, "Wed, 1 Apr 8888 00:00:00 GMT");
}
