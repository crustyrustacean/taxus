//! Integration tests for `taxus build --report json` and `--report-file` (#117).

use std::path::PathBuf;
use std::process::{Command, Stdio};
use taxus::BuildReport;

fn taxus_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_taxus"))
}

fn make_site() -> tempfile::TempDir {
    let dir = tempfile::TempDir::new().expect("failed to create temp dir");
    let status = Command::new(taxus_bin())
        .arg("init")
        .arg(dir.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("failed to spawn taxus init");
    assert!(status.success(), "taxus init failed");
    dir
}

#[test]
fn test_build_report_json_stdout_is_valid_json_and_round_trips() {
    let site = make_site();

    // Add a published page and a draft page to verify counts in the JSON report.
    std::fs::write(
        site.path().join("content/hello.md"),
        "+++\ntitle = \"Hello\"\n+++\n\nHello world.\n",
    )
    .unwrap();
    std::fs::write(
        site.path().join("content/wip.md"),
        "+++\ntitle = \"WIP\"\ndraft = true\n+++\n\nDraft body.\n",
    )
    .unwrap();

    let out = Command::new(taxus_bin())
        .args(["build", "--dir"])
        .arg(site.path())
        .args(["--report", "json"])
        .env_remove("RUST_LOG")
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn taxus build");

    assert!(
        out.status.success(),
        "taxus build --report json failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );

    let stdout = String::from_utf8(out.stdout).expect("stdout must be UTF-8");
    let report: BuildReport = serde_json::from_str(&stdout)
        .unwrap_or_else(|e| panic!("stdout was not valid BuildReport JSON: {e}\n{stdout}"));

    assert_eq!(report.pages_rendered, 1);
    assert_eq!(report.sections_rendered, 1);
    assert_eq!(report.drafts_skipped, 1);
    assert!(report.assets.files_processed > 0);
    assert!(report.assets.errors.is_empty());
    assert!(report.warnings.is_empty());
    assert!(report.output_dir.ends_with("dist"));

    // All 15 pipeline stages are recorded in order.
    assert_eq!(report.stages.len(), 15);
    for (idx, stage) in report.stages.iter().enumerate() {
        assert_eq!(stage.stage as usize, idx + 1);
        assert!(!stage.name.is_empty());
    }
    assert_eq!(report.stages[0].name, "discover_routes");
    assert_eq!(report.stages[14].name, "write_output");

    // Round-trip back to JSON and verify equality.
    let re_encoded = report.to_json().expect("re-serialize BuildReport");
    let re_decoded: BuildReport =
        serde_json::from_str(&re_encoded).expect("re-deserialize BuildReport");
    assert_eq!(re_decoded, report);
}

#[test]
fn test_build_report_json_composes_with_dry_run_and_report_file() {
    let site = make_site();
    let report_path = site.path().join("reports/build.json");

    let out = Command::new(taxus_bin())
        .args(["build", "--dir"])
        .arg(site.path())
        .args(["--dry-run", "--report", "json", "--report-file"])
        .arg(&report_path)
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn taxus build");

    assert!(
        out.status.success(),
        "taxus build --dry-run --report json failed:\nstderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    // Dry run must not create dist/.
    assert!(
        !site.path().join("dist").exists(),
        "dry-run must not write dist/"
    );

    // Report file exists and matches stdout.
    assert!(report_path.is_file(), "report file was not written");
    let stdout_report: BuildReport =
        serde_json::from_slice(&out.stdout).expect("parse stdout JSON");
    let file_contents = std::fs::read_to_string(&report_path).expect("read report file");
    let file_report: BuildReport =
        serde_json::from_str(&file_contents).expect("parse report file JSON");

    assert_eq!(stdout_report, file_report);
    assert_eq!(file_report.sections_rendered, 1);
    assert_eq!(file_report.stages.len(), 15);
}

#[test]
fn test_build_report_json_with_quiet_prints_json_and_silences_stderr() {
    let site = make_site();

    let out = Command::new(taxus_bin())
        .args(["build", "--dir"])
        .arg(site.path())
        .args(["--quiet", "--report", "json"])
        .env("RUST_LOG", "debug")
        .stdin(Stdio::null())
        .output()
        .expect("failed to spawn taxus build");

    assert!(out.status.success());
    let report: BuildReport =
        serde_json::from_slice(&out.stdout).expect("stdout must still contain valid JSON");
    assert_eq!(report.sections_rendered, 1);
    assert!(
        out.stderr.is_empty(),
        "expected empty stderr with --quiet, got:\n{}",
        String::from_utf8_lossy(&out.stderr)
    );
}
