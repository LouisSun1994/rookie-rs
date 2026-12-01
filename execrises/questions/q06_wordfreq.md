# q06：字頻統計

檔案：[`src/bin/q06_wordfreq.rs`](../src/bin/q06_wordfreq.rs)

## 背景

前面幾題限制你只能用 `for`。這題把限制解開：同一件事用 `for` 寫一次、用 iterator 鏈寫一次，並排比較。
iterator 鏈裡傳進去的 `|x| …` 是 closure（閉包，可以抓住外面變數的匿名函式）。

## 資料

把這段文字直接放進程式：

```rust
const TEXT: &str = "\
The crab walks sideways because the crab has no reason to walk straight.
The borrow checker is not your enemy; the borrow checker is your first reviewer.
A value has one owner, and when the owner goes away the value goes away.
You can lend a value to many readers or to one writer, but not both.
The compiler is strict so that the program at runtime does not have to be.";
```

## 要做的事

1. `fn tokenize(text: &str) -> Vec<String>`：以「不是英文字母的字元」切開，去掉空字串，全部轉小寫。應該得到 72 個字。
2. `fn count_loop(words: &[String]) -> HashMap<String, usize>`：用 `for` 和 `entry` API 計數。
3. `fn count_iter(words: &[String]) -> HashMap<String, usize>`：函式內不准出現 `for`，用 iterator 方法完成（例如 `fold`）。
4. `fn top_n(map: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)>`：依次數由大到小排序，次數相同依字母順序，取前 n 個。
5. 找出最長的字（長度相同取字母順序最前面的），寫兩個版本：
   - `longest_loop`：`for` 加自己維護的「目前最佳」變數
   - `longest_iter`：iterator 方法
6. `main` 裡宣告 `let min_len = 4;`，用一個抓住 `min_len` 的 closure 配 `.filter()`，算出 72 個字裡長度大於等於 `min_len` 的有幾個。
7. `main` 確認兩個計數版本結果相等（`assert_eq!`），並印出：

   | 項目 | 預期 |
   |---|---|
   | 不重複的字數 | `46` |
   | 前 5 名 | `the 8`、`to 4`、`is 3`、`not 3`、`value 3` |
   | 最長的字 | `compiler` |
   | 長度 ≥ 4 的字數 | `39` |

## 實驗

每個都先預測，再試。預測和結果直接寫在各實驗下面。

### 實驗 A

寫這一行，後面不接任何東西，預測畫面會印出什麼；然後在尾端加上 `.count()` 再跑一次：

```rust
words.iter().map(|w| { println!("看到 {w}"); w.len() });
```

**預測**：

**結果**：

```rust
let w = (&tokens).iter().map(|w| {
        println!("看到 {w}");
        w.len()
    });
    w.count();
```

```
不會執行iterator，加入count()就會執行。
```

**複盤**：結果對。兩個補充。

- 題目那一行原樣貼上（不要 `let w =`），rustc 會直接把答案印給你：

  ```
  warning: unused `Map` that must be used
    = note: iterators are lazy and do nothing unless consumed
  ```

  lazy（惰性）：沒人要就不做。你把它綁成 `let w = …`，所以沒看到這個 warning。
- `(&tokens).iter()` 的 `(&…)` 不用寫。`tokens.iter()` 就會自動借。

為什麼不動，見問題 1。

### 實驗 B

不排序，直接 `for (word, n) in &map` 印出前 5 筆。連續執行程式三次，比較順序

**預測**：

**結果**：

```
跑三次，結果不一致，因為HashMap無序，且底層hashkey使用亂數種子。(avoid HashDoS)
[("strict", 1), ("crab", 2), ("have", 1), ("not", 3), ("and", 1)]
[("compiler", 1), ("walk", 1), ("is", 3), ("has", 2), ("reviewer", 1)]
[("but", 1), ("can", 1), ("so", 1), ("at", 1), ("checker", 2)]
```

**複盤**：結果對，HashDoS 也自己查到了。

注意你印出來的三行：不只是順序不同，連**是哪 5 個字**都不同。因為你拿的是「走訪順序的前 5 個」，而走訪順序和次數無關。問題 2 接著講。

### 實驗 C

把 `HashMap<String, usize>` 改成 `HashMap<&str, usize>`，key 直接用從 `TEXT` 切出來的 `&str`（先不轉小寫）。編得過之後，再試著把 `to_lowercase()` 的結果當 key 放進去

**預測**：

**結果**：

```rust
fn lab_c(words: &str) -> HashMap<&str, usize> {
    words
        .split(|c: char| !c.is_alphabetic())
        .map(|m| m)
        .filter(|f| !f.is_empty())
        .collect::<Vec<&str>>()
        .iter()
        .fold(HashMap::new(), |mut acc, x| {
            acc.entry(*x).and_modify(|x| *x += 1).or_insert(1);
            acc
        })
}
```

```rust
fn lab_c(words: &str) -> HashMap<&str, usize> {
    words
        .split(|c: char| !c.is_alphabetic())
        .map(|m| m.to_lowercase().as_str())
        .filter(|f| !f.is_empty())
        .collect::<Vec<&str>>()
        .iter()
        .fold(HashMap::new(), |mut acc, x| {
            acc.entry(*x).and_modify(|x| *x += 1).or_insert(1);
            acc
        })
}
```

```
to_lowercase() 不可行，因為這是把fn frame內的變數borrow到外層。
但這值在fn結束時就是放，所以不行。
```

**複盤**：結論對：不轉小寫編得過，轉小寫是 E0515。原因的主詞要修，見問題 4。

（你貼的第一段 code block 少了結尾的 fence，後面整份文件都被當成程式碼。我補上了。）

第一版可以瘦身，有兩段是白做的：

| 寫法 | 問題 |
|---|---|
| `.map(\|m\| m)` | 原樣傳回去，等於沒寫。clippy 會報 `unnecessary map of the identity function` |
| `.collect::<Vec<&str>>().iter()` | 把 iterator 倒進一個 `Vec`（配置 heap），再從 `Vec` 變回 iterator。繞一圈回到原點 |

iterator 可以直接 `fold`。實測結果和你的版本相同：

```rust
fn lab_c(text: &str) -> HashMap<&str, usize> {
    text.split(|c: char| !c.is_alphabetic())
        .filter(|s| !s.is_empty())
        .fold(HashMap::new(), |mut acc, w| {
            *acc.entry(w).or_insert(0) += 1;
            acc
        })
}
```

## 問題

回答直接寫在各題下面。

### 問題 1

實驗 A：沒有 `.count()` 時為什麼什麼都沒印？iterator 鏈是誰讓它動起來的？`map` 自己會主動做事嗎？

**回答**：

```
iterator chain 是被呼叫 next()才會迭代推進，
所以沒有invoke count() 不會作用，是因為狀態沒有被推進。
map -> Map，這型別有Intrator trait，是這容器的感覺。
```

**複盤**：前半對：沒有人呼叫 `next()`，狀態就不會推進。兩處要修。

**1. 「誰讓它動起來」沒說出主詞。** 是 `count()`。`count` 的本體是一個迴圈，由 main thread 執行，一直呼叫 `next()`，直到拿到 `None`。

**2. 「`Map` 是容器的感覺」：模型錯。** 容器裡面有元素。`Map` 裡面一個元素都沒有，它是只有兩個欄位的 struct：

```rust
struct Map<I, F> {
    iter: I, // 裡面那個 iterator
    f: F,    // 你的 closure
}
```

實測你那個 `Map` 佔 16 bytes：`slice::Iter` 的兩個位址（目前位置、結尾）。closure 沒抓東西，0 bytes。72 個字沒有一個在裡面。

「`map` 自己會主動做事嗎」要分兩個東西答：

| | 是什麼 | 做什麼 |
|---|---|---|
| `.map(f)` | 一個方法 | 把 `iter` 和 `f` 包成一個 `Map` 回傳。就這樣，不走訪 |
| `Map` | 一個值 | 被動。有人呼叫它的 `next()`，它才向裡面的 `iter` 要一個、拿去呼叫 `f`、把結果交出去 |

時間軸。全部是 main thread 在 user mode 執行：

| 時間 | 跑誰的程式碼 | 發生什麼 |
|---|---|---|
| t0 | `words.iter()` | 做出 `Iter { 目前位置, 結尾 }`，指向 `words` 的 heap。沒有走訪 |
| t1 | `.map(f)` | 做出 `Map { iter, f }`。`f` 沒被呼叫。**沒接 `.count()` 的話到這裡就結束**，`Map` 被丟掉 |
| t2 | `count()` | 迴圈開始，呼叫 `Map::next()` |
| t3 | `Map::next()` | 呼叫 `Iter::next()` |
| t4 | `Iter::next()` | 交出 `Some(&words[0])`，目前位置往後一格 |
| t5 | `Map::next()` | 拿這個 `&String` 呼叫 `f` |
| t6 | 你的 closure | 印 `看到 the`，回傳 `3` |
| t7 | `count()` | 拿到 `Some(3)`，計數 +1，回到 t2 |
| … | | t2–t7 重複 72 次 |
| tN | `Iter::next()` | 交出 `None`。`Map::next()` 跟著交出 `None`。`count` 的迴圈結束，回傳 `72` |

（std 對 `count` 有比較快的內部寫法，效果和上面一格一格拉相同。）

> 資料是被最後面的人**拉**出來的，不是被最前面的人推出去的。沒有人拉，整條鏈只是幾個還沒用過的 struct。

可以自己當那個拉的人，看 closure 是在哪一刻被呼叫的：

```rust
fn main() {
    let words = vec![String::from("the"), String::from("crab")];
    let mut it = words.iter().map(|w| {
        println!("  closure 被呼叫：{w}");
        w.len()
    });
    println!("Map 建好了，還沒有人呼叫 next");
    println!("第 1 次 next -> {:?}", it.next());
    println!("第 2 次 next -> {:?}", it.next());
    println!("第 3 次 next -> {:?}", it.next());
}
```

```
Map 建好了，還沒有人呼叫 next
  closure 被呼叫：the
第 1 次 next -> Some(3)
  closure 被呼叫：crab
第 2 次 next -> Some(4)
第 3 次 next -> None
```

兩個名詞，之後複盤會用：

| | 做什麼 | 例子 |
|---|---|---|
| adapter（轉接器） | 包住一個 iterator，回傳另一個 iterator。不拉 | `map`、`filter`、`take` |
| consumer（消費者） | 迴圈呼叫 `next()`，把 iterator 用完 | `count`、`fold`、`collect`、`max_by`、`for` |

你程式裡每一條鏈的結尾都是 consumer：`collect`、`fold`、`count`、`max_by`。

### 問題 2

實驗 B：順序為什麼每次不同？那個「不同」的來源是哪一層提供的？為什麼 `top_n` 一定要排序？

**回答**：

```
因為HashMap底層有使用到亂數種子，所以每次的key會不同，這可以預防HashDoS。
再者，hash本身就是無序的資料結構。
```

**複盤**：方向對（亂數種子、HashDoS）。一處用詞，一處混在一起，一處沒答，一處漏答。

**用詞**：「每次的 key 會不同」。key 沒變，`"the"` 還是 `"the"`。變的是 key 算出來的 **hash 值**。

**「無序」和「亂數種子」是兩件獨立的事**，各自造成不同的現象：

| 現象 | 原因 |
|---|---|
| 順序和插入順序、字母順序都無關 | hash 值決定 key 放進哪個 bucket（桶，底層陣列的一格）。走訪是照 bucket 的順序走 |
| 每次執行的順序都不同 | hash 值 = hash(key, 種子)，種子每次執行不同 |

把種子固定就能把兩件事拆開看。連跑三次：

```rust
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, DefaultHasher};

fn main() {
    // 固定種子：hasher 每次都從同一個起點開始
    let mut fixed: HashMap<&str, usize, BuildHasherDefault<DefaultHasher>> = HashMap::default();
    // 預設：種子來自 OS
    let mut random: HashMap<&str, usize> = HashMap::new();
    for w in ["the", "crab", "walks", "sideways", "because", "has", "no", "reason"] {
        fixed.insert(w, 1);
        random.insert(w, 1);
    }
    println!("固定種子：{:?}", fixed.keys().collect::<Vec<_>>());
    println!("亂數種子：{:?}", random.keys().collect::<Vec<_>>());
}
```

```
固定種子：["the", "has", "sideways", "because", "walks", "crab", "no", "reason"]
亂數種子：["no", "walks", "sideways", "because", "the", "crab", "has", "reason"]
固定種子：["the", "has", "sideways", "because", "walks", "crab", "no", "reason"]
亂數種子：["sideways", "no", "has", "walks", "the", "crab", "reason", "because"]
固定種子：["the", "has", "sideways", "because", "walks", "crab", "no", "reason"]
亂數種子：["has", "sideways", "reason", "crab", "because", "no", "the", "walks"]
```

固定種子那行三次相同，但仍然不是插入順序，也不是字母順序。

**「哪一層提供的」沒答。** 從正在執行的東西往回追：

| 層 | 誰 | 做什麼 |
|---|---|---|
| 你的程式 | `HashMap::new()` | 沒指定 hasher，用預設的 `RandomState` |
| std | `RandomState::new()` | 這條 thread 第一次建 map 時，向 OS 要兩個 `u64` 當種子。之後每建一個 map，種子 +1 |
| std | SipHash（預設的 hash 演算法） | 每次 `entry` / `get`：hash(字串, 種子) → 決定 bucket |
| kernel | 亂數產生器 | 交出亂數。Linux 是 `getrandom` 這個 syscall；macOS 是透過系統 library 要，源頭一樣是 kernel |
| 硬體 | 中斷到達的時間、CPU 的亂數指令 | kernel 亂數的原料 |

所以：算 hash 的程式碼在 std，全程 user mode。「不同」的源頭在 kernel。而且只在建 map 的時候要一次，不是每次算 hash 都進 kernel。

「種子 +1」的後果你的程式裡就有：`hash_for` 和 `hash_iter` 內容相同，同一次執行裡走訪順序卻不同（實測）。但 `hash_for == hash_iter` 仍然是 `true`，因為 `HashMap` 的 `==` 比的是內容，不看順序。

**「為什麼 `top_n` 一定要排序」漏答。** 留給你，見程式碼複盤最後的 (b)。

### 問題 3

第 6 步的 closure 抓住了 `min_len`。closure 在記憶體裡是什麼東西？它存的是 `min_len` 的值，還是指向 `min_len` 的位址？

**回答**：

```
我印象，closure會被rustc編譯成struct的結構。
這邊我推測，min_len應該結果是一種fields。

但這題我確實困惑，為什麼這邊的min_len可以被這樣引用，理論上這段應該是copy/move對吧?
```

**複盤**：前半對：rustc 把每個 closure 編成一個匿名的 struct，抓到的變數是它的欄位。你困惑的那句是要修的地方。

你的模型：變數名字出現在 closure 裡 = 把值傳進去，所以應該是 copy 或 move。

正確模型：`min_len` 不是 closure 的參數（參數是 `|f|` 的 `f`）。它是被**抓**（capture）進去的。怎麼抓，由 rustc 看 closure 本體怎麼用它來決定，挑夠用的裡面最輕的那種：

| closure 本體怎麼用它 | 抓法 | 欄位型別 |
|---|---|---|
| 只讀（`f.len() >= min_len`） | 借 `&` | `&usize` |
| 改它（`total += 1`） | 借 `&mut` | `&mut usize` |
| 把它 move 走（例如把抓到的 `String` 回傳出去） | 拿走 | `String` |
| closure 前面寫了 `move` | 一律拿走。`Copy` 的型別就是 copy 一份 | `usize` |

你的 closure 只讀，沒寫 `move`。所以答案：**存的是 `min_len` 的位址**。`usize` 是 `Copy` 也一樣，沒寫 `move` 就用借的。

兩個證據。第一個看大小，故意用 `u8`（值 1 byte，位址 8 bytes）：

```rust
use std::mem::size_of_val;

fn main() {
    let min_len: u8 = 4;
    let by_ref = |n: u8| n >= min_len;       // 沒寫 move
    let by_move = move |n: u8| n >= min_len; // 寫了 move
    let nothing = |n: u8| n >= 4;            // 沒抓任何東西
    println!("沒寫 move：{} bytes", size_of_val(&by_ref));
    println!("寫了 move：{} bytes", size_of_val(&by_move));
    println!("沒抓東西：{} bytes", size_of_val(&nothing));
}
```

```
沒寫 move：8 bytes
寫了 move：1 bytes
沒抓東西：0 bytes
```

第二個讓 borrow checker 自己說：

```rust
fn main() {
    let mut min_len = 4;
    let long_enough = |n: usize| n >= min_len;
    min_len = 10;
    println!("{}", long_enough(5));
}
```

```
error[E0506]: cannot assign to `min_len` because it is borrowed
3 |     let long_enough = |n: usize| n >= min_len;
  |                       ----------      ------- borrow occurs due to use in closure
  |                       |
  |                       `min_len` is borrowed here
```

如果 closure 存的是值，改 `min_len` 就和它無關，不會有這個錯。加上 `move` 就編得過，印 `true`：closure 手上是自己那份 `4`。

「在記憶體裡是什麼」：

| | 在哪裡 | 內容 |
|---|---|---|
| closure 的值 | `main` 的 stack frame（被 move 進 `filter` 做出來的 `Filter { iter, predicate }` 裡） | 只有抓到的東西：一個 8 bytes 的位址 |
| closure 的程式碼 | `.text`，和一般 fn 一樣 | 編譯期就定好 |

沒有 heap。struct 裡也沒有「指向程式碼的位址」：每個 closure 是獨一無二的型別，rustc 在編譯期就知道要呼叫哪一段。所以沒抓東西的 closure 是 0 bytes。

什麼時候非寫 `move` 不可：closure 會活得比它借的變數久。你寫過的 `thread::spawn(move || …)` 就是，新 thread 可能跑得比 `main` 那個 frame 久。這題的 `filter` 在同一行就用完，`min_len` 還活著，借就夠。

### 問題 4

實驗 C：`&str` 當 key 時，不轉小寫可以、轉小寫不行。差別在於那些字元住在哪裡、活多久？

**回答**：

```
主要的原因是，
轉小寫的fn回傳String，
這fn內建立的變數在fn結束時就會釋放，
但這邊的意圖是想把這釋放變數的heap部位回傳出去，
這是不合法的。

當然，如果是回傳String，那就可行，只時就是return時候move出去，fn內的還是會釋放。
```

**複盤**：主線對：新做出來的 `String` 沒人接手就會被釋放，指向它的 `&str` 帶不出去；改成回傳 `String` 就可以。主詞有一處要修，不修會預測錯。

「這 fn 內建立的變數在 fn 結束時就會釋放」：哪個 fn？這一行牽涉三個：

| fn | 它結束時 `String` 怎麼了 |
|---|---|
| `to_lowercase` | 用 move 回傳出來，沒被釋放。這裡沒問題 |
| `.map(…)` 裡的 closure | **出事的是這裡。** `String` 落在 closure 這一次呼叫裡，沒有 `let` 接它，是暫時值。closure 回傳時它被 drop |
| `lab_c` | 輪不到它。72 個 `String` 早在各自那次 closure 呼叫結束時就沒了 |

rustc 那句 `returns a value referencing data owned by the current function`，current function 指的是 closure，不是 `lab_c`。

一個字的時間軸，全部是 main thread：

| 時間 | 跑誰的程式碼 | 發生什麼 |
|---|---|---|
| t0 | `Map::next()` | 從 `split` 拿到 `m`：`&str`，指向 `.rodata` 裡的 `The`。呼叫 closure |
| t1 | `to_lowercase()` | 在 heap 配置，寫入 `the`，把 `String` move 回傳 |
| t2 | closure | 收到 `String`。沒有名字，沒有 owner 會把它帶走 |
| t3 | `as_str()` | 做出 `&str`，指向 t1 那塊 heap |
| t4 | closure 回傳 | 暫時值到期，`String` 被 drop，heap 還回去 |
| t5 | `Map::next()` | 手上的 `&str` 指向已經還回去的記憶體 |

t4、t5 不會真的發生。rustc 在編譯期看出 t5，直接拒絕。

題目問的「住在哪裡、活多久」：

| | 不轉小寫 | 轉小寫 |
|---|---|---|
| 字元在哪 | `.rodata`，`TEXT` 原本的 bytes | heap，新做出來的 |
| 誰擁有 | binary 的一部分，不需要 owner | 那個暫時的 `String` |
| 活多久 | 整個程式（`'static`） | 到 closure 那一次呼叫結束 |
| `&str` 當 key | 指進 `TEXT`，一直有效 | 指向已釋放的 heap |

> 已經存在的資料可以借。新做出來的資料一定要有人擁有。

`&str` 只是位址加長度，自己不擁有任何字元。不轉小寫時字元本來就在 `TEXT` 裡，借就好。轉小寫要做出新的字元，就得有 owner。`tokenize` 回傳 `Vec<String>` 而不是 `Vec<&str>` 是同一個原因。

想要小寫又要 `&str` 當 key：先讓 `String` 有一個活得夠久的 owner，再借它。實測印出 `[("crab", 2), ("the", 2)]`：

```rust
use std::collections::HashMap;

fn main() {
    let text = "The crab the Crab";
    // lowered 擁有這些 String，活到 main 結束
    let lowered: Vec<String> = text.split(' ').map(|s| s.to_lowercase()).collect();
    let mut m: HashMap<&str, usize> = HashMap::new();
    for w in &lowered {
        *m.entry(w.as_str()).or_insert(0) += 1; // key 借 lowered 的
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort();
    println!("{:?}", v);
}
```

你的 `tokens` 就是這個 owner。

### 問題 5

`count_loop` 和 `count_iter` 編譯成機器碼之後，你預測哪個比較快？為什麼？

**回答**：

```
以我實作的代碼來看，
我認為longest_loop比longest_iter快，
前者是O(1)，後者應該也是O(1)。
但是後者要轉成iterator，然後max_by的演算法應是兩個array在比較，但前者我只使用到一個for..loop。
```

**複盤**：答錯題了。題目問的是 `count_loop` / `count_iter`，你答的是 `longest_*`。兩組我都量了，一起講。

你的回答裡有三句會預測錯：

| 你說的 | 實際 |
|---|---|
| 兩個都是 O(1) | 都是 O(n)。72 個字每個都要看一次，字數變 10 倍，時間約 10 倍。O(1) 是「和 n 無關」 |
| 後者要轉成 iterator，所以慢 | `for word in words` 也是 iterator。`for` 是語法糖，rustc 把它展開成「拿到 iterator，然後 `loop` 裡一直呼叫 `next()`」。兩個版本拿到的是同一個 `slice::Iter` |
| `max_by` 是兩個 array 在比較 | 沒有第二個 array。`max_by` 內部只有一個「目前最佳」，每拿到一個就和它比，贏了就換。和你 `longest_loop` 的 `r` 是同一個演算法 |

正確模型：

> `for` 和 iterator 鏈做同樣的工作時一樣快。要比的是每一格做了多少事，不是寫法。

`fold`、`max_by`、你的 closure，在 release 都會被 inline（把被呼叫函式的本體直接展開在呼叫的地方）。展開之後剩下的就是一個迴圈。

**`count_loop` vs `count_iter`**（release，我這邊 Linux 容器量的，數字只看比例）：

| | 每次呼叫 |
|---|---|
| `count_loop` | 4.5–5.3 µs |
| `count_iter` | 4.4–5.4 µs |

在雜訊範圍內，沒有差別。兩個的迴圈本體一字不差：`clone` 加 `entry`。時間花在這裡：

- 72 次 `clone` = 72 次 heap 配置（實測兩個版本各配置 77 次：72 次 clone，加 map 長大 5 次）。其中 26 次的 key 早就在 map 裡，clone 出來馬上丟掉。`entry` 要先拿到一個自己擁有的 key 才能查，這是它的代價。
- 72 次算 hash。

**`longest_loop` vs `longest_iter`**：

| | 每次呼叫 |
|---|---|
| `longest_loop` | 50–62 ns |
| `longest_iter` | 146–163 ns |

你猜 loop 版快，量出來確實快了近 3 倍。但原因不是你說的那個，是這兩行的差別：

```rust
// loop 版：|| 和 && 會短路，長度不同就不做字串比較
word.len() > r.len() || (word.len() == r.len() && word.as_str() < r)

// iter 版：then(…) 是一般的方法呼叫
a.len().cmp(&b.len()).then(b.cmp(a))
```

`then(x)` 的 `x` 是參數。呼叫函式之前，參數一定先算完。所以 `b.cmp(a)`（逐 byte 比字串）每一格都做，做完才發現長度已經分出勝負，用不到。

實測字串比較的次數（72 個字）：

| 寫法 | 字串比較 |
|---|---|
| loop 版（短路） | 3 次 |
| `max_by` + `then(b.cmp(a))` | 71 次 |
| `max_by` + `then_with(\|\| b.cmp(a))` | 3 次 |

`then_with` 收的是 closure，長度相同時才呼叫它。和問題 1 同一件事：沒人叫就不做。

| | 每次呼叫 |
|---|---|
| `longest_iter` 換成 `then_with` | 69–72 ns，和 loop 版同一級 |
| `longest_loop` 改成先算好兩個比較再 `then` | 261–270 ns，比 iter 版還慢 |

同一個寫法，工作量變了，速度就跟著變。

## 程式碼複盤

### 第四輪：通過，結案

實測：debug、release 輸出相同（4 行，和題目的表一致），rustc 和 clippy 沒有 warning。

✅ 這一輪解決的

- 🔴 1：`assert_eq!(hash_for, hash_iter);` 加上了，46 筆 key 和次數一次比完。
- 對答案的 assert 回來了：`tokens.len()` 對 72、`hash_for.len()` 對 46、前 5 名對那串答案、長度 ≥ 4 對 39。把 `tokenize` 的 `to_lowercase()` 拿掉重跑，這次會炸：

  ```
  assertion `left == right` failed
    left: 48
   right: 46
  ```

  第三輪同樣的破壞是安靜通過的。
- (a)、(b) 都答了，複盤寫在第一輪那兩題下面。

🟡 沒改的建議（不影響結案）

- 最長的字只比了 `l1 == l2`，沒有和 `"compiler"` 比。四項答案裡只剩這一項沒對。補一行 `assert_eq!(l1, "compiler");`。
- `main` 裡有幾行現在是多餘的：`c`、`c2` 和 `assert_eq!(c, c2, …)`（兩個 map 已經整個比過，個數必然相同）、`top_iter_5` 和 `assert_eq!(top_iter_5, top_for_5)`（同理）。`c` 可以直接用 `hash_for.len()`。
- assert 的訊息（`"不重複的字數 46"`）和 `// ← …` 註解可以刪。
- 變數名 `c`、`c2`、`c3`、`l1`、`l2`。
- 第一輪的 🟡 1–5：`to_lowercase().to_string()`、`filter` 的順序與 `is_ascii_alphabetic`、`or_insert(0)`、`then_with`、tuple 拆開。
- 三個實驗的「預測」沒填。

### 第三輪：🔴 2 解掉了，🔴 1 還差一行

實測：debug、release 輸出相同（4 行，和題目的表一致），rustc 和 clippy 沒有 warning。md 沒動。

✅ 這一輪解決的

- 🔴 2：`longest_iter` 改成 `.map_or("", |s| s.as_str())`。實測 `longest_loop(&[])` 和 `longest_iter(&[])` 都回傳 `""`，兩個版本一致了。
- 第二輪 🟡 1：每項先綁到變數，算一次，assert 和 `println!` 共用。
- 第二輪 🟡 3：輸出改用 `{}`，前 5 名用 `map` + `join` 印成 `the 8、to 4、…`，沒有引號和括號。
- 兩個版本只印一行。

🔴 必改

1. `assert_eq!(hash_for, hash_iter);` 還是沒有。三輪了，這一行沒出現過。現在比的是三個**從 map 算出來的東西**：key 的個數、前 5 名、最長的字。比的不是 map 本身。

   而且這一輪把「對答案」的 assert 拿掉了（`46`、那串前 5 名、`"compiler"` 都不在程式裡了），剩下的 assert 只問「兩個版本一不一樣」，不問「對不對」。兩個版本一起錯就全部通過。實測：把 `tokenize` 的 `to_lowercase()` 拿掉，

   ```
   不重複的字數: 48
   前 5 名 the 5、to 4、The 3、is 3、not 3
   最長的字 compiler
   長度 ≥ 4 的字數 39
   ```

   四個 assert 全過，結束代碼 0。`assert_eq!(c, c2, "不重複的字數 46")` 那句訊息寫著 46，但程式沒有任何地方拿 `c` 去和 46 比。

   兩種 assert 各管一件事，兩種都要：

   | | 問的是 | 寫法 |
   |---|---|---|
   | 兩個版本一致 | loop 版和 iter 版是不是同一件事 | `assert_eq!(hash_for, hash_iter);` |
   | 答案正確 | 算出來的是不是題目要的數字 | `assert_eq!(hash_for.len(), 46);` |

   `main` 開頭這樣就夠，後面只需要對 `hash_for` 一個做：

   ```rust
   let tokens = tokenize(TEXT);
   assert_eq!(tokens.len(), 72);
   let hash_for = count_loop(&tokens);
   let hash_iter = count_iter(&tokens);
   assert_eq!(hash_for, hash_iter); // 46 筆 key 和次數一次比完
   assert_eq!(hash_for.len(), 46);
   ```

沒答的兩題：第一輪最後的 (a)、(b)，md 裡還沒有答案。

🟡 建議（不擋結案）

- 變數名 `c`、`c2`、`c3`、`l1`、`l2`：看名字不知道是什麼。`unique`、`longest`、`long_count`。
- 第一輪的 🟡 1–5 都還在。`longest_iter` 的 `.then(…)` 也還沒換成 `.then_with(|| …)`。

**還沒結案，剩兩件**

1. 上面那條 🔴：加回對答案的 assert，加上 `assert_eq!(hash_for, hash_iter);`。
2. (a)、(b) 兩題，先預測再跑，答案寫在第一輪那兩題下面。

### 第二輪：未通過，只動了一半的 🔴 1

實測：debug、release 輸出相同（7 行），assert 全過，rustc 和 clippy 沒有 warning。這一輪只改了 `main`，其他函式和 md 都沒動。

✅ 這一輪解決的

- 四項都印出來了，數字和題目的表相同。

🔴 必改（都是第一輪留下的）

1. 還是沒有直接比兩個 map。你現在的做法是「兩個各自對答案」：各有 46 個 key、各自前 5 名正確。這只檢查了你列出來的那幾項，沒列的不會被檢查。實測一個只有次數不同的例子：

   ```
   key 數相同：true
   a == b：false
   ```

   題目要的是這一行，一次比完全部 46 筆：

   ```rust
   assert_eq!(hash_for, hash_iter);
   ```

   比過之後兩個 map 已知相同，後面的 `top_n`、印出都只要對一個做，不必每項印兩行。

2. `longest_iter` 的 `.unwrap()` 沒動。`longest_iter(&[])` 仍然 panic，`longest_loop(&[])` 回傳 `""`。改法在第一輪 🔴 2。

沒答的兩題：第一輪最後的 (a)、(b)，md 裡還沒有答案。

🟡 這一輪新增的

1. 每一項都算兩次：`assert_eq!` 裡算一次，`println!` 裡再算一次（`longest_loop`、`longest_iter`、`filter(…).count()`、`keys().count()`）。先綁到變數，算一次，用兩次：

   ```rust
   let long_count = tokens.iter().filter(|w| w.len() >= min_len).count();
   assert_eq!(long_count, 39);
   println!("長度 ≥ 4 的字數：{long_count}");
   ```

2. `assert_eq!` 的第三個參數（`"不重複的字數 46"`）只在**失敗**時印，通過時不會出現。而且失敗時 `left` / `right` 本來就會印出兩個值，再寫一次 46 沒有多給資訊。要嘛不寫，要嘛寫 assert 自己不知道的事（例如「count_loop 和 count_iter 結果不同」）。
3. `println!("最長的字 {:?}", …)` 印出來是 `"compiler"`，帶引號。`{:?}` 是 `Debug`，給開發者看；給人看的輸出用 `{}`。數字兩者相同。
4. 第一輪的 🟡 1–5 都還在（`to_string()`、`filter` 的順序、`or_insert(0)`、`then_with`、tuple 拆開）。不擋結案。

**還沒結案，剩三件**（和第一輪相同）

1. `assert_eq!(hash_for, hash_iter);`
2. `longest_iter` 的空輸入。
3. (a)、(b) 兩題，先預測再跑，答案寫在第一輪那兩題下面。

### 第一輪：邏輯都對，還沒結案

實測：`cargo q6`、`cargo q6r` 都編得過，所有 `assert_eq!` 通過，rustc 和 `cargo clippy` 都沒有 warning。`tokenize` 得到 72 個字（程式裡沒檢查這個數字，我量的）。畫面上什麼都沒印。

🔴 必改

1. 第 7 步沒做完，兩件：
   - 題目要「確認兩個計數版本結果相等」。你確認的是兩個 map 各有 46 個 key、各自的前 5 名正確。這推不出兩個 map 相等：其中一個 map 的第 6 名之後有個字次數不同，你的 assert 全部照過。直接比：

     ```rust
     assert_eq!(hash_for, hash_iter);
     ```

     `HashMap` 的 `==` 比內容，不看順序（問題 2）。
   - 題目要「印出」那張表的四項。現在全是 `assert_eq!`，跑起來沒有任何輸出。assert 可以留，四項要印。
   - 順手：`hash_for.keys().count()` → `hash_for.len()`。兩個一樣快（實測：n 從一千到一百萬，`keys().count()` 的時間不變。std 的 `Keys` 自己覆寫了 `count`，直接回傳 map 記著的數字，不走訪）。`len()` 只是直接說出你要的東西。

2. `words` 是空的時候，兩個版本行為不同。它們應該是同一件事的兩種寫法。實測：

   ```
   longest_loop(&[]) -> ""
   longest_iter(&[]) -> panic：called `Option::unwrap()` on a `None` value
   ```

   `max_by` 回傳 `Option`，就是在說「可能沒有最大的」。這個 `None` 要處理，不是 `unwrap` 掉。和 loop 版對齊：

   ```rust
   words
       .iter()
       .max_by(|a, b| a.len().cmp(&b.len()).then_with(|| b.cmp(a)))
       .map_or("", |s| s.as_str())
   ```

   `map_or(預設值, f)`：`None` 給預設值，`Some(s)` 給 `f(s)`。另一條路是兩個版本都回傳 `Option<&str>`，把「沒有字」交給呼叫者決定。兩個一致就好。

🟡 建議

1. `tokenize` 的 `.to_lowercase().to_string()`：`to_lowercase()` 已經回傳 `String`。再 `.to_string()` 是把這個 `String` 複製一份，原本那份丟掉。實測 heap 配置次數：現在 150 次，拿掉 `.to_string()` 是 78 次（72 個字，加 `Vec` 長大 6 次）。
2. 同一個函式，兩個小地方：
   - 先 `filter` 再 `map`。`split` 切出 80 段，其中 8 段是空字串，先丟掉再加工。
   - 題目說「英文字母」。`is_alphabetic` 是 Unicode 的字母，`'é'`、`'中'` 都算。`is_ascii_alphabetic` 才是 a–z、A–Z。這份 `TEXT` 兩者結果相同。

   ```rust
   text.split(|c: char| !c.is_ascii_alphabetic())
       .filter(|s| !s.is_empty())
       .map(|s| s.to_lowercase())
       .collect()
   ```

3. 計數的慣用寫法，少一個 closure。`or_insert(0)` 回傳 `&mut usize`（不在就先放 0），拿到之後 +1：

   ```rust
   *hash.entry(word.clone()).or_insert(0) += 1;
   ```

   `count_iter` 裡外層 closure 的參數叫 `x`，內層 `and_modify(|x| …)` 也叫 `x`。那是兩個不同的東西（一個 `&String`，一個 `&mut usize`）。外層改叫 `word`。
4. `longest_iter` 和 `top_n` 的 `.then(…)` → `.then_with(|| …)`（問題 5）。`top_n` 只排 46 筆，量不出差別，當習慣。
5. `top_n` 的 `|item| (item.0.as_str(), *item.1)` → `|(word, n)| (word.as_str(), *n)`。在參數的位置直接把 tuple 拆開，不用記 `.0`、`.1` 是誰。
6. 三個實驗的「預測」都空著。這題的實驗是先猜再跑，猜錯的地方才是模型的洞。q07 照做。

🟢 做得好

- `top_n` 的比較：次數 `b.1.cmp(&a.1)`（大的在前），字 `a.0.cmp(b.0)`（字母順序）。兩個 key 各自的方向都對。這是你寫的時候卡最久的地方。
- `longest_iter` 的 `max_by`：長的算大，字母在前面的算大（`b.cmp(a)`），方向對了。`sort_by` 和 `max_by` 用的是同一套「誰比較大」，一個把全部排好，一個只拿最大的那個。
- `top_n` 的流程：`collect` 成 `Vec` → `sort_by` → `truncate(n)`。回傳的 `&str` 借自參數 `map`，沒有多 clone 任何字串。
- `longest_loop` 用 `let mut r = "";` 當起點。`""` 是 `&'static str`，放得進任何 `&str` 的位置，不需要 `Option`，也不需要先拿第一個。
- `count_iter` 的 `fold`：`HashMap::new()` 當初值，`|mut acc, x|` 拿到 map 的所有權，改完交回去。沒有 `&`，沒有 clone 整個 map。
- 參數都是 `&[String]`，呼叫端傳 `&tokens`。
- 第 6 步的 closure 直接寫在 `filter` 裡，抓 `min_len`，沒有多餘的 `move`。
- 實驗 B 自己查到 HashDoS。

**還沒結案，剩三件**

1. 🔴 1：補上 `assert_eq!(hash_for, hash_iter)` 和四項輸出。
2. 🔴 2：`longest_iter` 的空輸入。
3. 這兩題先預測再跑，答案寫在下面：
   - (a) 實驗 C 的第二版，把 `lab_c` 改成只回傳數字。沒有任何 `&str` 離開 `lab_c`。編得過嗎？用問題 4「哪個 fn」那張表說明。

     ```rust
     fn lab_c(words: &str) -> usize {
         words
             .split(|c: char| !c.is_alphabetic())
             .map(|m| m.to_lowercase().as_str())
             .filter(|f| !f.is_empty())
             .count()
     }
     ```

     ```
     不行，同樣原因，
     .map(|m| m.to_lowercase().as_str())
     這fn結束就釋放了。
     ```

     **複盤**：對。這次主詞指到了 closure：`String` 在 closure 那一次呼叫結束時就被 drop，和 `lab_c` 回傳什麼無關。實測一樣是 E0515。

   - (b) 問題 2 漏答的那一小題。`top_n` 的 `sort_by` 拿掉 `.then(…)`，只留 `b.1.cmp(&a.1)`。`main` 印 `top_n(&hash_for, 3)`，連跑五次。會看到什麼？`sort_by` 是 stable sort（比較結果相等的元素，保持排序前的先後），為什麼這裡救不了？

   ```
   sort -> 長度降冪，然後相同長度下亂數排。
   ```

   **複盤**：現象對：前兩名固定是 `the 8`、`to 4`，第三名在 `is` / `not` / `value` 之間換（實測）。用詞：排的是「次數」不是「長度」。有一處模型要修。

   「相同的亂數排」：`sort_by` 自己不會亂排。它是 stable，平手的元素**照排序前的順序**留著。實測把輸入順序固定的 `Vec` 用同一個比較排三次，三次結果相同：

   ```rust
   fn main() {
       // 輸入順序固定，次數有平手
       let mut v = vec![("value", 3), ("the", 8), ("not", 3), ("to", 4), ("is", 3)];
       v.sort_by(|a, b| b.1.cmp(&a.1)); // 沒有 tie-break
       println!("{:?}", v);
   }
   ```

   ```
   [("the", 8), ("to", 4), ("value", 3), ("not", 3), ("is", 3)]
   ```

   平手的三個維持 `value`、`not`、`is`，就是輸入的先後。

   | 誰 | 做什麼 |
   |---|---|
   | `map.iter()` | 照 bucket 的順序交出元素。這個順序每次執行不同（問題 2）。**亂的源頭在這裡** |
   | `sort_by`（stable） | 平手的照輸入順序留著。它忠實保留了那個亂的順序 |
   | `.then(a.0.cmp(b.0))` | 讓任兩個元素都不平手。輸入順序從此不影響結果 |

   所以 stable 救不了：它保留的是輸入順序，而輸入順序本身每次不同。`top_n` 要排序是因為 map 的順序和次數無關；要 tie-break 是因為不這樣結果就不固定。

## 交卷

commit 之後說「複盤 q06」。
