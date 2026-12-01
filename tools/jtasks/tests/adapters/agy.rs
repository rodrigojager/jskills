use super::support::Fixture;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

// Substitute for agy 1.5.20 print mode: one stream-json user message on stdin,
// stream-json records out (init, step_update, result). No account turn, no
// network and no native conversation store.
const SUBSTITUTE: &str = r#"
import json, os, subprocess, sys
from pathlib import Path
mode=sys.argv[1]
args=sys.argv[2:]
lines=[l for l in sys.stdin.buffer.read().decode('utf-8').splitlines() if l.strip()]
message=json.loads(lines[0])
prompt=message['message']['content']
Path('seen.json').write_text(json.dumps({'args':args,'stdin_lines':len(lines),'event':message['event'],'role':message['message']['role'],'prompt':prompt,'cwd':os.getcwd(),'data_dir':os.environ.get('JTASKS_DATA_DIR')}))
schema=json.loads(Path(args[args.index('--json-schema')+1]).read_text())
conversation=args[args.index('--conversation')+1] if '--conversation' in args else 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa'
permission='always-proceed' if '--dangerously-skip-permissions' in args else 'request-review'
if mode=='permission': permission='request-review'
result={k:v['const'] for k,v in schema['properties'].items() if 'const' in v}
result.update(outcome='completed',summary='substitute completed')
def emit(v):
    data=(json.dumps(v,ensure_ascii=False)+'\n').encode()
    for offset in range(0,len(data),7): os.write(1,data[offset:offset+7])
emit({'event':'init','conversation_id':conversation,'init':{'model':args[args.index('--model')+1],'cwd':os.getcwd(),'tools':['run_command'],'permission_mode':permission}})
emit({'event':'future.event','raw':{'unknown':'preserved'}})
emit({'event':'step_update','step_update':{'conversation_id':conversation,'step_index':0,'state':'DONE','step_type':'user_input'}})
emit({'event':'step_update','step_update':{'conversation_id':conversation,'step_index':1,'state':'DONE','step_type':'agent_response','text_delta':'日本語 '+json.dumps(result)}})
emit({'event':'step_update','step_update':{'conversation_id':'bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb','step_index':0,'state':'DONE','step_type':'tool','tool_name':'run_command'}})
if mode=='oversized-step':
    big='日本語 \\"quoted\\"\n'+'x'*80000
    os.write(1,(json.dumps({'event':'step_update','step_update':{'conversation_id':conversation,'step_index':2,'state':'DONE','step_type':'tool','tool_name':'view_file','tool_info':{'name':'view_file','output':big}}},ensure_ascii=False)+'\n').encode())
if mode in ('same','conflict','client'):
    summary='conflicting client' if mode=='conflict' else result['summary']
    subprocess.run([os.environ['JTASKS_BIN'],'result','--receipt','scoped-receipt','--outcome','completed','--summary',summary],check=True,stdout=subprocess.DEVNULL)
native={'conversation_id':conversation,'status':'SUCCESS','response':json.dumps(result),'duration_seconds':1.0,'num_turns':1,'usage':{'input_tokens':1,'output_tokens':1,'total_tokens':2}}
if mode not in ('missing','client','denied'): native['structured_output']=result
if mode=='denied': native['denied_actions']=[{'action':'run_command','display_name':'Run command'}]
if mode=='invalid': native['structured_output']='ordinary prose'
if mode=='identity': result['task_id']='OTHER'
if mode=='empty': result['summary']=' '
if mode=='error':
    native.update(status='ERROR',error='authentication rejected')
    native.pop('structured_output',None)
if mode=='mismatch': native['conversation_id']='88888888-8888-4888-8888-888888888888'
if mode=='oversized-result':
    native['response']='x'*150000
    os.write(1,(json.dumps({'event':'result','result':native})+'\n').encode())
elif mode!='noterminal': emit({'event':'result','result':native})
if mode=='partial': os.write(1,b'{"unfinished":')
os.write(2,b'available diagnostic bytes\n')
sys.exit(1 if native['status']=='ERROR' else 0)
"#;

// Aliases and catalog reads stay in this fixture; the user's alias store is
// never read or written.
fn command(f: &Fixture) -> Command {
    let mut command = f.command();
    command.env("JTASKS_CONFIG_HOME", f.root.join("isolated-user-config"));
    command
}
fn call(f: &Fixture, args: &[&str]) -> Output {
    command(f).args(args).output().unwrap()
}
fn import(f: &Fixture, mut tasks: Value) {
    for task in tasks.as_array_mut().unwrap() {
        task["unknown_capabilities"] = json!({
            "actor": "adapter-acceptance",
            "reason": "Isolated agy protocol substitute; no catalog or account is asserted"
        });
    }
    let path = f.plan(tasks);
    let output = call(f, &["import", path.to_str().unwrap(), "--run", "demo"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
fn snapshot(f: &Fixture) -> Value {
    let output = call(f, &["status", "--run", "demo"]);
    serde_json::from_slice(&output.stdout)
        .unwrap_or_else(|_| panic!("{}", String::from_utf8_lossy(&output.stderr)))
}
fn read(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn script(f: &Fixture) -> PathBuf {
    let script = f.root.join("substitute.py");
    fs::write(&script, SUBSTITUTE).unwrap();
    script
}
fn executor(f: &Fixture, mode: &str) -> Value {
    json!({"kind":"agy","executable":"python","launcher_args":[script(f),mode],
        "prompt":"literal ; $(Write-Output INJECTED) `echo wrong` \"quotes\"\nUnicode: 日本語",
        "model":"gemini-test-model","provider":"google","effort":"high"})
}
fn setup(mode: &str) -> Fixture {
    let f = Fixture::new();
    let executor = executor(&f, mode);
    import(
        &f,
        json!([{"id":"T01","title":"Direct agy","executor":executor}]),
    );
    f
}
fn run(f: &Fixture) -> Value {
    let output = call(f, &["run", "--run", "demo"]);
    assert!(
        matches!(output.status.code(), Some(0 | 3)),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    snapshot(f)
}
fn dir(f: &Fixture, status: &Value) -> PathBuf {
    let attempt = status["tasks"][0]["attempts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|attempt| attempt["id"] != "prior")
        .unwrap();
    f.data
        .join("attempts")
        .join(attempt["id"].as_str().unwrap())
}
fn attempt_summary(f: &Fixture) -> String {
    Connection::open(f.data.join("state.sqlite3"))
        .unwrap()
        .query_row(
            "SELECT summary FROM attempts WHERE id<>'prior' ORDER BY rowid LIMIT 1",
            [],
            |r| r.get::<_, Option<String>>(0),
        )
        .unwrap()
        .unwrap_or_default()
}

#[test]
fn public_cli_sends_one_stream_json_message_and_accepts_root_structured_output() {
    let f = setup("valid");
    let status = run(&f);
    assert_eq!(status["complete"], true, "{status}");
    let dir = dir(&f, &status);
    let observation = read(dir.join("agy-observation.json"));
    assert_eq!(
        observation["conversation_id"],
        "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa"
    );
    assert_eq!(observation["unknown_records"], 1);
    assert_eq!(observation["invalid_records"], 0);
    assert_eq!(observation["activity_records"], 3);
    assert_eq!(observation["native_model"], "gemini-test-model");
    assert_eq!(observation["native_permissions"], "always-proceed");
    assert_eq!(observation["result_source"], "native_structured_output");
    assert_eq!(attempt_summary(&f), "substitute completed");
    assert_eq!(
        fs::read_to_string(dir.join("stderr.log")).unwrap(),
        "available diagnostic bytes\n"
    );
    let seen = read(f.root.join("seen.json"));
    assert_eq!(seen["stdin_lines"], 1);
    assert_eq!(seen["event"], "user");
    assert_eq!(seen["role"], "user");
    let prompt = seen["prompt"].as_str().unwrap();
    assert!(prompt.contains("$(Write-Output INJECTED)") && prompt.contains("日本語"));
    assert!(prompt.contains("## Long commands") && prompt.contains("jtasks exec run --request-id"));
    assert!(prompt.contains("response schema is enforced natively"));
    let args = seen["args"].as_array().unwrap();
    for option in [
        "-p=",
        "--input-format",
        "--output-format",
        "stream-json",
        "--disable-slash-commands",
        "--json-schema",
        "--model",
        "gemini-test-model",
        "--effort",
        "high",
        "--dangerously-skip-permissions",
    ] {
        assert!(args.contains(&json!(option)), "missing {option}: {args:?}");
    }
    // Autonomous: no terminal sandbox, no implicit conversation, and the
    // ignored provider never reaches the command line.
    for absent in [
        "--sandbox",
        "--continue",
        "-c",
        "--conversation",
        "google",
        "-p",
    ] {
        assert!(!args.contains(&json!(absent)), "unexpected {absent}");
    }
    assert_eq!(
        fs::canonicalize(seen["cwd"].as_str().unwrap()).unwrap(),
        fs::canonicalize(&f.root).unwrap()
    );
    assert_eq!(
        fs::canonicalize(seen["data_dir"].as_str().unwrap()).unwrap(),
        fs::canonicalize(&f.data).unwrap()
    );
    let launch = read(dir.join("agy-launch.json"));
    assert_eq!(launch["capabilities"]["structured_native_final"], true);
    assert_eq!(
        launch["capabilities"]["permissions"],
        json!(["--dangerously-skip-permissions"])
    );
    assert_eq!(launch["configuration"]["provider"], "google");
    assert!(launch["resume_conversation"].is_null());
    assert_eq!(read(dir.join("custody.json"))["empty"], true);
}

#[test]
fn only_root_structured_output_or_scoped_client_can_complete() {
    for (mode, completed, state) in [
        ("missing", false, "retry_exhausted"),
        ("noterminal", false, "retry_exhausted"),
        ("denied", false, "retry_exhausted"),
        ("client", true, "completed"),
        ("same", true, "completed"),
        ("conflict", false, "retry_exhausted"),
        ("invalid", false, "retry_exhausted"),
        ("identity", false, "retry_exhausted"),
        ("empty", false, "retry_exhausted"),
        ("error", false, "needs_intervention"),
        ("mismatch", false, "retry_exhausted"),
        ("permission", false, "retry_exhausted"),
        ("partial", false, "retry_exhausted"),
    ] {
        let f = setup(mode);
        let status = run(&f);
        assert_eq!(status["complete"], completed, "{mode}: {status}");
        assert_eq!(status["tasks"][0]["state"], state, "{mode}: {status}");
        let observation = read(dir(&f, &status).join("agy-observation.json"));
        match mode {
            "client" => assert_eq!(observation["result_source"], "scoped_client"),
            "same" => {
                assert_eq!(
                    observation["result_source"],
                    "deduplicated_native_and_scoped_client"
                );
                let conn = Connection::open(f.data.join("state.sqlite3")).unwrap();
                assert_eq!(
                    conn.query_row("SELECT count(*) FROM receipts", [], |r| r.get::<_, i64>(0))
                        .unwrap(),
                    1
                );
            }
            "missing" => assert!(
                attempt_summary(&f).contains("native result lacks structured_output"),
                "{}",
                attempt_summary(&f)
            ),
            "denied" => {
                assert_eq!(observation["denied_actions"], json!(["run_command"]));
                assert!(
                    attempt_summary(&f).contains("after denied actions: run_command"),
                    "{}",
                    attempt_summary(&f)
                );
            }
            "error" => assert_eq!(observation["failure_class"], "authentication_or_access"),
            "permission" => assert!(
                attempt_summary(&f).contains("permission mode differs"),
                "{}",
                attempt_summary(&f)
            ),
            "partial" => {
                assert_eq!(observation["invalid_records"], 1);
                assert!(
                    fs::read_to_string(dir(&f, &status).join("stdout.log"))
                        .unwrap()
                        .ends_with("{\"unfinished\":")
                );
            }
            _ => {}
        }
    }
}

#[test]
fn oversized_tool_step_is_activity_but_an_oversized_result_is_rejected() {
    let f = setup("oversized-step");
    let status = run(&f);
    let observation = read(dir(&f, &status).join("agy-observation.json"));
    assert_eq!(status["complete"], true, "{observation}");
    assert!(observation["protocol_error"].is_null());
    assert_eq!(observation["activity_records"], 4);
    assert_eq!(observation["invalid_records"], 0);
    assert_eq!(
        observation["decoding"]["gaps"][0]["reason"],
        "oversized_record"
    );

    let f = setup("oversized-result");
    let status = run(&f);
    let observation = read(dir(&f, &status).join("agy-observation.json"));
    assert_eq!(status["complete"], false, "{observation}");
    assert!(
        attempt_summary(&f).contains("oversized record at"),
        "{}",
        attempt_summary(&f)
    );
}

fn prior(f: &Fixture, task: &str, conversation: &str) {
    let path = f.data.join("attempts/prior");
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("agy-observation.json"),serde_json::to_vec(&json!({"task_id":task,"attempt_id":"prior","conversation_id":conversation,
        "completed_turn":false,"protocol_error":null,"unknown_records":0,"invalid_records":0,"activity_records":0,"raw_stdout":"stdout.log","raw_stderr":"stderr.log",
        "failure_class":"transient_service_or_connection","native_model":null,"native_permissions":null,"denied_actions":[],"result_source":null})).unwrap()).unwrap();
    let conn = Connection::open(f.data.join("state.sqlite3")).unwrap();
    conn.execute(
        "INSERT INTO attempts(id,run_id,task_id,state,effective_profile) VALUES('prior','demo','T01','retired',json_object('values',json_object('recovery_executor',json_object('kind','agy'))))",
        [],
    )
    .unwrap();
}

#[test]
fn resume_uses_the_exact_recorded_conversation_and_restricted_sandbox() {
    let f = Fixture::new();
    let mut config = executor(&f, "valid");
    config["resume_attempt"] = json!("prior");
    config["permissions"] = json!("restricted");
    import(&f, json!([{"id":"T01","title":"Resume","executor":config}]));
    let conversation = "12345678-1234-4234-8234-123456789abc";
    prior(&f, "T01", conversation);
    f.prepare_native_resume();
    let status = run(&f);
    assert_eq!(status["complete"], true, "{status}");
    let args = read(f.root.join("seen.json"))["args"]
        .as_array()
        .unwrap()
        .clone();
    assert!(
        args.windows(2)
            .any(|w| w == [json!("--conversation"), json!(conversation)])
    );
    assert!(!args.contains(&json!("--continue")));
    assert!(
        args.contains(&json!("--sandbox"))
            && args.contains(&json!("--dangerously-skip-permissions"))
    );
    let launch = read(dir(&f, &status).join("agy-launch.json"));
    assert_eq!(launch["resume_conversation"], conversation);
    assert_eq!(
        launch["capabilities"]["permissions"],
        json!(["--sandbox", "--dangerously-skip-permissions"])
    );
}

#[test]
fn foreign_resume_and_invalid_selectors_never_spawn() {
    for (field, value) in [
        ("resume_attempt", json!("foreign")),
        ("effort", json!("invented")),
        ("model", json!("-p")),
        ("model", json!("two words")),
    ] {
        let f = Fixture::new();
        let mut config = executor(&f, "valid");
        config[field] = value;
        import(
            &f,
            json!([{"id":"T01","title":"Invalid agy config","executor":config}]),
        );
        let output = call(&f, &["run", "--run", "demo"]);
        assert!(!output.status.success(), "{field}");
        assert!(!f.root.join("seen.json").exists(), "{field} spawned");
    }
}

#[test]
fn alias_with_the_shared_shape_resolves_to_agy() {
    let f = Fixture::new();
    let script = script(&f);
    fs::create_dir_all(f.data.join("config")).unwrap();
    fs::write(f.data.join("config/profiles.json"),serde_json::to_vec(&json!({"schema_version":1,"profiles":{
        "gemini":{"agent":"agy","provider":"google","model":"profile-model","effort":"medium","autonomy":"restricted","executable":"python","launcher_args":[script,"valid"]}
    }})).unwrap()).unwrap();
    import(
        &f,
        json!([{"id":"T01","title":"Alias agy","executor":{"kind":"profile","alias":"gemini","overrides":{"model":"task-model","effort":"high"}}}]),
    );
    let status = run(&f);
    assert_eq!(status["complete"], true, "{status}");
    let args = read(f.root.join("seen.json"))["args"]
        .as_array()
        .unwrap()
        .clone();
    assert!(
        args.windows(2)
            .any(|w| w == [json!("--model"), json!("task-model")])
    );
    assert!(
        args.windows(2)
            .any(|w| w == [json!("--effort"), json!("high")])
    );
    assert!(args.contains(&json!("--sandbox")));
    let snapshot = &status["tasks"][0]["attempts"][0]["effective_profile"];
    assert_eq!(snapshot["values"]["agent"], "agy");
    assert_eq!(snapshot["values"]["provider"], "google");
    assert_eq!(snapshot["values"]["autonomy"], "restricted");
    assert_eq!(snapshot["origins"]["model"], "task");
    let config = read(dir(&f, &status).join("agy-launch.json"));
    assert_eq!(config["configuration"]["provider"], "google");
    assert_eq!(config["configuration"]["model"], "task-model");
}

#[test]
fn alias_store_accepts_agy_and_rejects_options_it_does_not_have() {
    let f = Fixture::new();
    let file = f.root.join("alias.json");
    let set = |value: Value| {
        fs::write(&file, serde_json::to_vec(&value).unwrap()).unwrap();
        call(
            &f,
            &[
                "profiles",
                "set",
                "gemini",
                "--file",
                file.to_str().unwrap(),
                "--scope",
                "user",
            ],
        )
    };
    let accepted = set(json!({"agent":"agy","model":"gemini-4-neon-high","provider":"google"}));
    assert!(
        accepted.status.success(),
        "{}",
        String::from_utf8_lossy(&accepted.stderr)
    );
    let saved = read(f.root.join("isolated-user-config/profiles.json"));
    assert_eq!(saved["profiles"]["gemini"]["executor"], "agy");
    let shown = call(&f, &["profiles", "show", "gemini", "--resolved"]);
    assert!(
        shown.status.success(),
        "{}",
        String::from_utf8_lossy(&shown.stderr)
    );
    let shown: Value = serde_json::from_slice(&shown.stdout).unwrap();
    assert_eq!(shown["values"]["executor"], "agy", "{shown}");
    let refused = set(json!({"agent":"agy-next","model":"m"}));
    assert!(!refused.status.success());
    assert!(String::from_utf8_lossy(&refused.stderr).contains("codex, claude, opencode or agy"));
}

#[test]
fn agy_observer_runs_sandboxed_without_skipped_permissions() {
    let f = Fixture::new();
    let launcher = f.root.join("agy-observer.py");
    fs::write(&launcher, r#"import json, os, sys
from pathlib import Path
args = sys.argv[1:]
assert args[args.index('--model') + 1] == 'gemini-observer'
assert '--sandbox' in args and '--dangerously-skip-permissions' not in args and '--conversation' not in args
assert not any(k.startswith('JTASKS_') for k in os.environ)
message = json.loads(sys.stdin.readline())
schema = json.loads(Path(args[args.index('--json-schema') + 1]).read_text())
assert 'RESPONSE SCHEMA:' in message['message']['content']
p = schema['properties']
result = {k:p[k]['const'] for k in ['run','task','attempt','review','generation']}
result.update(decision='retry', rationale='No execution progress', evidence=['commands'], delay_cause='Stalled command', next_review_after_seconds=None)
conversation = 'cccccccc-cccc-4ccc-8ccc-cccccccccccc'
print(json.dumps({'event':'init','conversation_id':conversation,'init':{'model':'gemini-observer','permission_mode':'request-review'}}))
print(json.dumps({'event':'result','result':{'conversation_id':conversation,'status':'SUCCESS','response':json.dumps(result),'structured_output':result}}))
"#).unwrap();
    let mut a = super::support::task("A", &[], "silent", "");
    a["executor"]["delay_ms"] = json!(30000);
    a["estimate_seconds"] = json!(1);
    a["reviews"] = json!({
        "max_calls":1,"deadline_seconds":30,
        "observer_unknown_capabilities":{"actor":"test","reason":"synthetic agy protocol"},
        "observer":{"agent":"agy","provider":"google","model":"gemini-observer","executable":"python","launcher_args":[launcher]}
    });
    let path = f.plan(json!([a]));
    let output = call(&f, &["import", path.to_str().unwrap(), "--run", "demo"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = command(&f)
        .args(["run", "--run", "demo"])
        .env("JTASKS_SHUTDOWN_GRACE_MS", "0")
        .env("JTASKS_SHUTDOWN_FORCE_MS", "2000")
        .output()
        .unwrap();
    assert_eq!(
        output.status.code(),
        Some(3),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let status = snapshot(&f);
    assert_eq!(
        status["tasks"][0]["attempts"][0]["review"]["actual_calls"],
        1
    );
    let conn = Connection::open(f.data.join("state.sqlite3")).unwrap();
    let response: String = conn
        .query_row(
            "SELECT response FROM reviewer_calls WHERE state='finished' LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(&response).unwrap()["rationale"],
        "No execution progress"
    );
    let recorded: String = conn
        .query_row(
            "SELECT selection FROM reviewer_selections LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();
    let recorded: Value = serde_json::from_str(&recorded).unwrap();
    assert_eq!(recorded["values"]["agent"], "agy");
    assert_eq!(recorded["observer"]["kind"], "agy");
}
