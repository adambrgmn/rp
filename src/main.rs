use inquire::Select;
use std::path::{Path, PathBuf};
use std::process::Command;
use walkdir::WalkDir;

struct Repo {
    path: PathBuf,
    label: String,
}

impl std::fmt::Display for Repo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.label)
    }
}

fn find_repos(root: &Path) -> Vec<Repo> {
    let mut repos = Vec::new();
    let mut it = WalkDir::new(root).into_iter();
    while let Some(entry) = it.next() {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        if entry.file_type().is_dir() && entry.path().join(".git").is_dir() {
            let path = entry.path().to_path_buf();
            let label = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string();
            repos.push(Repo { path, label });
            it.skip_current_dir();
        }
    }
    repos
}

fn shell_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn launch_claude_in_ghostty(path: &Path) {
    let quoted = shell_quote(&path.display().to_string());

    let script = format!(
        r#"tell application "Ghostty"
    if running then
        activate
        tell application "System Events" to keystroke "t" using command down
        delay 0.3
    else
        activate
        delay 0.5
    end if
end tell
tell application "System Events"
    keystroke "cd {} && claude"
    key code 36
end tell"#,
        quoted
    );

    Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .status()
        .expect("failed to run osascript");
}

fn main() {
    let home = std::env::var("HOME").expect("HOME env var not set");
    let root = Path::new(&home).join("Developer");

    let repos = find_repos(&root);

    let selection = match Select::new("Pick a repo:", repos)
        .with_page_size(15)
        .prompt()
    {
        Ok(repo) => repo,
        Err(_) => return,
    };

    launch_claude_in_ghostty(&selection.path);

    Command::new("code")
        .arg(&selection.path)
        .spawn()
        .expect("failed to launch VS Code");
}
