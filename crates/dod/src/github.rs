//! What dod reads from GitHub: its own releases, and main's newest commit and merge rule for the
//! project. It only reads, through the `curl` of this computer, and sends no project content.

use std::io::Write;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::files::Project;
use crate::report::{checksum, timed};

const API: &str = "https://api.github.com";
/// Where dod's own releases are.
const DOD: &str = "rojcarranza/dod";
/// Where a token may stand, the first one set winning, as for GitHub's own `gh`.
const TOKENS: [&str; 2] = ["GH_TOKEN", "GITHUB_TOKEN"];

/// One answer, so that two reports can be held beside each other.
#[derive(Clone, Serialize)]
pub struct Answer {
    pub asked: String,
    /// `None` when no answer came.
    pub status: Option<u16>,
    pub sha256: Option<String>,
}

/// What GitHub said. Each part that is not known holds why.
pub struct Host {
    /// The tag of each release of dod, without drafts and trial releases.
    pub releases: Result<Vec<String>, String>,
    /// The project there, as `owner/name`.
    pub repository: Result<String, String>,
    /// The branch asked about, and its newest commit.
    pub branch: Option<String>,
    pub main: Result<Branch, String>,
    pub rules: Result<Vec<Rule>, String>,
    pub answers: Vec<Answer>,
    /// When dod began to ask, in Unix milliseconds, and for how long.
    pub ran: (u64, u64),
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
}

#[derive(Deserialize)]
pub struct Branch {
    commit: Commit,
    protection: Protection,
}

#[derive(Deserialize)]
struct Commit {
    sha: String,
}

#[derive(Deserialize)]
struct Protection {
    /// Whether classic branch protection holds the branch. A ruleset leaves it false.
    enabled: bool,
}

impl Branch {
    pub fn newest(&self) -> &str {
        &self.commit.sha
    }

    pub fn classic(&self) -> bool {
        self.protection.enabled
    }
}

/// One rule of the active rulesets that hold the branch.
#[derive(Deserialize)]
pub struct Rule {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub parameters: Parameters,
}

#[derive(Default, Deserialize)]
#[serde(default)]
pub struct Parameters {
    #[serde(rename = "strict_required_status_checks_policy")]
    pub up_to_date: bool,
    #[serde(rename = "required_status_checks")]
    pub checks: Vec<Required>,
}

#[derive(Deserialize)]
pub struct Required {
    pub context: String,
}

pub fn ask(project: &Project) -> Host {
    let mut answers = Vec::new();
    let ((releases, repository, branch, main, rules), ran) = timed(|| {
        let releases =
            get::<Vec<Release>>(&mut answers, &format!("repos/{DOD}/releases?per_page=100")).map(
                |releases| {
                    let out = releases.into_iter().filter(|r| !r.draft && !r.prerelease);
                    out.map(|release| release.tag_name).collect()
                },
            );
        let repository = project.origin().and_then(|urls| {
            urls.iter()
                .find_map(|url| repository(url))
                .ok_or("the remote origin is no repository on github.com".into())
        });
        let branch = project.main_branch().map(|branch| branch.name);
        let (main, rules) = match (&repository, &branch) {
            (Ok(repository), Ok(branch)) => {
                let branch = encoded(branch);
                let main = format!("repos/{repository}/branches/{branch}");
                let rules = format!("repos/{repository}/rules/branches/{branch}?per_page=100");
                let main = get(&mut answers, &main).and_then(|main: Branch| {
                    let hex = main.newest().bytes().all(|b| b.is_ascii_hexdigit());
                    // Git takes the name as an argument, so it has to be one of a commit.
                    let commit = hex && [40, 64].contains(&main.newest().len());
                    commit
                        .then_some(main)
                        .ok_or("GitHub's answer names no commit".into())
                });
                (main, get(&mut answers, &rules))
            }
            (Err(why), _) | (_, Err(why)) => (Err(why.clone()), Err(why.clone())),
        };
        (releases, repository, branch.ok(), main, rules)
    });
    Host {
        releases,
        repository,
        branch,
        main,
        rules,
        answers,
        ran,
    }
}

/// `owner/name` from the address of a remote on github.com. An address may hold a password, so
/// no message quotes it.
fn repository(url: &str) -> Option<String> {
    let url = url.trim();
    let (host, path) = match url.split_once("://") {
        Some((_, rest)) => rest.split_once('/').unwrap_or((rest, "")),
        None => url.split_once(':').unwrap_or(("", url)),
    };
    let host = host.rsplit('@').next().unwrap_or(host);
    let host = host.split(':').next().unwrap_or(host).to_ascii_lowercase();
    let path = path.trim_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let plain = |part: &str| {
        let letter = |b: u8| b.is_ascii_alphanumeric() || b"._-".contains(&b);
        !part.is_empty() && !part.starts_with('.') && part.bytes().all(letter)
    };
    let known = ["github.com", "www.github.com", "ssh.github.com"].contains(&host.as_str());
    match path.split_once('/') {
        Some((owner, name)) if known && plain(owner) && plain(name) => {
            Some(format!("{owner}/{name}"))
        }
        _ => None,
    }
}

/// A branch's name as one part of an address.
fn encoded(name: &str) -> String {
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"._-~".contains(&b);
    name.bytes()
        .map(|b| match plain(b) {
            true => char::from(b).to_string(),
            false => format!("%{b:02X}"),
        })
        .collect()
}

fn get<T: DeserializeOwned>(answers: &mut Vec<Answer>, path: &str) -> Result<T, String> {
    let asked = format!("{API}/{path}");
    let answer = curl(&asked);
    answers.push(Answer {
        asked,
        status: answer.as_ref().ok().map(|(status, _)| *status),
        sha256: answer.as_ref().ok().map(|(_, body)| checksum(body)),
    });
    let (status, body) = answer?;
    if status != 200 {
        return Err(refusal(status, &body));
    }
    serde_json::from_slice(&body).map_err(|_| "GitHub's answer cannot be read".into())
}

/// GitHub's own words for why it did not answer.
fn refusal(status: u16, body: &[u8]) -> String {
    #[derive(Deserialize)]
    struct Said {
        message: String,
    }
    match serde_json::from_slice::<Said>(body) {
        // Its message holds the address this computer has on the internet.
        Ok(said) if said.message.starts_with("API rate limit exceeded") => {
            "GitHub's limit of requests is used up for now".into()
        }
        Ok(said) => format!("GitHub answered {status}: {}", said.message),
        Err(_) => format!("GitHub answered {status}"),
    }
}

/// The status and body of one answer, or why none came.
fn curl(url: &str) -> Result<(u16, Vec<u8>), String> {
    let headers = headers()?;
    let failed = |why: std::io::Error| format!("curl did not start: {why}");
    // `--disable` has to come first. It leaves the settings of whoever runs dod out.
    let mut child = Command::new("curl")
        .args(["--disable", "--silent", "--show-error", "--location"])
        .args(["--proto", "=https", "--connect-timeout", "5"])
        .args(["--max-time", "20", "--config", "-"])
        .args(["--write-out", "\n%{http_code}", "--", url])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(failed)?;
    if let Some(mut stdin) = child.stdin.take() {
        // A curl that ended before it read this says why by itself.
        stdin.write_all(headers.as_bytes()).ok();
    }
    let out = child.wait_with_output().map_err(failed)?;
    if !out.status.success() {
        let why = String::from_utf8_lossy(&out.stderr);
        return Err(format!("GitHub gave no answer: {}", why.trim()));
    }
    let code = out.stdout.iter().rposition(|b| *b == b'\n');
    let (body, code) = out.stdout.split_at(code.unwrap_or_default());
    let code = std::str::from_utf8(code)
        .ok()
        .and_then(|c| c.trim().parse().ok());
    Ok((code.ok_or("curl named no status")?, body.to_vec()))
}

/// Curl's settings, which it reads from its input, since any program on this computer can read
/// another one's arguments and a token must not stand there.
fn headers() -> Result<String, String> {
    let mut headers = String::from(
        "header = \"Accept: application/vnd.github+json\"\n\
         header = \"X-GitHub-Api-Version: 2022-11-28\"\n",
    );
    let set = |name: &&str| std::env::var(name).is_ok_and(|token| !token.is_empty());
    if let Some(name) = TOKENS.into_iter().find(set) {
        let token = std::env::var(name).unwrap_or_default();
        // A quote or a new line would end the header and set something else of curl.
        if !token
            .bytes()
            .all(|b| b.is_ascii_graphic() && !b"\"\\".contains(&b))
        {
            return Err(format!("{name} holds no token of GitHub"));
        }
        headers.push_str(&format!("header = \"Authorization: Bearer {token}\"\n"));
    }
    Ok(headers)
}
