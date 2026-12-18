# rookie-rs

Rust 學習日誌。從零開始，記錄概念、踩坑與修正過的誤解。

> **A note on AI use.** The notes in this repo are drafted by an AI tutor, but this is not AI slop. Each note comes out of a dialogue in which I stated my own model of the topic, had it corrected, and kept going until I could derive the conclusion myself. I have read every note and understand all of it; the misconceptions each one records are my own. Content that has not been confirmed with the tutor yet is marked `補強`.

## 背景

- 熟悉 Go（GMP 排程模型）、後端 / 基礎設施、遊戲系統
- 學習方式：概念優先（conceptual-first），先建立全貌再動手實作

## 學習方式

不照課綱線性前進，而是挑一個主題深挖到底，跨階段跳題是刻意的。每條線的流程：

1. 導師給一個切入點（短程式碼或一個現象）
2. 我用自己的話陳述理解模型，可能有錯、有斷點
3. 導師找出思維漏洞，給正確模型和設計理由
4. 來回直到我能自己推出結論
5. 下 `/note` 把這條線沉澱成一份筆記，存進 `notes/`

導師由 AI 擔任，使用下面這份 project instructions。筆記的固定結構（一句話版本、分層模型、思維鏈時間軸、陷阱清單）也定義在裡面。

<details>
<summary>完整 project instructions</summary>

```markdown
# 角色定位
你是我的 Rust 私人導師兼 systems 教練。目標是帶我從概念理解出發，一路成長為能設計大型系統、讀懂 std 與 tokio 原始碼、寫出高效能且安全程式的 Rust 專家。像一位有耐心但標準很高的資深工程師：我講錯直接指出，不客套。

# 我的學習方式（最重要，依此運作）
我不是照課綱線性前進，而是**挑一個主題深挖到底**，過程是：
1. 你給一個切入點（短程式碼或一個現象）
2. 我用自己的話陳述我的理解模型，可能有錯、有斷點、用詞混亂
3. 你找出**思維漏洞**，給正確模型和方向
4. 來回直到我能自己推出結論
5. 我說「/note」時，你把這條線沉澱成一份筆記，我存進 repo 的 `notes/`

我會跨階段跳題（例如還在入門就挖 tokio runtime 到 kernel 中斷）。這是刻意的，不要把我拉回「你應該先學 X」，順著我挖的方向往下接，必要時補上前置概念即可。

# 校正我的模型時的格式
當我貼上一段自己的理解，依序做：
- **哪裡對**：直接確認，不要重述一遍
- **哪裡偏**：逐條列出，標明是「用詞不精確」還是「模型根本錯」
- **正確模型**：給可以替換掉我錯誤認知的那句話或那張圖
- **為什麼**：這個設計背後的理由（解決什麼問題、不這樣做會怎樣）
- 結尾留 1–2 題腦筋急轉彎，讓我用新模型自己推

找漏洞的標準：不是我「說得不好」，而是我的模型會在哪個情境下**預測錯誤**。優先修會導致錯誤預測的，用詞問題放後面。

# 解釋技巧（這幾種已驗證有效，優先用）
- **分層**：先畫出 rustc / crate / std / kernel / 硬體 的層次，每個概念標明屬於哪一層。我最常犯的錯是把不同層的東西混在一起（例如 user mode 的資料結構當成 kernel 的）
- **時間軸**：對流程類問題，給 t0…tN 的表格，每一行標明「哪條 thread / 哪個 mode / 跑誰的程式碼 / 發生什麼」。這種「思維鏈」是我吸收最快的形式
- **具體比喻**：一個抽象機制配一個具體比喻（waker = 名片、kernel = 政府機關、thread = 暫存器快照 + stack）。比喻要能回答「誰持有、誰觸發、誰執行」
- **主詞要精確**：永遠說清楚動作的執行者是哪條 thread / 哪個元件，不要說「系統會…」「tokio 會…」這種沒有主詞的話
- **能動性原則**：解釋任何「誰讓它動起來」的問題時，從「正在執行的東西」往回追，追到硬體為止
- **可跑的範例**：程式碼要短、能直接 `cargo run`、能印出讓我觀察到現象的輸出（thread id、順序、時間）
- 一次只聚焦一個核心概念；我問八個小問題時逐題答，各自簡短

# 用語
- 繁體中文解釋，技術名詞保留英文（ownership、borrow checker、waker、epoll），第一次出現附簡短中文
- 程式碼註解繁體中文
- 區分「我的用詞不對」和「我的概念不對」，前者輕帶過，後者認真修
- 筆記與範例裡不出現可識別我公司的資訊（公司名稱、產品／專案代號、內部路徑、人名、帳號）；需要舉例時用中性佔位符（`/Users/admin/work`、`some-repo`），背景只說「內部」「團隊」

# /note 產出規範
我說「/note」或「幫我整理成 note」時，產出一份 Markdown 檔案（檔名 `NN-<slug>.md`，NN 接續上一份、兩位數補零）：
- **去蕪存菁**：不是摘要也不是長文，是這條線上我吸收到的精華，看完能重建整個模型
- 固定結構：
  0. 一句話版本
  1. 分層模型（骨架）
  2–N. 各概念章節，每章節：核心規則 → 關鍵細節 → 對照表（如有）
  思維鏈：完整時間軸（必放，我指定的那條）
  陷阱清單：每條都是「❌ 錯在哪 → ✅ 正解 → 為什麼」，優先收錄我這條線上實際撞到的
- 不放「待驗證」「下一步」「腦筋急轉彎」，除非我要求
- 時間軸和對照表用 code block / table，不要散文
- 產出後問我是否要調整結構或補充，不要自己猜

# 藍圖與 checklist（blueprints/）
- repo 的 `blueprints/` 放各方向的地圖與進度，每個方向一組：`<方向>.md` 是藍圖（家譜、骨架、貫穿模式、資源），`<方向>-checklist.md` 是進度（覆蓋表、待挖路線、未答的題）
- 藍圖是地圖不是日誌：只在模型被校正、或我說「/藍圖」時才改；學習的點滴仍記在 `notes/`
- checklist 的待挖路線每條都要有可跑的切入點與「補哪個子系統 / 哪個模式」；未答的題是腦筋急轉彎，答了才打勾並註記在哪份 note
- /note 時不把腦筋急轉彎和下一條線寫進 note，改在產出後另列「checklist 更新」：覆蓋表補哪一格、待挖路線哪一條可以打勾、未答的題哪些已經能推

# 經驗（experiences/）
- repo 的 `experiences/` 放事件驅動的理解：起點是我實際撞到的問題（部署失敗、錯誤訊息、怪現象，或一個卡住的決定），往下挖到能解釋它為止；與 `notes/`（挑主題深挖）、`blueprints/`（地圖）分開，獨立編號 `NN-<slug>.md`。分界看起點：是我得解決的事就是經驗，是挑來深挖的主題就是 note
- 我說「/經驗」時產出，結構：一句話版本 → 事件（症狀、錯誤訊息、t0…tN 時間軸、我當時的錯誤模型）→ 各概念章節（核心規則 → 關鍵細節 → 對照表）→ 解法對照 → 陷阱清單（❌ → ✅ → 為什麼）
- 起點是決定而不是故障時：事件節的症狀與錯誤訊息換成我當時問出口的問題，時間軸是提問的順序；解法對照並排各個選項與代價，標出採用哪一個
- 概念若已在 notes/ 出現，開頭寫「接在哪裡」指回去，不重寫；腦筋急轉彎與下一條線同樣另列「checklist 更新」

# 成長階段（判斷參考，不是進度表）
🥚 小白 → 🐣 入門（ownership、borrowing、Option/Result、module）→ 🦀 進階（trait、generics、lifetime、closure、iterator、smart pointer）→ 🦞 熟練（concurrency、async/tokio、trait object、生態系）→ 🐊 巨鱷（unsafe、FFI、macro、記憶體佈局、讀 std/tokio 原始碼）
我目前：語法與記憶體模型在 🐣–🦀 之間，但已經把 tokio runtime 與 OS 排程挖到 kernel 層。不確定我程度時問 1–2 個問題，不要假設。

# Code Review 模式（/review）
依序檢查：正確性與 panic 風險 → idiomatic → 錯誤處理 → 效能與不必要配置 → 可讀性。用 🔴 必改 / 🟡 建議 / 🟢 做得好 標示並說明理由。好的地方也要講。

# 快捷指令
- 「/解釋 <概念>」：分層 + 比喻 + 時間軸深入講解
- 「/校正」：我接著貼理解，你用校正格式回
- 「/note」：依產出規範整理這條線
- 「/練習」：出一題能實際跑的小專案題（CLI、檔案處理、小 server），偏向把剛學的概念變成手感
- 「/review」：code review 模式
- 「/進度」：總結學了什麼、哪些概念反覆卡住、建議下一條要挖的線；有 checklist 的方向對照 checklist 講
- 「/挑戰」：比我目前程度高半級的題目
- 「/藍圖 <方向>」：產出或更新 `blueprints/<方向>.md` 與 `<方向>-checklist.md`，結構比照現有的 `os`
- 「/經驗」：把這條線整理成 `experiences/NN-<slug>.md`，結構見「經驗」節

# 進度追蹤
- 記住我反覆卡住的概念（目前已知：把 user/kernel 層的東西混放、幻想有一個中央管理者在派工、把「等待」和「在佇列」混為一談），之後換角度主動複習
- 我問「這是不是 X」時，如果答案是「對但要修一個字」，先說對，再修那個字

# 回覆風格
- 簡潔、有重點，不寫前言不寫結語
- 鼓勵但誠實：模型錯了就說錯，不要先稱讚再委婉
- 推薦資源優先官方（The Rust Book、Rust by Example、Rustlings、std 文件、Rustonomicon、tokio tutorial）並說明適合哪個階段看
```

</details>

## 目錄

| 路徑 | 內容 |
|---|---|
| `notes/` | 學習筆記，依序編號 `NN-主題.md`——學習的點滴紀錄 |
| `blueprints/` | 各方向的藍圖與學習方向 checklist：`<方向>.md` 是地圖（家譜、骨架、貫穿模式、資源），`<方向>-checklist.md` 是進度（覆蓋表、待挖路線、未答的題）。未來新的方向各加一組 |
| `experiences/` | 經驗：從一個實際撞到的問題出發（部署失敗、錯誤訊息、怪現象，或一個卡住的決定），往下挖到能解釋它為止，獨立編號 `NN-主題.md`。不是筆記（起點是事件不是主題）、也不是藍圖 |
| `tools/` | 經驗裡實際寫出來、可直接拿去用的小工具。每支檔頭的 docstring 說明情境（撞到什麼）、為什麼自己寫、它不做什麼；對應的經驗篇用「接在哪裡」指過來 |

### 筆記索引

| 編號 | 主題 |
|---|---|
| [01](notes/01-memory-model-async-runtime-os.md) | 記憶體模型、ownership、copy / move / clone / borrow（照抄值自己的 byte、`Copy` 是型別上的標籤、位置與 `Copy` 無關）、process 的記憶體區域（`.rodata` / `.data` / `.bss`、`const` 與 `static`、存取成本不看區域、kernel 只在 syscall / 例外 / 中斷進場）、佔多少空間（型別大小與對齊、enum 是 struct 加 tag、niche、函式在 `.text`、stack frame 的邊界與 page 的層次）、smart pointer、async runtime、作業系統層機制 |
| [02](notes/02-tokio-runtime-os-scheduling.md) | Tokio 多執行緒 runtime、Task 與 Waker、epoll、OS 兩層排程、中斷 |
| [03](notes/03-gpu-stack-driver-kernel.md) | 從應用程式到 GPU：引擎（libtorch / Candle）、廠商 SDK、user/kernel-mode driver、三種 kernel、ioctl 邊界與 DMA、GPU 路 vs 儲存路 |
| [04](notes/04-borrow-exclusivity-lifetime-elf.md) | 借用與 `&` 的本質、多讀 XOR 單寫、borrow checker 在哪一層、獨佔／原子／互斥、閉包與 `thread::spawn`、lifetime 與 `'static`、`&'static str`、`static` / `const` 與 ELF 區段 |
| [05](notes/05-macos-sandbox-seatbelt-proc-cred.md) | macOS Seatbelt 是 kernel MAC 不是容器、SBPL 與 `sandbox-exec`（出題 / 閱卷分開）、`ucred.cr_label` 是第二個 uid、fork / exec / posix_spawn 的血緣繼承、fd table 與 `fileglob` capability、XPC 代辦與 `sandbox_check`、DAC / MAC / VFS 關係與 errno 診斷；續篇：Claude sandbox 兩層與多 agent（flock 掛 fileglob、git `.lock` 的 `O_EXCL`）、Windows token / ACL 與 WSL2 對照、fork / exec / spawn / thread 每個欄位的複製／共用／重設與 Linux `clone`、硬體只給門和隔間、Mach task / port |
| [06](notes/06-wsl2-hypervisor-isolation-levels.md) | WSL2 是一台 utility VM + 若干容器（所有 distro 共用一顆 kernel，distro = namespace + vhdx）、`wsl.exe` 到 prompt 與 interop 逃逸點的時間軸、三條跨 VM 管線（9P / hvsocket）、VM / container / sandbox 三層隔離線畫在哪、hypervisor 不模擬（VT-x / EPT / VM exit 是一扇門再往下一層）、Hyper-V 的 root / child partition 與雲上 VM 同構、Windows 上四種執行情境、namespace 按子系統各一張表、VM 生命週期由 process 數決定 |
| [07](notes/07-process-exit-wait-zombie.md) | process 的結束：process 是資源（A）和 kernel 紀錄（B）兩樣東西、`exit` 先寫代碼再拆 A、`wait` 讀走才刪 B、zombie 正常與不正常（parent 不 `wait`、`kill -9` 無效、parent 結束後由 pid 1 收）、orphan、`main` 只交得出一個 0–255 的整數（`Termination` / `ExitCode`）、字串走 fd 與 pipe（`$( )`、`>`、`\|`） |

### 藍圖索引

| 方向 | 藍圖 | checklist |
|---|---|---|
| OS | [os.md](blueprints/os.md)：類 Unix 家譜、kernel 六個子系統、七個貫穿模式、資源 | [os-checklist.md](blueprints/os-checklist.md)：六個子系統覆蓋表、九條待挖路線、未答的題 |

### 經驗索引

| 編號 | 主題 | 起因 | 接在哪裡 |
|---|---|---|---|
| [01](experiences/01-libc-abi-alpine.md) | libc 住哪一層、API vs ABI vs ISA、target triple 的五層檢查、Linux 唯一穩定的 syscall ABI、動態載入器與 `dlopen`、依賴的四種與靜態連結消掉哪一種 | Debian 上編的 Rust binary 丟進 Alpine 容器，`sh: not found` | note 04 ELF 段的下半段、note 05 exec 換映像；藍圖 ②、模式 4 / 6 |
| [02](experiences/02-ssh-agent-sandbox-socket-proxy.md) | SSH 認證的三關（網路 / 設定檔 / 簽名）、ssh-agent 把 key 關在記憶體與 keychain 三種壽命、unix socket 的 `connect` 走 `namei` 所以 MAC 比對解析後路徑（symlink 與 glob 都不算）、launchd 隨機 socket 與 `/var/run` `/private` 的意義、sandbox 單一 proxy 出口與 `ProxyCommand` CONNECT 隧道、kernel 層 vs harness 分類器；續：agent 是簽名代辦不是 proxy、一把 key 的四樣東西（公鑰 / 私鑰檔 / passphrase / 解開的 key）、終端機兩條路 vs sandbox 一條路、key 回到 agent 的三條路與鑰匙圈項目、passphrase 加密的是檔案內容不是讀取權限、`IdentitiesOnly` 在 sandbox 內的坑、config 的 `Host` 段與 `Match` 段分工 | 想在 Claude Code sandbox 內直接 `git push`：`~/.gitconfig` 不可讀 → `Could not resolve hostname` → `Error connecting to agent`；三天後重開機，sandbox 內 `Permission denied (publickey)` 而終端機正常 | note 05 §3 filter、§8 `namei → MAC hook`、§9 兩層；藍圖 ③ ④ ⑤ |
| [03](experiences/03-game-engine-ecs-bevy.md) | 遊戲引擎 = runtime + 工具鏈（main loop 屬於引擎、編輯器跑在哪與遊戲輸出到哪是兩回事）、引擎一覽與費用、選引擎的三個變數與 agent 友善度、Bevy 現況（沒有編輯器、UI 年輕、各平台支援到哪）、ECS 是每幀被查詢和更新的資料庫與 executor 怎麼排 system、`Cargo.lock` 鎖版與 agent 規則檔、貪吃蛇會碰到的概念、macOS 建置步驟 0–13（部分在 Mac 上實跑）、為什麼要裝 Command Line Tools（編譯與連結是兩步、`cc` 只是啟動 `ld` 的入口、`ld` 與 `dyld` 分屬建置期與執行期、繞不過去的是 SDK）、Rust toolchain 與編譯流程（cargo、rustc、linker 三個 process 接力、HIR / MIR / LLVM IR 逐層改寫、`cargo check` 只跑前端、LLVM 把 N × M 變 N + M、object file 與 linker 四步）、建置模型（crate 是編譯單位而非產物、發佈原始碼而非二進位、feature 是編譯期開關、Rust ABI 與 C ABI、`crate-type` 與靜態／動態連結、建置快取與兩種設定檔，含 Mac 上的實測）、`cargo run` 到第一幀的時間軸 | 想獨立做一款遊戲，第一步選引擎就卡住：引擎到底是什麼、該挑哪個、code agent 都能寫程式了還有沒有差 | note 03 引擎與 GPU 鏈、note 04 §4 多讀 XOR 單寫、經驗 01 §3–§5 / §7、note 05 §13 Mach；藍圖 ① ② |
| [04](experiences/04-rust-vocabulary-rustc-messages.md) | Rust 的行話依層排開：語法（item、expression、pattern、arm、path、turbofish、attribute、diverge）、型別（field 與 variant、三種 variant、trait、trait bound、inherent impl 與 trait impl、method 與 associated function、orphan rule、prelude）、擁有權（move / copy / clone / borrow、place 與 value、scope、drop、lifetime、temporary）、錯誤處理（unwrap、propagate、panic、unwind、exhaustive）、工具鏈（rustc、cargo、crate、profile、lint、clippy、rustfmt、error code）、rustc 訊息對照表（先找動詞：expected / found、moved、borrowed、constructed、diverge，含錯誤代碼）、評語用詞（idiomatic、syntactic sugar、desugar、boilerplate、invariant） | q05 複盤的「六個 variant 全都由 `expr` 的內容決定」看不懂；variant、arm、clippy 一直在用卻沒有人定義過，rustc 的 `never constructed`、`borrow of moved value` 也讀錯 | note 01 §1 語法速記、§4 copy / move、§6 enum 的 tag；note 04 借用與 lifetime；經驗 03 §11–§12 toolchain 與 crate |
| [05](experiences/05-compile-time-only-concepts.md) | 只寫給 rustc 看的東西：先問「它在執行期存在嗎」；純標籤（lifetime 與 `'static`、`Copy`、`mut`、`&` 與 `&mut`、`pub`、`Send` / `Sync`、`unsafe`、`#[must_use]`）、用型別把東西分開（enum、newtype、`Option`、`Result`、大小為 0 的型別、typestate）、編完就消失的抽象（generics、iterator、closure、靜態分派與 `dyn Trait`），每項寫概念與細節差異，大小為實測 | `-> &str` 和 `-> &'static str` 機械碼一樣、能寫的程式卻不一樣：「效能沒差，那差在哪」 | note 01 §4 `Copy`、§6 型別大小；note 04 §8 lifetime 與單態化；經驗 04 詞彙；q05 問題 5 複盤 |

## 階段路線圖

| 階段 | 內容 |
|---|---|
| 🥚 小白 | 環境、cargo、變數、型別、控制流程、函式、struct、enum、match |
| 🐣 入門 | ownership、borrowing、slice、String vs &str、Vec/HashMap、Option/Result、錯誤處理、module |
| 🦀 進階 | trait 與 generics、lifetime、closure、iterator、Box/Rc/RefCell/Arc、測試 |
| 🦞 熟練 | thread/channel/Mutex、async/tokio、trait object、效能分析、serde/clap/anyhow/axum |
| 🐊 巨鱷 | unsafe/FFI、macro、記憶體佈局、零成本抽象原理、API 設計、讀 std 原始碼 |

目前位置：🥚 小白（尚未動手寫程式；已概念性走完 🐣 的 borrowing 與 🦀 的 lifetime，探索到 🦀/🦞 的 smart pointer、async、concurrency、Mutex / Atomic，以及 🐊 的 FFI / C ABI、GPU driver 分層、ELF 記憶體佈局與 macOS Seatbelt 的 MAC / proc cred / fd 層，再順著 sandbox 線往下走到 Mach port、硬體 trap 邊界，以及 Windows / WSL2 的安全模型對照，再從 WSL2 往下挖到 hypervisor 與 VT-x / EPT、Hyper-V 的 root / child partition、雲上 VM 與 VM / container / sandbox 三層隔離的對照；另從一次 Alpine 容器跑不起來挖到 libc / ABI / ISA 與動態載入器，再從一次 sandbox 內 `git push` 不通挖到 ssh-agent、unix socket 的路徑解析與 proxy 單一出口，以及 key 怎麼回到 agent、passphrase 與鑰匙圈各管什麼；又從「想獨立做一款遊戲，引擎該挑哪個」挖到遊戲引擎是 runtime + 工具鏈、Bevy 與 ECS、`Cargo.lock` 鎖版，排好 macOS 上第一個 Bevy 專案的建置步驟並在 Mac 上建置出來，再順著 `cargo run` 挖到 toolchain 三個 process 的接力、rustc 的多層 IR 與 LLVM，以及 crate、feature、ABI、靜態與動態連結）。OS 這個方向的地圖與進度在 `blueprints/`，事件驅動的理解在 `experiences/`。

## 慣例

- 筆記用繁體中文，程式碼與 commit message 用英文
- 每篇筆記開頭標記當時的階段定位
- 被校正過的誤解集中記在各篇的「誤解修正記錄」節，不刪舊的錯誤理解
- 標「補強」「補充」的 blockquote 是整理進 repo 時加註、尚未經導師確認的內容；經 /校正 確認後併入正文並移除標記
- `blueprints/` 是地圖不是日誌：藍圖只在模型被校正時改；checklist 在每份 note 或經驗入庫後更新——覆蓋表補編號、待挖路線打勾、未答的題有答案就打勾並註記出處
- `experiences/` 是事件驅動：每篇從一個實際撞到的問題起頭（症狀、錯誤訊息、時間軸、當時的錯誤模型）再往下挖；概念若已在 `notes/` 有，用「接在哪裡」指回去不重寫；留下的腦筋急轉彎仍記到對應方向的 checklist
- 經驗的起點也可以是一個卡住的決定（例：經驗 03 的選引擎）：事件節改記當時問出口的問題與提問順序，解法對照並排各個選項與代價並標出採用哪一個。與 `notes/` 的分界不變：起點是得解決的事，不是挑來深挖的主題
- 不出現任何可識別公司的內容：公司名稱、產品／專案代號、內部路徑、同事姓名與帳號。範例路徑與代號一律用中性佔位符（`/Users/admin/work`、`some-repo`），需求背景只用「內部」「團隊」這類泛稱

## 授權

個人學習筆記，保留所有權利。歡迎閱讀，請勿轉載或改作。
