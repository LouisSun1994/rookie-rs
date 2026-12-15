# q14：gate 與內部串流

檔案：這題一個 binary 扮演兩個角色，用第一個參數決定

```
src/bin/q14_gateway/
├── main.rs      # 進入點：讀參數，決定跑 room 還是 gate
├── room.rs      # 內部 server：gRPC 雙向串流
└── gate.rs      # 對外 server：WebSocket，把訊息轉給 room
proto/relay.proto   # 兩個角色之間的介面
build.rs            # 編譯前把 .proto 轉成 Rust 程式碼
```

`proto/` 和 `build.rs` 放在 `Cargo.toml` 旁邊，不是 `src/bin/` 底下。

接在 [q13](q13_room.md) 之後：q13 的玩家和房間在同一個 process 裡。這題把它們拆成兩個 process。

## 背景

client 用 WebSocket 連到 gate。gate 不懂訊息的內容，只負責把它轉給後面的 room，再把 room 的回覆送回對的 client。

gate 和 room 之間只開一條 gRPC 雙向串流（bidirectional streaming，兩邊都能隨時送訊息的一條長連線）。一百個 client 的訊息全部走這一條，所以每則訊息都要帶上「我是哪條連線」。

```bash
cargo run --bin q14_gateway -- room
cargo run --bin q14_gateway -- gate 8080
```

## 準備

這題第一次用到 build script（建置腳本，`build.rs`）：cargo 在編譯這個 package 之前先編譯並執行它。

```bash
cargo add tonic tonic-prost prost tokio-stream futures-util
cargo add axum --features ws
cargo add --build tonic-prost-build
```

build script 會呼叫 `protoc`。先確認 `protoc --version` 有輸出，沒有的話 macOS 用 `brew install protobuf`。

`build.rs`：

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_prost_build::compile_protos("proto/relay.proto")?;
    Ok(())
}
```

`proto/relay.proto`：

```proto
syntax = "proto3";
package relay;

service Relay {
  // 一台 gate 對 room 只開一條，所有 client 的訊息都走這一條
  rpc Session(stream Up) returns (stream Down);
}

enum Kind {
  KIND_UNSPECIFIED = 0;
  KIND_OPEN = 1;  // 有 client 連上
  KIND_DATA = 2;  // client 送來的內容
  KIND_CLOSE = 3; // client 斷線
}

// gate → room
message Up {
  uint64 conn_id = 1;
  Kind kind = 2;
  bytes data = 3; // 只有 KIND_DATA 會用到，gate 不解讀
}

// room → gate
message Down {
  repeated uint64 conn_ids = 1; // 要送給哪幾條連線
  bytes data = 2;
}
```

程式裡這樣把產生出來的程式碼接進來：

```rust
pub mod relay {
    tonic::include_proto!("relay"); // 參數是 .proto 裡的 package 名稱，不是檔名
}
```

產生出來的檔案叫 `relay.rs`，放在 `target/` 底下，位置隨 cargo 版本不同，`cargo build` 之後用 `find target -name relay.rs` 找。**動手寫之前先打開它**，找到 `relay_server` 和 `relay_client` 兩個 module，後面的題目都以它為準。

client 用瀏覽器就夠了。開一個 `about:blank` 分頁，在 console 貼上：

```js
const ws = new WebSocket('ws://127.0.0.1:8080/ws');
ws.onmessage = async (e) => console.log(await e.data.text());
ws.onclose = () => console.log('closed');
// 連上之後
ws.send('hi');
```

## 第一階段：room

1. `main.rs` 讀第一個參數：`room` 跑 room，`gate <port>` 跑 gate，其他情況把用法印到 stderr、結束代碼 `2`。兩個角色啟動時都印出 `std::process::id()`，實驗會用到。

2. room 用 tonic 監聽 `127.0.0.1:50051`，實作 `Relay` 這個 trait。每一條 `Session` 串流代表一台 gate。

3. room 的狀態照 q13 的寫法，由一個 task 獨占：目前有哪些 gate、每台 gate 上有哪些 `conn_id`、要送 `Down` 給某台 gate 時用哪個 `mpsc::Sender`。處理 `Session` 的 task 只負責把收到的 `Up` 轉給它。

4. 行為：
   - `KIND_OPEN`：記下這條連線，對其他所有連線送出 `<gate 編號>/<conn_id> 加入`
   - `KIND_DATA`：把 `data` 原封不動送給其他所有連線，不送回給自己
   - `KIND_CLOSE`：移除這條連線，對其他所有連線送出 `<gate 編號>/<conn_id> 離開`
   - 一條 `Session` 串流結束：把那台 gate 上的連線全部當作離開
   - 同一台 gate 上的多個收件人，合成一則 `Down`

## 第二階段：gate

5. gate 用 axum 監聽 `127.0.0.1:<port>`，路徑 `/ws` 接受 WebSocket。

6. gate 啟動時連上 room，開一條 `Session` 串流。送出去的那一半用 `mpsc::channel` 加 `tokio_stream::wrappers::ReceiverStream`。

7. 轉發表由一個 task 獨占：`conn_id` 對應到那條連線的 `mpsc::Sender`。這個 task 收三種事：有連線註冊、有連線註銷、room 送來一則 `Down`。收到 `Down` 就依 `conn_ids` 把 `data` 放進各連線的佇列。

8. 每條 WebSocket 連線一個 task：
   - 拿一個沒用過的 `conn_id`，向轉發表註冊，送出 `KIND_OPEN`
   - 用 `select!` 同時等兩件事：client 送來一個 frame（轉成 `KIND_DATA`），或自己的佇列來了一則要送給 client 的資料（用 binary frame 送出）
   - 連線結束：送出 `KIND_CLOSE`，向轉發表註銷

9. 每條連線的佇列上限 32。轉發表放不進去（佇列滿了）就把那條連線斷掉，不准等它。

## 第三階段：兩台 gate 與重連

10. 同時跑 `gate 8080` 和 `gate 8081`。連在 8080 的 client 和連在 8081 的 client 要能互相收到訊息。

11. room 斷線時 gate 不結束、不斷開 client，每 1 秒重試一次。連回去之後，對手上每一條還活著的連線重送一次 `KIND_OPEN`。

## 限制

- 不准出現 `unsafe`
- gate 不准解讀 `data` 的內容
- 轉發表和 room 的狀態不准放進 `Arc<Mutex<…>>`；產生 `conn_id` 可以用 `AtomicU64`
- 所有 channel 都有上限
- 轉發表把資料放進連線佇列時只能用 `try_send`，不准 `send(…).await`（實驗除外）

## 實驗

每個都先預測，再試。預測和結果直接寫在各實驗下面。

### 實驗 A

加完 `build.rs` 之後執行 `cargo run --bin q01_collatz` 兩次。
然後只改 `proto/relay.proto` 裡的一行註解，再執行一次。
觀察哪幾次有重新編譯

**預測**：

**結果**：

### 實驗 B

讓 gate 上 `conn_id` 最小的那條連線變慢：每次要送 frame 給 client 之前先 `tokio::time::sleep` 10 秒。
從另一個 client 連續送一千則訊息：`for (let i = 0; i < 1000; i++) ws.send('m' + i)`。
開第三個 client 觀察它收不收得到。
然後把轉發表的 `try_send` 換成 `send(…).await`，重做一次

**預測**：

**結果**：

### 實驗 C

兩個 client 連著的時候，Ctrl-C 關掉 room，等五秒再啟動

**預測**：

**結果**：

### 實驗 D

兩台 gate 各連一個 client 的時候，Ctrl-C 關掉其中一台 gate

**預測**：

**結果**：

### 實驗 E

在同一台 gate 上開十個 client。用 `lsof -nP -i -a -p <pid>` 看 gate 這個 process 有幾條 TCP 連線，哪幾條是對 room 的

**預測**：

**結果**：

## 問題

回答直接寫在各題下面。

### 問題 1

實驗 A：build script 是誰執行的，在「編譯 q01」之前還是之後？q01 沒有用到 gRPC，為什麼也受影響？第三次為什麼重新編譯，cargo 怎麼知道要重跑？對照 [經驗 03](../../experiences/03-game-engine-ecs-bevy.md) §11、§12 的建置流程，build script 插在哪一步。

**回答**：

### 問題 2

打開產生出來的 `relay.rs`。`trait Relay` 的 `session` 方法，參數 `Request<Streaming<Up>>` 和回傳的 `Self::SessionStream` 各代表串流的哪一半？`SessionStream` 的 bound 為什麼有 `Send` 和 `'static`？這和 q13 問題 2 是不是同一條規則？

**回答**：

### 問題 3

`Up.kind` 在產生出來的 struct 裡是什麼型別？為什麼不是 `Kind`？對方送來一個你不認得的數字時，你的程式在哪一行發現，發現之後做什麼？

**回答**：

### 問題 4

一百個 client 的訊息走同一條串流。room 回來的 `Down` 怎麼找到對的 WebSocket？這張對照表存在哪個 task 手上？連線 task 為什麼不直接讀那條串流？

**回答**：

### 問題 5

實驗 B：`try_send` 和 `send(…).await` 兩個版本，那條慢連線各自影響到誰？以 `send(…).await` 的版本為例，從「慢連線的佇列滿了」開始，寫出壓力一路往回傳的每一站，直到另一台 gate 上的 client。

**回答**：

### 問題 6

實驗 C：room 不在的那五秒，client 送來的訊息 gate 可以丟掉、排隊，或把 client 斷線。你選哪一種，代價是什麼？room 重啟之後為什麼需要重送 `KIND_OPEN`？

**回答**：

### 問題 7

實驗 E：十個 client 對應幾條對 room 的 TCP 連線？如果改成每個 client 各開一條 `Session` 串流，TCP 連線數會變嗎？為什麼？

**回答**：

### 問題 8

寫出完整時間軸：「連在 8080 的 client A 送出一則訊息」到「連在 8081 的 client B 的 console 印出它」。
每一行標明：哪個 process、哪個 task、訊息此刻在哪個佇列或哪條連線上。

**回答**：

## 交卷

commit 之後說「複盤 q14」。
