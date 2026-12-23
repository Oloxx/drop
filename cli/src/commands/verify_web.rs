// Subcomando `drop verify-web [url]`.

use crate::i18n::is_es;
use crate::ui::{BOLD, DIM, GREEN, RED, RESET, YELLOW};
use crate::verifyweb::{verify_web, DEFAULT_REPO, OFFICIAL_BRANCH, VerifyOptions};

pub async fn run_verify_web(raw_url: &str, version: &str) -> i32 {
    let url = if raw_url.contains("://") {
        raw_url.trim_end_matches('/').to_string()
    } else {
        format!("https://{}", raw_url.trim_end_matches('/'))
    };

    if is_es() {
        println!("\n  {DIM}Comprobando {url} contra github.com/{DEFAULT_REPO}...{RESET}");
    } else {
        println!("\n  {DIM}Checking {url} against github.com/{DEFAULT_REPO}...{RESET}");
    }
    let ua = format!("drop-cli/{version}");
    let opts = VerifyOptions {
        repo: DEFAULT_REPO,
        github_api: None,
        user_agent: &ua,
    };

    match verify_web(&url, opts).await {
        Ok(report) => {
            let mismatches: Vec<_> = report.files.iter().filter(|f| !f.ok).collect();
            let short = &report.commit[..12.min(report.commit.len())];
            if mismatches.is_empty() {
                if is_es() {
                    println!(
                        "  {GREEN}✔ Todos los archivos ({}) son idénticos a public/ del commit {short}{RESET}",
                        report.files.len()
                    );
                } else {
                    println!(
                        "  {GREEN}✔ All files ({}) match public/ at commit {short}{RESET}",
                        report.files.len()
                    );
                }
                if report.commits_behind_main > 0 {
                    let n = report.commits_behind_main;
                    let plural = if n == 1 { "commit" } else { "commits" };
                    if is_es() {
                        println!(
                            "  {YELLOW}⚠ Aviso: este servidor va {n} {plural} por detrás de {OFFICIAL_BRANCH} (versión antigua).{RESET}"
                        );
                    } else {
                        println!(
                            "  {YELLOW}⚠ Warning: this server is {n} {plural} behind {OFFICIAL_BRANCH} (older version).{RESET}"
                        );
                    }
                }
                println!();
                0
            } else {
                if is_es() {
                    println!(
                        "\n  {RED}{BOLD}✖ La web NO coincide con public/ del commit {short} ({}/{} distinto(s)):{RESET}\n",
                        mismatches.len(),
                        report.files.len()
                    );
                } else {
                    println!(
                        "\n  {RED}{BOLD}✖ The web instance does NOT match public/ at commit {short} ({}/{} mismatch(es)):{RESET}\n",
                        mismatches.len(),
                        report.files.len()
                    );
                }
                for f in mismatches {
                    let detail = match &f.actual {
                        None => format!("HTTP {}", f.status),
                        Some(actual) => {
                            let s_act = &actual[..8.min(actual.len())];
                            let s_exp = &f.expected[..8.min(f.expected.len())];
                            if is_es() {
                                format!("distinto al commit (servidor {s_act}, repo {s_exp})")
                            } else {
                                format!("differs from commit (server {s_act}, repo {s_exp})")
                            }
                        }
                    };
                    println!("    {RED}✖ {}{RESET}  {DIM}({detail}){RESET}", f.path);
                }
                if is_es() {
                    println!("\n  {DIM}Puede que el servidor esté ejecutando otra versión, un fork o código modificado.{RESET}\n");
                } else {
                    println!("\n  {DIM}The server may be running a different version, a fork, or modified code.{RESET}\n");
                }
                1
            }
        }
        Err(err) => {
            println!("\n  {RED}✖ {}{RESET}", err.message);
            if let Some(detail) = err.detail {
                println!("  {DIM}{detail}{RESET}");
            }
            println!();
            1
        }
    }
}
