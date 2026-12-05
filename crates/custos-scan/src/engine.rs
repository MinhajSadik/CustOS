use std::collections::{HashSet, VecDeque};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, mpsc};
use std::thread;

use custos_core::{
    AgentReducer, Capability, CatalogEntry, CoverageGap, CoverageNote, DirectoryJob, FileIdentity,
    FindingKind, FindingReducer, GoBuildCacheReducer, HomebrewCacheReducer, HostFacts,
    PROGRESS_INTERVAL, PathScope, ProcessObservation, RULE_VERSION, RootState, ScanBudget,
    ScanSnapshot, TotalsAccumulator,
    VolumeReading, apply_activity, sort_findings,
};

use crate::cancel::CancelToken;

const CANCEL_CHECK_INTERVAL: usize = 1024;
const QUEUED_JOBS_PER_WORKER: usize = 4;

#[derive(Debug)]
pub struct PreparedRoot<R> {
    pub handle: R,
    pub resolved_path: String,
    pub job: DirectoryJob,
    pub entry: CatalogEntry,
    pub notes: Vec<CoverageNote>,
    pub state: RootState,
}

#[derive(Debug, Default)]
pub struct DirectoryPage {
    pub entries: Vec<CatalogEntry>,
    pub descent: Vec<DirectoryJob>,
    pub gaps: Vec<CoverageGap>,
}

impl DirectoryPage {
    pub fn gap(gap: CoverageGap) -> Self {
        Self {
            entries: Vec::new(),
            descent: Vec::new(),
            gaps: vec![gap],
        }
    }
}

pub trait ScanPlatform: Sync {
    type Root: Sync;

    fn prepare_root(&self, path: &str) -> Result<PreparedRoot<Self::Root>, CoverageGap>;
    fn list(&self, root: &Self::Root, job: &DirectoryJob, cancel: &CancelToken) -> DirectoryPage;
    fn volume(&self, path: &str) -> VolumeReading;
    fn processes(&self) -> ProcessObservation;
    fn host(&self) -> HostFacts;
    fn now_ms(&self) -> i64;
    fn root_state(&self, path: &str) -> Option<RootState> {
        self.prepare_root(path).ok().map(|prepared| prepared.state)
    }
    fn halted(&self) {}
    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::cleanup_actions()]
    }
}

struct Coordinator<'a> {
    budget: ScanBudget,
    cancel: &'a CancelToken,
    stop: &'a AtomicBool,
    on_halt: &'a dyn Fn(),
    progress: &'a mut dyn FnMut(u64),
    totals: TotalsAccumulator,
    findings: FindingReducer,
    go_cache: GoBuildCacheReducer,
    homebrew_cache: HomebrewCacheReducer,
    agents: AgentReducer,
    gaps: Vec<CoverageGap>,
    pending: VecDeque<DirectoryJob>,
    listed: HashSet<FileIdentity>,
    visited: u64,
    halt: bool,
}

impl Coordinator<'_> {
    fn note(&mut self, gap: CoverageGap) {
        if !self.gaps.contains(&gap) {
            self.gaps.push(gap);
        }
    }

    fn observe(&mut self, entry: &CatalogEntry) {
        self.totals.include(entry);
        self.findings.observe(entry);
        self.go_cache.observe(entry);
        self.homebrew_cache.observe(entry);
        self.agents.observe(entry);
        self.visited += 1;
        if self.visited.is_multiple_of(PROGRESS_INTERVAL) {
            (self.progress)(self.visited);
        }
    }

    fn halt_now(&mut self) {
        self.halt = true;
        self.pending.clear();
        if !self.stop.swap(true, Ordering::AcqRel) {
            (self.on_halt)();
        }
    }

    fn stop_for_cancel(&mut self) {
        self.note(CoverageGap::Cancelled);
        self.halt_now();
    }

    fn next_job(&mut self) -> Option<DirectoryJob> {
        while !self.halt {
            if self.cancel.is_cancelled() {
                self.stop_for_cancel();
                return None;
            }
            let job = self.pending.pop_front()?;
            if job.depth > self.budget.max_depth() {
                self.note(CoverageGap::DepthBudget);
                continue;
            }
            return Some(job);
        }
        None
    }

    fn absorb(&mut self, page: DirectoryPage) {
        if self.cancel.is_cancelled() {
            self.stop_for_cancel();
        }
        for gap in page.gaps {
            self.note(gap);
        }
        for (index, child) in page.entries.iter().enumerate() {
            if self.halt {
                break;
            }
            if (index + 1).is_multiple_of(CANCEL_CHECK_INTERVAL) && self.cancel.is_cancelled() {
                self.stop_for_cancel();
                break;
            }
            if child.depth > self.budget.max_depth() {
                self.note(CoverageGap::DepthBudget);
                continue;
            }
            if self.visited >= self.budget.max_entries() as u64 {
                self.note(CoverageGap::EntryBudget);
                self.halt_now();
                break;
            }
            self.observe(child);
        }
        if !self.halt {
            for child in page.descent {
                if self.listed.contains(&child.identity) {
                    continue;
                }
                if child.depth > self.budget.max_depth() {
                    self.note(CoverageGap::DepthBudget);
                    continue;
                }
                self.listed.insert(child.identity);
                self.pending.push_back(child);
            }
        }
    }
}

pub fn scan<P: ScanPlatform>(
    platform: &P,
    root_path: &str,
    budget: ScanBudget,
    cancel: &CancelToken,
    progress: &mut dyn FnMut(u64),
) -> ScanSnapshot {
    let host = platform.host();
    let prepared = match platform.prepare_root(root_path) {
        Ok(prepared) => prepared,
        Err(gap) => {
            return ScanSnapshot {
                root_path: root_path.to_owned(),
                scanned_at_ms: platform.now_ms(),
                totals: TotalsAccumulator::new().finish(),
                findings: Vec::new(),
                agents: Vec::new(),
                gaps: vec![gap],
                notes: Vec::new(),
                visited_entries: 0,
                peak_directory_workers: 0,
                rule_version: RULE_VERSION.to_owned(),
                volume: platform.volume(root_path),
                host,
                root_state: None,
                processes: ProcessObservation::default(),
            };
        }
    };
    let PreparedRoot {
        handle,
        resolved_path,
        job,
        entry,
        notes,
        state: root_state,
    } = prepared;
    let stop = AtomicBool::new(false);
    let notify_halt = || platform.halted();
    let mut coordinator = Coordinator {
        budget,
        cancel,
        stop: &stop,
        on_halt: &notify_halt,
        progress,
        totals: TotalsAccumulator::new(),
        findings: FindingReducer::new(&resolved_path),
        go_cache: GoBuildCacheReducer::new(),
        homebrew_cache: HomebrewCacheReducer::new(),
        agents: AgentReducer::new(&entry.name),
        gaps: Vec::new(),
        pending: VecDeque::new(),
        listed: HashSet::from([job.identity]),
        visited: 0,
        halt: false,
    };
    coordinator.observe(&entry);
    if cancel.is_cancelled() {
        coordinator.stop_for_cancel();
    } else {
        coordinator.pending.push_back(job);
    }

    let active = AtomicUsize::new(0);
    let peak = AtomicUsize::new(0);
    let workers = budget.max_directory_workers();
    let (job_sender, job_receiver) = mpsc::channel::<DirectoryJob>();
    let job_receiver = Mutex::new(job_receiver);
    let (page_sender, page_receiver) = mpsc::channel::<DirectoryPage>();
    thread::scope(|scope| {
        for _ in 0..workers {
            let page_sender = page_sender.clone();
            let job_receiver = &job_receiver;
            let handle = &handle;
            let active = &active;
            let peak = &peak;
            let stop = &stop;
            scope.spawn(move || {
                loop {
                    let received = match job_receiver.lock() {
                        Ok(guard) => guard.recv(),
                        Err(poisoned) => poisoned.into_inner().recv(),
                    };
                    let Ok(job) = received else {
                        break;
                    };
                    let current = active.fetch_add(1, Ordering::AcqRel) + 1;
                    peak.fetch_max(current, Ordering::AcqRel);
                    let page = if cancel.is_cancelled() {
                        DirectoryPage::gap(CoverageGap::Cancelled)
                    } else if stop.load(Ordering::Acquire) {
                        DirectoryPage::default()
                    } else {
                        catch_unwind(AssertUnwindSafe(|| platform.list(handle, &job, cancel))).unwrap_or_else(
                            |_| {
                                DirectoryPage::gap(CoverageGap::WorkerFailed {
                                    path: job.relative_path.clone(),
                                })
                            },
                        )
                    };
                    active.fetch_sub(1, Ordering::AcqRel);
                    if page_sender.send(page).is_err() {
                        break;
                    }
                }
            });
        }
        drop(page_sender);

        let mut in_flight = 0usize;
        let dispatch = |coordinator: &mut Coordinator<'_>, in_flight: &mut usize| {
            while *in_flight < workers * QUEUED_JOBS_PER_WORKER {
                let Some(job) = coordinator.next_job() else {
                    break;
                };
                if job_sender.send(job).is_err() {
                    coordinator.note(CoverageGap::WorkerFailed { path: String::new() });
                    coordinator.halt_now();
                    break;
                }
                *in_flight += 1;
            }
        };
        dispatch(&mut coordinator, &mut in_flight);
        while in_flight > 0 {
            let Ok(page) = page_receiver.recv() else {
                coordinator.note(CoverageGap::WorkerFailed { path: String::new() });
                break;
            };
            in_flight -= 1;
            coordinator.absorb(page);
            dispatch(&mut coordinator, &mut in_flight);
        }
        drop(job_sender);
    });

    let visited = coordinator.visited;
    (coordinator.progress)(visited);
    let processes = platform.processes();
    let scanned_at_ms = platform.now_ms();
    let go_cache = coordinator.go_cache.finish(scanned_at_ms, &processes);
    let homebrew_cache = coordinator.homebrew_cache.finish(scanned_at_ms);
    let mut findings = coordinator.findings.into_findings();
    let protected: Vec<String> = findings
        .iter()
        .filter(|finding| finding.kind.is_protected_owner())
        .map(|finding| finding.relative_path.clone())
        .collect();
    findings.retain(|finding| {
        !(finding.kind == FindingKind::PackageOrBuildDirectory
            && go_cache.roots_with_eligible.contains(&finding.relative_path))
            && !(finding.kind == FindingKind::ApplicationCacheDirectory
                && homebrew_cache.roots_with_eligible.contains(&finding.relative_path))
    });
    findings.extend(go_cache.findings.into_iter().filter(|finding| {
        !protected
            .iter()
            .any(|prefix| PathScope::covers(&finding.relative_path, prefix))
    }));
    findings.extend(homebrew_cache.findings.into_iter().filter(|finding| {
        !protected
            .iter()
            .any(|prefix| PathScope::covers(&finding.relative_path, prefix))
    }));
    sort_findings(&mut findings);
    apply_activity(&mut findings, &processes);
    let agents = coordinator.agents.reports(&resolved_path, &processes);
    ScanSnapshot {
        root_path: root_path.to_owned(),
        scanned_at_ms,
        totals: coordinator.totals.finish(),
        findings,
        agents,
        gaps: coordinator.gaps,
        notes,
        visited_entries: visited,
        peak_directory_workers: u32::try_from(peak.load(Ordering::Acquire)).unwrap_or(u32::MAX),
        rule_version: RULE_VERSION.to_owned(),
        volume: platform.volume(&resolved_path),
        host,
        root_state: Some(root_state),
        processes,
    }
}
