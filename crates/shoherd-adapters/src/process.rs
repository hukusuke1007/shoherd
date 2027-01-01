//! 動いているプロセスの一覧。

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::agy::{self, is_agy};
use crate::codex;
use crate::gpu::{self, GpuMeter};
use crate::grok::{self, is_grok};
use crate::opencode::{self, OPENCODE, is_opencode};
use crate::orca;
use crate::t3::{self, is_t3};
#[cfg(target_os = "macos")]
use shoherd_core::Kin;
use shoherd_core::{Machine, Millis};
use sysinfo::{Process, ProcessRefreshKind, ProcessStatus, ProcessesToUpdate, System, UpdateKind};

const CODEX: &str = "codex";

#[derive(Debug, Clone, PartialEq, Default)]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent: Option<u32>,
    pub group: Option<u32>,
    /// 秒単位で切り捨てられている
    pub started_at: Millis,
    pub name: String,
    pub args: Vec<String>,
    /// Codex と OpenCode のプロセスでだけ調べる。ほかでは使わず、すべて覚えるとプロセスの数だけメモリを使う
    pub cwd: Option<PathBuf>,
    pub cpu: f32,
    /// GPU 全体を100とした使用率。分からなければ 0
    pub gpu: f32,
    pub memory: u64,
    /// 開いている会話の ID。agy、Antigravity、Grok、Codex のプロセスでだけ調べる。
    /// OpenCode と T3 Code では、開いている DB の場所
    pub conversations: Vec<String>,
}

impl ProcessInfo {
    /// 引数の区切りが分かる形のコマンド。空白を含む引数は引用符で囲む。
    pub fn command(&self) -> String {
        if self.args.is_empty() {
            return self.name.clone();
        }
        let args: Vec<_> = self.args.iter().map(|arg| quoted(arg)).collect();
        args.join(" ")
    }
}

pub fn is_codex(process: &ProcessInfo) -> bool {
    process.name == CODEX
}

fn quoted(arg: &str) -> String {
    if !arg.contains(char::is_whitespace) {
        return arg.to_owned();
    }
    let quote = |text: &str| format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""));
    // `--name=値` は値だけを囲み、名前を読み取れるようにする。
    match arg.split_once('=') {
        Some((name, value)) if !name.contains(char::is_whitespace) => {
            format!("{name}={}", quote(value))
        }
        _ => quote(arg),
    }
}

/// プロセスが使っている場所。ほかの利用者のものは分からない。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProcessPlace {
    pub pid: u32,
    pub cwd: Option<PathBuf>,
    pub program: Option<PathBuf>,
    /// 開いているファイル
    pub files: Vec<PathBuf>,
}

#[derive(Debug, Clone, Default)]
pub struct ProcessTable {
    processes: HashMap<u32, ProcessInfo>,
    children: HashMap<u32, Vec<u32>>,
}

impl ProcessTable {
    pub fn new(processes: impl IntoIterator<Item = ProcessInfo>) -> Self {
        let mut table = Self::default();
        for process in processes {
            if let Some(parent) = process.parent {
                table.children.entry(parent).or_default().push(process.pid);
            }
            table.processes.insert(process.pid, process);
        }
        table
    }

    pub fn get(&self, pid: u32) -> Option<&ProcessInfo> {
        self.processes.get(&pid)
    }

    pub fn iter(&self) -> impl Iterator<Item = &ProcessInfo> {
        self.processes.values()
    }

    /// `pid` の子孫。`skip` に当てはまるものは、その子孫も含めて除く。
    pub fn descendants(&self, pid: u32, skip: impl Fn(&ProcessInfo) -> bool) -> Vec<&ProcessInfo> {
        let mut found = Vec::new();
        let mut visited = HashSet::from([pid]);
        let mut pending = vec![pid];
        while let Some(parent) = pending.pop() {
            for child in self.children.get(&parent).into_iter().flatten() {
                let Some(process) = self.get(*child).filter(|process| !skip(process)) else {
                    continue;
                };
                if visited.insert(*child) {
                    found.push(process);
                    pending.push(*child);
                }
            }
        }
        found
    }

    /// `pid` の親、その親、と順にたどる。
    pub fn ancestors(&self, pid: u32) -> Vec<&ProcessInfo> {
        let mut found: Vec<&ProcessInfo> = Vec::new();
        let mut current = self.get(pid).and_then(|process| process.parent);
        while let Some(process) = current.and_then(|pid| self.get(pid)) {
            if found.iter().any(|known| known.pid == process.pid) {
                break;
            }
            found.push(process);
            current = process.parent;
        }
        found
    }
}

/// プロセスの一覧の取り出し方。テストでは固定の一覧に差し替える。
pub trait ProcessSource: Send {
    /// 取れなかったときは `None`
    fn list(&mut self) -> Option<ProcessTable>;
    /// 全プロセスの場所。要るときにだけ調べる。
    fn places(&self) -> Vec<ProcessPlace>;
    fn machine(&self) -> Machine;
}

pub struct SystemProcesses {
    system: System,
    machine: Machine,
    gpu: GpuMeter,
}

impl Default for SystemProcesses {
    fn default() -> Self {
        let mut system = System::new();
        system.refresh_memory();
        let machine = Machine {
            cores: std::thread::available_parallelism().map_or(1, usize::from),
            memory: system.total_memory(),
            has_gpu: gpu::IS_READABLE,
        };
        Self {
            system,
            machine,
            gpu: GpuMeter::default(),
        }
    }
}

/// 起動の直後は、別のプログラムに切り替わって引数が変わることがある。
const YOUNG_SECONDS: u64 = 10;

impl SystemProcesses {
    fn reread_young(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |now| now.as_secs());
        let kind = ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always);
        self.read_more(kind, |process| process.start_time() + YOUNG_SECONDS >= now);
    }

    /// 当てはまるプロセスについてだけ、`kind` も調べる。
    fn read_more(&mut self, kind: ProcessRefreshKind, is_target: impl Fn(&Process) -> bool) {
        let processes = self.system.processes().values();
        let pids: Vec<_> = processes
            .filter(|process| is_target(process))
            .map(Process::pid)
            .collect();
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            false,
            kind.without_tasks(),
        );
    }
}

impl ProcessSource for SystemProcesses {
    fn list(&mut self) -> Option<ProcessTable> {
        // Linux では、スレッドを除かないと1つのプロセスのメモリを何度も数えてしまう。
        let kind = ProcessRefreshKind::nothing()
            .without_tasks()
            .with_cpu()
            .with_memory()
            .with_cmd(UpdateKind::OnlyIfNotSet);
        let count = self
            .system
            .refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        if count == 0 {
            return None;
        }
        self.gpu.read();
        self.reread_young();
        let place = ProcessRefreshKind::nothing().with_cwd(UpdateKind::OnlyIfNotSet);
        self.read_more(place, |process| {
            process.name() == CODEX || process.name() == OPENCODE
        });

        // 終わった後も、親が確認するまで一覧に残るプロセスは数えない。
        let alive = self.system.processes().values().filter(|process| {
            !matches!(
                process.status(),
                ProcessStatus::Zombie | ProcessStatus::Dead
            )
        });
        let processes = alive.map(|process| {
            let pid = process.pid().as_u32();
            let mut info = ProcessInfo {
                pid,
                parent: process
                    .parent()
                    .map(sysinfo::Pid::as_u32)
                    .or_else(|| parent_of(pid)),
                group: group_of(pid),
                started_at: Millis::try_from(process.start_time()).unwrap_or_default() * 1000,
                name: process.name().to_string_lossy().into_owned(),
                args: process
                    .cmd()
                    .iter()
                    .map(|arg| arg.to_string_lossy().into_owned())
                    .collect(),
                cwd: process.cwd().map(Path::to_owned),
                cpu: process.cpu_usage(),
                gpu: self.gpu.rate_of(pid),
                memory: process.memory(),
                conversations: Vec::new(),
            };
            if is_agy(&info) {
                info.conversations = agy::conversations_of(pid);
            } else if is_grok(&info) {
                info.conversations = grok::conversations_of(pid);
            } else if is_codex(&info) {
                info.conversations = codex::conversations_of(pid);
            } else if is_opencode(&info) {
                info.conversations = opencode::databases_of(pid);
            } else if is_t3(&info) {
                info.conversations = t3::databases_of(pid);
            } else if orca::is_server(&info) {
                info.conversations = orca::databases_of(pid);
            }
            info
        });
        Some(ProcessTable::new(processes))
    }

    /// すべて覚えるとプロセスの数だけメモリを使うので、監視とは別に調べて、すぐに手放す。
    fn places(&self) -> Vec<ProcessPlace> {
        let kind = ProcessRefreshKind::nothing()
            .without_tasks()
            .with_cwd(UpdateKind::Always)
            .with_exe(UpdateKind::Always);
        let mut system = System::new();
        system.refresh_processes_specifics(ProcessesToUpdate::All, true, kind);
        // 自分は計測のために開いているだけで、使ってはいない。
        let files_of = |pid| {
            if pid == std::process::id() {
                return Vec::new();
            }
            open_files(pid)
        };
        let processes = system.processes().values();
        processes
            .map(|process| ProcessPlace {
                pid: process.pid().as_u32(),
                cwd: process.cwd().map(Path::to_owned),
                program: process.exe().map(Path::to_owned),
                files: files_of(process.pid().as_u32()),
            })
            .collect()
    }

    fn machine(&self) -> Machine {
        self.machine.clone()
    }
}

/// カーネルのスレッドや、コンテナの外で始まったグループでは 0 になる。
/// `getpgid` の結果が 0 だと rustix が止まるため、Linux ではファイルから読む。
#[cfg(target_os = "linux")]
fn group_of(pid: u32) -> Option<u32> {
    group_in(&std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
}

/// `PID (名前) 状態 親 グループ …` からグループを取り出す。名前には空白や括弧も入る。
#[cfg(any(target_os = "linux", test))]
fn group_in(stat: &str) -> Option<u32> {
    let (_, fields) = stat.rsplit_once(')')?;
    let group = fields.split_whitespace().nth(2)?.parse().ok()?;
    (group > 0).then_some(group)
}

#[cfg(all(unix, not(target_os = "linux")))]
fn group_of(pid: u32) -> Option<u32> {
    let pid = rustix::process::Pid::from_raw(i32::try_from(pid).ok()?)?;
    let group = rustix::process::getpgid(Some(pid)).ok()?;
    u32::try_from(group.as_raw_nonzero().get()).ok()
}

#[cfg(not(unix))]
fn group_of(_: u32) -> Option<u32> {
    None
}

/// macOS の `sysinfo` は、ほかの利用者のプロセスの親を返さない。ターミナルは root で動く `login` を
/// 挟んでシェルを動かすので、補わないとターミナルのアプリまでたどれない。
#[cfg(target_os = "macos")]
fn parent_of(pid: u32) -> Option<u32> {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdshortinfo>::zeroed();
    let size = i32::try_from(size_of::<libc::proc_bsdshortinfo>()).ok()?;
    // SAFETY: 渡した大きさまでしか書かれない。整数だけの構造体なので、0 で埋めた値も正しい。
    let info = unsafe {
        let written = libc::proc_pidinfo(
            i32::try_from(pid).ok()?,
            libc::PROC_PIDT_SHORTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        );
        (written == size).then(|| info.assume_init())?
    };
    (info.pbsi_ppid != 0).then_some(info.pbsi_ppid)
}

#[cfg(not(target_os = "macos"))]
fn parent_of(_: u32) -> Option<u32> {
    None
}

/// 自分から、親をたどれるところまで。`name` は自分の名前。もう終わっていれば、自分だけになる。
///
/// すぐに終わるプロセスのために使うので、一覧を作らずに1つずつ調べる。
#[cfg(target_os = "macos")]
pub(crate) fn kin_of(pid: u32, name: &str) -> Vec<Kin> {
    /// これより深くはならない。同じ番号が使い回されて輪になっても、止まるようにする。
    const DEPTH: usize = 32;
    let mut found = vec![Kin {
        pid,
        name: name.to_owned(),
        started_at: None,
    }];
    let mut next = Some(pid);
    while let Some(pid) = next.filter(|pid| *pid > 1 && found.len() <= DEPTH) {
        let Some((name, started_at)) = birth_of(pid) else {
            break;
        };
        if let Some(own) = found.last_mut() {
            own.started_at = Some(started_at);
            if own.name.is_empty() {
                own.name = name;
            }
        }
        next = parent_of(pid);
        found.extend(next.map(|pid| Kin {
            pid,
            ..Kin::default()
        }));
    }
    // ほかの利用者のプロセスは、名前が分からない。
    found.retain(|kin| !kin.name.is_empty());
    found
}

/// 名前と、始まった時刻。ほかの利用者のプロセスでは `None`
#[cfg(target_os = "macos")]
fn birth_of(pid: u32) -> Option<(String, Millis)> {
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::zeroed();
    let size = i32::try_from(size_of::<libc::proc_bsdinfo>()).ok()?;
    // SAFETY: 渡した大きさまでしか書かれない。整数だけの構造体なので、0 で埋めた値も正しい。
    let info = unsafe {
        let written = libc::proc_pidinfo(
            i32::try_from(pid).ok()?,
            libc::PROC_PIDTBSDINFO,
            0,
            info.as_mut_ptr().cast(),
            size,
        );
        (written == size).then(|| info.assume_init())?
    };
    let text = |name: &[libc::c_char]| {
        let bytes = name.iter().map(|byte| byte.cast_unsigned());
        let bytes: Vec<u8> = bytes.take_while(|byte| *byte != 0).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    };
    let name = Some(text(&info.pbi_name)).filter(|name| !name.is_empty());
    let name = name.unwrap_or_else(|| text(&info.pbi_comm));
    let started_at = info.pbi_start_tvsec * 1000 + info.pbi_start_tvusec / 1000;
    Some((name, Millis::try_from(started_at).ok()?))
}

/// プロセスが開いているファイル。ほかの利用者のプロセスでは空になる。
#[cfg(target_os = "macos")]
pub(crate) fn open_files(pid: u32) -> Vec<PathBuf> {
    use std::ffi::{CStr, OsStr, c_int, c_void};
    use std::mem::{MaybeUninit, size_of, zeroed};
    use std::os::unix::ffi::OsStrExt;

    /// `<sys/proc_info.h>` の `vnode_fdinfowithpath`。libc にはない
    #[repr(C)]
    struct FileWithPath {
        file: [u64; 3],
        node: libc::vnode_info_path,
    }
    const PATH_INFO: c_int = 2;

    let Ok(pid) = c_int::try_from(pid) else {
        return Vec::new();
    };
    let list = |buffer: *mut c_void, size: c_int| {
        // SAFETY: `size` は `buffer` の大きさ。空のときは必要な大きさだけが返る。
        let size = unsafe { libc::proc_pidinfo(pid, libc::PROC_PIDLISTFDS, 0, buffer, size) };
        usize::try_from(size).unwrap_or_default() / size_of::<libc::proc_fdinfo>()
    };
    // SAFETY: 整数だけの構造体なので、0 で埋めた値も正しい。
    let empty: libc::proc_fdinfo = unsafe { zeroed() };
    let mut files = vec![empty; list(std::ptr::null_mut(), 0)];
    let size = c_int::try_from(size_of_val(files.as_slice())).unwrap_or_default();
    if size == 0 {
        return Vec::new();
    }
    let count = list(files.as_mut_ptr().cast(), size);
    files.truncate(count);

    let path_of = |file: &libc::proc_fdinfo| {
        let mut info = MaybeUninit::<FileWithPath>::zeroed();
        let size = c_int::try_from(size_of::<FileWithPath>()).ok()?;
        // SAFETY: 渡した大きさまでしか書かれない。整数だけの構造体なので、0 で埋めた値も正しい。
        let info = unsafe {
            let buffer = info.as_mut_ptr().cast();
            let written = libc::proc_pidfdinfo(pid, file.proc_fd, PATH_INFO, buffer, size);
            (written == size).then(|| info.assume_init())?
        };
        let path = info.node.vip_path.as_flattened();
        // SAFETY: `c_char` と `u8` は同じ大きさで、長さも変えていない。
        let path = unsafe { std::slice::from_raw_parts(path.as_ptr().cast::<u8>(), path.len()) };
        let path = CStr::from_bytes_until_nul(path).ok()?;
        Some(PathBuf::from(OsStr::from_bytes(path.to_bytes())))
    };
    let is_file = |file: &&libc::proc_fdinfo| {
        i32::try_from(file.proc_fdtype).is_ok_and(|kind| kind == libc::PROX_FDTYPE_VNODE)
    };
    files.iter().filter(is_file).filter_map(path_of).collect()
}

#[cfg(target_os = "linux")]
pub(crate) fn open_files(pid: u32) -> Vec<PathBuf> {
    let files = std::fs::read_dir(format!("/proc/{pid}/fd"));
    let files = files.into_iter().flatten().flatten();
    files
        .filter_map(|file| std::fs::read_link(file.path()).ok())
        .collect()
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub(crate) fn open_files(_: u32) -> Vec<PathBuf> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// root で動くプロセスでも、親が分かる。
    #[cfg(target_os = "macos")]
    #[test]
    fn the_parent_of_a_process_of_another_user_is_known() {
        let table = SystemProcesses::default().list().unwrap();
        // iOS シミュレーターが動いていると、同じ名前のプロセスがほかにもある。
        let is_system = |process: &ProcessInfo| process.name == "logd" && process.parent == Some(1);
        assert!(table.iter().any(is_system));
        assert_eq!(
            parent_of(std::process::id()),
            Some(std::os::unix::process::parent_id())
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_process_is_traced_back_to_its_ancestors() {
        let own = std::process::id();
        let kin = kin_of(own, "自分");
        assert_eq!((kin[0].pid, kin[0].name.as_str()), (own, "自分"));
        assert_eq!(kin[1].pid, std::os::unix::process::parent_id());
        assert!(kin[0].started_at >= kin[1].started_at);
        let gone = kin_of(u32::MAX >> 1, "x");
        assert_eq!((gone.len(), gone[0].started_at), (1, None));
    }

    fn process(pid: u32, parent: u32, name: &str) -> ProcessInfo {
        ProcessInfo {
            pid,
            parent: Some(parent),
            name: name.into(),
            ..ProcessInfo::default()
        }
    }

    #[test]
    fn descendants_skip_whole_branches_and_survive_loops() {
        let table = ProcessTable::new([
            process(1, 0, "init"),
            process(10, 1, "claude"),
            process(11, 10, "zsh"),
            process(12, 11, "node"),
            process(13, 10, "server"),
            process(14, 13, "worker"),
            // 自分自身を親に持つ壊れた記録
            process(20, 20, "loop"),
        ]);
        let mut pids: Vec<_> = table
            .descendants(10, |process| process.name == "server")
            .iter()
            .map(|process| process.pid)
            .collect();
        pids.sort_unstable();
        assert_eq!(pids, [11, 12]);
        assert!(table.descendants(20, |_| false).is_empty());

        let ancestors: Vec<_> = table.ancestors(12).iter().map(|p| p.pid).collect();
        assert_eq!(ancestors, [11, 10, 1]);
        assert_eq!(table.ancestors(20).len(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_conversation_is_known_by_the_lock_its_process_keeps_open() {
        let dir = tempfile::tempdir().unwrap();
        // macOS の一時フォルダは、リンクの先にある。
        let presence = dir.path().canonicalize().unwrap().join("presence");
        std::fs::create_dir_all(&presence).unwrap();
        let lock = presence.join("c1.lock");
        std::fs::write(presence.join("c2.lock"), "").unwrap();
        let file = std::fs::File::create(&lock).unwrap();
        let own = std::process::id();
        assert!(open_files(own).contains(&lock));
        // 同じプロセスで同時に動く、ほかのテストのロックも見つかることがある。
        let mut found = agy::conversations_of(own);
        found.retain(|id| ["c1", "c2"].contains(&id.as_str()));
        assert_eq!(found, ["c1"]);
        drop(file);
        assert!(!open_files(own).contains(&lock));
        assert!(open_files(u32::MAX).is_empty());
    }

    #[test]
    fn a_group_of_zero_means_no_group() {
        assert_eq!(group_in("10 (a) b (c) S 9 10 10 0 -1"), Some(10));
        assert_eq!(group_in("2 (kthreadd) S 0 0 0 0 -1"), None);
        assert_eq!(group_in(""), None);
    }

    #[test]
    fn secrets_with_spaces_in_arguments_can_be_masked() {
        let command = |args: &[&str]| {
            let process = ProcessInfo {
                args: args.iter().map(|arg| (*arg).to_owned()).collect(),
                ..ProcessInfo::default()
            };
            shoherd_core::mask(&process.command())
        };
        assert_eq!(
            command(&["t", "--password", "a b", "-v"]),
            "t --password \"***\" -v"
        );
        assert_eq!(
            command(&["t", "--token=a \"b c", "-v"]),
            "t --token=\"***\" -v"
        );
        assert_eq!(
            command(&["curl", "-H", "Authorization: Basic abc"]),
            "curl -H \"Authorization: Basic ***\""
        );
        for (body, masked) in [
            (
                r#"{"password": "abc"}"#,
                r#"curl -d "{\"password\": \"***\"}""#,
            ),
            (
                r#"{"password": "a \" b", "n": 1}"#,
                r#"curl -d "{\"password\": \"***\", \"n\": 1}""#,
            ),
        ] {
            assert_eq!(command(&["curl", "-d", body]), masked);
        }
    }

    /// 遅い機械では、起動した直後のプロセスがまだ見えない。見えるまで調べ直す。
    #[cfg(unix)]
    fn once_seen<T>(mut look: impl FnMut() -> T, is_seen: impl Fn(&T) -> bool) -> T {
        let limit = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            let found = look();
            if is_seen(&found) || std::time::Instant::now() > limit {
                return found;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    /// Codex に見えるよう、このテスト自身を名前を変えて動かす。
    #[cfg(unix)]
    #[test]
    fn the_folder_is_known_only_for_codex() {
        const ROLE: &str = "SHOHERD_TEST_CODEX";
        if std::env::var_os(ROLE).is_some() {
            let _ = std::io::stdin().read_line(&mut String::new());
            return;
        }
        let own = std::env::current_exe().unwrap();
        let dir = tempfile::tempdir_in(own.parent().unwrap()).unwrap();
        let folder = dir.path().canonicalize().unwrap();
        let program = folder.join(CODEX);
        // 写すと、書き終える前にほかのテストがプロセスを作ったとき、Linux では実行できないことがある。
        std::fs::hard_link(own, &program).unwrap();
        let mut codex = std::process::Command::new(program)
            .arg("the_folder_is_known_only_for_codex")
            .env(ROLE, "1")
            .current_dir(&folder)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let table = once_seen(
            || SystemProcesses::default().list().unwrap(),
            |table| (table.get(codex.id())).is_some_and(|process| process.cwd.is_some()),
        );
        drop(codex.stdin.take());
        codex.wait().unwrap();
        assert_eq!(table.get(codex.id()).unwrap().cwd, Some(folder));
        assert_eq!(table.get(std::process::id()).unwrap().cwd, None);
    }

    /// Node.js の `t3` と同じく、プロセスの名前だけを変えて、DB を開いたままにする。
    #[cfg(target_os = "linux")]
    #[test]
    fn the_database_of_a_renamed_t3_server_is_found() {
        use std::io::BufRead as _;
        use std::os::unix::process::CommandExt as _;

        let dir = tempfile::tempdir().unwrap();
        let home = dir.path().canonicalize().unwrap();
        let database = home.join("userdata/statev2.sqlite");
        std::fs::create_dir_all(database.parent().unwrap()).unwrap();
        std::fs::write(&database, "").unwrap();
        let script = r#"printf node-MainThread >/proc/$$/comm; exec 3<"$1"; echo; read -r line"#;
        let found = |program: &str| {
            let mut server = std::process::Command::new("/bin/sh")
                .arg0(program)
                .args(["-c", script, "serve"])
                .arg(&database)
                .stdin(std::process::Stdio::piped())
                .stdout(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            // 名前を変えて、DB を開き終わるまで待つ。
            let mut ready = std::io::BufReader::new(server.stdout.take().unwrap());
            ready.read_line(&mut String::new()).unwrap();
            let table = SystemProcesses::default().list().unwrap();
            drop(server.stdin.take());
            server.wait().unwrap();
            let process = table.get(server.id()).unwrap();
            assert_eq!(process.name, "node-MainThread");
            process.conversations.clone()
        };
        assert_eq!(found("/srv/bin/t3"), [database.display().to_string()]);
        assert_eq!(found("/srv/bin/node"), Vec::<String>::new());
    }

    #[test]
    fn the_running_test_is_listed_with_its_details() {
        let mut source = SystemProcesses::default();
        let table = source.list().unwrap();
        let own = table.get(std::process::id()).unwrap();
        assert!(own.memory > 0 && own.started_at > 0 && !own.args.is_empty());
        assert!(source.machine().cores > 0 && source.machine().memory > 0);
    }

    #[cfg(any(target_os = "macos", target_os = "linux"))]
    #[test]
    fn files_kept_open_by_another_process_are_known() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().canonicalize().unwrap().join("data");
        std::fs::write(&path, "").unwrap();
        let file = std::fs::File::open(&path).unwrap();
        let mut command = std::process::Command::new("sleep");
        let mut child = command.arg("30").stdin(file).spawn().unwrap();
        let places = once_seen(
            || SystemProcesses::default().places(),
            |places| places.iter().any(|place| place.files.contains(&path)),
        );
        child.kill().unwrap();
        child.wait().unwrap();
        let mut opened = places.iter().filter(|place| place.files.contains(&path));
        assert_eq!(opened.next().map(|place| place.pid), Some(child.id()));
        assert_eq!(opened.next(), None);
    }
}
