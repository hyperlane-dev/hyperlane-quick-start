use super::*;

#[hyperlane(server: Server)]
fn build_application_server() -> Server {
    server
}

#[tokio::test]
async fn test_favicon_route_redirects_get_and_skips_post() {
    let probe: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let port: u16 = probe.local_addr().expect("addr").port();
    drop(probe);
    let mut server_config: ServerConfig = ServerConfig::default();
    server_config.set_address(Server::format_bind_address("127.0.0.1", port));
    let mut server: Server = build_application_server();
    server.server_config(server_config);
    let control: ServerControlHook = server.run().await.expect("server run");
    let mut get_client: TcpStream = TcpStream::connect(("127.0.0.1", port))
        .await
        .expect("connect get");
    get_client
        .write_all(b"GET /favicon.ico HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await
        .expect("write get");
    let mut get_bytes: Vec<u8> = Vec::new();
    let _read_get: usize = timeout(
        Duration::from_secs(3),
        get_client.read_to_end(&mut get_bytes),
    )
    .await
    .expect("get timeout")
    .expect("get read");
    let get_text: String = String::from_utf8_lossy(&get_bytes).to_string();
    assert!(get_text.contains("302"), "expected 302 in {get_text}");
    assert!(
        get_text.contains(LOGO_IMG_URL),
        "expected logo url in {get_text}"
    );
    let mut post_client: TcpStream = TcpStream::connect(("127.0.0.1", port))
        .await
        .expect("connect post");
    post_client
        .write_all(b"POST /favicon.ico HTTP/1.1\r\nHost: localhost\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
        .await
        .expect("write post");
    let mut post_bytes: Vec<u8> = Vec::new();
    let _read_post: usize = timeout(
        Duration::from_secs(3),
        post_client.read_to_end(&mut post_bytes),
    )
    .await
    .expect("post timeout")
    .expect("post read");
    let post_text: String = String::from_utf8_lossy(&post_bytes).to_string();
    assert!(
        !post_text.contains("302"),
        "POST must not redirect: {post_text}"
    );
    control.shutdown().await;
    control.wait().await;
}
