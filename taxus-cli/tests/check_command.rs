//! Integration tests for `taxus check` (#116).

use axum::{Router, http::StatusCode, routing::get};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use taxus::{CheckReport, Severity};

fn taxus_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_taxus"))
}

fn make_site() -> tempfile::TempDir {
    let dir = tempfile::TempDir::new().expect("failed to create temp dir");
    let status = Command::new(taxus_bin())
        .args(["init", "--no-islands"])
        .arg(dir.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("failed to spawn taxus init");
    assert!(status.success(), "taxus init failed");
    dir
}

#[test]
fn test_check_clean_site_exits_zero_and_leaves_dist_untouched() {
    let site = make_site();
    let dist_dir = site.path().join("dist");
    std::fs::create_dir_all(&dist_dir).unwrap();
    let sentinel = dist_dir.join("sentinel.txt");
    std::fs::write(&sentinel, "do not touch").unwrap();

    let out = Command::new(taxus_bin())
        .args(["check", "--dir"])
        .arg(site.path())
        .args(["--links", "--output", "json"])
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn taxus check");

    assert!(
        out.status.success(),
        "taxus check failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let report: CheckReport =
        serde_json::from_slice(&out.stdout).expect("stdout must be valid CheckReport JSON");
    assert!(report.ok);
    assert_eq!(report.error_count, 0);
    assert_eq!(report.warning_count, 0);
    assert!(report.findings.is_empty());
    assert_eq!(report.files_checked, 1);

    // Output directory must remain completely untouched.
    assert_eq!(std::fs::read_to_string(&sentinel).unwrap(), "do not touch");
    assert!(!dist_dir.join("index.html").exists());
}

#[test]
fn test_check_broken_frontmatter_exits_nonzero_and_names_file() {
    let site = make_site();
    std::fs::write(
        site.path().join("content/bad.md"),
        "+++\ntitle = [invalid toml\n+++\n\nBody.\n",
    )
    .unwrap();

    let out = Command::new(taxus_bin())
        .args(["check", "--dir"])
        .arg(site.path())
        .args(["--output", "json"])
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn taxus check");

    assert!(!out.status.success(), "expected non-zero exit code");
    let report: CheckReport = serde_json::from_slice(&out.stdout).expect("valid JSON");
    assert!(!report.ok);
    assert!(report.error_count >= 1);
    assert!(report.findings.iter().any(|f| {
        f.severity == Severity::Error
            && f.code == "frontmatter"
            && f.file.as_deref() == Some("content/bad.md")
    }));
    assert!(!site.path().join("dist").exists());
}

#[test]
fn test_check_broken_internal_link_and_unknown_shortcode_report_files() {
    let site = make_site();
    std::fs::write(
        site.path().join("content/broken.md"),
        "+++\ntitle = \"Broken\"\n+++\n\nSee [missing](@/missing.md) and {{ nope(x=1) }}.\n",
    )
    .unwrap();
    std::fs::write(
        site.path().join("content/bad-root-link.md"),
        "+++\ntitle = \"Bad Link\"\n+++\n\nVisit [nowhere](/does-not-exist/).\n",
    )
    .unwrap();

    let out = Command::new(taxus_bin())
        .args(["check", "--dir"])
        .arg(site.path())
        .args(["--links", "--output", "json"])
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn taxus check");

    assert!(!out.status.success(), "expected non-zero exit code");
    let report: CheckReport = serde_json::from_slice(&out.stdout).expect("valid JSON");
    assert!(!report.ok);

    assert!(report.findings.iter().any(|f| {
        f.code == "broken_link"
            && f.file.as_deref() == Some("content/broken.md")
            && f.message.contains("@/missing.md")
    }));
    assert!(
        report
            .findings
            .iter()
            .any(|f| { f.code == "shortcode" && f.file.as_deref() == Some("content/broken.md") })
    );
    assert!(report.findings.iter().any(|f| {
        f.code == "broken_link"
            && f.file.as_deref() == Some("content/bad-root-link.md")
            && f.message.contains("/does-not-exist/")
    }));
    assert!(!site.path().join("dist").exists());
}

#[test]
fn test_check_broken_template_exits_nonzero() {
    let site = make_site();
    std::fs::write(
        site.path().join("templates/page.html"),
        "{% extends \"base.html\" %}{% block content %}{{ unclosed {% endblock %}",
    )
    .unwrap();

    let out = Command::new(taxus_bin())
        .args(["check", "--dir"])
        .arg(site.path())
        .args(["--output", "json"])
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn taxus check");

    assert!(!out.status.success(), "expected non-zero exit code");
    let report: CheckReport = serde_json::from_slice(&out.stdout).expect("valid JSON");
    assert!(!report.ok);
    assert!(report.findings.iter().any(|f| f.code == "template"));
}

#[tokio::test]
async fn test_check_links_all_validates_external_urls() {
    let app = Router::new()
        .route("/ok", get(|| async { StatusCode::OK }))
        .route("/missing", get(|| async { StatusCode::NOT_FOUND }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });

    let site = make_site();
    std::fs::write(
        site.path().join("content/ext.md"),
        format!(
            "+++\ntitle = \"External\"\n+++\n\n[good](http://{addr}/ok) and [bad](http://{addr}/missing)\n"
        ),
    )
    .unwrap();

    let site_path = site.path().to_path_buf();
    let out = tokio::task::spawn_blocking(move || {
        Command::new(taxus_bin())
            .args(["check", "--dir"])
            .arg(&site_path)
            .args(["--links=all", "--output", "json", "--timeout", "5"])
            .stdin(Stdio::null())
            .output()
            .expect("failed to spawn taxus check")
    })
    .await
    .unwrap();

    server.abort();

    assert!(!out.status.success(), "expected non-zero exit on 404 link");
    let report: CheckReport = serde_json::from_slice(&out.stdout).expect("valid JSON");
    assert!(!report.ok);
    assert_eq!(report.error_count, 1, "findings: {:?}", report.findings);
    let f = &report.findings[0];
    assert_eq!(f.code, "broken_external_link");
    assert_eq!(f.file.as_deref(), Some("content/ext.md"));
    assert!(f.message.contains("/missing"));
    assert!(f.message.contains("404"));
}
