//! 宽松 JSON 预处理：WPF 版使用 `JsonCommentHandling.Skip` 与 `AllowTrailingCommas`，
//! 允许配置文件包含 `//`、`/* */` 注释与尾随逗号。serde_json 严格模式不支持这些语法，
//! 因此在解析前做一次“去注释 + 去尾随逗号”的文本归一化（字符串内部不处理）。

pub fn normalize_json(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut output = String::with_capacity(input.len());
    let mut index = 0usize;
    let mut in_string = false;
    let mut escaped = false;

    while index < chars.len() {
        let current = chars[index];

        if in_string {
            output.push(current);
            if escaped {
                escaped = false;
            } else if current == '\\' {
                escaped = true;
            } else if current == '"' {
                in_string = false;
            }
            index += 1;
            continue;
        }

        if current == '"' {
            in_string = true;
            output.push(current);
            index += 1;
            continue;
        }

        if current == '/' && index + 1 < chars.len() && chars[index + 1] == '/' {
            while index < chars.len() && chars[index] != '\n' {
                index += 1;
            }
            continue;
        }

        if current == '/' && index + 1 < chars.len() && chars[index + 1] == '*' {
            index += 2;
            while index + 1 < chars.len() && !(chars[index] == '*' && chars[index + 1] == '/') {
                index += 1;
            }
            index = (index + 2).min(chars.len());
            continue;
        }

        if current == ',' {
            let mut lookahead = index + 1;
            loop {
                while lookahead < chars.len() && chars[lookahead].is_whitespace() {
                    lookahead += 1;
                }

                if lookahead + 1 < chars.len()
                    && chars[lookahead] == '/'
                    && chars[lookahead + 1] == '/'
                {
                    while lookahead < chars.len() && chars[lookahead] != '\n' {
                        lookahead += 1;
                    }
                    continue;
                }

                if lookahead + 1 < chars.len()
                    && chars[lookahead] == '/'
                    && chars[lookahead + 1] == '*'
                {
                    lookahead += 2;
                    while lookahead + 1 < chars.len()
                        && !(chars[lookahead] == '*' && chars[lookahead + 1] == '/')
                    {
                        lookahead += 1;
                    }
                    lookahead = (lookahead + 2).min(chars.len());
                    continue;
                }

                break;
            }

            if lookahead < chars.len() && (chars[lookahead] == '}' || chars[lookahead] == ']') {
                index += 1;
                continue;
            }
        }

        output.push(current);
        index += 1;
    }

    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_line_comments() {
        let input = "{\n// comment\n\"a\": 1\n}";
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&normalize_json(input)).unwrap()["a"],
            1
        );
    }

    #[test]
    fn strips_block_comments() {
        let input = "{ /* x */ \"a\": 1 }";
        let value: serde_json::Value = serde_json::from_str(&normalize_json(input)).unwrap();
        assert_eq!(value["a"], 1);
    }

    #[test]
    fn strips_trailing_commas() {
        let input = "{\"a\": [1, 2,],}";
        let value: serde_json::Value = serde_json::from_str(&normalize_json(input)).unwrap();
        assert_eq!(value["a"][1], 2);
    }

    #[test]
    fn keeps_string_content() {
        let input = r#"{"a": "http://x // y", "b": "1,]"}"#;
        let value: serde_json::Value = serde_json::from_str(&normalize_json(input)).unwrap();
        assert_eq!(value["a"], "http://x // y");
        assert_eq!(value["b"], "1,]");
    }

    #[test]
    fn keeps_escaped_quotes() {
        let input = r#"{"a": "say \"hi\" // not comment"}"#;
        let value: serde_json::Value = serde_json::from_str(&normalize_json(input)).unwrap();
        assert_eq!(value["a"], "say \"hi\" // not comment");
    }
}
