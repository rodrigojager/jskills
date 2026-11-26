use super::*;
use std::collections::HashSet;

pub(super) const DECISIONS: &[&str] =
    &["undecided", "preview", "rejected", "deferred", "implement"];
pub(super) const WORK: &[&str] = &[
    "proposed",
    "mock-building",
    "mock-ready",
    "review-requested",
    "implementing",
    "implemented",
    "verified",
    "blocked",
    "stale",
];
const OPP_STATES: &[&str] = &["open", "deferred", "dismissed", "closed"];
static SETTABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(phase|nextAction|title|limits\.[A-Za-z]+|capabilities\.[A-Za-z]+|target\.deployedVersion|implementation\.(branch|originalBranch|base)|seasonal\.(offered|requested|occasions)|authorizations\.media\.(authorized|limit|unit)|authorizations\.publish)$").unwrap()
});

fn list_runs(root: &Path) -> Result<Vec<V>> {
    let root = root.join("runs");
    if !root.exists() {
        return Ok(vec![]);
    }
    let mut paths = fs::read_dir(root)?.collect::<std::io::Result<Vec<_>>>()?;
    paths.sort_by_key(|e| e.file_name());
    paths
        .into_iter()
        .filter(|e| numeric_id(&e.file_name().to_string_lossy(), "R-").is_some())
        .map(|e| e.path().join("run.json"))
        .filter(|p| p.is_file())
        .map(read)
        .collect()
}
fn url(value: &str) -> &str {
    value.trim().trim_end_matches('/')
}
fn workflow(run: &V) -> &str {
    run["workflow"].as_str().unwrap_or("full")
}
pub(super) fn init(a: &Args) -> Result<u8> {
    let l = &a.locale;
    let raw_url = a.opt("url").unwrap_or_default();
    let url = url(&raw_url);
    let code = a.opt("code").map(absolute).transpose()?;
    let code_string = code.as_ref().map(|p| p.to_string_lossy());
    let kind = a.opt("workflow").unwrap_or_else(|| "full".into());
    if !matches!(kind.as_str(), "full" | "motion" | "seasonal") {
        return Err(anyhow!(l.text("Use --workflow full, motion or seasonal.")));
    }
    if url.is_empty() && code.is_none() {
        return Err(anyhow!(l.text("Provide --url, --code or both.")));
    }
    if let Some(p) = &code
        && !p.exists()
    {
        return Err(anyhow!(
            l.format("Code path does not exist: {0}", &[&p.to_string_lossy()])
        ));
    }
    fs::create_dir_all(a.root.join("runs"))?;
    let _lock = lock(&a.root.join("runs/.init.lock"))?;
    let runs = list_runs(&a.root)?;
    let existing = runs
        .iter()
        .filter(|r| {
            r["phase"] != "closed"
                && workflow(r) == kind
                && st(&r["target"]["url"]).trim_end_matches('/') == url
                && r["target"]["code"].as_str() == code_string.as_deref()
        })
        .collect::<Vec<_>>();
    if !existing.is_empty() && !a.has("new") {
        for run in existing {
            println!(
                "EXISTING_RUN {} phase={} next=\"{}\"",
                st(&run["id"]),
                st(&run["phase"]),
                l.text(st(&run["nextAction"]))
            );
        }
        println!(
            "{}",
            l.text("Resume the existing run, or repeat with --new to create another.")
        );
        return Ok(2);
    }
    let number = runs
        .iter()
        .filter_map(|r| numeric_id(st(&r["id"]), "R-"))
        .max()
        .unwrap_or(0)
        + 1;
    let id = format!("R-{number:03}");
    let dir = a.root.join("runs").join(&id);
    for sub in [
        "evidence",
        "proposals/_drafts",
        "previews",
        "tasks",
        "reviews",
        "assets",
        "events/inbox",
        "events/processed",
    ] {
        fs::create_dir_all(dir.join(sub))?;
    }
    let title = a.opt("title").unwrap_or_else(|| {
        if !url.is_empty() {
            url.to_string()
        } else {
            code.as_ref()
                .and_then(|p| p.file_name())
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned()
        }
    });
    let git = git(&json!(code_string));
    let have_git = !git.is_null();
    let mut target = Map::new();
    if !url.is_empty() {
        target.insert("url".into(), json!(url));
    }
    if let Some(p) = &code_string {
        target.insert("code".into(), json!(p));
    }
    target.insert("git".into(), git);
    let run = json!({
        "schema":"juice-it-up/run@1","id":id,"title":title,"created":now(),"updated":now(),
        "mode":match (!url.is_empty(),code.is_some()){(true,true)=>"both",(true,false)=>"url",_=>"code"},
        "workflow":kind,"target":target,"phase":"E0","nextAction":"E1 — reconnaissance",
        "limits":{"surfaces":[],"maxOpportunities":5,"maxSeasonalOpportunities":3,"maxVariantsPerOpportunity":3,"maxConcurrentPreviews":4,"reviewRounds":2,"maxChangesPerBatch":3,"allowedDependencies":[]},
        "capabilities":{"subagents":null,"browser":null,"higgsfield":null,"git":have_git},
        "authorizations":{"media":{"authorized":false,"limit":0,"spent":0,"unit":"credits"},"publish":false},
        "seasonal":{"offered":false,"requested":false,"occasions":[]}
    });
    write(
        dir.join("opportunities.json"),
        &json!({"schema":"juice-it-up/opportunities@1","opportunities":[]}),
    )?;
    write(dir.join("tasks/tasks.json"), &json!({"tasks":[]}))?;
    fs::write(
        dir.join("brief.md"),
        format!(
            "# Brief — {id}\n\n## Target\n- URL: {}\n- Code: {}\n\n## Product and surface goal\n\n## Known audience\n\n## Existing identity (tokens, documentation, DESIGN.md, PRODUCT.md)\n\n## Constraints\n\n## Direction decisions\n",
            if url.is_empty() { "—" } else { url },
            code_string.as_deref().unwrap_or("—")
        ),
    )?;
    log(
        &dir,
        json!({"kind":"init","ref":id,"by":"controller","reason":format!("workflow {kind}; target {url} {}",code_string.as_deref().unwrap_or("")).trim()}),
    )?;
    write(dir.join("run.json"), &run)?;
    println!("CREATED {id}\nDIR {}", dir.display());
    Ok(0)
}

pub(super) fn list(a: &Args) -> Result<u8> {
    let raw = a.opt("url").unwrap_or_default();
    let requested = url(&raw);
    let code = a.opt("code").map(absolute).transpose()?;
    let mut count = 0;
    for run in list_runs(&a.root)? {
        if (!requested.is_empty() && url(st(&run["target"]["url"])) != requested)
            || code
                .as_ref()
                .is_some_and(|p| p.to_string_lossy() != st(&run["target"]["code"]))
            || (!a.has("all") && run["phase"] == "closed")
        {
            continue;
        }
        count += 1;
        let next = a.locale.text(st(&run["nextAction"]));
        println!("{}",a.locale.format("{0}  phase={1}  mode={2}  workflow={3}  target={4} {5}  updated={6}\n       next: {7}",&[
            st(&run["id"]),st(&run["phase"]),st(&run["mode"]),workflow(&run),st(&run["target"]["url"]),st(&run["target"]["code"]),st(&run["updated"]),&next
        ]));
    }
    if count == 0 {
        println!("{}", a.locale.text("No runs found."));
    }
    Ok(0)
}
fn default_revision(n: u64) -> V {
    json!({"rev":n,"file":null,"hash":null,"created":now(),"basedOn":null,"decision":"undecided","decisionReason":"","preferred":false,"work":"proposed","workEvidence":"","preview":null,"feedback":[]})
}
pub(super) fn snapshot(run: &V) -> V {
    let mut value = json!({"git":git(&run["target"]["code"]),"capturedAt":now()});
    if let Some(url) = run["target"].get("url") {
        value["url"] = url.clone();
    }
    value
}
pub(super) fn fingerprint(paths: &[String], code: &str) -> Result<V> {
    let mut value = hash_paths(paths, Path::new(code))?;
    value["paths"] = json!(paths);
    Ok(value)
}
fn add_opp(a: &Args, dir: &Path, s: &mut State) -> Result<()> {
    let l = &a.locale;
    let title = a.required("title", "Provide --title.")?;
    let w = workflow(&s.run);
    let kind = a.opt("kind").unwrap_or_else(|| {
        if w == "seasonal" {
            "seasonal".into()
        } else {
            "standard".into()
        }
    });
    let seasonal = kind == "seasonal";
    if !seasonal && kind != "standard" {
        return Err(anyhow!(
            l.format("Invalid --kind {0}. Use standard or seasonal.", &[&kind])
        ));
    }
    if w == "motion" && seasonal {
        return refuse(l.text("Seasonal opportunities are outside this motion run."));
    }
    if w == "seasonal" && !seasonal {
        return refuse(l.text("Only seasonal opportunities belong in this run."));
    }
    let occasion = a.opt("occasion");
    if seasonal {
        if s.run["workflow"].is_null() && !truth(&s.run["seasonal"]["requested"]) {
            return refuse(l.text(r#"This older run needs seasonal.requested true --quote "<user words>" to add seasonal work."#));
        }
        if occasion.is_none() {
            return Err(anyhow!(l.text("Seasonal opportunities need --occasion (e.g. christmas, halloween, site-anniversary).")));
        }
    }
    let max = if seasonal {
        s.run["limits"]["maxSeasonalOpportunities"]
            .as_u64()
            .unwrap_or(3)
    } else {
        s.run["limits"]["maxOpportunities"].as_u64().unwrap_or(5)
    };
    let active = s
        .all()
        .iter()
        .filter(|o| o["state"] != "dismissed" && o["kind"].as_str().unwrap_or("standard") == kind)
        .count() as u64;
    if active >= max && !a.has("over-limit") {
        return refuse(l.format("{0} limit reached ({1}). Record the decision to exceed it with --over-limit and a reason.",&[
            if seasonal {"Seasonal opportunity"}else{"Opportunity"},&max.to_string()
        ]));
    }
    let num = s
        .all()
        .iter()
        .filter_map(|o| numeric_id(st(&o["id"]), "O-"))
        .max()
        .unwrap_or(0)
        + 1;
    let id = format!("O-{num:02}");
    let paths = a.list("paths");
    let fp = match s.run["target"]["code"].as_str() {
        Some(code) if !paths.is_empty() => fingerprint(&paths, code)?,
        _ => V::Null,
    };
    let missing = strs(&fp["missing"]);
    let baseline = snapshot(&s.run);
    fs::create_dir_all(dir.join("proposals").join(&id))?;
    s.all_mut()?.push(json!({
        "id":id,"title":title,"kind":kind,"occasion":occasion,"surface":a.opt("surface").unwrap_or_default(),
        "location":a.opt("location").unwrap_or_default(),"state":"open","stateReason":"","dependsOn":a.list("depends"),
        "conflictsWith":a.list("conflicts"),"snapshot":baseline,"fingerprint":fp,
        "variants":[{"id":"V0","name":"Keep original","revisions":[default_revision(1)]}]
    }));
    s.save(dir)?;
    log(
        dir,
        json!({"kind":"opportunity","ref":id,"to":"open","by":"controller","reason":title,"overLimit":a.has("over-limit")}),
    )?;
    let warning = if missing.is_empty() {
        String::new()
    } else {
        l.format("  (warning: missing paths {0})", &[&missing.join(", ")])
    };
    println!("CREATED {id}{warning}");
    Ok(())
}
fn new_revision(
    a: &Args,
    dir: &Path,
    opp: &str,
    variant: &str,
    number: u64,
    based_on: V,
) -> Result<V> {
    let filename = a.opt("file").unwrap_or_else(|| "undefined".into());
    if !Path::new(&filename).is_file() {
        return Err(anyhow!(
            a.locale
                .format("Proposal file not found: {0}", &[&filename])
        ));
    }
    let rel = format!("proposals/{opp}/{variant}/r{number}.md");
    let path = dir.join(&rel);
    fs::create_dir_all(path.parent().unwrap())?;
    if path.exists() {
        return Err(anyhow!(a.locale.format(
            "{0} already exists; I do not overwrite recorded revisions.",
            &[&rel]
        )));
    }
    let content = fs::read(filename)?;
    let mut temporary = tempfile::NamedTempFile::new_in(path.parent().unwrap())?;
    temporary.write_all(&content)?;
    temporary.persist_noclobber(&path)?;
    let mut rev = default_revision(number);
    rev["file"] = json!(rel);
    rev["hash"] = json!(sha(&content));
    rev["basedOn"] = based_on;
    Ok(rev)
}
fn variant(a: &Args, dir: &Path, s: &mut State, revise: bool) -> Result<()> {
    let l = &a.locale;
    let target = Reference::parse(s, a.pos(1), false, l)?;
    let id = st(&target.op(s)["id"]).to_string();
    if revise {
        if target.variant.is_none() {
            return Err(anyhow!("Provide a variant reference."));
        }
        let variant_id = st(&target.var(s)["id"]).to_string();
        if variant_id == "V0" {
            return Err(anyhow!(l.text("V0 is the original; it has no revisions.")));
        }
        let revisions = arr(&target.var(s)["revisions"]);
        let limit = s.run["limits"]["reviewRounds"].as_u64().unwrap_or(2);
        if revisions.len() as u64 > limit && !a.has("over-limit") {
            return refuse(l.format("Review round limit reached ({0}) for {1}/{2}. Use --over-limit with a recorded reason.",&[&limit.to_string(),&id,&variant_id]));
        }
        let last = revisions.last().context("No revision to revise")?;
        let number = last["rev"].as_u64().context("Invalid revision number")?;
        let decision = st(&last["decision"]).to_string();
        let new = new_revision(a, dir, &id, &variant_id, number + 1, json!(number))?;
        let rf = format!("{id}/{variant_id}/r{}", number + 1);
        target.var_mut(s)["revisions"]
            .as_array_mut()
            .context("Invalid revisions")?
            .push(new.clone());
        s.save(dir)?;
        log(
            dir,
            json!({"kind":"revision","ref":rf,"from":format!("r{number}"),"to":"proposed","by":"controller","reason":a.opt("reason").unwrap_or_default()}),
        )?;
        println!("CREATED {rf}  {}", st(&new["file"]));
        if matches!(decision.as_str(), "preview" | "implement") {
            println!("{}",l.format(r#"WARNING: r{0} had decision "{1}". r{2} starts "undecided" and does NOT inherit that decision; record the user's choice for the new revision."#,&[&number.to_string(),&decision,&(number+1).to_string()]));
        }
    } else {
        let name = a.required(
            "name",
            r#"Provide --name (a name describing the direction, never "Option A")."#,
        )?;
        let variants = arr(&target.op(s)["variants"]);
        let limit = s.run["limits"]["maxVariantsPerOpportunity"]
            .as_u64()
            .unwrap_or(3);
        if variants.iter().filter(|v| v["id"] != "V0").count() as u64 >= limit
            && !a.has("over-limit")
        {
            return refuse(l.format("Variant limit per opportunity reached ({0}). Use --over-limit with a recorded reason.",&[&limit.to_string()]));
        }
        let next = variants
            .iter()
            .filter_map(|v| numeric_id(st(&v["id"]), "V"))
            .max()
            .unwrap_or(0)
            + 1;
        let variant_id = format!("V{next}");
        let new = new_revision(a, dir, &id, &variant_id, 1, V::Null)?;
        let rf = format!("{id}/{variant_id}/r1");
        target.op_mut(s)["variants"].as_array_mut().context("Invalid variants")?.push(json!({"id":variant_id,"name":name,"axis":a.opt("axis").unwrap_or_default(),"revisions":[new]}));
        s.save(dir)?;
        log(
            dir,
            json!({"kind":"variant","ref":rf,"to":"proposed","by":"controller","reason":name}),
        )?;
        println!("CREATED {rf}  {}", st(&new["file"]));
    }
    Ok(())
}
fn decision(a: &Args, dir: &Path, s: &mut State) -> Result<()> {
    let l = &a.locale;
    let reference = a.pos(1);
    let choice = a.pos(2);
    let quote = a.quote()?;
    let reason = a.opt("reason").unwrap_or_default();
    let target = Reference::parse(s, reference, reference.contains('/'), l)?;
    let selected = arr(&target.op(s)["variants"])
        .iter()
        .enumerate()
        .flat_map(|(variant, v)| {
            arr(&v["revisions"])
                .iter()
                .enumerate()
                .map(move |(revision, r)| (variant, revision, r))
        })
        .filter(|(_, _, r)| r["decision"] == "implement")
        .map(|(variant, revision, _)| Reference {
            opp: target.opp,
            variant: Some(variant),
            revision: Some(revision),
        })
        .find(|candidate| *candidate != target);
    if target.variant.is_none() {
        if choice == "keep-original" {
            if let Some(other) = selected
                && other.var(s)["id"] != "V0"
            {
                if !a.has("replace") {
                    return Err(anyhow!(l.format(r#"{0} is already chosen for implementation. Use --replace to switch to "keep original"."#,&[&other.name(s)])));
                }
                other.rev_mut(s)["decision"] = json!("undecided");
            }
            let id = st(&target.op(s)["id"]).to_string();
            let opp = target.op_mut(s);
            let v0 = &mut opp["variants"][0]["revisions"][0];
            v0["decision"] = json!("implement");
            v0["work"] = json!("verified");
            v0["workEvidence"] = json!("Keep original: no change to the target.");
            let reason = if reason.is_empty() {
                "keep original"
            } else {
                &reason
            };
            opp["state"] = json!("closed");
            opp["stateReason"] = json!(reason);
            s.save(dir)?;
            log(
                dir,
                json!({"kind":"decision","ref":format!("{id}/V0/r1"),"to":"implement","by":"user","quote":quote,"reason":reason}),
            )?;
            println!(
                "{}",
                l.format(
                    "OK {0}: keep original (opportunity closed; other variants kept in history).",
                    &[&id]
                )
            );
            return Ok(());
        }
        if !OPP_STATES.contains(&choice) {
            return Err(anyhow!(l.format(
                "Invalid opportunity decision: {0}. Use {1} or keep-original.",
                &[choice, &OPP_STATES.join(", ")]
            )));
        }
        let opp = target.op_mut(s);
        let old = opp["state"].clone();
        let id = opp["id"].clone();
        opp["state"] = json!(choice);
        opp["stateReason"] = json!(reason);
        s.save(dir)?;
        log(
            dir,
            json!({"kind":"decision","ref":id,"from":old,"to":choice,"by":"user","quote":quote,"reason":reason}),
        )?;
        println!("OK {}: {} → {choice}", st(&id), st(&old));
        return Ok(());
    }
    if !DECISIONS.contains(&choice) {
        return Err(anyhow!(l.format(
            "Invalid decision: {0}. Use {1}.",
            &[choice, &DECISIONS.join(", ")]
        )));
    }
    if matches!(choice, "preview" | "implement") {
        gate(dir, &s.run, &format!("\"{choice}\" for {reference}"), l)?;
    }
    if choice == "implement" {
        if s.run["mode"] == "url" && !a.has("external") {
            return refuse(l.text("URL-only run: there is no way to change the real target. Use --external only if an authorized editing integration exists."));
        }
        if target.rev(s)["work"] == "stale" {
            return refuse(l.format("{0} is stale. Revalidate (fingerprint --revalidated) or create a new revision before authorizing implementation.",&[reference]));
        }
        if let Some(other) = selected {
            let other_ref = other.name(s);
            if !a.has("replace") {
                return refuse(l.format(r#"{0} is already chosen for implementation in this opportunity. Use --replace to switch (the previous one goes back to "undecided")."#,&[&other_ref]));
            }
            other.rev_mut(s)["decision"] = json!("undecided");
            log(
                dir,
                json!({"kind":"decision","ref":other_ref,"from":"implement","to":"undecided","by":"user","quote":quote,"reason":format!("replaced by {reference}")}),
            )?;
        }
        if !target.latest(s) {
            let latest = &arr(&target.var(s)["revisions"]).last().unwrap()["rev"];
            println!("{}",l.format("WARNING: {0} is not the latest revision (r{1}). Recorded exactly as requested.",&[reference,&latest.to_string()]));
        }
        let opp = target.op_mut(s);
        if opp["state"] != "open" {
            opp["state"] = json!("open");
            opp["stateReason"] = json!("");
        }
    }
    let rev = target.rev_mut(s);
    let old = rev["decision"].clone();
    rev["decision"] = json!(choice);
    rev["decisionReason"] = json!(reason);
    s.save(dir)?;
    log(
        dir,
        json!({"kind":"decision","ref":reference,"from":old,"to":choice,"by":"user","quote":quote,"reason":reason}),
    )?;
    println!("OK {reference}: {} → {choice}", st(&old));
    Ok(())
}

pub(super) struct Batch {
    pub entries: Vec<V>,
    pub blocked: Vec<String>,
    pub token: Option<String>,
}
impl Batch {
    fn value(&self) -> V {
        json!({"entries":self.entries,"blocked":self.blocked,"token":self.token})
    }
}
pub(super) fn approval_batch(dir: &Path, s: &State, l: &Locale) -> Result<Batch> {
    let mut chosen = HashSet::new();
    let mut pending = HashSet::new();
    let mut entries = vec![];
    let mut blocked = vec![];
    for opp in s.all() {
        let id = st(&opp["id"]);
        if let Some((selected, _)) = revisions(opp).find(|(_, rev)| rev["decision"] == "implement")
        {
            if selected["id"] != "V0" {
                chosen.insert(id);
            }
            continue;
        }
        let Some(reference) = opp["recommended"]
            .as_str()
            .filter(|r| !r.is_empty() && opp["state"] == "open")
        else {
            continue;
        };
        let target = Reference::parse(s, reference, true, l)?;
        let rev = target.rev(s);
        let file = st(&rev["file"]);
        let work = st(&rev["work"]);
        let decision = st(&rev["decision"]);
        let problem = if !target.latest(s) {
            "a newer revision is available"
        } else if matches!(work, "stale" | "blocked") {
            work
        } else if matches!(decision, "rejected" | "deferred") {
            decision
        } else if arr(&rev["feedback"]).iter().any(|f| f["type"] == "adjust") {
            "adjustment requested"
        } else if file.is_empty()
            || !fs::read(dir.join(file)).is_ok_and(|bytes| rev["hash"] == sha(bytes))
        {
            "proposal file changed or is missing"
        } else if let Some(code) = s.run["target"]["code"].as_str()
            && !opp["fingerprint"].is_null()
            && hash_paths(&strs(&opp["fingerprint"]["paths"]), Path::new(code))?["hash"]
                != opp["fingerprint"]["hash"]
        {
            "target files changed"
        } else {
            ""
        };
        if !problem.is_empty() {
            blocked.push(format!("{reference}: {}.", l.text(problem)));
        }
        let mut entry = json!({"ref":reference,"title":opp["title"],"name":target.var(s)["name"],"hash":rev["hash"]});
        if let Some(hash) = opp["fingerprint"].get("hash") {
            entry["baseline"] = hash.clone();
        }
        entries.push(entry);
        pending.insert(id);
    }
    let included = |id: &str| chosen.contains(id) || pending.contains(id);
    for opp in s.all().iter().filter(|opp| included(st(&opp["id"]))) {
        let id = st(&opp["id"]);
        let conflicts = strs(&opp["conflictsWith"])
            .into_iter()
            .filter(|c| included(c) && (pending.contains(c.as_str()) || pending.contains(id)))
            .collect::<Vec<_>>();
        if !conflicts.is_empty() {
            blocked.push(l.format("{0}: conflicts with {1}.", &[id, &conflicts.join(", ")]));
        }
        if !chosen.contains(id) {
            let missing = strs(&opp["dependsOn"])
                .into_iter()
                .filter(|d| !included(d))
                .collect::<Vec<_>>();
            if !missing.is_empty() {
                blocked.push(l.format("{0}: requires {1}.", &[id, &missing.join(", ")]));
            }
        }
    }
    if !entries.is_empty() {
        blocked.extend(gaps(dir, &s.run, l));
        if s.run["mode"] == "url" {
            blocked.push(l.text("This run has no source code to implement the batch."));
        }
        if s.run["phase"] == "closed" {
            blocked.push(l.text("This run is closed."));
        }
    }
    let token = if !entries.is_empty() && blocked.is_empty() {
        Some(sha(serde_json::to_vec(&json!([s.run["id"], entries]))?))
    } else {
        None
    };
    Ok(Batch {
        entries,
        blocked,
        token,
    })
}
pub(super) fn approve(
    dir: &Path,
    s: &mut State,
    token: &str,
    quote: &str,
    l: &Locale,
) -> Result<Vec<V>> {
    let batch = approval_batch(dir, s, l)?;
    if batch.token.as_deref() != Some(token) {
        return refuse(if batch.blocked.is_empty() {
            l.text("The batch changed or has already been approved. Reload its current list.")
        } else {
            batch.blocked.join("\n")
        });
    }
    let mut logs = vec![];
    for entry in batch.entries {
        let reference = st(&entry["ref"]);
        let target = Reference::parse(s, reference, true, l)?;
        let rev = target.rev_mut(s);
        let from = rev["decision"].clone();
        rev["decision"] = json!("implement");
        rev["decisionReason"] = json!("Approved in the recommended batch");
        logs.push(json!({"kind":"decision","ref":reference,"from":from,"to":"implement","by":"user","quote":quote,"batch":token}));
    }
    Ok(logs)
}
pub(super) fn set_work(
    dir: &Path,
    s: &mut State,
    reference: &str,
    work: &str,
    evidence: Option<String>,
    l: &Locale,
) -> Result<String> {
    if !WORK.contains(&work) {
        return Err(anyhow!(l.format(
            "Invalid work state: {0}. Use {1}.",
            &[work, &WORK.join(", ")]
        )));
    }
    let target = Reference::parse(s, reference, true, l)?;
    let rev = target.rev_mut(s);
    let prev = st(&rev["work"]).to_string();
    let decision = st(&rev["decision"]);
    let problem = match work {
        "mock-building" if !matches!(decision, "preview" | "implement") => {
            r#"requires decision "preview" (or "implement") on this exact revision"#
        }
        "mock-ready" if !truth(&rev["preview"]) => "record the preview with preview-set",
        "review-requested" if !matches!(prev.as_str(), "mock-ready" | "implemented") => {
            "requires mock-ready or implemented"
        }
        "implementing" if decision != "implement" => {
            r#"requires decision "implement" on this exact revision"#
        }
        "implemented" if prev != "implementing" => "requires implementing",
        "verified"
            if !matches!(prev.as_str(), "implemented" | "review-requested")
                || decision != "implement" =>
        {
            r#"requires implemented with decision "implement""#
        }
        "proposed" if !matches!(prev.as_str(), "blocked" | "stale") => {
            "only returns to proposed from blocked or stale"
        }
        _ => "",
    };
    if !problem.is_empty() {
        return refuse(l.format(
            "Transition refused for {0} → {1}: {2}.",
            &[reference, work, &l.text(problem)],
        ));
    }
    if matches!(work, "verified" | "blocked") && evidence.is_none() {
        return Err(anyhow!(l.format(r#""{0}" requires --evidence."#, &[work])));
    }
    rev["work"] = json!(work);
    let mut entry = json!({"kind":"work","ref":reference,"from":prev,"to":work,"by":"controller"});
    if let Some(evidence) = evidence {
        rev["workEvidence"] = json!(evidence);
        entry["evidence"] = json!(evidence);
    }
    log(dir, entry)?;
    Ok(prev)
}
fn preview(a: &Args, dir: &Path, s: &mut State) -> Result<()> {
    let l = &a.locale;
    let rf = a.pos(1);
    let target = Reference::parse(s, rf, true, l)?;
    if target.var(s)["id"] != "V0"
        && !matches!(st(&target.rev(s)["decision"]), "preview" | "implement")
    {
        return refuse(l.format("{0} was not selected for preview by the user.", &[rf]));
    }
    let needs = r#"Provide --path (directory relative to the run, or URL) and --fidelity "<what is functional and what is simulated>"."#;
    let loc = a.required("path", needs)?;
    let fidelity = a.required("fidelity", needs)?;
    let hash = if loc.starts_with("http://") || loc.starts_with("https://") {
        V::Null
    } else {
        let abs = absolute(dir.join(&loc))?;
        if !abs.exists() {
            return Err(anyhow!(
                l.format("Preview not found: {0}", &[&abs.to_string_lossy()])
            ));
        }
        hash_paths(&[rel(dir, &abs)], dir)?["hash"].clone()
    };
    target.rev_mut(s)["preview"] = json!({"path":loc,"entry":a.opt("entry").unwrap_or_else(||"index.html".into()),"fidelity":fidelity,"hash":hash,"registered":now()});
    set_work(dir, s, rf, "mock-ready", a.opt("evidence"), l)?;
    s.save(dir)?;
    println!(
        "{}",
        l.format("OK {0}: preview recorded ({1})", &[rf, &loc])
    );
    Ok(())
}
fn composition(a: &Args, dir: &Path, s: &mut State) -> Result<()> {
    let l = &a.locale;
    let id = a.pos(1);
    if numeric_id(id, "C-").is_none() {
        return Err(anyhow!(l.text("Provide the composition ID (e.g. C-01).")));
    }
    let refs = a.list("refs");
    if refs.len() < 2 {
        return Err(anyhow!(l.text(
            "A composition combines at least two revisions: --refs O-01/V2/r1 O-02/V1/r1."
        )));
    }
    for rf in &refs {
        let target = Reference::parse(s, rf, true, l)?;
        if !matches!(st(&target.rev(s)["decision"]), "preview" | "implement") {
            return refuse(l.format(
                "{0} is not selected by the user; it cannot enter a composition.",
                &[rf],
            ));
        }
    }
    let loc = a
        .opt("path")
        .filter(|p| dir.join(p).exists())
        .ok_or_else(|| {
            anyhow!(l.text("Provide an existing --path (e.g. previews/_composition/C-01)."))
        })?;
    let reason = a.opt("conflicts").unwrap_or_default();
    let mut comps = arr(&s.run["compositions"])
        .iter()
        .filter(|c| c["id"] != id)
        .cloned()
        .collect::<Vec<_>>();
    comps.push(json!({"id":id,"refs":refs,"path":loc,"entry":"index.html","fidelity":a.opt("fidelity").unwrap_or_default(),"conflicts":reason,"registered":now()}));
    s.run["compositions"] = json!(comps);
    s.save(dir)?;
    let refs = refs.join(" + ");
    log(
        dir,
        json!({"kind":"composition","ref":id,"to":refs,"by":"controller","reason":reason}),
    )?;
    println!("OK {id}: {refs}");
    Ok(())
}
fn set(a: &Args, dir: &Path, s: &mut State) -> Result<()> {
    let l = &a.locale;
    let key = a.pos(1);
    if !SETTABLE.is_match(key) {
        return Err(anyhow!(l.format("Key not allowed: {0}. Allowed: phase, nextAction, title, limits.*, capabilities.*, target.deployedVersion, implementation.{branch,originalBranch,base}, seasonal.{offered,requested,occasions}, authorizations.media.{authorized,limit,unit}, authorizations.publish.",&[key])));
    }
    let raw = a.pos[2..].join(" ");
    let value: V = serde_json::from_str(&raw).unwrap_or_else(|_| json!(raw));
    if key == "phase" && !PHASES.contains(&st(&value)) {
        return Err(anyhow!(l.format(
            "Invalid phase: {0}. Use {1}.",
            &[&raw, &PHASES.join(", ")]
        )));
    }
    let quote = a.opt("quote");
    if matches!(
        key,
        "authorizations.publish" | "authorizations.media.authorized" | "seasonal.requested"
    ) && value == true
        && quote.is_none()
    {
        return Err(anyhow!(l.text(
            r#"Authorization requires --quote "<exact words from the user>"."#
        )));
    }
    let mut slot = &mut s.run;
    let parts = key.split('.').collect::<Vec<_>>();
    for part in &parts[..parts.len() - 1] {
        if !slot.is_object() {
            return Err(anyhow!("Invalid state at {part}"));
        }
        slot = &mut slot[*part];
        if slot.is_null() {
            *slot = json!({});
        }
    }
    let prior = slot
        .as_object_mut()
        .context("Invalid state")?
        .insert(parts.last().unwrap().to_string(), value.clone());
    s.save(dir)?;
    let mut entry = json!({"kind":"set","ref":key,"to":value,"by":if quote.is_some(){"user"}else{"controller"}});
    if let Some(prior) = prior {
        entry["from"] = prior;
    }
    if let Some(quote) = quote {
        entry["quote"] = json!(quote);
    }
    log(dir, entry)?;
    println!("OK {key} = {value}");
    Ok(())
}

pub(super) fn handle(action: &str, a: &Args, dir: &Path, s: &mut State) -> Result<u8> {
    let l = &a.locale;
    let rf = a.pos(1);
    match action {
        "set" => set(a, dir, s)?,
        "skip-stage" => {
            let allowed = roles(&s.run)
                .iter()
                .map(|r| format!("e2.{r}"))
                .collect::<Vec<_>>();
            if !allowed.iter().any(|r| r == rf) {
                return Err(anyhow!(l.format(r#"Stage "{0}" cannot be skipped. Skippable: {1} (E1 recon and evidence/consolidated.md are always required)."#,&[rf,&allowed.join(", ")])));
            }
            let reason = a.required(
                "reason",
                r#"Provide --reason "<why this diagnostic does not apply>"."#,
            )?;
            s.run["skippedStages"][rf] = json!({"reason":reason,"ts":now()});
            s.save(dir)?;
            log(
                dir,
                json!({"kind":"skip-stage","ref":rf,"by":"controller","reason":reason}),
            )?;
            println!("{}", l.format("OK {0} skipped: {1}", &[rf, &reason]));
        }
        "opp-add" => add_opp(a, dir, s)?,
        "variant-add" | "variant-revise" => variant(a, dir, s, action == "variant-revise")?,
        "decide" => decision(a, dir, s)?,
        "recommend" => {
            let target = Reference::parse(s, rf, true, l)?;
            if target.var(s)["id"] == "V0" || !target.latest(s) {
                return Err(anyhow!(
                    l.text("Recommend the exact latest revision of one alternative.")
                ));
            }
            if target.op(s)["state"] != "open" {
                return refuse(l.text("Recommend alternatives for open opportunities only."));
            }
            let reference = target.name(s);
            target.op_mut(s)["recommended"] = json!(reference);
            s.save(dir)?;
            log(
                dir,
                json!({"kind":"recommendation","ref":reference,"by":"controller"}),
            )?;
            println!("RECOMMENDED {reference}");
        }
        "batch" => {
            let batch = approval_batch(dir, s, l)?;
            if a.has("json") {
                println!("{}", serde_json::to_string_pretty(&batch.value())?);
            } else {
                for row in &batch.entries {
                    println!(
                        "{} — {} / {}",
                        st(&row["ref"]),
                        st(&row["title"]),
                        st(&row["name"])
                    );
                }
                for problem in &batch.blocked {
                    println!("BLOCKED {problem}");
                }
                if let Some(token) = batch.token {
                    println!("BATCH {token}");
                }
                if batch.entries.is_empty() {
                    println!("{}", l.text("No pending recommended changes."));
                }
            }
        }
        "approve-all" => {
            if !motion::inbox(dir)?.is_empty() {
                return refuse(l.text("Incorporate pending Lab events with events-ingest before approving in the CLI."));
            }
            let logs = approve(dir, s, &a.opt("batch").unwrap_or_default(), &a.quote()?, l)?;
            s.save(dir)?;
            for entry in &logs {
                log(dir, entry.clone())?;
            }
            println!(
                "{}",
                l.format(
                    "APPROVED {0} for implementation.",
                    &[&logs
                        .iter()
                        .map(|e| st(&e["ref"]))
                        .collect::<Vec<_>>()
                        .join(", ")]
                )
            );
        }
        "work" => {
            let prev = set_work(dir, s, rf, a.pos(2), a.opt("evidence"), l)?;
            s.save(dir)?;
            println!("OK {rf}: {prev} → {}", a.pos(2));
        }
        "preview-set" => preview(a, dir, s)?,
        "composition-set" => composition(a, dir, s)?,
        _ => unreachable!(),
    }
    Ok(0)
}
