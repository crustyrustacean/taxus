//! Build report and statistics.
//!
//! This module provides types for tracking build results and statistics.

use crate::assets::AssetReport;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::Duration;
use tracing::{info, warn};

/// Serialize and deserialize a [`Duration`] as whole milliseconds (`u64`).
mod duration_ms {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::time::Duration;

    pub fn serialize<S>(duration: &Duration, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u64(duration.as_millis() as u64)
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Duration, D::Error>
    where
        D: Deserializer<'de>,
    {
        let ms = u64::deserialize(deserializer)?;
        Ok(Duration::from_millis(ms))
    }
}

/// Timing recorded for a single build pipeline stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageTiming {
    /// 1-based stage number (`1..=15`).
    pub stage: u8,
    /// Stable machine-readable stage identifier (e.g. `"discover_routes"`).
    pub name: String,
    /// Elapsed wall-clock time for this stage in milliseconds.
    pub duration_ms: u64,
}

impl StageTiming {
    /// Create a new stage timing from a [`Duration`].
    pub fn new(stage: u8, name: impl Into<String>, duration: Duration) -> Self {
        Self {
            stage,
            name: name.into(),
            duration_ms: duration.as_millis() as u64,
        }
    }
}

/// Report of a completed build.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildReport {
    /// Number of pages rendered
    pub pages_rendered: usize,
    /// Number of sections rendered
    pub sections_rendered: usize,
    /// Number of drafts skipped
    pub drafts_skipped: usize,
    /// Number of URLs in sitemap
    pub sitemap_urls: usize,
    /// Asset processing report
    pub assets: AssetReport,
    /// Build duration (serialized as `duration_ms` in JSON)
    #[serde(rename = "duration_ms", with = "duration_ms")]
    pub duration: Duration,
    /// Any warnings generated during build
    pub warnings: Vec<String>,
    /// Output directory path
    pub output_dir: PathBuf,
    /// Per-stage timing breakdown in pipeline order
    #[serde(default)]
    pub stages: Vec<StageTiming>,
}

impl BuildReport {
    /// Create a new empty build report.
    pub fn new(output_dir: PathBuf) -> Self {
        Self {
            pages_rendered: 0,
            sections_rendered: 0,
            drafts_skipped: 0,
            sitemap_urls: 0,
            assets: AssetReport::new(),
            duration: Duration::ZERO,
            warnings: Vec::new(),
            output_dir,
            stages: Vec::new(),
        }
    }

    /// Record timing for a single pipeline stage.
    pub fn record_stage(&mut self, stage: u8, name: impl Into<String>, duration: Duration) {
        self.stages.push(StageTiming::new(stage, name, duration));
    }

    /// Serialize this report as pretty-printed JSON.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    /// Get the total number of files generated (pages + sections + assets).
    pub fn total_files(&self) -> usize {
        self.pages_rendered + self.sections_rendered + self.assets.files_processed
    }

    /// Check if the build had any warnings (advisory notices).
    ///
    /// Asset *errors* are not warnings — see [`has_errors`](Self::has_errors).
    pub fn has_warnings(&self) -> bool {
        !self.warnings.is_empty()
    }

    /// Check if the build had any hard errors (e.g. asset failures).
    ///
    /// The CLI exits non-zero on errors **or** warnings; this method
    /// exists so the summary can say which it was — a build with asset
    /// errors is not "completed with warnings" (#24).
    pub fn has_errors(&self) -> bool {
        self.assets.has_errors()
    }

    /// Whether the build failed outright: any error, or any warning
    /// (warnings are treated as exit-worthy per CLI policy).
    pub fn is_failure(&self) -> bool {
        self.has_warnings() || self.has_errors()
    }

    /// Add a warning to the report.
    pub fn add_warning(&mut self, warning: impl Into<String>) {
        self.warnings.push(warning.into());
    }

    /// Print a summary of the build to stdout.
    pub fn print_summary(&self) {
        let status = if self.has_errors() {
            "completed_with_errors"
        } else if self.has_warnings() {
            "completed_with_warnings"
        } else {
            "complete"
        };

        // Emit structured log
        info!(
            status = status,
            pages = self.pages_rendered,
            sections = self.sections_rendered,
            drafts_skipped = self.drafts_skipped,
            assets = self.assets.files_processed,
            duration_ms = self.duration.as_millis() as u64,
            output_dir = %self.output_dir.display(),
            "Build {}",
            if self.has_errors() {
                "completed with errors"
            } else if self.has_warnings() {
                "completed with warnings"
            } else {
                "complete"
            }
        );

        // Human-readable output
        let status_msg = if self.has_errors() {
            format!(
                "✗  Build completed with errors  ({:.2}s)",
                self.duration.as_secs_f64()
            )
        } else if self.has_warnings() {
            format!(
                "⚠  Build completed with warnings  ({:.2}s)",
                self.duration.as_secs_f64()
            )
        } else {
            format!("✓  Build complete  ({:.2}s)", self.duration.as_secs_f64())
        };

        println!("\n{status_msg}");
        println!("─────────────────────────────────");
        println!("  {:<16} {}", "Pages", self.pages_rendered);
        println!("  {:<16} {}", "Sections", self.sections_rendered);
        if self.drafts_skipped > 0 {
            println!("  {:<16} {}", "Drafts skipped", self.drafts_skipped);
        }
        println!("  {:<16} {}", "Assets", self.assets.files_processed);
        println!("  {:<16} {}", "Total files", self.total_files());
        println!("  {:<16} {}", "Output", self.output_dir.display());
        println!("─────────────────────────────────");

        if self.has_warnings() {
            println!("\n  Warnings:");
            for warning in &self.warnings {
                warn!(warning = %warning, "Build warning");
                println!("    ⚠  {warning}");
            }
        }
        if self.has_errors() {
            println!("\n  Errors:");
            for error in &self.assets.errors {
                warn!(error = %error, "Asset error");
                println!("    ✗  {error}");
            }
        }
    }
}

impl Default for BuildReport {
    fn default() -> Self {
        Self::new(PathBuf::from("dist"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_report_new() {
        let report = BuildReport::new(PathBuf::from("output"));
        assert_eq!(report.pages_rendered, 0);
        assert_eq!(report.sections_rendered, 0);
        assert_eq!(report.drafts_skipped, 0);
        assert_eq!(report.duration, Duration::ZERO);
        assert!(report.warnings.is_empty());
        assert_eq!(report.output_dir, PathBuf::from("output"));
    }

    #[test]
    fn test_build_report_default() {
        let report = BuildReport::default();
        assert_eq!(report.output_dir, PathBuf::from("dist"));
    }

    #[test]
    fn test_build_report_total_files() {
        let report = BuildReport {
            pages_rendered: 5,
            sections_rendered: 2,
            assets: crate::assets::AssetReport {
                files_processed: 10,
                ..Default::default()
            },
            ..Default::default()
        };
        assert_eq!(report.total_files(), 17);
    }

    #[test]
    fn test_build_report_has_warnings_false() {
        let report = BuildReport::default();
        assert!(!report.has_warnings());
    }

    #[test]
    fn test_build_report_has_warnings_true() {
        let mut report = BuildReport::default();
        report.add_warning("Test warning");
        assert!(report.has_warnings());
    }

    #[test]
    fn test_build_report_asset_errors_are_errors_not_warnings() {
        let mut report = BuildReport::default();
        report.assets.errors.push("Asset error".to_string());
        // #24: an asset error is an ERROR — must not be reported as a warning.
        assert!(report.has_errors());
        assert!(!report.has_warnings());
        assert!(report.is_failure());
    }

    #[test]
    fn test_build_report_is_failure_on_warning() {
        let mut report = BuildReport::default();
        report.add_warning("w");
        assert!(report.is_failure());
    }

    #[test]
    fn test_build_report_add_warning() {
        let mut report = BuildReport::default();
        report.add_warning("First warning");
        report.add_warning("Second warning".to_string());
        assert_eq!(report.warnings.len(), 2);
        assert_eq!(report.warnings[0], "First warning");
        assert_eq!(report.warnings[1], "Second warning");
    }

    #[test]
    fn test_build_report_print_summary() {
        let mut report = BuildReport::new(PathBuf::from("dist"));
        report.pages_rendered = 5;
        report.sections_rendered = 1;
        report.drafts_skipped = 2;
        report.duration = Duration::from_millis(1500);
        report.assets.files_processed = 3;

        // This just ensures print_summary doesn't panic
        report.print_summary();
    }

    #[test]
    fn test_build_report_json_round_trip() {
        let mut report = BuildReport::new(PathBuf::from("dist"));
        report.pages_rendered = 12;
        report.sections_rendered = 3;
        report.drafts_skipped = 2;
        report.sitemap_urls = 15;
        report.assets = AssetReport {
            files_processed: 8,
            files_skipped: 1,
            errors: vec!["scss error".to_string()],
        };
        report.duration = Duration::from_millis(245);
        report.add_warning("sample warning");
        report.record_stage(1, "discover_routes", Duration::from_millis(10));
        report.record_stage(2, "load_templates", Duration::from_millis(25));

        let json = report.to_json().expect("serialize BuildReport to JSON");
        let value: serde_json::Value = serde_json::from_str(&json).expect("parse JSON value");
        assert_eq!(value["pages_rendered"], 12);
        assert_eq!(value["sections_rendered"], 3);
        assert_eq!(value["drafts_skipped"], 2);
        assert_eq!(value["sitemap_urls"], 15);
        assert_eq!(value["assets"]["files_processed"], 8);
        assert_eq!(value["assets"]["files_skipped"], 1);
        assert_eq!(value["assets"]["errors"][0], "scss error");
        assert_eq!(value["duration_ms"], 245);
        assert_eq!(value["warnings"][0], "sample warning");
        assert_eq!(value["output_dir"], "dist");
        assert_eq!(value["stages"][0]["stage"], 1);
        assert_eq!(value["stages"][0]["name"], "discover_routes");
        assert_eq!(value["stages"][0]["duration_ms"], 10);

        let decoded: BuildReport =
            serde_json::from_str(&json).expect("deserialize BuildReport from JSON");
        assert_eq!(decoded, report);
    }
}
