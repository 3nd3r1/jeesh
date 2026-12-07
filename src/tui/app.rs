use std::io::{self, IsTerminal, Stdout};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyEvent};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use jeesh::Error;
use jeesh::agent::AgentKind;
use jeesh::claude::default_sessions_dir;
use jeesh::config::{DEFAULT_PREVIEW_LINES, SortPreference, load_config_or_default};
use jeesh::discovery::discover_agents;
use jeesh::state::StateStore;
use jeesh::tmux::TmuxClient;
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;

use super::state::{AppAction, AppState, SortMode};
use super::ui;

/// Live polling cadence for agent discovery and `capture-pane -ep` previews.
const POLL_INTERVAL: Duration = Duration::from_millis(300);

/// Control signal returned after handling a key event in the TUI loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoopControl {
    Continue,
    Quit,
    Jump(String),
}

/// Stateful controller bridging [`AppState`] with the core `jeesh` backend.
pub struct TuiController {
    pub state: AppState,
    tmux: TmuxClient,
    state_store: StateStore,
    claude_sessions_dir: PathBuf,
    preview_lines: usize,
    #[cfg(test)]
    spawn_cmd: Option<fn(AgentKind) -> String>,
}

impl TuiController {
    #[must_use]
    pub fn ambient() -> Self {
        let mut controller = Self::new(
            TmuxClient::ambient(),
            StateStore::default_runtime(),
            default_sessions_dir(),
        );
        let (config, warning) = load_config_or_default();
        controller.preview_lines = config.preview_lines;
        let sort_mode = match config.sort {
            SortPreference::Recent => SortMode::Recent,
            SortPreference::Project => SortMode::Project,
        };
        controller.state.set_sort_mode(sort_mode);
        if let Some(warning) = warning {
            controller.state.set_error(warning);
        }
        controller
    }

    #[must_use]
    pub fn new(tmux: TmuxClient, state_store: StateStore, claude_sessions_dir: PathBuf) -> Self {
        Self {
            state: AppState::new(),
            tmux,
            state_store,
            claude_sessions_dir,
            preview_lines: DEFAULT_PREVIEW_LINES,
            #[cfg(test)]
            spawn_cmd: None,
        }
    }

    #[must_use]
    pub const fn tmux(&self) -> &TmuxClient {
        &self.tmux
    }

    /// Refresh discovered agents, prune stale hook states, and update the selected pane preview.
    pub fn refresh_all(&mut self) {
        match discover_agents(&self.tmux, &self.state_store, &self.claude_sessions_dir) {
            Ok(agents) => {
                self.state.apply_agents(agents);
            }
            Err(err) => {
                self.state.set_error(err.to_string());
                return;
            }
        }
        self.refresh_preview();
    }

    /// Capture live ANSI output for the currently selected pane, if any.
    pub fn refresh_preview(&mut self) {
        let Some(pane_id) = self.state.selected_agent().map(|a| a.pane_id.clone()) else {
            self.state.clear_preview();
            return;
        };

        match self
            .tmux
            .capture_pane_with_history(&pane_id, self.preview_lines)
        {
            Ok(output) => self.state.set_preview(output),
            Err(err) => self.state.set_error(err.to_string()),
        }
    }

    /// Handle one key event, dispatching any resulting tmux action and updating state.
    pub fn handle_key(&mut self, key: KeyEvent) -> LoopControl {
        match self.state.handle_key_event(key) {
            AppAction::None => LoopControl::Continue,
            AppAction::SelectionChanged(_) => {
                self.refresh_preview();
                LoopControl::Continue
            }
            AppAction::SendPrompt { pane_id, text } => {
                let label = self.label_for_pane(&pane_id);
                match self.tmux.send_prompt(&pane_id, &text) {
                    Ok(()) => {
                        self.state.set_info(format!("Sent prompt to {label}"));
                        self.refresh_all();
                    }
                    Err(err) => self.state.set_error(err.to_string()),
                }
                LoopControl::Continue
            }
            AppAction::SendControlKey { pane_id, key } => {
                let label = self.label_for_pane(&pane_id);
                match self.tmux.send_control_key(&pane_id, key) {
                    Ok(()) => {
                        if key.is_scroll() {
                            self.refresh_preview();
                        } else {
                            self.state
                                .set_info(format!("Sent {} to {label}", key.as_tmux_key()));
                            self.refresh_all();
                        }
                    }
                    Err(err) => self.state.set_error(err.to_string()),
                }
                LoopControl::Continue
            }
            AppAction::JumpToPane { pane_id } => LoopControl::Jump(pane_id),
            AppAction::OpenSpawnPicker => {
                match self.tmux.list_sessions() {
                    Ok(sessions) => self.state.open_spawn_picker(sessions),
                    Err(err) => self.state.set_error(err.to_string()),
                }
                LoopControl::Continue
            }
            AppAction::SpawnAgent { session, agent } => {
                match self.spawn_agent(&session, agent) {
                    Ok(pane_id) => {
                        self.state
                            .set_info(format!("Spawned {} in {session}", agent.as_str()));
                        self.state.select_pane_id(&pane_id);
                        self.refresh_all();
                    }
                    Err(err) => self.state.set_error(err.to_string()),
                }
                LoopControl::Continue
            }
            AppAction::KillPane { pane_id } => {
                let label = self.label_for_pane(&pane_id);
                match self.tmux.kill_pane(&pane_id) {
                    Ok(()) => {
                        let _ = self.state_store.remove(&pane_id);
                        self.state.set_info(format!("Closed {label}"));
                        self.refresh_all();
                    }
                    Err(err) => self.state.set_error(err.to_string()),
                }
                LoopControl::Continue
            }
            AppAction::Quit => LoopControl::Quit,
        }
    }

    fn spawn_agent(&self, session: &str, agent: AgentKind) -> Result<String, Error> {
        #[cfg(test)]
        if let Some(builder) = self.spawn_cmd {
            let cmd = builder(agent);
            return self.tmux.spawn_window(session, &cmd);
        }
        self.tmux.spawn_agent_window(session, agent)
    }

    fn label_for_pane(&self, pane_id: &str) -> String {
        self.state
            .agents()
            .iter()
            .find(|agent| agent.pane_id == pane_id)
            .map_or_else(|| pane_id.to_string(), ui::agent_target_label)
    }
}

/// Launch the interactive `jeesh` TUI popup.
pub fn run_tui() -> Result<(), Error> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(Error::Io(io::Error::other(
            "interactive TUI requires a terminal (TTY)",
        )));
    }

    install_panic_hook();

    let mut controller = TuiController::ambient();
    controller.refresh_all();

    let jump_target = {
        let mut terminal = TerminalGuard::enter()?;
        run_event_loop(&mut terminal, &mut controller)?
    };

    // Terminal is restored before switching client so the popup closes cleanly
    // onto the target pane (and any tmux error prints on the normal screen).
    if let Some(pane_id) = jump_target {
        controller.tmux().jump_to_pane(&pane_id)?;
    }

    Ok(())
}

fn run_event_loop(
    terminal: &mut TerminalGuard,
    controller: &mut TuiController,
) -> Result<Option<String>, Error> {
    let mut last_refresh = Instant::now();

    loop {
        terminal
            .terminal_mut()
            .draw(|frame| ui::render(frame, &controller.state))?;

        let timeout = POLL_INTERVAL.saturating_sub(last_refresh.elapsed());
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key) => match controller.handle_key(key) {
                    LoopControl::Continue => {}
                    LoopControl::Quit => return Ok(None),
                    LoopControl::Jump(pane_id) => return Ok(Some(pane_id)),
                },
                Event::Resize(_, _) => {}
                _ => {}
            }
        }

        if last_refresh.elapsed() >= POLL_INTERVAL {
            controller.refresh_all();
            last_refresh = Instant::now();
        }
    }
}

struct TerminalGuard {
    terminal: Terminal<CrosstermBackend<Stdout>>,
}

impl TerminalGuard {
    fn enter() -> Result<Self, Error> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        if let Err(err) = execute!(stdout, EnterAlternateScreen) {
            restore_terminal();
            return Err(Error::Io(err));
        }

        let backend = CrosstermBackend::new(stdout);
        let mut terminal = match Terminal::new(backend) {
            Ok(terminal) => terminal,
            Err(err) => {
                restore_terminal();
                return Err(Error::Io(err));
            }
        };

        if let Err(err) = terminal.clear() {
            restore_terminal();
            return Err(Error::Io(err));
        }

        Ok(Self { terminal })
    }

    fn terminal_mut(&mut self) -> &mut Terminal<CrosstermBackend<Stdout>> {
        &mut self.terminal
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

fn restore_terminal() {
    let _ = disable_raw_mode();
    let mut stdout = io::stdout();
    let _ = execute!(stdout, LeaveAlternateScreen, crossterm::cursor::Show);
}

fn install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        previous(info);
    }));
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    use crossterm::event::{KeyCode, KeyModifiers};
    use jeesh::agent::AgentKind;
    use jeesh::state::{AgentStatus, HookState};

    use super::*;
    use crate::tui::state::StatusNotice;

    static TEST_SEQ: AtomicU64 = AtomicU64::new(1);

    struct IsolatedTmux {
        socket: String,
        tmpdir: PathBuf,
    }

    impl IsolatedTmux {
        fn start() -> Self {
            let id = TEST_SEQ.fetch_add(1, Ordering::Relaxed);
            let pid = std::process::id();
            let socket = format!("jeesh-tui-test-{pid}-{id}");
            let tmpdir = std::env::temp_dir().join(format!("jtt-{pid}-{id}"));
            fs::create_dir_all(&tmpdir).unwrap();

            let tmux = Self { socket, tmpdir };
            tmux.run(&["new-session", "-d", "-s", "base", "sleep 300"]);
            tmux
        }

        fn command(&self) -> Command {
            let mut cmd = Command::new("tmux");
            cmd.env_remove("TMUX")
                .env_remove("TMUX_PANE")
                .env("TMUX_TMPDIR", &self.tmpdir)
                .args(["-L", &self.socket, "-f", "/dev/null"]);
            cmd
        }

        fn run(&self, args: &[&str]) -> String {
            let out = self.command().args(args).output().unwrap();
            assert!(
                out.status.success(),
                "tmux {args:?} failed: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).into_owned()
        }

        fn new_session(&self, name: &str, cmd: &str) -> String {
            self.run(&[
                "new-session",
                "-d",
                "-s",
                name,
                "-P",
                "-F",
                "#{pane_id}",
                cmd,
            ])
            .trim()
            .to_string()
        }

        fn new_session_in(&self, name: &str, dir: &Path, cmd: &str) -> String {
            let dir_str = dir.to_str().unwrap();
            self.run(&[
                "new-session",
                "-d",
                "-s",
                name,
                "-c",
                dir_str,
                "-P",
                "-F",
                "#{pane_id}",
                cmd,
            ])
            .trim()
            .to_string()
        }

        fn client(&self) -> TmuxClient {
            TmuxClient::for_socket(&self.socket, Some(self.tmpdir.clone()))
        }

        fn tmpdir(&self) -> &Path {
            &self.tmpdir
        }
    }

    impl Drop for IsolatedTmux {
        fn drop(&mut self) {
            let _ = self.command().arg("kill-server").output();
            let _ = fs::remove_dir_all(&self.tmpdir);
        }
    }

    fn wait_for_file_contains(path: &Path, needle: &str) -> String {
        for _ in 0..80 {
            if let Ok(content) = fs::read_to_string(path)
                && content.contains(needle)
            {
                return content;
            }
            thread::sleep(Duration::from_millis(25));
        }
        panic!(
            "timed out waiting for {} to contain {needle:?}",
            path.display()
        );
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    #[test]
    fn controller_discovers_captures_sends_prompts_and_dispatches_control_keys() {
        let tmux = IsolatedTmux::start();
        let prompt_log = tmux.tmpdir().join("prompt.log");
        let trap_log = tmux.tmpdir().join("trap.log");
        let prompt_script = tmux.tmpdir().join("fake_claude.sh");
        let trap_script = tmux.tmpdir().join("fake_agy.sh");

        // Fake `claude` pane: prints colored banner, then reads one line into prompt_log.
        fs::write(
            &prompt_script,
            format!(
                "printf '\\033[32mCLAUDE_READY\\033[0m\\n'\n\
                 IFS= read -r line\n\
                 printf '%s\\n' \"$line\" > '{}'\n\
                 sleep 300\n",
                prompt_log.display()
            ),
        )
        .unwrap();

        // Fake `agy` pane: prints banner and traps INT into trap_log.
        fs::write(
            &trap_script,
            format!(
                "trap 'printf INTERRUPTED > \"{}\"; exit 0' INT\n\
                 printf 'AGY_READY\\n'\n\
                 while :; do sleep 0.05; done\n",
                trap_log.display()
            ),
        )
        .unwrap();

        let claude_cmd = format!("bash -c 'exec -a claude bash {}'", prompt_script.display());
        let agy_cmd = format!("bash -c 'exec -a agy bash {}'", trap_script.display());

        let claude_pane = tmux.new_session("proj-a", &claude_cmd);
        let agy_pane = tmux.new_session("proj-b", &agy_cmd);

        let store = StateStore::new(tmux.tmpdir().join("runtime-state"));
        store
            .write(&HookState {
                pane: claude_pane.clone(),
                agent: Some(AgentKind::Claude),
                status: AgentStatus::Waiting,
                updated_at: 101,
                message: Some("Approve command?".to_string()),
                conversation_id: None,
                first_prompt: None,
            })
            .unwrap();
        store
            .write(&HookState {
                pane: agy_pane.clone(),
                agent: Some(AgentKind::Agy),
                status: AgentStatus::Idle,
                updated_at: 100,
                message: None,
                conversation_id: None,
                first_prompt: None,
            })
            .unwrap();

        // Wait until both fake panes have exec'd into `claude` and `agy` before the
        // controller's first poll, so initial selection doesn't race on startup order.
        let probe = tmux.client();
        let mut both_live = false;
        for _ in 0..80 {
            let panes = probe.list_agent_panes().unwrap();
            if panes.iter().any(|p| p.pane_id == claude_pane)
                && panes.iter().any(|p| p.pane_id == agy_pane)
            {
                both_live = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(both_live, "expected both fake agent panes to start");

        let mut controller = TuiController::new(
            tmux.client(),
            store,
            tmux.tmpdir().join("missing-claude-sessions"),
        );

        // Wait until the selected waiting claude pane prints its ANSI banner.
        let mut discovered = false;
        for _ in 0..80 {
            controller.refresh_all();
            if controller.state.agents().len() == 2
                && controller.state.preview().contains("CLAUDE_READY")
            {
                discovered = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(
            discovered,
            "expected both fake agents discovered with CLAUDE_READY preview; agents={:?}, preview={:?}",
            controller.state.agents(),
            controller.state.preview()
        );

        // Waiting claude pane should be selected first, with ANSI escape codes preserved.
        assert_eq!(
            controller.state.selected_agent().unwrap().pane_id,
            claude_pane
        );
        assert!(controller.state.preview().contains("\x1b[32mCLAUDE_READY"));

        // Send a prompt via TUI keystrokes (`i`, message, `Enter`).
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('i'))),
            LoopControl::Continue
        );
        for ch in "hello from tui".chars() {
            assert_eq!(
                controller.handle_key(key(KeyCode::Char(ch))),
                LoopControl::Continue
            );
        }
        assert_eq!(
            controller.handle_key(key(KeyCode::Enter)),
            LoopControl::Continue
        );
        assert!(
            matches!(
                controller.state.notice(),
                Some(StatusNotice::Info(msg)) if msg.starts_with("Sent prompt to proj-a:0")
            ),
            "unexpected prompt notice: {:?}",
            controller.state.notice()
        );
        let received = wait_for_file_contains(&prompt_log, "hello from tui");
        assert_eq!(received.trim(), "hello from tui");

        // Move selection to agy pane (`j`) and verify preview switches to AGY_READY.
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('j'))),
            LoopControl::Continue
        );
        assert_eq!(controller.state.selected_agent().unwrap().pane_id, agy_pane);
        for _ in 0..40 {
            if controller.state.preview().contains("AGY_READY") {
                break;
            }
            thread::sleep(Duration::from_millis(25));
            controller.refresh_preview();
        }
        assert!(controller.state.preview().contains("AGY_READY"));

        // Send Ctrl-X to interrupt agy pane via TUI key handling.
        assert_eq!(
            controller.handle_key(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::CONTROL)),
            LoopControl::Continue
        );
        let trapped = wait_for_file_contains(&trap_log, "INTERRUPTED");
        assert_eq!(trapped, "INTERRUPTED");

        // Pressing `o` requests Jump, pressing `q` requests Quit.
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('o'))),
            LoopControl::Jump(controller.state.selected_agent().unwrap().pane_id.clone())
        );
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('q'))),
            LoopControl::Quit
        );
    }

    #[test]
    fn controller_surfaces_tmux_errors_in_status_notice_without_crashing() {
        let tmux = IsolatedTmux::start();
        let pane = tmux.new_session(
            "ephemeral",
            "bash -c 'exec -a claude bash -c \"read dummy\"'",
        );
        let store = StateStore::new(tmux.tmpdir().join("runtime-state"));
        let mut controller = TuiController::new(
            tmux.client(),
            store,
            tmux.tmpdir().join("missing-claude-sessions"),
        );

        let mut discovered = false;
        for _ in 0..80 {
            controller.refresh_all();
            if controller
                .state
                .selected_agent()
                .is_some_and(|a| a.pane_id == pane)
            {
                discovered = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(discovered, "expected ephemeral fake claude pane to appear");

        // Kill the pane out from under the controller before sending an approval key.
        tmux.run(&["kill-pane", "-t", &pane]);
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('y'))),
            LoopControl::Continue
        );
        assert!(
            matches!(controller.state.notice(), Some(StatusNotice::Error(_))),
            "expected error notice after sending to killed pane, got {:?}",
            controller.state.notice()
        );
    }

    #[test]
    fn controller_spawn_modal_opens_spawns_and_selects_new_agent_window() {
        use crate::tui::state::InputMode;

        let tmux = IsolatedTmux::start();
        let work_dir = tmux.tmpdir().join("work-project");
        fs::create_dir_all(&work_dir).unwrap();
        let canonical_work = fs::canonicalize(&work_dir).unwrap();
        let caller_cwd = fs::canonicalize(std::env::current_dir().unwrap()).unwrap();
        assert_ne!(canonical_work, caller_cwd);
        tmux.new_session_in("work", &canonical_work, "sleep 300");

        let store = StateStore::new(tmux.tmpdir().join("runtime-state"));
        let mut controller = TuiController::new(
            tmux.client(),
            store,
            tmux.tmpdir().join("missing-claude-sessions"),
        );
        controller.spawn_cmd = Some(|agent| {
            format!(
                "bash -c 'exec -a {} bash -c \"read dummy\"'",
                agent.as_str()
            )
        });

        // Press `N` to open spawn picker with sessions ["base", "work"].
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('N'))),
            LoopControl::Continue
        );
        assert_eq!(controller.state.mode(), InputMode::Spawn);
        assert_eq!(controller.state.spawn_picker().unwrap().sessions.len(), 2);

        // Move down to `work`, switch agent to `agy`, confirm with `Enter`.
        controller.handle_key(key(KeyCode::Char('j')));
        controller.handle_key(key(KeyCode::Tab));
        assert_eq!(
            controller.handle_key(key(KeyCode::Enter)),
            LoopControl::Continue
        );
        assert_eq!(controller.state.mode(), InputMode::Normal);
        assert_eq!(
            controller.state.notice(),
            Some(&StatusNotice::Info("Spawned agy in work".to_string()))
        );

        let mut spawned_selected = false;
        for _ in 0..80 {
            controller.refresh_all();
            if controller.state.selected_agent().is_some_and(|a| {
                a.tmux_session == "work"
                    && a.agent == AgentKind::Agy
                    && fs::canonicalize(&a.cwd).ok().as_deref() == Some(canonical_work.as_path())
            }) {
                spawned_selected = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(
            spawned_selected,
            "expected spawned agy window in 'work' ({}) to be discovered and selected; agents={:?}",
            canonical_work.display(),
            controller.state.agents()
        );
    }

    #[test]
    fn controller_kills_selected_pane_with_confirmation_and_cleans_hook_state() {
        use crate::tui::state::InputMode;

        let tmux = IsolatedTmux::start();
        let pane = tmux.new_session(
            "closable",
            "bash -c 'exec -a claude bash -c \"read dummy\"'",
        );
        let store = StateStore::new(tmux.tmpdir().join("runtime-state"));
        store
            .write(&HookState {
                pane: pane.clone(),
                agent: Some(AgentKind::Claude),
                status: AgentStatus::Idle,
                updated_at: 200,
                message: None,
                conversation_id: None,
                first_prompt: None,
            })
            .unwrap();
        let state_file = store.path_for_pane(&pane).unwrap();
        assert!(state_file.exists());

        let mut controller = TuiController::new(
            tmux.client(),
            store,
            tmux.tmpdir().join("missing-claude-sessions"),
        );

        let mut discovered = false;
        for _ in 0..80 {
            controller.refresh_all();
            if controller
                .state
                .selected_agent()
                .is_some_and(|a| a.pane_id == pane)
            {
                discovered = true;
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
        assert!(discovered, "expected closable fake claude pane to appear");

        // Pressing `x` then `n` cancels without closing the pane or deleting hook state.
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('x'))),
            LoopControl::Continue
        );
        assert_eq!(controller.state.mode(), InputMode::ConfirmKill);
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('n'))),
            LoopControl::Continue
        );
        assert_eq!(controller.state.mode(), InputMode::Normal);
        assert!(state_file.exists());
        assert_eq!(controller.state.agents().len(), 1);

        // Pressing `x` then `y` closes the pane, removes its hook state, and refreshes.
        controller.handle_key(key(KeyCode::Char('x')));
        assert_eq!(
            controller.handle_key(key(KeyCode::Char('y'))),
            LoopControl::Continue
        );
        assert_eq!(controller.state.mode(), InputMode::Normal);
        assert!(
            matches!(
                controller.state.notice(),
                Some(StatusNotice::Info(msg)) if msg.starts_with("Closed closable:0")
            ),
            "unexpected close notice: {:?}",
            controller.state.notice()
        );
        assert!(
            !state_file.exists(),
            "expected hook state file to be removed"
        );
        assert!(controller.state.agents().is_empty());
    }
}
