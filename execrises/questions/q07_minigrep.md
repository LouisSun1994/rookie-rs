# q07：mini grep

檔案：這題第一次把一個 binary 拆成多個檔案，改用資料夾形式

```
src/bin/q07_minigrep/
├── main.rs      # 進入點：讀參數、呼叫、決定結束代碼
├── config.rs    # 解析命令列參數
└── search.rs    # 搜尋邏輯與測試
```

測試資料：[`data/sample.txt`](../data/sample.txt)

## 背景

做一個簡化版的 `grep`：在檔案裡找出包含某個字串的每一行。

```bash
cargo run --bin q07_minigrep -- [-i] [-n] <pattern> <file>
```

`--` 後面的東西是給你的程式的，cargo 不會解讀。

## 要做的事

1. `config.rs`：
   ```rust
   pub struct Config {
       pub pattern: String,
       pub path: String,
       pub ignore_case: bool,   // -i
       pub line_numbers: bool,  // -n
   }
   ```
   `pub fn parse(args: &[String]) -> Result<Config, String>`，參數不對時 `Err` 裡放用法說明。

2. `search.rs`：
   ```rust
   pub fn search<'a>(pattern: &str, contents: &'a str, ignore_case: bool) -> Vec<(usize, &'a str)>
   ```
   回傳每個符合的行：行號（從 1 開始）和那一行。

3. `main.rs`：
   - `fn run(config: &Config) -> Result<bool, Box<dyn std::error::Error>>`：讀檔、搜尋、印出結果，回傳「有沒有找到」。讀檔用 `std::fs::read_to_string` 配 `?`
   - 符合的行印到 stdout；有 `-n` 時前面加 `<行號>:`
   - 錯誤訊息用 `eprintln!` 印到 stderr
   - 結束代碼比照 `grep`：找到 `0`、沒找到 `1`、發生錯誤 `2`（用 `std::process::exit`）

4. 在 `search.rs` 寫至少三個單元測試（`#[cfg(test)] mod tests`），用 `cargo test --bin q07_minigrep` 執行。

5. 對照預期結果：

   | 指令（省略 `cargo run --bin q07_minigrep --`） | 預期 |
   |---|---|
   | `The data/sample.txt` | 第 1、2、5 行 |
   | `-i The data/sample.txt` | 第 1、2、3、5 行 |
   | `-n value data/sample.txt` | `3:…` 和 `4:…` 兩行 |
   | `zzz data/sample.txt` | 沒有輸出，結束代碼 `1` |
   | `The nope.txt` | stderr 有錯誤訊息，結束代碼 `2` |
   | `The` | stderr 有用法說明，結束代碼 `2` |

## 限制

- 不准出現 `unwrap` / `expect`（測試裡可以）
- `search` 不准複製任何一行的內容，回傳的 `&str` 必須指向 `contents` 裡面

## 實驗

每個都先預測，再試。預測和結果直接寫在各實驗下面。

### 實驗 A

把 `search` 前面的 `pub` 拿掉

**預測**：

**結果**：

```
main.rs 無法使用 private
```

**複盤**：結論對：`search` 變成 private，`main.rs` 用不到。預測空著。

錯誤訊息要看一下，它不是「`search` 是 private」。實測：

```
error[E0423]: expected function, found module `search`
  --> src/bin/q07_minigrep/main.rs:33:21
   |
33 |     for (ln, rs) in search(&config.pattern, &contents, config.ignore_case) {
   |                     ^^^^^^ not a function
   |
note: function `crate::search::search` exists but is inaccessible
```

rustc 說的是「`search` 是一個 module，不是函式」。原因在 `use search::*;`。

`main.rs` 裡有兩個東西都叫 `search`：`mod search;` 帶來的 module，和 `use search::*;` 帶來的函式。module 和函式可以同名，rustc 分開記，`search(…)` 是呼叫，所以選函式。

| | `use search::*` 拿進來什麼 | `main.rs` 裡 `search(…)` 是誰 |
|---|---|---|
| 有 `pub` | module 裡看得到的名字，包含函式 `search` | 函式 |
| 沒 `pub` | 函式 `search` 看不到，**不報錯，直接跳過** | 只剩 module → 「這是 module，不是函式」 |

`*` 叫 glob import（全部匯入）。它對拿不到的東西不出聲，錯誤跑到別的地方、長成別的樣子。把 `use search::*;` 改成 `use search::search;` 再做一次，才是直說的版本：

```
error[E0603]: function `search` is private
 --> src/bin/q07_minigrep/main.rs:7:13
  |
7 | use search::search;
  |             ^^^^^^ private function
```

程式碼複盤 🟡 1 接著講。

private 擋的是誰：`search.rs` 裡的 `mod tests` 用 `use super::*;`，拿掉 `pub` 它照樣用得到 `search`。private = 「這個 module 和它底下的 module 可以用」。`tests` 在 `search` 底下，`main.rs`（root）在 `search` 上面。

### 實驗 B

分別執行這兩行，觀察畫面上還看得到什麼、`out.txt` 裡有什麼：

```bash
cargo run -q --bin q07_minigrep -- The data/sample.txt > out.txt
cargo run -q --bin q07_minigrep -- The nope.txt > out.txt
```

**預測**：

**結果**：

```
結果是空的txt。
因為使用的是 > out.txt 不是 append 所以會後蓋前，
再加上，第二次執行是stderr，out.txt只有將stdout導向txt。
```

**複盤**：對，兩個原因都講到了：`>` 每次從空檔案開始、`>` 只接 stdout。預測空著。

結果只寫了最後的狀態。題目問的是兩行各自的畫面和檔案。實測：

| | 畫面 | `out.txt` | 結束代碼 |
|---|---|---|---|
| 第 1 行 | 沒有東西 | 3 行（229 bytes） | 0 |
| 第 2 行 | `No such file or directory (os error 2)` | 0 bytes | 1（應該是 2，見程式碼複盤 🔴 1） |

多想一步：第 2 行你的程式沒有往 stdout 寫任何東西，`out.txt` 卻被清空了。清空它的不是你的程式。誰清的、什麼時候清的，在問題 2。

### 實驗 C

把 `search` 簽名裡的三個 `'a` 全部拿掉

**預測**：

**結果**：

```
回傳值沒有lifetime
```

**複盤**：方向對，是 lifetime。修一個字：回傳值的 lifetime 一直都有，是**沒寫出來，rustc 又不肯替你填**。預測空著。

實測（你的函式本體裡 `Vec<(usize, &'a str)>` 還有第四個 `'a`，要一起拿掉，不然會多一個「`'a` 沒宣告」的錯誤）：

```
error[E0106]: missing lifetime specifier
 --> src/bin/q07_minigrep/search.rs:1:80
  |
1 | pub fn search(pattern: &str, contents: &str, ignore_case: bool) -> Vec<(usize, &str)> {
  |                        ----            ----                                    ^ expected named lifetime parameter
  |
  = help: this function's return type contains a borrowed value, but the signature does not say
          whether it is borrowed from `pattern` or `contents`
help: consider introducing a named lifetime parameter
  |
1 | pub fn search<'a>(pattern: &'a str, contents: &'a str, ignore_case: bool) -> Vec<(usize, &'a str)> {
  |              ++++           ++                 ++                                         ++
```

`= help` 那一句就是問題 3 前半的答案。最下面 rustc 建議的改法（兩個參數都標 `'a`）和你原本寫的不一樣，差在哪也在問題 3。

## 問題

回答直接寫在各題下面。

### 問題 1

`main.rs` 裡的 `mod search;` 這一行讓 rustc 去哪裡找檔案？拆成三個檔案之後，cargo 為了這個 binary 呼叫了幾次 rustc？

**回答**：

```
一次，因為q07在 src/bin/q07/**
這是一包crate所以一次。

** 這是 cargo 的行為。
```

**複盤**：「一次」對，「一個 crate 所以一次」也對。前半題（去哪裡找檔案）沒答。兩處要修。

**1. 一次的原因不是「都在同一個資料夾」：模型偏了。** 原因是只有一個 root（`main.rs`），另外兩個檔案是被 `mod` 掛上去的。資料夾不決定任何事。實測兩個：

- 在 `src/bin/q07_minigrep/` 放一個 `junk.rs`，內容是 `this is not rust !!!`，沒有人寫 `mod junk;`。`cargo build` 照過。rustc 沒有打開它。
- `cargo build -v` 會印出 cargo 實際下的指令。只有一行（節錄）：

  ```
  Running `rustc --crate-name q07_minigrep --edition=2024 src/bin/q07_minigrep/main.rs --crate-type bin …`
  ```

  指令裡只有 `main.rs`。`config.rs`、`search.rs` 沒有出現。cargo 不知道這兩個檔案存在。

**2. 「這是 cargo 的行為」：對一半。** 兩層各做各的：

| 層 | 做什麼 |
|---|---|
| cargo | 看到 `src/bin/q07_minigrep/main.rs`，認定這是一個叫 `q07_minigrep` 的 binary。啟動 rustc 一次，只給它 `main.rs` 的路徑 |
| rustc | 讀 `main.rs`，讀到 `mod search;`，自己去找檔案、打開、接到 module tree 上 |

找檔案是 rustc 做的。`mod search;` 寫在 root（`main.rs`）裡，rustc 找和 `main.rs` **同一個資料夾**的：

```
src/bin/q07_minigrep/search.rs        ← 你用的
src/bin/q07_minigrep/search/mod.rs    ← 另一種放法，二選一
```

時間軸：

| 時間 | 誰 | 發生什麼 |
|---|---|---|
| t0 | cargo | 掃 `src/bin/`，看到資料夾 `q07_minigrep/` 裡有 `main.rs` → 這是一個 binary |
| t1 | cargo | 啟動 rustc（一個新的 process），參數是 `main.rs` 的路徑 |
| t2 | rustc | 讀 `main.rs`。讀到 `mod config;` → 打開 `config.rs` |
| t3 | rustc | 讀到 `mod search;` → 打開 `search.rs`。裡面的 `mod tests { … }` 有大括號，內容就在原地，不找檔案 |
| t4 | rustc | 三個檔案接成一棵 module tree，整棵一起編，產出一個執行檔 |

補一個數字：`cargo test --bin q07_minigrep` 會**再**叫一次 rustc（指令多一個 `--test`）。同樣三個檔案重編成另一個執行檔，`main` 換成「跑所有 `#[test]`」。`#[cfg(test)]` 的 `mod tests` 只有這一次才被編進去。`cargo run` 和 `cargo test` 跑的是兩個不同的執行檔。

### 問題 2

實驗 B：`>` 只導走了哪一個？這個「導向」是誰做的、在你的程式開始執行之前還是之後？

**回答**：

```
stdout導向。
這應該是針對這隻process的 fd 1 操作改成指定目的吧，
所以應該是kernel行為？
我猜測是process前。
```

**複盤**：「stdout、fd 1」對，「程式開始之前」對。「kernel 行為」錯，是老問題：把事情交給一個會主動做事的 kernel。

kernel 不會自己決定要導向。有人呼叫 syscall 它才做事。這裡呼叫的人是 **shell**。

| 你寫的 | 修正 |
|---|---|
| 應該是 kernel 行為 | shell 做的決定、shell 下的 syscall。kernel 照辦 |
| process 前 | process 那時已經有了，是**你的程式**還沒開始。process 和「裡面現在跑哪個程式」是兩件事 |

時間軸（`cargo run -q --bin q07_minigrep -- The data/sample.txt > out.txt`）：

| 時間 | 哪個 process | 跑誰的程式碼 | 發生什麼 |
|---|---|---|---|
| t0 | shell | shell | 讀完整行。`> out.txt` 被 shell 自己拿走，不傳給 cargo |
| t1 | shell | shell | `fork`：複製出一個子行程。fd 表也複製一份，fd 0 / 1 / 2 都指向終端機 |
| t2 | 子行程 | 還是 shell 的程式碼 | `open("out.txt", 寫入 + 沒有就建立 + 清空)`。kernel 把檔案清成 0 bytes，回傳 fd 3 |
| t3 | 子行程 | 還是 shell 的程式碼 | `dup2(3, 1)`：把這個 process 的 fd 表第 1 格改成指向 `out.txt` |
| t4 | 子行程 | shell → cargo | `exec cargo`：同一個 process，裡面的程式換成 cargo。fd 表不動 |
| t5 | 同一個 | cargo → 你的程式 | cargo 確認不用重編，`exec` 你的執行檔。同一個 process，程式再換一次。fd 表還是不動 |
| t6 | 同一個 | 你的 `main` | `println!` → `write(1, …)`。kernel 查這個 process 的 fd 表第 1 格 → `out.txt` |
| t7 | 同一個 | 你的 `main` | `eprintln!` → `write(2, …)`。第 2 格沒人動過 → 終端機 |
| t1 之後 | shell（父行程） | | 睡在 `wait` 裡，直到子行程結束 |

t2、t3、t6 在 Linux 上實測（`strace` 會印出一個 process 下的每個 syscall。這裡是由 shell 直接啟動執行檔）：

```
openat(AT_FDCWD, "/tmp/out.txt", O_WRONLY|O_CREAT|O_TRUNC, 0666) = 3
dup2(3, 1)                              = 1
execve("./target/debug/q07_minigrep", ["./target/debug/q07_minigrep", "The", "data/sample.txt"], …) = 0
…
write(1, "The crab walks sideways because "..., 73) = 73
```

`O_TRUNC` 就是「清空」。順序：open → dup2 → exec → 你的 write。

這張表回答了三件事：

- **你的程式不知道自己被導向。** 它從頭到尾只是 `write(1, …)`。1 號接到哪裡，是啟動它的人決定的。
- **實驗 B 第 2 行的 `out.txt` 為什麼是空的。** t2 就清空了。那時候你的程式還沒開始，還不知道 `nope.txt` 不存在。
- **`> out.txt` 不在你的 `args` 裡。** t0 被 shell 拿走了。`execve` 那一行的參數只有 `The`、`data/sample.txt`。

比喻：fd 表是這個 process 桌上的一排插座，1 號平常接螢幕。shell 把位子交給你的程式之前，先把 1 號的線改接到檔案。你的程式坐下來，照樣往 1 號送。

**更正 q05。** t5 和 q05 問題 3 的複盤不一樣。那邊寫「cargo 開子行程跑你的程式，cargo 是父行程，睡在 `wait`」，陷阱 8 還把你說的「父行程是 shell」判成錯。錯的是那份複盤，你當時說的是對的。Unix 上 `cargo run` 編完之後是 `exec`，不是開子行程。實測（Linux）：

```
shell pid = 1398
cargo pid = 1399
我的 pid = 1399, 我的 parent pid = 1398
```

你的程式的 pid 和 cargo 相同（同一個 process，程式換掉），父行程是 shell。macOS 走 cargo 裡同一段 Unix 程式碼，但這個數字不是在你的機器上量的。自己量：

```rust
fn main() {
    println!(
        "我的 pid = {}, 父行程 pid = {}",
        std::process::id(),
        std::os::unix::process::parent_id()
    );
}
```

`cargo run` 印出來的父行程 pid，和 `echo $$`（shell 自己的 pid）比。

### 問題 3

實驗 C：編譯器為什麼不能自己推斷？`'a` 在這裡告訴了編譯器什麼事？

**回答**：

```
因為param有多個&str所以沒辦法透過rustc判定。
```

**複盤**：前半對：參數有兩個 `&str`，rustc 不知道回傳的是向哪一個借的。後半題（`'a` 告訴了編譯器什麼）沒答。

**`'a` 說的事**：回傳的每個 `&str` 都是從 `contents` 借來的，和 `pattern` 無關。

對呼叫的人，這句話變成兩條規則：

| 參數 | 規則 |
|---|---|
| `contents`（標了 `'a`） | 結果還在用的時候，`contents` 的擁有者必須活著 |
| `pattern`（沒標） | `search` 一回傳就可以丟掉 |

**為什麼 rustc 不自己推斷。** 函式本體明明只回傳 `contents` 的片段，看一眼就知道。rustc 不看。它檢查呼叫的人的時候**只讀簽名，不讀本體**。q03 的 `to_str` 你問過同一件事（本體回傳的都是 `"sword"` 這種字面值，為什麼不寫 `'static` 就不算 `'static`），同一個原因。

理由：簽名是對呼叫者的承諾。承諾如果是從本體推出來的，你改本體裡一行，別的檔案裡呼叫你的程式碼就可能突然編不過。

看得到差別的例子。`pattern` 比結果早被釋放：

```rust
// 回傳值只跟 contents 綁在一起
fn search<'a>(pattern: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines().filter(|line| line.contains(pattern)).collect()
}

fn main() {
    let contents = String::from("crab\nferris\ncrab cake");
    let found;
    {
        let pattern = String::from("crab"); // pattern 的擁有者只活在這對 {} 裡
        found = search(&pattern, &contents);
    } // pattern 在這裡被釋放
    println!("{found:?}"); // found 還在用
}
```

```
["crab", "crab cake"]
```

編得過。現在照實驗 C 裡 rustc 建議的寫法，把 `pattern` 也標上 `'a`（`pattern: &'a str`），本體一個字都不改：

```
error[E0597]: `pattern` does not live long enough
   |
10 |         let pattern = String::from("crab"); // pattern 的擁有者只活在這對 {} 裡
   |             ------- binding `pattern` declared here
11 |         found = search(&pattern, &contents);
   |                        ^^^^^^^^ borrowed value does not live long enough
12 |     } // pattern 在這裡被釋放
   |     - `pattern` dropped here while still borrowed
13 |     println!("{found:?}"); // found 還在用
   |                ----- borrow later used here
```

本體沒變，跑起來做的事完全一樣，呼叫的人卻被擋下來。簽名現在說「結果可能借自 `pattern`」，rustc 就照這句話檢查。rustc 的建議編得過，但對呼叫者的要求比實際需要的多。你寫的（只標 `contents`）是剛好的版本。

### 問題 4

`search` 回傳的那些 `&str` 指向哪一塊記憶體？那塊記憶體的擁有者是哪個變數、在哪個函式的 frame 裡、活到什麼時候？

**回答**：

```
fn run frame 中的產出，
flow應該是，
run 生成addr -> borrow search -> return value -> run drop
```

**複盤**：骨架對：擁有者在 `run` 的 frame，借給 `search`，`run` 結束時釋放。題目問的三件事都沒說出名字。

**1. 哪個變數**：`contents`，一個 `String`。

**2. 指向哪一塊記憶體**：不是 `run` 的 frame，是 **heap**。frame 裡只有 `contents` 的三個欄位（上次你說忘了的那三個）：

| 欄位 | 是什麼 |
|---|---|
| `ptr` | heap 上那塊記憶體的開頭位址 |
| `len` | 現在用了幾個 byte |
| `cap` | 那塊記憶體總共有幾個 byte（capacity，容量） |

三個各 8 bytes，所以 `String` 在 stack 上固定佔 24 bytes，檔案多大都一樣。檔案的 371 個 byte 在 heap。

`&str` 是兩個欄位：`ptr` 和 `len`。`search` 回傳的每個 `&str`，`ptr` 指進 `contents` 那塊 heap 的**中間**。實測（搜 `value`，符合第 3、4 行）：

```
contents 這個變數（ptr/cap/len）在 stack：0x7ffd72476200，佔 24 bytes
contents 的字在 heap：0x55e38aa32d60 ..= 0x55e38aa32ed2（371 bytes）
found 的每一格佔 24 bytes，格子本身在 heap：0x55e38aa32ee0
  第 3 行：ptr = 0x55e38aa32dfa（= 開頭 + 154），len = 72
  第 4 行：ptr = 0x55e38aa32e43（= 開頭 + 227），len = 68
```

154 = 第 1 行 72 個字 + 換行 + 第 2 行 80 個字 + 換行。沒有任何一行被複製，限制 2 滿足。

```
contents: String  (stack, 24 bytes)
  ptr ──────────────▶ [The crab..\n][The borrow..\n][A value..\n][You can..\n][The compiler..\n]   371 bytes
  len = 371                                         ▲            ▲
  cap                                               │            │
                                                    │            │
Vec<(usize, &str)>  (stack, 24 bytes)               │            │
  ptr ──────────────▶ [0]  3, len=72, ptr ──────────┘            │     heap, 24 bytes x 2
                      [1]  4, len=68, ptr ───────────────────────┘
```

**3. 活到什麼時候**：「run drop」要拆開，有兩個東西先後被釋放。全部是 main thread：

| 時間 | 跑誰的程式碼 | 發生什麼 |
|---|---|---|
| t0 | `read_to_string` | 向 allocator 要 heap，把檔案讀進去，做出 `String` 回傳。`run` 的 `contents` 成為擁有者 |
| t1 | `search` | 借 `contents`。做出 `Vec`（它自己另一塊 heap），每格的 `ptr` 指進 `contents` 的 heap |
| t2 | `run` 的 `for` | `Vec` 交給 `for`，一格一格印 |
| t3 | `for` 結束 | `Vec` 釋放。借的人先走 |
| t4 | `run` 回傳 `Ok(b)` | `contents` 離開 scope，`String` 的 drop 把 371 bytes 還給 allocator。擁有者後走 |

「run 生成 addr」的主詞：位址是 `read_to_string` 裡面向 allocator 要來的，`run` 接手擁有。

### 問題 5

`read_to_string` 從你的程式一路到磁碟，中間經過哪幾層？每一層各做什麼？

**回答**：

```
process user mode -> syscall file i/o (這段應該是轉kernel) ->
fd {xxx} 操作這讀取 -> 這隻api看名稱應該是全文載入heap(我猜讀取是chunk方式) -> 
完成後kernel結束 fd
```

**複盤**：骨架對：user mode → syscall → kernel → 讀進 heap。「分段讀」方向也對。一處要修，兩處要補。

**1. 「完成後 kernel 結束 fd」：主詞錯。** 又是會主動做事的 kernel（問題 2 同一個）。kernel 不知道你「讀完了」。關 fd 的是 std：`read_to_string` 裡面有一個 `File`，函式結束時它的 `Drop` 呼叫 `close(fd)`。是你的 thread、在 user mode、跑 std 的程式碼、下 syscall。kernel 自己動手關 fd 是在 process 結束的時候，把整張 fd 表收掉。

**2. 「syscall file i/o」不是一個 syscall。** 實測（Linux，`strace`。macOS 的 syscall 名字略有不同，形狀一樣）：

```
openat(AT_FDCWD, "data/sample.txt", O_RDONLY|O_CLOEXEC) = 3     ← 開檔，拿到 fd 3
statx(3, "", …, {…, stx_size=371, …}) = 0                        ← 問檔案多大
read(3, "The crab walks sideways because "..., 371) = 371        ← 讀
read(3, "", 32)                         = 0                      ← 再讀一次，0 = 到結尾了
close(3)                                = 0                      ← 關
write(1, "3:A value has one owner, and whe"..., 75) = 75         ← 你的 println!
write(1, "4:You can lend a value to many r"..., 71) = 71
exit_group(0)                                                    ← process::exit(0)
```

你猜的「chunk 方式」：std 先問大小（371），一次把 `String` 的 heap 要足，再 `read`。小檔案一次讀完，多 `read` 一次拿到 0 才確定到結尾。檔案大的時候 `read` 會跑很多圈。

**3. 層次。** 題目問的是「哪幾層、各做什麼」。從頭到尾是同一條 thread（main thread）：

| 層 | mode | 做什麼 |
|---|---|---|
| 你的程式：`run` | user | 呼叫 `read_to_string(&config.path)?` |
| std：`fs::read_to_string` | user | 開檔 → 問大小 → 要 heap → 迴圈 `read` → 檢查是不是合法 UTF-8 → `File` drop 時 `close` |
| libc：`open` / `read` / `close` | user | 把參數放進暫存器，執行 syscall 指令 |
| （CPU 切到 kernel mode） | | |
| kernel：VFS | kernel | 查這個 process 的 fd 表：fd 3 是哪個檔案、屬於哪個檔案系統 |
| kernel：檔案系統（APFS、ext4） | kernel | 這個檔案的這一段在磁碟的哪一塊 |
| kernel：page cache | kernel | 這一塊在記憶體裡有沒有？有 → 複製到你的 heap，回 user mode。**完全不碰磁碟** |
| kernel：block layer、driver | kernel | 沒有才走到這裡：對磁碟送出讀取要求，然後**你的 thread 睡著** |
| 硬體：SSD | | 讀完，發中斷。中斷處理把資料放進 page cache、叫醒你的 thread。你的 thread 醒來，把資料複製到你的 heap，回 user mode |

VFS（virtual file system）：kernel 裡統一各種檔案系統的那一層，`read` 不用管底下是 APFS 還是 ext4。page cache、「睡著 → 中斷叫醒」是 notes/02 挖過的同一套，socket 換成檔案。

std 那一層多做的檢查看得到。兩種失敗都會順著你的 `?` 出去，實測：

```
$ q07_minigrep a 一個二進位檔
stream did not contain valid UTF-8
$ q07_minigrep a data                  ← data 是資料夾
Is a directory (os error 21)
```

第一個是 std 在 user mode 檢查出來的（kernel 不管檔案內容是不是文字）。第二個是 kernel 回的錯誤碼。

## 程式碼複盤

### 第四輪：結案。(a) 結論對、少一半；(b) 編不過對、原因錯

實測：編得過，題目的表 6 列全對。(a)、(b) 的複盤寫在各自的回答下面。

- (a)：`process::exit` 不跑 drop，對。沒有跑到對照組（`main` 走到結尾），heap 誰收走沒答。
- (b)：編不過，對。活得不夠久的是 `contents`，不是 `usize`。改法沒答。

實驗痕跡已拿掉：`config.rs` 的 `impl Drop for Config { … }`、`main.rs` 註解掉的 `Noisy` 兩段。程式碼回到第三輪通過的樣子。

q07 結案，README 打勾。(b) 是答錯後看複盤結案的，「借用不能比擁有者活得久」之後要再複習。

### 第三輪：程式碼通過，還差 (a)、(b)

實測：編得過，rustc 和 clippy 沒有 warning，3 個測試通過，題目的表 6 列全對。`unwrap` / `expect` 只剩 0 個。md 沒動，還沒 commit。

✅ 這一輪解決的

- 第二輪 🔴 1：三個 `unwrap` 沒了。`is_opt` 抽成函式，兩個 guard 各剩一行。`-nope`、`-i-n`、`-ii`、單獨一個 `-` 照樣是用法說明、代碼 2。
- 第二輪 🟡 1：`case_insensitive` 補了反方向的 assert。三種破壞現在都會讓它失敗：

  | 把 `search` 改壞成 | 第一輪 | 第二輪 | 現在 |
  |---|---|---|---|
  | 完全不看 `ignore_case` | 照過 | FAILED | FAILED |
  | 只轉 pattern，不轉行 | 照過 | 照過 | FAILED |
  | 只轉行，不轉 pattern | 照過 | FAILED | FAILED |

🟡 沒改的建議（不影響結案）

- 第一輪 🟡 1–6：`use …::*`、`pattern.to_lowercase()` 在迴圈裡、`parse` 的寫法、錯誤訊息沒有檔名、`&args[1..]`、小的。
- 三個實驗的「預測」。

結案還差：第一輪最後的 (a)、(b) 兩題，回答欄還是空的。

### 第二輪：未通過，行為全對，撞到限制 1

實測：編得過，rustc 和 clippy 沒有 warning，3 個測試通過。題目的表 6 列全對。md 沒動，還沒 commit。

✅ 這一輪解決的

- 🔴 1：讀檔失敗改成 `exit(2)`。`The nope.txt` 實測代碼 2。
- 🔴 2 的行為：`-nope`、`-i-n`、`-ii`、單獨一個 `-` 都是用法說明、代碼 2。`-i`、`-n`、`-in`、`-ni` 照常。這個 guard 是你自己寫出來的，條件沒有漏。
- 🔴 3：pattern 改成 `Duct`。第一輪那個破壞（完全不看 `ignore_case`）現在會叫：

  ```
  test search::tests::case_insensitive ... FAILED
    left: [(4, " duct")]
   right: []
  ```

🔴 必改

1. `config.rs` 出現三個 `unwrap`（第 17、22、42 行）。限制 1：不准出現 `unwrap` / `expect`。

   它不會 panic，這點你想對了：前面有 `opt.strip_prefix('-').is_some()`，`&&` 左邊是 `false` 就不會算右邊。問題在寫法：同一個 `Option` 你打開了兩次。

   | 你寫的 | 做了什麼 |
   |---|---|
   | `opt.strip_prefix('-').is_some()` | 問「有沒有」，答案（去掉 `-` 之後的字）丟掉 |
   | `opt.strip_prefix('-').unwrap()` | 再做一次，這次硬拿答案 |

   第二次之所以安全，靠的是第一次寫在它前面。rustc 不知道這兩行有關係，哪天有人把第一行刪掉或調換順序，照樣編得過，然後 panic。q06 的 `longest_iter` 是同一件事：`Option` 要在打開的那一刻就把 `None` 處理掉，不是先確認、再 `unwrap`。

   「問一次，答案直接到手」的寫法是 `match`：

   ```rust
   match opt.strip_prefix('-') {
       Some(rest) => /* 這裡 rest 就是去掉 - 之後的字，直接用 */,
       None => false,
   }
   ```

   但這題有更短的路。你的五個條件加起來，放行的字串有幾個？實測：把 `-`、`i`、`n`、`x`、`I` 排出所有長度 6 以內的字串，共 19531 個，丟進你的 guard，通過的是：

   ```
   ["-i", "-n", "-in", "-ni"]
   ```

   四個。五個條件描述的就是這四個字串，直接列出來：

   ```rust
   // 這個參數是不是我們認得的選項
   fn is_opt(arg: &str) -> bool {
       matches!(arg, "-i" | "-n" | "-in" | "-ni")
   }
   ```

   同一批 19531 個字串，這個函式和你的 guard 結果完全相同。

   兩個 guard 變成：

   ```rust
   [opt_a, opt_b, pat, path] | [pat, path, opt_a, opt_b] if is_opt(opt_a) && is_opt(opt_b) => {
   ```

   ```rust
   [opt, pat, path] | [pat, path, opt] if is_opt(opt) => {
   ```

   另一個該抽成函式的理由：同一段檢查你現在寫了三份（`opt_a`、`opt_b`、`opt`），guard 從 4 行長到 18 行。同一段邏輯出現第二次，就該是一個函式。

🟡 建議

1. `case_insensitive` 還有一半沒測到。`search` 不分大小寫靠兩件事：pattern 轉小寫、**行**轉小寫。你的測試內容是小寫 `duct`，行轉不轉都一樣。實測：把 `search` 改成只轉 pattern、不轉行，三個測試照過。補一行，方向反過來：

   ```rust
   // 反過來：pattern 小寫，內容大寫
   assert_eq!(vec![(1, "RUST")], search("rust", "RUST\ncrab", true));
   ```

   同樣的破壞再做一次，這次會叫（`left: [(1, "RUST")]`、`right: []`）。

   規則：一個功能靠幾件事成立，就要有幾個「拿掉那件事會失敗」的檢查。

2. 第一輪的 🟡 1–6 都沒動（`use …::*`、`pattern.to_lowercase()` 在迴圈裡、`parse` 的寫法、錯誤訊息沒有檔名、`&args[1..]`、小的）。不影響結案。

結案還差：上面的 🔴 1，和第一輪最後的 (a)、(b) 兩題（都還空著）。

### 第一輪：未通過，差三個小修

實測：編得過，rustc 和 clippy 沒有 warning，3 個測試通過。限制 1（沒有 `unwrap` / `expect`）、限制 2（不複製行，位址見問題 4）都滿足。題目的表 6 列對 5 列：

| 指令 | 預期 | 實測 |
|---|---|---|
| `The data/sample.txt` | 第 1、2、5 行 | ✅ |
| `-i The data/sample.txt` | 第 1、2、3、5 行 | ✅ |
| `-n value data/sample.txt` | `3:…` 和 `4:…` | ✅ |
| `zzz data/sample.txt` | 沒有輸出，代碼 1 | ✅ |
| `The nope.txt` | stderr 有錯誤訊息，代碼 2 | ❌ 代碼是 **1** |
| `The` | stderr 有用法說明，代碼 2 | ✅ |

🔴 必改

1. 讀檔失敗的結束代碼是 1，題目要 2。`main.rs` 第 24 行的 `std::process::exit(1)`。現在「沒找到」和「檔案不存在」都是 1，呼叫你的人（例如 shell script 裡的 `if`）分不出來。三個代碼分開就是為了這個。看結束代碼用 `;`，不是 `&&`：

   ```bash
   cargo q7 -- The nope.txt; echo $?
   ```

2. `parse` 把不對的參數當成對的。實測：

   | 指令 | 現在 | 應該 |
   |---|---|---|
   | `-nope The data/sample.txt` | 當成 `-n`，印出 3 行，代碼 0 | 用法說明，代碼 2 |
   | `-i-n The data/sample.txt` | 當成 `-i -n`，印出 4 行，代碼 0 | 用法說明，代碼 2 |

   問題在 guard（arm 的 pattern 後面那個 `if …`）。`opt.contains(['i', 'n'])` 的意思是「`opt` 裡**任何位置**有 `i` 或 `n`」。`-nope` 裡有 `n`，過了。你要問的是「`opt` **整個**是不是我認得的選項」。你的用法說明寫了四種，就比這四種：

   ```rust
   // 這個參數是不是我們認得的選項
   fn is_opt(arg: &str) -> bool {
       matches!(arg, "-i" | "-n" | "-in" | "-ni")
   }
   ```

   `matches!(值, pattern)`：值符合 pattern 回 `true`，否則 `false`。等於 `match arg { "-i" | "-n" | "-in" | "-ni" => true, _ => false }`。

   兩個 guard 換掉：

   ```rust
   [opt_a, opt_b, pat, path] | [pat, path, opt_a, opt_b] if is_opt(opt_a) && is_opt(opt_b) => {
   ```

   ```rust
   [opt, pat, path] | [pat, path, opt] if is_opt(opt) => {
   ```

   改完實測：上面兩個指令都是用法說明、代碼 2，表的 6 列不受影響。

   原本的 `opt.strip_prefix('-').is_some()` 是在問「是不是 `-` 開頭」，直說的寫法是 `opt.starts_with('-')`。有了 `is_opt` 就不需要了。

3. `case_insensitive` 這個測試測不到「不分大小寫」。pattern 是小寫 `duct`，內容也是小寫 `duct`，分不分大小寫都找得到。實測：把 `search` 改壞，讓它完全不看 `ignore_case`，三個測試照樣全過。和 q06 第三輪同一件事：程式改壞了，檢查沒有叫。

   要讓 `true` 和 `false` 得到**不同**的答案：

   ```rust
   #[test]
   fn case_insensitive() {
       let contents = "Rust\nrusty\nTRUST me\ncrab";

       // 不分大小寫：三行都中，而且拿回來的是原本的大小寫
       assert_eq!(
           vec![(1, "Rust"), (2, "rusty"), (3, "TRUST me")],
           search("rUsT", contents, true)
       );
       // 分大小寫：只有第 2 行
       assert_eq!(vec![(2, "rusty")], search("rust", contents, false));
   }
   ```

   同樣的破壞再做一次，這次會叫：

   ```
   search::tests::case_insensitive --- FAILED
   assertion `left == right` failed
     left: [(1, "Rust"), (2, "rusty"), (3, "TRUST me")]
    right: []
   ```

   這個測試順便多驗兩件事：一次回傳多行、行號正確。原本三個測試最多只回傳一行。

🟡 建議

1. `use config::*;`、`use search::*;` → 寫出名字：

   ```rust
   use config::Config;
   use search::search;
   ```

   `parse` 用 `config::parse(&args[1..])` 呼叫。兩個理由：讀 `main.rs` 的人看到 `parse(…)` 不知道它來自哪個檔案；`*` 拿不到東西時不出聲，錯誤訊息會繞路（實驗 A）。

2. `search` 裡的 `pattern.to_lowercase()` 在迴圈裡面，每一行重做一次，每次結果都一樣。搬到迴圈外。實測 heap 配置次數（帶 `-i`）：

   | | 現在 | 搬出迴圈 |
   |---|---|---|
   | `sample.txt`（5 行） | 11 | 7 |
   | 10000 行 | 20012 | 10013 |

   搬出去之後，那兩個「先宣告、後賦值」的變數也不需要了：

   ```rust
   pub fn search<'a>(pattern: &str, contents: &'a str, ignore_case: bool) -> Vec<(usize, &'a str)> {
       let pattern_lower = pattern.to_lowercase(); // 整個函式只做一次

       let mut found = Vec::new();
       for (i, line) in contents.lines().enumerate() {
           let hit = if ignore_case {
               line.to_lowercase().contains(&pattern_lower)
           } else {
               line.contains(pattern)
           };
           if hit {
               found.push((i + 1, line));
           }
       }
       found
   }
   ```

   `line.to_lowercase()` 做出來的 `String` 沒有變數接它。這裡沒關係：它只需要活到 `.contains(…)` 算出 `bool`，沒有任何借用留下來。代價：不帶 `-i` 時多一次用不到的配置（1 次 → 2 次，固定，不隨行數變）。

   另外，同一個 `ignore_case` 你一處用 `if`、一處用 `match { true => …, false => … }`。`bool` 用 `if`。

3. `parse` 的寫法撐不到第三個選項。現在兩個選項已經要三個 arm，做 `Config` 的程式碼重複三次，而且 `-i The data/sample.txt -n`（一前一後）不支援（實測：用法說明）。換個方向：不比「整串參數長什麼樣」，一個一個看：

   ```rust
   const USAGE: &str = "用法：minigrep [-i] [-n] <pattern> <path>";

   pub fn parse(args: &[String]) -> Result<Config, String> {
       let mut ignore_case = false;
       let mut line_numbers = false;
       let mut rest = Vec::new(); // 不是選項的參數，照出現的順序

       for arg in args {
           match arg.as_str() {
               "-i" => ignore_case = true,
               "-n" => line_numbers = true,
               _ => rest.push(arg),
           }
       }

       match rest.as_slice() {
           [pattern, path] => Ok(Config {
               pattern: pattern.to_string(),
               path: path.to_string(),
               ignore_case,
               line_numbers,
           }),
           _ => Err(USAGE.to_string()),
       }
   }
   ```

   加一個選項 = 加一個 arm，選項放哪裡都可以。（這版沒有支援合併的 `-in`。）這是建議，🔴 2 用 `is_opt` 就夠結案。

4. 錯誤訊息沒說是哪個檔案：`No such file or directory (os error 2)`。`grep` 印的是 `grep: nope.txt: No such file or directory`。`main` 裡改成 `eprintln!("{}: {e}", cfg.path);`。

5. `&args[1..]`：`args` 是空的時候會 panic（實測空 `Vec` 的 `&v[1..]` 會 panic）。正常啟動時 `args[0]` 是程式名，一定有，所以很難撞到。不會 panic 的寫法：`env::args().skip(1).collect()`，然後 `parse(&args)`。

6. 小的：
   - `run` 裡的 `b` → `found`。
   - `run` 上面那行註解是題目的字，可以刪。
   - `let mut rs: Vec<(usize, &'a str)> = vec![];` 的型別不用寫，rustc 從回傳型別推得出來。

7. 三個實驗的「預測」又都空著。q06 第一輪 🟡 6 寫過「q07 照做」。實驗 A 如果先猜，你會猜「private」，跑出來是「expected function, found module」。那個落差就是 glob import 那一課，沒猜就沒有落差。

🟢 做得好

- `search` 裡的 `let ignore_borrow_pat;`（先宣告、後賦值）：`to_lowercase()` 做出的 `String` 需要一個活得比 `pat` 久的擁有者，你把擁有者宣告在外面。這是 q05 卡住的同一個問題（`collect().as_slice()` 的暫時值沒有擁有者），這次自己解了。🟡 2 是繞過它，不是說這個寫法錯。
- `parse` 的 slice pattern：`[opt, pat, path] | [pat, path, opt] if …`。照長度分、用 `|` 給兩種排法、用 guard 加條件，三個都用對了。q05 的時候 slice pattern 是被當成「其中之一」用的。
- `search` 的簽名：`'a` 只標 `contents` 和回傳值，沒有標 `pattern`。剛好的版本（問題 3）。
- `run`：`read_to_string(&config.path)?` 一行，`io::Error` 自動裝進 `Box<dyn Error>`。`main` 三種結果各自 `exit`，沒有 `unwrap`。
- stdout / stderr 分得對：結果 `println!`，錯誤和用法 `eprintln!`。實驗 B 成立靠的是這個。
- 測試有測空內容。

結案還差：🔴 1、2、3，和下面兩題。

**(a)** `main` 裡的 `cfg` 擁有兩個 `String`（`pattern` 和 `path` 的字在 heap）。程式走到 `std::process::exit(0)` 的時候，`cfg` 的 drop 有沒有跑？那兩塊 heap 最後是誰收走的？先寫預測，再跑這段（不帶參數跑一次，帶任意一個參數跑一次）：

```rust
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop：{}", self.0);
    }
}

fn main() {
    let _a = Noisy("a");
    if std::env::args().count() == 1 {
        println!("main 走到結尾");
    } else {
        println!("呼叫 process::exit");
        std::process::exit(0);
    }
}
```

**回答**：

```
這段我跑了沒看到drop打印。
甚至 impl Drop for Config {}
也是沒看到，我估計這段應該是process.exit沒有解構。
再麻煩指導。
```

**複盤**：結論對：`process::exit` 不跑 drop。前半沒做完，後半題（heap 誰收走）沒答。

**1. 你兩次都沒看到 drop，是因為兩次都走到 `exit`。** 你把 `Noisy` 貼進 q07 的 `main`，放在 `parse` 後面：

| 怎麼跑 | 走到哪 |
|---|---|
| 不帶參數 | `parse` 失敗 → `exit(2)`，還沒走到 `Noisy` |
| 帶參數 | `count() != 1` → `exit(0)` |

「`main` 走到結尾」那條路沒有跑到，所以沒有對照組。題目那段要單獨跑。實測：

```
$ ./a
main 走到結尾
drop：a
$ ./a x
呼叫 process::exit
```

`main` 正常結束 → drop 有跑。`process::exit` → 沒有。

你加的 `impl Drop for Config` 也一樣：題目表的 6 列實測，`drop Config` 一次都沒印。q07 的 `main` 每一條路的結尾都是 `exit`。

**2. 那兩塊 heap 誰收走：kernel。** `process::exit` 最後是一個 syscall（Linux 上是 `exit_group`，問題 5 的 `strace` 最後一行）。kernel 收到後把這個 process 的整個位址空間收回，stack、heap 一起，不管裡面有什麼。

問題 2、5 你兩次把事情交給「會主動做事的 kernel」，兩次都錯。這次是真的由 kernel 動手，但還是因為**你的程式下了 syscall**。

| | 正常 `return` | `process::exit` |
|---|---|---|
| drop | 跑 | 不跑 |
| heap | drop 先還給 allocator，process 結束時 kernel 再整個收走 | kernel 直接整個收走 |
| 記憶體有沒有漏 | 沒有 | 沒有 |

所以對 `String` 來說沒差。有差的是 **drop 裡面有事要做**的型別。實測：`BufWriter` 包一個檔案，寫入 `hello\n`：

| | 檔案大小 |
|---|---|
| `main` 走到結尾 | 6 bytes |
| `process::exit(0)` | 0 bytes |

`BufWriter` 的資料先放在它自己的緩衝區，drop 的時候才真的 `write`。drop 沒跑，資料就沒了。（`println!` 不受影響：`process::exit` 會先把 stdout 沖出去。實測沒換行的 `print!` 兩種都看得到。）

想要「有結束代碼、drop 也照跑」：`fn main() -> std::process::ExitCode`，用 `return ExitCode::from(2)` 取代 `exit(2)`。

**追問（結案後）**：`main` 正常結束給出的回傳值放在誰的資源裡？這隻程式的資源什麼時候釋放？`exit` 直接收回，算 graceful shutdown 嗎？

**1. 回傳值放在哪。** `main` 的回傳值傳到外面只剩一個小整數（結束代碼，0 到 255）。它不在你的程式的記憶體，也還沒進 shell，先放在 **kernel 自己的記憶體**。

| 時間 | 誰 | 發生什麼 |
|---|---|---|
| t0 | 你的程式 | `main` 回傳，區域變數逐一 drop |
| t1 | std | 把 stdout 沖出去，呼叫 `exit(代碼)` 這個 syscall，代碼是參數 |
| t2 | kernel | 把代碼抄進這個 process 的紀錄。紀錄在 kernel 自己的記憶體，不在你的程式的位址空間 |
| t3 | kernel | 收回位址空間（stack、heap）、關掉所有 fd。紀錄留著（pid 和結束代碼），這個狀態叫 zombie |
| t4 | kernel | 叫醒睡在 `wait` 的 shell（問題 2 的父行程） |
| t5 | shell | `wait` 返回，kernel 把代碼複製進 shell 的記憶體，就是 `$?` |
| t6 | kernel | 刪掉那筆紀錄，pid 可以重新使用 |

代碼經過三個地方：syscall 的參數 → kernel 的紀錄 → shell 的變數。

**2. 資源什麼時候釋放。** 分兩次：

| | 什麼時候 |
|---|---|
| 大的（記憶體、fd） | t3，`exit` 當下 |
| 小的（那筆紀錄） | t6，父行程 `wait` 之後 |

zombie = 已經結束、父行程還沒來領結果。

只有一個整數過得去，所以程式真正的輸出走 stdout，不靠回傳值。

**3. 算不算 graceful。** `exit` syscall 永遠是一刀切，每個程式的最後一步都長這樣。graceful 說的是**呼叫它之前**，你的程式把該做的事做完了沒：緩衝區的資料寫出去、檔案和連線正常關閉、做到一半的工作收尾。這些全是 user mode 的工作，在 Rust 裡大多寫在 drop 裡。

| 結束方式 | 收尾有沒有做 |
|---|---|
| `main` 正常回傳 | 有（t0、t1） |
| `process::exit` | 只沖 stdout，drop 不跑 |
| 收到 SIGTERM 且有處理 | 可以自己做完再結束 |
| SIGKILL（`kill -9`） | 完全沒機會 |

graceful 與否不在 kernel 怎麼收，在走到 t1 之前有沒有經過 t0。

三個東西各有各的結束時間：frame 跟著函式走，heap 跟著擁有者走，process 跟著 `main` 走。

展開版在 [note 07](../../notes/07-process-exit-wait-zombie.md)：process 是「資源」和「kernel 裡的紀錄」兩樣東西、zombie 正常與不正常的樣子、為什麼 `main` 只交得出一個整數、字串要怎麼交出去。

**(b)** 把 `run` 改成不印，直接把 `search` 的結果回傳給 `main` 去印：簽名改成 `fn run(config: &Config) -> Result<Vec<(usize, &str)>, Box<dyn std::error::Error>>`，本體最後一行是 `Ok(search(&config.pattern, &contents, config.ignore_case))`。編得過嗎？編不過的話，是誰活得不夠久？要讓 `main` 拿得到結果，有哪些改法？（不用真的改 q07，寫想法。）

**回答**：

```
我認為編譯失敗，因為usize lifetime不夠長。
&str可以，因為這是從parameter帶入的 !?
```

**複盤**（2026-12-18 重寫開頭：原本那版沒有先講這題在問哪一層）：「編不過」對。原因兩個都不對，改法沒答。

**0. 這題在問哪一層。** 程式裡有兩道邊界，規則完全不同：

| | 函式 → 函式 | `main` → process 外面 |
|---|---|---|
| 例子 | `search` → `run` → `main` | `main` → shell |
| 東西在哪 | 都在這個 process 自己的記憶體裡 | 要跨出 process |
| 能傳什麼 | 任何型別。`Vec`、`String`、`Result<Vec<…>, …>` 都行 | 只有一個 0–255 的整數（`ExitCode`） |
| 限制 | 借用不能比擁有者活得久 | 回傳型別要實作 `Termination` |
| 誰檢查 | borrow checker | rustc 對 `main` 簽名的檢查 |

(b) 整題在左邊那一欄。`run` 是一般函式，`Result<Vec<(usize, &str)>, …>` 當它的回傳型別是合法的，`Ok(search(…))` 這個寫法本身也沒有問題。「只有 `ExitCode` 可以」是右邊那一欄，只管 `main` 一個函式（[note 07](../../notes/07-process-exit-wait-zombie.md) §3、§4）。

時間點也不一樣：這題出事在「`run` 結束的那一刻」，不是「process 結束的那一刻」。`run` 回傳之後 process 還活著，`main` 還要接著跑。

**1. 你的兩個原因。**

| 你寫的 | 修正 |
|---|---|
| `usize` 不夠長／在 process 結束時釋放 | `usize` 是值，不是借用。回傳就是把那 8 個 byte 複製進 `Vec`，跟著 `Vec` 搬給 `main`。值沒有「活得夠不夠久」的問題，有這個問題的只有 `&` |
| `&str` 可以，因為從 parameter 帶入 | 反了，出事的正是 `&str`。這些 `&str` 指進 `contents` 的 heap（問題 4）。`contents` 是 `run` 裡的區域變數，不是參數 |
| 這些都放在 process 自己的記憶體裡 | 對，全部都在。但這不是編不過的原因。同樣在 process 的記憶體裡，`main` 的區域變數活到 `main` 結束，`run` 的區域變數只活到 `run` 結束 |

**2. 誰活得不夠久。**

活得不夠久的是 **`contents`**。實測：

```
error[E0515]: cannot return value referencing local variable `contents`
  |
7 |     Ok(search(&config.pattern, &contents, config.ignore_case))
  |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^---------^^^^^^^^^^^^^^^^^^^^^^
  |     |                          |
  |     |                          `contents` is borrowed here
  |     returns a value referencing data owned by the current function
```

| 時間 | 發生什麼 |
|---|---|
| t0 | `run` 裡 `contents` 擁有 371 bytes 的 heap |
| t1 | `search` 做出 `Vec`，每格的 `ptr` 指進那 371 bytes |
| t2 | `run` 回傳：`Vec` 搬給 `main`，`contents` 離開 scope → drop → 371 bytes 還給 allocator |
| t3 | `main` 手上的 `Vec`，每個 `ptr` 都指向已經還掉的記憶體 |

rustc 在編譯時擋下的就是 t3。

**你說的「parameter」在簽名那一層是對的。** `-> … &str` 沒寫 lifetime，參數裡只有一個引用（`config`），rustc 就當成「回傳的 `&str` 借自 `config`」。這條規則叫 lifetime elision（省略）。所以：

| | 說的是什麼 |
|---|---|
| 簽名 | 結果借自 `config` |
| 本體 | 結果借自 `contents` |

兩邊對不上。實測：本體改成回傳 `config.pattern.as_str()`（真的借自參數），同一個簽名編得過。

**改法**（三個都實測編得過）：

| | 做法 | 代價 |
|---|---|---|
| 1 | 擁有者搬到外面：`main` 讀檔，`run(config, &contents)`，回傳 `Vec<(usize, &'a str)>` | 不複製。讀檔的錯誤改由 `main` 處理 |
| 2 | 回傳擁有的：`Vec<(usize, String)>`，每行 `to_string()` | 每個符合的行多一次 heap 配置 |
| 3 | 擁有者一起回傳：`(String, Vec<usize>)`，`main` 拿到 `contents` 和行號自己取 | `main` 要再走一次 `lines()` |

不能做的：同時回傳 `contents` 和指向它的 `Vec<(usize, &str)>`。`contents` 搬出去的那一刻，rustc 就不再承認任何指向它的借用。

規則：借用不能比擁有者活得久。要把借用帶出函式，擁有者必須本來就在函式外面。

## 交卷

commit 之後說「複盤 q07」。
