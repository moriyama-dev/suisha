//! Reporting a problem to Suisha's developer without a GitHub account.
//!
//! Nothing is sent on its own. The window shows the whole report first, the
//! person can change or shorten it, and it leaves the computer only when
//! they press Send. The receiving end is a small public script
//! (`server/report/` in this repository) that files the report where the
//! developer reads it. It keeps no copy and no address.

use std::time::Duration;

use serde::Deserialize;

/// Where reports go.
pub const ENDPOINT: &str = "https://suisha-report.takumi.ca/report";

const MAX_TITLE: usize = 200;
const MAX_BODY: usize = 20_000;
const MAX_NOTE: usize = 4_000;
const MAX_CONTACT: usize = 200;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// One line: what was being done.
    pub title: String,
    /// The details the person saw and agreed to send.
    pub body: String,
    /// Anything they added in their own words.
    #[serde(default)]
    pub note: String,
    /// How to reach them, if they want an answer.
    #[serde(default)]
    pub contact: String,
    #[serde(default)]
    pub language: String,
}

fn is_name_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '-' || c == '.'
}

/// Replace `word` where it stands on its own (not inside a longer name).
fn replace_word(text: &str, word: &str, with: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(word) {
        let before = rest[..at].chars().next_back();
        let after = rest[at + word.len()..].chars().next();
        out.push_str(&rest[..at]);
        if before.is_some_and(is_name_char) || after.is_some_and(is_name_char) {
            out.push_str(word);
        } else {
            out.push_str(with);
        }
        rest = &rest[at + word.len()..];
    }
    out.push_str(rest);
    out
}

fn redact_with(text: &str, home: Option<&str>, user: Option<&str>) -> String {
    let mut out = text.to_string();
    if let Some(home) = home.filter(|h| h.len() > 1) {
        out = out.replace(home, "~");
    }
    if let Some(user) = user.filter(|u| u.chars().count() >= 2) {
        out = replace_word(&out, user, "<user>");
    }
    out
}

/// Take the home folder and the user name out of a text. Command output
/// shows them in paths (`/Users/name/Library/...`), and a problem report
/// does not need them.
pub fn redact(text: &str) -> String {
    let home = dirs::home_dir().map(|h| h.to_string_lossy().into_owned());
    let user = std::env::var("USER")
        .ok()
        .or_else(|| std::env::var("LOGNAME").ok())
        .or_else(|| {
            home.as_deref()
                .and_then(|h| h.rsplit('/').next())
                .map(str::to_string)
        });
    redact_with(text, home.as_deref(), user.as_deref())
}

fn clip(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

fn payload(report: &Report) -> serde_json::Value {
    serde_json::json!({
        "app": "suisha",
        "version": crate::VERSION,
        "os": crate::setup_file::current_os(),
        "language": clip(&report.language, 10),
        "title": clip(redact(report.title.trim()).as_str(), MAX_TITLE),
        "body": clip(redact(report.body.trim()).as_str(), MAX_BODY),
        "note": clip(report.note.trim(), MAX_NOTE),
        "contact": clip(report.contact.trim(), MAX_CONTACT),
    })
}

/// Send the report. Returns the number it was filed under. An error is a
/// message key for the window (`report.offline`, `report.tooMany`,
/// `report.failed`).
pub fn send(report: &Report) -> Result<String, String> {
    if report.body.trim().is_empty() && report.note.trim().is_empty() {
        return Err("report.empty".into());
    }
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(30)))
        .build()
        .into();
    let mut response = agent
        .post(ENDPOINT)
        .header("User-Agent", &format!("Suisha/{}", crate::VERSION))
        .header("Content-Type", "application/json")
        .send(payload(report).to_string())
        .map_err(|e| match e {
            ureq::Error::StatusCode(429) => "report.tooMany".to_string(),
            ureq::Error::StatusCode(code) => format!("report.failed:{code}"),
            _ => "report.offline".to_string(),
        })?;
    let text = response
        .body_mut()
        .read_to_string()
        .map_err(|_| "report.failed:unreadable answer".to_string())?;
    let json: serde_json::Value =
        serde_json::from_str(&text).map_err(|_| "report.failed:unreadable answer".to_string())?;
    Ok(json
        .get("id")
        .map(|id| id.to_string().trim_matches('"').to_string())
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_the_home_folder_and_user_name_out() {
        let text = "Warning: Temporary files retained at:\n/Users/hana/Library/Caches/Homebrew/x\nchown hana:admin /Applications/Foo.app\nhanami stays";
        let out = redact_with(text, Some("/Users/hana"), Some("hana"));
        assert_eq!(
            out,
            "Warning: Temporary files retained at:\n~/Library/Caches/Homebrew/x\nchown <user>:admin /Applications/Foo.app\nhanami stays"
        );
        // A one-letter name would match too much; a missing home changes nothing.
        assert_eq!(redact_with("a b c", None, Some("a")), "a b c");
        assert_eq!(redact_with("/ is root", Some("/"), None), "/ is root");
    }

    #[test]
    fn payload_is_clipped_and_carries_no_more_than_the_report() {
        let report = Report {
            title: "Update".into(),
            body: "x".repeat(MAX_BODY + 50),
            note: "note".into(),
            contact: String::new(),
            language: "ja".into(),
        };
        let p = payload(&report);
        assert_eq!(p["body"].as_str().unwrap().len(), MAX_BODY);
        assert_eq!(p["app"], "suisha");
        let mut keys: Vec<&str> = p.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort();
        assert_eq!(
            keys,
            [
                "app", "body", "contact", "language", "note", "os", "title", "version"
            ]
        );
    }

    #[test]
    fn an_empty_report_is_not_sent() {
        let report = Report {
            title: "t".into(),
            body: "  ".into(),
            note: String::new(),
            contact: String::new(),
            language: "en".into(),
        };
        assert_eq!(send(&report), Err("report.empty".into()));
    }
}
