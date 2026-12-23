// Verificacion de que una instancia web de Drop sirve exactamente `public/` del commit que declara.

use std::env;
use std::sync::Arc;

use reqwest::Client;
use serde::Deserialize;
use sha1::{Digest, Sha1};
use tokio::sync::Semaphore;
use tokio::task::JoinSet;

use crate::i18n::{is_es, t};

pub const DEFAULT_REPO: &str = "Oloxx/drop";
pub const OFFICIAL_BRANCH: &str = "main";
const MAX_WEB_FILE_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileCheckResult {
    pub path: String,
    pub ok: bool,
    pub status: u16,
    pub expected: String,
    pub actual: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyWebReport {
    pub server: String,
    pub version: Option<String>,
    pub commit: String,
    /// Numero de commits que `main` va por delante del commit verificado (0 si es exactamente HEAD de `main`).
    pub commits_behind_main: u64,
    pub files: Vec<FileCheckResult>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyWebError {
    pub message: String,
    pub detail: Option<String>,
}

impl std::fmt::Display for VerifyWebError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl VerifyWebError {
    fn new(message: impl Into<String>, detail: Option<String>) -> Self {
        Self {
            message: message.into(),
            detail,
        }
    }
}

/// Calcula el SHA-1 de objeto blob de Git: `"blob <len>\0" || contenido`.
pub fn git_blob_sha(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    let header = format!("blob {}\0", bytes.len());
    hasher.update(header.as_bytes());
    hasher.update(bytes);
    hex_lower(&hasher.finalize())
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        out.push(char::from_digit((b >> 4) as u32, 16).unwrap_or('0'));
        out.push(char::from_digit((b & 0x0f) as u32, 16).unwrap_or('0'));
    }
    out
}

fn is_valid_commit_sha(commit: &str) -> bool {
    commit.len() == 40
        && commit
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

#[derive(Deserialize)]
struct VersionPayload {
    version: Option<String>,
    commit: Option<String>,
}

#[derive(Deserialize)]
struct GitCompareResponse {
    status: String,
    #[serde(default)]
    ahead_by: u64,
    #[serde(default)]
    behind_by: u64,
}

#[derive(Deserialize)]
struct GitTreeResponse {
    truncated: Option<bool>,
    tree: Option<Vec<GitTreeEntry>>,
}

#[derive(Deserialize)]
struct GitTreeEntry {
    path: String,
    #[serde(rename = "type")]
    kind: String,
    sha: String,
}

#[derive(Clone)]
pub struct VerifyOptions<'a> {
    pub repo: &'a str,
    pub github_api: Option<&'a str>,
    pub user_agent: &'a str,
}

impl Default for VerifyOptions<'_> {
    fn default() -> Self {
        Self {
            repo: DEFAULT_REPO,
            github_api: None,
            user_agent: concat!("drop-cli/", env!("CARGO_PKG_VERSION")),
        }
    }
}

pub async fn verify_web(
    server_url: &str,
    opts: VerifyOptions<'_>,
) -> Result<VerifyWebReport, VerifyWebError> {
    let base = server_url.trim().trim_end_matches('/').to_string();
    let github_api_owned = opts
        .github_api
        .map(str::to_string)
        .or_else(|| env::var("DROP_GITHUB_API").ok().filter(|s| !s.is_empty()))
        .unwrap_or_else(|| "https://api.github.com".to_string());
    let github_api = github_api_owned.trim_end_matches('/');

    let client = Client::builder()
        .user_agent(opts.user_agent)
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| {
            VerifyWebError::new(
                if is_es() {
                    format!("No se pudo crear el cliente HTTP: {e}")
                } else {
                    format!("Could not create HTTP client: {e}")
                },
                None,
            )
        })?;

    let ver_res = client
        .get(format!("{base}/version"))
        .send()
        .await
        .map_err(|e| {
            VerifyWebError::new(
                if is_es() {
                    format!("No se pudo consultar {base}/version ({e})")
                } else {
                    format!("Could not query {base}/version ({e})")
                },
                None,
            )
        })?;
    if !ver_res.status().is_success() {
        return Err(VerifyWebError::new(
            if is_es() {
                format!(
                    "No se pudo consultar {base}/version ({})",
                    ver_res.status().as_u16()
                )
            } else {
                format!(
                    "Could not query {base}/version (HTTP {})",
                    ver_res.status().as_u16()
                )
            },
            None,
        ));
    }
    let no_commit_err = || {
        VerifyWebError::new(
            t(
                "The server does not report which commit it serves (/version missing commit).",
                "El servidor no dice qué commit sirve (/version sin commit).",
            ),
            Some(
                t(
                    "A deployment with DROP_COMMIT (or git rev-parse HEAD) can be verified.",
                    "Un despliegue con DROP_COMMIT (o git rev-parse HEAD) sí se puede verificar.",
                )
                .to_string(),
            ),
        )
    };
    let ver: VersionPayload = ver_res.json().await.map_err(|_| no_commit_err())?;

    let Some(commit) = ver.commit.filter(|c| is_valid_commit_sha(c)) else {
        return Err(no_commit_err());
    };

    // Verify first that the commit belongs to the official `main` branch history
    // and not to an unmerged Pull Request or fork (Cross-Fork Object Reference).
    let compare_url = format!(
        "{github_api}/repos/{}/compare/{commit}...{OFFICIAL_BRANCH}",
        opts.repo
    );
    let compare_res = client
        .get(&compare_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| {
            VerifyWebError::new(
                if is_es() {
                    format!("No se pudo consultar github.com ({e})")
                } else {
                    format!("Could not query github.com ({e})")
                },
                None,
            )
        })?;
    if compare_res.status().as_u16() == 404 {
        return Err(VerifyWebError::new(
            if is_es() {
                format!("El commit {} no está en github.com/{}.", &commit[..12], opts.repo)
            } else {
                format!("Commit {} was not found on github.com/{}.", &commit[..12], opts.repo)
            },
            Some(
                t(
                    "It may be a fork or unpushed code; cannot verify against the official repository.",
                    "Puede ser un fork o código sin subir; imposible verificarlo contra el repositorio oficial.",
                )
                .to_string(),
            ),
        ));
    }
    if !compare_res.status().is_success() {
        return Err(VerifyWebError::new(
            if is_es() {
                format!(
                    "GitHub devolvió HTTP {} al comprobar la rama {OFFICIAL_BRANCH}.",
                    compare_res.status().as_u16()
                )
            } else {
                format!(
                    "GitHub returned HTTP {} while checking branch {OFFICIAL_BRANCH}.",
                    compare_res.status().as_u16()
                )
            },
            None,
        ));
    }
    let compare_json: GitCompareResponse = compare_res.json().await.map_err(|e| {
        VerifyWebError::new(
            if is_es() {
                format!("Respuesta de comparación de GitHub inválida ({e})")
            } else {
                format!("Invalid GitHub comparison response ({e})")
            },
            None,
        )
    })?;
    let commits_behind_main = match (compare_json.status.as_str(), compare_json.behind_by) {
        ("identical", 0) if compare_json.ahead_by == 0 => 0,
        ("ahead", 0) => compare_json.ahead_by,
        _ => {
            return Err(VerifyWebError::new(
                if is_es() {
                    format!(
                        "El commit {} no pertenece a la rama {OFFICIAL_BRANCH} de github.com/{}.",
                        &commit[..12],
                        opts.repo
                    )
                } else {
                    format!(
                        "Commit {} does not belong to branch {OFFICIAL_BRANCH} of github.com/{}.",
                        &commit[..12],
                        opts.repo
                    )
                },
                Some(
                    t(
                        "It may be an unmerged Pull Request, a fork, or a commit outside main; cannot verify as an official deployment.",
                        "Puede ser un Pull Request sin fusionar, un fork o un commit fuera de main; no es verificable como despliegue oficial.",
                    )
                    .to_string(),
                ),
            ));
        }
    };

    let tree_url = format!("{github_api}/repos/{}/git/trees/{commit}?recursive=1", opts.repo);
    let tree_res = client
        .get(&tree_url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| {
            VerifyWebError::new(
                if is_es() {
                    format!("No se pudo consultar github.com ({e})")
                } else {
                    format!("Could not query github.com ({e})")
                },
                None,
            )
        })?;

    if tree_res.status().as_u16() == 404 {
        return Err(VerifyWebError::new(
            if is_es() {
                format!("El commit {} no está en github.com/{}.", &commit[..12], opts.repo)
            } else {
                format!("Commit {} was not found on github.com/{}.", &commit[..12], opts.repo)
            },
            Some(
                t(
                    "It may be a fork or unpushed code; cannot verify against the official repository.",
                    "Puede ser un fork o código sin subir; imposible verificarlo contra el repositorio oficial.",
                )
                .to_string(),
            ),
        ));
    }
    if !tree_res.status().is_success() {
        return Err(VerifyWebError::new(
            if is_es() {
                format!("GitHub devolvió HTTP {}.", tree_res.status().as_u16())
            } else {
                format!("GitHub returned HTTP {}.", tree_res.status().as_u16())
            },
            None,
        ));
    }

    let tree_json: GitTreeResponse = tree_res.json().await.map_err(|e| {
        VerifyWebError::new(
            if is_es() {
                format!("Respuesta de GitHub inválida ({e})")
            } else {
                format!("Invalid GitHub response ({e})")
            },
            None,
        )
    })?;
    if tree_json.truncated.unwrap_or(false) {
        return Err(VerifyWebError::new(
            t(
                "Repository tree response was truncated.",
                "El árbol del repositorio vino incompleto.",
            ),
            None,
        ));
    }

    let entries: Vec<(String, String)> = tree_json
        .tree
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == "blob" && e.path.starts_with("public/"))
        .map(|e| (e.path["public/".len()..].to_string(), e.sha))
        .collect();

    if entries.is_empty() || !entries.iter().any(|(rel, _)| rel == "index.html") {
        return Err(VerifyWebError::new(
            if is_es() {
                format!("El commit {} no tiene public/index.html.", &commit[..12])
            } else {
                format!("Commit {} does not contain public/index.html.", &commit[..12])
            },
            None,
        ));
    }

    let total = entries.len();
    let mut results: Vec<Option<FileCheckResult>> = vec![None; total];
    let sem = Arc::new(Semaphore::new(8));
    let mut set = JoinSet::new();

    for (idx, (rel, expected)) in entries.into_iter().enumerate() {
        let client = client.clone();
        let base = base.clone();
        let sem = Arc::clone(&sem);
        set.spawn(async move {
            let _permit = sem.acquire_owned().await.ok();
            let url = format!("{base}/{rel}");
            match client.get(&url).send().await {
                Ok(mut res) => {
                    let status = res.status().as_u16();
                    if !res.status().is_success() {
                        return (
                            idx,
                            FileCheckResult {
                                path: rel,
                                ok: false,
                                status,
                                expected,
                                actual: None,
                            },
                        );
                    }
                    let mut bytes = Vec::new();
                    let mut read_ok = true;
                    loop {
                        match res.chunk().await {
                            Ok(Some(chunk)) => {
                                if bytes.len().saturating_add(chunk.len()) > MAX_WEB_FILE_BYTES {
                                    read_ok = false;
                                    break;
                                }
                                bytes.extend_from_slice(&chunk);
                            }
                            Ok(None) => break,
                            Err(_) => {
                                read_ok = false;
                                break;
                            }
                        }
                    }
                    if read_ok {
                        let actual = git_blob_sha(&bytes);
                        let ok = actual == expected;
                        (
                            idx,
                            FileCheckResult {
                                path: rel,
                                ok,
                                status,
                                expected,
                                actual: Some(actual),
                            },
                        )
                    } else {
                        (
                            idx,
                            FileCheckResult {
                                path: rel,
                                ok: false,
                                status: 0,
                                expected,
                                actual: None,
                            },
                        )
                    }
                }
                Err(_) => (
                    idx,
                    FileCheckResult {
                        path: rel,
                        ok: false,
                        status: 0,
                        expected,
                        actual: None,
                    },
                ),
            }
        });
    }

    while let Some(joined) = set.join_next().await {
        if let Ok((idx, item)) = joined {
            results[idx] = Some(item);
        }
    }

    let files = results.into_iter().flatten().collect();
    Ok(VerifyWebReport {
        server: base,
        version: ver.version,
        commit,
        commits_behind_main,
        files,
    })
}
