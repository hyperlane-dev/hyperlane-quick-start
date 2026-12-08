use super::*;

#[tokio::test]
async fn test_http_request_middleware_allows_http_and_closes_non_http() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (mut server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut http_ctx: Context = Context::default();
    http_ctx.get_mut_request().set_version(HttpVersion::Http1_1);
    let http_hook: HttpRequestMiddleware =
        HttpRequestMiddleware::new(&mut stream, &mut http_ctx).await;
    let http_status: Status = http_hook.handle(&mut stream, &mut http_ctx).await;
    assert_eq!(http_status, Status::Continue);
    assert!(!stream.get_closed());
    let mut unknown_ctx: Context = Context::default();
    unknown_ctx
        .get_mut_request()
        .set_version(HttpVersion::Unknown(String::from("FTP/1.0")));
    let non_http_hook: HttpRequestMiddleware =
        HttpRequestMiddleware::new(&mut stream, &mut unknown_ctx).await;
    let non_http_status: Status = non_http_hook.handle(&mut stream, &mut unknown_ctx).await;
    assert_eq!(non_http_status, Status::Continue);
    assert!(stream.get_closed());
    drop(stream);
    let mut bytes: Vec<u8> = Vec::new();
    let _read: usize = server_tcp.read_to_end(&mut bytes).await.expect("read");
    assert!(!bytes.is_empty());
}

#[tokio::test]
async fn test_cross_header_and_status_code_middlewares() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (_server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut ctx: Context = Context::default();
    let cross: CrossMiddleware = CrossMiddleware::new(&mut stream, &mut ctx).await;
    assert_eq!(cross.handle(&mut stream, &mut ctx).await, Status::Continue);
    assert_eq!(ctx.get_response().get_version(), &HttpVersion::Http1_1);
    assert_eq!(
        ctx.get_response()
            .try_get_header_back(ACCESS_CONTROL_ALLOW_ORIGIN)
            .as_deref(),
        Some(WILDCARD_ANY)
    );
    assert_eq!(
        ctx.get_response()
            .try_get_header_back(ACCESS_CONTROL_ALLOW_METHODS)
            .as_deref(),
        Some(ALL_METHODS)
    );
    assert_eq!(
        ctx.get_response()
            .try_get_header_back(ACCESS_CONTROL_ALLOW_HEADERS)
            .as_deref(),
        Some(WILDCARD_ANY)
    );
    let header_mw: ResponseHeaderMiddleware =
        ResponseHeaderMiddleware::new(&mut stream, &mut ctx).await;
    assert_eq!(
        header_mw.handle(&mut stream, &mut ctx).await,
        Status::Continue
    );
    assert_eq!(
        ctx.get_response().try_get_header_back(SERVER).as_deref(),
        Some(HYPERLANE)
    );
    assert_eq!(
        ctx.get_response()
            .try_get_header_back(CONNECTION)
            .as_deref(),
        Some(KEEP_ALIVE)
    );
    assert!(ctx.get_response().try_get_header_back(TRACE).is_some());
    assert!(ctx.get_response().try_get_header_back("date").is_some());
    assert!(
        ctx.get_response()
            .try_get_header_back(CONTENT_TYPE)
            .unwrap_or_default()
            .contains(TEXT_HTML)
    );
    let status_mw: ResponseStatusCodeMiddleware =
        ResponseStatusCodeMiddleware::new(&mut stream, &mut ctx).await;
    assert_eq!(
        status_mw.handle(&mut stream, &mut ctx).await,
        Status::Continue
    );
    assert_eq!(ctx.get_response().get_status_code(), 200);
}

#[tokio::test]
async fn test_option_method_middleware_filters_get_and_rejects_options() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (mut server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut get_ctx: Context = Context::default();
    get_ctx.get_mut_request().set_method(Method::Get);
    let get_hook: OptionMethodMiddleware =
        OptionMethodMiddleware::new(&mut stream, &mut get_ctx).await;
    assert_eq!(
        get_hook.handle(&mut stream, &mut get_ctx).await,
        Status::Continue
    );
    let mut opt_ctx: Context = Context::default();
    opt_ctx.get_mut_request().set_method(Method::Options);
    let opt_hook: OptionMethodMiddleware =
        OptionMethodMiddleware::new(&mut stream, &mut opt_ctx).await;
    assert_eq!(
        opt_hook.handle(&mut stream, &mut opt_ctx).await,
        Status::Reject
    );
    drop(stream);
    let mut bytes: Vec<u8> = Vec::new();
    let _read: usize = server_tcp.read_to_end(&mut bytes).await.expect("read");
    assert!(!bytes.is_empty());
}

#[tokio::test]
async fn test_upgrade_middleware_handles_websocket_and_skips_plain_http() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (mut server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut plain_ctx: Context = Context::default();
    let plain_hook: UpgradeMiddleware = UpgradeMiddleware::new(&mut stream, &mut plain_ctx).await;
    assert_eq!(
        plain_hook.handle(&mut stream, &mut plain_ctx).await,
        Status::Continue
    );
    assert_ne!(plain_ctx.get_response().get_status_code(), 101);
    let mut ws_ctx: Context = Context::default();
    ws_ctx
        .get_mut_request()
        .get_mut_headers()
        .insert(UPGRADE.to_string(), VecDeque::from([WEBSOCKET.to_string()]));
    ws_ctx.get_mut_request().get_mut_headers().insert(
        SEC_WEBSOCKET_KEY.to_string(),
        VecDeque::from([String::from("dGhlIHNhbXBsZSBub25jZQ==")]),
    );
    let ws_hook: UpgradeMiddleware = UpgradeMiddleware::new(&mut stream, &mut ws_ctx).await;
    assert_eq!(
        ws_hook.handle(&mut stream, &mut ws_ctx).await,
        Status::Continue
    );
    assert_eq!(ws_ctx.get_response().get_status_code(), 101);
    assert_eq!(
        ws_ctx
            .get_response()
            .try_get_header_back(SEC_WEBSOCKET_ACCEPT)
            .as_deref(),
        Some("s3pPLMBiTxaQ9kYGzzhZRbK+xOo=")
    );
    drop(stream);
    let mut bytes: Vec<u8> = Vec::new();
    let _read: usize = server_tcp.read_to_end(&mut bytes).await.expect("read");
    assert!(String::from_utf8_lossy(&bytes).contains("101"));
}

#[tokio::test]
async fn test_send_and_log_response_middlewares() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (mut server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut ws_ctx: Context = Context::default();
    ws_ctx
        .get_mut_request()
        .get_mut_headers()
        .insert(UPGRADE.to_string(), VecDeque::from([WEBSOCKET.to_string()]));
    let send_ws: SendMiddleware = SendMiddleware::new(&mut stream, &mut ws_ctx).await;
    assert_eq!(
        send_ws.handle(&mut stream, &mut ws_ctx).await,
        Status::Continue
    );
    let mut http_ctx: Context = Context::default();
    http_ctx.get_mut_response().set_body(b"hello-send");
    let send_http: SendMiddleware = SendMiddleware::new(&mut stream, &mut http_ctx).await;
    assert_eq!(
        send_http.handle(&mut stream, &mut http_ctx).await,
        Status::Continue
    );
    let log_mw: LogMiddleware = LogMiddleware::new(&mut stream, &mut http_ctx).await;
    assert_eq!(
        log_mw.handle(&mut stream, &mut http_ctx).await,
        Status::Continue
    );
    drop(stream);
    let mut bytes: Vec<u8> = Vec::new();
    let _read: usize = server_tcp.read_to_end(&mut bytes).await.expect("read");
    assert!(String::from_utf8_lossy(&bytes).contains("hello-send"));
}
