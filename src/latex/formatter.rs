use once_cell::sync::Lazy;
use std::collections::HashMap;

/// LaTeX special characters that need escaping
static LATEX_SPECIAL_CHARS: Lazy<HashMap<char, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    m.insert('&', "\\&");
    m.insert('%', "\\%");
    m.insert('$', "\\$");
    m.insert('#', "\\#");
    m.insert('_', "\\_");
    m.insert('{', "\\{");
    m.insert('}', "\\}");
    m.insert('~', "\\textasciitilde{}");
    m.insert('^', "\\textasciicircum{}");
    m.insert('\\', "\\textbackslash{}");
    m
});

/// Handles LaTeX text formatting and escaping
pub struct LatexFormatter;

impl LatexFormatter {
    /// Escape special LaTeX characters in text
    fn escape(text: &str) -> String {
        text.chars()
            .map(|c| {
                LATEX_SPECIAL_CHARS
                    .get(&c)
                    .map_or(c.to_string(), |s| s.to_string())
            })
            .collect()
    }

    /// Format text as bold
    pub fn bold(text: &str) -> String {
        format!("\\textbf{{{}}}", Self::escape(text))
    }

    /// Format text as italic
    pub fn italic(text: &str) -> String {
        format!("\\textit{{{}}}", Self::escape(text))
    }

    /// Create a list from items
    pub fn bullet_list(items: &[String]) -> String {
        let mut result = String::from("\\begin{itemize}\n");
        for item in items {
            result.push_str(&format!("  \\item {}\n", Self::escape(item)));
        }
        result.push_str("\\end{itemize}\n");
        result
    }

    /// Format a URL with proper escaping
    pub fn url(url: &str, text: Option<&str>) -> String {
        match text {
            Some(text) => format!("\\href{{{}}}{{{}}}", Self::escape(url), Self::escape(text)),
            None => format!("\\url{{{}}}", Self::escape(url)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_special_chars() {
        assert_eq!(LatexFormatter::escape("100%"), "100\\%");
        assert_eq!(LatexFormatter::escape("C++ & Python"), "C++ \\& Python");
        assert_eq!(LatexFormatter::escape("_test_"), "\\_test\\_");
    }

    #[test]
    fn test_formatting() {
        assert_eq!(LatexFormatter::bold("test"), "\\textbf{test}");
        assert_eq!(LatexFormatter::italic("test"), "\\textit{test}");
        assert_eq!(
            LatexFormatter::url("https://example.com", Some("Link")),
            "\\href{https://example.com}{Link}"
        );
    }
}