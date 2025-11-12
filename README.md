# Rust 라이브러리 없이 구현 연습

이 프로젝트는 Rust를 사용하여 자료구조, 알고리즘, 네트워킹 개념을 **라이브러리 없이 직접 구현**하는 학습 프로젝트입니다.

## 🎯 목표

- 자료구조와 알고리즘의 내부 동작 원리 이해
- Rust의 소유권, 빌림, 라이프타임 개념 실습
- 메모리 관리와 성능 최적화 경험
- 네트워킹 프로토콜의 저수준 구현 학습

## 📦 프로젝트 구조

```
src/
├── main.rs              # 데모 코드
├── data_structures/     # 자료구조 구현
│   ├── linked_list.rs   # 단방향 링크드 리스트
│   ├── stack.rs         # 스택 (LIFO)
│   ├── queue.rs         # 큐 (FIFO)
│   ├── binary_tree.rs   # 이진 탐색 트리
│   └── hash_map.rs      # 해시맵 (체이닝)
├── algorithms/          # 알고리즘 구현
│   ├── sorting.rs       # 정렬 알고리즘
│   ├── searching.rs     # 검색 알고리즘
│   └── graph.rs         # 그래프 알고리즘
└── networking/          # 네트워킹 구현
    ├── tcp.rs           # TCP 서버/클라이언트
    ├── http.rs          # HTTP 파서
    └── websocket.rs     # WebSocket 프로토콜
```

## 🔧 구현된 기능

### 1️⃣ 자료구조 (Data Structures)

#### LinkedList (링크드 리스트)
- `push_front()`: O(1) - 맨 앞에 삽입
- `pop_front()`: O(1) - 맨 앞에서 제거
- `peek()`: O(1) - 맨 앞 요소 참조

```rust
let mut list = LinkedList::new();
list.push_front(3);
list.push_front(2);
list.push_front(1);
assert_eq!(list.pop_front(), Some(1));
```

#### Stack (스택)
- `push()`: O(1) - 추가
- `pop()`: O(1) - 제거
- `peek()`: O(1) - 최상단 참조

```rust
let mut stack = Stack::new();
stack.push(10);
stack.push(20);
assert_eq!(stack.pop(), Some(20));
```

#### Queue (큐)
- `enqueue()`: O(1) - 뒤에 추가
- `dequeue()`: O(1) - 앞에서 제거
- `peek()`: O(1) - 맨 앞 참조

```rust
let mut queue = Queue::new();
queue.enqueue("first");
queue.enqueue("second");
assert_eq!(queue.dequeue(), Some("first"));
```

#### BinaryTree (이진 탐색 트리)
- `insert()`: O(log n) 평균 - 삽입
- `search()`: O(log n) 평균 - 검색
- `inorder()`, `preorder()`, `postorder()`: 순회
- `height()`: 트리 높이 계산

```rust
let mut tree = BinaryTree::new();
tree.insert(5);
tree.insert(3);
tree.insert(7);
assert!(tree.search(&5));
```

#### HashMap (해시맵)
- `insert()`: O(1) 평균 - 삽입/수정
- `get()`: O(1) 평균 - 조회
- `remove()`: O(1) 평균 - 제거
- 체이닝 방식으로 충돌 해결
- 자동 리사이징 (load factor: 0.75)

```rust
let mut map = HashMap::new();
map.insert("key", "value");
assert_eq!(map.get(&"key"), Some(&"value"));
```

### 2️⃣ 알고리즘 (Algorithms)

#### 정렬 알고리즘 (Sorting)

| 알고리즘 | 시간 복잡도 (평균) | 시간 복잡도 (최악) | 공간 복잡도 | 안정성 |
|---------|-------------------|-------------------|------------|--------|
| Bubble Sort | O(n²) | O(n²) | O(1) | 안정 |
| Selection Sort | O(n²) | O(n²) | O(1) | 불안정 |
| Insertion Sort | O(n²) | O(n²) | O(1) | 안정 |
| Quick Sort | O(n log n) | O(n²) | O(log n) | 불안정 |
| Merge Sort | O(n log n) | O(n log n) | O(n) | 안정 |
| Heap Sort | O(n log n) | O(n log n) | O(1) | 불안정 |

```rust
let mut arr = vec![64, 34, 25, 12, 22, 11, 90];
quick_sort(&mut arr);
assert_eq!(arr, vec![11, 12, 22, 25, 34, 64, 90]);
```

#### 검색 알고리즘 (Searching)

- **Linear Search**: O(n) - 선형 검색
- **Binary Search**: O(log n) - 이진 검색 (정렬된 배열)
- **Jump Search**: O(√n) - 점프 검색
- **Interpolation Search**: O(log log n) - 보간 검색

```rust
let arr = vec![11, 12, 22, 25, 34, 64, 90];
assert_eq!(binary_search(&arr, &25), Some(3));
```

#### 그래프 알고리즘 (Graph)

- **DFS** (깊이 우선 탐색): 재귀 및 반복 버전
- **BFS** (너비 우선 탐색): 큐 기반
- **사이클 감지**: 방향 그래프에서 사이클 탐지
- **위상 정렬**: DAG에서 위상 순서 계산

```rust
let mut graph = Graph::new(5);
graph.add_edge(0, 1);
graph.add_edge(0, 2);

let dfs_result = graph.dfs(0);
let bfs_result = graph.bfs(0);
```

### 3️⃣ 네트워킹 (Networking)

#### TCP 통신

**TcpEchoServer** - 에코 서버 구현
```rust
let server = TcpEchoServer::bind("127.0.0.1:8080")?;
server.run()?; // 클라이언트 연결 대기
```

**TcpClient** - TCP 클라이언트
```rust
let mut client = TcpClient::connect("127.0.0.1:8080")?;
let response = client.send_and_receive("Hello")?;
```

**MessageFramer** - 메시지 프레이밍
- 길이 접두사를 사용한 메시지 경계 구분
- 네트워크 패킷 단편화 문제 해결

```rust
let message = b"Hello, World!";
let framed = MessageFramer::frame(message); // 4-byte 길이 + 데이터
```

#### HTTP 프로토콜

**HttpRequest** - HTTP 요청 파싱 및 생성
```rust
let raw = b"GET /api/users HTTP/1.1\r\nHost: example.com\r\n\r\n";
let request = HttpRequest::parse(raw)?;
println!("Method: {}, Path: {}", request.method.as_str(), request.path);
```

**HttpResponse** - HTTP 응답 생성
```rust
let mut response = HttpResponse::ok();
response.set_json_body(r#"{"status": "success"}"#.to_string());
let bytes = response.to_bytes();
```

지원 메서드: GET, POST, PUT, DELETE, HEAD, OPTIONS, PATCH

#### WebSocket 프로토콜 (RFC 6455)

**WebSocketFrame** - 프레임 생성 및 파싱
```rust
let frame = WebSocketFrame::text("Hello, WebSocket!".to_string(), false);
let bytes = frame.to_bytes();
```

**WebSocketServer** - WebSocket 서버
```rust
let server = WebSocketServer::bind("127.0.0.1:8080")?;
server.run(|mut conn| {
    let msg = conn.receive_text()?;
    println!("받은 메시지: {}", msg);
    conn.send_text(&format!("Echo: {}", msg))?;
    Ok(())
})?;
```

**WebSocketConnection** - WebSocket 클라이언트
```rust
let mut client = WebSocketConnection::connect("127.0.0.1:8080")?;
client.send_text("Hello Server!")?;
let response = client.receive_text()?;
```

**구현 사항:**
- HTTP Upgrade 핸드셰이크 (Sec-WebSocket-Key/Accept)
- 프레임 파싱 및 생성 (Opcode, Masking, FIN bit)
- SHA-1 해시 알고리즘 (처음부터 구현)
- Base64 인코딩/디코딩
- Text/Binary/Ping/Pong/Close 프레임 지원
- 클라이언트 마스킹 지원

## 🚀 실행 방법

```bash
# 프로젝트 빌드
cargo build

# 실행
cargo run

# 테스트 실행
cargo test

# 특정 모듈 테스트
cargo test data_structures
cargo test algorithms
cargo test networking
```

## 📝 학습 포인트

### Rust 특화 개념

1. **소유권 (Ownership)**
   - 각 자료구조에서 데이터의 소유권을 어떻게 관리하는지 이해
   - `Box`, `Option`, raw pointer 사용 예제

2. **빌림 (Borrowing)**
   - 불변 참조와 가변 참조의 활용
   - 라이프타임 명시적 표현

3. **제네릭 (Generics)**
   - `<T: Ord>`, `<T: PartialEq>` 등 트레이트 바운드
   - 타입 안전성 보장

4. **패턴 매칭**
   - `match`, `if let` 활용
   - `Option`, `Result` 에러 처리

### 성능 최적화

- 시간 복잡도와 공간 복잡도 분석
- 캐시 효율성 고려
- 메모리 할당 최소화

### 네트워킹 기초

- TCP 소켓 프로그래밍
- HTTP 프로토콜 구조
- 메시지 프레이밍과 패킷 처리

## 🧪 테스트

각 모듈마다 단위 테스트가 포함되어 있습니다:

```bash
# 모든 테스트 실행
cargo test

# 상세 출력
cargo test -- --nocapture

# 특정 테스트만 실행
cargo test test_quick_sort
```

## 📚 다음 단계

- [ ] 더 복잡한 자료구조 (Red-Black Tree, B-Tree)
- [ ] 동적 프로그래밍 알고리즘
- [ ] 최단 경로 알고리즘 (Dijkstra, A*)
- [ ] HTTP 서버 구현
- [ ] 비동기 I/O (async/await 없이)
- [ ] 커스텀 메모리 할당자

## 🤝 기여

이 프로젝트는 학습 목적으로 만들어졌습니다. 개선 사항이나 추가하고 싶은 기능이 있다면 자유롭게 기여해주세요!

## 📄 라이선스

MIT License - 자유롭게 사용, 수정, 배포 가능합니다.

## ⚠️ 주의사항

이 구현들은 **학습 목적**으로 만들어졌습니다. 프로덕션 환경에서는 검증된 표준 라이브러리를 사용하세요:

- 자료구조: `std::collections`
- 네트워킹: `std::net`, `tokio`, `async-std`
- HTTP: `hyper`, `reqwest`

---

**Happy Coding! 🦀**
