//! Optional TypeScript build step using Microsoft's native `tsc` compiler.
//!
//! TypeScript-enabled Taxus binaries embed Microsoft's native TypeScript 7
//! compiler for their release target, so site builds need no JavaScript runtime
//! or package manager. Binaries without the feature can use an explicit
//! compiler path.

use crate::config::TypeScriptConfig;
use crate::error::AssetError;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use tracing::info;

static NEXT_TEMP_ID: AtomicU64 = AtomicU64::new(0);

/// TypeScript compiler integration.
pub struct TypeScriptProcessor;

impl TypeScriptProcessor {
    /// Type-check and emit configured TypeScript into the generated
    /// `static/ts/` directory. Returns the number of emitted files.
    pub fn process(
        config: &TypeScriptConfig,
        site_dir: &Path,
        output_dir: &Path,
        dry_run: bool,
    ) -> Result<usize, AssetError> {
        if !config.enabled {
            return Ok(0);
        }

        // The build pipeline may pass paths such as `get-taxus-org` while the
        // compiler command runs with that directory as its current directory.
        // Resolve every site/output argument first so paths are not doubled
        // (`get-taxus-org/get-taxus-org/tsconfig.json`).
        let site_root = absolute_path(site_dir)?;
        let output_root = absolute_path(output_dir)?;
        let project = resolve_tsconfig(&site_root)?;
        let compiler = resolve_compiler(config, &site_root)?;

        if dry_run {
            typecheck_only(&compiler, &site_root, &project)
        } else {
            compile_and_emit(&compiler, &site_root, &output_root, &project)
        }
    }
}

fn resolve_tsconfig(site_root: &Path) -> Result<PathBuf, AssetError> {
    let project = site_root.join("tsconfig.json");
    if !project.is_file() {
        return Err(AssetError::TypeScript(format!(
            "TypeScript is enabled but config file is missing: {}",
            project.display()
        )));
    }
    Ok(project)
}

fn resolve_compiler(config: &TypeScriptConfig, site_root: &Path) -> Result<PathBuf, AssetError> {
    match &config.compiler {
        Some(path) if path.is_absolute() || path.components().count() > 1 => {
            Ok(resolve_site_path(site_root, path))
        }
        Some(path) => Ok(path.clone()),
        None => bundled_compiler(),
    }
}

fn base_compiler_command(compiler: &Path, site_root: &Path, project: &Path) -> Command {
    let mut command = Command::new(compiler);
    command
        .current_dir(site_root)
        .arg("--pretty")
        .arg("false")
        .arg("--project")
        .arg(project);
    command
}

fn run_compiler_command(
    command: &mut Command,
    compiler: &Path,
    project: &Path,
) -> Result<(), AssetError> {
    let status = command.status().map_err(|error| {
        AssetError::TypeScript(format!(
            "could not execute compiler {}: {error}",
            compiler.display()
        ))
    })?;
    if !status.success() {
        return Err(AssetError::TypeScript(format!(
            "compiler exited with {status} (project {})",
            project.display()
        )));
    }
    Ok(())
}

fn typecheck_only(compiler: &Path, site_root: &Path, project: &Path) -> Result<usize, AssetError> {
    let mut command = base_compiler_command(compiler, site_root, project);
    command
        .arg("--noEmit")
        .arg("--rootDir")
        .arg(site_root.join("scripts"));
    info!(compiler = %compiler.display(), project = %project.display(), "Type-checking TypeScript");
    run_compiler_command(&mut command, compiler, project)?;
    Ok(0)
}

fn compile_and_emit(
    compiler: &Path,
    site_root: &Path,
    output_root: &Path,
    project: &Path,
) -> Result<usize, AssetError> {
    let js_output = output_root.join("static/ts");
    let root_dir = site_root.join("scripts");
    let staging = make_staging_dir(&js_output)?;
    let mut command = base_compiler_command(compiler, site_root, project);
    command
        // Override tsconfig's noEmit setting: a normal build must emit,
        // but only after checking has succeeded.
        .arg("--noEmit")
        .arg("false")
        .arg("--noEmitOnError")
        .arg("--rootDir")
        .arg(&root_dir)
        .arg("--outDir")
        .arg(&staging);

    info!(compiler = %compiler.display(), project = %project.display(), "Checking and compiling TypeScript");
    if let Err(error) = run_compiler_command(&mut command, compiler, project) {
        let _ = fs::remove_dir_all(&staging);
        return Err(error);
    }

    let emitted = count_files(&staging);
    replace_compiled_output(&staging, &js_output)?;
    Ok(emitted)
}

fn absolute_path(path: &Path) -> Result<PathBuf, AssetError> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }

    let cwd = std::env::current_dir().map_err(|source| AssetError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    Ok(cwd.join(path))
}

fn resolve_site_path(base: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        base.join(path)
    }
}

/// Stage under the same parent so final directory rename remains same-filesystem.
fn make_staging_dir(output: &Path) -> Result<PathBuf, AssetError> {
    let parent = output.parent().ok_or_else(|| {
        AssetError::TypeScript(format!(
            "output directory has no parent: {}",
            output.display()
        ))
    })?;
    fs::create_dir_all(parent).map_err(|error| AssetError::Io {
        path: parent.to_path_buf(),
        source: error,
    })?;

    loop {
        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let staging = parent.join(format!(".taxus-ts-stage-{}-{id}", std::process::id()));
        match fs::create_dir(&staging) {
            Ok(()) => return Ok(staging),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => {
                return Err(AssetError::Io {
                    path: staging,
                    source: error,
                });
            }
        }
    }
}

fn count_files(dir: &Path) -> usize {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_type().is_file())
        .count()
}

/// Replace output only after a successful compiler exit; restore the old bundle
/// if the final rename fails. A failed type check never touches the last good JS.
fn replace_compiled_output(staging: &Path, output: &Path) -> Result<(), AssetError> {
    let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
    let backup = output.with_extension(format!("taxus-ts-backup-{}-{id}", std::process::id()));
    let had_output = output.exists();
    if had_output {
        if backup.exists() {
            fs::remove_dir_all(&backup).map_err(|error| AssetError::Io {
                path: backup.clone(),
                source: error,
            })?;
        }
        fs::rename(output, &backup).map_err(|error| AssetError::Io {
            path: output.to_path_buf(),
            source: error,
        })?;
    }

    if let Err(error) = fs::rename(staging, output) {
        if had_output {
            let _ = fs::rename(&backup, output);
        }
        let _ = fs::remove_dir_all(staging);
        return Err(AssetError::Io {
            path: output.to_path_buf(),
            source: error,
        });
    }

    if had_output {
        fs::remove_dir_all(&backup).map_err(|error| AssetError::Io {
            path: backup,
            source: error,
        })?;
    }
    Ok(())
}

#[cfg(not(feature = "typescript"))]
fn bundled_compiler() -> Result<PathBuf, AssetError> {
    Err(AssetError::TypeScript(
        "TypeScript is enabled, but this Taxus binary has no bundled compiler; rebuild with `cargo build --features typescript` or set `typescript.compiler` to a compatible Microsoft tsc executable".to_string(),
    ))
}

#[cfg(all(
    feature = "typescript",
    any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64"),
    )
))]
mod bundled {
    use super::{AssetError, NEXT_TEMP_ID};
    use flate2::read::GzDecoder;
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    use std::fs;
    use std::path::{Component, Path, PathBuf};
    use std::sync::Mutex;
    use std::sync::atomic::Ordering;
    use tar::Archive;

    // The compiler is a build-time opt-in. A default Taxus binary contains no
    // TypeScript archive; each target-specific support crate is compiled only with
    // the `typescript` Cargo feature and the matching target.
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    pub(super) use taxus_typescript_darwin_arm64 as archive;
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    pub(super) use taxus_typescript_darwin_x64 as archive;
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    pub(super) use taxus_typescript_linux_arm64 as archive;
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    pub(super) use taxus_typescript_linux_x64 as archive;
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    pub(super) use taxus_typescript_win32_arm64 as archive;
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    pub(super) use taxus_typescript_win32_x64 as archive;

    pub(super) const CACHE_MANIFEST: &str = ".taxus-manifest";
    const REQUIRED_DECLARATIONS: &[&str] = &["package/lib/lib.d.ts", "package/lib/lib.dom.d.ts"];
    static BUNDLED_COMPILER_LOCK: Mutex<()> = Mutex::new(());

    pub(super) fn bundled_compiler() -> Result<PathBuf, AssetError> {
        bundled_compiler_in(&std::env::temp_dir())
    }

    pub(super) fn bundled_compiler_in(parent: &Path) -> Result<PathBuf, AssetError> {
        let root = parent.join(archive::CACHE_NAME);
        let compiler = root.join(archive::COMPILER_PATH);
        if is_cache_complete(&root, archive::COMPILER_PATH, archive::SHA256) {
            return Ok(compiler);
        }

        fs::create_dir_all(parent).map_err(|source| AssetError::Io {
            path: parent.to_path_buf(),
            source,
        })?;

        let _in_process_guard = BUNDLED_COMPILER_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if is_cache_complete(&root, archive::COMPILER_PATH, archive::SHA256) {
            return Ok(compiler);
        }

        let lock_path = parent.join(format!(".{}.lock", archive::CACHE_NAME));
        let lock_file = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|source| AssetError::Io {
                path: lock_path.clone(),
                source,
            })?;
        match lock_file.lock() {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::Unsupported => {}
            Err(error) => {
                return Err(AssetError::Io {
                    path: lock_path,
                    source: error,
                });
            }
        }

        if is_cache_complete(&root, archive::COMPILER_PATH, archive::SHA256) {
            return Ok(compiler);
        }

        extract_and_install_compiler(parent, &root)?;
        Ok(compiler)
    }

    const MAX_INSTALL_ATTEMPTS: usize = 8;
    const INSTALL_RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(20);

    enum EvictOutcome {
        Cleared,
        AlreadyComplete,
        Retry,
    }

    enum AttemptStep {
        Done,
        RetryImmediate,
        RetryAfterDelay,
    }

    #[derive(Default)]
    struct ManifestSentinelCoverage {
        saw_compiler: bool,
        saw_lib_d_ts: bool,
        saw_lib_dom_d_ts: bool,
        entry_count: usize,
    }

    impl ManifestSentinelCoverage {
        fn record(&mut self, rel_path: &str, compiler_rel: &str) {
            if rel_path == compiler_rel {
                self.saw_compiler = true;
            } else if rel_path == "package/lib/lib.d.ts" {
                self.saw_lib_d_ts = true;
            } else if rel_path == "package/lib/lib.dom.d.ts" {
                self.saw_lib_dom_d_ts = true;
            }
            self.entry_count += 1;
        }

        fn is_complete(&self) -> bool {
            self.entry_count > 0 && self.saw_compiler && self.saw_lib_d_ts && self.saw_lib_dom_d_ts
        }
    }

    pub(super) fn extract_and_install_compiler(
        parent: &Path,
        root: &Path,
    ) -> Result<(), AssetError> {
        let staging = stage_compiler_archive(parent)?;
        let result = install_staged_cache(&staging, parent, root);
        if result.is_err() {
            let _ = fs::remove_dir_all(&staging);
        }
        result
    }

    fn stage_compiler_archive(parent: &Path) -> Result<PathBuf, AssetError> {
        verify_archive_checksum()?;
        let staging = create_unique_dir(parent, ".taxus-tsc")?;
        if let Err(error) = populate_staged_cache(&staging) {
            let _ = fs::remove_dir_all(&staging);
            return Err(error);
        }
        Ok(staging)
    }

    fn verify_archive_checksum() -> Result<(), AssetError> {
        let digest = format!("{:x}", Sha256::digest(archive::ARCHIVE));
        if digest != archive::SHA256 {
            return Err(AssetError::TypeScript(format!(
                "bundled compiler archive failed SHA-256 verification: {digest}"
            )));
        }
        Ok(())
    }

    fn populate_staged_cache(staging: &Path) -> Result<(), AssetError> {
        let decoder = GzDecoder::new(archive::ARCHIVE);
        let mut tar = Archive::new(decoder);
        tar.unpack(staging).map_err(|error| {
            AssetError::TypeScript(format!("could not extract bundled compiler: {error}"))
        })?;

        if !has_required_compiler_files(staging, archive::COMPILER_PATH) {
            let staged_compiler = staging.join(archive::COMPILER_PATH);
            return Err(AssetError::TypeScript(format!(
                "bundled compiler archive did not contain {} and its standard libraries",
                staged_compiler.display()
            )));
        }

        write_cache_manifest(staging, archive::SHA256)?;

        if !is_active_cache_complete(staging) {
            return Err(AssetError::TypeScript(
                "staged bundled compiler cache failed completeness verification".to_string(),
            ));
        }
        Ok(())
    }

    fn is_active_cache_complete(root: &Path) -> bool {
        is_cache_complete(root, archive::COMPILER_PATH, archive::SHA256)
    }

    fn install_staged_cache(staging: &Path, parent: &Path, root: &Path) -> Result<(), AssetError> {
        for attempt in 0..MAX_INSTALL_ATTEMPTS {
            let is_last_attempt = attempt + 1 == MAX_INSTALL_ATTEMPTS;
            match run_install_attempt(staging, parent, root, is_last_attempt)? {
                AttemptStep::Done => return Ok(()),
                AttemptStep::RetryImmediate => continue,
                AttemptStep::RetryAfterDelay => std::thread::sleep(INSTALL_RETRY_DELAY),
            }
        }

        Err(AssetError::TypeScript(format!(
            "could not install bundled compiler cache at {}",
            root.display()
        )))
    }

    fn run_install_attempt(
        staging: &Path,
        parent: &Path,
        root: &Path,
        is_last_attempt: bool,
    ) -> Result<AttemptStep, AssetError> {
        if is_active_cache_complete(root) {
            let _ = fs::remove_dir_all(staging);
            return Ok(AttemptStep::Done);
        }

        match evict_incomplete_cache(parent, root, is_last_attempt)? {
            EvictOutcome::Cleared => promote_staged_cache(staging, root, is_last_attempt),
            EvictOutcome::AlreadyComplete => {
                let _ = fs::remove_dir_all(staging);
                Ok(AttemptStep::Done)
            }
            EvictOutcome::Retry => Ok(AttemptStep::RetryAfterDelay),
        }
    }

    fn evict_incomplete_cache(
        parent: &Path,
        root: &Path,
        is_last_attempt: bool,
    ) -> Result<EvictOutcome, AssetError> {
        if root.symlink_metadata().is_err() {
            return Ok(EvictOutcome::Cleared);
        }

        let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
        let stale = parent.join(format!(".taxus-tsc-stale-{}-{id}", std::process::id()));
        match fs::rename(root, &stale) {
            Ok(()) => {
                remove_path_best_effort(&stale);
                Ok(EvictOutcome::Cleared)
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(EvictOutcome::Cleared),
            Err(error) => handle_evict_error(root, error, is_last_attempt),
        }
    }

    fn handle_evict_error(
        root: &Path,
        rename_error: std::io::Error,
        is_last_attempt: bool,
    ) -> Result<EvictOutcome, AssetError> {
        if is_active_cache_complete(root) {
            return Ok(EvictOutcome::AlreadyComplete);
        }
        if !is_last_attempt {
            return Ok(EvictOutcome::Retry);
        }
        remove_path(root)
            .map(|()| EvictOutcome::Cleared)
            .map_err(|remove_error| AssetError::Io {
                path: root.to_path_buf(),
                source: if remove_error.kind() == std::io::ErrorKind::NotFound {
                    rename_error
                } else {
                    remove_error
                },
            })
    }

    fn promote_staged_cache(
        staging: &Path,
        root: &Path,
        is_last_attempt: bool,
    ) -> Result<AttemptStep, AssetError> {
        match fs::rename(staging, root) {
            Ok(()) => verify_promoted_cache(root, is_last_attempt),
            Err(error) => handle_promote_error(staging, root, error, is_last_attempt),
        }
    }

    fn verify_promoted_cache(
        root: &Path,
        is_last_attempt: bool,
    ) -> Result<AttemptStep, AssetError> {
        if is_active_cache_complete(root) {
            return Ok(AttemptStep::Done);
        }
        if is_last_attempt {
            return Err(AssetError::TypeScript(format!(
                "extracted compiler cache at {} is incomplete",
                root.display()
            )));
        }
        Ok(AttemptStep::RetryImmediate)
    }

    fn handle_promote_error(
        staging: &Path,
        root: &Path,
        error: std::io::Error,
        is_last_attempt: bool,
    ) -> Result<AttemptStep, AssetError> {
        if is_active_cache_complete(root) {
            let _ = fs::remove_dir_all(staging);
            return Ok(AttemptStep::Done);
        }
        if !is_last_attempt {
            return Ok(AttemptStep::RetryAfterDelay);
        }
        Err(AssetError::Io {
            path: root.to_path_buf(),
            source: error,
        })
    }

    pub(super) fn is_cache_complete(
        root: &Path,
        compiler_rel: &str,
        expected_sha256: &str,
    ) -> bool {
        if !has_required_compiler_files(root, compiler_rel) {
            return false;
        }

        let Ok(manifest) = fs::read_to_string(root.join(CACHE_MANIFEST)) else {
            return false;
        };
        verify_manifest_contents(&manifest, root, compiler_rel, expected_sha256)
    }

    fn verify_manifest_contents(
        manifest: &str,
        root: &Path,
        compiler_rel: &str,
        expected_sha256: &str,
    ) -> bool {
        let mut lines = manifest.lines();
        if !lines
            .next()
            .is_some_and(|header| header == format!("sha256:{expected_sha256}"))
        {
            return false;
        }

        let mut coverage = ManifestSentinelCoverage::default();
        for line in lines.filter(|line| !line.is_empty()) {
            let Some(rel_path) = verify_manifest_entry(root, line) else {
                return false;
            };
            coverage.record(rel_path, compiler_rel);
        }

        coverage.is_complete()
    }

    fn verify_manifest_entry<'a>(root: &Path, line: &'a str) -> Option<&'a str> {
        let (size_str, rel_path) = line.split_once('\t')?;
        let expected_size = size_str.parse::<u64>().ok()?;
        let full_path = join_safe_relative(root, rel_path)?;
        let meta = fs::metadata(full_path).ok()?;
        (meta.is_file() && meta.len() == expected_size).then_some(rel_path)
    }

    fn create_unique_dir(parent: &Path, prefix: &str) -> Result<PathBuf, AssetError> {
        loop {
            let id = NEXT_TEMP_ID.fetch_add(1, Ordering::Relaxed);
            let dir = parent.join(format!("{prefix}-{}-{id}", std::process::id()));
            match fs::create_dir(&dir) {
                Ok(()) => return Ok(dir),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(source) => return Err(AssetError::Io { path: dir, source }),
            }
        }
    }

    fn remove_path(path: &Path) -> std::io::Result<()> {
        match fs::symlink_metadata(path) {
            Ok(meta) if meta.is_dir() => fs::remove_dir_all(path),
            Ok(_) => fs::remove_file(path),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => Err(error),
        }
    }

    fn remove_path_best_effort(path: &Path) {
        let _ = remove_path(path);
    }

    fn has_required_compiler_files(root: &Path, compiler_rel: &str) -> bool {
        let Some(compiler) = join_safe_relative(root, compiler_rel) else {
            return false;
        };
        if !compiler.is_file() {
            return false;
        }
        REQUIRED_DECLARATIONS
            .iter()
            .all(|rel| join_safe_relative(root, rel).is_some_and(|path| path.is_file()))
    }

    fn write_cache_manifest(staging: &Path, expected_sha256: &str) -> Result<(), AssetError> {
        let mut entries = Vec::new();
        for entry in walkdir::WalkDir::new(staging) {
            let entry = entry.map_err(|error| {
                let path = error.path().unwrap_or(staging).to_path_buf();
                let source = error
                    .into_io_error()
                    .unwrap_or_else(|| std::io::Error::other("walkdir error"));
                AssetError::Io { path, source }
            })?;
            if !entry.file_type().is_file() {
                continue;
            }
            let rel = entry.path().strip_prefix(staging).map_err(|error| {
                AssetError::TypeScript(format!(
                    "staged compiler entry escaped staging directory {}: {error}",
                    staging.display()
                ))
            })?;
            let rel_str = rel
                .components()
                .map(|component| match component {
                    Component::Normal(part) => part.to_str().ok_or_else(|| {
                        AssetError::TypeScript(format!(
                            "staged compiler entry has non-UTF-8 path: {}",
                            entry.path().display()
                        ))
                    }),
                    _ => Err(AssetError::TypeScript(format!(
                        "unexpected path component in staged compiler: {}",
                        entry.path().display()
                    ))),
                })
                .collect::<Result<Vec<_>, _>>()?
                .join("/");
            if rel_str == CACHE_MANIFEST {
                continue;
            }
            let meta = entry.metadata().map_err(|error| {
                let path = error.path().unwrap_or(entry.path()).to_path_buf();
                let source = error
                    .into_io_error()
                    .unwrap_or_else(|| std::io::Error::other("metadata error"));
                AssetError::Io { path, source }
            })?;
            entries.push((rel_str, meta.len()));
        }
        entries.sort_by(|a, b| a.0.cmp(&b.0));

        let mut content = format!("sha256:{expected_sha256}\n");
        for (rel_str, len) in entries {
            let _ = writeln!(content, "{len}\t{rel_str}");
        }

        let manifest_path = staging.join(CACHE_MANIFEST);
        fs::write(&manifest_path, content).map_err(|source| AssetError::Io {
            path: manifest_path,
            source,
        })
    }

    fn join_safe_relative(root: &Path, rel_path: &str) -> Option<PathBuf> {
        if rel_path.is_empty() || rel_path.contains('\0') || rel_path.contains('\\') {
            return None;
        }
        let mut path = root.to_path_buf();
        for segment in rel_path.split('/') {
            if segment.is_empty() || segment == "." || segment == ".." {
                return None;
            }
            path.push(segment);
        }
        Some(path)
    }
}

#[cfg(all(
    feature = "typescript",
    any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64"),
    )
))]
fn bundled_compiler() -> Result<PathBuf, AssetError> {
    bundled::bundled_compiler()
}

#[cfg(all(
    feature = "typescript",
    not(any(
        all(target_os = "macos", target_arch = "aarch64"),
        all(target_os = "macos", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "windows", target_arch = "aarch64"),
        all(target_os = "windows", target_arch = "x86_64"),
    ))
))]
fn bundled_compiler() -> Result<PathBuf, AssetError> {
    Err(AssetError::TypeScript(
        "TypeScript is enabled, but no bundled compiler is available for this target; set `typescript.compiler` to a compatible Microsoft tsc executable".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TypeScriptConfig;
    use tempfile::TempDir;

    #[test]
    fn disabled_is_a_noop_without_a_tsconfig() {
        let temp = TempDir::new().unwrap();
        assert_eq!(
            TypeScriptProcessor::process(
                &TypeScriptConfig::default(),
                temp.path(),
                &temp.path().join("dist"),
                false,
            )
            .unwrap(),
            0
        );
    }

    #[cfg(not(feature = "typescript"))]
    #[test]
    fn bundled_compiler_is_opt_in() {
        let temp = TempDir::new().unwrap();
        let site = temp.path().join("site");
        fs::create_dir_all(site.join("scripts")).unwrap();
        fs::write(site.join("tsconfig.json"), "{}").unwrap();
        let config = TypeScriptConfig {
            enabled: true,
            compiler: None,
        };

        let error = TypeScriptProcessor::process(&config, &site, &temp.path().join("dist"), false)
            .unwrap_err()
            .to_string();
        assert!(error.contains("--features typescript"));
    }

    #[cfg(all(
        feature = "typescript",
        any(
            all(target_os = "macos", target_arch = "aarch64"),
            all(target_os = "macos", target_arch = "x86_64"),
            all(target_os = "linux", target_arch = "aarch64"),
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "windows", target_arch = "aarch64"),
            all(target_os = "windows", target_arch = "x86_64"),
        )
    ))]
    #[test]
    fn bundled_compiler_replaces_cache_missing_lib_d_ts() {
        let temp = TempDir::new().unwrap();
        let compiler = bundled::bundled_compiler_in(temp.path()).unwrap();
        let root = temp.path().join(bundled::archive::CACHE_NAME);
        let lib_d_ts = root.join("package/lib/lib.d.ts");
        let lib_dom_d_ts = root.join("package/lib/lib.dom.d.ts");
        assert!(compiler.is_file());
        assert!(lib_d_ts.is_file());
        assert!(lib_dom_d_ts.is_file());

        fs::remove_file(&lib_d_ts).unwrap();
        assert!(!bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
        assert!(compiler.is_file());
        assert!(lib_dom_d_ts.is_file());

        let repaired = bundled::bundled_compiler_in(temp.path()).unwrap();
        assert_eq!(repaired, compiler);
        assert!(lib_d_ts.is_file());
        assert!(bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
    }

    #[cfg(all(
        feature = "typescript",
        any(
            all(target_os = "macos", target_arch = "aarch64"),
            all(target_os = "macos", target_arch = "x86_64"),
            all(target_os = "linux", target_arch = "aarch64"),
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "windows", target_arch = "aarch64"),
            all(target_os = "windows", target_arch = "x86_64"),
        )
    ))]
    #[test]
    fn bundled_compiler_replaces_cache_missing_other_declaration_file() {
        let temp = TempDir::new().unwrap();
        let compiler = bundled::bundled_compiler_in(temp.path()).unwrap();
        let root = temp.path().join(bundled::archive::CACHE_NAME);
        let lib_d_ts = root.join("package/lib/lib.d.ts");
        let lib_dom_d_ts = root.join("package/lib/lib.dom.d.ts");
        let other_lib = root.join("package/lib/lib.es2015.core.d.ts");
        assert!(other_lib.is_file());

        fs::remove_file(&other_lib).unwrap();
        assert!(compiler.is_file());
        assert!(lib_d_ts.is_file());
        assert!(lib_dom_d_ts.is_file());
        assert!(!bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));

        let repaired = bundled::bundled_compiler_in(temp.path()).unwrap();
        assert_eq!(repaired, compiler);
        assert!(other_lib.is_file());
        assert!(bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
    }

    #[cfg(all(
        feature = "typescript",
        any(
            all(target_os = "macos", target_arch = "aarch64"),
            all(target_os = "macos", target_arch = "x86_64"),
            all(target_os = "linux", target_arch = "aarch64"),
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "windows", target_arch = "aarch64"),
            all(target_os = "windows", target_arch = "x86_64"),
        )
    ))]
    #[test]
    fn bundled_compiler_replaces_cache_missing_sentinel_or_manifest_or_truncated() {
        let temp = TempDir::new().unwrap();
        let compiler = bundled::bundled_compiler_in(temp.path()).unwrap();
        let root = temp.path().join(bundled::archive::CACHE_NAME);
        let lib_dom_d_ts = root.join("package/lib/lib.dom.d.ts");

        // Missing lib.dom.d.ts sentinel
        fs::remove_file(&lib_dom_d_ts).unwrap();
        assert!(!bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
        bundled::bundled_compiler_in(temp.path()).unwrap();
        assert!(lib_dom_d_ts.is_file());

        // Missing compiler sentinel
        fs::remove_file(&compiler).unwrap();
        assert!(!bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
        bundled::bundled_compiler_in(temp.path()).unwrap();
        assert!(compiler.is_file());

        // Truncated declaration file
        let lib_d_ts = root.join("package/lib/lib.d.ts");
        fs::write(&lib_d_ts, b"").unwrap();
        assert!(!bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
        bundled::bundled_compiler_in(temp.path()).unwrap();
        assert!(fs::metadata(&lib_d_ts).unwrap().len() > 0);

        // Pre-existing legacy/unmanifested incomplete cache with both old sentinels
        fs::remove_dir_all(&root).unwrap();
        fs::create_dir_all(root.join("package/lib")).unwrap();
        fs::write(&compiler, b"not-a-real-compiler").unwrap();
        fs::write(&lib_dom_d_ts, b"// incomplete").unwrap();
        assert!(!bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
        bundled::bundled_compiler_in(temp.path()).unwrap();
        assert!(root.join(bundled::CACHE_MANIFEST).is_file());
        assert!(lib_d_ts.is_file());
        assert!(bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
    }

    #[cfg(all(
        feature = "typescript",
        any(
            all(target_os = "macos", target_arch = "aarch64"),
            all(target_os = "macos", target_arch = "x86_64"),
            all(target_os = "linux", target_arch = "aarch64"),
            all(target_os = "linux", target_arch = "x86_64"),
            all(target_os = "windows", target_arch = "aarch64"),
            all(target_os = "windows", target_arch = "x86_64"),
        )
    ))]
    #[test]
    fn bundled_compiler_handles_concurrent_extraction_and_repair() {
        // Test locked concurrent calls via bundled_compiler_in on an empty dir.
        let temp = TempDir::new().unwrap();
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..4)
                .map(|_| scope.spawn(|| bundled::bundled_compiler_in(temp.path())))
                .collect();
            for handle in handles {
                let path = handle.join().unwrap().unwrap();
                assert!(path.is_file());
            }
        });

        let root = temp.path().join(bundled::archive::CACHE_NAME);
        assert!(bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));

        // Simulate an incomplete cache and exercise direct multi-process-like
        // racing calls to extract_and_install_compiler without the in-process mutex.
        fs::remove_file(root.join("package/lib/lib.d.ts")).unwrap();
        std::thread::scope(|scope| {
            let handles: Vec<_> = (0..4)
                .map(|_| scope.spawn(|| bundled::extract_and_install_compiler(temp.path(), &root)))
                .collect();
            for handle in handles {
                handle.join().unwrap().unwrap();
            }
        });

        assert!(bundled::is_cache_complete(
            &root,
            bundled::archive::COMPILER_PATH,
            bundled::archive::SHA256,
        ));
    }

    #[cfg(all(feature = "typescript", target_os = "linux", target_arch = "x86_64"))]
    #[test]
    fn bundled_compiler_checks_emits_and_preserves_last_good_output_on_error() {
        let temp = TempDir::new().unwrap();
        let site = temp.path().join("site");
        let output = temp.path().join("dist");
        fs::create_dir_all(site.join("scripts")).unwrap();
        fs::write(
            site.join("tsconfig.json"),
            r#"{
  "compilerOptions": {
    "target": "ES2022",
    "module": "ES2022",
    "moduleResolution": "bundler",
    "strict": true,
    "lib": ["ES2022", "DOM", "DOM.Iterable"],
    "noEmit": true,
    "sourceMap": true
  },
  "include": ["scripts/**/*.ts"]
}"#,
        )
        .unwrap();
        let entry = site.join("scripts/main.ts");
        let helper = site.join("scripts/greeting.ts");
        fs::write(
            &helper,
            "export const greeting: string = 'hello from TypeScript';\n",
        )
        .unwrap();
        fs::write(
            &entry,
            "import { greeting } from './greeting.js';\nconst button: HTMLButtonElement | null = document.querySelector('#save');\nbutton?.setAttribute('aria-label', greeting);\n",
        )
        .unwrap();
        let config = TypeScriptConfig {
            enabled: true,
            compiler: None,
        };

        assert_eq!(
            TypeScriptProcessor::process(&config, &site, &output, false).unwrap(),
            4
        );
        let js = output.join("static/ts/main.js");
        let helper_js = output.join("static/ts/greeting.js");
        let emitted = fs::read_to_string(&js).unwrap();
        assert!(emitted.contains("./greeting.js"));
        assert!(emitted.contains("document.querySelector"));
        assert!(!emitted.contains("HTMLButtonElement"));
        assert!(
            fs::read_to_string(helper_js)
                .unwrap()
                .contains("hello from TypeScript")
        );
        assert!(output.join("static/ts/main.js.map").is_file());
        assert!(emitted.contains("sourceMappingURL=main.js.map"));

        fs::write(&entry, "const broken: number = 'type error';\n").unwrap();
        assert!(TypeScriptProcessor::process(&config, &site, &output, false).is_err());
        assert_eq!(fs::read_to_string(js).unwrap(), emitted);

        fs::write(&entry, "const checked: number = 42;\n").unwrap();
        assert_eq!(
            TypeScriptProcessor::process(&config, &site, &output, true).unwrap(),
            0
        );
    }
}
