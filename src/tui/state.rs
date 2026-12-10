use std::cmp::Reverse;
use std::collections::BTreeMap;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use jeesh::agent::AgentKind;
use jeesh::discovery::AgentInstance;
use jeesh::state::AgentStatus;
use jeesh::tmux::{ControlKey, SessionInfo};

/// Sidebar ordering mode for the popup TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortMode {
    /// Flat list ordered by most recent activity first, with session shown inline.
    #[default]
    Recent,
    /// Grouped by tmux session with session header rows.
    Project,
}

impl SortMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Recent => "recent",
            Self::Project => "project",
        }
    }

    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Recent => Self::Project,
            Self::Project => Self::Recent,
        }
    }
}

/// Active interaction mode for the popup TUI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Prompt,
    Spawn,
    ConfirmKill,
}

/// Overlay modal state for spawning a new agent window (`N`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpawnPickerState {
    pub sessions: Vec<SessionInfo>,
    pub selected_session: usize,
    pub agent: AgentKind,
}

/// Overlay modal state for confirming closing/killing an agent pane (`x`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmKillState {
    pub pane_id: String,
    pub agent: AgentKind,
    pub tmux_session: String,
    pub window_index: u32,
    pub display_name: String,
}

/// Non-fatal feedback or error banner shown in the footer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusNotice {
    Info(String),
    Error(String),
}

/// Flattened row representation for the session-grouped left agent list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListRow {
    SessionHeader {
        session: String,
        total: usize,
        ready: usize,
    },
    Agent(usize),
}

/// Whether an agent's status represents being ready for user input (`waiting` or `idle`).
#[must_use]
pub const fn is_ready_status(status: AgentStatus) -> bool {
    matches!(status, AgentStatus::Waiting | AgentStatus::Idle)
}

/// Side-effect requested by pure key handling, executed by the TUI runtime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppAction {
    None,
    SelectionChanged(String),
    SendPrompt { pane_id: String, text: String },
    SendControlKey { pane_id: String, key: ControlKey },
    JumpToPane { pane_id: String },
    OpenSpawnPicker,
    SpawnAgent { session: String, agent: AgentKind },
    KillPane { pane_id: String },
    Quit,
}

/// Number of visual lines moved per preview scroll step (`PgUp`/`PgDn`, `C-u`/`C-d`).
const PREVIEW_SCROLL_STEP: usize = 10;

/// Maximum number of submitted prompts retained in-session for Up/Down recall.
const MAX_PROMPT_HISTORY: usize = 100;

/// Terminal-independent state model for the `jeesh` popup TUI.
#[derive(Debug, Clone)]
pub struct AppState {
    agents: Vec<AgentInstance>,
    rows: Vec<ListRow>,
    sort_mode: SortMode,
    selected: Option<usize>,
    pending_select_pane: Option<String>,
    mode: InputMode,
    prompt_input: String,
    prompt_cursor: usize,
    prompt_history: Vec<String>,
    history_cursor: Option<usize>,
    history_draft: Option<String>,
    spawn_picker: Option<SpawnPickerState>,
    confirm_kill: Option<ConfirmKillState>,
    full_width_preview: bool,
    preview: String,
    preview_scroll_up: usize,
    notice: Option<StatusNotice>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            agents: Vec::new(),
            rows: Vec::new(),
            sort_mode: SortMode::default(),
            selected: None,
            pending_select_pane: None,
            mode: InputMode::Normal,
            prompt_input: String::new(),
            prompt_cursor: 0,
            prompt_history: Vec::new(),
            history_cursor: None,
            history_draft: None,
            spawn_picker: None,
            confirm_kill: None,
            full_width_preview: false,
            preview: String::new(),
            preview_scroll_up: 0,
            notice: None,
        }
    }

    #[cfg(test)]
    #[must_use]
    pub fn from_agents(agents: Vec<AgentInstance>) -> Self {
        let mut state = Self::new();
        state.apply_agents(agents);
        state
    }

    #[must_use]
    pub fn agents(&self) -> &[AgentInstance] {
        &self.agents
    }

    #[must_use]
    pub fn rows(&self) -> &[ListRow] {
        &self.rows
    }

    #[must_use]
    pub const fn sort_mode(&self) -> SortMode {
        self.sort_mode
    }

    /// Switch sidebar sort mode and re-order live agents without losing the selected pane.
    pub fn set_sort_mode(&mut self, mode: SortMode) {
        if self.sort_mode == mode {
            return;
        }
        self.sort_mode = mode;
        if self.agents.is_empty() {
            return;
        }
        let selected_pane = self.selected_agent().map(|a| a.pane_id.clone());
        let agents = std::mem::take(&mut self.agents);
        let (ordered, rows) = order_agents(agents, self.sort_mode);
        self.agents = ordered;
        self.rows = rows;
        if let Some(pane_id) = selected_pane {
            self.selected = self
                .agents
                .iter()
                .position(|a| a.pane_id == pane_id)
                .or(Some(0));
        }
    }

    /// Toggle between `recent` (flat) and `project` (session-grouped) sort modes.
    pub fn toggle_sort_mode(&mut self) {
        self.set_sort_mode(self.sort_mode.toggle());
    }

    #[cfg(test)]
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    #[must_use]
    pub fn selected_agent(&self) -> Option<&AgentInstance> {
        self.selected.and_then(|idx| self.agents.get(idx))
    }

    /// Index inside `rows()` matching the currently selected agent, if any.
    #[must_use]
    pub fn selected_row_index(&self) -> Option<usize> {
        let target = self.selected?;
        self.rows
            .iter()
            .position(|row| matches!(row, ListRow::Agent(idx) if *idx == target))
    }

    #[must_use]
    pub fn ready_count(&self) -> usize {
        self.agents
            .iter()
            .filter(|agent| is_ready_status(agent.status))
            .count()
    }

    #[must_use]
    pub const fn mode(&self) -> InputMode {
        self.mode
    }

    #[must_use]
    pub fn prompt_input(&self) -> &str {
        &self.prompt_input
    }

    #[cfg(test)]
    #[must_use]
    pub const fn prompt_cursor(&self) -> usize {
        self.prompt_cursor
    }

    /// Number of lines in the current prompt input (always at least 1).
    #[must_use]
    pub fn prompt_line_count(&self) -> usize {
        self.prompt_input.bytes().filter(|&b| b == b'\n').count() + 1
    }

    /// Zero-based `(line, col)` character coordinates of the prompt cursor.
    #[must_use]
    pub fn prompt_cursor_line_col(&self) -> (usize, usize) {
        let prefix = &self.prompt_input[..self.prompt_cursor];
        let line = prefix.bytes().filter(|&b| b == b'\n').count();
        let line_start = prefix.rfind('\n').map_or(0, |idx| idx + 1);
        let col = prefix[line_start..].chars().count();
        (line, col)
    }

    #[cfg(test)]
    #[must_use]
    pub fn prompt_history(&self) -> &[String] {
        &self.prompt_history
    }

    #[must_use]
    pub const fn full_width_preview(&self) -> bool {
        self.full_width_preview
    }

    #[must_use]
    pub fn preview(&self) -> &str {
        &self.preview
    }

    #[must_use]
    pub const fn preview_scroll_up(&self) -> usize {
        self.preview_scroll_up
    }

    #[must_use]
    pub fn notice(&self) -> Option<&StatusNotice> {
        self.notice.as_ref()
    }

    #[must_use]
    pub fn spawn_picker(&self) -> Option<&SpawnPickerState> {
        self.spawn_picker.as_ref()
    }

    #[must_use]
    pub fn confirm_kill(&self) -> Option<&ConfirmKillState> {
        self.confirm_kill.as_ref()
    }

    /// Open the spawn picker modal with discovered tmux sessions, pre-selecting
    /// the current agent's session and kind when available.
    pub fn open_spawn_picker(&mut self, sessions: Vec<SessionInfo>) {
        if sessions.is_empty() {
            self.set_info("No tmux sessions found");
            return;
        }

        let current_session = self.selected_agent().map(|a| a.tmux_session.as_str());
        let selected_session = current_session
            .and_then(|name| sessions.iter().position(|s| s.name == name))
            .unwrap_or(0);
        let agent = self.selected_agent().map_or(AgentKind::Claude, |a| a.agent);

        self.spawn_picker = Some(SpawnPickerState {
            sessions,
            selected_session,
            agent,
        });
        self.mode = InputMode::Spawn;
        self.clear_notice();
    }

    /// Select `pane_id` immediately if already discovered, or remember it so the
    /// next refresh selects it as soon as the spawned pane appears.
    pub fn select_pane_id(&mut self, pane_id: &str) -> bool {
        if let Some(idx) = self.agents.iter().position(|a| a.pane_id == pane_id) {
            self.pending_select_pane = None;
            if self.selected != Some(idx) {
                self.selected = Some(idx);
                self.clear_preview();
                return true;
            }
            return false;
        }
        self.pending_select_pane = Some(pane_id.to_string());
        false
    }

    pub fn set_preview(&mut self, output: String) {
        self.preview = output;
    }

    pub fn clear_preview(&mut self) {
        self.preview.clear();
        self.preview_scroll_up = 0;
    }

    pub fn set_info(&mut self, message: impl Into<String>) {
        self.notice = Some(StatusNotice::Info(message.into()));
    }

    pub fn set_error(&mut self, message: impl Into<String>) {
        self.notice = Some(StatusNotice::Error(message.into()));
    }

    pub fn clear_notice(&mut self) {
        self.notice = None;
    }

    /// Replace the live agent list with freshly discovered agents, grouping by
    /// tmux session with `waiting` surfaced at the top and preserving selection
    /// by `pane_id`.
    ///
    /// Returns `true` if the selected `pane_id` changed.
    pub fn apply_agents(&mut self, agents: Vec<AgentInstance>) -> bool {
        let prev_pane_id = self.selected_agent().map(|a| a.pane_id.clone());
        let prev_idx = self.selected;

        let (ordered, rows) = order_agents(agents, self.sort_mode);
        self.agents = ordered;
        self.rows = rows;

        self.selected = if self.agents.is_empty() {
            None
        } else if let Some(ref pending) = self.pending_select_pane
            && let Some(idx) = self.agents.iter().position(|a| &a.pane_id == pending)
        {
            self.pending_select_pane = None;
            Some(idx)
        } else if let Some(ref pane_id) = prev_pane_id {
            self.agents
                .iter()
                .position(|a| &a.pane_id == pane_id)
                .or_else(|| {
                    prev_idx
                        .map(|idx| idx.min(self.agents.len() - 1))
                        .or(Some(0))
                })
        } else {
            Some(0)
        };

        let new_pane_id = self.selected_agent().map(|a| a.pane_id.as_str());
        let changed = prev_pane_id.as_deref() != new_pane_id;
        if self.selected.is_none() {
            self.clear_preview();
            if self.mode == InputMode::Prompt {
                self.cancel_prompt();
            }
        } else if changed {
            self.clear_preview();
        }
        if let Some(ref confirm) = self.confirm_kill
            && !self.agents.iter().any(|a| a.pane_id == confirm.pane_id)
        {
            self.confirm_kill = None;
            if self.mode == InputMode::ConfirmKill {
                self.mode = InputMode::Normal;
            }
        }
        changed
    }

    /// Pure key-event reducer translating terminal keystrokes into state updates
    /// and runtime actions.
    pub fn handle_key_event(&mut self, key: KeyEvent) -> AppAction {
        if key.kind == KeyEventKind::Release {
            return AppAction::None;
        }

        match self.mode {
            InputMode::Normal => self.handle_normal_key(key),
            InputMode::Prompt => self.handle_prompt_key(key),
            InputMode::Spawn => self.handle_spawn_key(key),
            InputMode::ConfirmKill => self.handle_confirm_kill_key(key),
        }
    }

    fn handle_normal_key(&mut self, key: KeyEvent) -> AppAction {
        let is_repeat = key.kind == KeyEventKind::Repeat;
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);

        match key.code {
            KeyCode::Char('c') if ctrl && !is_repeat => AppAction::Quit,
            KeyCode::Char('x') if ctrl && !is_repeat => {
                self.dispatch_control_key(ControlKey::Interrupt)
            }
            KeyCode::Char('p') if ctrl => self.dispatch_control_key(ControlKey::Up),
            KeyCode::Char('n') if ctrl => self.dispatch_control_key(ControlKey::Down),
            KeyCode::Up if shift && !ctrl => self.dispatch_control_key(ControlKey::Up),
            KeyCode::Down if shift && !ctrl => self.dispatch_control_key(ControlKey::Down),
            KeyCode::Char('K') if !ctrl && !alt => self.dispatch_control_key(ControlKey::Up),
            KeyCode::Char('J') if !ctrl && !alt => self.dispatch_control_key(ControlKey::Down),
            KeyCode::PageUp => self.handle_preview_scroll_up(),
            KeyCode::Char('u') if ctrl => self.handle_preview_scroll_up(),
            KeyCode::PageDown => self.handle_preview_scroll_down(),
            KeyCode::Char('d') if ctrl => self.handle_preview_scroll_down(),
            KeyCode::Char('G') if !ctrl => self.handle_preview_scroll_bottom(),
            KeyCode::Char('q') | KeyCode::Esc if !ctrl && !is_repeat => AppAction::Quit,
            KeyCode::Char('s') if !ctrl && !is_repeat => {
                self.toggle_sort_mode();
                AppAction::None
            }
            KeyCode::Char('N') if !ctrl && !is_repeat => AppAction::OpenSpawnPicker,
            KeyCode::Char('x') if !ctrl && !is_repeat => {
                if let Some(agent) = self.selected_agent() {
                    self.confirm_kill = Some(ConfirmKillState {
                        pane_id: agent.pane_id.clone(),
                        agent: agent.agent,
                        tmux_session: agent.tmux_session.clone(),
                        window_index: agent.window_index,
                        display_name: agent.display_name().to_string(),
                    });
                    self.mode = InputMode::ConfirmKill;
                    self.clear_notice();
                } else {
                    self.set_info("No agent selected");
                }
                AppAction::None
            }
            KeyCode::Char('j') | KeyCode::Down if !ctrl => self.move_selection(1),
            KeyCode::Char('k') | KeyCode::Up if !ctrl => self.move_selection(-1),
            KeyCode::Char(']') if !ctrl => self.jump_ready(1),
            KeyCode::Char('[') if !ctrl => self.jump_ready(-1),
            KeyCode::Tab if !is_repeat => {
                self.full_width_preview = !self.full_width_preview;
                AppAction::None
            }
            KeyCode::Char('i') if !ctrl && !is_repeat => {
                if self.selected.is_some() {
                    self.mode = InputMode::Prompt;
                    self.clear_notice();
                } else {
                    self.set_info("No agent selected");
                }
                AppAction::None
            }
            KeyCode::Char(ch @ '1'..='9') if !ctrl && !alt && !is_repeat => {
                if let Some(choice) = ControlKey::from_digit(ch) {
                    self.dispatch_control_key(choice)
                } else {
                    AppAction::None
                }
            }
            KeyCode::Char('y') | KeyCode::Enter if !ctrl && !is_repeat => {
                self.dispatch_control_key(ControlKey::Accept)
            }
            KeyCode::Char('n') if !ctrl && !is_repeat => {
                self.dispatch_control_key(ControlKey::Reject)
            }
            KeyCode::Char('o') if !ctrl && !is_repeat => {
                if let Some(pane_id) = self.selected_pane_id() {
                    AppAction::JumpToPane { pane_id }
                } else {
                    self.set_info("No agent selected");
                    AppAction::None
                }
            }
            _ => AppAction::None,
        }
    }

    fn handle_spawn_key(&mut self, key: KeyEvent) -> AppAction {
        let is_repeat = key.kind == KeyEventKind::Repeat;
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        let Some(picker) = self.spawn_picker.as_mut() else {
            self.mode = InputMode::Normal;
            return AppAction::None;
        };

        match key.code {
            KeyCode::Esc | KeyCode::Char('q') if !ctrl && !is_repeat => {
                self.spawn_picker = None;
                self.mode = InputMode::Normal;
                AppAction::None
            }
            KeyCode::Char('c') if ctrl && !is_repeat => {
                self.spawn_picker = None;
                self.mode = InputMode::Normal;
                AppAction::None
            }
            KeyCode::Char('j') | KeyCode::Down if !ctrl => {
                if !picker.sessions.is_empty() {
                    picker.selected_session =
                        (picker.selected_session + 1).min(picker.sessions.len() - 1);
                }
                AppAction::None
            }
            KeyCode::Char('k') | KeyCode::Up if !ctrl => {
                picker.selected_session = picker.selected_session.saturating_sub(1);
                AppAction::None
            }
            KeyCode::Tab
            | KeyCode::Char('h')
            | KeyCode::Char('l')
            | KeyCode::Left
            | KeyCode::Right
                if !ctrl =>
            {
                picker.agent = match picker.agent {
                    AgentKind::Claude => AgentKind::Agy,
                    AgentKind::Agy => AgentKind::Claude,
                };
                AppAction::None
            }
            KeyCode::Enter if !is_repeat => {
                let session = picker
                    .sessions
                    .get(picker.selected_session)
                    .map(|s| s.name.clone());
                let agent = picker.agent;
                self.spawn_picker = None;
                self.mode = InputMode::Normal;
                match session {
                    Some(session) => AppAction::SpawnAgent { session, agent },
                    None => AppAction::None,
                }
            }
            _ => AppAction::None,
        }
    }

    fn handle_confirm_kill_key(&mut self, key: KeyEvent) -> AppAction {
        let is_repeat = key.kind == KeyEventKind::Repeat;
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);

        let Some(confirm) = self.confirm_kill.as_ref() else {
            self.mode = InputMode::Normal;
            return AppAction::None;
        };

        match key.code {
            KeyCode::Enter | KeyCode::Char('y' | 'Y') if !ctrl && !is_repeat => {
                let pane_id = confirm.pane_id.clone();
                self.confirm_kill = None;
                self.mode = InputMode::Normal;
                AppAction::KillPane { pane_id }
            }
            KeyCode::Esc | KeyCode::Char('n' | 'N' | 'q') if !ctrl && !is_repeat => {
                self.confirm_kill = None;
                self.mode = InputMode::Normal;
                AppAction::None
            }
            KeyCode::Char('c') if ctrl && !is_repeat => {
                self.confirm_kill = None;
                self.mode = InputMode::Normal;
                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn handle_prompt_key(&mut self, key: KeyEvent) -> AppAction {
        let is_repeat = key.kind == KeyEventKind::Repeat;
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);

        match key.code {
            KeyCode::Esc if !is_repeat => {
                self.cancel_prompt();
                AppAction::None
            }
            KeyCode::Char('c') if ctrl && !is_repeat => {
                self.cancel_prompt();
                AppAction::None
            }
            KeyCode::Enter if shift || alt => {
                self.insert_prompt_char('\n');
                AppAction::None
            }
            KeyCode::Char('j') if ctrl => {
                self.insert_prompt_char('\n');
                AppAction::None
            }
            KeyCode::Enter if !ctrl && !alt && !shift && !is_repeat => self.submit_prompt(),
            KeyCode::Backspace => {
                self.delete_char_before_cursor();
                AppAction::None
            }
            KeyCode::Delete => {
                self.delete_char_at_cursor();
                AppAction::None
            }
            KeyCode::Left => {
                self.move_cursor_left();
                AppAction::None
            }
            KeyCode::Right => {
                self.move_cursor_right();
                AppAction::None
            }
            KeyCode::Up if !ctrl => {
                if !self.move_cursor_up() {
                    self.recall_history_older();
                }
                AppAction::None
            }
            KeyCode::Down if !ctrl => {
                if !self.move_cursor_down() {
                    self.recall_history_newer();
                }
                AppAction::None
            }
            KeyCode::Char('p') if ctrl => {
                self.recall_history_older();
                AppAction::None
            }
            KeyCode::Char('n') if ctrl => {
                self.recall_history_newer();
                AppAction::None
            }
            KeyCode::Home => {
                self.move_cursor_line_start();
                AppAction::None
            }
            KeyCode::End => {
                self.move_cursor_line_end();
                AppAction::None
            }
            KeyCode::Char('a') if ctrl => {
                self.move_cursor_line_start();
                AppAction::None
            }
            KeyCode::Char('e') if ctrl => {
                self.move_cursor_line_end();
                AppAction::None
            }
            KeyCode::Char('u') if ctrl => {
                self.prompt_input.clear();
                self.prompt_cursor = 0;
                self.history_cursor = None;
                self.history_draft = None;
                AppAction::None
            }
            KeyCode::Char(ch) if !ctrl && !alt => {
                self.insert_prompt_char(ch);
                AppAction::None
            }
            _ => AppAction::None,
        }
    }

    fn selected_pane_id(&self) -> Option<String> {
        self.selected_agent().map(|a| a.pane_id.clone())
    }

    fn dispatch_control_key(&mut self, key: ControlKey) -> AppAction {
        if let Some(pane_id) = self.selected_pane_id() {
            AppAction::SendControlKey { pane_id, key }
        } else {
            self.set_info("No agent selected");
            AppAction::None
        }
    }

    fn selected_uses_alternate_screen(&self) -> bool {
        self.selected_agent()
            .is_some_and(|agent| agent.alternate_screen)
    }

    fn handle_preview_scroll_up(&mut self) -> AppAction {
        if self.selected_uses_alternate_screen() {
            return self.dispatch_control_key(ControlKey::PageUp);
        }
        self.scroll_preview_up(PREVIEW_SCROLL_STEP);
        AppAction::None
    }

    fn handle_preview_scroll_down(&mut self) -> AppAction {
        if self.selected_uses_alternate_screen() {
            return self.dispatch_control_key(ControlKey::PageDown);
        }
        self.scroll_preview_down(PREVIEW_SCROLL_STEP);
        AppAction::None
    }

    fn handle_preview_scroll_bottom(&mut self) -> AppAction {
        if self.selected_uses_alternate_screen() {
            return self.dispatch_control_key(ControlKey::ScrollBottom);
        }
        self.preview_scroll_up = 0;
        AppAction::None
    }

    fn scroll_preview_up(&mut self, lines: usize) {
        if self.selected.is_none() || self.preview.is_empty() {
            return;
        }
        let max_lines = self.preview.lines().count();
        self.preview_scroll_up = self.preview_scroll_up.saturating_add(lines).min(max_lines);
    }

    fn scroll_preview_down(&mut self, lines: usize) {
        self.preview_scroll_up = self.preview_scroll_up.saturating_sub(lines);
    }

    fn move_selection(&mut self, delta: isize) -> AppAction {
        if self.agents.is_empty() {
            return AppAction::None;
        }
        let current = self.selected.unwrap_or(0);
        let max_idx = self.agents.len() - 1;
        let next = if delta.is_negative() {
            current.saturating_sub(delta.unsigned_abs())
        } else {
            (current + delta as usize).min(max_idx)
        };
        self.select_index(next)
    }

    fn jump_ready(&mut self, direction: isize) -> AppAction {
        let ready_indices: Vec<usize> = self
            .agents
            .iter()
            .enumerate()
            .filter_map(|(idx, agent)| is_ready_status(agent.status).then_some(idx))
            .collect();

        if ready_indices.is_empty() {
            self.set_info("No ready agents");
            return AppAction::None;
        }

        let current = self.selected.unwrap_or(0);
        let target = if direction >= 0 {
            ready_indices
                .iter()
                .copied()
                .find(|&idx| idx > current)
                .unwrap_or(ready_indices[0])
        } else {
            ready_indices
                .iter()
                .copied()
                .rev()
                .find(|&idx| idx < current)
                .unwrap_or(*ready_indices.last().unwrap())
        };

        self.clear_notice();
        self.select_index(target)
    }

    fn select_index(&mut self, index: usize) -> AppAction {
        if self.selected == Some(index) {
            return AppAction::None;
        }
        self.selected = Some(index);
        self.clear_preview();
        self.clear_notice();
        AppAction::SelectionChanged(self.agents[index].pane_id.clone())
    }

    fn cancel_prompt(&mut self) {
        self.prompt_input.clear();
        self.prompt_cursor = 0;
        self.history_cursor = None;
        self.history_draft = None;
        self.mode = InputMode::Normal;
    }

    fn submit_prompt(&mut self) -> AppAction {
        let Some(pane_id) = self.selected_pane_id() else {
            self.cancel_prompt();
            self.set_info("No agent selected");
            return AppAction::None;
        };

        if self.prompt_input.trim().is_empty() {
            self.cancel_prompt();
            self.set_info("Prompt is empty");
            return AppAction::None;
        }

        let text = std::mem::take(&mut self.prompt_input);
        self.record_prompt_history(&text);
        self.prompt_cursor = 0;
        self.history_cursor = None;
        self.history_draft = None;
        self.mode = InputMode::Normal;
        self.clear_notice();
        AppAction::SendPrompt { pane_id, text }
    }

    fn record_prompt_history(&mut self, text: &str) {
        if self.prompt_history.last().is_some_and(|last| last == text) {
            return;
        }
        self.prompt_history.push(text.to_string());
        if self.prompt_history.len() > MAX_PROMPT_HISTORY {
            let excess = self.prompt_history.len() - MAX_PROMPT_HISTORY;
            self.prompt_history.drain(..excess);
        }
    }

    fn insert_prompt_char(&mut self, ch: char) {
        self.history_cursor = None;
        self.history_draft = None;
        self.prompt_input.insert(self.prompt_cursor, ch);
        self.prompt_cursor += ch.len_utf8();
    }

    fn move_cursor_line_start(&mut self) {
        self.prompt_cursor = self.prompt_input[..self.prompt_cursor]
            .rfind('\n')
            .map_or(0, |idx| idx + 1);
    }

    fn move_cursor_line_end(&mut self) {
        self.prompt_cursor = self.prompt_input[self.prompt_cursor..]
            .find('\n')
            .map_or(self.prompt_input.len(), |rel| self.prompt_cursor + rel);
    }

    fn move_cursor_up(&mut self) -> bool {
        let prefix = &self.prompt_input[..self.prompt_cursor];
        let Some(cur_line_start_nl) = prefix.rfind('\n') else {
            return false;
        };
        let col = prefix[cur_line_start_nl + 1..].chars().count();
        let prev_line_start = prefix[..cur_line_start_nl]
            .rfind('\n')
            .map_or(0, |idx| idx + 1);
        let prev_line = &self.prompt_input[prev_line_start..cur_line_start_nl];
        self.prompt_cursor = prev_line_start + byte_offset_for_char_col(prev_line, col);
        true
    }

    fn move_cursor_down(&mut self) -> bool {
        let Some(rel_nl) = self.prompt_input[self.prompt_cursor..].find('\n') else {
            return false;
        };
        let cur_line_start = self.prompt_input[..self.prompt_cursor]
            .rfind('\n')
            .map_or(0, |idx| idx + 1);
        let col = self.prompt_input[cur_line_start..self.prompt_cursor]
            .chars()
            .count();
        let next_line_start = self.prompt_cursor + rel_nl + 1;
        let next_line_end = self.prompt_input[next_line_start..]
            .find('\n')
            .map_or(self.prompt_input.len(), |rel| next_line_start + rel);
        let next_line = &self.prompt_input[next_line_start..next_line_end];
        self.prompt_cursor = next_line_start + byte_offset_for_char_col(next_line, col);
        true
    }

    fn recall_history_older(&mut self) {
        if self.prompt_history.is_empty() {
            return;
        }
        let next_idx = match self.history_cursor {
            None => {
                self.history_draft = Some(self.prompt_input.clone());
                self.prompt_history.len() - 1
            }
            Some(0) => 0,
            Some(idx) => idx - 1,
        };
        self.history_cursor = Some(next_idx);
        self.prompt_input = self.prompt_history[next_idx].clone();
        self.prompt_cursor = self.prompt_input.len();
    }

    fn recall_history_newer(&mut self) {
        let Some(idx) = self.history_cursor else {
            return;
        };
        if idx + 1 < self.prompt_history.len() {
            let next_idx = idx + 1;
            self.history_cursor = Some(next_idx);
            self.prompt_input = self.prompt_history[next_idx].clone();
        } else {
            self.history_cursor = None;
            self.prompt_input = self.history_draft.take().unwrap_or_default();
        }
        self.prompt_cursor = self.prompt_input.len();
    }

    fn move_cursor_left(&mut self) {
        if self.prompt_cursor == 0 {
            return;
        }
        if let Some((idx, _)) = self.prompt_input[..self.prompt_cursor]
            .char_indices()
            .last()
        {
            self.prompt_cursor = idx;
        }
    }

    fn move_cursor_right(&mut self) {
        if self.prompt_cursor >= self.prompt_input.len() {
            return;
        }
        if let Some(ch) = self.prompt_input[self.prompt_cursor..].chars().next() {
            self.prompt_cursor += ch.len_utf8();
        }
    }

    fn delete_char_before_cursor(&mut self) {
        if self.prompt_cursor == 0 {
            return;
        }
        self.history_cursor = None;
        self.history_draft = None;
        if let Some((idx, _)) = self.prompt_input[..self.prompt_cursor]
            .char_indices()
            .last()
        {
            self.prompt_input.remove(idx);
            self.prompt_cursor = idx;
        }
    }

    fn delete_char_at_cursor(&mut self) {
        if self.prompt_cursor < self.prompt_input.len() {
            self.history_cursor = None;
            self.history_draft = None;
            self.prompt_input.remove(self.prompt_cursor);
        }
    }
}

fn byte_offset_for_char_col(line: &str, col: usize) -> usize {
    line.char_indices()
        .nth(col)
        .map_or(line.len(), |(idx, _)| idx)
}

/// Order agents according to the active [`SortMode`].
#[must_use]
pub fn order_agents(
    agents: Vec<AgentInstance>,
    mode: SortMode,
) -> (Vec<AgentInstance>, Vec<ListRow>) {
    match mode {
        SortMode::Recent => order_agents_recent(agents),
        SortMode::Project => group_and_order_agents(agents),
    }
}

const fn recent_status_bucket(status: AgentStatus) -> u8 {
    match status {
        AgentStatus::Working => 0,
        AgentStatus::Waiting | AgentStatus::Idle | AgentStatus::Unknown => 1,
    }
}

/// Flat recent-first ordering pinning active `working` panes above ready/unknown
/// panes, ordered within each bucket by latest activity (`status_updated_at` /
/// `started_at` / tmux `window_activity`) descending with deterministic fallbacks.
#[must_use]
pub fn order_agents_recent(mut agents: Vec<AgentInstance>) -> (Vec<AgentInstance>, Vec<ListRow>) {
    agents.sort_by(|a, b| {
        recent_status_bucket(a.status)
            .cmp(&recent_status_bucket(b.status))
            .then_with(|| Reverse(a.last_activity_at()).cmp(&Reverse(b.last_activity_at())))
            .then_with(|| a.status.cmp(&b.status))
            .then_with(|| a.tmux_session.cmp(&b.tmux_session))
            .then_with(|| a.window_index.cmp(&b.window_index))
            .then_with(|| pane_numeric_id(&a.pane_id).cmp(&pane_numeric_id(&b.pane_id)))
            .then_with(|| a.pane_id.cmp(&b.pane_id))
    });

    let rows = (0..agents.len()).map(ListRow::Agent).collect();
    (agents, rows)
}

fn project_group_name(agent: &AgentInstance) -> &str {
    let project = agent.project.trim();
    if !project.is_empty() {
        project
    } else {
        &agent.tmux_session
    }
}

/// Group agents by `cwd`-derived project name, sorting groups with `waiting` agents first
/// (then best agent status, then project name), and ordering agents inside each
/// project by `waiting -> working -> idle -> unknown`, tmux session, window index, and pane ID.
#[must_use]
pub fn group_and_order_agents(agents: Vec<AgentInstance>) -> (Vec<AgentInstance>, Vec<ListRow>) {
    let mut by_project: BTreeMap<String, Vec<AgentInstance>> = BTreeMap::new();
    for agent in agents {
        by_project
            .entry(project_group_name(&agent).to_string())
            .or_default()
            .push(agent);
    }

    let mut groups: Vec<(String, Vec<AgentInstance>)> = by_project.into_iter().collect();
    for (_, group) in &mut groups {
        group.sort_by(|a, b| {
            a.status
                .cmp(&b.status)
                .then_with(|| a.tmux_session.cmp(&b.tmux_session))
                .then_with(|| a.window_index.cmp(&b.window_index))
                .then_with(|| pane_numeric_id(&a.pane_id).cmp(&pane_numeric_id(&b.pane_id)))
                .then_with(|| a.pane_id.cmp(&b.pane_id))
        });
    }

    groups.sort_by(|(name_a, group_a), (name_b, group_b)| {
        let best_a = group_a
            .first()
            .map_or(AgentStatus::Unknown, |agent| agent.status);
        let best_b = group_b
            .first()
            .map_or(AgentStatus::Unknown, |agent| agent.status);
        best_a.cmp(&best_b).then_with(|| name_a.cmp(name_b))
    });

    let total_agents: usize = groups.iter().map(|(_, g)| g.len()).sum();
    let mut ordered = Vec::with_capacity(total_agents);
    let mut rows = Vec::with_capacity(total_agents + groups.len());

    for (session, group) in groups {
        let ready = group.iter().filter(|a| is_ready_status(a.status)).count();
        let total = group.len();
        rows.push(ListRow::SessionHeader {
            session,
            total,
            ready,
        });
        for agent in group {
            let idx = ordered.len();
            ordered.push(agent);
            rows.push(ListRow::Agent(idx));
        }
    }

    (ordered, rows)
}

fn pane_numeric_id(pane_id: &str) -> u64 {
    pane_id
        .strip_prefix('%')
        .and_then(|digits| digits.parse::<u64>().ok())
        .unwrap_or(u64::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use jeesh::agent::AgentKind;

    fn make_agent(
        pane_id: &str,
        session: &str,
        window_index: u32,
        agent: AgentKind,
        status: AgentStatus,
    ) -> AgentInstance {
        AgentInstance {
            pane_id: pane_id.to_string(),
            agent,
            status,
            tmux_session: session.to_string(),
            window_index,
            window_name: format!("win-{window_index}"),
            command: agent.as_str().to_string(),
            cwd: format!("/home/ender/coding/{session}"),
            project: session.to_string(),
            title: format!("{session}-{pane_id}"),
            display_title: format!("{session}-{pane_id}"),
            pid: 1000,
            session_id: None,
            session_name: None,
            started_at: None,
            agent_role: None,
            status_updated_at: None,
            window_activity: None,
            alternate_screen: false,
            message: None,
        }
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn ctrl_key(ch: char) -> KeyEvent {
        KeyEvent::new(KeyCode::Char(ch), KeyModifiers::CONTROL)
    }

    #[test]
    fn defaults_to_recent_first_ordering_with_activity_fallbacks() {
        // Older hook timestamp must NOT be overridden by a newer tmux window_activity
        // (idle terminal redraws / cursor blinks update window_activity every second).
        let mut oldest = make_agent("%1", "alpha", 1, AgentKind::Claude, AgentStatus::Working);
        oldest.status_updated_at = Some(1_700_000_100);
        oldest.window_activity = Some(1_700_000_999);

        let mut started_ms = make_agent("%4", "gamma", 1, AgentKind::Claude, AgentStatus::Unknown);
        started_ms.started_at = Some(1_700_000_200_000);

        let mut window_only = make_agent("%2", "zeta", 2, AgentKind::Agy, AgentStatus::Idle);
        window_only.window_activity = Some(1_700_000_300);

        let mut newest_hook = make_agent("%3", "beta", 0, AgentKind::Claude, AgentStatus::Idle);
        newest_hook.status_updated_at = Some(1_700_000_500);
        newest_hook.window_activity = Some(1_700_000_250);

        let no_ts_working = make_agent("%5", "delta", 0, AgentKind::Agy, AgentStatus::Working);
        let no_ts_idle = make_agent("%6", "alpha", 0, AgentKind::Agy, AgentStatus::Idle);

        let state = AppState::from_agents(vec![
            no_ts_idle,
            oldest,
            window_only,
            no_ts_working,
            newest_hook,
            started_ms,
        ]);

        assert_eq!(state.sort_mode(), SortMode::Recent);
        let pane_order: Vec<&str> = state.agents().iter().map(|a| a.pane_id.as_str()).collect();
        // Working panes (%1 ts=100, %5 no ts) stay pinned above ready/unknown panes (%3, %2, %4, %6).
        assert_eq!(pane_order, vec!["%1", "%5", "%3", "%2", "%4", "%6"]);
        assert_eq!(
            state.rows(),
            &[
                ListRow::Agent(0),
                ListRow::Agent(1),
                ListRow::Agent(2),
                ListRow::Agent(3),
                ListRow::Agent(4),
                ListRow::Agent(5),
            ]
        );
        assert_eq!(state.selected_index(), Some(0));
        assert_eq!(state.selected_row_index(), Some(0));
    }

    #[test]
    fn recent_sort_pins_working_above_newer_idle_and_orders_recency_within_buckets() {
        let mut working_old = make_agent("%1", "alpha", 0, AgentKind::Claude, AgentStatus::Working);
        working_old.status_updated_at = Some(100);
        let mut working_new = make_agent("%2", "beta", 0, AgentKind::Agy, AgentStatus::Working);
        working_new.status_updated_at = Some(250);
        let mut idle_newest = make_agent("%3", "gamma", 0, AgentKind::Claude, AgentStatus::Idle);
        idle_newest.status_updated_at = Some(900);
        let mut waiting_newer =
            make_agent("%4", "delta", 0, AgentKind::Claude, AgentStatus::Waiting);
        waiting_newer.status_updated_at = Some(700);
        let mut unknown_mid = make_agent("%5", "eps", 0, AgentKind::Agy, AgentStatus::Unknown);
        unknown_mid.window_activity = Some(500);

        let state = AppState::from_agents(vec![
            idle_newest,
            working_old,
            unknown_mid,
            waiting_newer,
            working_new,
        ]);

        let pane_order: Vec<&str> = state.agents().iter().map(|a| a.pane_id.as_str()).collect();
        // Working bucket (%2 ts=250, %1 ts=100) precedes ready/unknown bucket (%3 ts=900, %4 ts=700, %5 ts=500).
        assert_eq!(pane_order, vec!["%2", "%1", "%3", "%4", "%5"]);
    }

    #[test]
    fn toggle_sort_mode_switches_between_recent_and_project_preserving_selection() {
        let mut a = make_agent("%1", "alpha", 0, AgentKind::Claude, AgentStatus::Waiting);
        a.status_updated_at = Some(500);
        let mut b = make_agent("%2", "zeta", 0, AgentKind::Agy, AgentStatus::Working);
        b.status_updated_at = Some(100);

        let mut state = AppState::from_agents(vec![b, a]);
        assert_eq!(state.sort_mode(), SortMode::Recent);
        // Working %2 is pinned first in Recent mode.
        assert_eq!(state.selected_agent().unwrap().pane_id, "%2");

        // Move selection to %1 (second in recent order).
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('j'))),
            AppAction::SelectionChanged("%1".to_string())
        );
        assert_eq!(state.selected_agent().unwrap().pane_id, "%1");

        // Toggle to Project mode with `s`: alpha (Waiting) moves to first group, selection stays on %1.
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('s'))),
            AppAction::None
        );
        assert_eq!(state.sort_mode(), SortMode::Project);
        assert_eq!(state.selected_agent().unwrap().pane_id, "%1");
        assert_eq!(state.selected_index(), Some(0));
        assert!(matches!(state.rows()[0], ListRow::SessionHeader { .. }));

        // Toggle back to Recent mode with `s`: %1 moves back to index 1, selection stays on %1.
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('s'))),
            AppAction::None
        );
        assert_eq!(state.sort_mode(), SortMode::Recent);
        assert_eq!(state.selected_agent().unwrap().pane_id, "%1");
        assert_eq!(state.selected_index(), Some(1));
    }

    #[test]
    fn groups_by_session_with_waiting_sessions_and_agents_first() {
        let agents = vec![
            make_agent("%1", "alpha", 1, AgentKind::Claude, AgentStatus::Idle),
            make_agent("%2", "zeta", 2, AgentKind::Agy, AgentStatus::Working),
            make_agent("%3", "zeta", 1, AgentKind::Claude, AgentStatus::Waiting),
            make_agent("%4", "beta", 0, AgentKind::Agy, AgentStatus::Working),
            make_agent("%5", "alpha", 0, AgentKind::Claude, AgentStatus::Unknown),
        ];

        let mut state = AppState::new();
        state.set_sort_mode(SortMode::Project);
        state.apply_agents(agents);
        let pane_order: Vec<&str> = state.agents().iter().map(|a| a.pane_id.as_str()).collect();
        // zeta has a Waiting agent so zeta comes first (Waiting %3 then Working %2),
        // then beta (Working %4), then alpha (Idle %1 then Unknown %5).
        assert_eq!(pane_order, vec!["%3", "%2", "%4", "%1", "%5"]);

        assert_eq!(
            state.rows(),
            &[
                ListRow::SessionHeader {
                    session: "zeta".to_string(),
                    total: 2,
                    ready: 1,
                },
                ListRow::Agent(0),
                ListRow::Agent(1),
                ListRow::SessionHeader {
                    session: "beta".to_string(),
                    total: 1,
                    ready: 0,
                },
                ListRow::Agent(2),
                ListRow::SessionHeader {
                    session: "alpha".to_string(),
                    total: 2,
                    ready: 1,
                },
                ListRow::Agent(3),
                ListRow::Agent(4),
            ]
        );
        assert_eq!(state.selected_index(), Some(0));
        assert_eq!(state.selected_row_index(), Some(1));
        assert_eq!(state.ready_count(), 2);
    }

    #[test]
    fn project_sort_groups_by_cwd_project_instead_of_tmux_session() {
        let mut a1 = make_agent("%1", "main", 1, AgentKind::Claude, AgentStatus::Idle);
        a1.project = "dotfiles".to_string();
        let mut a2 = make_agent("%2", "main", 2, AgentKind::Agy, AgentStatus::Working);
        a2.project = "jeesh".to_string();
        let mut a3 = make_agent("%3", "other", 0, AgentKind::Claude, AgentStatus::Idle);
        a3.project = "jeesh".to_string();

        let mut state = AppState::new();
        state.set_sort_mode(SortMode::Project);
        state.apply_agents(vec![a1, a2, a3]);

        assert_eq!(
            state.rows(),
            &[
                ListRow::SessionHeader {
                    session: "jeesh".to_string(),
                    total: 2,
                    ready: 1,
                },
                ListRow::Agent(0),
                ListRow::Agent(1),
                ListRow::SessionHeader {
                    session: "dotfiles".to_string(),
                    total: 1,
                    ready: 1,
                },
                ListRow::Agent(2),
            ]
        );
    }

    #[test]
    fn preserves_selected_pane_across_reordering_and_clamps_on_exit() {
        let mut state = AppState::from_agents(vec![
            make_agent("%10", "alpha", 0, AgentKind::Claude, AgentStatus::Working),
            make_agent("%20", "beta", 0, AgentKind::Agy, AgentStatus::Idle),
        ]);

        // Move selection to %20.
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('j'))),
            AppAction::SelectionChanged("%20".to_string())
        );
        assert_eq!(state.selected_agent().unwrap().pane_id, "%20");

        // %20 starts Working with a newer timestamp and jumps to index 0; selection must follow %20.
        let mut a10 = make_agent("%10", "alpha", 0, AgentKind::Claude, AgentStatus::Working);
        a10.status_updated_at = Some(100);
        let mut a20 = make_agent("%20", "beta", 0, AgentKind::Agy, AgentStatus::Working);
        a20.status_updated_at = Some(200);
        let changed = state.apply_agents(vec![a10, a20]);
        assert!(!changed);
        assert_eq!(state.selected_index(), Some(0));
        assert_eq!(state.selected_agent().unwrap().pane_id, "%20");

        // %20 exits; selection clamps cleanly to remaining %10 and reports change.
        let changed = state.apply_agents(vec![make_agent(
            "%10",
            "alpha",
            0,
            AgentKind::Claude,
            AgentStatus::Working,
        )]);
        assert!(changed);
        assert_eq!(state.selected_index(), Some(0));
        assert_eq!(state.selected_agent().unwrap().pane_id, "%10");

        // All panes exit; selection clears.
        let changed = state.apply_agents(Vec::new());
        assert!(changed);
        assert_eq!(state.selected_index(), None);
    }

    #[test]
    fn navigation_and_ready_jump_wrap_around() {
        let mut a1 = make_agent("%1", "a", 0, AgentKind::Claude, AgentStatus::Waiting);
        a1.status_updated_at = Some(400);
        let mut a2 = make_agent("%2", "a", 1, AgentKind::Claude, AgentStatus::Working);
        a2.status_updated_at = Some(300);
        let mut a3 = make_agent("%3", "b", 0, AgentKind::Agy, AgentStatus::Idle);
        a3.status_updated_at = Some(200);
        let mut a4 = make_agent("%4", "c", 0, AgentKind::Agy, AgentStatus::Unknown);
        a4.status_updated_at = Some(100);

        let mut state = AppState::from_agents(vec![a1, a2, a3, a4]);
        // Order: %2 (Working), %1 (Waiting -> ready), %3 (Idle -> ready), %4 (Unknown)

        assert_eq!(state.selected_agent().unwrap().pane_id, "%2");
        // Clamp at top
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('k'))),
            AppAction::None
        );

        // Next ready from %2 -> %1
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char(']'))),
            AppAction::SelectionChanged("%1".to_string())
        );
        // Next ready from %1 -> %3
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char(']'))),
            AppAction::SelectionChanged("%3".to_string())
        );
        // Next ready wraps %3 -> %1
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char(']'))),
            AppAction::SelectionChanged("%1".to_string())
        );
        // Prev ready wraps %1 -> %3
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('['))),
            AppAction::SelectionChanged("%3".to_string())
        );

        // Down moves to %4, then clamps
        assert_eq!(
            state.handle_key_event(key(KeyCode::Down)),
            AppAction::SelectionChanged("%4".to_string())
        );
        assert_eq!(state.handle_key_event(key(KeyCode::Down)), AppAction::None);
        // Up moves back to %3
        assert_eq!(
            state.handle_key_event(key(KeyCode::Up)),
            AppAction::SelectionChanged("%3".to_string())
        );
    }

    #[test]
    fn ready_jump_sets_notice_when_none_ready() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%1",
            "a",
            0,
            AgentKind::Claude,
            AgentStatus::Working,
        )]);
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char(']'))),
            AppAction::None
        );
        assert_eq!(
            state.notice(),
            Some(&StatusNotice::Info("No ready agents".to_string()))
        );
    }

    #[test]
    fn normal_mode_dispatches_approval_control_jump_tab_and_quit() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%42",
            "jeesh",
            1,
            AgentKind::Claude,
            AgentStatus::Waiting,
        )]);

        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('y'))),
            AppAction::SendControlKey {
                pane_id: "%42".to_string(),
                key: ControlKey::Accept,
            }
        );
        assert_eq!(
            state.handle_key_event(key(KeyCode::Enter)),
            AppAction::SendControlKey {
                pane_id: "%42".to_string(),
                key: ControlKey::Accept,
            }
        );
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('n'))),
            AppAction::SendControlKey {
                pane_id: "%42".to_string(),
                key: ControlKey::Reject,
            }
        );
        assert_eq!(
            state.handle_key_event(ctrl_key('x')),
            AppAction::SendControlKey {
                pane_id: "%42".to_string(),
                key: ControlKey::Interrupt,
            }
        );
        assert_eq!(state.handle_key_event(ctrl_key('c')), AppAction::Quit);
        assert_eq!(state.handle_key_event(key(KeyCode::Esc)), AppAction::Quit);
        assert!(!state.full_width_preview());
        assert_eq!(state.handle_key_event(key(KeyCode::Tab)), AppAction::None);
        assert!(state.full_width_preview());
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('o'))),
            AppAction::JumpToPane {
                pane_id: "%42".to_string(),
            }
        );
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('q'))),
            AppAction::Quit
        );

        // Release events are ignored.
        let mut release = key(KeyCode::Char('q'));
        release.kind = KeyEventKind::Release;
        assert_eq!(state.handle_key_event(release), AppAction::None);
    }

    #[test]
    fn normal_mode_dispatches_multi_option_approval_and_menu_navigation_keys() {
        let mut state = AppState::from_agents(vec![
            make_agent("%10", "jeesh", 1, AgentKind::Claude, AgentStatus::Waiting),
            make_agent("%20", "jeesh", 2, AgentKind::Agy, AgentStatus::Waiting),
        ]);
        let initial_pane = state.selected_agent().unwrap().pane_id.clone();

        // Numbered choices 1..=9 dispatch to the selected pane without moving sidebar selection.
        for digit in 1u8..=9 {
            let ch = char::from(b'0' + digit);
            assert_eq!(
                state.handle_key_event(key(KeyCode::Char(ch))),
                AppAction::SendControlKey {
                    pane_id: initial_pane.clone(),
                    key: ControlKey::Choice(digit),
                }
            );
            assert_eq!(state.selected_agent().unwrap().pane_id, initial_pane);
        }

        // Repeat and modified digits are ignored to avoid accidental double-picks.
        let mut repeat_digit = key(KeyCode::Char('1'));
        repeat_digit.kind = KeyEventKind::Repeat;
        assert_eq!(state.handle_key_event(repeat_digit), AppAction::None);
        assert_eq!(state.handle_key_event(ctrl_key('1')), AppAction::None);
        assert_eq!(
            state.handle_key_event(KeyEvent::new(KeyCode::Char('1'), KeyModifiers::ALT)),
            AppAction::None
        );

        // Menu navigation keys send Up/Down to the pane without changing sidebar selection.
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('J'))),
            AppAction::SendControlKey {
                pane_id: initial_pane.clone(),
                key: ControlKey::Down,
            }
        );
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('K'))),
            AppAction::SendControlKey {
                pane_id: initial_pane.clone(),
                key: ControlKey::Up,
            }
        );
        assert_eq!(
            state.handle_key_event(ctrl_key('n')),
            AppAction::SendControlKey {
                pane_id: initial_pane.clone(),
                key: ControlKey::Down,
            }
        );
        assert_eq!(
            state.handle_key_event(ctrl_key('p')),
            AppAction::SendControlKey {
                pane_id: initial_pane.clone(),
                key: ControlKey::Up,
            }
        );
        assert_eq!(
            state.handle_key_event(KeyEvent::new(KeyCode::Down, KeyModifiers::SHIFT)),
            AppAction::SendControlKey {
                pane_id: initial_pane.clone(),
                key: ControlKey::Down,
            }
        );
        assert_eq!(
            state.handle_key_event(KeyEvent::new(KeyCode::Up, KeyModifiers::SHIFT)),
            AppAction::SendControlKey {
                pane_id: initial_pane.clone(),
                key: ControlKey::Up,
            }
        );
        assert_eq!(state.selected_agent().unwrap().pane_id, initial_pane);

        // Plain j/k and unmodified arrows still navigate the agent sidebar.
        assert!(matches!(
            state.handle_key_event(key(KeyCode::Char('j'))),
            AppAction::SelectionChanged(_)
        ));
        assert_ne!(state.selected_agent().unwrap().pane_id, initial_pane);
        assert!(matches!(
            state.handle_key_event(key(KeyCode::Up)),
            AppAction::SelectionChanged(_)
        ));
        assert_eq!(state.selected_agent().unwrap().pane_id, initial_pane);
        assert!(matches!(
            state.handle_key_event(key(KeyCode::Down)),
            AppAction::SelectionChanged(_)
        ));
        assert_ne!(state.selected_agent().unwrap().pane_id, initial_pane);
        assert!(matches!(
            state.handle_key_event(key(KeyCode::Char('k'))),
            AppAction::SelectionChanged(_)
        ));
        assert_eq!(state.selected_agent().unwrap().pane_id, initial_pane);

        // Empty state reports a friendly notice instead of dispatching.
        let mut empty = AppState::new();
        assert_eq!(
            empty.handle_key_event(key(KeyCode::Char('2'))),
            AppAction::None
        );
        assert_eq!(
            empty.notice(),
            Some(&StatusNotice::Info("No agent selected".to_string()))
        );
    }

    #[test]
    fn prompt_mode_supports_utf8_editing_submission_and_cancel() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%9",
            "jeesh",
            0,
            AgentKind::Agy,
            AgentStatus::Idle,
        )]);

        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('i'))),
            AppAction::None
        );
        assert_eq!(state.mode(), InputMode::Prompt);

        for ch in ['h', 'i', ' ', '✓', '!'] {
            assert_eq!(
                state.handle_key_event(key(KeyCode::Char(ch))),
                AppAction::None
            );
        }
        assert_eq!(state.prompt_input(), "hi ✓!");
        assert_eq!(state.prompt_cursor_line_col(), (0, 5));

        // Move left twice, insert '?', backspace once
        state.handle_key_event(key(KeyCode::Left));
        state.handle_key_event(key(KeyCode::Left));
        state.handle_key_event(key(KeyCode::Char('?')));
        assert_eq!(state.prompt_input(), "hi ?✓!");
        state.handle_key_event(key(KeyCode::Backspace));
        assert_eq!(state.prompt_input(), "hi ✓!");

        // Submit sends prompt and returns to Normal mode
        assert_eq!(
            state.handle_key_event(key(KeyCode::Enter)),
            AppAction::SendPrompt {
                pane_id: "%9".to_string(),
                text: "hi ✓!".to_string(),
            }
        );
        assert_eq!(state.mode(), InputMode::Normal);
        assert_eq!(state.prompt_input(), "");
        assert_eq!(state.prompt_cursor(), 0);

        // Enter prompt mode again, type, and cancel with Esc
        state.handle_key_event(key(KeyCode::Char('i')));
        state.handle_key_event(key(KeyCode::Char('x')));
        assert_eq!(state.handle_key_event(key(KeyCode::Esc)), AppAction::None);
        assert_eq!(state.mode(), InputMode::Normal);
        assert_eq!(state.prompt_input(), "");

        // Submitting blank prompt does not send
        state.handle_key_event(key(KeyCode::Char('i')));
        state.handle_key_event(key(KeyCode::Char(' ')));
        assert_eq!(state.handle_key_event(key(KeyCode::Enter)), AppAction::None);
        assert_eq!(state.mode(), InputMode::Normal);
        assert_eq!(
            state.notice(),
            Some(&StatusNotice::Info("Prompt is empty".to_string()))
        );
    }

    #[test]
    fn prompt_mode_supports_multiline_editing_and_cursor_movement() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%9",
            "jeesh",
            0,
            AgentKind::Claude,
            AgentStatus::Idle,
        )]);

        state.handle_key_event(key(KeyCode::Char('i')));
        for ch in "first ✓".chars() {
            state.handle_key_event(key(KeyCode::Char(ch)));
        }
        // Shift+Enter inserts a newline without submitting.
        assert_eq!(
            state.handle_key_event(KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT)),
            AppAction::None
        );
        for ch in "hi".chars() {
            state.handle_key_event(key(KeyCode::Char(ch)));
        }
        // Ctrl+j and Alt+Enter also insert newlines.
        assert_eq!(state.handle_key_event(ctrl_key('j')), AppAction::None);
        for ch in "third line".chars() {
            state.handle_key_event(key(KeyCode::Char(ch)));
        }
        assert_eq!(state.prompt_input(), "first ✓\nhi\nthird line");
        assert_eq!(state.prompt_line_count(), 3);
        assert_eq!(state.prompt_cursor_line_col(), (2, 10));

        // Up moves from col 10 on line 2 to clamped col 2 on shorter line 1 ("hi").
        state.handle_key_event(key(KeyCode::Up));
        assert_eq!(state.prompt_cursor_line_col(), (1, 2));

        // Up again moves to col 2 on line 0 ("first ✓").
        state.handle_key_event(key(KeyCode::Up));
        assert_eq!(state.prompt_cursor_line_col(), (0, 2));

        // Home/End and Ctrl+a/Ctrl+e operate within the current line.
        state.handle_key_event(key(KeyCode::End));
        assert_eq!(state.prompt_cursor_line_col(), (0, 7));
        state.handle_key_event(ctrl_key('a'));
        assert_eq!(state.prompt_cursor_line_col(), (0, 0));
        state.handle_key_event(ctrl_key('e'));
        assert_eq!(state.prompt_cursor_line_col(), (0, 7));

        // Down moves to line 1 (clamped to col 2), then line 2 (col 2).
        state.handle_key_event(key(KeyCode::Down));
        assert_eq!(state.prompt_cursor_line_col(), (1, 2));
        state.handle_key_event(key(KeyCode::Down));
        assert_eq!(state.prompt_cursor_line_col(), (2, 2));

        // Inserting at line 2, col 2 edits in place and Enter submits full multiline text.
        state.handle_key_event(key(KeyCode::Char('!')));
        assert_eq!(
            state.handle_key_event(key(KeyCode::Enter)),
            AppAction::SendPrompt {
                pane_id: "%9".to_string(),
                text: "first ✓\nhi\nth!ird line".to_string(),
            }
        );
        assert_eq!(state.mode(), InputMode::Normal);
        assert_eq!(state.prompt_input(), "");
        assert_eq!(state.prompt_line_count(), 1);
    }

    #[test]
    fn prompt_mode_recalls_history_and_preserves_unsent_draft() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%9",
            "jeesh",
            0,
            AgentKind::Agy,
            AgentStatus::Idle,
        )]);

        let send_text = |state: &mut AppState, text: &str| {
            state.handle_key_event(key(KeyCode::Char('i')));
            for ch in text.chars() {
                if ch == '\n' {
                    state.handle_key_event(KeyEvent::new(KeyCode::Enter, KeyModifiers::ALT));
                } else {
                    state.handle_key_event(key(KeyCode::Char(ch)));
                }
            }
            state.handle_key_event(key(KeyCode::Enter))
        };

        assert!(matches!(
            send_text(&mut state, "first prompt"),
            AppAction::SendPrompt { .. }
        ));
        // Duplicate consecutive prompt should not create a duplicate history entry.
        assert!(matches!(
            send_text(&mut state, "first prompt"),
            AppAction::SendPrompt { .. }
        ));
        assert!(matches!(
            send_text(&mut state, "second\nmultiline"),
            AppAction::SendPrompt { .. }
        ));
        assert_eq!(
            state.prompt_history(),
            &["first prompt".to_string(), "second\nmultiline".to_string()]
        );

        // Start typing an unsent draft, then recall older prompts via Up/Down.
        state.handle_key_event(key(KeyCode::Char('i')));
        for ch in "work in progress".chars() {
            state.handle_key_event(key(KeyCode::Char(ch)));
        }

        // Up on line 0 recalls newest history entry.
        state.handle_key_event(key(KeyCode::Up));
        assert_eq!(state.prompt_input(), "second\nmultiline");
        assert_eq!(state.prompt_cursor_line_col(), (1, 9));

        // First Up moves from line 1 to line 0 within the recalled multiline prompt.
        state.handle_key_event(key(KeyCode::Up));
        assert_eq!(state.prompt_cursor_line_col(), (0, 6));
        assert_eq!(state.prompt_input(), "second\nmultiline");

        // Second Up (now on line 0) recalls the older entry.
        state.handle_key_event(key(KeyCode::Up));
        assert_eq!(state.prompt_input(), "first prompt");

        // Up at oldest entry stays at oldest.
        state.handle_key_event(key(KeyCode::Up));
        assert_eq!(state.prompt_input(), "first prompt");

        // Down steps forward to newest entry, then Ctrl+n restores the unsent draft.
        state.handle_key_event(key(KeyCode::Down));
        assert_eq!(state.prompt_input(), "second\nmultiline");
        state.handle_key_event(ctrl_key('n'));
        assert_eq!(state.prompt_input(), "work in progress");

        // Editing a recalled entry detaches from history so Down doesn't clobber edits.
        state.handle_key_event(ctrl_key('p'));
        assert_eq!(state.prompt_input(), "second\nmultiline");
        state.handle_key_event(key(KeyCode::Char('!')));
        assert_eq!(state.prompt_input(), "second\nmultiline!");
        state.handle_key_event(key(KeyCode::Down));
        assert_eq!(state.prompt_input(), "second\nmultiline!");

        // Cancelling with Esc clears input but keeps session history intact.
        state.handle_key_event(key(KeyCode::Esc));
        assert_eq!(state.prompt_input(), "");
        assert_eq!(state.prompt_history().len(), 2);
    }

    #[test]
    fn empty_state_handles_ctrl_c_as_quit_and_rejects_actions_gracefully() {
        let mut state = AppState::new();
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('i'))),
            AppAction::None
        );
        assert_eq!(state.mode(), InputMode::Normal);
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('y'))),
            AppAction::None
        );
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('o'))),
            AppAction::None
        );
        assert_eq!(state.handle_key_event(ctrl_key('c')), AppAction::Quit);
        assert_eq!(state.handle_key_event(key(KeyCode::Esc)), AppAction::Quit);
    }

    #[test]
    fn spawn_picker_preselects_session_toggles_agent_submits_and_cancels() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%5",
            "jeesh",
            0,
            AgentKind::Agy,
            AgentStatus::Idle,
        )]);

        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('N'))),
            AppAction::OpenSpawnPicker
        );

        // Empty session list surfaces notice instead of opening modal.
        state.open_spawn_picker(Vec::new());
        assert_eq!(state.mode(), InputMode::Normal);
        assert_eq!(
            state.notice(),
            Some(&StatusNotice::Info("No tmux sessions found".to_string()))
        );

        let sessions = vec![
            SessionInfo {
                name: "dotfiles".to_string(),
                path: "/home/ender/dotfiles".to_string(),
            },
            SessionInfo {
                name: "jeesh".to_string(),
                path: "/home/ender/coding/jeesh".to_string(),
            },
            SessionInfo {
                name: "keyboard".to_string(),
                path: "/home/ender/coding/keyboard".to_string(),
            },
        ];
        state.open_spawn_picker(sessions.clone());
        assert_eq!(state.mode(), InputMode::Spawn);
        assert_eq!(state.spawn_picker().unwrap().selected_session, 1);
        assert_eq!(state.spawn_picker().unwrap().agent, AgentKind::Agy);

        // Toggle agent to Claude and move down to `keyboard`.
        state.handle_key_event(key(KeyCode::Tab));
        state.handle_key_event(key(KeyCode::Char('j')));
        assert_eq!(state.spawn_picker().unwrap().agent, AgentKind::Claude);
        assert_eq!(state.spawn_picker().unwrap().selected_session, 2);

        // Confirm emits SpawnAgent and closes modal.
        assert_eq!(
            state.handle_key_event(key(KeyCode::Enter)),
            AppAction::SpawnAgent {
                session: "keyboard".to_string(),
                agent: AgentKind::Claude,
            }
        );
        assert_eq!(state.mode(), InputMode::Normal);
        assert!(state.spawn_picker().is_none());

        // Pending pane selection picks up newly spawned pane on next refresh.
        assert!(!state.select_pane_id("%99"));
        let changed = state.apply_agents(vec![
            make_agent("%5", "jeesh", 0, AgentKind::Agy, AgentStatus::Idle),
            make_agent(
                "%99",
                "keyboard",
                1,
                AgentKind::Claude,
                AgentStatus::Unknown,
            ),
        ]);
        assert!(changed);
        assert_eq!(state.selected_agent().unwrap().pane_id, "%99");

        // Re-open and cancel with Esc.
        state.open_spawn_picker(sessions);
        assert_eq!(state.handle_key_event(key(KeyCode::Esc)), AppAction::None);
        assert_eq!(state.mode(), InputMode::Normal);
        assert!(state.spawn_picker().is_none());
    }

    #[test]
    fn preview_scroll_keys_adjust_offset_snap_to_live_and_reset_on_pane_switch() {
        let mut state = AppState::from_agents(vec![
            make_agent("%1", "a", 0, AgentKind::Claude, AgentStatus::Working),
            make_agent("%2", "b", 0, AgentKind::Agy, AgentStatus::Idle),
        ]);
        let preview = (1..=40)
            .map(|i| format!("line-{i:02}"))
            .collect::<Vec<_>>()
            .join("\n");
        state.set_preview(preview);

        assert_eq!(state.preview_scroll_up(), 0);
        assert_eq!(state.handle_key_event(ctrl_key('u')), AppAction::None);
        assert_eq!(state.preview_scroll_up(), 10);
        assert_eq!(
            state.handle_key_event(key(KeyCode::PageUp)),
            AppAction::None
        );
        assert_eq!(state.preview_scroll_up(), 20);
        assert_eq!(state.handle_key_event(ctrl_key('d')), AppAction::None);
        assert_eq!(state.preview_scroll_up(), 10);
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('G'))),
            AppAction::None
        );
        assert_eq!(state.preview_scroll_up(), 0);

        // Switching panes resets scroll offset to live bottom.
        state.handle_key_event(key(KeyCode::PageUp));
        assert_eq!(state.preview_scroll_up(), 10);
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('j'))),
            AppAction::SelectionChanged("%2".to_string())
        );
        assert_eq!(state.preview_scroll_up(), 0);
    }

    #[test]
    fn alternate_screen_panes_forward_scroll_keys_to_tmux() {
        let mut claude = make_agent("%34", "app", 0, AgentKind::Claude, AgentStatus::Idle);
        claude.alternate_screen = true;
        let agy = make_agent("%11", "app", 1, AgentKind::Agy, AgentStatus::Idle);
        let mut state = AppState::from_agents(vec![claude, agy]);

        assert_eq!(
            state.handle_key_event(ctrl_key('u')),
            AppAction::SendControlKey {
                pane_id: "%34".to_string(),
                key: ControlKey::PageUp,
            }
        );
        assert_eq!(
            state.handle_key_event(key(KeyCode::PageUp)),
            AppAction::SendControlKey {
                pane_id: "%34".to_string(),
                key: ControlKey::PageUp,
            }
        );
        assert_eq!(
            state.handle_key_event(ctrl_key('d')),
            AppAction::SendControlKey {
                pane_id: "%34".to_string(),
                key: ControlKey::PageDown,
            }
        );
        assert_eq!(
            state.handle_key_event(key(KeyCode::PageDown)),
            AppAction::SendControlKey {
                pane_id: "%34".to_string(),
                key: ControlKey::PageDown,
            }
        );
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('G'))),
            AppAction::SendControlKey {
                pane_id: "%34".to_string(),
                key: ControlKey::ScrollBottom,
            }
        );
        // Local scroll offset stays 0 for alternate-screen panes.
        assert_eq!(state.preview_scroll_up(), 0);
    }

    #[test]
    fn confirm_kill_modal_handles_cancel_confirm_empty_and_disappeared_pane() {
        let mut empty = AppState::new();
        assert_eq!(
            empty.handle_key_event(key(KeyCode::Char('x'))),
            AppAction::None
        );
        assert_eq!(empty.mode(), InputMode::Normal);
        assert_eq!(
            empty.notice(),
            Some(&StatusNotice::Info("No agent selected".to_string()))
        );

        let mut state = AppState::from_agents(vec![
            make_agent("%10", "jeesh", 1, AgentKind::Claude, AgentStatus::Idle),
            make_agent("%20", "app", 2, AgentKind::Agy, AgentStatus::Working),
        ]);
        // Working pane %20 is pinned first in recent sort.
        assert_eq!(state.selected_agent().unwrap().pane_id, "%20");

        // Open confirm modal with `x`, then cancel with `n`.
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('x'))),
            AppAction::None
        );
        assert_eq!(state.mode(), InputMode::ConfirmKill);
        assert_eq!(state.confirm_kill().unwrap().pane_id, "%20");
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('n'))),
            AppAction::None
        );
        assert_eq!(state.mode(), InputMode::Normal);
        assert!(state.confirm_kill().is_none());

        // Re-open with `x`, confirm with `y` -> emits KillPane for %20.
        state.handle_key_event(key(KeyCode::Char('x')));
        assert_eq!(
            state.handle_key_event(key(KeyCode::Char('y'))),
            AppAction::KillPane {
                pane_id: "%20".to_string()
            }
        );
        assert_eq!(state.mode(), InputMode::Normal);
        assert!(state.confirm_kill().is_none());

        // If the target pane disappears while the confirm modal is open, cancel it cleanly.
        state.handle_key_event(key(KeyCode::Char('x')));
        assert_eq!(state.mode(), InputMode::ConfirmKill);
        state.apply_agents(vec![make_agent(
            "%10",
            "jeesh",
            1,
            AgentKind::Claude,
            AgentStatus::Idle,
        )]);
        assert_eq!(state.mode(), InputMode::Normal);
        assert!(state.confirm_kill().is_none());
    }
}
