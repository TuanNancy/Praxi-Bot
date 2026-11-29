//! Per-daemon [`ComputerProvider`] implementation wired into [`serve`](crate::serve).
//!
//! Bridges:
//! * `local` desktop (`local_desktop` from 054 Linux Xvfb or Windows),
//! * `pc` / `node:<id>` paired remote desktops over [`PeerNetwork`] via cached,
//!   on-demand [`RemoteDesktop`] clients, and
//! * [`PeerEvent`] monitoring to refresh connected PCs and auto-resume runs
//!   paused with `waiting_for_pc`.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use agent_core::{AgentLoop, ComputerProvider};
use builtin_tools::pc::{PcError, PcLink};
use computer_target::{ComputerDesktop, ComputerNode};
use desktop_api::DesktopBackend;
use parking_lot::RwLock;
use peer_network::{Device, PeerNetwork, RemoteDesktop, Role, key_from_string, key_to_string};
use tokio::sync::broadcast::error::RecvError;

const MONITOR_POLL_INTERVAL: Duration = Duration::from_secs(5);
/// Cold relay or hole-punch dials do two RPCs. Two seconds is not enough for
/// that handshake, so the background monitor waits long enough for a relay
/// path. Run start does not dial; it only reads this cache.
const MONITOR_CONNECT_TIMEOUT: Duration = Duration::from_secs(15);
/// First wait after a failed dial of one peer; doubles per consecutive failure.
const DIAL_BACKOFF_BASE: Duration = MONITOR_POLL_INTERVAL;
/// A peer that never answers (for example a desktop app, which serves no RPC
/// and closes the host's dial) is retried at most this often.
const DIAL_BACKOFF_MAX: Duration = Duration::from_secs(5 * 60);

/// Human-readable label for a monitor warning. The pairing's display name is
/// what the owner recognises; the short key prefix is kept only so two peers
/// with the same name can still be told apart in the support log. The name is
/// user-chosen text, so debug-format it to escape control characters and keep
/// it from injecting lines into the support log.
fn peer_label(device: &Device) -> String {
    let name = device.name.trim();
    let name = if name.is_empty() {
        "<unnamed desktop>"
    } else {
        name
    };
    let short: String = device.id.chars().take(8).collect();
    format!("{name:?} ({short})")
}

/// Per-peer dial schedule. Without it the monitor redialled a peer that cannot
/// answer on every 5 s poll and on every heartbeat event, forever.
#[derive(Default)]
struct DialBackoff {
    peers: HashMap<String, (u32, Instant)>,
}

impl DialBackoff {
    fn allowed(&self, id: &str, now: Instant) -> bool {
        self.peers.get(id).is_none_or(|(_, next)| now >= *next)
    }

    /// Record a failed dial; returns how many in a row have failed.
    fn failed(&mut self, id: &str, now: Instant) -> u32 {
        let failures = self.peers.get(id).map_or(0, |(n, _)| *n).saturating_add(1);
        let wait = DIAL_BACKOFF_BASE
            .saturating_mul(1u32 << (failures - 1).min(16))
            .min(DIAL_BACKOFF_MAX);
        self.peers.insert(id.to_owned(), (failures, now + wait));
        failures
    }

    fn clear(&mut self, id: &str) {
        self.peers.remove(id);
    }
}

enum MonitorConnectError {
    Failed(String),
    TimedOut,
}

/// Apply [`MONITOR_CONNECT_TIMEOUT`] to one connect attempt.
async fn within_monitor_budget<T, F>(work: F) -> Result<T, MonitorConnectError>
where
    F: std::future::Future<Output = Result<T, String>>,
{
    match tokio::time::timeout(MONITOR_CONNECT_TIMEOUT, work).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(err)) => Err(MonitorConnectError::Failed(err)),
        Err(_elapsed) => Err(MonitorConnectError::TimedOut),
    }
}

#[derive(Clone)]
struct CachedRemote {
    id: String,
    name: String,
    role: Role,
    pairing_generation: String,
    capabilities: Vec<String>,
    backend: Arc<dyn DesktopBackend>,
    /// The same connection, for the `pc.*` families (card 272). `None` in tests
    /// that only exercise desktop placement.
    remote: Option<Arc<RemoteDesktop>>,
}

/// Runtime computer availability exposed to [`AgentLoop`] by the daemon.
pub struct CliComputerProvider {
    host_mode: bool,
    local_desktop: Option<Arc<dyn DesktopBackend>>,
    has_display: bool,
    browser_available: bool,
    /// Machine-bound id of this daemon (identity-key fingerprint). Not `"local"`.
    local_id: String,
    net: Option<PeerNetwork>,
    remotes: RwLock<HashMap<String, CachedRemote>>,
    active_pc_id: RwLock<Option<String>>,
    dial_backoff: parking_lot::Mutex<DialBackoff>,
}

impl CliComputerProvider {
    /// Build a provider for `serve` using detected local capabilities and the
    /// optional active [`PeerNetwork`].
    #[must_use]
    pub fn new(
        host_mode: bool,
        local_desktop: Option<Arc<dyn DesktopBackend>>,
        net: Option<PeerNetwork>,
        local_id: impl Into<String>,
    ) -> Self {
        let has_display = local_desktop.is_some() || browser_cdp::host::has_display();
        let browser_available = browser_cdp::find_browser().is_ok();
        Self {
            host_mode,
            local_desktop,
            has_display,
            browser_available,
            local_id: local_id.into(),
            net,
            remotes: RwLock::new(HashMap::new()),
            active_pc_id: RwLock::new(None),
            dial_backoff: parking_lot::Mutex::new(DialBackoff::default()),
        }
    }

    /// Override detected display/browser flags (for hermetic tests).
    #[cfg(test)]
    #[must_use]
    pub fn with_capabilities(mut self, has_display: bool, browser_available: bool) -> Self {
        self.has_display = has_display;
        self.browser_available = browser_available;
        self
    }

    /// Reconcile cached [`RemoteDesktop`] sessions against currently connected
    /// paired peers, connecting new ones on demand and pruning offline/revoked
    /// peers.
    pub async fn refresh_all(&self) {
        let Some(net) = &self.net else {
            return;
        };
        let devices = net.devices();
        let mut online_candidates = Vec::new();
        for d in devices {
            let Ok(pk) = d.public_key() else {
                continue;
            };
            if is_remote_desktop_candidate(&d) && net.is_connected(&pk) {
                online_candidates.push((d, pk));
            }
        }

        // Drop any cached remotes whose peer disconnected or was unpaired.
        {
            let mut remotes = self.remotes.write();
            remotes.retain(|id, cached| {
                online_candidates
                    .iter()
                    .any(|(d, _)| &d.id == id && cached.matches(d))
            });
        }

        // Connect on demand for newly connected PC peers.
        for (device, pk) in &online_candidates {
            if self.remotes.read().contains_key(&device.id) {
                continue;
            }
            if !self.dial_backoff.lock().allowed(&device.id, Instant::now()) {
                continue;
            }
            match within_monitor_budget(async {
                RemoteDesktop::connect(net, pk)
                    .await
                    .map_err(|err| err.to_string())
            })
            .await
            {
                Err(MonitorConnectError::Failed(err)) => {
                    let n = self.dial_backoff.lock().failed(&device.id, Instant::now());
                    support_logs::tracing::warn!(target: "praxi_support", reason = "component_warning",
                        "warning: remote desktop connect to {} failed (attempt {n}, backing off): {err}",
                        peer_label(device)
                    );
                }
                Err(MonitorConnectError::TimedOut) => {
                    let n = self.dial_backoff.lock().failed(&device.id, Instant::now());
                    support_logs::tracing::warn!(target: "praxi_support", reason = "component_warning",
                        "warning: remote desktop connect to {} timed out after {}s (attempt {n}, backing off)",
                        peer_label(device),
                        MONITOR_CONNECT_TIMEOUT.as_secs()
                    );
                }
                Ok(remote) => {
                    self.dial_backoff.lock().clear(&device.id);
                    // Pairing/capabilities may have changed while RPC was in flight.
                    if !net.device(pk).is_some_and(|d| {
                        d.pairing_generation == device.pairing_generation
                            && d.capabilities == device.capabilities
                            && d.role == device.role
                    }) {
                        continue;
                    }
                    let remote = Arc::new(remote);
                    let backend: Arc<dyn DesktopBackend> = remote.clone();
                    self.remotes.write().insert(
                        device.id.clone(),
                        CachedRemote {
                            id: device.id.clone(),
                            name: device.name.clone(),
                            role: device.role,
                            pairing_generation: device.pairing_generation.clone(),
                            capabilities: device.capabilities.clone(),
                            backend,
                            remote: Some(remote),
                        },
                    );
                }
            }
        }

        self.select_active_pc();
    }

    /// Drop remotes whose peer is gone. Does not dial.
    fn prune_cached_remotes(&self) {
        let Some(net) = &self.net else {
            return;
        };
        {
            let mut remotes = self.remotes.write();
            remotes.retain(|id, cached| {
                let Ok(pk) = key_from_string(id) else {
                    return false;
                };
                net.is_connected(&pk) && net.device(&pk).is_some_and(|d| cached.matches(&d))
            });
        }
        self.select_active_pc();
    }

    fn select_active_pc(&self) {
        let remotes = self.remotes.read();
        let current_still_valid = self
            .active_pc_id
            .read()
            .as_ref()
            .is_some_and(|id| remotes.get(id).is_some_and(|r| r.role == Role::Desktop));
        if current_still_valid {
            return;
        }
        // Prefer Role::Desktop over Role::Node when both are online, and break ties
        // deterministically by id.
        let best = remotes
            .values()
            .filter(|r| r.role == Role::Desktop)
            .min_by_key(|r| r.id.clone())
            .map(|r| r.id.clone());
        *self.active_pc_id.write() = best;
    }

    fn cached_target(&self, id: &str) -> Option<ComputerDesktop> {
        let cached = self.remotes.read().get(id).cloned()?;
        if let Some(net) = &self.net {
            let pk = key_from_string(id).ok()?;
            if !net.is_connected(&pk) || !net.device(&pk).is_some_and(|d| cached.matches(&d)) {
                return None;
            }
        }
        Some(ComputerDesktop {
            node: ComputerNode {
                id: cached.id,
                name: cached.name,
            },
            backend: cached.backend,
        })
    }

    /// The user's computer for a `pc_*` tool call: the connected paired desktop.
    fn mypc_remote(&self) -> Result<Arc<RemoteDesktop>, PcError> {
        let active = self.active_pc_id.read().clone();
        if let Some(id) = active.filter(|id| self.cached_target(id).is_some())
            && let Some(remote) = self.remotes.read().get(&id).and_then(|c| c.remote.clone())
        {
            return Ok(remote);
        }
        if self.mypc_node().is_some() {
            Err(PcError::Offline)
        } else {
            Err(PcError::NotPaired)
        }
    }

    fn invalidate(&self, id: &str) {
        self.dial_backoff.lock().clear(id);
        self.remotes.write().remove(id);
        self.select_active_pc();
    }
}

impl ComputerProvider for CliComputerProvider {
    fn local(&self) -> Option<Arc<dyn DesktopBackend>> {
        self.local_desktop.clone()
    }

    fn local_node(&self) -> ComputerNode {
        ComputerNode {
            id: self.local_id.clone(),
            name: "Local computer".into(),
        }
    }

    fn local_identity_bound(&self) -> bool {
        is_machine_fingerprint(&self.local_id)
    }

    fn paired_pc_unreachable(&self) -> bool {
        let Some(net) = &self.net else {
            return false;
        };
        let paired = net
            .devices()
            .iter()
            .any(|device| device.role == Role::Desktop && is_remote_desktop_candidate(device));
        paired && self.pc_target().is_none()
    }

    fn pc(&self) -> Option<Arc<dyn DesktopBackend>> {
        self.pc_target().map(|d| d.backend)
    }

    fn pc_target(&self) -> Option<ComputerDesktop> {
        let active = self.active_pc_id.read().clone()?;
        let target = self.cached_target(&active)?;
        (self.remotes.read().get(&active)?.role == Role::Desktop).then_some(target)
    }

    fn mypc_node(&self) -> Option<ComputerNode> {
        let net = self.net.as_ref()?;
        let mut pcs: Vec<Device> = net
            .devices()
            .into_iter()
            .filter(|d| d.role == Role::Desktop && is_remote_desktop_candidate(d))
            .collect();
        pcs.sort_by(|a, b| a.id.cmp(&b.id));
        let active = self.active_pc_id.read().clone();
        let chosen = pcs
            .iter()
            .find(|d| active.as_deref() == Some(d.id.as_str()))
            .or_else(|| pcs.first())?;
        Some(ComputerNode {
            id: chosen.id.clone(),
            name: chosen.name.clone(),
        })
    }

    fn pc_network_enabled(&self) -> bool {
        self.net.is_some()
    }

    fn is_host(&self) -> bool {
        self.host_mode
    }

    fn browser_available(&self) -> bool {
        self.browser_available
    }

    fn has_display(&self) -> bool {
        self.has_display
    }

    fn display_name(&self) -> Option<String> {
        // Only a display that really answered at start (`has_display`).
        if cfg!(target_os = "linux") && self.has_display && self.local_desktop.is_some() {
            std::env::var("DISPLAY")
                .ok()
                .filter(|d| !d.trim().is_empty())
        } else {
            None
        }
    }

    fn node(&self, id: &str) -> Option<Arc<dyn DesktopBackend>> {
        self.node_target(id).map(|d| d.backend)
    }

    fn node_target(&self, id: &str) -> Option<ComputerDesktop> {
        // Exact canonical key only. Display names are untrusted and non-unique.
        let pk = key_from_string(id).ok()?;
        if key_to_string(&pk) != id {
            return None;
        }
        self.cached_target(id)
    }

    /// Run start calls this under a short bound. It only prunes the cache; the
    /// monitor is what dials, on [`MONITOR_CONNECT_TIMEOUT`].
    fn prepare(&self) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            self.prune_cached_remotes();
        })
    }
}

/// The `pc_*` tools' link to the user's computer: every call resolves the
/// connected paired desktop when it runs, so a computer that went off or was
/// unpaired between two calls is "off", never a stale session.
pub struct CliPcLink {
    provider: Arc<CliComputerProvider>,
}

impl CliPcLink {
    #[must_use]
    pub fn new(provider: Arc<CliComputerProvider>) -> Self {
        Self { provider }
    }
}

#[async_trait::async_trait]
impl PcLink for CliPcLink {
    async fn call(
        &self,
        method: &str,
        params: serde_json::Value,
        timeout: Duration,
    ) -> Result<serde_json::Value, PcError> {
        let remote = self.provider.mypc_remote()?;
        match remote.call_raw(method, params, timeout).await {
            Ok(v) => Ok(v),
            Err(peer_network::PeerError::Rpc { message, .. }) => Err(PcError::Refused(message)),
            Err(peer_network::PeerError::Timeout) => Err(PcError::Failed(
                "no answer in time (nobody approved it at the computer, or it is busy)".into(),
            )),
            Err(peer_network::PeerError::Connection(_) | peer_network::PeerError::NotPaired(_)) => {
                Err(PcError::Offline)
            }
            Err(other) => Err(PcError::Failed(other.to_string())),
        }
    }

    fn desktop(
        &self,
        caller: &builtin_tools::pc::PcCaller,
    ) -> Result<Arc<dyn DesktopBackend>, PcError> {
        let remote = self.provider.mypc_remote()?;
        let mut extra = serde_json::Map::new();
        extra.insert(
            builtin_tools::pc::CALLER_KEY.into(),
            serde_json::json!({"id": caller.id, "name": caller.name}),
        );
        Ok(Arc::new(remote.attributed(extra)))
    }
}

impl CachedRemote {
    fn matches(&self, device: &Device) -> bool {
        self.id == device.id
            && self.pairing_generation == device.pairing_generation
            && self.role == device.role
            && self.capabilities == device.capabilities
            && self.name == device.name
    }
}

/// Public endpoint key for this daemon. The state bundle excludes the identity key.
pub(crate) fn machine_computer_id(data_dir: &std::path::Path, net: Option<&PeerNetwork>) -> String {
    if let Some(net) = net {
        return key_to_string(&net.id());
    }
    let path = data_dir.join("peer").join("identity.key");
    match peer_network::load_or_create_secret_key(&path) {
        Ok(key) => key_to_string(&key.public()),
        Err(err) => {
            support_logs::tracing::warn!(target: "praxi_support", reason = "component_warning",
                "warning: cannot read the daemon identity key ({err}); local computer grants will not match a previous machine"
            );
            // Not the legacy constant, and not a fingerprint, so imported
            // computer grants cannot match this process.
            "unbound-machine".into()
        }
    }
}

/// Whether `id` is a real 64-hex endpoint fingerprint (not the unbound fallback).
pub(crate) fn is_machine_fingerprint(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit())
}

pub(crate) fn is_remote_desktop_candidate(d: &Device) -> bool {
    let has_desktop_cap = d.capabilities.iter().any(|c| c == "desktop");
    match d.role {
        // Companion desktop app pairs with Role::Desktop; allow empty legacy caps too.
        Role::Desktop => d.capabilities.is_empty() || has_desktop_cap,
        // Headless/agent node (`bot-node`) uses Role::Node and advertises `"desktop"`.
        Role::Node => has_desktop_cap,
        Role::Phone | Role::Host => false,
    }
}

/// Subscribe to [`PeerNetwork`] events in the background, refreshing cached
/// remote PC connections and auto-resuming runs paused with `waiting_for_pc`.
pub fn spawn_peer_monitor(
    net: PeerNetwork,
    provider: Arc<CliComputerProvider>,
    agent: AgentLoop,
    weak_state: daemon_api::WeakAppState,
) {
    tokio::spawn(async move {
        let mut rx = net.subscribe();
        provider.refresh_all().await;
        let _ = agent.resume_waiting_for_pc().await;

        let mut poll = tokio::time::interval(MONITOR_POLL_INTERVAL);
        poll.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        poll.tick().await;

        loop {
            tokio::select! {
                ev = rx.recv() => {
                    match ev {
                        Ok(event) => {
                            if matches!(event.event.kind.as_str(), "paired" | "revoked") {
                                provider.invalidate(&key_to_string(&event.peer));
                            }
                            if weak_state.upgrade().is_none() { break; }
                            provider.refresh_all().await;
                            let _ = agent.resume_waiting_for_pc().await;
                        }
                        Err(RecvError::Lagged(_)) => {
                            provider.remotes.write().clear();
                            *provider.dial_backoff.lock() = DialBackoff::default();
                            if weak_state.upgrade().is_none() {
                                break;
                            }
                            provider.refresh_all().await;
                            let _ = agent.resume_waiting_for_pc().await;
                        }
                        Err(RecvError::Closed) => break,
                    }
                }
                _ = poll.tick() => {
                    if weak_state.upgrade().is_none() {
                        break;
                    }
                    provider.refresh_all().await;
                    let _ = agent.resume_waiting_for_pc().await;
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{DIAL_BACKOFF_BASE, DIAL_BACKOFF_MAX, DialBackoff};
    use std::time::Instant;

    /// A monitor warning must name the desktop the owner paired, not only the
    /// public key. The key is still useful, but only as a short prefix.
    #[test]
    fn monitor_warning_names_the_peer_not_its_full_key() {
        use peer_network::{Device, Role};

        let device = Device {
            id: "abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_owned(),
            name: "Living room PC".to_owned(),
            role: Role::Desktop,
            capabilities: vec!["desktop".to_owned()],
            addr: None,
            paired_at: 0,
            pairing_generation: "gen".to_owned(),
            admin: false,
        };
        let label = super::peer_label(&device);
        assert!(label.starts_with("\"Living room PC\""), "{label}");
        assert!(label.contains("abcdef01"), "{label}");
        assert!(!label.contains(&device.id), "{label}");

        let unnamed = Device {
            name: "  ".to_owned(),
            ..device.clone()
        };
        assert!(
            super::peer_label(&unnamed).starts_with("\"<unnamed desktop>\""),
            "{label}"
        );

        // A name chosen by the peer must not be able to inject a new log line.
        let hostile = Device {
            name: "PC\nwarning: fake owner action".to_owned(),
            ..device.clone()
        };
        let label = super::peer_label(&hostile);
        assert!(!label.contains('\n'), "{label}");
        assert!(label.contains("\\n"), "{label}");
    }

    /// A peer that answers every dial with a close (the desktop app serves no
    /// RPC) must be retried with growing gaps, not on every 5 s poll.
    #[test]
    fn failed_dials_back_off_exponentially_up_to_a_cap() {
        let mut b = DialBackoff::default();
        let t0 = Instant::now();
        assert!(b.allowed("desktop", t0));
        assert_eq!(b.failed("desktop", t0), 1);
        assert!(!b.allowed("desktop", t0 + DIAL_BACKOFF_BASE / 2));
        assert!(b.allowed("desktop", t0 + DIAL_BACKOFF_BASE));
        let t1 = t0 + DIAL_BACKOFF_BASE;
        b.failed("desktop", t1);
        assert!(!b.allowed("desktop", t1 + DIAL_BACKOFF_BASE));
        assert!(b.allowed("desktop", t1 + DIAL_BACKOFF_BASE * 2));
        for _ in 0..40 {
            b.failed("desktop", t1);
        }
        assert!(b.allowed("desktop", t1 + DIAL_BACKOFF_MAX));
        assert!(!b.allowed("desktop", t1 + DIAL_BACKOFF_MAX / 2));
        assert!(b.allowed("other", t1), "backoff is per peer");
        b.clear("desktop");
        assert!(b.allowed("desktop", t1));
    }

    #[test]
    fn unreadable_identity_key_is_not_a_fingerprint_and_recovers_next_boot() {
        let dir = tempfile::tempdir().unwrap();
        let key = dir.path().join("peer").join("identity.key");
        // A directory in place of the key file: the read fails like a locked file.
        std::fs::create_dir_all(&key).unwrap();
        let id = super::machine_computer_id(dir.path(), None);
        assert!(!super::is_machine_fingerprint(&id), "{id}");
        std::fs::remove_dir(&key).unwrap();
        let id = super::machine_computer_id(dir.path(), None);
        assert!(super::is_machine_fingerprint(&id), "{id}");
        assert_eq!(id, super::machine_computer_id(dir.path(), None));
    }

    use std::sync::atomic::{AtomicUsize, Ordering};

    use agent_core::{AgentLoop, BotProfile, LoopConfig, Providers};
    use async_trait::async_trait;
    use builtin_tools::{BuiltinConfig, ToolGate};
    use computer_target::{ComputerLabel, ComputerTarget, resolve};
    use daemon_api::{AppState, DaemonConfig, fake::FakeProvider};
    use desktop_api::{
        Action, ActionResult, Capabilities, DesktopError, Image, Quality, Region, Snapshot,
        TreeQuality, UiNode, WindowInfo,
        snapshot::{AppSpec, Pid, Rect},
    };
    use peer_network::{
        DesktopRpcHandler, HeartbeatConfig, PairTicket, PeerConfig, RelayConfig, key_from_string,
    };
    use permission_engine::Policy;
    use protocol::{BotId, ChatId, RunId, UserId};
    use storage::{Bot, Chat, Storage, User, now_ms};
    use tool_registry::ToolRegistry;

    use super::*;

    fn test_machine_id() -> &'static str {
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    }

    struct FakePcDesktop {
        label: &'static str,
        snapshots: AtomicUsize,
        clicks: AtomicUsize,
    }

    impl FakePcDesktop {
        fn new(label: &'static str) -> Arc<Self> {
            Arc::new(Self {
                label,
                snapshots: AtomicUsize::new(0),
                clicks: AtomicUsize::new(0),
            })
        }
    }

    #[async_trait]
    impl DesktopBackend for FakePcDesktop {
        async fn snapshot(&self, _scope: Option<u64>) -> Result<Snapshot, DesktopError> {
            self.snapshots.fetch_add(1, Ordering::SeqCst);
            let nodes = vec![UiNode::new(
                0,
                "button",
                format!("OK-{}", self.label),
                None,
                Some(Rect {
                    x: 10.0,
                    y: 10.0,
                    width: 60.0,
                    height: 24.0,
                }),
                vec![],
            )];
            let quality = TreeQuality::assess(&nodes);
            Ok(Snapshot {
                window: WindowInfo {
                    id: 1,
                    title: format!("PC-{}", self.label),
                    pid: 42,
                    bounds: Rect {
                        x: 0.0,
                        y: 0.0,
                        width: 800.0,
                        height: 600.0,
                    },
                    focused: true,
                },
                nodes,
                generation: 1,
                quality,
            })
        }

        async fn act(&self, action: Action) -> Result<ActionResult, DesktopError> {
            if matches!(action, Action::Click { .. }) {
                self.clicks.fetch_add(1, Ordering::SeqCst);
            }
            Ok(ActionResult {
                dispatched: true,
                verified: Some(true),
                new_snapshot: None,
            })
        }

        async fn screenshot(
            &self,
            _region: Region,
            _quality: Quality,
        ) -> Result<Image, DesktopError> {
            Ok(Image {
                data: vec![1, 2, 3],
                width: 1,
                height: 1,
                mime_type: "image/png".into(),
            })
        }

        async fn windows(&self) -> Result<Vec<WindowInfo>, DesktopError> {
            Ok(vec![])
        }

        async fn launch(&self, _app: AppSpec) -> Result<Pid, DesktopError> {
            Ok(100)
        }

        fn capabilities(&self) -> Capabilities {
            Capabilities {
                platform: "windows".into(),
                accessibility_tree: true,
                screenshot: true,
                app_launch: true,
                has_display: true,
            }
        }
    }

    struct ReplaceableGate;

    #[async_trait]
    impl ToolGate for ReplaceableGate {
        async fn authorize(
            &self,
            _req: &builtin_tools::GateRequest,
        ) -> std::result::Result<(), String> {
            Err("agent loop replaces this gate".into())
        }
    }

    fn loopback_peer_cfg(
        dir: &std::path::Path,
        role: Role,
        name: &str,
        caps: Vec<&str>,
    ) -> PeerConfig {
        let mut cfg = PeerConfig::new(dir.to_path_buf());
        cfg.relay = RelayConfig::Disabled;
        cfg.bind_addr = Some("127.0.0.1:0".parse().unwrap());
        cfg.local_role = role;
        cfg.display_name = name.into();
        cfg.capabilities = caps.into_iter().map(str::to_owned).collect();
        cfg
    }

    #[test]
    fn pc_candidate_filter_and_resolution_matrix() {
        let key = key_from_string(&"0".repeat(64));
        let make_device = |role: Role, caps: Vec<&str>| Device {
            id: key
                .as_ref()
                .map_or_else(|_| "0".repeat(64), ToString::to_string),
            name: "pc".into(),
            role,
            capabilities: caps.into_iter().map(str::to_owned).collect(),
            addr: None,
            paired_at: 1,
            pairing_generation: "test".into(),
            admin: false,
        };

        assert!(is_remote_desktop_candidate(&make_device(
            Role::Desktop,
            vec![]
        )));
        assert!(is_remote_desktop_candidate(&make_device(
            Role::Desktop,
            vec!["desktop"]
        )));
        assert!(is_remote_desktop_candidate(&make_device(
            Role::Node,
            vec!["desktop", "browser"]
        )));
        assert!(!is_remote_desktop_candidate(&make_device(
            Role::Node,
            vec![]
        )));
        assert!(!is_remote_desktop_candidate(&make_device(
            Role::Node,
            vec!["browser"]
        )));
        assert!(!is_remote_desktop_candidate(&make_device(
            Role::Phone,
            vec!["desktop"]
        )));
        assert!(!is_remote_desktop_candidate(&make_device(
            Role::Host,
            vec!["desktop"]
        )));

        let vps_no_pc = CliComputerProvider::new(true, None, None, test_machine_id())
            .with_capabilities(false, true);
        let auto_res = resolve(&ComputerTarget::Auto, &vps_no_pc);
        assert_eq!(auto_res.label, ComputerLabel::Browser);
        assert!(auto_res.browser);
        assert!(!auto_res.wait_for_pc);

        let pc_res = resolve(&ComputerTarget::Pc, &vps_no_pc);
        assert!(!pc_res.wait_for_pc);
        assert!(
            pc_res
                .unavailable_reason
                .as_deref()
                .unwrap()
                .contains("networking is disabled")
        );

        let local_app = CliComputerProvider::new(
            false,
            Some(FakePcDesktop::new("local")),
            None,
            test_machine_id(),
        )
        .with_capabilities(true, false);
        let pc_local = resolve(&ComputerTarget::Pc, &local_app);
        assert_eq!(pc_local.label, ComputerLabel::Pc);
        assert!(pc_local.desktop.is_some());
        assert!(!pc_local.wait_for_pc);
    }

    fn cached(id: &str, name: &str, role: Role) -> CachedRemote {
        CachedRemote {
            id: id.into(),
            name: name.into(),
            role,
            pairing_generation: "pair-1".into(),
            capabilities: vec!["desktop".into()],
            backend: FakePcDesktop::new("cached"),
            remote: None,
        }
    }

    #[test]
    fn duplicate_names_never_select_nodes_and_pc_excludes_server_nodes() {
        let provider = CliComputerProvider::new(true, None, None, test_machine_id());
        let a = "00".repeat(32);
        let b = "d75a980182b10ab7d54bfed3c964073a0ee172f3daa62325af021a68f707511a".to_owned();
        key_from_string(&a).unwrap();
        key_from_string(&b).unwrap();
        provider
            .remotes
            .write()
            .insert(a.clone(), cached(&a, "same-name", Role::Node));
        provider
            .remotes
            .write()
            .insert(b.clone(), cached(&b, "same-name", Role::Desktop));
        provider.select_active_pc();
        assert_eq!(provider.pc_target().unwrap().node.id, b);
        assert!(provider.node("same-name").is_none());
        assert!(provider.node(&b.to_uppercase()).is_none());
        assert_eq!(provider.node_target(&a).unwrap().node.id, a);
        assert_eq!(provider.node_target(&b).unwrap().node.id, b);
        provider.remotes.write().remove(&b);
        provider.select_active_pc();
        assert!(provider.pc().is_none(), "server node is not a PC");
    }

    #[test]
    fn cached_remote_rejects_new_pairing_and_capability_change() {
        let cached = cached("key", "PC", Role::Desktop);
        let mut device = Device {
            id: "key".into(),
            name: "PC".into(),
            role: Role::Desktop,
            capabilities: vec!["desktop".into()],
            addr: None,
            paired_at: 1,
            pairing_generation: "pair-1".into(),
            admin: false,
        };
        assert!(cached.matches(&device));
        device.pairing_generation = "pair-2".into();
        assert!(!cached.matches(&device));
        device.pairing_generation = "pair-1".into();
        device.capabilities.push("browser".into());
        assert!(!cached.matches(&device));
    }

    fn setup_pc_host_harness(
        host_data: &std::path::Path,
        host_net: &PeerNetwork,
    ) -> (
        Arc<Storage>,
        ChatId,
        Arc<CliComputerProvider>,
        AgentLoop,
        AppState,
    ) {
        let storage = Arc::new(Storage::open(host_data).unwrap());
        let (user_id, bot_id, chat_id) = (UserId::new(), BotId::new(), ChatId::new());
        storage
            .insert_user(&User {
                id: user_id,
                name: "u".into(),
                created_at_ms: now_ms(),
            })
            .unwrap();
        let profile = BotProfile::from_toml_str(
            "[bot]\nid = \"pcbot\"\nname = \"PC\"\n[models]\nexecutor = \"fake/echo\"\n[runtime]\ncomputer = \"pc\"\n",
        )
        .unwrap();
        storage
            .insert_bot(&Bot {
                id: bot_id,
                user_id,
                name: "PC".into(),
                config: serde_json::json!({}),
                created_at_ms: now_ms(),
            })
            .unwrap();
        storage
            .insert_chat(&Chat {
                id: chat_id,
                user_id,
                bot_id,
                title: "c".into(),
                created_at_ms: now_ms(),
            })
            .unwrap();

        let provider = Arc::new(
            CliComputerProvider::new(true, None, Some(host_net.clone()), test_machine_id())
                .with_capabilities(false, false),
        );
        let mut bcfg = BuiltinConfig::new(host_data.join("bt"), Arc::new(ReplaceableGate));
        bcfg.dynamic_desktop = true;
        let agent = AgentLoop::new(
            storage.clone(),
            ToolRegistry::new(),
            Providers::single(Arc::new(FakeProvider)),
            LoopConfig {
                global_policy: Policy::full(),
                // The scripted provider calls desktop tools directly; this
                // test covers the PC peer plumbing, not tool discovery.
                legacy_tool_surface: true,
                ..LoopConfig::default()
            },
        )
        .with_builtin_tools(bcfg);
        agent.add_profile(bot_id, profile);
        agent.set_computer_provider(provider.clone());

        let state = AppState::new(
            agent.clone(),
            storage.clone(),
            DaemonConfig::new("host-only-token"),
        )
        .unwrap();
        spawn_peer_monitor(
            host_net.clone(),
            provider.clone(),
            agent.clone(),
            state.downgrade(),
        );
        (storage, chat_id, provider, agent, state)
    }

    async fn wait_for_run_state(
        storage: &Storage,
        run_id: RunId,
        target_state: &str,
        max_polls: usize,
    ) -> (Option<String>, Option<String>) {
        for _ in 0..max_polls {
            if let Some(r) = storage.get_run(run_id).unwrap()
                && r.state == target_state
            {
                return (r.computer_target, r.pause_reason);
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("run {run_id:?} did not reach state {target_state:?}");
    }

    async fn start_pc_peer(
        host_net: &PeerNetwork,
        pc_peer_dir: &std::path::Path,
        label: &'static str,
        pair: bool,
    ) -> (Arc<FakePcDesktop>, PeerNetwork, tokio::task::JoinHandle<()>) {
        let backend = FakePcDesktop::new(label);
        let pc_net = PeerNetwork::start(
            loopback_peer_cfg(pc_peer_dir, Role::Desktop, "my-pc", vec!["desktop"]),
            Some(Arc::new(DesktopRpcHandler::new(backend.clone()))),
        )
        .await
        .unwrap();
        if pair {
            let invite = host_net.create_invite(Role::Desktop).await;
            pc_net
                .pair(&PairTicket::parse(&invite.ticket).unwrap())
                .await
                .unwrap();
        }
        let hb_cfg = HeartbeatConfig {
            interval: Duration::from_millis(80),
            initial_backoff: Duration::from_millis(20),
            max_backoff: Duration::from_millis(100),
            connect_timeout: Duration::from_secs(1),
        };
        let hb = pc_net.spawn_heartbeat(host_net.id(), hb_cfg, Arc::new(|_| {}));
        (backend, pc_net, hb)
    }

    async fn disconnect_pc_and_wait_drop(
        host_net: &PeerNetwork,
        pc_net: PeerNetwork,
        hb: tokio::task::JoinHandle<()>,
        provider: &CliComputerProvider,
    ) {
        let pc_id = pc_net.id();
        hb.abort();
        pc_net.shutdown().await;
        for _ in 0..200 {
            if !host_net.is_connected(&pc_id) {
                provider.refresh_all().await;
                if provider.pc().is_none() {
                    return;
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        panic!("provider did not drop RemoteDesktop after PC disconnected");
    }

    #[tokio::test]
    async fn waiting_for_pc_auto_resumes_and_reconnects_over_peer_network() {
        let dir = tempfile::tempdir().unwrap();
        let host_data = dir.path().join("host");
        let pc_peer_dir = dir.path().join("pc-node");
        std::fs::create_dir_all(&host_data).unwrap();
        std::fs::create_dir_all(&pc_peer_dir).unwrap();

        let host_net = PeerNetwork::start(
            loopback_peer_cfg(&host_data.join("peer"), Role::Host, "vps", vec![]),
            None,
        )
        .await
        .unwrap();
        let (storage, chat_id, provider, agent, state) =
            setup_pc_host_harness(&host_data, &host_net);

        let prompt = "call:desktop_get_state {}\ncall:desktop_click {\"index\":0,\"gen\":$gen}";

        // 1. No PC connected -> run enters durable waiting_for_pc pause.
        let run1 = agent.run_turn(chat_id, prompt).unwrap();
        let (target, pause_reason) = wait_for_run_state(&storage, run1, "paused", 200).await;
        assert_eq!(pause_reason.as_deref(), Some("waiting_for_pc"));
        assert_eq!(target.as_deref(), Some("pc"));

        // 2. Pair and connect a PC node serving DesktopRpcHandler -> monitor auto-resumes run1.
        let (pc_backend1, pc_net1, hb1) =
            start_pc_peer(&host_net, &pc_peer_dir, "first", true).await;
        let (target, pause_reason) = wait_for_run_state(&storage, run1, "succeeded", 400).await;
        assert_eq!(pause_reason, None);
        assert_eq!(target.as_deref(), Some("pc"));
        assert!(pc_backend1.snapshots.load(Ordering::SeqCst) >= 1);
        assert_eq!(pc_backend1.clicks.load(Ordering::SeqCst), 1);

        // 3. Disconnect PC -> provider drops remote desktop; reconnect -> refreshes RemoteDesktop.
        disconnect_pc_and_wait_drop(&host_net, pc_net1, hb1, &provider).await;
        let (pc_backend2, pc_net2, hb2) =
            start_pc_peer(&host_net, &pc_peer_dir, "second", false).await;

        let mut reconnected = false;
        for _ in 0..200 {
            if provider.pc().is_some() {
                reconnected = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(
            reconnected,
            "monitor should reconnect RemoteDesktop after PC restarts"
        );

        let run2 = agent.run_turn(chat_id, prompt).unwrap();
        let _ = wait_for_run_state(&storage, run2, "succeeded", 400).await;
        assert!(pc_backend2.snapshots.load(Ordering::SeqCst) >= 1);
        assert_eq!(pc_backend2.clicks.load(Ordering::SeqCst), 1);

        hb2.abort();
        drop(state);
        pc_net2.shutdown().await;
        host_net.shutdown().await;
    }
    #[tokio::test]
    async fn two_pcs_with_duplicate_names_keep_keys_and_selection_distinct() {
        let dir = tempfile::tempdir().unwrap();
        let net = PeerNetwork::start(
            loopback_peer_cfg(&dir.path().join("host"), Role::Host, "host", vec![]),
            None,
        )
        .await
        .unwrap();
        let provider = CliComputerProvider::new(true, None, Some(net.clone()), test_machine_id())
            .with_capabilities(false, true);
        let (_, a, ha) = start_pc_peer(&net, &dir.path().join("a"), "A", true).await;
        let a_id = key_to_string(&a.id());
        for _ in 0..200 {
            provider.refresh_all().await;
            if provider.pc().is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        let original = resolve(&ComputerTarget::Pc, &provider);
        assert_eq!(original.node.unwrap().id, a_id);
        assert!(!original.browser, "remote PC cannot use the host browser");
        let (_, b, hb) = start_pc_peer(&net, &dir.path().join("b"), "B", true).await;
        let b_id = key_to_string(&b.id());
        for _ in 0..200 {
            provider.refresh_all().await;
            if provider.node_target(&b_id).is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert_eq!(provider.pc_target().unwrap().node.id, a_id);
        assert_eq!(provider.node_target(&b_id).unwrap().node.id, b_id);
        assert!(provider.node("my-pc").is_none());
        ha.abort();
        a.shutdown().await;
        for _ in 0..200 {
            provider.refresh_all().await;
            if provider.pc_target().is_some_and(|d| d.node.id == b_id) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(provider.node_target(&a_id).is_none());
        assert_eq!(provider.pc_target().unwrap().node.id, b_id);
        hb.abort();
        b.shutdown().await;
        net.shutdown().await;
    }

    /// The 257-A topology: a paired Desktop-role peer (the desktop app) serves
    /// no RPC. The host must dial it once, back off, and not redial per poll.
    #[tokio::test]
    async fn host_backs_off_from_a_desktop_peer_that_serves_no_rpc() {
        let dir = tempfile::tempdir().unwrap();
        let host = PeerNetwork::start(
            loopback_peer_cfg(&dir.path().join("host"), Role::Host, "host", vec![]),
            None,
        )
        .await
        .unwrap();
        let app = PeerNetwork::start(
            loopback_peer_cfg(
                &dir.path().join("app"),
                Role::Desktop,
                "app",
                vec!["desktop"],
            ),
            None,
        )
        .await
        .unwrap();
        let invite = host.create_invite(Role::Desktop).await;
        app.pair(&PairTicket::parse(&invite.ticket).unwrap())
            .await
            .unwrap();
        let hb = app.spawn_heartbeat(
            host.id(),
            HeartbeatConfig {
                interval: Duration::from_millis(80),
                initial_backoff: Duration::from_millis(20),
                max_backoff: Duration::from_millis(100),
                connect_timeout: Duration::from_secs(1),
            },
            Arc::new(|_| {}),
        );
        let provider = CliComputerProvider::new(true, None, Some(host.clone()), test_machine_id());
        let app_id = key_to_string(&app.id());
        for _ in 0..200 {
            if host.is_connected(&app.id()) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        provider.refresh_all().await;
        for _ in 0..5 {
            provider.refresh_all().await;
        }
        assert!(provider.pc().is_none());
        let failures = provider
            .dial_backoff
            .lock()
            .peers
            .get(&app_id)
            .map(|(n, _)| *n);
        assert_eq!(failures, Some(1));
        hb.abort();
        app.shutdown().await;
        host.shutdown().await;
    }

    /// A cold dial of 3s fits the monitor budget and would have been dropped
    /// by the old 2s bound. Virtual time, so the wait is instant.
    #[tokio::test(start_paused = true)]
    async fn monitor_connect_budget_accepts_a_three_second_dial() {
        let started = tokio::time::Instant::now();
        let connected = within_monitor_budget(async {
            tokio::time::sleep(Duration::from_secs(3)).await;
            Ok::<String, String>("desktop".into())
        })
        .await;
        assert!(
            connected.is_ok(),
            "a 3s cold dial must fit the monitor budget"
        );
        assert_eq!(started.elapsed(), Duration::from_secs(3));
        assert!(
            (10..=15).contains(&MONITOR_CONNECT_TIMEOUT.as_secs()),
            "monitor budget must stay in the 10-15s relay window"
        );
    }
}
