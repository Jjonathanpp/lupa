/// Única función de escape: todo texto del repo pasa por aquí antes de HTML.
pub fn escape_html(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

#[cfg(test)]
mod tests {
    use super::escape_html;

    #[test]
    fn escaping_is_applied_once_per_character() {
        assert_eq!(escape_html("a&b"), "a&amp;b");
        assert_eq!(escape_html("&amp;"), "&amp;amp;");
    }
}
