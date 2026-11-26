use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{Context, Result, ensure};
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use url::Url;

use crate::locale::Locale;

const TEMPLATE: &str = include_str!("../../review/assets/review.html");
const LOCALES: &str = include_str!("../../review/assets/review-locales.json");
const GENERATOR: &str = "<meta name=\"generator\" content=\"jdeslop\">";
static ID: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A[A-Za-z0-9][A-Za-z0-9_.:-]*\z").unwrap());
static PROPERTY: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\A(?:--[A-Za-z0-9_-]+|[a-z][a-z-]*)\z").unwrap());

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    pub review_id: String,
    title: String,
    context: String,
    surfaces: Vec<Surface>,
    pub fixes: Vec<Fix>,
    #[serde(skip)]
    pub inputs: HashSet<PathBuf>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Surface {
    id: String,
    title: String,
    baseline: String,
    checks: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    live_url: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fix {
    pub id: String,
    pub revision: u64,
    pub title: String,
    finding: String,
    check_ids: Vec<String>,
    // Indexes used by the queue. The browser receives the IDs instead.
    #[serde(skip)]
    pub dependencies: Vec<usize>,
    requires: Vec<String>,
    changes_by_surface: BTreeMap<String, Value>,
    pub fingerprint: String,
    #[serde(skip)]
    pub plan: Vec<Edit>,
}

#[derive(Serialize)]
pub struct Edit {
    pub path: String,
    pub before: String,
    pub after: String,
}

pub fn json_file(path: &Path) -> Result<Value> {
    let source = fs::read_to_string(path).with_context(|| path.display().to_string())?;
    serde_json::from_str(source.trim_start_matches('\u{feff}'))
        .with_context(|| path.display().to_string())
}

fn text<'a>(value: &'a Value, key: &str, locale: &Locale) -> Result<&'a str> {
    value[key]
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .with_context(|| locale.format("Missing or empty {0}.", &[&key]))
}

fn id<'a>(value: &'a Value, key: &str, locale: &Locale) -> Result<&'a str> {
    let value = text(value, key, locale)?;
    ensure!(
        ID.is_match(value),
        "{}",
        locale.format("Invalid {0}: {1}.", &[&key, &value])
    );
    Ok(value)
}

fn records<'a>(value: &'a Value, label: &str, locale: &Locale) -> Result<&'a [Value]> {
    value
        .as_array()
        .filter(|items| items.iter().all(Value::is_object))
        .map(Vec::as_slice)
        .with_context(|| locale.format("{0} must be an array of objects.", &[&label]))
}

fn references(
    value: &Value,
    allowed: impl Fn(&str) -> bool,
    label: &str,
    locale: &Locale,
) -> Result<Vec<String>> {
    let ids = value
        .as_array()
        .filter(|items| items.iter().all(Value::is_string))
        .with_context(|| locale.format("{0} must be an array of IDs.", &[&label]))?;
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for item in ids {
        let id = item.as_str().unwrap();
        ensure!(
            seen.insert(id) && allowed(id),
            "{}",
            locale.format("{0} contains duplicate or unknown IDs.", &[&label])
        );
        result.push(id.to_owned());
    }
    Ok(result)
}

fn asset(directory: &Path, name: &str, locale: &Locale) -> Result<PathBuf> {
    let path = directory
        .join(name)
        .canonicalize()
        .with_context(|| name.to_owned())?;
    ensure!(
        path.starts_with(directory),
        "{}",
        locale.format("Input must be inside the review folder: {0}.", &[&name])
    );
    Ok(path)
}

fn select_checks(ledger: &Value, name: &str, locale: &Locale) -> Result<Vec<Value>> {
    ensure!(
        ledger.is_object(),
        "{}",
        locale.t("The ledger must be an object.")
    );
    let label = locale.t("Ledger surfaces");
    let mut matches = records(&ledger["surfaces"], label, locale)?
        .iter()
        .filter(|surface| surface["name"] == name);
    let selected = matches
        .next()
        .filter(|_| matches.next().is_none())
        .with_context(|| locale.format("Expected one ledger surface named {0}.", &[&name]))?;
    let mut seen = HashSet::new();
    let mut checks = Vec::new();
    for item in records(&selected["checks"], locale.t("Ledger checks"), locale)? {
        let key = id(item, "id", locale)?;
        let status = text(item, "status", locale)?;
        ensure!(
            seen.insert(key)
                && matches!(
                    status,
                    "pass" | "finding" | "exempt" | "n/a" | "blocked" | "pending"
                ),
            "{}",
            locale.format("Invalid or duplicate check {0}.", &[&key])
        );
        let evidence = if status == "pending" {
            item["evidence"].as_str().unwrap_or("")
        } else {
            text(item, "evidence", locale)?
        };
        let mut check = json!({"id": key, "status": status, "evidence": evidence});
        if item.get("gap").is_some() {
            ensure!(
                status == "finding",
                "{}",
                locale.format("Only a finding can carry a separate gap: {0}.", &[&key])
            );
            check["gap"] = json!(text(item, "gap", locale)?);
        }
        checks.push(check);
    }
    ensure!(
        !checks.is_empty(),
        "{}",
        locale.format("Surface {0} has no audit checks.", &[&name])
    );
    Ok(checks)
}

fn validate_change(change: &Value, locale: &Locale) -> Result<()> {
    let operation = text(change, "op", locale)?;
    text(change, "target", locale)?;
    match operation {
        "style" => {
            let properties = change["properties"]
                .as_object()
                .filter(|props| !props.is_empty())
                .context(locale.t("A style operation needs properties."))?;
            for (key, value) in properties {
                ensure!(
                    PROPERTY.is_match(key),
                    "{}",
                    locale.format("Invalid CSS property: {0}.", &[key])
                );
                ensure!(
                    value.is_null() || value.as_str().is_some_and(|s| !s.trim().is_empty()),
                    "{}",
                    locale.format("{0} requires a CSS value or null.", &[key])
                );
            }
        }
        "text" => ensure!(
            change["value"].is_string(),
            "{}",
            locale.t("A text operation needs a string value.")
        ),
        "move" => {
            text(change, "anchor", locale)?;
            ensure!(
                matches!(
                    change["position"].as_str(),
                    Some("before" | "after" | "append")
                ),
                "{}",
                locale.t("A move operation needs before, after or append.")
            );
        }
        "remove" => {}
        _ => anyhow::bail!(
            "{}",
            locale.format("Unknown operation: {0}.", &[&operation])
        ),
    }
    Ok(())
}

pub struct Audit<'a> {
    pub path: &'a Path,
    pub ledger: &'a Value,
    pub review_id: &'a str,
}

impl Review {
    pub fn compile(path: &Path, audit: Option<Audit<'_>>, locale: &Locale) -> Result<Self> {
        let path = path
            .canonicalize()
            .with_context(|| path.display().to_string())?;
        let directory = path
            .parent()
            .context(locale.t("Choose a review manifest file."))?;
        let manifest = json_file(&path)?;
        ensure!(
            manifest.is_object(),
            "{}",
            locale.t("The review manifest must be an object.")
        );
        let review_id = id(&manifest, "reviewId", locale)?.to_owned();
        let ledger_path = asset(directory, text(&manifest, "ledger", locale)?, locale)?;
        let standalone;
        let ledger = match audit {
            Some(ref audit) => {
                ensure!(
                    review_id == audit.review_id,
                    "{}",
                    locale.t("Review ID must match run.json.")
                );
                ensure!(
                    ledger_path == audit.path,
                    "{}",
                    locale.t("Review ledger must be this run's coverage.json.")
                );
                audit.ledger
            }
            None => {
                standalone = json_file(&ledger_path)?;
                &standalone
            }
        };
        let mut inputs = HashSet::from([path.clone(), ledger_path]);
        let fallback;
        let specs = if let Some(surfaces) = manifest.get("surfaces") {
            records(surfaces, locale.t("Surfaces"), locale)?
        } else {
            let mut surface = json!({
                "id": "default", "title": text(&manifest, "surface", locale)?,
                "surface": manifest["surface"], "baseline": manifest["baseline"]
            });
            if let Some(url) = manifest.get("liveUrl") {
                surface["liveUrl"] = url.clone();
            }
            fallback = [surface];
            &fallback
        };
        ensure!(
            !specs.is_empty(),
            "{}",
            locale.t("The review requires at least one surface.")
        );
        if audit.is_some() {
            let provided = specs
                .iter()
                .map(|spec| text(spec, "surface", locale))
                .collect::<Result<HashSet<_>>>()?;
            let expected: HashSet<_> = ledger["surfaces"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|surface| surface["name"].as_str())
                .collect();
            ensure!(
                provided == expected,
                "{}",
                locale.t("Include a baseline for every audited surface in review.json.")
            );
        }
        let mut surfaces = Vec::<Surface>::new();
        for spec in specs {
            let key = id(spec, "id", locale)?;
            ensure!(
                !surfaces.iter().any(|surface| surface.id == key),
                "{}",
                locale.format("Duplicate surface ID: {0}.", &[&key])
            );
            let baseline_path = asset(directory, text(spec, "baseline", locale)?, locale)?;
            let baseline = fs::read_to_string(&baseline_path)?;
            let baseline = baseline.trim_start_matches('\u{feff}');
            ensure!(
                !baseline.trim().is_empty(),
                "{}",
                locale.format("The baseline HTML for {0} is empty.", &[&key])
            );
            inputs.insert(baseline_path);
            let live_url = if spec.get("liveUrl").is_some() {
                let href = text(spec, "liveUrl", locale)?;
                ensure!(
                    Url::parse(href).is_ok_and(|url| matches!(url.scheme(), "http" | "https")
                        && url.has_host()
                        && url.username().is_empty()
                        && url.password().is_none()),
                    "{}",
                    locale.format(
                        "{0} liveUrl must be an HTTP(S) URL without credentials.",
                        &[&key]
                    )
                );
                Some(href.to_owned())
            } else {
                None
            };
            surfaces.push(Surface {
                id: key.to_owned(),
                title: text(spec, "title", locale)?.to_owned(),
                baseline: baseline.to_owned(),
                checks: select_checks(ledger, text(spec, "surface", locale)?, locale)?,
                live_url,
            });
        }
        let mut fixes = Vec::<Fix>::new();
        for fix in records(&manifest["fixes"], locale.t("Fixes"), locale)? {
            fixes.push(compile_fix(fix, &surfaces, &fixes, locale)?);
        }
        Ok(Self {
            review_id,
            title: text(&manifest, "title", locale)?.to_owned(),
            context: text(&manifest, "context", locale)?.to_owned(),
            surfaces,
            fixes,
            inputs,
        })
    }

    pub fn has_plans(&self) -> bool {
        self.fixes.iter().any(|fix| !fix.plan.is_empty())
    }

    pub fn surface_count(&self) -> usize {
        self.surfaces.len()
    }

    pub fn render(&self, locale: &Locale, theme: &str, token: Option<&str>) -> Result<String> {
        let mut payload = serde_json::to_value(self)?;
        let mut template = TEMPLATE
            .replace("__DEFAULT_LANG__", &locale.0)
            .replace("__DEFAULT_THEME__", theme)
            .replace("__REVIEW_LOCALES__", &LOCALES.replace('<', "\\u003c"));
        if let Some(token) = token {
            payload["sourceQueue"] = json!({
                "token": token,
                "available": self.fixes.iter().filter(|fix| !fix.plan.is_empty()).map(|fix| &fix.id).collect::<Vec<_>>(),
            });
            template = template.replacen(
                "default-src 'none'; script-src",
                "default-src 'none'; connect-src 'self'; script-src",
                1,
            );
        }
        Ok(template.replacen(
            "__REVIEW_PAYLOAD__",
            &serde_json::to_string(&payload)?.replace('<', "\\u003c"),
            1,
        ))
    }

    pub fn write(&self, output: &Path, locale: &Locale, theme: &str) -> Result<usize> {
        ensure!(
            !self.inputs.contains(output),
            "{}",
            locale.t("The output must be separate from the review inputs.")
        );
        let previous = if output.try_exists()? {
            let contents = fs::read_to_string(output)?;
            ensure!(
                contents.contains(GENERATOR),
                "{}",
                locale.t("Refusing to replace a file that was not generated by this builder.")
            );
            Some(contents)
        } else {
            None
        };
        let mut staged =
            tempfile::NamedTempFile::new_in(output.parent().expect("absolute output"))?;
        staged.write_all(self.render(locale, theme, None)?.as_bytes())?;
        if let Some(previous) = previous {
            ensure!(
                fs::read_to_string(output)? == previous,
                "{}",
                locale.t("The output changed while building the review.")
            );
            staged.persist(output)?;
        } else {
            staged.persist_noclobber(output)?;
        }
        Ok(self
            .surfaces
            .iter()
            .map(|surface| surface.checks.len())
            .sum())
    }
}

fn compile_fix(
    value: &Value,
    surfaces: &[Surface],
    previous: &[Fix],
    locale: &Locale,
) -> Result<Fix> {
    let key = id(value, "id", locale)?;
    ensure!(
        !previous.iter().any(|fix| fix.id == key),
        "{}",
        locale.format("Duplicate correction ID: {0}.", &[&key])
    );
    let revision = value["revision"]
        .as_u64()
        .filter(|r| *r > 0)
        .with_context(|| locale.format("{0} needs a positive revision.", &[&key]))?;
    let empty = json!([]);
    let requires = references(
        value.get("requires").unwrap_or(&empty),
        |id| previous.iter().any(|fix| fix.id == id),
        &format!("{key} requires"),
        locale,
    )?;
    let dependencies: Vec<_> = requires
        .iter()
        .map(|id| previous.iter().position(|fix| fix.id == *id).unwrap())
        .collect();
    ensure!(
        value.get("changesBySurface").is_none() || value.get("changes").is_none(),
        "{}",
        locale.format("{0} must use either changes or changesBySurface.", &[&key])
    );
    let fallback;
    let changes = if value["changesBySurface"].is_null() && surfaces.len() == 1 {
        fallback = json!({ (&surfaces[0].id): value["changes"] });
        &fallback
    } else {
        &value["changesBySurface"]
    };
    let changes = changes
        .as_object()
        .filter(|changes| {
            !changes.is_empty()
                && changes
                    .keys()
                    .all(|id| surfaces.iter().any(|surface| surface.id == *id))
        })
        .with_context(|| locale.format("{0} requires changes for known surfaces.", &[&key]))?;
    let mut evidence = Vec::new();
    let mut baseline_digests = BTreeMap::new();
    for surface in surfaces
        .iter()
        .filter(|surface| changes.contains_key(&surface.id))
    {
        let label = format!("{key} changes for {}", surface.id);
        let operations = records(&changes[&surface.id], &label, locale)?;
        ensure!(
            !operations.is_empty(),
            "{}",
            locale.format("{0} has no visual changes on {1}.", &[&key, &surface.id])
        );
        for change in operations {
            validate_change(change, locale)?;
        }
        evidence.extend(
            surface
                .checks
                .iter()
                .filter(|check| check["status"] == "finding"),
        );
        baseline_digests.insert(
            &surface.id,
            format!("{:x}", Sha256::digest(&surface.baseline)),
        );
    }
    let check_ids = references(
        &value["checkIds"],
        |id| evidence.iter().any(|check| check["id"] == id),
        &format!("{key} checkIds"),
        locale,
    )?;
    ensure!(
        !check_ids.is_empty(),
        "{}",
        locale.format("{0} must link to a finding.", &[&key])
    );

    let mut plan = Vec::new();
    for edit in records(
        value.get("implementation").unwrap_or(&empty),
        &format!("{key} implementation"),
        locale,
    )? {
        let path = text(edit, "path", locale)?;
        let before = text(edit, "before", locale)?;
        let after = edit["after"]
            .as_str()
            .filter(|after| *after != before)
            .with_context(|| {
                locale.format("{0} source edit needs a different after string.", &[&key])
            })?;
        plan.push(Edit {
            path: path.to_owned(),
            before: before.to_owned(),
            after: after.to_owned(),
        });
    }
    let mut fix = Fix {
        id: key.to_owned(),
        revision,
        title: text(value, "title", locale)?.to_owned(),
        finding: text(value, "finding", locale)?.to_owned(),
        check_ids,
        requires,
        dependencies,
        changes_by_surface: changes
            .iter()
            .map(|(id, change)| (id.clone(), change.clone()))
            .collect(),
        fingerprint: String::new(),
        plan,
    };
    let linked: Vec<_> = evidence
        .into_iter()
        .filter(|check| fix.check_ids.iter().any(|id| check["id"] == *id))
        .collect();
    let prerequisites: Vec<_> = fix
        .dependencies
        .iter()
        .map(|i| &previous[*i].fingerprint)
        .collect();
    let identity = serde_json::to_vec(&(&fix, baseline_digests, linked, prerequisites, &fix.plan))?;
    fix.fingerprint = format!("{:x}", Sha256::digest(identity));
    Ok(fix)
}
