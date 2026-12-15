use crate::prompt::{self, PREFIX};
use crate::real_time;
use std::fs;
use std::io::{self, BufRead, Write};
use std::process::Command;

const REPOSITORY: &str = "srussier-luna/weathr";
const LABELS: [&str; 2] = ["retour-utilisateur", "wa-ignore"];
const TITLE_LENGTH: usize = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Opinion,
    Idea,
    Problem,
}

impl Kind {
    const ALL: [Kind; 3] = [Kind::Opinion, Kind::Idea, Kind::Problem];

    fn label(self) -> &'static str {
        match self {
            Kind::Opinion => "Avis",
            Kind::Idea => "Idée",
            Kind::Problem => "Souci",
        }
    }

    fn from_answer(answer: &str) -> Option<Kind> {
        match answer.trim() {
            "1" => Some(Kind::Opinion),
            "2" => Some(Kind::Idea),
            "3" => Some(Kind::Problem),
            _ => None,
        }
    }
}

pub struct Feedback {
    pub title: String,
    pub body: String,
}

pub fn run() {
    let (kind, message) = {
        let mut input = io::stdin().lock();
        let Some(kind) = ask_kind(&mut input) else {
            println!("{PREFIX} Annulé.");
            return;
        };
        println!("{PREFIX} Ton message (une ligne vide pour finir) :");
        (kind, read_message(&mut input))
    };
    let today = real_time::now().date_naive().format("%d/%m/%Y").to_string();
    let Some(feedback) = compose(
        kind,
        &message,
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        &today,
    ) else {
        println!("{PREFIX} Message vide : rien n'est envoyé.");
        return;
    };
    println!();
    println!("{}", feedback.title);
    println!();
    println!("{}", feedback.body);
    println!();
    if !prompt::confirm("Envoyer ?", true) {
        println!("{PREFIX} Rien n'est envoyé.");
        return;
    }
    match send(&feedback) {
        Some(url) => println!("{PREFIX} Merci ! Ton retour est noté : {url}"),
        None => {
            println!("{PREFIX} Envoi impossible depuis le terminal. Ouvre ce lien pour le finir :");
            println!("{}", new_issue_url(&feedback));
        }
    }
}

fn ask_kind(input: &mut impl BufRead) -> Option<Kind> {
    for (number, kind) in Kind::ALL.iter().enumerate() {
        println!("  [{}] {}", number + 1, kind.label());
    }
    print!("{PREFIX} Type de retour : ");
    let _ = io::stdout().flush();
    let mut answer = String::new();
    input.read_line(&mut answer).ok()?;
    Kind::from_answer(&answer)
}

fn read_message(input: &mut impl BufRead) -> String {
    let mut lines = Vec::new();
    for line in input.lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            break;
        }
        lines.push(line.trim_end().to_string());
    }
    lines.join("\n")
}

pub fn compose(kind: Kind, message: &str, version: &str, os: &str, date: &str) -> Option<Feedback> {
    let message = message.trim();
    let first_line = message.lines().next()?.trim();
    Some(Feedback {
        title: title(kind, first_line),
        body: format!("{message}\n\n---\nweathr {version} · {os} · {date}"),
    })
}

fn title(kind: Kind, first_line: &str) -> String {
    let title = format!("{} : {first_line}", kind.label());
    if title.chars().count() <= TITLE_LENGTH {
        return title;
    }
    let cut: String = title.chars().take(TITLE_LENGTH - 1).collect();
    format!("{}…", cut.trim_end())
}

fn send(feedback: &Feedback) -> Option<String> {
    let body_file = std::env::temp_dir().join(format!("weathr-feedback-{}.md", std::process::id()));
    fs::write(&body_file, &feedback.body).ok()?;
    let mut command = Command::new("gh");
    command
        .args(["issue", "create", "--repo", REPOSITORY, "--title"])
        .arg(&feedback.title)
        .arg("--body-file")
        .arg(&body_file);
    for label in LABELS {
        command.args(["--label", label]);
    }
    let output = command.output();
    let _ = fs::remove_file(&body_file);
    let output = output.ok()?;
    if !output.status.success() {
        return None;
    }
    let url = String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(str::trim)
        .rfind(|line| line.starts_with("https://"))?
        .to_string();
    Some(url)
}

pub fn new_issue_url(feedback: &Feedback) -> String {
    format!(
        "https://github.com/{REPOSITORY}/issues/new?title={}&body={}&labels={}",
        encode(&feedback.title),
        encode(&feedback.body),
        encode(&LABELS.join(",")),
    )
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idea(message: &str) -> Option<Feedback> {
        compose(Kind::Idea, message, "2.0.0", "macos", "15/12/2026")
    }

    #[test]
    fn test_answers_pick_the_kind() {
        assert_eq!(Kind::from_answer("1\n"), Some(Kind::Opinion));
        assert_eq!(Kind::from_answer(" 2 "), Some(Kind::Idea));
        assert_eq!(Kind::from_answer("3"), Some(Kind::Problem));
        assert_eq!(Kind::from_answer("4"), None);
        assert_eq!(Kind::from_answer(""), None);
    }

    #[test]
    fn test_title_takes_the_kind_and_the_first_line() {
        let feedback = idea("Un potager\navec des radis").unwrap();
        assert_eq!(feedback.title, "Idée : Un potager");
    }

    #[test]
    fn test_long_title_is_cut() {
        let feedback = idea(&"a".repeat(100)).unwrap();
        assert_eq!(feedback.title.chars().count(), TITLE_LENGTH);
        assert!(feedback.title.ends_with('…'));
        assert!(feedback.title.starts_with("Idée : aaa"));
    }

    #[test]
    fn test_body_ends_with_version_os_and_date_only() {
        let feedback = idea("Un potager\navec des radis").unwrap();
        assert_eq!(
            feedback.body,
            "Un potager\navec des radis\n\n---\nweathr 2.0.0 · macos · 15/12/2026"
        );
    }

    #[test]
    fn test_empty_message_cancels() {
        assert!(idea("").is_none());
        assert!(idea("  \n ").is_none());
    }

    #[test]
    fn test_message_stops_at_the_first_empty_line() {
        let mut input = io::Cursor::new("une ligne\ndeux lignes\n\nplus lu\n");
        assert_eq!(read_message(&mut input), "une ligne\ndeux lignes");
    }

    #[test]
    fn test_prefilled_url_encodes_title_body_and_labels() {
        let feedback = idea("Un potager & co\nligne 2").unwrap();
        let url = new_issue_url(&feedback);
        assert!(url.starts_with("https://github.com/srussier-luna/weathr/issues/new?title="));
        assert!(url.contains("title=Id%C3%A9e%20%3A%20Un%20potager%20%26%20co&"));
        assert!(url.contains("body=Un%20potager%20%26%20co%0Aligne%202%0A%0A---%0Aweathr"));
        assert!(url.ends_with("&labels=retour-utilisateur%2Cwa-ignore"));
    }
}
