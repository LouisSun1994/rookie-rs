# q13：房間 actor

檔案：[`src/bin/q13_room.rs`](../src/bin/q13_room.rs)

接在 [q11](q11_parallel.md) 和 [q12](q12_chat.md) 之後：q11 用 `Arc<Mutex<T>>` 讓多條 thread 共用一份資料，q12 每條連線一個 task。這題換一種做法。

## 背景

多人即時 server 的「房間」有一份大家都會改的狀態：怪物的血量、每個玩家的金幣。

這題不用鎖。狀態只屬於一個 task，其他 task 想讀或改，只能送訊息給它、等它回覆。這種寫法叫 actor（各自擁有狀態、只靠訊息溝通的執行單位）。

每個玩家 task 自己記一本帳，房間也記一本。程式結束前兩本帳要對得起來，對不起來就是 bug。

## 資料

```rust
use std::collections::HashMap;
use tokio::sync::{mpsc, oneshot};

type PlayerId = u32;
type MonsterId = u64;

struct Monster {
    hp: i64,
    reward: i64, // 擊殺的人拿到的金幣
}

struct Player {
    coins: i64,
}

// 房間 task 獨占的狀態
struct Room {
    players: HashMap<PlayerId, Player>,
    monsters: HashMap<MonsterId, Monster>,
    next_monster_id: MonsterId,
    // 房間這一本帳
    total_bet: i64,
    total_reward: i64,
    kills: u64,
}

#[derive(Debug, PartialEq)]
enum AttackResult {
    Hit { hp_left: i64 },
    Kill { reward: i64 },
    Rejected(RejectReason),
}

#[derive(Debug, PartialEq)]
enum RejectReason {
    NoSuchPlayer,
    NoSuchMonster, // 不存在，或已經被打死
    BadBet,        // bet <= 0
    NotEnoughCoins,
    Overflow,
}

enum Msg {
    Join { player: PlayerId, coins: i64 },
    // 回傳離開時身上的金幣；玩家不在房間裡就是 None
    Leave { player: PlayerId, reply: oneshot::Sender<Option<i64>> },
    Monsters { reply: oneshot::Sender<Vec<MonsterId>> },
    Attack { player: PlayerId, monster: MonsterId, bet: i64, reply: oneshot::Sender<AttackResult> },
}
```

亂數沿用 q11 的產生器，每個 task 各自持有一個，種子固定所以每次的數列相同：

```rust
struct Lcg(u64);

impl Lcg {
    // 回傳 0..n 之間的數
    fn below(&mut self, n: u64) -> u64 {
        // 刻意讓它溢位繞回，所以用 wrapping_*
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (self.0 >> 33) % n
    }
}
```

## 要做的事

1. 攻擊規則寫成 `Room` 的同步方法，不是 `async`：
   ```rust
   impl Room {
       fn attack(&mut self, player: PlayerId, monster: MonsterId, bet: i64) -> AttackResult
   }
   ```
   - 檢查順序照 `RejectReason` 由上到下
   - 通過檢查：玩家金幣減 `bet`，怪物血量減 `bet`，`total_bet` 加 `bet`
   - 血量還大於 0：回 `Hit`
   - 血量小於等於 0：把怪物從 `monsters` 移除，玩家金幣加 `reward`，`total_reward` 加 `reward`，`kills` 加一，回 `Kill`
   - 多打的部分不退還

2. `fn spawn_room(capacity: usize) -> (RoomHandle, tokio::task::JoinHandle<Room>)`：建一個有上限的 `mpsc::channel(capacity)`，`tokio::spawn` 房間 task。

3. 房間 task 用 `tokio::select!` 同時等兩件事：
   - 收件匣來了一則 `Msg`：處理它，有 `reply` 的就回覆
   - `tokio::time::interval` 每 10 毫秒響一次：怪物不到 8 隻就補到 8 隻。血量是 `50 + lcg.below(201)`，`reward` 是血量的九成（整數除法）

   收件匣回傳 `None`（所有 `RoomHandle` 都被 drop）時跳出迴圈，把 `Room` 當作 task 的回傳值交出去。

4. `RoomHandle` 包住 `mpsc::Sender<Msg>`，可以 `Clone`。提供 `join`、`leave`、`monsters`、`attack` 四個 `async` 方法，每個方法自己建 `oneshot`、送出 `Msg`、等回覆。房間不在了（送不出去，或等不到回覆）要回 `Err`，不准 `unwrap`。

5. `main`：
   - `spawn_room(64)`
   - 開 8 個玩家 task，編號 1 到 8，各自帶 10000 金幣 `join`
   - 每個玩家呼叫 `attack` 2000 次：先拿怪物清單；清單是空的就 `tokio::time::sleep` 1 毫秒後重拿（不算次數）；用自己的 `Lcg`（種子是玩家編號）從清單挑一隻，`bet` 是 `1 + lcg.below(10)`
   - 玩家依回覆記自己的帳：被接受的 `bet` 總和、拿到的 `reward` 總和、`Kill` 次數
   - 打完後 `leave`，把自己的帳和離開時的金幣當作 task 的回傳值

6. 對帳。`main` 等 8 個玩家都結束，drop 掉自己手上的 `RoomHandle`，再 `.await` 房間的 `JoinHandle` 拿回 `Room`，用 `assert_eq!` 確認：
   - 8 個玩家的 `bet` 總和等於 `room.total_bet`
   - 8 個玩家的 `reward` 總和等於 `room.total_reward`
   - 8 個玩家的 `Kill` 次數總和等於 `room.kills`
   - 每個玩家離開時的金幣等於 `10000 - 自己的 bet 總和 + 自己的 reward 總和`
   - `room.players` 是空的

7. `main` 一開始印出 `std::process::id()`，實驗會用到。

## 限制

- 不准出現 `unsafe`、`Arc`、`Mutex`、`RwLock`（實驗除外）
- 只有房間 task 能碰 `Room`；其他 task 只能透過 `RoomHandle`
- 金幣和血量的加減一律用 `checked_*`，溢位回 `Rejected(Overflow)`，不准 panic
- channel 一律有上限（實驗除外）

## 實驗

每個都先預測，再試。預測和結果直接寫在各實驗下面。

### 實驗 A

加一個不需要回覆的 `Msg::Ping`，房間每處理一個就 `tokio::time::sleep` 1 毫秒。
另開一個 task 連續送一百萬個 `Ping`，送完印一行。
先用 `mpsc::channel(64)`，再換成 `mpsc::unbounded_channel()`。
各跑十秒就可以 Ctrl-C，期間用 `ps -o rss= -p <pid>` 看 process 佔用的記憶體

**預測**：

**結果**：

### 實驗 B

讓房間在處理第 100 次 `Attack` 時 `panic!`

**預測**：

**結果**：

### 實驗 C

房間處理每次 `Attack` 前先 `tokio::time::sleep` 2 毫秒。
玩家把 `attack` 包進 `tokio::time::timeout`，只等 1 毫秒；逾時就當作這次沒發生，不記帳，繼續下一次

**預測**：

**結果**：

### 實驗 D

保留實驗 A 的 `Ping`（`mpsc::channel(64)`，但房間處理 `Ping` 時不 sleep），改成開 4 個 task，各自無限迴圈送 `Ping`。
房間記下補怪物的分支執行了幾次；每處理十萬個 `Ping`，印出這個次數和經過的時間。
在 `select!` 的第一行加 `biased;`，把收件匣的分支放在最前面；再把 `biased;` 拿掉，各跑十秒

**預測**：

**結果**：

### 實驗 E

不用 actor：把 `Room` 放進 `Arc<std::sync::Mutex<Room>>`，玩家 task 直接 `lock()` 之後呼叫同一個 `Room::attack`，補怪物的 task 也自己 `lock()`。
對帳照做，量兩種寫法各自跑完的時間

**預測**：

**結果**：

## 問題

回答直接寫在各題下面。

### 問題 1

這題沒有 `Arc` 也沒有 `Mutex`，8 個玩家 task 卻都改得到同一份金幣和血量。「同一時間只有一個人在改」是誰保證的？和 q11 版本 A 的保證方式差在哪裡？

**回答**：

### 問題 2

`Msg` 要能送進 channel，`Room` 要能從 `JoinHandle` 拿回來，各需要滿足什麼條件？如果在 `Msg` 裡放一個 `Rc<i64>`，編譯器會在哪一行擋下來，抱怨的是哪個型別？

**回答**：

### 問題 3

實驗 A：有上限的時候，送 `Ping` 的 task 停在哪一行？它此刻在不在任何佇列裡，誰會把它叫醒？沒有上限的時候，那些還沒處理的 `Ping` 放在哪一塊記憶體？

**回答**：

### 問題 4

實驗 B：panic 之後，依序說明這五樣東西各自發生什麼事：`Room` 這個值、還留在 channel 裡的 `Msg`、正在等 `oneshot` 的玩家、之後才呼叫 `attack` 的玩家、房間的 `JoinHandle`。process 為什麼沒有結束？

**回答**：

### 問題 5

實驗 C：哪一條 `assert_eq!` 失敗，差的方向是什麼？房間那邊的 `reply.send(…)` 回傳什麼？玩家放棄等待的那一刻，那次攻擊可能停在哪幾個階段？在哪些階段放棄，兩本帳仍然一致？

**回答**：

### 問題 6

玩家拿到清單之後、送出 `Attack` 之前，那隻怪物被別人打死，於是拿到 `Rejected(NoSuchMonster)`。這是 bug 嗎？如果要保證「清單上有的怪物一定打得到」，要付出什麼代價？

**回答**：

### 問題 7

實驗 D：加了 `biased;` 之後，補怪物的分支每秒執行幾次，和沒加的時候差多少，為什麼？實驗 E：actor 和鎖兩種寫法，如果 `Room::attack` 裡面必須 `.await` 某件事（例如寫資料庫），各自會發生什麼事？

**回答**：

### 問題 8

寫出完整時間軸：「玩家 3 呼叫 `attack`」到「玩家 3 拿到 `Kill`」。
每一行標明：哪個 task、訊息此刻在哪裡（玩家手上、收件匣、房間手上、`oneshot`）、發生什麼事。標出其中哪幾步可能換 thread。

**回答**：

## 交卷

commit 之後說「複盤 q13」。
