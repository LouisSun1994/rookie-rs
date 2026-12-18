# Note 7 — process 的結束：exit、wait、zombie，以及東西怎麼離開一個 process

> 這份筆記記錄的是「`main` 結束之後，回傳的東西去了哪裡」這條線：從 q07 的 `process::exit` 不跑 drop 起步，問到 process 被回收之後結束代碼放在哪、zombie 到底是什麼狀態、為什麼 `main` 不能回傳 `String`、`x=$(./xx)` 拿到的又是什麼。
> 核心收穫是三句話：**process 是兩樣東西**，資源（A）和 kernel 裡的一筆紀錄（B），分兩次收掉；**能「回傳」出 process 的只有一個 0–255 的整數**，它在 A 被拆之前就抄進了 B；**其他所有內容都算輸出**，要在 `exit` 之前寫到 fd，落在第三種東西（C）裡。
>
> 當時定位：🐣–🦀，q07（mini grep）結案後的追問。接 [note 05 §5](05-macos-sandbox-seatbelt-proc-cred.md)（fork / exec 與 process tree）、[note 02 §2](02-tokio-runtime-os-scheduling.md)（thread 狀態與 wait queue）、[q07 問題 2](../execrises/questions/q07_minigrep.md)（shell 在 fork 與 exec 之間改 fd 表）。藍圖 ① process；模式 3（樹狀繼承）。
> 實測環境：Linux（x86-64）。macOS 是同一個模型（kernel 的紀錄叫 `struct proc`，zombie 在 `ps` 裡一樣是 `Z`），但文中的數字和輸出都不是在 macOS 上量的。
> 標「補強」的 blockquote 是整理時加註、這條線上沒有實測或沒有談到的延伸。

---

## 0. 一句話版本

一個 process 是兩樣東西：資源 A（位址空間、fd 表、thread）和 kernel 記憶體裡的一筆紀錄 B（pid、父行程、狀態、結束代碼；正式名稱 PCB）。`exit(n)` 先把 `n` 抄進 B，再拆掉 A；B 留著，等 parent 用 `wait` 讀走才刪，這段「A 沒了、B 還在」的狀態叫 zombie。跨出 process 的「回傳值」只有 B 裡那一個整數；字串、結構都出不去，要交給外面就得在 `exit` 之前 `write` 到 fd，資料落在不屬於任何 process 的 kernel 物件 C（pipe、檔案）裡。

---

## 1. 分層模型（骨架）

```
層            這一層的東西                                         在哪
────────────────────────────────────────────────────────────────────────────
你的程式      main 的回傳值（()、Result、ExitCode）                 user mode，A 裡
std runtime   Termination::report() 把回傳值換成一個整數；沖 stdout   user mode，A 裡
libc          exit(n)：n 放進暫存器，執行 syscall 指令               user mode，A 裡
──────────────────────────── CPU 切到 kernel mode（同一條 thread）─────────────
kernel        B：每個 process 一筆紀錄                              kernel 的記憶體
              C：fd 背後的物件（pipe 緩衝區、檔案、終端機）          kernel 的記憶體
硬體          暫存器帶著 n 過門                                     CPU
```

三個盒子：

| | 是什麼 | 屬於誰 | 活到什麼時候 |
|---|---|---|---|
| A | 位址空間（stack、heap、程式碼）、fd 表、thread | 這個 process | `exit` |
| B | kernel 替這個 process 記的一筆資料（PCB） | 這個 process，但只有 kernel 碰得到 | parent `wait` 讀走 |
| C | pipe 緩衝區、檔案、終端機 | 不屬於任何 process | 還有人開著它 |

A、B、C 是這份筆記的代號，正式名稱在 §2。

---

## 2. process 是兩樣東西：A 和 B

**核心規則**：平常說的「process」是 A 加 B。`exit` 只拆 A。B 由 parent 的 `wait` 刪。

**名稱對照**

| 代號 | 教科書的名字 | Linux | macOS（XNU） |
|---|---|---|---|
| B | PCB，process control block（行程控制區塊），也叫 process descriptor | `struct task_struct` | `struct proc` |
| 所有 B 排成的表 | process table（行程表） | task list | `allproc` |
| A 裡的記憶體 | address space（位址空間） | `struct mm_struct` 管的那些頁 | `vm_map` |
| A 裡的 fd 表 | file descriptor table | `struct files_struct` | `struct filedesc` |
| A 沒了、B 還在 | zombie process，`ps` 裡也叫 defunct | `exit_state = EXIT_ZOMBIE` | `SZOMB` |
| parent `wait` 讀走並刪掉 B | reap（收割） | `release_task()` | |
| parent 先結束的 child | orphan process（孤兒行程） | | |

A 沒有單一的名詞，它是「PCB 指出去的那些資源」的統稱。

**PCB 裡記什麼**：kernel 管一個 process 需要知道的事。

| 類別 | 欄位 | 用來做什麼 |
|---|---|---|
| 身分 | pid、父行程、使用者（`ucred`，note 05 §4） | 認得它、知道誰能管它 |
| 狀態 | 執行中／睡著／zombie | scheduler 決定要不要排它 |
| 暫停時的現場 | 暫存器的值（note 02 §2 的「暫存器快照」），每條 thread 一份 | 下次從原地繼續 |
| 記憶體 | 指向位址空間管理資料的指標 | 知道 stack、heap 在哪 |
| 檔案 | 指向 fd 表的指標 | `write(1, …)` 時查 1 號接到哪 |
| 結束資訊 | 結束代碼 | parent `wait` 時交出去 |

**關鍵細節**

- A、B 的分界是「什麼時候放掉」，不是「放在哪」：

  | 東西 | 實際在哪 | 什麼時候放掉 | 代號 |
  |---|---|---|---|
  | 位址空間的內容（stack、heap、程式碼） | user mode 看得到的記憶體 | `exit` | A |
  | fd 表、位址空間的管理資料（page table） | kernel 的記憶體，PCB 用指標指著 | `exit` | A |
  | PCB 本身 | kernel 的記憶體 | parent `wait` | B |

  fd 表也在 kernel 裡，你的程式手上只有 fd 那個整數。
- Linux 是每條 thread 各有一個 `task_struct`：同一個 process 的 thread 各有自己的暫存器快照和 stack，指向同一份位址空間和 fd 表（note 05 §11）。教科書把每條 thread 一份的那部分另外叫 TCB（thread control block）。這份筆記談的 process 都只有一條 thread，所以不分。
- PCB 是 process 的 metadata（描述資料），但不是檔案：它是 kernel 記憶體裡的一個 struct，在 RAM 裡，重開機就沒了。user mode 的程式沒有任何位址指得到它，只能透過 syscall 請 kernel 代讀代寫。
- 和檔案系統同構：

  | | 內容 | metadata |
  |---|---|---|
  | 檔案 | 資料區塊 | inode：大小、權限、擁有者、資料在哪 |
  | process | 位址空間 | PCB：pid、父行程、狀態、結束代碼、位址空間在哪 |

  zombie 就是「內容刪了、描述還留著」。
- `ps` 列出來的每一行是一筆 PCB。Linux 的 `/proc/<pid>/status` 是你 `read` 的時候 kernel 當場從 `task_struct` 印出來的文字，不是磁碟上的檔案。macOS 沒有 `/proc`。
- 大小差很多：位址空間幾 MB 起跳，PCB 幾 KB。

| 問題 | 答案 |
|---|---|
| process 結束，被回收了嗎 | A 立刻回收，B 還留著 |
| 結束代碼放在哪個記憶體 | B 的 `exit_code` 欄位，kernel 的記憶體 |
| A 都拆了，代碼怎麼還在 | 代碼先抄進 B，才拆 A。它從來不靠 A 保存 |

---

## 3. 三條路：東西怎麼離開一個函式、離開一個 process

**核心規則**：東西要活過 A 被拆，就得在拆之前複製到 A 以外的地方。process 只有兩個這樣的出口。

| | 從哪到哪 | 能傳什麼 | 接的人怎麼拿 |
|---|---|---|---|
| 函式回傳 | 函式 → 呼叫它的函式，都在 A 裡 | 任何型別 | 就是回傳值 |
| 結束代碼 | A → B → parent 的 A | 一個整數，0–255 | `wait`（shell 裡是 `$?`） |
| 輸出 | A → C → 讀的人的 A | 任意多的 byte | `read(fd)`（shell 裡是 `$( )`、`>`、`\|`） |

```
search ──Vec──▶ run ──Vec──▶ main        函式回傳：全在 A 裡，型別不限
                              │
                              ├──println!──▶ fd 1 ──▶ C ──read──▶ 外面     輸出
                              └──exit(n)───▶ B ───────wait──▶ 外面        結束代碼
```

**關鍵細節**

- 函式回傳的限制是借用規則（借用不能比擁有者活得久），和 process、kernel 無關。
- 結束代碼和輸出是兩條平行的路。同一個 child 同時用兩條路往外交東西，互不影響。
- 要交結構，就自己轉成 byte 寫到 fd，對方讀回來解析（例如 JSON 印到 stdout）。

---

## 4. `main` 的回傳值：只能換成一個整數

**核心規則**：`main` 的回傳型別要實作 `Termination`，它只有一個方法：把自己換成結束代碼。

| `main` 回傳型別 | 行不行 | 代碼 |
|---|---|---|
| `()` | ✅ | 0 |
| `ExitCode` | ✅ | 你給的 |
| `Result<(), E>` | ✅ | `Ok` → 0；`Err` → 用 `Debug` 印到 stderr，代碼 1 |
| `Result<ExitCode, E>` | ✅ | `Ok` → 你給的；`Err` → 1 |
| `String` | ❌ | `String: Termination` is not satisfied |
| `Result<String, E>` | ❌ | `Ok` 裡的型別自己也要能換成代碼 |
| `Result<u8, E>` | ❌ | `u8` 只是數字，要包成 `ExitCode::from(7)` |

**關鍵細節**

- 只能是一個整數，原因不在暫存器。暫存器只是搬運工，它也能放位址（`write` 就用它傳「字串在哪」）。原因是鏈上每一站都只有一個整數的位置：`exit` 的參數、B 的欄位、`wait` 交回的值。
- 範圍是一個 byte。實測：

  | 程式做的事 | parent 看到的 `$?` |
  |---|---|
  | `process::exit(256)` | 0 |
  | `process::exit(258)` | 2 |
  | `process::exit(-1)` | 255 |
  | `main` 回傳 `Err(…)` | 1 |
  | `panic!` | 101 |

- 慣例：0 是成功，其他是各種失敗，數字的意思由程式自己定。
- B 記的是「怎麼結束的」，不只代碼。被 signal 殺掉時沒有代碼，記的是 signal 編號。實測被 `SIGKILL`（9）：Rust 的 `status.code()` 是 `None`、`status.signal()` 是 `Some(9)`；shell 把它顯示成 `$?` = 137（128 + 9）。

| | 代碼 | drop |
|---|---|---|
| `std::process::exit(2)` | 2 | 不跑 |
| `main` 裡 `return ExitCode::from(2)` | 2 | 跑 |

---

## 5. zombie：A 沒了、B 還在

**核心規則**：每個 process 結束時都會經過 zombie。差別只在停留多久，由 parent 多快來 `wait` 決定。

zombie 存在的唯一理由：替 parent 保管結束代碼。child 結束時 parent 可能還在忙，代碼要有地方放到 parent 來拿為止。

**親眼看**

```rust
use std::process::Command;
use std::thread::sleep;
use std::time::Duration;

fn ps(pid: u32, label: &str) {
    // 問 kernel：這個 pid 現在的狀態、佔多少記憶體（RSS，單位 KB）
    let out = Command::new("ps")
        .args(["-o", "pid=,stat=,rss=,comm=", "-p", &pid.to_string()])
        .output()
        .unwrap();
    let line = String::from_utf8_lossy(&out.stdout);
    let line = line.trim();
    println!("{label}: {}", if line.is_empty() { "（查不到這個 pid）" } else { line });
}

fn main() {
    // child：睡 1 秒，然後 exit 7
    let mut child = Command::new("sh").args(["-c", "sleep 1; exit 7"]).spawn().unwrap();
    let pid = child.id();

    ps(pid, "t0 child 還在跑        ");
    sleep(Duration::from_secs(2)); // child 已經 exit 了，但 parent 還沒 wait
    ps(pid, "t1 child 結束、還沒 wait");

    let status = child.wait().unwrap(); // parent 來領
    println!("   wait 拿到的結束代碼 = {:?}", status.code());

    ps(pid, "t2 wait 之後           ");
}
```

```
t0 child 還在跑        : 477 S     1948 sh
t1 child 結束、還沒 wait: 477 Z        0 sh
   wait 拿到的結束代碼 = Some(7)
t2 wait 之後           : （查不到這個 pid）
```

| 行 | 狀態 | 記憶體 | A | B |
|---|---|---|---|---|
| t0 | `S`（睡著） | 1948 KB | 在 | 在 |
| t1 | `Z`（zombie） | 0 KB | 沒了 | 在，裡面有 7 |
| t2 | 查不到 | | | 沒了 |

**正常的情況：zombie 只存在一瞬間**

| 誰啟動 child | 什麼時候 `wait` |
|---|---|
| shell 跑一個前景指令 | fork 之後立刻睡在 `wait`，child 一結束就被叫醒去讀 |
| Rust `Command::status()`、`Command::output()` | 函式裡面替你 `wait` 完才回傳 |
| Rust `Command::spawn()` 之後呼叫 `child.wait()` | 你呼叫的那一刻 |

**不正常的情況：parent 還活著，但一直不 `wait`**

實測：parent `spawn` 三個 child，把 `Child` 丟掉，沒有人 `wait`：

```
  477   476 Z        0 sh
  478   476 Z        0 sh
  479   476 Z        0 sh
kill -9 477 的結果：exit status: 0
  477   476 Z        0 sh        ← 還在
```

| 性質 | 說明 |
|---|---|
| 不佔記憶體 | A 已經沒了，RSS 是 0 |
| 佔一個 pid 和 process 表的一格 | B 還在 |
| `kill -9` 沒有用 | 它已經結束了，沒有 thread 可以收 signal。`kill` 回報成功，zombie 原封不動 |
| 會累積 | 每個沒被 `wait` 的 child 留一筆。長時間跑的 server 每個請求 `spawn` 一個又不 `wait`，就一直長 |

Rust 的規則：`Child` 被 drop 的時候**不會 `wait`，也不會殺掉 child**。要收就得自己呼叫 `wait()`、`try_wait()`（不等，只問一次），或一開始就用 `status()` / `output()`。

> **補強**：pid 和 process 表都有上限。zombie 累積到上限，`fork` 會失敗（`EAGAIN`），這台機器或這個使用者就開不出新的 process。這條線上沒有實測。

**誰來清：三種結局**

| 情況 | 誰讀走 B |
|---|---|
| parent 呼叫 `wait` | parent |
| parent 活著、不 `wait` | 沒有人。zombie 一直在 |
| parent 自己結束了 | kernel 把這些 child 改掛到 pid 1 底下，pid 1 負責 `wait` |

第三列實測：parent 結束後立刻查，三個 zombie 的父行程欄位從 parent 的 pid 變成 `1`，狀態還是 `Z`；兩秒後再查，三個都查不到了。所以清掉一個「parent 不肯 `wait`」的 zombie，辦法是讓 parent 結束，不是去殺 zombie。

還在跑的 child 也一樣：parent 先結束，child 的父行程欄位變成 1（實測），它照常跑完，結束時由 pid 1 來讀。這種 child 叫 orphan（孤兒）。

| | zombie | orphan |
|---|---|---|
| 自己的狀態 | 已經結束 | 還在跑 |
| 問題出在 | parent 沒來 `wait` | parent 先結束了 |
| A | 沒了 | 在 |
| 怎麼收場 | parent `wait`，或 parent 結束後由 pid 1 `wait` | 改掛 pid 1，跑完由 pid 1 `wait` |

> **補強**：pid 1 在一般的 Linux 是 systemd、macOS 是 launchd，它們會一直 `wait`。容器裡的 pid 1 是你指定的那支程式；它如果不 `wait` 別人丟下來的 child，容器裡的 zombie 就沒有人收。這是容器常見要多放一個小的 init（Docker 的 `--init`）的原因。這條線上沒有實測。

---

## 6. shell 這一頭：`$?`、`$( )`、`>`、`|`

**核心規則**：shell 拿 child 的東西有兩個管道，對應 §3 的兩個出口。

| 你要的 | 寫法 | 走哪條路 |
|---|---|---|
| child 的結束代碼 | `$?` | `exit` → B → shell `wait` |
| child 印出來的內容 | `x=$(./xx)` | fd 1 → pipe（C）→ shell `read` |

`$( )`、`>`、`|` 是同一招：shell 在 `fork` 之後、`exec` 之前，改 child 的 fd 表第 1 格。

| 寫法 | child 的 fd 1 接到 |
|---|---|
| `./xx` | 終端機（沒改） |
| `./xx > out.txt` | 檔案 |
| `x=$(./xx)` | pipe，另一頭是 shell 自己 |
| `./xx \| grep a` | pipe，另一頭是 `grep` 的 fd 0 |

**關鍵細節**

- `./xx` 四種情況做的事完全一樣：往 1 號 `write`。它不知道另一頭是什麼。`$?` 那條路四種寫法都一樣。
- pipe 是一條 byte 的水管，沒有「第幾次寫入」。三次 `println!` 在另一頭是連續的 `a\nb\nc\n`，`x` 是一整串文字。要分段得自己約定格式，最常見的是一行一筆。
- pipe 的緩衝區有上限（Linux 預設 64 KB）。滿了，寫的那條 thread 睡著，讀的人拿走才被叫醒。資料不會丟，pipe 不會爆；變大的是讀的那一方的記憶體（`x=$(…)` 會把全部累積在 shell 裡）。
- 結果印 stdout、錯誤訊息印 stderr，是因為別人用 `$( )` 接你的時候只接 fd 1。

看結束代碼的寫法：

| 寫法 | `echo` 什麼時候跑 |
|---|---|
| `A ; echo $?` | 一定跑。看代碼用這個 |
| `A && echo $?` | A 的代碼是 0 才跑 |
| `A \|\| echo $?` | A 的代碼不是 0 才跑 |

`$?` 是上一個指令的結束代碼。`$!` 是最近一個背景工作的 pid，不是代碼。

---

## 7. 思維鏈

### A. child 呼叫 `exit(7)`，到 parent 的 `$?` 是 7

| 時間 | 哪條 thread / mode | 跑誰的程式碼 | 發生什麼 | A | B |
|---|---|---|---|---|---|
| t0 | parent / user | shell | `fork` 出 child。kernel 在 child 的 B 寫上「父行程 = parent 的 pid」 | | 建立 |
| t1 | parent / kernel | kernel | parent 呼叫 `wait`，thread 掛上等待佇列，離開 CPU | | |
| t2 | child / user | 你的 `main` → std | `main` 回傳，區域變數逐一 drop。std 把回傳值換成 7，沖 stdout | 在 | 執行中 |
| t3 | child / user | libc | `exit(7)`：7 放進暫存器，執行 syscall 指令 | 在 | |
| t4 | child / kernel | kernel | 把 7（只留最低 8 個 bit）抄進 B 的結束代碼欄位 | 在 | 代碼 = 7 |
| t5 | child / kernel | kernel | 拆 A：位址空間還給系統，每個 fd 關掉 | **沒了** | |
| t6 | child / kernel | kernel | B 的狀態改成 zombie。照 B 的「父行程」欄位，把睡在 `wait` 的 parent 標成可以跑，並送它一個 `SIGCHLD` | | zombie |
| t7 | child / kernel | kernel | 這條 thread 讓出 CPU，永遠不會再被排到 | | |
| t8 | parent / kernel | kernel | parent 被排到 CPU，它本來就卡在 `wait` 這個 syscall 中間。讀 B 裡的 7，抄到 parent 的記憶體 | | |
| t9 | parent / kernel | kernel | 刪掉 B。pid 可以重新發給別人 | | **沒了** |
| t10 | parent / user | shell | `wait` 回傳。shell 把 7 存進自己的變數 `$?` | | |

- t4 在 t5 前面：代碼先搬到拆不到的地方，才拆。
- t3–t7 都是 child 自己的 thread 在 kernel mode 做的。沒有誰被派來收。
- zombie 是 t6 到 t9 之間。
- 7 經過的地方：`main` 的 stack → 暫存器 → B → parent 的記憶體。

### B. `x=$(./xx)`：字串和代碼兩條路

| 時間 | 誰 | 發生什麼 |
|---|---|---|
| t0 | shell | 建一條 pipe（C），拿到讀取端、寫入端兩個 fd |
| t1 | shell | `fork` |
| t2 | child（還是 shell 的程式碼） | 把 fd 1 改接到 pipe 的寫入端 |
| t3 | child | `exec ./xx`。同一個 process，程式換掉，fd 表不動 |
| t4 | `./xx` / user → kernel | `println!("hello")` → `write(1, …)`。kernel 把 6 個 byte 從 A 複製到 C |
| t5 | shell | `read` pipe 的讀取端。kernel 把 byte 從 C 複製到 shell 的記憶體 |
| t6 | `./xx` | `exit(0)`。0 進 B，A 拆掉，寫入端關閉 |
| t7 | shell | `read` 讀到結尾（寫入端都關了） |
| t8 | shell | `wait` → 從 B 讀到 0，B 刪掉 |
| t9 | shell | 去掉結尾的換行，`x` = `hello`；`$?` = 0 |

- t4 字串就已經在 C 裡了。t6 拆 A 不影響它，所以 child 結束之後 shell 照樣讀得到。
- 和思維鏈 A 是同一個道理：代碼複製到 B，字串複製到 C，都在 A 被拆之前。

---

## 8. 陷阱清單

標【模型】是概念錯、會導致錯誤預測；標【用詞】是說法不精確。

1. 【模型】❌ 結束代碼是透過 fd 傳的／它就是一個 fd → ✅ 它是 B 裡的一個整數欄位，parent 用 `wait(pid)` 讀 → 為什麼：fd 是 A 的 fd 表裡的一格，通往 C；結束代碼不經過任何 fd。這條線上被問過三次。

2. 【模型】❌ child 結束時把回傳內容放在 kernel 裡「對應 parent 的 fd」 → ✅ 放在 **child 自己的** B；parent 那邊什麼都沒多 → 為什麼：parent 和代碼的唯一關聯是 child 的 B 上寫著「父行程是誰」，kernel 靠它決定叫醒誰、誰有權來讀。這句話其實是把 pipe 那條路（kernel 裡、有 fd）當成了回傳值的路。

3. 【模型】❌ process 回收了，回傳的內容就沒地方放 → ✅ A 回收了，B 還在；代碼在拆 A 之前就抄進 B → 為什麼：「process」是兩樣東西，分兩次收。

4. 【模型】❌ zombie 是「還沒回收的 process」，或是一種故障 → ✅ A 已經收完，只剩 B；每個 process 結束都會經過 → 為什麼：故障是「停留太久」，原因在 parent 沒有 `wait`，不在 zombie 自己。

5. 【模型】❌ 殺掉 zombie 來清它 → ✅ 讓 parent `wait`，或讓 parent 結束 → 為什麼：zombie 已經結束，沒有 thread 可以收 signal。實測 `kill -9` 回報成功，zombie 還在。

6. 【模型】❌ `fn main() -> Result<String, E>` 可以把字串回傳出去 → ✅ 編不過（`String: Termination` is not satisfied）；字串要印出來 → 為什麼：往外的回傳通道只有一個整數，rustc 不讓你承諾做不到的事。

7. 【模型】❌ `fn main() -> Result<u8, E>` 可以丟數字出來 → ✅ 要 `Result<ExitCode, E>`，`Ok(ExitCode::from(7))` → 為什麼：`u8` 沒說自己是結束代碼；`ExitCode` 這個型別才是那句話。

8. 【模型】❌ 只能回傳數字，是因為要經過暫存器 → ✅ 是因為 `exit` 的參數、B 的欄位、`wait` 的結果都只有一個整數的位置 → 為什麼：暫存器也能放位址，限制不在它。

9. 【模型】❌ `run` 回傳 `Ok(search(…))` 不行，因為只有 `ExitCode` 可以回傳 → ✅ `Termination` 只管 `main` 一個函式；`run` 是一般函式，回傳什麼型別都可以。q07 (b) 編不過是因為回傳的 `&str` 指向 `run` 裡的區域變數 `contents` → 為什麼：函式之間的回傳全在 A 裡，受的是借用規則；跨出 process 才受「一個整數」的限制。兩道邊界不要疊在一起。

10. 【模型】❌ `usize` 在 process 結束時就釋放，所以回傳它會出事 → ✅ `usize` 是值，回傳就是複製過去，沒有「活多久」的問題 → 為什麼：會出事的只有借用（`&`）。而且 (b) 的問題發生在 `run` 結束的那一刻，process 還活著。

11. 【模型】❌ `x=$(./xx)` 是取結束代碼 → ✅ 取的是 stdout 的內容；代碼在 `$?` → 為什麼：`$( )` 把 child 的 fd 1 接到 pipe。兩樣東西各走各的。

12. 【用詞】❌ `x=$(./xx)` 就是 `stdout > x` → ✅ 是接到 pipe，shell 在另一頭讀；`>` 是接到檔案 → 為什麼：做法相同（改 fd 1），接的對象不同。

13. 【模型】❌ `./xx` 印很多次，`x` 會分成很多筆／pipe 會被塞爆 → ✅ `x` 是一整串文字；pipe 滿了寫的人睡著，不丟資料 → 為什麼：pipe 沒有訊息邊界；滿了就擋住寫的那一方。

14. 【模型】❌ child 結束後，是 kernel 來把它收掉 → ✅ child 自己的 thread 進 kernel mode，自己把 A 拆掉、把代碼寫進 B、叫醒 parent → 為什麼：kernel 不是一個會主動做事的角色，是 thread 進到 kernel mode 之後跑的那份程式碼。

15. 【用詞】❌ 用 `cargo q7 -- … || echo $!` 看結束代碼 → ✅ `cargo q7 -- … ; echo $?` → 為什麼：`$!` 是背景工作的 pid；`||` 只在失敗時才跑後面。

16. 【模型】❌ 用 `cargo run` 跑的時候，程式的父行程是 cargo → ✅ 是 shell。實測（Linux）：程式的 pid 和 cargo 的 pid 相同，父行程是 shell → 為什麼：cargo 編完之後是 `exec` 成你的程式（同一個 process 換程式），不是開 child 再 `wait`。

17. 【用詞】❌ PCB 是放在 kernel 裡的「meta 檔」 → ✅ 是 metadata 沒錯，但它是 kernel 記憶體裡的一個 struct，不是檔案 → 為什麼：它在 RAM 裡、重開機就沒了；Linux 的 `/proc/<pid>/` 只是把它印成像檔案的樣子給你讀。
