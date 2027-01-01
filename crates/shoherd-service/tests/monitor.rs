//! 匿名のログと固定のプロセス一覧で、監視全体を確かめる。

use std::fs::{self, File, FileTimes, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use serde_json::{Value, json};
use shoherd_adapters::{HarnessHomes, ProcessInfo, ProcessPlace, ProcessSource, ProcessTable};
use shoherd_core::{
    Alert, AlertKind, Machine, Millis, Origin, ProcessState, Session, Snapshot, Status, Summary,
    TerminateBlock,
};
use shoherd_service::{Monitor, Settings, Store};

/// 2026-12-24T01:00:00Z
const START: Millis = 1_798_074_000_000;
const MINUTE: Millis = 60_000;

#[derive(Clone, Default)]
struct FakeProcesses(Arc<Mutex<Vec<ProcessInfo>>>);

impl ProcessSource for FakeProcesses {
    fn list(&mut self) -> Option<ProcessTable> {
        Some(ProcessTable::new(self.0.lock().unwrap().clone()))
    }

    fn places(&self) -> Vec<ProcessPlace> {
        Vec::new()
    }

    fn machine(&self) -> Machine {
        Machine {
            cores: 10,
            memory: 32 << 30,
            has_gpu: true,
        }
    }
}

struct World {
    dir: tempfile::TempDir,
    processes: FakeProcesses,
    monitor: Monitor,
    store: Store,
}

impl World {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let homes = HarnessHomes {
            claude: dir.path().join("claude"),
            codex: dir.path().join("codex"),
            t3: vec![dir.path().join("t3")],
            orca: vec![dir.path().join("orca")],
            cmux: dir.path().join("cmux"),
            gemini: dir.path().join("gemini"),
            grok: dir.path().join("grok"),
            opencode: dir.path().join("opencode"),
            opencode_config: dir.path().join("opencode-config"),
            others: Vec::new(),
        };
        fs::create_dir_all(homes.claude.join("sessions")).unwrap();
        let processes = FakeProcesses::default();
        Self {
            monitor: Monitor::new(homes, Box::new(processes.clone()), 1),
            store: Store::open(&dir.path().join("config")),
            processes,
            dir,
        }
    }

    fn repo(&self, name: &str) -> PathBuf {
        let path = self.dir.path().join(name);
        fs::create_dir_all(path.join(".git")).unwrap();
        path
    }

    fn append(&self, path: &Path, at: Millis, lines: &[Value]) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap();
        for line in lines {
            writeln!(file, "{line}").unwrap();
        }
        touch(&file, at);
    }

    /// Claude Code のセッションを1つ動かし、ログのパスを返す。
    fn claude(&self, id: &str, pid: u32, cwd: &Path, lines: &[Value]) -> PathBuf {
        let path = self
            .dir
            .path()
            .join("claude/projects/-w")
            .join(format!("{id}.jsonl"));
        let mut first = user(0, "一覧を直して");
        first["cwd"] = json!(cwd);
        first["sessionId"] = json!(id);
        first["entrypoint"] = json!("cli");
        self.append(&path, START, &[first]);
        self.append(&path, START, lines);
        fs::write(
            self.dir.path().join(format!("claude/sessions/{pid}.json")),
            json!({"pid": pid, "sessionId": id, "startedAt": START, "status": "busy"}).to_string(),
        )
        .unwrap();
        self.processes.0.lock().unwrap().push(ProcessInfo {
            pid,
            parent: Some(1),
            group: Some(pid),
            started_at: START,
            name: "claude".into(),
            args: vec!["claude".into()],
            cpu: 5.0,
            gpu: 0.0,
            memory: 1 << 20,
            ..ProcessInfo::default()
        });
        path
    }

    fn tick(&mut self, minutes: Millis) -> (Snapshot, Vec<Alert>) {
        self.monitor.tick(&self.store, START + minutes * MINUTE)
    }

    fn sessions(&mut self, minutes: Millis) -> Vec<Session> {
        self.tick(minutes).0.sessions
    }
}

fn touch(file: &File, at: Millis) {
    let time = UNIX_EPOCH + Duration::from_millis(at.try_into().unwrap());
    file.set_times(FileTimes::new().set_modified(time)).unwrap();
}

fn time(minute: u32) -> String {
    format!("2026-12-24T01:{minute:02}:00Z")
}

fn user(minute: u32, text: &str) -> Value {
    json!({"type": "user", "timestamp": time(minute), "message": {"role": "user", "content": text}})
}

fn edit(minute: u32, path: &Path) -> Value {
    json!({"type": "user", "timestamp": time(minute), "toolUseResult": {"filePath": path},
           "message": {"role": "user", "content": [{"type": "tool_result", "tool_use_id": "t"}]}})
}

fn call(minute: u32, command: &str) -> Value {
    json!({"type": "assistant", "timestamp": time(minute), "message": {"id": "m", "stop_reason": "tool_use",
           "content": [{"type": "tool_use", "id": "t", "name": "Bash", "input": {"command": command}}]}})
}

fn reply(minute: u32, text: &str) -> Value {
    json!({"type": "assistant", "timestamp": time(minute), "message": {"id": "end", "stop_reason": "end_turn",
           "content": [{"type": "text", "text": text}]}})
}

fn kinds(alerts: &[Alert]) -> Vec<AlertKind> {
    alerts.iter().map(|alert| alert.kind).collect()
}

#[test]
fn a_silent_tool_becomes_stalled_and_is_reported_once() {
    let mut world = World::new();
    let repo = world.repo("app");
    world.claude("s1", 10, &repo, &[call(0, "pnpm test --token abc")]);

    // 監視は2秒ごとに続く。間があくとスリープとみなされるため、1分以内に刻む。
    let mut alerts = Vec::new();
    let mut last = None;
    for minute in 0..=12 {
        let (snapshot, new) = world.tick(minute);
        alerts.extend(new);
        last = snapshot.sessions.into_iter().next();
    }
    let session = last.unwrap();
    assert_eq!(kinds(&alerts), [AlertKind::Stalled]);
    assert_eq!(session.status, Status::Stalled);
    assert_eq!(session.project, "app");
    assert_eq!(session.title.as_deref(), Some("一覧を直して"));
    assert_eq!(session.turn_started_at, Some(START));
    assert_eq!(session.process.pid, Some(10));
    let Summary::NoOutput {
        call: Some(tool),
        since,
    } = &session.summary
    else {
        panic!("{:?}", session.summary);
    };
    assert_eq!(tool.detail.as_deref(), Some("pnpm test --token ***"));
    assert_eq!(*since, START);
}

#[test]
fn waiting_for_permission_is_reported_only_while_claude_asks() {
    let mut world = World::new();
    let repo = world.repo("app");
    world.claude("s1", 10, &repo, &[call(0, "pnpm publish")]);
    let record = world.dir.path().join("claude/sessions/10.json");
    let says = |status: &str, reason: &str, minute: Millis| {
        let record_text = json!({"pid": 10, "sessionId": "s1", "startedAt": START, "status": status,
            "waitingFor": reason, "statusUpdatedAt": START + minute * MINUTE});
        fs::write(&record, record_text.to_string()).unwrap();
    };
    let look = |world: &mut World, minute: Millis| {
        let (snapshot, alerts) = world.tick(minute);
        (snapshot.sessions[0].status, kinds(&alerts))
    };
    assert_eq!(look(&mut world, 0), (Status::Running, vec![]));

    says("waiting", "permission prompt", 1);
    assert_eq!(look(&mut world, 1), (Status::Waiting, vec![]));
    let reported = (Status::Waiting, vec![AlertKind::Question]);
    assert_eq!(look(&mut world, 2), reported);
    assert_eq!(look(&mut world, 3), (Status::Waiting, vec![]));

    // 許可した後の長いコマンドと、利用者が設定の画面を開いただけのとき。
    says("busy", "", 3);
    assert_eq!(look(&mut world, 4), (Status::Running, vec![]));
    says("waiting", "dialog open", 4);
    assert_eq!(look(&mut world, 5), (Status::Running, vec![]));
}

#[test]
fn completion_is_reported_once_with_its_duration() {
    let mut world = World::new();
    let repo = world.repo("app");
    let log = world.claude("s1", 10, &repo, &[call(0, "ls")]);
    assert_eq!(world.sessions(0)[0].status, Status::Running);

    world.append(
        &log,
        START + 3 * MINUTE,
        &[reply(3, "直しました。確認してください。")],
    );
    let (snapshot, alerts) = world.tick(1);
    let session = &snapshot.sessions[0];
    assert_eq!(kinds(&alerts), [AlertKind::Completed]);
    assert_eq!(session.last_duration, Some(3 * MINUTE));
    assert_eq!(session.turn_started_at, None);
    assert_eq!(
        session.summary,
        Summary::Text {
            text: "直しました。".into()
        }
    );
    assert!(world.tick(2).1.is_empty());
}

#[test]
fn editing_the_same_worktree_is_a_conflict() {
    let mut world = World::new();
    let (app, other) = (world.repo("app"), world.repo("other"));
    world.claude("s1", 10, &app, &[edit(0, &app.join("a.ts"))]);
    // 作業ディレクトリが別でも、変更した場所が同じなら衝突する。
    world.claude("s2", 20, &other, &[edit(0, &app.join("src/b.ts"))]);
    world.claude("s3", 30, &app, &[call(0, "ls")]);
    world.claude("s4", 40, &other, &[edit(0, &other.join("c.ts"))]);

    let conflicts = |sessions: Vec<Session>| {
        let mut found: Vec<_> = sessions
            .into_iter()
            .filter(|session| !session.conflicts.is_empty())
            .map(|session| (session.session_id, session.conflicts))
            .collect();
        found.sort();
        found
    };
    assert_eq!(
        conflicts(world.sessions(0)),
        [
            ("s1".into(), vec!["claude-code:s2".into()]),
            ("s2".into(), vec!["claude-code:s1".into()]),
        ]
    );

    world
        .store
        .set_excluded(&["claude-code:s2".into()], true)
        .unwrap();
    assert!(conflicts(world.sessions(0)).is_empty());
}

#[test]
fn harness_exit_during_a_turn_is_interrupted() {
    let mut world = World::new();
    let repo = world.repo("app");
    world.claude("s1", 10, &repo, &[call(0, "ls")]);
    world.tick(0);

    // 異常終了では `sessions/<pid>.json` が残る。
    world.processes.0.lock().unwrap().clear();
    assert_eq!(world.sessions(0)[0].status, Status::Running);
    let (snapshot, alerts) = world.tick(1);
    assert_eq!(snapshot.sessions[0].status, Status::Interrupted);
    assert_eq!(snapshot.sessions[0].process.state, ProcessState::Ended);
    assert_eq!(kinds(&alerts), [AlertKind::Interrupted]);
}

#[test]
fn a_session_ended_by_shoherd_is_stopped_until_it_moves_again() {
    let mut world = World::new();
    let repo = world.repo("app");
    let log = world.claude("s1", 10, &repo, &[call(0, "ls")]);
    world.tick(0);

    assert!(world.monitor.begin_terminating("claude-code:s1"));
    assert!(!world.monitor.begin_terminating("claude-code:s1"));
    world.processes.0.lock().unwrap().clear();
    assert!(world.tick(1).1.is_empty());
    world
        .store
        .mark_terminated("claude-code:s1", START + MINUTE)
        .unwrap();
    world.monitor.end_terminating("claude-code:s1");
    let (snapshot, alerts) = world.tick(1);
    assert_eq!(snapshot.sessions[0].summary, Summary::StoppedByShoherd);
    assert!(alerts.is_empty());

    world.append(&log, START + 5 * MINUTE, &[user(5, "続けて")]);
    assert_ne!(world.sessions(5)[0].summary, Summary::StoppedByShoherd);
}

#[test]
fn only_recent_or_running_sessions_are_listed() {
    let mut world = World::new();
    let repo = world.repo("app");
    world.claude("running", 10, &repo, &[reply(1, "完了")]);
    let old = world.dir.path().join("claude/projects/-w/old.jsonl");
    let mut first = user(0, "古い指示");
    first["sessionId"] = json!("old");
    world.append(&old, START, &[first, reply(1, "完了")]);
    let empty = world.dir.path().join("claude/projects/-w/empty.jsonl");
    world.append(
        &empty,
        START,
        &[json!({"type": "custom-title", "customTitle": "x", "sessionId": "e"})],
    );

    assert_eq!(world.sessions(1).len(), 2);
    let two_days = 2 * 24 * 60;
    let ids: Vec<_> = world
        .sessions(two_days)
        .into_iter()
        .map(|s| s.session_id)
        .collect();
    assert_eq!(ids, ["running"]);

    let longer = Settings {
        listed_hours: 72,
        ..Settings::default()
    };
    world.store.update_settings(longer).unwrap();
    assert_eq!(world.sessions(two_days).len(), 2);
}

#[test]
fn codex_threads_use_the_index_and_hide_subagents() {
    let mut world = World::new();
    let repo = world.repo("api");
    let day = world.dir.path().join("codex/sessions/2026/12/24");
    let line = |kind: &str, payload: Value| json!({"timestamp": time(0), "type": kind, "payload": payload});
    for (id, source) in [("main", "user"), ("child", "subagent")] {
        let lines = [
            line(
                "session_meta",
                json!({"id": id, "cwd": repo, "originator": "T3 Code", "thread_source": source}),
            ),
            line("event_msg", json!({"type": "task_started"})),
        ];
        world.append(&day.join(format!("rollout-{id}.jsonl")), START, &lines);
    }
    fs::write(
        world.dir.path().join("codex/session_index.jsonl"),
        "{\"id\":\"main\",\"thread_name\":\"API の一覧\"}\n",
    )
    .unwrap();

    let sessions = world.sessions(0);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].id, "codex:main");
    assert_eq!(sessions[0].title.as_deref(), Some("API の一覧"));
    assert_eq!(sessions[0].origin, Origin::T3Code);
    assert_eq!(sessions[0].process.state, ProcessState::Ended);

    let off = Settings {
        codex: false,
        ..Settings::default()
    };
    world.store.update_settings(off).unwrap();
    assert!(world.sessions(0).is_empty());
}

/// 画面のない PC では、T3 Code を `t3` コマンドで動かす。保存先も変えられる。
#[test]
fn a_thread_of_the_t3_command_has_its_name_and_its_server() {
    // Linux では、Node.js のスレッドの名前が、プロセスの名前になることがある。
    for name in ["t3", "node-MainThread", "MainThread"] {
        a_thread_is_found_with_a_t3_server_named(name);
    }
}

fn a_thread_is_found_with_a_t3_server_named(name: &str) {
    let mut world = World::new();
    let repo = world.repo("api");
    let log = (world.dir.path()).join("codex/sessions/2026/12/24/rollout-main.jsonl");
    let meta = json!({"id": "main", "cwd": repo, "originator": "T3 Code"});
    let line = |kind: &str, payload: Value| json!({"timestamp": time(0), "type": kind, "payload": payload});
    let start = json!({"type": "task_started"});
    let lines = [line("session_meta", meta), line("event_msg", start)];
    world.append(&log, START, &lines);

    let database = world.dir.path().join("srv/t3/userdata/statev2.sqlite");
    fs::create_dir_all(database.parent().unwrap()).unwrap();
    let db = rusqlite::Connection::open(&database).unwrap();
    db.execute_batch(
        r#"PRAGMA journal_mode = WAL;
        CREATE TABLE orchestration_v2_projection_provider_threads (thread_id, updated_at, payload_json);
        CREATE TABLE orchestration_v2_projection_threads (thread_id, title, payload_json);
        CREATE TABLE orchestration_v2_projection_subagents (thread_id, status, started_at);
        INSERT INTO orchestration_v2_projection_provider_threads VALUES
          ('t', '1', '{"nativeThreadRef":{"nativeId":"main"}}');
        INSERT INTO orchestration_v2_projection_threads VALUES ('t', 'サーバーの作業', '{}');"#,
    )
    .unwrap();
    let t3 = "/home/me/.t3/runtime/versions/1/t3";
    let mut server = process(20, 1, name, &[t3, "serve"]);
    server.conversations = vec![database.display().to_string()];
    *world.processes.0.lock().unwrap() = vec![
        server,
        process(21, 20, name, &[t3, "__process-launcher"]),
        process(22, 21, "codex", &["codex", "app-server"]),
    ];

    let sessions = world.sessions(0);
    assert_eq!(sessions[0].title.as_deref(), Some("サーバーの作業"));
    let view = &sessions[0].process;
    assert_eq!((view.state, view.pid), (ProcessState::Shared, Some(22)));
    assert_eq!(view.memory, Some(1 << 20));

    // サーバーを止めた後も、名前は残る。
    world.processes.0.lock().unwrap().clear();
    let sessions = world.sessions(1);
    assert_eq!(sessions[0].title.as_deref(), Some("サーバーの作業"));
}

/// 作業ツリーはゴミ箱に移せるので、DB の書き方で、ほかのフォルダを指せないようにする。
#[test]
fn only_worktrees_inside_the_home_of_t3_code_are_found() {
    let mut world = World::new();
    let home = world.dir.path().join("t3");
    let trees = home.join("worktrees");
    let outside = world.dir.path().join("important");
    for folder in [&trees.join("app/fix"), &outside, &home.join("userdata")] {
        fs::create_dir_all(folder).unwrap();
    }
    std::os::unix::fs::symlink(&outside, trees.join("link")).unwrap();
    let db = rusqlite::Connection::open(home.join("userdata/statev2.sqlite")).unwrap();
    db.execute_batch(
        "PRAGMA journal_mode = WAL;
        CREATE TABLE orchestration_v2_projection_provider_threads (thread_id, updated_at, payload_json);
        CREATE TABLE orchestration_v2_projection_threads (thread_id, title, payload_json);
        CREATE TABLE orchestration_v2_projection_subagents (thread_id, status, started_at);",
    )
    .unwrap();
    let places = [
        trees.join("app/fix"),
        trees.join("../../important"),
        trees.join("link"),
        trees.join("app/.."),
        trees.join("missing"),
        outside,
    ];
    for (number, place) in places.iter().enumerate() {
        let payload = json!({ "worktreePath": place }).to_string();
        db.execute(
            "INSERT INTO orchestration_v2_projection_threads VALUES (?, 'x', ?)",
            (number.to_string(), payload),
        )
        .unwrap();
    }

    world.tick(0);
    let homes = world.monitor.detected_homes().clone();
    let found = world.monitor.t3_worktrees(&homes);
    let own = trees.join("app/fix").canonicalize().unwrap();
    assert_eq!(found, [(own, Some("x".to_owned()))]);
}

#[test]
fn writing_subagents_keep_the_parent_active() {
    let mut world = World::new();
    let repo = world.repo("app");
    let log = world.claude("s1", 10, &repo, &[call(0, "agent")]);
    let child = log.with_extension("").join("subagents/agent-a.jsonl");
    for minute in 0..=11 {
        world.append(
            &child,
            START + minute * MINUTE,
            &[json!({"isSidechain": true})],
        );
        assert_eq!(world.sessions(minute)[0].status, Status::Running);
    }
}

#[test]
fn source_files_are_never_modified() {
    fn list(dir: &Path, found: &mut Vec<(PathBuf, Vec<u8>, std::time::SystemTime)>) {
        for entry in fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                list(&path, found);
            } else {
                let modified = fs::metadata(&path).unwrap().modified().unwrap();
                found.push((path.clone(), fs::read(&path).unwrap(), modified));
            }
        }
        found.sort();
    }

    let mut world = World::new();
    let repo = world.repo("app");
    world.claude("s1", 10, &repo, &[call(0, "ls")]);
    let root = world.dir.path().join("claude");
    let (mut before, mut after) = (Vec::new(), Vec::new());
    list(&root, &mut before);
    for minute in 0..3 {
        world.tick(minute);
    }
    list(&root, &mut after);
    assert_eq!(before, after);
}

/// cmux のプロセスから動いているか、cmux の記録と同じプロセスなら、起動元を cmux とする。
#[test]
fn sessions_in_cmux_are_told_from_other_terminals() {
    let mut world = World::new();
    let repo = world.repo("web");
    for (id, pid) in [
        ("child", 101),
        ("tmux", 102),
        ("moved", 103),
        ("other", 104),
    ] {
        world.claude(id, pid, &repo, &[]);
    }
    let mut processes = world.processes.0.lock().unwrap();
    for process in processes.iter_mut().filter(|process| process.pid == 101) {
        process.parent = Some(50);
    }
    let shell = |pid, parent, program: &str| ProcessInfo {
        pid,
        parent: Some(parent),
        args: vec![program.into()],
        ..ProcessInfo::default()
    };
    processes.push(shell(50, 40, "-zsh"));
    processes.push(shell(40, 1, "/Applications/cmux.app/Contents/MacOS/cmux"));
    drop(processes);
    // `moved` は cmux で動かした後、ほかのターミナルで再開した。
    let seconds = START / 1000;
    let records = json!({"sessions": {
        "tmux": {"workspaceId": "w", "surfaceId": "s", "pid": 102, "pidStartSeconds": seconds},
        "moved": {"workspaceId": "w", "surfaceId": "s", "pid": 90, "pidStartSeconds": seconds},
    }});
    let home = world.dir.path().join("cmux");
    fs::create_dir_all(&home).unwrap();
    fs::write(home.join("claude-hook-sessions.json"), records.to_string()).unwrap();

    let origins = |world: &mut World, minutes| -> Vec<_> {
        let mut sessions = world.sessions(minutes);
        sessions.sort_by_key(|session| session.process.pid);
        sessions.iter().map(|session| session.origin).collect()
    };
    let (cmux, cli) = (Origin::Cmux, Origin::ClaudeCli);
    assert_eq!(origins(&mut world, 0), [cmux, cmux, cli, cli]);
    // 終わった後は、最後に動いていた場所のままにする。
    let running = std::mem::take(&mut *world.processes.0.lock().unwrap());
    let mut ended = world.sessions(1);
    ended.sort_by(|a, b| a.session_id.cmp(&b.session_id));
    let ended: Vec<_> = ended.iter().map(|session| session.origin).collect();
    assert_eq!(ended, [cmux, cli, cli, cmux]);
    *world.processes.0.lock().unwrap() = running;

    let off = Settings {
        cmux: false,
        ..Settings::default()
    };
    world.store.update_settings(off).unwrap();
    assert_eq!(origins(&mut world, 1), [cli; 2]);
    // 監視しない間に終わっても、ほかの端末のものと間違えて出さない。
    world.processes.0.lock().unwrap().clear();
    assert_eq!(origins(&mut world, 2), [cli; 2]);
}

/// Herdr の端末は、常駐するサーバーの子孫として動く。
#[test]
fn sessions_in_herdr_are_told_from_the_terminal_around_it() {
    let mut world = World::new();
    let repo = world.repo("web");
    for (id, pid) in [("pane", 101), ("other", 102)] {
        world.claude(id, pid, &repo, &[]);
    }
    let shell = |pid, parent, name: &str, program: &str| ProcessInfo {
        pid,
        parent: Some(parent),
        name: name.into(),
        args: vec![program.into()],
        ..ProcessInfo::default()
    };
    {
        let mut processes = world.processes.0.lock().unwrap();
        for process in processes.iter_mut() {
            process.parent = Some(if process.pid == 101 { 50 } else { 60 });
        }
        processes.push(shell(50, 40, "zsh", "-zsh"));
        processes.push(shell(40, 30, "herdr", "herdr"));
        // Herdr を cmux の中で開いている。
        processes.push(shell(
            30,
            1,
            "cmux",
            "/Applications/cmux.app/Contents/MacOS/cmux",
        ));
        processes.push(shell(60, 1, "zsh", "-zsh"));
    }
    let mut origins: Vec<_> = world
        .sessions(0)
        .into_iter()
        .map(|session| (session.session_id, session.origin))
        .collect();
    origins.sort_by(|a, b| a.0.cmp(&b.0));
    let expected = [("other", Origin::ClaudeCli), ("pane", Origin::Herdr)];
    assert_eq!(
        origins,
        expected.map(|(id, origin)| (id.to_owned(), origin))
    );

    // Herdr には記録がないので、動いている間に見たことだけが手がかりになる。
    let off = Settings {
        herdr: false,
        ..Settings::default()
    };
    world.store.update_settings(off).unwrap();
    for minutes in [1, 2] {
        let sessions = world.sessions(minutes);
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].session_id, "other");
        world.processes.0.lock().unwrap().clear();
    }
}

fn process(pid: u32, parent: u32, name: &str, args: &[&str]) -> ProcessInfo {
    ProcessInfo {
        pid,
        parent: Some(parent),
        group: Some(pid),
        started_at: START,
        name: name.into(),
        args: args.iter().map(ToString::to_string).collect(),
        memory: 1 << 20,
        ..ProcessInfo::default()
    }
}

/// 画面のない PC の Orca。保存先は、サーバーが開いている DB から見つける。
#[test]
fn sessions_of_the_orca_server_have_its_names_and_are_told_from_other_terminals() {
    let mut world = World::new();
    let repo = world.repo("web");
    for (id, pid) in [("chat", 101), ("moved", 102), ("pane", 103), ("past", 104)] {
        world.claude(id, pid, &repo, &[]);
    }
    let home = world.dir.path().join("srv/orca");
    fs::create_dir_all(home.join("agent-hooks")).unwrap();
    let chats = home.join("agent-session-domain.db");
    let db = rusqlite::Connection::open(&chats).unwrap();
    db.execute_batch(
        r#"PRAGMA journal_mode = WAL;
        CREATE TABLE agent_session_records (session_id, record_json);
        INSERT INTO agent_session_records VALUES ('o1',
          '{"conversationName":"一覧の修正","providerHandleChain":[{"handle":{"sessionId":"chat"}}]}');"#,
    )
    .unwrap();
    let links = rusqlite::Connection::open(home.join("agent-hooks/agent-identities.db")).unwrap();
    links
        .execute_batch(
            "CREATE TABLE provider_links (provider_session_id);
             INSERT INTO provider_links VALUES ('moved'), ('past');",
        )
        .unwrap();
    {
        let mut processes = world.processes.0.lock().unwrap();
        // `past` は終わっている。`moved` は、Orca で動かした後、ほかのターミナルで再開した。
        processes.retain(|process| process.pid != 104);
        for (pid, parent) in [(101, 21), (103, 23)] {
            let own = processes.iter_mut().find(|process| process.pid == pid);
            own.unwrap().parent = Some(parent);
        }
        let place = "/home/me/.local/share/orca-server/versions/1";
        let program = |name: &str| format!("{place}/{name}");
        let (node, script) = (program("runtimes/node/bin/node"), program("orcad/orcad.js"));
        let mut server = process(20, 1, "MainThread", &[&node, &script]);
        server.conversations = vec![chats.display().to_string()];
        let runner = program("orcad/bin/orca-provider-exec");
        let host = program("orcad/bin/orca-terminal-host");
        processes.extend([
            server,
            process(21, 20, "orca-provider-e", &[&runner]),
            process(22, 20, "orca-terminal-h", &[&host]),
            process(23, 22, "bash", &["/bin/bash"]),
        ]);
    }

    let found = |world: &mut World, minutes| {
        let mut sessions = world.sessions(minutes);
        sessions.sort_by(|a, b| a.session_id.cmp(&b.session_id));
        let title = sessions[0].title.clone();
        let origins: Vec<_> = sessions.iter().map(|session| session.origin).collect();
        (title.unwrap(), origins)
    };
    let (orca, cli) = (Origin::Orca, Origin::ClaudeCli);
    let expected = ("一覧の修正".to_owned(), vec![orca, cli, orca, orca]);
    assert_eq!(found(&mut world, 0), expected);
    // サーバーを止めた後も、同じように出す。
    world.processes.0.lock().unwrap().clear();
    assert_eq!(found(&mut world, 1), expected);

    let off = Settings {
        orca: false,
        ..Settings::default()
    };
    world.store.update_settings(off).unwrap();
    let left = world.sessions(1);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].session_id, "moved");
}

/// 新しい Codex では、最初に開いた画面が起動した共有サーバーが、どの画面の会話も動かす。
#[test]
fn a_codex_session_belongs_to_the_terminal_of_its_screen_not_of_the_daemon() {
    let mut world = World::new();
    let repo = world.repo("api");
    let log = (world.dir.path()).join("codex/sessions/2026/12/24/rollout-main.jsonl");
    let line = |kind: &str, payload: Value| json!({"timestamp": time(0), "type": kind, "payload": payload});
    let meta = json!({"id": "main", "timestamp": time(0), "cwd": repo, "originator": "codex-tui"});
    let start = json!({"type": "task_started"});
    let lines = [line("session_meta", meta), line("event_msg", start)];
    world.append(&log, START, &lines);

    let mut screen = process(50, 40, "codex", &["codex"]);
    screen.cwd = Some(repo);
    let daemon = ["codex", "app-server", "--managed-daemon"];
    let mut daemon = process(61, 60, "codex", &daemon);
    daemon.conversations = vec!["main".into()];
    *world.processes.0.lock().unwrap() = vec![
        process(40, 1, "herdr", &["herdr", "server"]),
        screen,
        process(
            60,
            1,
            "cmux",
            &["/Applications/cmux.app/Contents/MacOS/cmux"],
        ),
        daemon,
    ];
    let session = &world.sessions(0)[0];
    assert_eq!(session.origin, Origin::Herdr);
    assert_eq!(session.screen, Some(50));
    // 画面を終了しても会話は止まらないので、終了の対象にしない。
    let view = &session.process;
    assert_eq!((view.state, view.pid), (ProcessState::Shared, Some(61)));
    assert_eq!(view.blocked, Some(TerminateBlock::Shared));
}

#[test]
fn sessions_of_an_app_that_is_turned_off_are_not_listed() {
    let mut world = World::new();
    let repo = world.repo("web");
    let on = Settings::default;
    let cases = [
        (
            "Codex Desktop",
            Settings {
                chat_gpt: false,
                ..on()
            },
        ),
        (
            "T3 Code",
            Settings {
                t3_code: false,
                ..on()
            },
        ),
        (
            "orca_desktop",
            Settings {
                orca: false,
                ..on()
            },
        ),
    ];
    for (launcher, _) in &cases {
        let meta =
            json!({"id": launcher, "cwd": repo, "originator": launcher, "thread_source": "user"});
        let lines = [
            ("session_meta", meta),
            ("event_msg", json!({"type": "task_started"})),
        ];
        let lines = lines
            .map(|(kind, payload)| json!({"timestamp": time(0), "type": kind, "payload": payload}));
        let path = world.dir.path().join("codex/sessions/2026/12/24");
        world.append(
            &path.join(format!("rollout-{launcher}.jsonl")),
            START,
            &lines,
        );
    }
    assert_eq!(world.sessions(0).len(), cases.len());
    for (launcher, settings) in cases {
        world.store.update_settings(settings).unwrap();
        let sessions = world.sessions(0);
        assert_eq!(sessions.len(), 2);
        assert!(sessions.iter().all(|one| one.session_id != launcher));
    }
}

/// agy の会話 `c1` の、一覧の DB と手順の DB を作る。
fn agy_databases(app: &Path, repo: &Path) -> (rusqlite::Connection, rusqlite::Connection) {
    fs::create_dir_all(app.join("conversations")).unwrap();
    let open = |name: &str| rusqlite::Connection::open(app.join(name)).unwrap();
    let list = open("conversation_summaries.db");
    list.execute_batch(
        "PRAGMA journal_mode = WAL;
         CREATE TABLE conversation_summaries (conversation_id, title, workspace_uris, status,
           not_fully_idle, parent_conversation_id, nesting_depth, app_data_dir, project_id);",
    )
    .unwrap();
    list.execute(
        "INSERT INTO conversation_summaries VALUES
           ('c1', '一覧の修正', ?, 'CASCADE_RUN_STATUS_IDLE', 0, '', 0, 'antigravity-cli', '')",
        [json!([format!("file://{}", repo.display())]).to_string()],
    )
    .unwrap();
    let steps = open("conversations/c1.db");
    steps
        .execute_batch("PRAGMA journal_mode = WAL; CREATE TABLE steps (idx, status); INSERT INTO steps VALUES (0, 3);")
        .unwrap();
    (list, steps)
}

/// 1つの agy の会話。一覧の DB は、会話ログより遅れて変わる。
#[test]
fn an_agy_session_is_completed_only_when_both_records_say_so() {
    let mut world = World::new();
    let repo = world.repo("app");
    let app = world.dir.path().join("gemini/antigravity-cli");
    let log = app.join("brain/c1/.system_generated/logs/transcript.jsonl");
    let step = |minute: u32, kind: &str, rest: Value| {
        let mut line = json!({"type": kind, "status": "DONE", "created_at": time(minute)});
        line.as_object_mut()
            .unwrap()
            .extend(rest.as_object().unwrap().clone());
        line
    };
    let run =
        json!({"tool_calls": [{"name": "run_command", "args": {"CommandLine": "\"pnpm test\""}}]});
    let (list, steps) = agy_databases(&app, &repo);
    // 更新時刻だけで変化を見分けるので、同じ時刻にならないようにする。
    let set = |status: &str, not_fully_idle: bool| {
        std::thread::sleep(Duration::from_millis(5));
        let query = "UPDATE conversation_summaries SET status = ?, not_fully_idle = ?";
        list.execute(
            query,
            (format!("CASCADE_RUN_STATUS_{status}"), not_fully_idle),
        )
        .unwrap();
    };
    world.processes.0.lock().unwrap().push(ProcessInfo {
        pid: 10,
        parent: Some(1),
        started_at: START,
        name: "agy".into(),
        args: vec!["agy".into()],
        conversations: vec!["c1".into()],
        ..ProcessInfo::default()
    });
    let check = |world: &mut World, minute, expected| {
        let (snapshot, alerts) = world.tick(minute);
        assert_eq!(snapshot.sessions.len(), 1);
        let session = snapshot.sessions[0].clone();
        assert_eq!(session.status, expected, "{minute}分");
        let completed = alerts
            .iter()
            .any(|alert| alert.kind == AlertKind::Completed);
        (session, completed)
    };

    // 指示した直後。DB はまだ変わっていない。
    let request = json!({"content": "<USER_REQUEST>\n直して\n</USER_REQUEST>"});
    world.append(&log, START, &[step(0, "USER_INPUT", request)]);
    let (session, _) = check(&mut world, 0, Status::Running);
    assert_eq!(session.id, "agy:c1");
    assert_eq!(
        (session.origin, session.process.pid),
        (Origin::AgyCli, Some(10))
    );
    assert_eq!(session.title.as_deref(), Some("一覧の修正"));
    assert_eq!(session.project, "app");

    // 承認待ちは、手順の DB だけに記録される。
    set("RUNNING", true);
    world.append(&log, START + MINUTE, &[step(1, "PLANNER_RESPONSE", run)]);
    check(&mut world, 1, Status::Running);
    steps
        .execute_batch("INSERT INTO steps VALUES (1, 9)")
        .unwrap();
    let (session, _) = check(&mut world, 1, Status::Waiting);
    assert!(matches!(session.summary, Summary::Tool { .. }));
    steps.execute_batch("UPDATE steps SET status = 3").unwrap();

    // 途中の発言は、最後の返事と同じ形で残る。
    let text = |text: &str| json!({"content": text});
    let lines = [
        step(2, "GENERIC", json!({})),
        step(2, "PLANNER_RESPONSE", text("結果を待ちます。")),
    ];
    world.append(&log, START + 2 * MINUTE, &lines);
    assert!(!check(&mut world, 2, Status::Running).1);

    // 裏の処理の結果を待つ間も、終わっていない。
    set("IDLE", true);
    let (session, completed) = check(&mut world, 3, Status::Running);
    assert_eq!(session.summary, Summary::BackgroundTasks { count: 1 });
    assert!(!completed);

    set("IDLE", false);
    world.append(
        &log,
        START + 4 * MINUTE,
        &[step(4, "PLANNER_RESPONSE", text("直しました。"))],
    );
    let (session, completed) = check(&mut world, 4, Status::Completed);
    assert!(completed);
    assert_eq!(session.last_duration, Some(4 * MINUTE));
    assert!(!check(&mut world, 5, Status::Completed).1);

    // 返事が始まる前に止めると、DB だけが元に戻る。
    let again = |minute| step(minute, "USER_INPUT", json!({"content": "もう一度"}));
    world.append(&log, START + 6 * MINUTE, &[again(6)]);
    check(&mut world, 6, Status::Running);
    let (session, _) = check(&mut world, 7, Status::Stopped);
    assert_eq!(session.summary, Summary::StoppedByUser);

    // 処理の途中で終わると、DB には処理中のまま残る。
    world.append(&log, START + 8 * MINUTE, &[again(8)]);
    set("RUNNING", true);
    check(&mut world, 8, Status::Running);
    world.processes.0.lock().unwrap().clear();
    check(&mut world, 9, Status::Running);
    check(&mut world, 10, Status::Interrupted);

    let mut settings = world.store.settings().clone();
    settings.agy = false;
    world.store.update_settings(settings).unwrap();
    assert!(world.sessions(11).is_empty());
}

/// Grok の会話1つの記録。
struct Grok(PathBuf);

impl Grok {
    fn new(world: &World, id: &str, summary: &Value) -> Self {
        let folder = world.dir.path().join("grok/sessions/%2Fapp").join(id);
        world.append(
            &folder.join("summary.json"),
            START,
            std::slice::from_ref(summary),
        );
        Self(folder)
    }

    fn event(&self, world: &World, minute: u32, kind: &str, rest: &Value) {
        let mut line = json!({"ts": time(minute), "type": kind});
        let fields = line.as_object_mut().unwrap();
        fields.extend(rest.as_object().unwrap().clone());
        let at = START + Millis::from(minute) * MINUTE;
        world.append(&self.0.join("events.jsonl"), at, &[line]);
    }

    fn update(&self, world: &World, minute: u32, update: &Value) {
        let at = START + Millis::from(minute) * MINUTE;
        let line = json!({"timestamp": at / 1000, "params": {"update": update,
                          "_meta": {"agentTimestampMs": at}}});
        world.append(&self.0.join("updates.jsonl"), at, &[line]);
    }

    fn says(&self, world: &World, minute: u32, kind: &str, text: &str) {
        let update = json!({"sessionUpdate": kind, "content": {"text": text}});
        self.update(world, minute, &update);
    }

    /// コマンドを頼み、承認を待つ。
    fn asks(&self, world: &World, minute: u32, command: &str) {
        let call = json!({"sessionUpdate": "tool_call", "toolCallId": "a",
                          "title": "run_terminal_command", "rawInput": {"command": command}});
        self.update(world, minute, &call);
        self.event(world, minute, "permission_requested", &shell());
    }

    fn child(&self, world: &World, minute: u32, kind: &str) {
        let update = json!({"sessionUpdate": kind, "child_session_id": "c1"});
        self.update(world, minute, &update);
    }

    fn end(&self, world: &World, minute: u32) {
        let outcome = json!({"outcome": "completed"});
        self.event(world, minute, "turn_ended", &outcome);
    }
}

fn shell() -> Value {
    json!({"tool_name": "run_terminal_command"})
}

/// 会話を開いている Grok のプロセス。
fn run_grok(world: &World, pids: &[(u32, Millis)]) {
    let process = |(pid, started_at): &(u32, Millis)| ProcessInfo {
        pid: *pid,
        parent: Some(1),
        started_at: *started_at,
        name: "grok-macos-aarch64".into(),
        args: vec!["grok".into()],
        conversations: vec!["g1".into()],
        ..ProcessInfo::default()
    };
    *world.processes.0.lock().unwrap() = pids.iter().map(process).collect();
}

/// 1行だけの一覧と、完了を知らせたかを返す。
fn check_one(world: &mut World, minute: Millis, expected: Status) -> (Session, bool) {
    let (snapshot, alerts) = world.tick(minute);
    assert_eq!(snapshot.sessions.len(), 1);
    let session = snapshot.sessions[0].clone();
    assert_eq!(session.status, expected, "{minute}分");
    (session, kinds(&alerts).contains(&AlertKind::Completed))
}

fn command_of(session: &Session) -> Option<&str> {
    match &session.summary {
        Summary::Tool { call } => call.detail.as_deref(),
        _ => None,
    }
}

#[test]
fn a_grok_session_is_followed_from_the_request_to_the_end() {
    let mut world = World::new();
    let repo = world.repo("app");
    run_grok(&world, &[(10, START)]);
    let summary = json!({"info": {"cwd": repo}, "generated_title": "一覧の修正"});
    let grok = Grok::new(&world, "g1", &summary);

    // 指示の文は、処理の始まりより遅れて書かれる。
    grok.event(&world, 0, "turn_started", &json!({}));
    let (session, _) = check_one(&mut world, 0, Status::Running);
    assert_eq!(session.id, "grok:g1");
    let place = (session.origin, session.process.pid, session.project);
    assert_eq!(place, (Origin::GrokCli, Some(10), "app".to_owned()));
    assert_eq!(session.title.as_deref(), Some("一覧の修正"));

    grok.says(&world, 0, "user_message_chunk", "直して");
    grok.asks(&world, 1, "pnpm test");
    let (session, _) = check_one(&mut world, 1, Status::Waiting);
    assert_eq!(command_of(&session), Some("pnpm test"));
    grok.event(&world, 2, "permission_resolved", &shell());
    check_one(&mut world, 2, Status::Running);

    grok.says(&world, 3, "agent_message_chunk", "直しました。");
    grok.end(&world, 3);
    let (session, completed) = check_one(&mut world, 3, Status::Completed);
    let text = "直しました。".to_owned();
    assert_eq!(session.summary, Summary::Text { text });
    assert!(completed && !check_one(&mut world, 4, Status::Completed).1);

    // 処理の途中で終わると、終わったことは書かれない。
    grok.event(&world, 8, "turn_started", &json!({}));
    check_one(&mut world, 8, Status::Running);
    // 同じ会話を別のターミナルでも開いた。先に動いていたほうが、処理を続けている。
    run_grok(&world, &[(9, START + 9 * MINUTE), (10, START)]);
    check_one(&mut world, 9, Status::Running);
    run_grok(&world, &[]);
    check_one(&mut world, 10, Status::Running);
    check_one(&mut world, 11, Status::Interrupted);
    // 続きから開いただけでは、処理は始まらない。
    run_grok(&world, &[(11, START + 12 * MINUTE)]);
    check_one(&mut world, 12, Status::Interrupted);

    let mut settings = world.store.settings().clone();
    settings.grok = false;
    world.store.update_settings(settings).unwrap();
    assert!(world.sessions(13).is_empty());
}

/// 裏のサブエージェントが終わると、Grok は自分で次の処理を始める。
#[test]
fn a_grok_session_is_not_over_while_its_background_agent_works() {
    let mut world = World::new();
    run_grok(&world, &[(10, START)]);
    let grok = Grok::new(&world, "g1", &json!({}));
    grok.event(&world, 0, "turn_started", &json!({}));
    grok.says(&world, 0, "user_message_chunk", "調べて");
    grok.child(&world, 0, "subagent_spawned");
    let child = Grok::new(&world, "c1", &json!({"session_kind": "subagent"}));
    child.event(&world, 0, "turn_started", &json!({}));
    child.says(&world, 0, "user_message_chunk", "手分け");
    grok.says(&world, 1, "agent_message_chunk", "結果を待ちます。");
    grok.end(&world, 1);
    let (session, completed) = check_one(&mut world, 1, Status::Running);
    assert_eq!(session.summary, Summary::BackgroundAgents { count: 1 });
    assert!(!completed);

    // サブエージェントの承認も、親の画面で求められる。答えるまで進まない。
    child.asks(&world, 2, "cargo bench");
    for minute in 2..=14 {
        let (session, completed) = check_one(&mut world, minute, Status::Waiting);
        assert_eq!(command_of(&session), Some("cargo bench"));
        assert!(!completed);
    }
    child.event(&world, 14, "permission_resolved", &shell());
    assert!(!check_one(&mut world, 14, Status::Running).1);

    child.end(&world, 15);
    grok.child(&world, 15, "subagent_finished");
    assert!(!check_one(&mut world, 15, Status::Running).1);
    grok.event(&world, 16, "turn_started", &json!({}));
    grok.says(&world, 16, "user_message_chunk", "<system-reminder>");
    grok.says(&world, 17, "agent_message_chunk", "分かりました。");
    grok.end(&world, 17);
    assert!(check_one(&mut world, 17, Status::Completed).1);

    // 動いている途中でプロセスが終わった。開き直しても、もう動いていない。
    grok.event(&world, 18, "turn_started", &json!({}));
    grok.says(&world, 18, "user_message_chunk", "もう一度");
    grok.child(&world, 18, "subagent_spawned");
    grok.end(&world, 19);
    check_one(&mut world, 19, Status::Running);
    run_grok(&world, &[(11, START + 20 * MINUTE)]);
    let mut processes = world.processes.0.lock().unwrap();
    processes[0].conversations.push("g2".into());
    drop(processes);
    let (session, _) = check_one(&mut world, 20, Status::Completed);
    assert_eq!(session.process.state, ProcessState::Shared);
}

/// OpenCode の DB。会話ごとのファイルはなく、同じ行が書き換わる。
struct OpenCode(rusqlite::Connection);

impl OpenCode {
    fn new(world: &World) -> Self {
        let folder = world.dir.path().join("opencode");
        fs::create_dir_all(&folder).unwrap();
        let db = rusqlite::Connection::open(folder.join("opencode.db")).unwrap();
        db.execute_batch(
            "PRAGMA journal_mode = WAL;
             CREATE TABLE session_v2 (id TEXT PRIMARY KEY, parent_id TEXT, directory TEXT, title TEXT,
               time_updated INTEGER, time_busy INTEGER, time_idle INTEGER, idle_outcome TEXT,
               time_compacting INTEGER, time_archived INTEGER);
             CREATE TABLE session_message (id TEXT PRIMARY KEY, session_id TEXT, type TEXT,
               seq INTEGER, time_created INTEGER, time_updated INTEGER, data TEXT);
             CREATE TABLE session_part (message_id TEXT, session_id TEXT, ordinal INTEGER, type TEXT,
               time_created INTEGER, time_updated INTEGER, data TEXT,
               PRIMARY KEY (message_id, ordinal));",
        )
        .unwrap();
        Self(db)
    }

    fn run(&self, sql: &str, values: impl rusqlite::Params) {
        self.0.execute(sql, values).unwrap();
    }

    /// 指示を受けて、処理を始める。
    fn start(&self, id: &str, parent: Option<&str>, cwd: &Path, minute: Millis) {
        let at = START + minute * MINUTE;
        self.run(
            "INSERT INTO session_v2 VALUES (?1, ?2, ?3, '一覧の修正', ?4, ?4, NULL, NULL, NULL, NULL) \
             ON CONFLICT DO UPDATE SET time_updated = ?4, time_busy = ?4",
            (id, parent, cwd.to_str(), at),
        );
        self.run(
            "INSERT INTO session_message VALUES (?1, ?2, 'assistant', ?3, ?3, ?3, '{}')",
            (format!("{id}-{minute}"), id, at),
        );
    }

    /// 応答の中の1つを、書くか書き換える。
    fn part(&self, id: &str, start: Millis, minute: Millis, data: &Value) {
        self.run(
            "INSERT OR REPLACE INTO session_part VALUES (?1, ?2, 0, ?3, ?4, ?4, ?5)",
            (
                format!("{id}-{start}"),
                id,
                data["type"].as_str(),
                START + minute * MINUTE,
                data.to_string(),
            ),
        );
    }

    fn shell(&self, id: &str, start: Millis, minute: Millis, status: &str) {
        let at = START + minute * MINUTE;
        let state = json!({"status": status, "input": {"command": "pnpm test"}});
        let data = json!({"type": "tool", "id": "c", "name": "shell", "state": state,
                          "time": {"created": at, "ran": at}});
        self.part(id, start, minute, &data);
    }

    fn end(&self, id: &str, minute: Millis, outcome: &str) {
        self.run(
            "UPDATE session_v2 SET time_updated = ?2, time_idle = ?2, idle_outcome = ?3 WHERE id = ?1",
            (id, START + minute * MINUTE, outcome),
        );
    }
}

/// すべての会話を動かすサーバーと、`command` を動かすシェル。
fn run_opencode(world: &World, started_at: Millis, command: Option<&str>) {
    let database = world.dir.path().canonicalize().unwrap();
    let server = ProcessInfo {
        pid: 10,
        parent: Some(1),
        started_at,
        name: "opencode".into(),
        args: ["opencode", "serve", "--service"].map(str::to_owned).into(),
        conversations: vec![database.join("opencode/opencode.db").display().to_string()],
        ..ProcessInfo::default()
    };
    let shell = command.map(|command| ProcessInfo {
        pid: 11,
        parent: Some(10),
        started_at: START + 60 * MINUTE,
        name: "sh".into(),
        args: ["/bin/sh", "-c", command].map(str::to_owned).into(),
        ..ProcessInfo::default()
    });
    *world.processes.0.lock().unwrap() = [server].into_iter().chain(shell).collect();
}

#[test]
fn an_opencode_session_is_followed_from_the_request_to_the_end() {
    let mut world = World::new();
    let repo = world.repo("app");
    let opencode = OpenCode::new(&world);
    run_opencode(&world, START, None);
    opencode.start("s1", None, &repo, 1);
    let (session, _) = check_one(&mut world, 1, Status::Running);
    assert_eq!(session.id, "opencode:s1");
    let place = (session.origin, session.project, session.process.state);
    let expected = (Origin::OpenCodeCli, "app".to_owned(), ProcessState::Shared);
    assert_eq!(place, expected);
    assert_eq!(session.title.as_deref(), Some("一覧の修正"));

    // 許可を求めたことは書かれないので、コマンドが動き出さないことから決める。
    opencode.shell("s1", 1, 2, "running");
    check_one(&mut world, 2, Status::Running);
    let (session, _) = check_one(&mut world, 3, Status::Waiting);
    assert_eq!(command_of(&session), Some("pnpm test"));
    assert_eq!(session.asked_at, Some(START + 2 * MINUTE));
    run_opencode(&world, START, Some("pnpm test"));
    check_one(&mut world, 4, Status::Running);

    opencode.shell("s1", 1, 5, "completed");
    let text = json!({"type": "text", "text": "直しました。"});
    opencode.part("s1", 1, 5, &text);
    opencode.end("s1", 5, "succeeded");
    let (session, completed) = check_one(&mut world, 5, Status::Completed);
    let text = "直しました。".to_owned();
    assert_eq!(session.summary, Summary::Text { text });
    assert!(completed && !check_one(&mut world, 6, Status::Completed).1);

    opencode.start("s1", None, &repo, 7);
    check_one(&mut world, 7, Status::Running);
    opencode.end("s1", 8, "interrupted");
    check_one(&mut world, 8, Status::Stopped);

    // 処理の途中でサーバーが終わると、終わったことは書かれない。
    opencode.start("s1", None, &repo, 9);
    check_one(&mut world, 9, Status::Running);
    run_opencode(&world, START + 10 * MINUTE, None);
    check_one(&mut world, 10, Status::Interrupted);
    world.processes.0.lock().unwrap().clear();
    check_one(&mut world, 11, Status::Interrupted);

    let mut settings = world.store.settings().clone();
    settings.opencode = false;
    world.store.update_settings(settings).unwrap();
    assert!(world.sessions(12).is_empty());
}

/// サブエージェントは裏で動き、終わると、親が自分で次の処理を始める。
#[test]
fn an_opencode_session_is_not_over_while_its_subagent_works() {
    let mut world = World::new();
    let repo = world.repo("app");
    let opencode = OpenCode::new(&world);
    run_opencode(&world, START, None);
    opencode.start("s1", None, &repo, 1);
    opencode.start("s2", Some("s1"), &repo, 1);
    opencode.end("s1", 2, "succeeded");
    let (session, completed) = check_one(&mut world, 2, Status::Running);
    assert_eq!(session.summary, Summary::BackgroundAgents { count: 1 });
    assert!(!completed);

    // サブエージェントの許可も、親の画面で求められる。
    opencode.shell("s2", 1, 3, "running");
    let (session, completed) = check_one(&mut world, 4, Status::Waiting);
    assert_eq!(command_of(&session), Some("pnpm test"));
    assert!(!completed);
    opencode.shell("s2", 1, 5, "completed");
    opencode.end("s2", 5, "succeeded");
    assert!(!check_one(&mut world, 5, Status::Running).1);
    opencode.start("s1", None, &repo, 5);
    opencode.end("s1", 6, "succeeded");
    assert!(check_one(&mut world, 6, Status::Completed).1);
}
