const REDACTED: &str = "[REDACTED]";

#[must_use]
pub fn redact(input: &str) -> String {
    let mut output = redact_home(input);
    for marker in [
        "authorization:",
        "authorization=",
        "api_key=",
        "apikey=",
        "token=",
        "secret=",
    ] {
        output = redact_after_marker(&output, marker);
    }
    output
}

fn redact_home(input: &str) -> String {
    let mut output = input.to_owned();
    for (name, replacement) in [("USERPROFILE", "%USERPROFILE%"), ("HOME", "$HOME")] {
        if let Ok(value) = std::env::var(name) {
            if !value.is_empty() {
                output = output.replace(&value, replacement);
                output = output.replace(&value.replace('\\', "/"), replacement);
            }
        }
    }
    output
}

fn redact_after_marker(input: &str, marker: &str) -> String {
    let lowercase = input.to_ascii_lowercase();
    let Some(start) = lowercase.find(marker) else {
        return input.to_owned();
    };

    let value_start = start + marker.len();
    let value_end = if marker.starts_with("authorization") {
        input[value_start..]
            .find(['\r', '\n', ','])
            .map_or(input.len(), |offset| value_start + offset)
    } else {
        input[value_start..]
            .find(|character: char| {
                character.is_whitespace() || character == '&' || character == ','
            })
            .map_or(input.len(), |offset| value_start + offset)
    };

    let mut output = String::with_capacity(input.len());
    output.push_str(&input[..value_start]);
    output.push_str(REDACTED);
    output.push_str(&input[value_end..]);
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_common_secret_markers() {
        let value = redact("authorization: Bearer sk-canary\ntoken=second&model=pi");
        assert!(!value.contains("Bearer-sk-canary"));
        assert!(!value.contains("sk-canary"));
        assert!(!value.contains("second"));
        assert!(value.contains("model=pi"));
    }
}
