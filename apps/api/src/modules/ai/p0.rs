use std::sync::LazyLock;

use regex::Regex;

/// Public category order used by `meta.redactions` and parse responses.
const CATEGORY_ORDER: [&str; 6] = [
    "phone_number",
    "email",
    "id_card",
    "bank_card",
    "verification_code",
    "secret",
];

struct Rule {
    category: &'static str,
    regex: Regex,
}

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(|| {
    vec![
        Rule {
            category: "email",
            regex: Regex::new(r"[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}")
                .expect("valid P0 email regex"),
        },
        Rule {
            category: "id_card",
            regex: Regex::new(
                r"[1-9][0-9]{5}(?:18|19|20)[0-9]{2}(?:0[1-9]|1[0-2])(?:0[1-9]|[12][0-9]|3[01])[0-9]{3}[0-9Xx]",
            )
            .expect("valid P0 id-card regex"),
        },
        Rule {
            category: "bank_card",
            regex: Regex::new(r"[0-9]{4}(?:[ -]?[0-9]{4}){3}(?:[ -]?[0-9]{1,3})?")
                .expect("valid P0 bank-card regex"),
        },
        Rule {
            category: "phone_number",
            regex: Regex::new(r"(?:\+?86[ -]?)?1[3-9][0-9]{9}")
                .expect("valid P0 phone-number regex"),
        },
        Rule {
            category: "verification_code",
            regex: Regex::new(
                r"(?i)(?:验证码|校验码|动态码|verification\s+code|OTP)[\s:：=是为]*[A-Za-z0-9]{4,8}",
            )
            .expect("valid P0 verification-code regex"),
        },
        Rule {
            category: "secret",
            regex: Regex::new(
                r"(?i)(?:password|passwd|pwd|密码|口令|api[\s_-]?key|secret|token|密钥)\s*(?:[:：=]|是|为)\s*[^\s，。；;、]{4,}",
            )
            .expect("valid P0 secret regex"),
        },
        Rule {
            category: "secret",
            regex: Regex::new(r"(?:sk|pk|ghp|gho|xox[baprs])[-_][A-Za-z0-9_-]{10,}")
                .expect("valid P0 API-key regex"),
        },
    ]
});

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Redaction {
    pub text: String,
    pub categories: Vec<&'static str>,
}

/// Remove obviously sensitive P0 tokens before anything is sent to a model.
pub fn redact(text: &str) -> Redaction {
    let mut output = text.to_owned();
    let mut categories = Vec::new();

    for rule in RULES.iter() {
        if !rule.regex.is_match(&output) {
            continue;
        }
        if !categories.contains(&rule.category) {
            categories.push(rule.category);
        }
        output = rule.regex.replace_all(&output, "[REDACTED]").into_owned();
    }

    Redaction {
        text: output,
        categories,
    }
}

/// Merge categories while keeping each category at most once.
pub fn merge_categories(target: &mut Vec<&'static str>, categories: &[&'static str]) {
    for category in categories {
        if !target.contains(category) {
            target.push(category);
        }
    }
}

/// Return the public list in its documented order.
pub fn ordered_categories(categories: &[&'static str]) -> Vec<String> {
    CATEGORY_ORDER
        .iter()
        .filter(|category| categories.contains(category))
        .map(|category| (*category).to_owned())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_common_p0_tokens_and_reports_categories() {
        let redaction = redact(
            "电话 13812345678，邮箱 student@example.com；身份证 110101199003071234；\
             银行卡 6222 0202 0000 1234；验证码：123456；api_key=sk-abcdefghijklmno",
        );
        assert!(!redaction.text.contains("13812345678"));
        assert!(!redaction.text.contains("student@example.com"));
        assert!(!redaction.text.contains("110101199003071234"));
        assert!(!redaction.text.contains("6222 0202 0000 1234"));
        assert!(!redaction.text.contains("123456"));
        assert!(!redaction.text.contains("sk-abcdefghijklmno"));
        assert_eq!(
            ordered_categories(&redaction.categories),
            vec![
                "phone_number",
                "email",
                "id_card",
                "bank_card",
                "verification_code",
                "secret"
            ]
        );
    }

    #[test]
    fn leaves_ordinary_learning_notes_unchanged() {
        let text = "今天学了 SQL 的 JOIN 查询和 Rust 的所有权，用时 40 分钟。";
        let redaction = redact(text);
        assert_eq!(redaction.text, text);
        assert!(redaction.categories.is_empty());
    }
}
