use clap::{Parser, Subcommand};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Parser)]
#[command(name = "lch")]
#[command(about = "Lean Contribution Harness")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a work item layout.
    Init {
        name: String,
    },
    /// Verify a work item.
    Verify {
        item: PathBuf,
        #[arg(long)]
        base: String,
        #[arg(long)]
        timeout: Option<u64>,
    },
}

#[derive(Clone, Serialize)]
struct Gate {
    name: String,
    result: String,
    log: String,
}

#[derive(Serialize)]
struct Report {
    base_commit: String,
    solution_hash: Option<String>,
    item_hashes: BTreeMap<String, String>,
    timestamp: u64,
    result: String,
    gates: Vec<Gate>,
}

fn sha256_file(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    Some(format!("{:x}", hasher.finalize()))
}

fn git(args: &[&str]) -> Result<Output, String> {
    Command::new("git")
        .args(args)
        .output()
        .map_err(|error| format!("could not run git: {error}"))
}

fn git_text(args: &[&str]) -> Result<String, String> {
    let output = git(args)?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn is_tracked_change_allowed(path: &str) -> bool {
    path.starts_with("Solution.lean")
        || path.starts_with("item.md")
        || path.starts_with("target/")
        || path.starts_with("report/")
}

fn run_log(mut command: Command) -> (bool, String) {
    match command.output() {
        Ok(output) => {
            let mut log = String::from_utf8_lossy(&output.stdout).to_string();
            log.push_str(&String::from_utf8_lossy(&output.stderr));
            (output.status.success(), log)
        }
        Err(error) => (false, error.to_string()),
    }
}

fn write_report(item: &Path, report: &Report) -> Result<PathBuf, String> {
    let report_dir = item.join("report");
    fs::create_dir_all(&report_dir).map_err(|error| error.to_string())?;
    let json_path = report_dir.join("report.json");
    fs::write(&json_path, serde_json::to_vec_pretty(report).unwrap())
        .map_err(|error| error.to_string())?;

    let mut markdown = format!(
        "# LCH verification report\n\n- Result: `{}`\n- Base: `{}`\n",
        report.result, report.base_commit
    );
    for gate in &report.gates {
        markdown.push_str(&format!(
            "\n## {}: `{}`\n\n```text\n{}\\n```\n",
            gate.name, gate.result, gate.log.trim()
        ));
    }
    let md_path = report_dir.join("report.md");
    fs::write(&md_path, markdown).map_err(|error| error.to_string())?;
    Ok(json_path)
}

fn init_item(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("item name cannot be empty".to_string());
    }
    let item = Path::new("items").join(name);
    fs::create_dir_all(&item).map_err(|error| error.to_string())?;

    fs::write(
        item.join("item.md"),
        "# Work item\n\n- Source:\n- Informal statement:\n- Assumptions:\n",
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        item.join("Challenge.lean"),
        "import Mathlib\n\n-- Add the definitions and theorems ending in sorry here.\n",
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        item.join("Solution.lean"),
        "import Mathlib\n\n-- Author-written solution goes here.\n",
    )
    .map_err(|error| error.to_string())?;
    fs::write(
        item.join("config.json"),
        serde_json::json!({
            "theorems": [],
            "permitted_axioms": ["propext", "Classical.choice", "Quot.sound"]
        })
        .to_string(),
    )
    .map_err(|error| error.to_string())?;

    println!("Created {}", item.display());
    Ok(())
}

fn verify(item: &Path, base: &str, timeout: Option<u64>) -> i32 {
    let mut gates: Vec<Gate> = Vec::new();
    let mut result = "pass";
    let mut exit_code = 0;

    if !item.is_dir() {
        gates.push(Gate {
            name: "layout".to_string(),
            result: "fail".to_string(),
            log: format!("item directory does not exist: {}", item.display()),
        });
        result = "fail";
        exit_code = 1;
    } else {
        for required in ["Challenge.lean", "Solution.lean", "config.json", "item.md"] {
            let path = item.join(required);
            if !path.is_file() {
                gates.push(Gate {
                    name: "layout".to_string(),
                    result: "fail".to_string(),
                    log: format!("missing required file: {}", path.display()),
                });
                result = "fail";
                exit_code = 1;
            }
        }
    }

    if result == "pass" {
        match git_text(&["rev-parse", "--verify", &format!("{base}^{{commit}}")]) {
            Ok(resolved_base) => {
                let prefix = item
                    .to_string_lossy()
                    .trim_start_matches("./")
                    .replace('\\', "/");
                let mut changed_trusted = Vec::new();
                let diff = git_text(&["diff", "--name-only", &resolved_base, "--"]);
                if let Ok(diff) = diff {
                    for path in diff.lines() {
                        let item_relative = path.strip_prefix(&format!("{prefix}/"));
                        let allowed = item_relative
                            .map(is_tracked_change_allowed)
                            .unwrap_or(false);
                        if !allowed {
                            changed_trusted.push(path.to_string());
                        }
                    }
                } else {
                    changed_trusted.push("could not inspect git diff".to_string());
                }

                let status = git_text(&["status", "--porcelain", "--untracked-files=all"]);
                if let Ok(status) = status {
                    for line in status.lines() {
                        if line.len() < 4 {
                            continue;
                        }
                        let path = &line[3..];
                        let item_relative = path.strip_prefix(&format!("{prefix}/"));
                        let allowed = item_relative
                            .map(is_tracked_change_allowed)
                            .unwrap_or(false);
                        if !allowed {
                            changed_trusted.push(path.to_string());
                        }
                    }
                }

                if changed_trusted.is_empty() {
                    gates.push(Gate {
                        name: "trusted base".to_string(),
                        result: "pass".to_string(),
                        log: format!("base resolved to {resolved_base}; no trusted item files changed"),
                    });
                } else {
                    gates.push(Gate {
                        name: "trusted base".to_string(),
                        result: "fail".to_string(),
                        log: format!("trusted files changed:\n{}", changed_trusted.join("\n")),
                    });
                    result = "fail";
                    exit_code = 1;
                }
            }
            Err(error) => {
                gates.push(Gate {
                    name: "trusted base".to_string(),
                    result: "inconclusive".to_string(),
                    log: error,
                });
                result = "inconclusive";
                exit_code = 2;
            }
        }
    }

    if result == "pass" {
        let solution = item.join("Solution.lean");
        match fs::read(&solution) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                let forbidden = ["native_decide", "sorry", "sorryAx", "axiom "];
                let findings: Vec<&str> = forbidden
                    .iter()
                    .filter(|needle| text.contains(**needle))
                    .copied()
                    .collect();
                if findings.is_empty() {
                    gates.push(Gate {
                        name: "untrusted proof scan".to_string(),
                        result: "pass".to_string(),
                        log: "no obvious forbidden constructs found".to_string(),
                    });
                } else {
                    gates.push(Gate {
                        name: "untrusted proof scan".to_string(),
                        result: "fail".to_string(),
                        log: format!("found forbidden constructs: {}", findings.join(", ")),
                    });
                    result = "fail";
                    exit_code = 1;
                }
            }
            Err(error) => {
                gates.push(Gate {
                    name: "untrusted proof scan".to_string(),
                    result: "fail".to_string(),
                    log: error.to_string(),
                });
                result = "fail";
                exit_code = 1;
            }
        }
    }

    if result == "pass" {
        let comparator = std::env::var("LCH_COMPARATOR").unwrap_or_else(|_| "lch-comparator".to_string());
        let command = if let Some(seconds) = timeout {
            let mut command = Command::new("timeout");
            command
                .arg("--signal=KILL")
                .arg(format!("{seconds}s"))
                .arg(&comparator)
                .arg(item)
                .arg("--base")
                .arg(base);
            command
        } else {
            let mut command = Command::new(&comparator);
            command.arg(item).arg("--base").arg(base);
            command
        };
        let (success, log) = run_log(command);
        if success {
            gates.push(Gate {
                name: "comparator".to_string(),
                result: "pass".to_string(),
                log,
            });
        } else if log.contains("No such file")
            || log.contains("not found")
            || log.contains("cannot find")
        {
            gates.push(Gate {
                name: "comparator".to_string(),
                result: "inconclusive".to_string(),
                log: format!("checker missing: {log}"),
            });
            result = "inconclusive";
            exit_code = 2;
        } else {
            gates.push(Gate {
                name: "comparator".to_string(),
                result: "fail".to_string(),
                log,
            });
            result = "fail";
            exit_code = 1;
        }
    }

    let mut item_hashes = BTreeMap::new();
    for name in ["Challenge.lean", "Solution.lean", "config.json", "item.md"] {
        if let Some(hash) = sha256_file(&item.join(name)) {
            item_hashes.insert(name.to_string(), hash);
        }
    }

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let report = Report {
        base_commit: base.to_string(),
        solution_hash: sha256_file(&item.join("Solution.lean")),
        item_hashes,
        timestamp,
        result: result.to_string(),
        gates,
    };
    match write_report(item, &report) {
        Ok(path) => println!("Report: {}", path.display()),
        Err(error) => {
            eprintln!("could not write report: {error}");
            return 2;
        }
    }

    exit_code
}

fn main() {
    let cli = Cli::parse();
    let code = match cli.command {
        Commands::Init { name } => match init_item(&name) {
            Ok(_) => 0,
            Err(error) => {
                eprintln!("{error}");
                2
            }
        },
        Commands::Verify {
            item,
            base,
            timeout,
        } => verify(&item, &base, timeout),
    };
    std::process::exit(code);
}

#[cfg(test)]
mod tests {
    use super::is_tracked_change_allowed;

    #[test]
    fn allows_only_solution_item_and_reports() {
        assert!(is_tracked_change_allowed("Solution.lean"));
        assert!(is_tracked_change_allowed("item.md"));
        assert!(is_tracked_change_allowed("report/report.json"));
        assert!(!is_tracked_change_allowed("Challenge.lean"));
        assert!(!is_tracked_change_allowed("config.json"));
    }
}
