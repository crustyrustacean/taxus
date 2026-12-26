// taxus-cli/src/check.rs

//! External link probing and report formatting for `taxus check`.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;
use taxus::{CheckReport, ExternalLinkRef, Finding, Severity};
use tokio::sync::Semaphore;

const MAX_CONCURRENT_REQUESTS: usize = 8;

/// Probe every external HTTP/HTTPS link with a per-request `timeout`.
///
/// Unique URLs are probed once (HEAD, falling back to GET on 405/501). When a
/// URL fails, a [`Finding`] is emitted for every content location referencing it.
pub async fn check_external_links(links: &[ExternalLinkRef], timeout: Duration) -> Vec<Finding> {
    if links.is_empty() {
        return Vec::new();
    }

    let client = match reqwest::Client::builder()
        .timeout(timeout)
        .user_agent(concat!("taxus/", env!("CARGO_PKG_VERSION")))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            return vec![Finding::error(
                "broken_external_link",
                None,
                None,
                None,
                format!("Failed to initialize HTTP client for external link checks: {e}"),
            )];
        }
    };

    let mut by_url: BTreeMap<String, Vec<ExternalLinkRef>> = BTreeMap::new();
    for link in links {
        by_url
            .entry(link.url.clone())
            .or_default()
            .push(link.clone());
    }

    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT_REQUESTS));
    let mut handles = Vec::with_capacity(by_url.len());

    for (url, refs) in by_url {
        let client = client.clone();
        let semaphore = Arc::clone(&semaphore);
        handles.push(tokio::spawn(async move {
            let _permit = semaphore.acquire_owned().await.ok();
            let err = probe_url(&client, &url).await.err();
            (url, refs, err)
        }));
    }

    let mut findings = Vec::new();
    for handle in handles {
        if let Ok((url, refs, Some(reason))) = handle.await {
            for r in refs {
                findings.push(Finding::error(
                    "broken_external_link",
                    Some(r.file),
                    Some(r.line),
                    Some(r.column),
                    format!("Broken external link {url}: {reason}"),
                ));
            }
        }
    }

    findings
}

async fn probe_url(client: &reqwest::Client, url: &str) -> Result<(), String> {
    let response = match client.head(url).send().await {
        Ok(resp) if matches!(resp.status().as_u16(), 405 | 501) => {
            client.get(url).send().await.map_err(describe_reqwest_err)?
        }
        Ok(resp) => resp,
        Err(e) => return Err(describe_reqwest_err(e)),
    };

    if response.status().is_success() || response.status().is_redirection() {
        Ok(())
    } else {
        Err(format!("HTTP {}", response.status()))
    }
}

fn describe_reqwest_err(err: reqwest::Error) -> String {
    if err.is_timeout() {
        "request timed out".to_string()
    } else if err.is_connect() {
        format!("connection failed ({err})")
    } else {
        err.to_string()
    }
}

/// Render a [`CheckReport`] in human-readable text format.
pub fn format_check_report_text(report: &CheckReport) -> String {
    let mut out = String::new();

    for finding in &report.findings {
        let severity = match finding.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        let location = match (&finding.file, finding.line, finding.column) {
            (Some(file), Some(line), Some(col)) => format!(" {file}:{line}:{col}"),
            (Some(file), Some(line), None) => format!(" {file}:{line}"),
            (Some(file), None, _) => format!(" {file}"),
            (None, _, _) => String::new(),
        };
        out.push_str(&format!(
            "{severity}[{}]{location}: {}\n",
            finding.code, finding.message
        ));
    }

    if report.ok {
        out.push_str(&format!(
            "✓ Check passed ({} file{} checked, 0 errors, {} warning{})\n",
            report.files_checked,
            if report.files_checked == 1 { "" } else { "s" },
            report.warning_count,
            if report.warning_count == 1 { "" } else { "s" },
        ));
    } else {
        out.push_str(&format!(
            "✗ Check failed ({} error{}, {} warning{}, {} file{} checked)\n",
            report.error_count,
            if report.error_count == 1 { "" } else { "s" },
            report.warning_count,
            if report.warning_count == 1 { "" } else { "s" },
            report.files_checked,
            if report.files_checked == 1 { "" } else { "s" },
        ));
    }

    out
}
