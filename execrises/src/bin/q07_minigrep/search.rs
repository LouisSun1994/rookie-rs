pub fn search<'a>(pattern: &str, contents: &'a str, ignore_case: bool) -> Vec<(usize, &'a str)> {
    let mut rs: Vec<(usize, &'a str)> = vec![];
    for (i, line) in contents.lines().enumerate() {
        let ignore_borrow_line;
        let ignore_borrow_pat;
        let pat = if ignore_case {
            ignore_borrow_pat = pattern.to_lowercase();
            ignore_borrow_pat.as_str()
        } else {
            pattern
        };
        let li = match ignore_case {
            true => {
                ignore_borrow_line = line.to_lowercase();
                ignore_borrow_line.as_str()
            }
            false => line,
        };
        if li.contains(pat) {
            rs.push((i + 1, line));
        }
    }
    rs
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_result() {
        let pattern = "duct";
        let contents = "\nRust:\n\n duct\n\ncrate";

        assert_eq!(vec![(4, " duct")], search(pattern, contents, false));
    }

    #[test]
    fn case_insensitive() {
        let pattern = "Duct";
        let contents = "\nRust:\n\n duct\n\ncrate";

        assert_eq!(vec![(4, " duct")], search(pattern, contents, true));
        // 反過來：pattern 小寫，內容大寫
        assert_eq!(vec![(1, "RUST")], search("rust", "RUST\ncrab", true));
    }

    #[test]
    fn test_empty_string() {
        let pattern = "duct";
        let contents = "";
        assert!(search(pattern, contents, false).is_empty());
    }
}
