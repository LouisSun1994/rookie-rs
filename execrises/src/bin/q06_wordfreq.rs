use std::collections::HashMap;

fn main() {
    const TEXT: &str = "\
The crab walks sideways because the crab has no reason to walk straight.
The borrow checker is not your enemy; the borrow checker is your first reviewer.
A value has one owner, and when the owner goes away the value goes away.
You can lend a value to many readers or to one writer, but not both.
The compiler is strict so that the program at runtime does not have to be.";

    let tokens = tokenize(TEXT);
    assert_eq!(tokens.len(), 72);

    let hash_for = count_loop(&tokens);
    let c = hash_for.keys().count();
    let hash_iter = count_iter(&tokens);
    let c2 = hash_iter.keys().count();
    assert_eq!(hash_for, hash_iter); // ← 兩個 map 整個比
    assert_eq!(hash_for.len(), 46); // ← 答案對不對
    assert_eq!(c, c2, "不重複的字數 46");
    println!("不重複的字數: {}", c);

    let top_for_5 = top_n(&hash_for, 5);
    let top_iter_5 = top_n(&hash_iter, 5);
    assert_eq!(top_iter_5, top_for_5);
    println!(
        "前 5 名 {}",
        top_for_5
            .iter()
            .map(|(word, n)| format!("{word} {n}"))
            .collect::<Vec<String>>()
            .join("、")
    );
    assert_eq!(
        top_for_5,
        [("the", 8), ("to", 4), ("is", 3), ("not", 3), ("value", 3)]
    ); // ← 答案對不對

    let l1 = longest_loop(&tokens);
    let l2 = longest_iter(&tokens);
    assert_eq!(l1, l2, "最長的字 compiler");
    println!("最長的字 {}", l1);

    // main 裡宣告 let min_len = 4;
    // 用一個抓住 min_len 的 closure 配 .filter()，算出 72 個字裡長度大於等於 min_len 的有幾個。
    let min_len = 4;
    let c3 = tokens.iter().filter(|f| f.len() >= min_len).count();
    assert_eq!(39, c3, "長度 ≥ 4 的字數 39");
    println!("長度 ≥ 4 的字數 {}", c3);
}

// 以「不是英文字母的字元」切開，去掉空字串，全部轉小寫。應該得到 72 個字。
fn tokenize(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphabetic())
        .map(|s| s.to_lowercase().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

// 用 for 和 entry API 計數。
fn count_loop(words: &[String]) -> HashMap<String, usize> {
    let mut hash = HashMap::new();
    for word in words {
        hash.entry(word.clone())
            .and_modify(|x| *x += 1)
            .or_insert(1);
    }
    hash
}

// 函式內不准出現 for，用 iterator 方法完成（例如 fold）。
fn count_iter(words: &[String]) -> HashMap<String, usize> {
    words.iter().fold(HashMap::new(), |mut acc, x| {
        acc.entry(x.clone()).and_modify(|x| *x += 1).or_insert(1);
        acc
    })
}

// 依次數由大到小排序，次數相同依字母順序，取前 n 個。
fn top_n(map: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut v = map
        .iter()
        .map(|item| (item.0.as_str(), *item.1))
        .collect::<Vec<(&str, usize)>>();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v.truncate(n);
    v
}

// 找出最長的字（長度相同取字母順序最前面的），寫兩個版本
// for 加自己維護的「目前最佳」變數
fn longest_loop(words: &[String]) -> &str {
    let mut r = "";
    for word in words {
        if word.len() > r.len() || (word.len() == r.len() && word.as_str() < r) {
            r = word.as_str();
        }
    }
    r
}
// iterator 方法
fn longest_iter(words: &[String]) -> &str {
    words
        .iter()
        .max_by(|a, b| a.len().cmp(&b.len()).then(b.cmp(a)))
        .map_or("", |s| s.as_str())
}
