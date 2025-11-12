mod data_structures;
mod algorithms;
mod networking;

use data_structures::*;
use algorithms::*;
use networking::*;

fn main() {
    println!("=== Rust 라이브러리 없이 구현 연습 ===\n");

    demo_data_structures();
    demo_algorithms();
    demo_networking_concepts();
}

fn demo_data_structures() {
    println!("📦 자료구조 데모:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    // 링크드 리스트
    let mut list = LinkedList::new();
    list.push_front(3);
    list.push_front(2);
    list.push_front(1);
    println!("✓ LinkedList: {:?}, {:?}, {:?}",
        list.pop_front(), list.pop_front(), list.pop_front());

    // 스택
    let mut stack = Stack::new();
    stack.push(10);
    stack.push(20);
    stack.push(30);
    println!("✓ Stack: {:?}, {:?}, {:?}",
        stack.pop(), stack.pop(), stack.pop());

    // 큐
    let mut queue = Queue::new();
    queue.enqueue("first");
    queue.enqueue("second");
    queue.enqueue("third");
    println!("✓ Queue: {:?}, {:?}, {:?}",
        queue.dequeue(), queue.dequeue(), queue.dequeue());

    // 이진 탐색 트리
    let mut tree = BinaryTree::new();
    tree.insert(5);
    tree.insert(3);
    tree.insert(7);
    tree.insert(1);
    tree.insert(9);
    println!("✓ Binary Tree (inorder): {:?}", tree.inorder());
    println!("  트리 높이: {}", tree.height());

    // 해시맵
    let mut map = HashMap::new();
    map.insert("name", "Rust");
    map.insert("type", "Systems Programming Language");
    println!("✓ HashMap: name = {:?}, type = {:?}",
        map.get(&"name"), map.get(&"type"));

    println!();
}

fn demo_algorithms() {
    println!("🔍 알고리즘 데모:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    // 정렬 알고리즘
    let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
    let original = arr.clone();

    bubble_sort(&mut arr);
    println!("✓ Bubble Sort: {:?} -> {:?}", original, arr);

    arr = vec![64, 34, 25, 12, 22, 11, 90];
    quick_sort(&mut arr);
    println!("✓ Quick Sort:  {:?} -> {:?}", original, arr);

    arr = vec![64, 34, 25, 12, 22, 11, 90];
    merge_sort(&mut arr);
    println!("✓ Merge Sort:  {:?} -> {:?}", original, arr);

    // 검색 알고리즘
    let sorted_arr = vec![11, 12, 22, 25, 34, 64, 90];
    let target = 25;
    println!("✓ Binary Search: {} 찾기 -> 인덱스 {:?}",
        target, binary_search(&sorted_arr, &target));

    // 그래프 알고리즘
    let mut graph = Graph::new(5);
    graph.add_edge(0, 1);
    graph.add_edge(0, 2);
    graph.add_edge(1, 3);
    graph.add_edge(2, 4);

    println!("✓ DFS (0부터 시작): {:?}", graph.dfs(0));
    println!("✓ BFS (0부터 시작): {:?}", graph.bfs(0));

    println!();
}

fn demo_networking_concepts() {
    println!("🌐 네트워킹 개념 데모:");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");

    // HTTP 요청 생성
    let request_raw = b"GET /api/users HTTP/1.1\r\nHost: example.com\r\nUser-Agent: CustomClient/1.0\r\n\r\n";
    match HttpRequest::parse(request_raw) {
        Ok(req) => {
            println!("✓ HTTP 요청 파싱 성공:");
            println!("  메서드: {}", req.method.as_str());
            println!("  경로: {}", req.path);
            println!("  버전: {}", req.version);
            println!("  헤더: {:?}", req.headers);
        }
        Err(e) => println!("✗ HTTP 요청 파싱 실패: {}", e),
    }

    // HTTP 응답 생성
    let mut response = HttpResponse::ok();
    response.set_json_body(r#"{"message": "Hello from Rust!"}"#.to_string());
    println!("\n✓ HTTP 응답 생성:");
    println!("  상태: {}", response);
    println!("  본문 길이: {} bytes", response.body.len());

    // 메시지 프레이밍
    let message = b"Hello, Network!";
    let framed = MessageFramer::frame(message);
    println!("\n✓ 메시지 프레이밍:");
    println!("  원본: {} bytes", message.len());
    println!("  프레임: {} bytes (4 byte 길이 접두사 포함)", framed.len());

    // WebSocket 프레임 생성
    println!("\n✓ WebSocket 프레임 생성:");
    let ws_frame = WebSocketFrame::text("Hello, WebSocket!".to_string(), false);
    let frame_bytes = ws_frame.to_bytes();
    println!("  텍스트 메시지: \"Hello, WebSocket!\"");
    println!("  프레임 크기: {} bytes", frame_bytes.len());
    println!("  FIN: {}, OpCode: {:?}, Masked: {}", ws_frame.fin, ws_frame.opcode, ws_frame.mask);

    // WebSocket 핸드셰이크 키 생성 테스트
    println!("\n✓ WebSocket 핸드셰이크:");
    println!("  클라이언트가 Sec-WebSocket-Key를 생성하고");
    println!("  서버가 Sec-WebSocket-Accept로 응답합니다.");
    println!("  SHA-1 + Base64 인코딩을 사용합니다.");

    println!("\n💡 팁: TCP/WebSocket 서버/클라이언트는 실제 네트워크 연결이 필요합니다.");
    println!("   예제 코드는 src/networking/ 디렉토리를 참고하세요.");
    println!("\n📝 WebSocket 서버 실행 예제:");
    println!("   // 서버");
    println!("   let server = WebSocketServer::bind(\"127.0.0.1:8080\")?;");
    println!("   server.run(|mut conn| {{");
    println!("       let msg = conn.receive_text()?;");
    println!("       conn.send_text(&msg)?;");
    println!("       Ok(())");
    println!("   }})?;");
    println!("\n   // 클라이언트");
    println!("   let mut client = WebSocketConnection::connect(\"127.0.0.1:8080\")?;");
    println!("   client.send_text(\"Hello!\")?;");
    println!("   let response = client.receive_text()?;");

    println!();
}
