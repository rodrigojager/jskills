use super::*;
use std::collections::HashSet;

fn media_entries(dir: &Path) -> Result<Map> {
    let mut entries = Map::new();
    for record in jsonl(dir.join("assets/media.jsonl"))? {
        let key = st(&record["key"]).to_owned();
        let row = entries.entry(key).or_insert_with(|| json!({}));
        row.as_object_mut()
            .unwrap()
            .extend(record.as_object().context("Invalid media record")?.clone());
    }
    Ok(entries)
}
fn number(a: &Args, key: &str, default: f64) -> Result<f64> {
    let n = a
        .opt(key)
        .map(|v| v.parse::<f64>())
        .transpose()?
        .unwrap_or(default);
    if !n.is_finite() || n < 0.0 {
        return Err(anyhow!("--{key} must be a finite, non-negative number."));
    }
    Ok(n)
}
fn media(a: &Args, dir: &Path, s: &mut State) -> Result<u8> {
    let l = &a.locale;
    let entries = media_entries(dir)?;
    let path = dir.join("assets/media.jsonl");
    let action = a.pos(1);
    match action {
        "claim" => {
            let spec=a.required("spec",r#"Provide --spec "<provider|model|prompt|parameters>" — it defines the idempotency key."#)?;
            let hash = sha(&spec);
            let key = &hash[7..23];
            if let Some(row) = entries.get(key) {
                match st(&row["status"]) {
                    "done" => {
                        println!("EXISTS {key} {}", st(&row["path"]));
                        return Ok(0);
                    }
                    "claimed" => {
                        println!("{}",l.format(r#"IN_PROGRESS {0} — previous attempt did not complete. Check the provider history before generating again; then use "media done" or "media fail"."#,&[key]));
                        return Ok(3);
                    }
                    _ => {}
                }
            }
            let auth = &s.run["authorizations"]["media"];
            let estimate = number(a, "estimate", 0.0)?;
            if !truth(&auth["authorized"]) {
                println!("{}",l.text("REFUSED paid media not authorized in this run (set authorizations.media.authorized true --quote ...)."));
                return Ok(3);
            }
            let spent = auth["spent"].as_f64().unwrap_or(0.0);
            let limit = auth["limit"].as_f64().unwrap_or(0.0);
            if spent + estimate > limit {
                println!(
                    "{}",
                    l.format(
                        "REFUSED budget: spent {0} + estimate {1} > limit {2} {3}.",
                        &[
                            &spent.to_string(),
                            &estimate.to_string(),
                            &limit.to_string(),
                            st(&auth["unit"])
                        ]
                    )
                );
                return Ok(3);
            }
            let mut row = json!({"key":key,"status":"claimed","spec":spec,"estimate":estimate});
            if let Some(reference) = a.opt("ref") {
                row["ref"] = json!(reference);
            }
            append(path, row)?;
            println!("CLAIMED {key}");
        }
        "done" | "fail" => {
            let key = a.opt("key").unwrap_or_else(|| "undefined".into());
            let current = entries
                .get(&key)
                .ok_or_else(|| anyhow!(l.format("Key {0} was not claimed.", &[&key])))?;
            if current["status"] == "done" && action == "done" {
                println!("OK {key} done");
                return Ok(0);
            }
            if action == "done" {
                let asset = a.required(
                    "path",
                    "Provide --path of the saved asset (relative to the run).",
                )?;
                if !dir.join(&asset).exists() {
                    return Err(anyhow!(l.format("Asset not found: {0}", &[&asset])));
                }
                let cost = number(a, "cost", current["estimate"].as_f64().unwrap_or(0.0))?;
                let prior = s.run["authorizations"]["media"]["spent"]
                    .as_f64()
                    .unwrap_or(0.0);
                s.run["authorizations"]["media"]["spent"] = json!(prior + cost);
                s.save(dir)?;
                let mut row = json!({"key":key,"status":"done","path":asset,"cost":cost});
                if let Some(value) = a.opt("provenance") {
                    row["provenance"] = json!(value);
                }
                append(path, row)?;
            } else {
                if current["status"] == "done" {
                    return refuse("A completed generation cannot be marked failed.");
                }
                append(
                    path,
                    json!({"key":key,"status":"failed","reason":a.opt("reason").unwrap_or_default()}),
                )?;
            }
            println!("OK {key} {action}");
        }
        "list" => {
            for (key, e) in entries {
                println!(
                    "{key}  {}  {}  {}  {}",
                    st(&e["status"]),
                    st(&e["ref"]),
                    st(&e["path"]),
                    st(&e["spec"])
                );
            }
        }
        _ => return Err(anyhow!(l.text("Use media claim|done|fail|list."))),
    }
    Ok(0)
}
fn tasks(dir: &Path) -> Result<V> {
    read(dir.join("tasks/tasks.json"))
}
fn task(a: &Args, dir: &Path, s: &mut State) -> Result<()> {
    let l = &a.locale;
    let path = dir.join("tasks/tasks.json");
    let mut db = tasks(dir)?;
    let action = a.pos(1);
    let tid = a.pos(2);
    let rows = db["tasks"].as_array_mut().context("Invalid tasks array")?;
    match action {
        "add" => {
            let rf = a.opt("ref").unwrap_or_default();
            let target = Reference::parse(s, &rf, true, l)?;
            if target.rev(s)["decision"] != "implement" {
                return refuse(l.format("{0} is not chosen for implementation.", &[&rf]));
            }
            gate(dir, &s.run, &format!("implementation task for {rf}"), l)?;
            let files = a.list("files");
            if files.is_empty() {
                return Err(anyhow!(
                    l.text("Provide --files (files the task may modify).")
                ));
            }
            let max = s.run["limits"]["maxChangesPerBatch"].as_u64().unwrap_or(3);
            if rows
                .iter()
                .filter(|t| matches!(st(&t["status"]), "pending" | "in_progress"))
                .count() as u64
                >= max
                && !a.has("over-limit")
            {
                return refuse(l.format(
                    "Change limit per batch ({0}) reached. Finish the batch or use --over-limit.",
                    &[&max.to_string()],
                ));
            }
            let id = format!("T-{:03}", rows.len() + 1);
            rows.push(json!({"id":id,"ref":rf,"title":a.opt("title").unwrap_or_else(||rf.clone()),"files":files,"status":"pending","agent":null,"evidence":"","created":now()}));
            write(path, &db)?;
            log(
                dir,
                json!({"kind":"task","ref":id,"to":"pending","by":"controller","reason":format!("{rf}: {}",files.join(", "))}),
            )?;
            println!("{}", l.format("CREATED {0} for {1}", &[&id, &rf]));
        }
        "start" | "done" | "block" => {
            let index = rows
                .iter()
                .position(|t| t["id"] == tid)
                .ok_or_else(|| anyhow!(l.format("Task {0} does not exist.", &[tid])))?;
            let rf = st(&rows[index]["ref"]).to_string();
            let target = Reference::parse(s, &rf, true, l)?;
            if action == "start" {
                let status = st(&rows[index]["status"]);
                if !matches!(status, "pending" | "blocked") {
                    return Err(anyhow!(l.format("{0} is {1}.", &[tid, status])));
                }
                let conflicts = rows
                    .iter()
                    .filter(|t| {
                        t["status"] == "in_progress"
                            && arr(&t["files"])
                                .iter()
                                .any(|f| arr(&rows[index]["files"]).contains(f))
                    })
                    .map(|t| st(&t["id"]))
                    .collect::<Vec<_>>();
                if !conflicts.is_empty() {
                    return refuse(l.format(
                        "File conflict with {0} in progress. Sequence the tasks.",
                        &[&conflicts.join(", ")],
                    ));
                }
                if target.rev(s)["decision"] != "implement" {
                    return refuse(l.format("{0} is no longer chosen for implementation.", &[&rf]));
                }
                if target.rev(s)["work"] != "implementing" {
                    flow::set_work(dir, s, &rf, "implementing", None, l)?;
                }
                let agent = a.opt("agent");
                let row = &mut rows[index];
                row["status"] = json!("in_progress");
                row["agent"] = json!(agent);
                row["started"] = json!(now());
                s.save(dir)?;
                write(path, &db)?;
                log(
                    dir,
                    json!({"kind":"task","ref":tid,"to":"in_progress","by":"controller","reason":agent.unwrap_or_default()}),
                )?;
                println!("{}", l.format("OK {0} in progress", &[tid]));
            } else {
                let ev = a.required("evidence", "Provide --evidence.")?;
                let status = if action == "done" { "done" } else { "blocked" };
                let already_done = rows[index]["status"] == "done";
                let row = &mut rows[index];
                row["status"] = json!(status);
                row["evidence"] = json!(ev);
                row["finished"] = json!(now());
                let last = action == "done"
                    && !rows.iter().any(|t| t["ref"] == rf && t["status"] != "done");
                if last && (!already_done || target.rev(s)["work"] != "implemented") {
                    flow::set_work(dir, s, &rf, "implemented", Some(ev.clone()), l)?;
                    println!("{}", l.format("{0} → implemented (all tasks done)", &[&rf]));
                } else if action == "block" {
                    flow::set_work(dir, s, &rf, "blocked", Some(ev.clone()), l)?;
                }
                s.save(dir)?;
                write(path, &db)?;
                log(
                    dir,
                    json!({"kind":"task","ref":tid,"to":status,"by":"controller","evidence":ev}),
                )?;
                println!("OK {tid} {status}");
            }
        }
        "list" => {
            for t in rows {
                let agent = st(&t["agent"]);
                let agent = if agent.is_empty() {
                    String::new()
                } else {
                    format!("  agent={agent}")
                };
                println!(
                    "{}  {:11}  {}  {}{}",
                    st(&t["id"]),
                    st(&t["status"]),
                    st(&t["ref"]),
                    strs(&t["files"]).join(", "),
                    agent
                );
            }
        }
        _ => return Err(anyhow!(l.text("Use task add|start|done|block|list."))),
    }
    Ok(())
}
fn fingerprint(a: &Args, dir: &Path, s: &mut State) -> Result<()> {
    let l = &a.locale;
    if let Some(file) = a.opt("url-snapshot") {
        let hash = sha(fs::read(file)?);
        s.run["target"]["urlSnapshotHash"] = json!(hash);
        s.save(dir)?;
        log(
            dir,
            json!({"kind":"fingerprint","ref":"url","by":"controller","to":hash}),
        )?;
        println!(
            "{}",
            l.format("OK URL snapshot recorded {0}…", &[&hash[..19]])
        );
        return Ok(());
    }
    let target = Reference::parse(s, a.pos(1), false, l)?;
    let code = s.run["target"]["code"]
        .as_str()
        .context(l.text("File fingerprint requires source code (--code at init)."))?;
    let mut paths = a.list("paths");
    if paths.is_empty() {
        paths = strs(&target.op(s)["fingerprint"]["paths"]);
    }
    if paths.is_empty() {
        return Err(anyhow!(l.text("Provide --paths.")));
    }
    let fp = flow::fingerprint(&paths, code)?;
    let hash = st(&fp["hash"]).to_owned();
    let snapshot = flow::snapshot(&s.run);
    let opp = target.op_mut(s);
    let id = st(&opp["id"]).to_owned();
    opp["fingerprint"] = fp;
    opp["snapshot"] = snapshot;
    let mut restored = 0;
    if a.has("revalidated") {
        let ev = a
            .opt("evidence")
            .unwrap_or_else(|| "revalidated after a change in the target".into());
        for v in opp["variants"].as_array_mut().context("Missing variants")? {
            let vid = st(&v["id"]).to_owned();
            for r in v["revisions"].as_array_mut().context("Missing revisions")? {
                if r["work"] == "stale" {
                    let prev = r
                        .as_object_mut()
                        .unwrap()
                        .shift_remove("staleFrom")
                        .unwrap_or(json!("proposed"));
                    r["work"] = prev;
                    restored += 1;
                    log(
                        dir,
                        json!({"kind":"work","ref":format!("{id}/{vid}/r{}",r["rev"]),"from":"stale","to":r["work"],"by":"controller","evidence":ev}),
                    )?;
                }
            }
        }
    }
    s.save(dir)?;
    log(
        dir,
        json!({"kind":"fingerprint","ref":id,"to":hash,"by":"controller"}),
    )?;
    let suffix = if restored > 0 {
        l.format("; {0} revision(s) revalidated", &[&restored.to_string()])
    } else {
        String::new()
    };
    println!("OK {id}: fingerprint {}…{suffix}", &hash[..19]);
    Ok(())
}
fn check_stale(a: &Args, dir: &Path, s: &mut State) -> Result<u8> {
    let l = &a.locale;
    let mut report = vec![];
    let before = st(&s.run["target"]["git"]["head"]);
    let current = git(&s.run["target"]["code"]);
    let after = st(&current["head"]);
    if !before.is_empty() && !after.is_empty() && before != after {
        report.push(l.format(
            "GIT: HEAD changed {0} → {1} since init.",
            &[
                before.get(..7).unwrap_or(before),
                after.get(..7).unwrap_or(after),
            ],
        ));
    }
    if let Some(file) = a.opt("url-snapshot")
        && truth(&s.run["target"]["urlSnapshotHash"])
        && s.run["target"]["urlSnapshotHash"] != sha(fs::read(file)?)
    {
        report.push(l.text("URL: the published HTML changed since the recorded snapshot. Compare the surfaces of open opportunities and manually mark the affected ones (work <ref> stale)."));
    }
    let code = s.run["target"]["code"].as_str().map(str::to_owned);
    let mut marked = false;
    if let Some(code) = code {
        for opp in s.all_mut()? {
            if opp["fingerprint"].is_null() || matches!(st(&opp["state"]), "closed" | "dismissed") {
                continue;
            }
            let paths = strs(&opp["fingerprint"]["paths"]);
            let state = hash_paths(&paths, Path::new(&code))?;
            if state["hash"] == opp["fingerprint"]["hash"] {
                continue;
            }
            let id = st(&opp["id"]).to_owned();
            let mut refs = vec![];
            for v in opp["variants"].as_array_mut().context("Missing variants")? {
                let vid = st(&v["id"]).to_owned();
                if vid == "V0" {
                    continue;
                }
                for r in v["revisions"].as_array_mut().context("Missing revisions")? {
                    if !matches!(
                        st(&r["work"]),
                        "proposed"
                            | "mock-building"
                            | "mock-ready"
                            | "review-requested"
                            | "blocked"
                    ) {
                        continue;
                    }
                    r["staleFrom"] = r["work"].clone();
                    r["work"] = json!("stale");
                    marked = true;
                    let rf = format!("{id}/{vid}/r{}", r["rev"]);
                    log(
                        dir,
                        json!({"kind":"work","ref":rf,"from":r["staleFrom"],"to":"stale","by":"controller","evidence":format!("surface files changed ({})",paths.join(", "))}),
                    )?;
                    refs.push(rf);
                }
            }
            let missing = strs(&state["missing"]);
            let missing = if missing.is_empty() {
                String::new()
            } else {
                l.format("; missing: {0}", &[&missing.join(", ")])
            };
            let affected = if refs.is_empty() {
                l.text("none (items in implementation/implemented are not marked; check them manually)")
            } else {
                refs.join(", ")
            };
            report.push(l.format(
                "{0}: files changed ({1}){2}. Stale: {3}",
                &[&id, &paths.join(", "), &missing, &affected],
            ));
        }
    }
    if marked {
        s.save(dir)?;
    }
    if report.is_empty() {
        println!("{}", l.text("NO_CHANGES in the recorded surfaces."));
        Ok(0)
    } else {
        println!("{}", report.join("\n"));
        Ok(4)
    }
}

fn show(a: &Args, dir: &Path, s: &State) -> Result<()> {
    let r = &s.run;
    let l = &a.locale;
    if a.has("json") {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({"run":r,"opportunities":s.all()}))?
        );
        return Ok(());
    }
    let id = st(&r["id"]);
    println!(
        "{}",
        l.format(
            "{0} — {1}\nmode={2}  workflow={3}  phase={4}  updated={5}",
            &[
                id,
                st(&r["title"]),
                st(&r["mode"]),
                r["workflow"].as_str().unwrap_or("full"),
                st(&r["phase"]),
                st(&r["updated"])
            ]
        )
    );
    let target = &r["target"];
    let g = &target["git"];
    let head = st(&g["head"]);
    let git = if head.is_empty() {
        String::new()
    } else {
        format!(
            " @ {} ({}{})",
            head.get(..7).unwrap_or(head),
            st(&g["branch"]),
            if truth(&g["dirty"]) {
                l.text(", dirty")
            } else {
                String::new()
            }
        )
    };
    println!(
        "{}: {} | {}{git}",
        l.text("target"),
        target["url"].as_str().unwrap_or("—"),
        target["code"].as_str().unwrap_or("—")
    );
    println!(
        "{}",
        l.format("next action: {0}", &[&l.text(st(&r["nextAction"]))])
    );
    let auth = &r["authorizations"];
    let media = &auth["media"];
    let paid = if truth(&media["authorized"]) {
        l.format(
            "authorized {0}/{1} {2}",
            &[
                &media["spent"].to_string(),
                &media["limit"].to_string(),
                st(&media["unit"]),
            ],
        )
    } else {
        l.text("not authorized")
    };
    println!(
        "{}",
        l.format(
            "media: {0}  publishing: {1}",
            &[
                &paid,
                &l.text(if truth(&auth["publish"]) {
                    "authorized"
                } else {
                    "not authorized"
                })
            ]
        )
    );
    if let Some(stages) = r["skippedStages"].as_object() {
        for (stage, skip) in stages {
            println!(
                "{}",
                l.format("skipped {0}: {1}", &[stage, st(&skip["reason"])])
            );
        }
    }
    let gaps = gaps(dir, r, l);
    println!(
        "{}",
        if gaps.is_empty() {
            l.text("stage gate: open (E1-E3 complete)")
        } else {
            l.format(
                "stage gate: {0} item(s) missing before E4/E6 (see next {1})",
                &[&gaps.len().to_string(), id],
            )
        }
    );
    for o in s.all() {
        let occasion = if o["kind"] == "seasonal" {
            format!(" [seasonal: {}]", st(&o["occasion"]))
        } else {
            String::new()
        };
        let suffix = |field: &str, key: &str| {
            let ids = strs(&o[field]);
            if ids.is_empty() {
                String::new()
            } else {
                l.format(key, &[&ids.join(", ")])
            }
        };
        println!(
            "\n{} [{}]{occasion} {} —{} {}{}{}",
            st(&o["id"]),
            st(&o["state"]),
            st(&o["title"]),
            st(&o["surface"]),
            st(&o["location"]),
            suffix("dependsOn", "  depends on {0}"),
            suffix("conflictsWith", "  conflicts with {0}")
        );
        for (v, r) in revisions(o) {
            if v["id"] == "V0" && r["decision"] == "undecided" {
                continue;
            }
            let label = l.text(match st(&r["decision"]) {
                "preview" => "selected for preview",
                "implement" => "chosen for implementation",
                other => other,
            });
            let name = st(&v["name"]).chars().take(28).collect::<String>();
            let name = format!("{name:28}");
            let preferred = if truth(&r["preferred"]) {
                l.text(" ★preferred")
            } else {
                String::new()
            };
            let preview = if truth(&r["preview"]) {
                l.format("  preview={0}", &[st(&r["preview"]["path"])])
            } else {
                String::new()
            };
            let fitness = arr(&r["feedback"]).len();
            let feedback = if fitness > 0 {
                l.format("  feedback={0}", &[&fitness.to_string()])
            } else {
                String::new()
            };
            println!(
                "{}",
                l.format(
                    "  {0}/r{1}  {2}  decision={3}{4}  work={5}{6}{7}",
                    &[
                        st(&v["id"]),
                        &r["rev"].to_string(),
                        &name,
                        &label,
                        &preferred,
                        st(&r["work"]),
                        &preview,
                        &feedback
                    ]
                )
            );
        }
    }
    let n = motion::inbox(dir)?.len();
    if n > 0 {
        println!(
            "{}",
            l.format(
                "\n{0} lab event(s) waiting for events-ingest.",
                &[&n.to_string()]
            )
        );
    }
    Ok(())
}
fn validate(a: &Args, dir: &Path, s: &State) -> Result<u8> {
    let l = &a.locale;
    let mut problems = vec![];
    if s.all()
        .iter()
        .flat_map(revisions)
        .any(|(v, r)| v["id"] != "V0" && matches!(st(&r["decision"]), "preview" | "implement"))
    {
        problems.extend(
            gaps(dir, &s.run, l)
                .into_iter()
                .map(|g| format!("GATE {g}")),
        );
    }
    for opp in s.all() {
        for (v, r) in revisions(opp) {
            let rf = ref_name(opp, v, r);
            if let Some(file) = r["file"].as_str() {
                let path = dir.join(file);
                if !path.exists() {
                    problems.push(l.format("MISSING proposal {0}: {1}", &[&rf, file]));
                } else if r["hash"] != sha(fs::read(path)?) {
                    problems.push(l.format("CHANGED proposal {0}: the file changed without a new revision (use variant-revise).",&[&rf]));
                }
            }
            if let Some(path) = r["preview"]["path"].as_str()
                && !path.starts_with("http:")
                && !path.starts_with("https:")
            {
                let p = absolute(dir.join(path))?;
                if !p.exists() {
                    problems.push(l.format("MISSING preview {0}: {1}", &[&rf, path]));
                } else if !r["preview"]["hash"].is_null()
                    && hash_paths(&[rel(dir, &p)], dir)?["hash"] != r["preview"]["hash"]
                {
                    problems.push(l.format("CHANGED preview {0}: the mock code changed since it was recorded (record it again or create a new revision).",&[&rf]));
                }
            }
        }
    }
    for (key, e) in media_entries(dir)? {
        if e["status"] == "done" && !dir.join(st(&e["path"])).exists() {
            problems.push(l.format("MISSING media asset {0}: {1}", &[&key, st(&e["path"])]));
        }
        if e["status"] == "claimed" {
            problems.push(l.format("PENDING media generation {0} without completion: reconcile with the provider before repeating.",&[&key]));
        }
    }
    for t in arr(&tasks(dir)?["tasks"])
        .iter()
        .filter(|t| t["status"] == "in_progress")
    {
        problems.push(l.format(
            "IN_PROGRESS task {0} ({1}): check the diff/result before re-dispatching.",
            &[st(&t["id"]), st(&t["ref"])],
        ));
    }
    if problems.is_empty() {
        println!("{}", l.text("OK state is consistent."));
        Ok(0)
    } else {
        println!("{}", problems.join("\n"));
        Ok(4)
    }
}
fn next(a: &Args, dir: &Path, s: &State) -> Result<()> {
    let l = &a.locale;
    let mut out = gaps(dir, &s.run, l)
        .iter()
        .map(|g| {
            l.format(
                "Stage gate (required before E4 preview or E6/E7 implement): {0}",
                &[g],
            )
        })
        .collect::<Vec<_>>();
    let count = motion::inbox(dir)?.len();
    if count > 0 {
        out.push(l.format(
            "Ingest {0} lab event(s): events-ingest {1}",
            &[&count.to_string(), st(&s.run["id"])],
        ));
    }
    for t in arr(&tasks(dir)?["tasks"])
        .iter()
        .filter(|t| t["status"] == "in_progress")
    {
        out.push(l.format(
            "Reconcile in-progress task {0} ({1}) before any new dispatch.",
            &[st(&t["id"]), st(&t["ref"])],
        ));
    }
    let mut waiting = vec![];
    for o in s
        .all()
        .iter()
        .filter(|o| !matches!(st(&o["state"]), "closed" | "dismissed" | "deferred"))
    {
        for (v, r) in revisions(o).filter(|(v, _)| v["id"] != "V0") {
            let rf = ref_name(o, v, r);
            let decision = st(&r["decision"]);
            let work = st(&r["work"]);
            let adjustments = arr(&r["feedback"])
                .iter()
                .filter(|f| f["type"] == "adjust")
                .collect::<Vec<_>>();
            if decision != "rejected"
                && let Some(last) = adjustments.last()
                && arr(&v["revisions"])
                    .last()
                    .is_some_and(|last| last["rev"] == r["rev"])
            {
                let next = r["rev"].as_u64().unwrap_or(1) + 1;
                out.push(l.format(
                    r#"{0}: {1} adjustment request(s) — generate r{2} (latest: "{3}")."#,
                    &[
                        &rf,
                        &adjustments.len().to_string(),
                        &next.to_string(),
                        st(&last["text"]),
                    ],
                ));
            }
            let status = match (work, decision) {
                ("stale", _) => {
                    "{0}: stale — revalidate against the current target or create a new revision."
                }
                ("proposed" | "mock-building", "preview") => "{0}: build mock (lab).",
                ("mock-ready", _)
                    if !truth(&r["reviewed"])
                        && !matches!(st(&s.run["workflow"]), "motion" | "seasonal") =>
                {
                    "{0}: mock ready — independent critic review and presentation in the lab."
                }
                ("proposed" | "mock-ready" | "review-requested" | "mock-building", "implement") => {
                    "{0}: implement in the target (create tasks)."
                }
                ("implemented", _) => "{0}: verify integration (diff + rendered experience).",
                _ => "",
            };
            if !status.is_empty() {
                out.push(l.format(status, &[&rf]));
            }
            if decision == "undecided" && work == "proposed" {
                waiting.push(rf);
            }
        }
    }
    if s.all().is_empty() {
        out.push(l.format(
            "Phase {0}: {1}",
            &[st(&s.run["phase"]), &l.text(st(&s.run["nextAction"]))],
        ));
    }
    if !waiting.is_empty() {
        out.push(l.format("Waiting for the user's choice: {0}", &[&waiting.join(", ")]));
    }
    if out.is_empty() {
        println!(
            "{}",
            l.text("Nothing pending. Offer a new round, another opportunity, or closing.")
        );
    } else {
        for (i, line) in out.iter().enumerate() {
            println!("{}. {line}", i + 1);
        }
    }
    Ok(())
}
pub(super) fn diagnostics(dir: &Path, run: &V, l: &Locale) -> V {
    let reports = std::iter::once("recon")
        .chain(roles(run).iter().copied())
        .chain(std::iter::once("consolidated"))
        .map(|role| {
            let title = match role {
                "recon" => "Reconnaissance",
                "ux" => "UX",
                "art-direction" => "Art direction",
                "motion-media" => "Motion and media",
                "a11y-perf" => "Accessibility and performance",
                "seasonal" => "Seasonal opportunities",
                _ => "Consolidated findings",
            };
            let file = format!("{role}.md");
            let skip = &run["skippedStages"][format!("e2.{role}")];
            if evidence(dir, &file) {
                json!({"title":title,"status":"recorded","file":format!("evidence/{file}")})
            } else if truth(skip) {
                json!({"title":title,"status":"skipped","detail":skip["reason"]})
            } else {
                json!({"title":title,"status":"pending"})
            }
        })
        .collect::<Vec<_>>();
    let mut report = json!({"reports":reports});
    let path = dir.join("evidence/checks.json");
    if !path.exists() {
        return report;
    }
    let checks = (|| -> Result<Vec<V>> {
        let raw = read(path)?;
        let list = raw["checks"]
            .as_array()
            .context(l.text("Expected a checks array."))?;
        let mut seen = HashSet::new();
        let mut checks = vec![];
        for (i, check) in list.iter().enumerate() {
            let id = st(&check["id"]);
            if id.trim().is_empty()
                || !seen.insert(id)
                || st(&check["title"]).trim().is_empty()
                || !matches!(
                    st(&check["status"]),
                    "pass" | "issue" | "skipped" | "blocked" | "pending"
                )
                || (!check["detail"].is_null() && !check["detail"].is_string())
                || (!check["opportunity"].is_null()
                    && numeric_id(st(&check["opportunity"]), "O-").is_none())
            {
                return Err(anyhow!(
                    l.format("Invalid check at position {0}.", &[&(i + 1).to_string()])
                ));
            }
            let mut clean = Map::new();
            for name in ["id", "title", "status", "detail", "opportunity"] {
                if let Some(value) = check.get(name) {
                    clean.insert(name.into(), value.clone());
                }
            }
            checks.push(V::Object(clean));
        }
        Ok(checks)
    })();
    match checks {
        Ok(checks) => report["checks"] = json!(checks),
        Err(e) => report["error"] = json!(format!("Cannot read evidence/checks.json: {e:#}")),
    }
    report
}
pub(super) fn handle(action: &str, a: &Args, dir: &Path, s: &mut State) -> Result<u8> {
    let l = &a.locale;
    let rf = a.pos(1);
    match action {
        "media" => return media(a, dir, s),
        "task" => task(a, dir, s)?,
        "fingerprint" => fingerprint(a, dir, s)?,
        "check-stale" => return check_stale(a, dir, s),
        "show" => show(a, dir, s)?,
        "next" => next(a, dir, s)?,
        "validate" => return validate(a, dir, s),
        "reviewed" => {
            let target = Reference::parse(s, rf, true, l)?;
            let file = a
                .opt("file")
                .filter(|p| dir.join(p).exists())
                .context(l.text("Provide --file with the review saved in reviews/."))?;
            let independent = !a.has("self");
            target.rev_mut(s)["reviewed"] = json!({"file":file,"by":a.opt("by").unwrap_or_else(||"critic".into()),"independent":independent,"ts":now()});
            s.save(dir)?;
            log(
                dir,
                json!({"kind":"review","ref":rf,"to":file,"by":"controller","reason":if independent{"independent critic"}else{"sequential pass without an independent agent"}}),
            )?;
            println!(
                "{}",
                l.format(
                    "OK {0}: review recorded ({1})",
                    &[
                        rf,
                        &l.text(if independent {
                            "independent"
                        } else {
                            "same session — not an independent review"
                        })
                    ]
                )
            );
        }
        "ruling" => {
            let words = a.pos[1..].join(" ");
            if words.trim().is_empty() {
                return Err(anyhow!(l.text(r#"Write the ruling: jiu ruling <R> "<what was decided and why>" [--ref O-01/V2/r1|T-001] [--cost "<what it costs if wrong>"]."#)));
            }
            let reference = a.opt("ref");
            if let Some(rf) = &reference
                && numeric_id(rf, "T-").is_none()
            {
                Reference::parse(s, rf, false, l)?;
            }
            log(
                dir,
                json!({"kind":"ruling","ref":reference,"by":"controller","reason":words.trim(),"cost":a.opt("cost").unwrap_or_default()}),
            )?;
            let suffix = reference
                .map(|r| l.format(" for {0}", &[&r]))
                .unwrap_or_default();
            println!("{}", l.format("OK ruling recorded{0}", &[&suffix]));
        }
        "rulings" => {
            let records = jsonl(dir.join("decisions.jsonl"))?;
            let mut n = 0;
            for r in records
                .iter()
                .filter(|r| matches!(st(&r["kind"]), "ruling" | "skip-stage"))
            {
                n += 1;
                let ts = st(&r["ts"]);
                let ts = ts.get(..16).unwrap_or(ts);
                let rf = r["ref"]
                    .as_str()
                    .map(|r| format!(" [{r}]"))
                    .unwrap_or_default();
                let reason = st(&r["reason"]);
                let reason = if r["kind"] == "skip-stage" {
                    l.format("stage skipped: {0}", &[reason])
                } else {
                    reason.into()
                };
                let cost = r["cost"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .map(|c| l.format(" — if wrong: {0}", &[c]))
                    .unwrap_or_default();
                println!("{n}. {ts}{rf} {reason}{cost}");
            }
            if n == 0 {
                println!("NO_RULINGS");
            }
        }
        _ => unreachable!(),
    }
    Ok(0)
}
