use super::*;

#[test]
fn test_resource_paths_match_build_profile() {
    if cfg!(debug_assertions) {
        assert_eq!(
            SERVER_DOCKER_COMPOSE_FILE_PATH,
            "./resources/docker/dev/server_docker_compose.yml"
        );
        assert_eq!(
            SERVER_DOCKERFILE_PATH,
            "./resources/docker/dev/server.dockerfile"
        );
        assert_eq!(SERVER_ENV_FILE_PATH, "./resources/env/dev/server.env");
    } else {
        assert_eq!(
            SERVER_DOCKER_COMPOSE_FILE_PATH,
            "./resources/docker/release/server_docker_compose.yml"
        );
        assert_eq!(
            SERVER_DOCKERFILE_PATH,
            "./resources/docker/release/server.dockerfile"
        );
        assert_eq!(SERVER_ENV_FILE_PATH, "./resources/env/release/server.env");
    }
}

#[test]
fn test_resource_files_exist_and_are_non_empty() {
    let manifest_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace_root: PathBuf = manifest_dir
        .parent()
        .expect("resources crate has workspace root")
        .to_path_buf();
    let paths: [&str; 3] = [
        SERVER_DOCKER_COMPOSE_FILE_PATH,
        SERVER_DOCKERFILE_PATH,
        SERVER_ENV_FILE_PATH,
    ];
    for rel_path in paths {
        let trimmed: &str = rel_path.trim_start_matches("./");
        let full_path: PathBuf = workspace_root.join(trimmed);
        assert!(full_path.is_file(), "expected file at {:?}", full_path);
        let content: String = read_to_string(&full_path).expect("readable resource file");
        assert!(!content.trim().is_empty());
    }
}
