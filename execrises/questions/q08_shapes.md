# q08：圖形與 trait

檔案：[`src/bin/q08_shapes.rs`](../src/bin/q08_shapes.rs)

## 背景

trait 定義「一組能力」，不同型別各自實作。用 trait 寫函式有兩條路：

- generics（泛型）：`fn f<T: Shape>(s: &T)`
- trait object：`fn f(s: &dyn Shape)`

兩者寫起來很像，底層完全不同。這題兩種都寫，然後比較。

## 要做的事

1. 定義 trait：
   ```rust
   trait Shape {
       fn name(&self) -> String;
       fn area(&self) -> f64;
       // 有預設實作的方法
       fn describe(&self) -> String {
           format!("{} 面積 {:.2}", self.name(), self.area())
       }
   }
   ```
2. 三個型別各自實作 `Shape`：
   - `Circle { r: f64 }`
   - `Rect { w: f64, h: f64 }`
   - `Triangle { a: f64, b: f64, c: f64 }`（三邊長，面積用海龍公式）

   其中一個要覆寫 `describe`，多印一項自己特有的資訊。
3. 幫 `Rect` 實作 `std::fmt::Display`，讓 `println!("{}", rect)` 印出 `Rect(3x4)`。
4. 三個印出 `describe()` 的函式：
   - `fn print_static<T: Shape>(s: &T)`
   - `fn print_impl(s: &impl Shape)`
   - `fn print_dyn(s: &dyn Shape)`
5. `fn sum_same<T: Shape>(items: &[T]) -> f64`：同一種圖形的面積總和。
6. 把三種圖形放進同一個 `Vec<Box<dyn Shape>>`，然後：
   - `fn total_area(shapes: &[Box<dyn Shape>]) -> f64`
   - `fn largest(shapes: &[Box<dyn Shape>]) -> Option<&dyn Shape>`
7. `main` 用 `Circle { r: 1.0 }`、`Rect { w: 3.0, h: 4.0 }`、`Triangle { a: 3.0, b: 4.0, c: 5.0 }` 驗證：

   | 項目 | 預期 |
   |---|---|
   | 圓面積 | `3.14` |
   | 矩形面積 | `12.00` |
   | 三角形面積 | `6.00` |
   | `total_area` | `21.14` |
   | `largest` | 矩形 |

## 實驗

每個都先預測，再試。預測和結果直接寫在各實驗下面。

### 實驗 A

宣告 `let v: Vec<dyn Shape> = Vec::new();`（沒有 `Box`）

**預測**：

**結果**：

```
不可編譯，因為dyn Shape 不是 Sized 不能放在stack宣告。


error[E0277]: the size for values of type `dyn Shape` cannot be known at compilation time
   --> src/bin/q08_shapes.rs:12:12
    |
 12 |     let v: Vec<dyn Shape> = Vec::new();
    |            ^^^^^^^^^^^^^^ doesn't have a size known at compile-time
    |
    = help: the trait `Sized` is not implemented for `dyn Shape`
note: required by an implicit `Sized` bound in `Vec`
```

### 實驗 B

把一個 `Circle` 和一個 `Rect` 放進同一個陣列，傳給 `sum_same`

**預測**：

**結果**：

```
不能編譯，因為sum_same參數是指定T的slice要固定struct。


error[E0277]: the trait bound `Box<dyn Shape>: Shape` is not satisfied
  --> src/bin/q08_shapes.rs:11:14
   |
11 |     sum_same(&shapes[0..1]);
   |     -------- ^^^^^^^^^^^^^ the trait `Shape` is not implemented for `Box<dyn Shape>`
   |     |
   |     required by a bound introduced by this call
```

### 實驗 C

印出這四個型別的 `std::mem::size_of`，先寫下預測：
`&Circle`、`&dyn Shape`、`Box<Circle>`、`Box<dyn Shape>`

**預測**：

**結果**：

```
&Circle -> f64(one field) 8
Shape -> fat pointer (指向資料&trait介面) 8*2=16
Box -> ptr 8
```

```rust
println!(
        "&Circle {} &dyn Shape {} Box<Circle> {} Box<Rect> {} Box<Triangle> {}",
        std::mem::size_of::<&Circle>(),
        std::mem::size_of::<&dyn Shape>(),
        std::mem::size_of::<Box<Circle>>(),
        std::mem::size_of::<Box<Rect>>(),
        std::mem::size_of::<Box<Triangle>>(),
    );
```

```
&Circle 8 &dyn Shape 16 Box<Circle> 8 Box<Rect> 8 Box<Triangle> 8
```

## 問題

回答直接寫在各題下面。

### 問題 1

實驗 C：`&dyn Shape` 比 `&Circle` 多出來的那些 bytes 裡面放的是什麼？

**回答**：

```
&dyn Shape 比 &Circle 多了一個指向trait介面
```

### 問題 2

`print_static(&c)` 和 `print_dyn(&c)` 都會呼叫到 `Circle` 的 `area`。「要呼叫哪一個 `area`」這件事，在兩種寫法裡分別是誰決定的、在編譯期還是執行期決定的？

**回答**：

```
<T:Shape> T 泛型編譯決定
&dyn Shape 型別 執行時決定
```

### 問題 3

`print_static` 分別用三種圖形各呼叫一次。編出來的執行檔裡，`print_static` 的機器碼有幾份？`print_dyn` 有幾份？各自的代價是什麼？

**回答**：

```
print_static 同 print_impl -> 都是要確定struct，所以在compile時候就已經確定是什麼struct，因此跑三次不同Shape，就會有三個stack分別表示三種圖形。
print_dyn -> 這次動態的，所以理論上stack只有要一個變數在表示具體是指向哪個圖形(在heap中)，這是透過Box實現的，
但這邊我的寫法不確定是不是這意思，因為我宣告了三種變數在呼叫三次print_dyn()，感覺不是這意思，
但下面我用for..loop的我認為是這意思。
幫我解惑。
```

### 問題 4

實驗 A：編譯器抱怨的是什麼？為什麼加上 `Box` 就可以？

**回答**：

```
反饋的是 &dyn Shape 這不是 Sized 型別
改成Box 就是 Sized 型別
```

### 問題 5

`print_impl` 的底層和 `print_static`、`print_dyn` 哪一個相同？

**回答**：

```
我認為是同 print_static
```

## 交卷

commit 之後說「複盤 q08」。
