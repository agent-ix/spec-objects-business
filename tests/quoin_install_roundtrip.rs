//! IT-002 through the installed Quoin CLI in a disposable module store.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use ix_trace_rs::trace;
use serde_json::{Value, json};
use tempfile::TempDir;

const BUSINESS: &str = "spec-objects-business";
const GIT_REPO: &str = "example-org/business-roundtrip";
const GIT_MODULE: &str = "prior";
const GIT_REF: &str = "fixture-v1";

type Check<T> = Result<T, String>;
type Listing = BTreeMap<String, Value>;

#[derive(Debug, PartialEq, Eq)]
enum Restore {
    PreserveAbsence,
    Path(PathBuf),
    Github(String),
    Package(String),
}

fn field<'a>(value: &'a Value, key: &str) -> Check<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .ok_or_else(|| format!("module record requires a nonempty {key} string"))
}

fn restore_source(entry: Option<&Value>) -> Check<Restore> {
    let Some(entry) = entry else {
        return Ok(Restore::PreserveAbsence);
    };
    let source = &entry["source"];
    match field(source, "type")? {
        "path" => Ok(Restore::Path(PathBuf::from(field(source, "path")?))),
        kind @ ("github" | "git-subdir") => {
            let repo = field(source, if kind == "github" { "repo" } else { "url" })?;
            if repo.split_once('/').is_none_or(|(owner, name)| {
                owner.is_empty() || name.is_empty() || name.contains('/') || repo.contains('@')
            }) {
                return Err("GitHub restore requires an owner/repo source".into());
            }
            let mut argument = format!("github:{repo}");
            if kind == "git-subdir" {
                argument.push_str("//");
                argument.push_str(field(source, "path")?);
            }
            if let Some(reference) = source.get("ref") {
                let reference = reference
                    .as_str()
                    .filter(|reference| !reference.is_empty())
                    .ok_or("Git source has an invalid ref")?;
                if entry.get("ref").and_then(Value::as_str) != Some(reference) {
                    return Err("Git source and registry entry disagree on ref".into());
                }
                argument.push('@');
                argument.push_str(reference);
            } else if entry.get("ref").is_some() {
                return Err("Git source lacks the recorded ref".into());
            }
            Ok(Restore::Github(argument))
        }
        "npm" => {
            let package = field(source, "package")?;
            let version = field(source, "version")?;
            if source.get("registry").is_some() {
                return Err("CLI package sources cannot represent a registry override".into());
            }
            Ok(Restore::Package(format!("package:{package}@{version}")))
        }
        kind => Err(format!("cannot restore recorded source type {kind}")),
    }
}

fn stable_fields(listing: &Listing) -> BTreeMap<&str, Vec<(&str, &Value)>> {
    listing
        .iter()
        .map(|(name, entry)| {
            let fields = ["source", "ref", "sha", "resolvedPath", "targetPath"]
                .into_iter()
                .filter_map(|key| entry.get(key).map(|value| (key, value)))
                .collect();
            (name.as_str(), fields)
        })
        .collect()
}

struct Sandbox {
    scratch: TempDir,
    root: PathBuf,
    quoin: OsString,
}

impl Sandbox {
    fn new() -> Check<Self> {
        if std::env::var_os("QUOIN_INSTALL_ROUNDTRIP").as_deref() != Some(OsStr::new("1")) {
            return Err("set QUOIN_INSTALL_ROUNDTRIP=1 to run the installed Quoin tests".into());
        }
        let scratch = tempfile::tempdir().map_err(|e| e.to_string())?;
        let root = scratch.path().canonicalize().map_err(|e| e.to_string())?;
        for path in ["home", "config", "tmp", "cache"] {
            fs::create_dir(root.join(path)).map_err(|e| e.to_string())?;
        }
        let quoin = std::env::var_os("QUOIN").unwrap_or_else(|| "quoin".into());
        if quoin != "quoin" && !Path::new(&quoin).is_absolute() {
            return Err("QUOIN must name an absolute executable path".into());
        }
        let sandbox = Self {
            scratch,
            root,
            quoin,
        };
        let process = std::env::var_os("QUOIN_PROCESS_MODULE").map_or_else(
            || {
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tools/node_modules/@agent-ix/spec-artifacts-process")
            },
            PathBuf::from,
        );
        let installed_fixture = sandbox.root.join("process-source");
        copy_tree(&process, &installed_fixture)
            .map_err(|e| format!("copy {}: {e}; run make modules", process.display()))?;
        sandbox.install_path(&installed_fixture)?;
        Ok(sandbox)
    }

    fn command(&self, program: impl AsRef<OsStr>) -> Command {
        let mut command = Command::new(program);
        command
            .env_clear()
            .current_dir(&self.root)
            .env("PATH", std::env::var_os("PATH").unwrap_or_default())
            .env("HOME", self.root.join("home"))
            .env("USERPROFILE", self.root.join("home"))
            .env("IX_HOME", self.root.join("config"))
            .env("IX_CONFIG_ROOT", self.root.join("config"))
            .env("XDG_CONFIG_HOME", self.root.join("config"))
            .env("XDG_CACHE_HOME", self.root.join("cache"))
            .env("TMPDIR", self.root.join("tmp"))
            .env("TEMP", self.root.join("tmp"))
            .env("GIT_CONFIG_GLOBAL", self.root.join("gitconfig"))
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_ALLOW_PROTOCOL", "file")
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("HTTPS_PROXY", "http://127.0.0.1:1")
            .env("HTTP_PROXY", "http://127.0.0.1:1")
            .env("ALL_PROXY", "http://127.0.0.1:1");
        command
    }

    fn module(&self, action: &str, argument: Option<&str>) -> Check<Output> {
        self.command(&self.quoin)
            .args(["module", action, "--no-project-config", "--config-root"])
            .arg(self.root.join("config"))
            .args(argument)
            .output()
            .map_err(|e| format!("quoin module {action}: {e}"))
    }

    fn listing(&self) -> Check<Listing> {
        let output = successful(self.module("list", None)?, "list modules")?;
        let value: Value =
            serde_json::from_slice(&output.stdout).map_err(|e| format!("parse listing: {e}"))?;
        let entries = value["plugins"]
            .as_array()
            .ok_or("Quoin listing lacks plugins")?;
        let mut listing = BTreeMap::new();
        for entry in entries {
            let name = field(entry, "name")?;
            if listing.insert(name.to_owned(), entry.clone()).is_some() {
                return Err(format!("duplicate module in Quoin listing: {name}"));
            }
        }
        Ok(listing)
    }

    fn install_path(&self, path: &Path) -> Check<()> {
        let path = self.local_path(path)?;
        let argument = format!("path:{}", path.to_str().ok_or("module path is not UTF-8")?);
        self.install(&argument, "install path source")?;
        Ok(())
    }

    fn install(&self, source: &str, action: &str) -> Check<()> {
        let output = successful(self.module("install", Some(source))?, action)?;
        for stream in [&output.stdout, &output.stderr] {
            let text = String::from_utf8_lossy(stream);
            if text
                .lines()
                .any(|line| line.trim_start().starts_with("[error] semantic."))
            {
                return Err(format!("{action} emitted a semantic error: {text}"));
            }
        }
        Ok(())
    }

    fn local_path(&self, path: &Path) -> Check<PathBuf> {
        let path = path
            .canonicalize()
            .map_err(|e| format!("resolve {}: {e}", path.display()))?;
        if !path.starts_with(&self.root) {
            return Err(format!(
                "module source escaped the scratch directory: {}",
                path.display()
            ));
        }
        Ok(path)
    }

    fn verify_restorable(&self, plan: &Restore) -> Check<()> {
        match plan {
            Restore::PreserveAbsence => Ok(()),
            Restore::Path(path) if path.is_absolute() => {
                if self.local_path(path)? != *path || !path.join("manifest.yaml").is_file() {
                    return Err(format!(
                        "path restore requires the exact scratch module directory: {}",
                        path.display()
                    ));
                }
                Ok(())
            }
            Restore::Github(source)
                if source == &fixture_github_source() && self.root.join("gitconfig").is_file() =>
            {
                Ok(())
            }
            Restore::Package(source) => Err(format!(
                "cannot restore {source} offline at the original resolvedPath"
            )),
            _ => Err(format!(
                "source is outside the authorized scratch fixtures: {plan:?}"
            )),
        }
    }

    fn restore(&self, plan: &Restore, before: &Listing) -> Check<()> {
        match plan {
            Restore::Path(path) => self.install_path(path)?,
            Restore::Github(source) => self.install(source, "restore GitHub source")?,
            Restore::PreserveAbsence => {
                if self.listing()?.contains_key(BUSINESS) {
                    successful(self.module("remove", Some(BUSINESS))?, "restore absence")?;
                }
                if self.target().exists() {
                    return Err("restored absence left the module directory in place".into());
                }
            }
            Restore::Package(source) => return Err(format!("cannot restore {source} offline")),
        }
        let after = self.listing()?;
        if stable_fields(&after) != stable_fields(before) {
            return Err(format!(
                "restore changed stable fields: before={:?}, after={:?}",
                stable_fields(before),
                stable_fields(&after)
            ));
        }
        Ok(())
    }

    fn target(&self) -> PathBuf {
        self.root.join("config/filament/modules").join(BUSINESS)
    }

    fn roundtrip<T>(&self, test: impl FnOnce(&Listing) -> Check<T>) -> Check<T> {
        let before = self.listing()?;
        let plan = restore_source(before.get(BUSINESS))?;
        self.verify_restorable(&plan)?;
        let observed = catch_unwind(AssertUnwindSafe(|| test(&before)));
        match (observed, self.restore(&plan, &before)) {
            (Ok(observed), Ok(())) => observed,
            (Ok(Ok(_)), Err(restore)) => Err(format!("restore failed: {restore}")),
            (Ok(Err(test)), Err(restore)) => Err(format!(
                "roundtrip failed: {test}; restore failed: {restore}"
            )),
            (Err(panic), Ok(())) => resume_unwind(panic),
            (Err(_), Err(restore)) => {
                panic!("restore failed after the roundtrip panicked: {restore}")
            }
        }
    }

    fn stage_business(&self, target: &Path) -> Check<()> {
        copy_tree(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("spec_objects_business"),
            target,
        )
        .map_err(|e| format!("stage Business module: {e}"))
    }

    fn close(self) -> Check<()> {
        self.scratch
            .close()
            .map_err(|e| format!("remove scratch module store: {e}"))
    }
}

fn successful(output: Output, action: &str) -> Check<Output> {
    if !output.status.success() {
        return Err(format!(
            "{action}: {}\n{}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(output)
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), target)?;
        } else {
            return Err(std::io::Error::other(format!(
                "nonregular fixture: {}",
                entry.path().display()
            )));
        }
    }
    Ok(())
}

fn fixture_github_source() -> String {
    format!("github:{GIT_REPO}//{GIT_MODULE}@{GIT_REF}")
}

fn prove_install(sandbox: &Sandbox, shipped: &Path) -> Check<()> {
    sandbox.install_path(shipped)?;
    let listing = sandbox.listing()?;
    let module = listing
        .get(BUSINESS)
        .ok_or("successful install omitted Business")?;
    let expected_path = shipped.to_str().ok_or("fixture path is not UTF-8")?;
    if module["source"] != json!({"type": "path", "path": expected_path})
        || Path::new(field(module, "targetPath")?) != sandbox.target()
    {
        return Err(format!(
            "install did not list the selected path and target: {module}"
        ));
    }
    let authored: Value = serde_yaml_ng::from_str(
        &fs::read_to_string(shipped.join("manifest.yaml")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let derived: Value = serde_json::from_slice(
        &fs::read(sandbox.target().join("semantic/package-manifest.json"))
            .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let authored = authored["semantic"]["exports"]
        .as_array()
        .ok_or("missing authored exports")?;
    let names = authored
        .iter()
        .map(|value| value.as_str().ok_or("invalid authored export name"))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let exports = derived["exports"]
        .as_array()
        .ok_or("missing derived exports")?;
    let derived_names = exports
        .iter()
        .map(|export| field(export, "name"))
        .collect::<Check<BTreeSet<_>>>()?;
    if derived["package"]["identity"] != "agent-ix/spec-objects-business"
        || names.len() != authored.len()
        || derived_names.len() != exports.len()
        || names != derived_names
    {
        return Err(format!(
            "derived package identity or exports differ: {derived}"
        ));
    }
    Ok(())
}

fn seed_github(sandbox: &Sandbox) -> Check<String> {
    let git = sandbox.root.join("local-git");
    let module = git.join(GIT_MODULE);
    sandbox.stage_business(&module)?;
    fs::write(module.join("prior-source.txt"), b"local Git fixture").map_err(|e| e.to_string())?;
    let git_command = |args: &[&str]| {
        sandbox
            .command("git")
            .current_dir(&git)
            .args(args)
            .output()
            .map_err(|e| e.to_string())
            .and_then(|output| successful(output, "prepare local Git fixture"))
    };
    git_command(&["init", "--initial-branch=main"])?;
    git_command(&["add", "--", GIT_MODULE])?;
    git_command(&[
        "-c",
        "user.name=Roundtrip fixture",
        "-c",
        "user.email=fixture@example.invalid",
        "commit",
        "-m",
        "Fixture module",
    ])?;
    git_command(&["tag", GIT_REF])?;
    let revision = git_command(&["rev-parse", "HEAD"])?;
    let config = sandbox.root.join("gitconfig");
    let config = config
        .to_str()
        .ok_or("fixture Git config path is not UTF-8")?;
    let redirect = format!("url.file://{}.insteadOf", git.display());
    let repo = format!("https://github.com/{GIT_REPO}.git");
    git_command(&["config", "--file", config, &redirect, &repo])?;
    git_command(&["config", "--file", config, "protocol.allow", "never"])?;
    git_command(&["config", "--file", config, "protocol.file.allow", "always"])?;
    sandbox.install(&fixture_github_source(), "seed local GitHub source")?;
    Ok(String::from_utf8_lossy(&revision.stdout).trim().into())
}

#[trace("IT-002-SC-05")]
#[test]
fn rebuilds_exact_source_arguments_and_compares_stable_listing_fields() {
    assert_eq!(restore_source(None).unwrap(), Restore::PreserveAbsence);
    for (entry, expected) in [
        (
            json!({"source":{"type":"path","path":"/fixture with spaces"}}),
            Restore::Path("/fixture with spaces".into()),
        ),
        (
            json!({"source":{"type":"github","repo":"example-org/business","ref":"v1"},"ref":"v1"}),
            Restore::Github("github:example-org/business@v1".into()),
        ),
        (
            json!({"source":{"type":"git-subdir","url":"example-org/business","path":"module","ref":"v1"},"ref":"v1"}),
            Restore::Github("github:example-org/business//module@v1".into()),
        ),
        (
            json!({"source":{"type":"npm","package":"@example/business","version":"1.2.3"}}),
            Restore::Package("package:@example/business@1.2.3".into()),
        ),
    ] {
        assert_eq!(restore_source(Some(&entry)).unwrap(), expected);
    }
    for entry in [
        json!({"source":{"type":"npm","package":"@example/business"}}),
        json!({"source":{"type":"npm","package":"@example/business","version":"1.2.3","registry":"elsewhere"}}),
        json!({"source":{"type":"github","repo":"example-org/business","ref":"v1"},"ref":"v2"}),
        json!({"source":{"type":"unknown"}}),
    ] {
        assert!(restore_source(Some(&entry)).is_err(), "accepted {entry}");
    }

    let before = Listing::from([(
        BUSINESS.into(),
        json!({"source":{"type":"github"},"ref":"v1","sha":"commit","resolvedPath":"resolved","targetPath":"target","installedAt":"then"}),
    )]);
    let mut after = before.clone();
    after.get_mut(BUSINESS).unwrap()["installedAt"] = json!("now");
    assert_eq!(stable_fields(&before), stable_fields(&after));
    for field in ["source", "ref", "sha", "resolvedPath", "targetPath"] {
        let mut changed = after.clone();
        changed.get_mut(BUSINESS).unwrap()[field] = json!("different");
        assert_ne!(
            stable_fields(&before),
            stable_fields(&changed),
            "ignored {field}"
        );
    }
}

#[trace(
    "TC-027",
    "TC-070",
    "FR-003-AC-5",
    "IT-002-SC-01",
    "IT-002-SC-02",
    "IT-002-SC-03",
    "IT-002-SC-04",
    "IT-002-SC-05"
)]
#[test]
#[ignore = "requires QUOIN_INSTALL_ROUNDTRIP=1, Quoin, and the pinned Process test module"]
fn installs_and_restores_path_git_subdirectory_and_absence() -> Check<()> {
    for prior in ["path", "git-subdir", "absent"] {
        let sandbox = Sandbox::new()?;
        let shipped = sandbox.root.join("spec_objects_business");
        sandbox.stage_business(&shipped)?;
        let mut expected_sha = None;
        match prior {
            "path" => {
                let source = sandbox.root.join("prior with spaces");
                sandbox.stage_business(&source)?;
                fs::write(source.join("prior-source.txt"), b"local path fixture")
                    .map_err(|e| e.to_string())?;
                sandbox.install_path(&source)?;
            }
            "git-subdir" => expected_sha = Some(seed_github(&sandbox)?),
            "absent" => {}
            _ => unreachable!(),
        }
        sandbox.roundtrip(|before| {
            if let Some(sha) = &expected_sha {
                let entry = before.get(BUSINESS).ok_or("missing Git prior entry")?;
                if entry["ref"] != GIT_REF
                    || !Path::new(field(entry, "resolvedPath")?)
                        .components()
                        .any(|part| part.as_os_str() == sha.as_str())
                {
                    return Err(format!(
                        "Git listing did not retain its ref and resolved commit: {entry}"
                    ));
                }
            }
            if before.get(BUSINESS).map(|entry| &entry["source"]["type"])
                != (prior != "absent").then_some(&json!(prior))
            {
                return Err(format!("before listing did not capture the {prior} state"));
            }
            prove_install(&sandbox, &shipped)?;
            if sandbox.target().join("prior-source.txt").exists() {
                return Err("successful install still serves the prior module contents".into());
            }
            Ok(())
        })?;
        if prior != "absent" {
            let marker = fs::read_to_string(sandbox.target().join("prior-source.txt"))
                .map_err(|e| e.to_string())?;
            let expected = if prior == "path" {
                "local path fixture"
            } else {
                "local Git fixture"
            };
            if marker != expected {
                return Err(format!("restore did not rematerialize the {prior} module"));
            }
        }
        sandbox.close()?;
    }
    Ok(())
}

#[trace("IT-002-SC-05", "IT-002-SC-06")]
#[test]
#[ignore = "requires QUOIN_INSTALL_ROUNDTRIP=1, Quoin, and the pinned Process test module"]
fn restores_after_a_rejected_install_and_fails_on_a_rejected_restore() -> Check<()> {
    let sandbox = Sandbox::new()?;
    let prior = sandbox.root.join("prior");
    let invalid = sandbox.root.join("invalid-module");
    let valid = sandbox.root.join("valid-module");
    for source in [&prior, &invalid, &valid] {
        sandbox.stage_business(source)?;
    }
    fs::write(prior.join("prior-source.txt"), b"prior bytes").map_err(|e| e.to_string())?;
    fs::write(invalid.join("schemas/Domain.json"), b"{}").map_err(|e| e.to_string())?;
    sandbox.install_path(&prior)?;
    let rejected = sandbox
        .roundtrip(|_| {
            let failure = sandbox
                .install_path(&invalid)
                .expect_err("damaged schema must reject");
            if !failure.contains("semantic.data-schema-not-schema") {
                return Err(format!("unexpected install refusal: {failure}"));
            }
            // Model partial materialization even when Quoin has already rolled back its own install.
            fs::write(sandbox.target().join("prior-source.txt"), b"partial output")
                .map_err(|e| e.to_string())?;
            Err::<(), _>(failure)
        })
        .expect_err("a rejected test install remains a failure after restoration");
    assert!(
        rejected.contains("semantic.data-schema-not-schema")
            && !rejected.contains("restore failed"),
        "{rejected}"
    );
    assert_eq!(
        fs::read(sandbox.target().join("prior-source.txt")).map_err(|e| e.to_string())?,
        b"prior bytes"
    );

    let rejected_restore = sandbox
        .roundtrip(|_| {
            prove_install(&sandbox, &valid)?;
            fs::write(prior.join("schemas/Domain.json"), b"{}").map_err(|e| e.to_string())
        })
        .expect_err("nonzero restore status must fail the roundtrip");
    assert!(
        rejected_restore.starts_with("restore failed:")
            && rejected_restore.contains("semantic.data-schema-not-schema"),
        "{rejected_restore}"
    );
    sandbox.close()
}

#[trace("IT-002-SC-01", "IT-002-SC-05")]
#[test]
#[ignore = "requires QUOIN_INSTALL_ROUNDTRIP=1, Quoin, and the pinned Process test module"]
fn refuses_unrestorable_package_records_before_installation() -> Check<()> {
    let sandbox = Sandbox::new()?;
    let prior = sandbox.root.join("prior");
    sandbox.stage_business(&prior)?;
    sandbox.install_path(&prior)?;
    let registry_path = sandbox.root.join("config/filament/registry.json");
    let mut fixture: Value =
        serde_json::from_slice(&fs::read(&registry_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    for (source, expected) in [
        (
            json!({"type":"npm","package":"@example/business"}),
            "requires a nonempty version",
        ),
        (
            json!({"type":"npm","package":"@example/business","version":"1.2.3"}),
            "cannot restore package:@example/business@1.2.3 offline",
        ),
    ] {
        let entry = fixture["plugins"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .find(|entry| entry["name"] == BUSINESS)
            .unwrap();
        entry["source"] = source;
        let bytes = serde_json::to_vec(&fixture).map_err(|e| e.to_string())?;
        fs::write(&registry_path, &bytes).map_err(|e| e.to_string())?;
        let error = sandbox
            .roundtrip(|_| -> Check<()> { panic!("unrestorable source entered the install step") })
            .expect_err("unrestorable package record");
        assert!(error.contains(expected), "{error}");
        assert_eq!(fs::read(&registry_path).map_err(|e| e.to_string())?, bytes);
    }
    sandbox.close()
}
