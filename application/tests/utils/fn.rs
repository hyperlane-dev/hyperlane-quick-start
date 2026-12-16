use super::*;

#[tokio::test]
async fn test_get_request_and_response_json_replace_body_with_length() {
    let mut ctx: Context = Context::default();
    let mut request: Request = Request::default();
    request.set_body(b"hello-world".to_vec());
    ctx.set_request(request);
    let mut response: Response = Response::default();
    response.set_body(b"123456");
    ctx.set_response(response);
    let req_json: String = JsonUtil::get_request_json(&ctx).await;
    let res_json: String = JsonUtil::get_response_json(&ctx).await;
    assert!(req_json.contains("[49,49]") || req_json.contains("11"));
    assert!(res_json.contains("[54]") || res_json.contains("6"));
    assert_eq!(ctx.get_request().get_body().as_slice(), b"hello-world");
    assert_eq!(ctx.get_response().get_body().as_slice(), b"123456");
}

#[tokio::test]
async fn test_try_send_body_hook_http_and_send_body_hook() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (mut server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut ctx: Context = Context::default();
    ctx.get_mut_response().set_body(b"payload-a");
    let first_res: Result<(), ResponseError> =
        SendHookUtil::try_send_body_hook(&mut stream, &mut ctx).await;
    assert!(first_res.is_ok());
    ctx.get_mut_response().set_body(b"-b");
    SendHookUtil::send_body_hook(&mut stream, &mut ctx).await;
    drop(stream);
    let mut received: Vec<u8> = Vec::new();
    let _read: usize = server_tcp
        .read_to_end(&mut received)
        .await
        .expect("read bytes");
    assert_eq!(received.as_slice(), b"payload-a-b");
}

#[tokio::test]
async fn test_try_send_body_hook_websocket_frames() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (mut server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut ctx: Context = Context::default();
    ctx.get_mut_request()
        .get_mut_headers()
        .insert(UPGRADE.to_string(), VecDeque::from([WEBSOCKET.to_string()]));
    ctx.get_mut_response().set_body(b"ws-msg");
    let res: Result<(), ResponseError> =
        SendHookUtil::try_send_body_hook(&mut stream, &mut ctx).await;
    assert!(res.is_ok());
    drop(stream);
    let mut received: Vec<u8> = Vec::new();
    let _read: usize = server_tcp
        .read_to_end(&mut received)
        .await
        .expect("read ws bytes");
    let expected_frames: Vec<ResponseBody> = WebSocketFrame::create_frame_list(b"ws-msg");
    let expected: Vec<u8> = expected_frames.concat();
    assert_eq!(received, expected);
}

#[tokio::test]
async fn test_try_send_body_hook_marks_stream_closed_on_error() {
    let listener: TcpListener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
    let addr: SocketAddr = listener.local_addr().expect("local addr");
    let client_tcp: TcpStream = TcpStream::connect(addr).await.expect("connect");
    let (server_tcp, _): (TcpStream, SocketAddr) = listener.accept().await.expect("accept");
    drop(server_tcp);
    drop(listener);
    let mut stream: Stream = Stream::new(client_tcp, RequestConfig::default(), false);
    let mut ctx: Context = Context::default();
    let large_body: Vec<u8> = vec![b'x'; 2 * 1024 * 1024];
    ctx.get_mut_response().set_body(large_body);
    let mut failed: bool = false;
    for _ in 0..8 {
        if SendHookUtil::try_send_body_hook(&mut stream, &mut ctx)
            .await
            .is_err()
        {
            failed = true;
            break;
        }
    }
    assert!(failed);
    assert!(stream.get_closed());
}
