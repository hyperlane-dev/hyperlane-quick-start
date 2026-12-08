use super::*;

#[tokio::test]
async fn test_task_panic_hook_sends_500_json_response() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (mut server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut ctx: Context = Context::default();
    let panic_data: PanicData = PanicData::new(
        Some(String::from("simulated panic")),
        Some(String::from("handler.rs:42")),
        None,
    );
    ctx.set_task_panic(panic_data);
    let hook: TaskPanicHook = TaskPanicHook::new(&mut stream, &mut ctx).await;
    assert!(hook.get_response_body().contains("simulated panic"));
    let status: Status = hook.handle(&mut stream, &mut ctx).await;
    assert_eq!(status, Status::Continue);
    assert_eq!(ctx.get_response().get_status_code(), 500);
    assert_eq!(
        ctx.get_response().try_get_header_back(SERVER).as_deref(),
        Some(HYPERLANE)
    );
    assert!(
        ctx.get_response()
            .try_get_header_back(CONTENT_TYPE)
            .unwrap_or_default()
            .contains(APPLICATION_JSON)
    );
    drop(stream);
    let mut wire: Vec<u8> = Vec::new();
    let _read: usize = server_tcp.read_to_end(&mut wire).await.expect("read");
    let wire_text: String = String::from_utf8_lossy(&wire).to_string();
    assert!(wire_text.contains("500"));
    assert!(wire_text.contains("simulated panic"));
}

#[hyperlane(server: Server)]
fn build_exception_test_server() -> Server {
    server
}

#[tokio::test]
async fn test_request_error_hook_rejects_bad_request() {
    let probe: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let port: u16 = probe.local_addr().expect("addr").port();
    drop(probe);
    let mut server_config: ServerConfig = ServerConfig::default();
    server_config.set_address(Server::format_bind_address("127.0.0.1", port));
    let mut server: Server = build_exception_test_server();
    server.server_config(server_config);
    let control: ServerControlHook = server.run().await.expect("server run");
    let mut client: TcpStream = TcpStream::connect(("127.0.0.1", port))
        .await
        .expect("connect");
    client
        .write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\nContent-Length: invalid\r\n\r\n")
        .await
        .expect("write malformed");
    let mut raw: Vec<u8> = Vec::new();
    let _read: Result<usize, io::Error> =
        timeout(Duration::from_secs(2), client.read_to_end(&mut raw))
            .await
            .expect("read timeout");
    control.shutdown().await;
    control.wait().await;
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (_server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut ctx: Context = Context::default();
    let mut hook: RequestErrorHook = RequestErrorHook::default();
    hook.set_response_status_code(HttpStatus::BadRequest.code())
        .set_content_type(ContentType::format_content_type_with_charset(
            APPLICATION_JSON,
            UTF8,
        ))
        .set_response_body(String::from("bad request"));
    assert_eq!(hook.get_response_status_code(), 400);
    let status: Status = hook.handle(&mut stream, &mut ctx).await;
    assert_eq!(status, Status::Reject);
}

#[tokio::test]
async fn test_request_error_hook_handles_timeout_and_other_errors() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (mut server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut timeout_ctx: Context = Context::default();
    let mut timeout_hook: RequestErrorHook = RequestErrorHook::default();
    timeout_hook
        .set_response_status_code(HttpStatus::RequestTimeout.code())
        .set_content_type(ContentType::format_content_type_with_charset(
            APPLICATION_JSON,
            UTF8,
        ))
        .set_response_body(String::from("timeout"));
    assert_eq!(timeout_hook.get_response_status_code(), 408);
    assert_eq!(
        timeout_hook.handle(&mut stream, &mut timeout_ctx).await,
        Status::Continue
    );
    let mut large_ctx: Context = Context::default();
    let mut large_hook: RequestErrorHook = RequestErrorHook::default();
    large_hook
        .set_response_status_code(HttpStatus::PayloadTooLarge.code())
        .set_content_type(ContentType::format_content_type_with_charset(
            APPLICATION_JSON,
            UTF8,
        ))
        .set_response_body(String::from("payload too large"));
    assert_eq!(large_hook.get_response_status_code(), 413);
    assert_eq!(
        large_hook.handle(&mut stream, &mut large_ctx).await,
        Status::Continue
    );
    drop(stream);
    let mut wire: Vec<u8> = Vec::new();
    let _read: usize = server_tcp.read_to_end(&mut wire).await.expect("read");
    let wire_text: String = String::from_utf8_lossy(&wire).to_string();
    assert!(wire_text.contains("408"));
    assert!(wire_text.contains("413"));
}
