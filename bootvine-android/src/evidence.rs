//! Android-specific observations. No dependency edges or success inferred from boot completion.
#![allow(clippy::pedantic, reason = "explicit event matching and bounded diagnostic formatting")]
use std::{collections::BTreeMap, time::Duration};
use bootvine_screen::{
    boot_model::{BootChange, BootState, FailedUnit, FailureCause, FailureExplanation, FailureKind, FinishedRun,
        JobKind, JobResult, Phase, RowStatus, TreeNode, TreeRow, UnitFacts, UnitKind, UnitTimeouts, Activity},
    boot_view::BootProjection,
};
use crate::android_vocabulary::android_vocabulary;
use crate::boot_events::AndroidEvent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group { KernelSu, Modules, Kpm, Lsp, Ui, Android }
impl Group {
    const ALL: [Self; 6] = [Self::KernelSu, Self::Modules, Self::Kpm, Self::Lsp, Self::Ui, Self::Android];
    fn title(self) -> &'static str {
        match self { Self::KernelSu => "KERNELSU CORE", Self::Modules => "KSU MODULES", Self::Kpm => "KPM", Self::Lsp => "LSPOSED / VECTOR", Self::Ui => "SYSTEM UI", Self::Android => "ANDROID INIT / FRAMEWORK" }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status { Detected, Starting, Observed, Success, Failed, Skipped }
impl Status {
    fn label(self) -> &'static str {
        match self { Self::Detected => "FOUND", Self::Starting => "START", Self::Observed => "SEEN", Self::Success => "OK", Self::Failed => "FAIL", Self::Skipped => "SKIP" }
    }

}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Observation {
    pub group: Group,
    pub item: String,
    pub status: Status,
    pub at: Duration,
    pub source: &'static str,
    pub detail: String,
}
fn obs(group: Group, item: &str, status: Status, at: Duration, source: &'static str, detail: &str) -> Observation {
    Observation { group, item: item.to_owned(), status, at, source, detail: detail.to_owned() }
}
/// Restrict identifiers; do not emit arbitrary command arguments, paths or raw private logs.
fn identifier(raw: &str) -> Option<&str> {
    let id = raw.split_whitespace().next()?.trim_matches(|c: char| c == ',' || c == ':' || c == '\'');
    (!id.is_empty() && id.len() <= 128 && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))).then_some(id)
}
fn script_identity(raw: &str) -> Option<String> {
    let tail = raw.strip_prefix("/data/adb/modules/")?;
    let (id, script) = tail.split_once('/')?;
    let id = identifier(id)?;
    if !matches!(script, "post-fs-data.sh" | "post-mount.sh" | "service.sh" | "boot-completed.sh") { return None; }
    Some(format!("{id}/{script}"))
}
#[must_use]
pub fn kernel(at: Duration, message: &str) -> Option<Observation> {
    // KernelPatch logs arguments as well; never retain or display those arguments.
    if let Some(rest) = message.strip_prefix("[+] KP I load_module_ex: [")
        .or_else(|| message.strip_prefix("[+] KP I load_module: ["))
        && let Some((name, result)) = rest.split_once("] ")
        && let Some(id) = identifier(name)
    {
        if result.starts_with("succeed with [") {
            return Some(obs(Group::Kpm, id, Status::Success, at, "kmsg", "module init returned 0"));
        }
        if result.starts_with("failed with [")
            && let Some((_, code)) = result.rsplit_once("] error: ")
            && let Some(rc) = code.split(',').next().and_then(|v| v.trim().parse::<i32>().ok())
        {
            return Some(obs(Group::Kpm, id, Status::Failed, at, "kmsg", &format!("module init error {rc}")));
        }
    }
    // KernelPatch's named loading marker is an attempt, never proof of success.
    if let Some(rest) = message.split_once("loading kpm: ").map(|(_, r)| r) {
        let id = identifier(rest)?;
        return Some(obs(Group::Kpm, id, Status::Starting, at, "kmsg", "loader reported attempt"));
    }
    if let Some(rest) = message.strip_prefix("init: Service '")
        && let Some((name, suffix)) = rest.split_once("' (pid ")
        && let Some((_, signal)) = suffix.split_once(") received signal ")
    {
        let name = identifier(name)?;
        let signal = signal.split_whitespace().next()?.parse::<u32>().ok()?;
        return Some(obs(native_group(name), name, Status::Failed, at, "kmsg", &format!("signal {signal}")));
    }
    None
}
fn native_group(name: &str) -> Group {
    if matches!(name, "surfaceflinger" | "bootanim" | "systemui") { Group::Ui }
    else { Group::Android }
}
#[must_use]
pub fn logcat(at: Duration, pid: u32, level: &str, tag: &str, message: &str) -> Option<Observation> {
    if matches!(tag, "ksud" | "KernelSU" | "ksu") {
        for (prefix, status, detail) in [
            ("exec ", Status::Starting, "script execution announced"),
            ("Timed out waiting for script: ", Status::Failed, "script wait timed out"),
        ] {
            if let Some(rest) = message.strip_prefix(prefix)
                && let Some(id) = script_identity(rest)
            { return Some(obs(Group::Modules, &id, status, at, "logcat", detail)); }
        }
        if let Some(rest) = message.strip_prefix("Failed to exec ")
            && let Some((path, _)) = rest.split_once(": ")
            && let Some(id) = script_identity(path)
        { return Some(obs(Group::Modules, &id, Status::Failed, at, "logcat", "script spawn failed")); }
        if let Some(rest) = message.strip_suffix(" is not executable, skip")
            && let Some(id) = script_identity(rest)
        { return Some(obs(Group::Modules, &id, Status::Skipped, at, "logcat", "not executable")); }
    }
    if matches!(tag, "LSPosed" | "LSPosed-Bridge" | "LSPosedService" | "VectorModuleManager" | "VectorLegacyBridge") {
        let (rest, status) = if let Some(rest) = message.strip_prefix("Loading module ") { (rest, Status::Starting) }
        else if let Some(rest) = message.strip_prefix("Loaded module ").and_then(|r| r.strip_suffix(" successfully." ).or_else(|| r.strip_suffix(" successfully"))) { (rest, Status::Success) }
        else { (message.strip_prefix("Failed to load module ")?, Status::Failed) };
        let id = identifier(rest)?;
        // Scope by process: one process succeeding cannot certify all scopes.
        return Some(obs(Group::Lsp, &format!("{id}@{pid}"), status, at, "logcat", "process-scoped module event"));
    }
    // AOSP event log records have process name at a stable field for these tags.
    if matches!(tag, "am_proc_start" | "am_proc_died" | "am_crash" | "am_anr")
        && let Some(raw) = message.strip_prefix('[')
    {
        let fields: Vec<_> = raw.split(',').map(str::trim).collect();
        let index = if tag == "am_proc_start" { 3 } else { 2 };
        if let Some(name) = fields.get(index)
            && matches!(*name, "com.android.systemui" | "system_server")
        {
            let group = if *name == "system_server" { Group::Android } else { Group::Ui };
            let (status, detail) = match tag {
                "am_proc_start" => (Status::Starting, "process start"),
                "am_proc_died" => (Status::Observed, "process death; cause unknown"),
                "am_crash" => (Status::Failed, "process crash (am_crash)"),
                _ => (Status::Failed, "process ANR (am_anr)"),
            };
            let mut detail = detail.to_owned();
            if tag == "am_crash"
                && let Some(exception) = fields.get(4).and_then(|v| identifier(v))
            {
                detail = format!("crash: {exception}");
                if let Some(line) = fields.get(7).and_then(|v| v.trim_end_matches(']').parse::<u32>().ok()) {
                    detail = format!("{detail}, line {line}");
                }
            }
            return Some(obs(group, name, status, at, "events", &detail));
        }
    }
    if tag == "wm_boot_animation_done" {
        return Some(obs(Group::Ui, "boot animation", Status::Observed, at, "events", "animation finished event"));
    }
    if tag == "ActivityTaskManager" && message.contains("enableScreenAfterBoot") {
        return Some(obs(Group::Ui, "screen enable", Status::Observed, at, "logcat", "screen enable event"));
    }
    if tag == "ActivityManager" {
        if let Some(rest) = message.strip_prefix("Start proc ")
            && let Some((_, process)) = rest.split_once(':')
            && let Some(name) = process.split('/').next()
            && name == "com.android.systemui"
        { return Some(obs(Group::Ui, "SystemUI", Status::Starting, at, "logcat", "process start")); }
        if let Some(rest) = message.strip_prefix("Process com.android.systemui ")
            && rest.contains("has died")
        { return Some(obs(Group::Ui, "SystemUI", Status::Observed, at, "logcat", "process died; cause unknown")); }
    }
    if tag == "SystemUI" && matches!(level, "E" | "F") && message.starts_with("Failed to start") {
        return Some(obs(Group::Ui, "SystemUI", Status::Failed, at, "logcat", "reported startup failure"));
    }
    None
}
#[derive(Default)]
pub struct Evidence {
    items: BTreeMap<(Group, String), Observation>,
    failures: Vec<Observation>,
    durations: BTreeMap<(Group, String), Duration>,
    boot_completed: bool,
}
impl Evidence {
    #[must_use]
    pub fn has_failures(&self) -> bool { !self.failures.is_empty() }
    pub fn observe(&mut self, event: &AndroidEvent) {
        let o = match event {
            AndroidEvent::Evidence(o) => o.clone(),
            AndroidEvent::KernelSuReady { at, .. } => obs(Group::KernelSu, "kernel driver", Status::Success, *at, "kmsg", "initialization reported"),
            AndroidEvent::KsudExec { at, pid } => obs(Group::KernelSu, &format!("ksud PID {pid}"), Status::Observed, *at, "kmsg", "execution observed"),
            AndroidEvent::ModuleDiscovered { id, .. } => obs(Group::Modules, id, Status::Detected, Duration::ZERO, "inventory", "installed and enabled; execution unknown"),
            AndroidEvent::NativeServiceStarting { at, name } => obs(native_group(name), name, Status::Starting, *at, "kmsg", "init start"),
            AndroidEvent::NativeServiceStarted { at, name, .. } => obs(native_group(name), name, Status::Observed, *at, "kmsg", "PID started; readiness unknown"),
            AndroidEvent::NativeServiceExited { at, name, status, oneshot, .. } => {
                let result = if *status != 0 { Status::Failed } else if *oneshot { Status::Success } else { Status::Observed };
                obs(native_group(name), name, result, *at, "kmsg", &format!("exit status {status}"))
            },
            AndroidEvent::BoottimeProperty { service, started_at } => obs(native_group(service), service, Status::Observed, *started_at, "property", "start timestamp only"),
            AndroidEvent::InitStage { at, stage } => obs(Group::Android, &format!("init {stage}"), Status::Observed, *at, "kmsg", "stage started"),
            AndroidEvent::InitAction { at, action } => obs(Group::Android, action, Status::Observed, *at, "kmsg", "init action"),
            AndroidEvent::BootPhase { at, phase } => obs(Group::Android, &format!("BootPhase {phase}"), Status::Observed, *at, "logcat", "phase start"),
            AndroidEvent::PhoenixStage { at, stage, .. } => obs(Group::Android, stage.strip_prefix("STAGE_ANDROID_").or_else(|| stage.strip_prefix("STAGE_NATIVE_")).unwrap_or(stage), Status::Observed, *at, "phoenix", "vendor milestone"),
            AndroidEvent::SystemServiceStarting { at, class_name, .. } => obs(Group::Android, class_name.rsplit('.').next().unwrap_or(class_name), Status::Starting, *at, "logcat", "framework start"),
            AndroidEvent::SystemTimingBegin { at, tag, .. } => {
                let Some(tag) = identifier(tag) else { return; };
                obs(Group::Android, tag, Status::Starting, *at, "logcat", "timing begin")
            },
            AndroidEvent::SystemTimingComplete { at, tag, took, .. } => {
                let Some(tag) = identifier(tag) else { return; };
                obs(Group::Android, tag, Status::Success, *at, "logcat", &format!("{} ms reported", took.as_millis()))
            },
            AndroidEvent::SystemFailure { at, unit, .. } => {
                let Some(unit) = identifier(unit) else { return; };
                obs(Group::Android, unit, Status::Failed, *at, "logcat", "framework startup failure")
            },
            AndroidEvent::BootCompleted { at } => {
                self.boot_completed = true;
                obs(Group::Android, "boot completed", Status::Success, *at, "boot", "completion reported")
            },
        };
        let key = (o.group, o.item.clone());
        if self.items.get(&key).is_some_and(|old| old.at > o.at || (old.at == o.at && old.status == o.status)) { return; }
        if let AndroidEvent::SystemTimingComplete { took, .. } = event {
            self.durations.insert(key.clone(), *took);
        } else if o.status == Status::Starting {
            self.durations.remove(&key);
        } else if matches!(o.status, Status::Success | Status::Failed)
            && let Some(old) = self.items.get(&key)
            && old.status == Status::Starting
            && let Some(duration) = o.at.checked_sub(old.at)
        {
            self.durations.insert(key.clone(), duration);
        }
        if o.status == Status::Failed {
            if self.failures.len() == 64 { self.failures.remove(0); }
            self.failures.push(o.clone());
        }
        if self.items.len() < 2048 || self.items.contains_key(&key) { self.items.insert(key, o); }
    }

    /// Feed the original BootView a stable hierarchical projection. Category membership
    /// is not a claim that Android init blocks on a module. Only explicit outcomes are done.
    #[must_use]
    pub fn tree_snapshot(&self, rows: u16) -> (BootState, BootProjection) {
        let framework = self.boot_completed || self.items.values().any(|o| o.group == Group::Android &&
            (o.item.starts_with("BootPhase ") || o.detail == "framework start"));
        let phase = if framework { Phase::Host } else { Phase::Initrd };
        let mut state = BootState::new(phase, &android_vocabulary());
        state.set_root("android-boot".into());
        if self.boot_completed { state.apply(BootChange::BootFinished); }
        let mut forest = Vec::new();
        // Reserve the original failure panel, time axis and footer on small portrait screens.
        let budget = usize::from(rows).saturating_sub(16).max(6);
        let per_group = budget.saturating_sub(6) / 6;
        let mut job_id = 1u32;
        for group in Group::ALL {
            let entries: Vec<_> = self.items.values().filter(|o| o.group == group).collect();
            let mut children = Vec::new();
            let mut by_module: BTreeMap<&str, Vec<&Observation>> = BTreeMap::new();
            if group == Group::Modules {
                for o in &entries {
                    let module = o.item.split('/').next().unwrap_or(&o.item);
                    by_module.entry(module).or_default().push(o);
                }
                for (id, observations) in &by_module {
                    let scripts: Vec<_> = observations.iter().filter(|o| o.item.contains('/')).map(|o| leaf(o, o.item.split_once('/').map_or(o.item.as_str(), |(_, script)| script))).collect();
                    let mut node = branch(format!("{id} ({})", scripts.len()), scripts);
                    if node.children.is_empty() {
                        node = leaf(observations[0], id);
                    }
                    children.push(node);
                }
            } else {
                children.extend(entries.iter().map(|o| leaf(o, &o.item)));
            }
            // Fixed lexical order: no time-driven sorting or paging. Fold large groups,
            // expose their count, and keep full evidence in the RAM report.
            let total = children.len();
            if per_group == 0 {
                children.clear();
            } else if group == Group::Modules {
                let mut remaining = per_group;
                children.retain_mut(|node| {
                    if remaining == 0 { return false; }
                    remaining -= 1;
                    let hidden = node.children.len().saturating_sub(remaining);
                    node.children.truncate(remaining);
                    remaining -= node.children.len();
                    if hidden > 0 { node.row.label.push_str(&format!(" +{hidden}")); }
                    true
                });
            } else {
                children.truncate(per_group);
            }
            let shown = children.len();
            let label = if entries.is_empty() { format!("{} [UNKNOWN]", group.title()) }
                else if shown < total { format!("{} ({total}; +{})", group.title(), total-shown) }
                else { format!("{} ({total})", group.title()) };
            forest.push(branch(label, children));
            for o in entries {
                let unit = format!("{:?}:{}", o.group, o.item);
                state.track_unit(UnitFacts {
                    name: unit.clone(), short_name: o.item.clone(), kind: UnitKind::Service,
                    description: None, after: Vec::new(), before: Vec::new(), timeouts: UnitTimeouts::default(),
                }, Activity::default());
                if o.status != Status::Skipped { state.queue_job(job_id, &unit, JobKind::Unknown, o.at); }
                match o.status {
                    Status::Success => state.finish_job(job_id, JobResult::Done, o.at),
                    Status::Failed => state.finish_job(job_id, JobResult::Failed, o.at),
                    Status::Skipped => {},
                    _ => {}
                }
                job_id += 1;
                if let Some(duration) = self.durations.get(&(o.group, o.item.clone()))
                    && let Some(started_at) = o.at.checked_sub(*duration)
                {
                    state.finished_runs.push(FinishedRun {
                        label: o.item.clone(), started_at, finished_at: o.at,
                        failed: o.status == Status::Failed,
                    });
                }
            }
        }
        // Keep earlier failures even after the item recovered. Use original FailurePanel.
        state.failed = self.failures.iter().map(|o| FailedUnit {
            unit: format!("{:?}:{}:{}", o.group, o.item, o.at.as_millis()),
            label: o.item.clone(), kind: FailureKind::Broke,
            explanation: FailureExplanation::Explained(FailureCause {
                reason: o.detail.clone(),
                log_lines: vec![format!("[{}] {:.2}s {}", o.source, o.at.as_secs_f64(), o.detail)],
            }),
        }).collect();
        (state, BootProjection { forest, milestones: Vec::new() })
    }

    #[must_use]
    pub fn report(&self) -> String {
        use std::fmt::Write as _;
        let mut out = String::new();
        for group in Group::ALL {
            let _ = writeln!(out, "\n{}", group.title());
            for o in self.items.values().filter(|o| o.group == group) {
                let _ = writeln!(out, "{}\t{:.3}s\t{}\t{}\t{}", o.status.label(), o.at.as_secs_f64(), o.item, o.source, o.detail);
                if let Some(duration) = self.durations.get(&(o.group, o.item.clone())) {
                    let _ = writeln!(out, "OBSERVED INTERVAL\t{}\t{} ms", o.item, duration.as_millis());
                }
            }
        }
        for o in &self.failures {
            let _ = writeln!(out, "FAILURE\t{:.3}s\t{}\t{}\t{}", o.at.as_secs_f64(), o.item, o.source, o.detail);
        }
        out
    }
}
fn branch(label: String, children: Vec<TreeNode>) -> TreeNode {
    TreeNode {
        row: TreeRow { depth: 0, label, description: None, kind: UnitKind::Target,
            status: RowStatus::Waiting, chain: Vec::new() },
        children,
    }
}
fn leaf(o: &Observation, label: &str) -> TreeNode {
    let status = match o.status {
        Status::Success => RowStatus::Done,
        Status::Failed => RowStatus::Failed(FailureKind::Broke),
        // A start marker does not prove that the process is still executing.
        _ => RowStatus::Waiting,
    };
    TreeNode { row: TreeRow {
        depth: 0, label: format!("{} {label}", o.status.label()),
        description: None, kind: UnitKind::Service, status, chain: Vec::new(),
    }, children: Vec::new() }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn original_tree_is_stable_and_nested() {
        let mut e = Evidence::default();
        e.observe(&AndroidEvent::ModuleDiscovered { id: "demo".into(), name: "Demo".into() });
        e.observe(&AndroidEvent::Evidence(obs(Group::Modules, "demo/service.sh", Status::Starting, Duration::from_secs(1), "logcat", "start")));
        let (_, p) = e.tree_snapshot(64);
        let (_, again) = e.tree_snapshot(64);
        assert_eq!(p.forest.len(), 6);
        assert_eq!(p.forest[1].children[0].children[0].row.label, "START service.sh");
        assert_eq!(p.forest[1].children[0].children[0].row, again.forest[1].children[0].children[0].row);
        assert_eq!(p.forest[1].children[0].children[0].row.status, RowStatus::Waiting);
    }
    #[test] fn installed_is_not_loaded() {
        let mut e = Evidence::default();
        e.observe(&AndroidEvent::ModuleDiscovered { id: "demo".into(), name: "Demo".into() });
        e.observe(&AndroidEvent::BootCompleted { at: Duration::from_secs(10) });
        assert!(e.report().contains("FOUND\t0.000s\tdemo"));
        assert!(!e.report().contains("OK\t0.000s\tdemo"));
    }
    #[test] fn script_start_and_timeout() {
        let at = Duration::from_secs(3);
        let o = logcat(at, 1, "I", "ksud", "exec /data/adb/modules/demo/service.sh").unwrap();
        assert_eq!(o.status, Status::Starting);
        let f = logcat(at, 1, "W", "ksud", "Timed out waiting for script: /data/adb/modules/demo/service.sh").unwrap();
        assert_eq!(f.status, Status::Failed);
        assert!(logcat(at, 1, "I", "ksud", "exec /data/adb/modules/demo/service.sh secret").is_none());
    }
    #[test] fn lsp_scopes_and_kpm_attempt() {
        let at = Duration::from_secs(3);
        let a = logcat(at, 42, "D", "VectorModuleManager", "Loading module org.demo").unwrap();
        let b = logcat(at, 43, "D", "VectorModuleManager", "Loaded module org.demo successfully.").unwrap();
        assert_ne!(a.item, b.item);
        assert_eq!(a.status, Status::Starting);
        assert_eq!(b.status, Status::Success);
        assert_eq!(kernel(at, "loading kpm: demo, version: 1").unwrap().status, Status::Starting);
    }
    #[test] fn kpm_return_code_without_args() {
        let at = Duration::from_secs(2);
        let ok = kernel(at, "[+] KP I load_module_ex: [demo] succeed with [private]").unwrap();
        let bad = kernel(at, "[+] KP I load_module_ex: [demo] failed with [private] error: -22, try exit ...").unwrap();
        assert_eq!(ok.status, Status::Success);
        assert_eq!(bad.status, Status::Failed);
        assert_eq!(bad.detail, "module init error -22");
        assert!(!format!("{bad:?}").contains("private"));
    }
    #[test] fn boot_animation_is_not_boot_completed() {
        let a = logcat(Duration::ZERO, 1, "I", "wm_boot_animation_done", "1").unwrap();
        assert_eq!(a.status, Status::Observed);
    }
    #[test] fn failure_remains_after_restart() {
        let mut e = Evidence::default();
        let at = Duration::from_secs(2);
        e.observe(&AndroidEvent::NativeServiceExited { at, name: "surfaceflinger".into(), pid: 1, status: 1, oneshot: false, took: None });
        e.observe(&AndroidEvent::NativeServiceStarted { at: at + Duration::from_secs(1), name: "surfaceflinger".into(), pid: 2 });
        assert!(e.report().contains("FAILURE\t2.000s\tsurfaceflinger"));
    }
}
