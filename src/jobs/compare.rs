/// Original plugin ids: 1 简单对比 (token), 2 逐字节对比.
pub fn outputs_match(plugin: i32, output: &str, expected: &str) -> bool {
    match plugin {
        2 => normalize(output) == normalize(expected),
        _ => tokenize(output) == tokenize(expected),
    }
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n").trim_end().to_string()
}

fn tokenize(text: &str) -> Vec<&str> {
    text.split_whitespace().collect()
}
