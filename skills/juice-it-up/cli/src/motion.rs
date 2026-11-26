use super::*;
use uuid::Uuid;

pub(super) const ASSET: &str = include_str!("../../assets/motion-library.mjs");
pub(super) const LAB_LOCALE: &str = include_str!("../../assets/lab-locale.mjs");
static CATALOG: LazyLock<V> = LazyLock::new(|| {
    let (_, block) = ASSET.split_once("/* catalog:start */").unwrap();
    let (block, _) = block.split_once("/* catalog:end */").unwrap();
    serde_json::from_str(block).expect("shared motion catalog is valid JSON")
});
static MESSAGES: LazyLock<V> = LazyLock::new(|| {
    serde_json::from_str(
        LAB_LOCALE
            .trim()
            .strip_prefix("export const locales = ")
            .unwrap()
            .trim_end_matches(';'),
    )
    .expect("shared Lab locales are valid JSON")
});
static SOURCE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\d+-[0-9a-f]{6}\.json$").unwrap());
static HEX_COLOR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^#[0-9a-f]{6}$").unwrap());

pub(super) fn lab_text(lang: &str, key: &str) -> Option<&'static str> {
    MESSAGES[lang]["messages"][key].as_str()
}
fn recipe(key: &str) -> Option<&'static V> {
    let (id, version) = key.split_once('@')?;
    let version = version.parse::<u64>().ok()?;
    if key != format!("{id}@{version}") {
        return None;
    }
    arr(&CATALOG["recipes"])
        .iter()
        .find(|r| r["id"] == id && r["version"] == version)
}
pub(super) fn list(a: &Args) -> Result<u8> {
    let catalog = if a.has("catalog") {
        &*CATALOG
    } else {
        &CATALOG["recipes"]
    };
    println!("{}", serde_json::to_string_pretty(catalog)?);
    Ok(0)
}
fn choice(list: &V, value: &V) -> bool {
    value.as_str().is_some_and(|key| list.get(key).is_some())
}
fn in_range(value: &V, low: i64, high: i64) -> bool {
    value
        .as_f64()
        .is_some_and(|n| n.fract() == 0.0 && n >= low as f64 && n <= high as f64)
}
fn hex_color(value: &V) -> bool {
    value.as_str().is_some_and(|s| HEX_COLOR.is_match(s))
}
const COLOR: &str = "Use a six-digit hex color or leave it unset to inherit the element color.";
fn validate_motion(m: &V, l: &Locale) -> Result<()> {
    let t = |message: &str| anyhow!(l.text(message));
    let id = st(&m["recipe"]);
    let r = recipe(id).ok_or_else(|| t("Choose a known, versioned motion recipe."))?;
    let selector = st(&m["selector"]);
    if selector.trim().is_empty() || selector.encode_utf16().count() > 512 {
        return Err(t(
            "Provide a CSS selector for exactly one preview element (up to 512 characters).",
        ));
    }
    if !in_range(&m["duration"], 80, 300) {
        return Err(t("Use a duration between 80 and 300 ms."));
    }
    if let Some(source) = m.get("variationOf")
        && !SOURCE.is_match(st(source))
    {
        return Err(t("Provide a valid source suggestion ID."));
    }
    if let Some(trigger) = m.get("trigger")
        && !choice(&CATALOG["triggers"], trigger)
    {
        return Err(t("Choose a known trigger."));
    }
    if id == "reference-pattern@1" {
        if !choice(&CATALOG["motionReferences"], &m["reference"]) {
            return Err(t("Choose a reference pattern."));
        }
    } else if m.get("reference").is_some() {
        return Err(t(
            "Reference patterns require the Reference patterns recipe.",
        ));
    }
    let preset = m.get("preset");
    let options = m.get("options");
    if truth(&r["particles"]) {
        let presets = &CATALOG["particlePresets"];
        if let Some(value) = preset
            && !choice(presets, value)
        {
            return Err(t("Choose a known particle preset."));
        }
        if let Some(options) = options {
            let error =
                "Use only shape, trajectory, count, distance and color as particle options.";
            let options = options.as_object().ok_or_else(|| t(error))?;
            if options.keys().any(|k| {
                !["shape", "trajectory", "count", "distance", "color"].contains(&k.as_str())
            }) {
                return Err(t(error));
            }
            let fallback = &presets[preset.and_then(V::as_str).unwrap_or("soft-sparks")];
            let value = |k: &str| options.get(k).unwrap_or(&fallback[k]);
            if !choice(&CATALOG["particleShapes"], value("shape"))
                || !choice(&CATALOG["particleTrajectories"], value("trajectory"))
            {
                return Err(t("Choose a known particle shape and trajectory."));
            }
            if !in_range(value("count"), 3, 16) || !in_range(value("distance"), 8, 48) {
                return Err(t("Use 3–16 particles and a spread of 8–48 px."));
            }
            if let Some(color) = options.get("color")
                && !hex_color(color)
            {
                return Err(t(COLOR));
            }
        }
    } else if let Some(controls) = r["controls"].as_object() {
        if let Some(value) = preset
            && !choice(&r["presets"], value)
        {
            return Err(t("Choose a known preset for this effect."));
        }
        if let Some(options) = options {
            for (key, value) in options
                .as_object()
                .ok_or_else(|| t("Provide an object with effect options."))?
            {
                let c = controls
                    .get(key)
                    .ok_or_else(|| anyhow!(l.format("Unknown effect option: {0}.", &[key])))?;
                let label = l.text(st(&c["label"]));
                if !c["choices"].is_null() && !choice(&c["choices"], value) {
                    return Err(anyhow!(
                        l.format("Choose a known value for {0}.", &[&label])
                    ));
                }
                if let (Some(min), Some(max)) = (c["min"].as_i64(), c["max"].as_i64())
                    && !in_range(value, min, max)
                {
                    return Err(anyhow!(l.format(
                        "{0} must be a whole number between {1} and {2}.",
                        &[&label, &min.to_string(), &max.to_string()]
                    )));
                }
                if key == "color" && !hex_color(value) {
                    return Err(t(COLOR));
                }
            }
        }
    } else if preset.is_some() || options.is_some() {
        return Err(t("Choose a recipe that supports configurable settings."));
    }
    Ok(())
}
pub(super) fn validate_event(event: &V, s: &State, l: &Locale) -> Result<Reference> {
    if !event.is_object() {
        return Err(anyhow!(l.text("event is not an object")));
    }
    let kind = st(&event["type"]);
    if !matches!(
        kind,
        "comment" | "prefer" | "reject" | "defer" | "adjust" | "motion-suggestion"
    ) {
        return Err(anyhow!(l.format(
            r#"invalid type "{0}""#,
            &[event["type"].as_str().unwrap_or("undefined")]
        )));
    }
    let rf = st(&event["ref"]);
    if !rf.contains('/') && numeric_id(rf, "O-").is_some() {
        return Err(anyhow!(l.text("Provide an exact revision.")));
    }
    let target = Reference::parse(s, rf, true, l)?;
    if matches!(kind, "comment" | "adjust") && st(&event["text"]).trim().is_empty() {
        return Err(anyhow!(l.text("empty comment")));
    }
    if kind == "motion-suggestion" {
        let m = &event["motion"];
        validate_motion(m, l)?;
        let preview = &target.rev(s)["preview"];
        if !st(&preview["path"])
            .replace('\\', "/")
            .starts_with("previews/")
            || !truth(&preview["hash"])
        {
            return Err(anyhow!(
                l.text("Motion suggestions require a recorded local mock.")
            ));
        }
        if m["previewHash"] != preview["hash"] {
            return Err(anyhow!(l.text(
                "The recorded preview changed. Refresh and check the target again."
            )));
        }
        if !event["text"]
            .as_str()
            .is_some_and(|s| s.encode_utf16().count() <= 2000)
        {
            return Err(anyhow!(
                l.text("Keep the optional note under 2000 characters.")
            ));
        }
        if m["trigger"] == "custom" && st(&event["text"]).trim().is_empty() {
            return Err(anyhow!(
                l.text("Describe the custom trigger in the variation request.")
            ));
        }
    }
    Ok(target)
}
pub(super) fn queue(dir: &Path, mut event: V) -> Result<String> {
    event["ts"] = json!(now());
    let name = format!(
        "{}-{}.json",
        Utc::now().timestamp_millis(),
        &Uuid::new_v4().simple().to_string()[..6]
    );
    write(dir.join("events/inbox").join(&name), &event)?;
    Ok(name)
}
pub(super) fn inbox(dir: &Path) -> Result<Vec<String>> {
    let mut files = vec![];
    for file in fs::read_dir(dir.join("events/inbox"))? {
        let file = file?;
        if file.file_type()?.is_file()
            && let Some(name) = file.file_name().to_str()
            && name.ends_with(".json")
        {
            files.push(name.to_string());
        }
    }
    files.sort();
    Ok(files)
}
pub(super) fn pending(dir: &Path, s: &State, l: &Locale) -> Result<Vec<V>> {
    let mut suggestions = vec![];
    for file in inbox(dir)? {
        if let Ok(mut event) = read(dir.join("events/inbox").join(&file))
            && event["type"] == "motion-suggestion"
            && validate_event(&event, s, l).is_ok()
        {
            event["source"] = json!(file);
            suggestions.push(event);
        }
    }
    Ok(suggestions)
}
fn stage(a: &Args, dir: &Path, s: &State) -> Result<()> {
    let l = &a.locale;
    let reference = a.pos(1);
    let target = Reference::parse(s, reference, true, l)?;
    let id = a.opt("recipe").unwrap_or_default();
    let duration = if a.has("duration") {
        a.opt("duration")
            .and_then(|n| n.parse::<f64>().ok())
            .map(|n| json!(n))
            .unwrap_or(V::Null)
    } else {
        recipe(&id)
            .map(|r| r["duration"].clone())
            .unwrap_or(V::Null)
    };
    let mut binding = json!({"recipe":id,"selector":a.opt("selector"),"duration":duration,"previewHash":target.rev(s)["preview"]["hash"]});
    for (option, field) in [
        ("trigger", "trigger"),
        ("preset", "preset"),
        ("reference", "reference"),
        ("variation-of", "variationOf"),
    ] {
        if let Some(value) = a.opt(option) {
            binding[field] = json!(value);
        }
    }
    if a.has("options") {
        binding["options"] = a
            .opt("options")
            .and_then(|s| serde_json::from_str(&s).ok())
            .ok_or_else(|| anyhow!(l.text("Provide a JSON object for --options.")))?;
    }
    let event = json!({"type":"motion-suggestion","ref":reference,"text":a.opt("note").unwrap_or_default(),"motion":binding});
    validate_event(&event, s, l)?;
    let file = queue(dir, event)?;
    println!(
        "{}",
        l.format(
            "Queued {0} on {1} ({2}). Refresh the Lab to review.",
            &[&id, reference, &file]
        )
    );
    Ok(())
}
fn ingest(a: &Args, dir: &Path, s: &mut State) -> Result<()> {
    let l = &a.locale;
    let files = inbox(dir)?;
    if files.is_empty() {
        println!("NO_EVENTS");
        return Ok(());
    }
    let mut applied = 0;
    for file in files {
        let path = dir.join("events/inbox").join(&file);
        let event = read(&path).unwrap_or(V::Null);
        let kind = st(&event["type"]);
        let rf = st(&event["ref"]);
        let text = st(&event["text"]);
        let source = format!("lab:{file}");
        let mut logs = vec![];
        let mut report = String::new();
        let result = if kind == "approve-batch" {
            match flow::approve(
                dir,
                s,
                st(&event["token"]),
                "Approve all for implementation (Lab)",
                l,
            ) {
                Ok(approval) => {
                    report = l.format(
                        "APPROVED {0} for implementation.",
                        &[&approval
                            .iter()
                            .map(|item| st(&item["ref"]))
                            .collect::<Vec<_>>()
                            .join(", ")],
                    );
                    for mut entry in approval {
                        entry["source"] = json!(source);
                        logs.push(entry);
                    }
                    Ok(())
                }
                Err(e) if e.is::<Refusal>() => Err(e),
                Err(e) => return Err(e),
            }
        } else if let Ok(target) = validate_event(&event, s, l) {
            let rev = target.rev_mut(s);
            let entries = rev["feedback"]
                .as_array_mut()
                .context("Missing revision feedback")?;
            // An interrupted inbox move must not replay already saved feedback.
            if !entries.iter().any(|entry| entry["source"] == file) {
                let mut entry = json!({"type":kind,"text":text,"viewport":event["viewport"],"ts":event["ts"].as_str().map(str::to_owned).unwrap_or_else(now),"source":file});
                if kind == "motion-suggestion" {
                    entry["motion"] = event["motion"].clone();
                }
                entries.push(entry);
                if kind == "prefer" {
                    rev["preferred"] = json!(true);
                }
                if matches!(kind, "reject" | "defer") {
                    if rev["decision"] == "implement" {
                        println!("{}",l.format("WARNING {0}: chosen for implementation; the lab does not revoke that. Confirm with the user (decide ... --quote).",&[rf]));
                    } else {
                        let to = if kind == "reject" {
                            "rejected"
                        } else {
                            "deferred"
                        };
                        let quote = if text.is_empty() {
                            format!("({kind} in the lab)")
                        } else {
                            text.to_string()
                        };
                        logs.push(json!({"kind":"decision","ref":rf,"from":rev["decision"],"to":to,"by":"user","quote":quote,"source":source}));
                        rev["decision"] = json!(to);
                    }
                }
                logs.push(json!({"kind":"feedback","ref":rf,"to":kind,"by":"user","quote":text,"source":source}));
            }
            let note = if text.is_empty() {
                String::new()
            } else {
                format!(" — \"{text}\"")
            };
            report = format!("APPLIED {file}: {rf} {kind}{note}");
            Ok(())
        } else {
            validate_event(&event, s, l).map(|_| ())
        };
        let destination = match result {
            Ok(()) => {
                s.save(dir)?;
                for entry in logs {
                    log(dir, entry)?;
                }
                applied += 1;
                file.clone()
            }
            Err(e) => {
                let error = format!("{e:#}");
                let mut record =
                    json!({"kind":"event-rejected","by":"lab","reason":error,"source":file});
                if let Some(reference) = event.get("ref") {
                    record["ref"] = reference.clone();
                }
                log(dir, record)?;
                report = format!("REJECTED {file}: {error}");
                format!("rejected-{file}")
            }
        };
        fs::rename(path, dir.join("events/processed").join(destination))?;
        println!("{report}");
    }
    println!("{}",l.format(r#"{0} event(s) incorporated. "adjust" requests a new variant revision; "prefer" does not authorize implementation."#,&[&applied.to_string()]));
    Ok(())
}
pub(super) fn handle(action: &str, a: &Args, dir: &Path, s: &mut State) -> Result<u8> {
    if action == "motion" {
        stage(a, dir, s)?;
    } else {
        ingest(a, dir, s)?;
    }
    Ok(0)
}
