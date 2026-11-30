use std::borrow::Cow;

use ansi_to_tui::IntoText;
use jeesh::agent::AgentKind;
use jeesh::discovery::AgentInstance;
use jeesh::state::AgentStatus;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap};

use super::state::{AppState, InputMode, ListRow, SpawnPickerState, StatusNotice};

const NORMAL_HINTS: &str = "j/k select  ]/[ waiting  i prompt  y/Enter accept  n/Esc reject  C-c int  Tab full  N new  o jump  q quit";
const PROMPT_HINTS: &str = "Enter send prompt  Esc cancel  C-u clear";
const SPAWN_HINTS: &str = "j/k session  Tab/h/l agent  Enter spawn  Esc/q cancel";

/// Concise human-readable agent label for prompt headers and status notices.
#[must_use]
pub fn agent_target_label(agent: &AgentInstance) -> String {
    let target = format!("{}:{}", agent.tmux_session, agent.window_index);
    match distinct_display_name(agent) {
        Some(name) => format!("{target} ({name})"),
        None => format!("{target} ({})", agent.agent.as_str()),
    }
}

/// Return the agent's display name only when it adds information beyond the agent kind.
#[must_use]
fn distinct_display_name(agent: &AgentInstance) -> Option<&str> {
    let name = agent.display_name().trim();
    if name.is_empty() || name.eq_ignore_ascii_case(agent.agent.as_str()) {
        None
    } else {
        Some(name)
    }
}

/// Render the full `jeesh` popup frame from immutable [`AppState`].
pub fn render(frame: &mut Frame<'_>, state: &AppState) {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(5),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(frame.area());

    let main_area = vertical[0];
    let prompt_area = vertical[1];
    let footer_area = vertical[2];

    if state.full_width_preview() {
        render_preview(frame, main_area, state);
    } else {
        let left_width = left_pane_width(main_area.width);
        let horizontal = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(left_width), Constraint::Min(10)])
            .split(main_area);

        render_agent_list(frame, horizontal[0], state);
        render_preview(frame, horizontal[1], state);
    }

    render_prompt_bar(frame, prompt_area, state);
    render_footer(frame, footer_area, state);

    if let Some(picker) = state.spawn_picker() {
        render_spawn_modal(frame, frame.area(), picker);
    }
}

fn left_pane_width(total_width: u16) -> u16 {
    let third = total_width / 3;
    third.clamp(28, 44).min(total_width.saturating_sub(10))
}

fn render_agent_list(frame: &mut Frame<'_>, area: Rect, state: &AppState) {
    let total = state.agents().len();
    let waiting = state.waiting_count();
    let title = if waiting > 0 {
        format!(" Agents ({total} · {waiting} waiting) ")
    } else {
        format!(" Agents ({total}) ")
    };

    let border_style = if state.mode() == InputMode::Normal {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(title);

    if state.agents().is_empty() {
        let empty = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No live agent panes.",
                Style::default().fg(Color::Gray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Start claude or agy in tmux,",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(Span::styled(
                "or press q to close.",
                Style::default().fg(Color::DarkGray),
            )),
        ])
        .block(block)
        .wrap(Wrap { trim: true });
        frame.render_widget(empty, area);
        return;
    }

    let selected_row = state.selected_row_index();
    let items: Vec<ListItem<'_>> = state
        .rows()
        .iter()
        .enumerate()
        .map(|(row_idx, row)| match row {
            ListRow::SessionHeader {
                session,
                total,
                waiting,
            } => ListItem::new(format_session_header(session, *total, *waiting)),
            ListRow::Agent(idx) => {
                let is_selected = selected_row == Some(row_idx);
                ListItem::new(format_agent_row(&state.agents()[*idx], is_selected))
            }
        })
        .collect();

    let list = List::new(items).block(block);

    let mut list_state = ListState::default();
    list_state.select(selected_row);
    frame.render_stateful_widget(list, area, &mut list_state);
}

fn format_session_header(session: &str, total: usize, waiting: usize) -> Line<'static> {
    let mut spans = vec![
        Span::styled(
            format!("{session} "),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!("({total})"), Style::default().fg(Color::DarkGray)),
    ];
    if waiting > 0 {
        spans.push(Span::raw(" "));
        spans.push(Span::styled(
            format!("[{waiting} waiting]"),
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ));
    }
    Line::from(spans)
}

fn format_agent_row(agent: &AgentInstance, selected: bool) -> Line<'static> {
    let (badge, badge_style) = status_indicator(agent.status);
    let window = format!(":{}", agent.window_index);
    let extra_name = distinct_display_name(agent);

    if selected {
        let mut text = format!("▸ {badge} {} {window}", agent.agent.as_str());
        if let Some(name) = extra_name {
            text.push(' ');
            text.push_str(name);
        }
        return Line::from(Span::styled(
            text,
            Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD),
        ));
    }

    let mut spans = vec![
        Span::raw("  "),
        Span::styled(badge, badge_style),
        Span::raw(" "),
        Span::styled(
            agent.agent.as_str().to_string(),
            agent_kind_style(agent.agent),
        ),
        Span::raw(" "),
        Span::styled(window, Style::default().fg(Color::Gray)),
    ];
    if let Some(name) = extra_name {
        spans.push(Span::raw(" "));
        spans.push(Span::raw(name.to_string()));
    }
    Line::from(spans)
}

fn status_indicator(status: AgentStatus) -> (&'static str, Style) {
    match status {
        AgentStatus::Waiting => (
            "● wait",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        AgentStatus::Working => ("◐ work", Style::default().fg(Color::Cyan)),
        AgentStatus::Idle => ("○ idle", Style::default().fg(Color::Green)),
        AgentStatus::Unknown => ("·", Style::default().fg(Color::DarkGray)),
    }
}

fn agent_kind_style(kind: AgentKind) -> Style {
    match kind {
        AgentKind::Claude => Style::default().fg(Color::Magenta),
        AgentKind::Agy => Style::default().fg(Color::LightBlue),
    }
}

fn format_preview_title(agent: &AgentInstance, full_width: bool) -> String {
    let mut parts = vec![agent.agent.as_str().to_string()];
    if agent.status != AgentStatus::Unknown {
        parts.push(agent.status.as_str().to_string());
    }
    parts.push(format!("{}:{}", agent.tmux_session, agent.window_index));
    if let Some(name) = distinct_display_name(agent) {
        parts.push(name.to_string());
    }
    let joined = parts.join(" · ");
    if full_width {
        format!(" {joined} [full] ")
    } else {
        format!(" {joined} ")
    }
}

fn render_preview(frame: &mut Frame<'_>, area: Rect, state: &AppState) {
    let mut block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray));

    let Some(agent) = state.selected_agent() else {
        let paragraph = Paragraph::new(Line::from(Span::styled(
            "Select an agent to view live pane output.",
            Style::default().fg(Color::DarkGray),
        )))
        .style(Style::default().fg(Color::Reset).bg(Color::Reset))
        .block(block.title(" Preview "));
        frame.render_widget(paragraph, area);
        return;
    };

    block = block.title(format_preview_title(agent, state.full_width_preview()));

    if let Some(message) = agent
        .message
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
    {
        block = block.title_bottom(Line::from(Span::styled(
            format!(" {message} "),
            Style::default().fg(Color::Yellow),
        )));
    }

    let inner = block.inner(area);
    let text = parse_preview_text(state.preview());
    let scroll_y = bottom_scroll_offset(&text, inner.width, inner.height);

    let paragraph = Paragraph::new(text)
        .style(Style::default().fg(Color::Reset).bg(Color::Reset))
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((scroll_y, 0));
    frame.render_widget(paragraph, area);
}

/// Parse `capture-pane -ep` ANSI output into styled Ratatui [`Text`], normalizing
/// colon-separated SGR color subparameters and trimming trailing blank screen lines
/// so active bottom output stays anchored cleanly.
#[must_use]
pub fn parse_preview_text(raw: &str) -> Text<'static> {
    let normalized = normalize_colon_sgr(raw);
    let mut text = normalized
        .as_bytes()
        .into_text()
        .unwrap_or_else(|_| Text::raw(raw.to_string()));

    while text.lines.len() > 1
        && text
            .lines
            .last()
            .is_some_and(|line| line.to_string().trim().is_empty())
    {
        text.lines.pop();
    }

    text
}

/// Rewrite ITU T.416 colon-separated SGR color parameters (`38:5:n`, `38:2::r:g:b`,
/// `48:5:n`, `48:2::r:g:b`) into standard semicolon form understood by `ansi-to-tui`.
fn normalize_colon_sgr(input: &str) -> Cow<'_, str> {
    if !input.contains("\x1b[") || !input.contains(':') {
        return Cow::Borrowed(input);
    }

    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == 0x1b && i + 1 < bytes.len() && bytes[i + 1] == b'[' {
            let start = i + 2;
            let mut end = start;
            while end < bytes.len()
                && (bytes[end].is_ascii_digit() || matches!(bytes[end], b';' | b':'))
            {
                end += 1;
            }
            if end < bytes.len() && bytes[end] == b'm' && bytes[start..end].contains(&b':') {
                let params = &input[start..end];
                out.push_str("\x1b[");
                out.push_str(&rewrite_sgr_params(params));
                out.push('m');
                i = end + 1;
                continue;
            }
        }

        let ch = input[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }

    Cow::Owned(out)
}

fn rewrite_sgr_params(params: &str) -> String {
    let mut rewritten = Vec::new();
    for part in params.split(';') {
        if !part.contains(':') {
            rewritten.push(part.to_string());
            continue;
        }
        let sub: Vec<&str> = part.split(':').collect();
        match sub.as_slice() {
            [code @ ("38" | "48"), "5", idx] => {
                rewritten.push(format!("{code};5;{idx}"));
            }
            [code @ ("38" | "48"), "2", _colorspace, r, g, b] => {
                rewritten.push(format!("{code};2;{r};{g};{b}"));
            }
            [code @ ("38" | "48"), "2", r, g, b] => {
                rewritten.push(format!("{code};2;{r};{g};{b}"));
            }
            // Drop unsupported colon-subparameter codes (e.g. underline color 58:...)
            // instead of letting them break the whole SGR sequence.
            _ => {}
        }
    }
    rewritten.join(";")
}

/// Compute vertical scroll offset so the bottom-most lines of `text` remain visible
/// inside a viewport of `width x height` when wrapped.
#[must_use]
fn bottom_scroll_offset(text: &Text<'_>, width: u16, height: u16) -> u16 {
    if width == 0 || height == 0 {
        return 0;
    }
    let width = usize::from(width);
    let height = usize::from(height);
    let visual_lines: usize = text
        .lines
        .iter()
        .map(|line| {
            let line_width = line.width();
            if line_width == 0 {
                1
            } else {
                line_width.div_ceil(width)
            }
        })
        .sum();

    let offset = visual_lines.saturating_sub(height);
    u16::try_from(offset).unwrap_or(u16::MAX)
}

fn render_prompt_bar(frame: &mut Frame<'_>, area: Rect, state: &AppState) {
    let focused = state.mode() == InputMode::Prompt;
    let border_style = if focused {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let title = match (focused, state.selected_agent()) {
        (true, Some(agent)) => {
            format!(
                " Prompt -> {} [Enter send · Esc cancel] ",
                agent_target_label(agent)
            )
        }
        (true, None) => " Prompt [Esc cancel] ".to_string(),
        (false, Some(_)) => " Prompt (press i to type) ".to_string(),
        (false, None) => " Prompt ".to_string(),
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style)
        .title(title);

    let inner = block.inner(area);
    let (content, cursor_pos) = if focused {
        let prefix = "> ";
        let avail = usize::from(inner.width).saturating_sub(prefix.len());
        let cursor_chars = state.prompt_cursor_chars();
        let scroll_chars = if avail == 0 {
            0
        } else {
            cursor_chars.saturating_sub(avail.saturating_sub(1))
        };
        let visible_input: String = state.prompt_input().chars().skip(scroll_chars).collect();
        let line = Line::from(vec![
            Span::styled(
                prefix,
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(visible_input),
        ]);
        let cursor_offset = (cursor_chars - scroll_chars).min(avail);
        let cursor_x = inner
            .x
            .saturating_add(u16::try_from(prefix.len() + cursor_offset).unwrap_or(0))
            .min(inner.x.saturating_add(inner.width.saturating_sub(1)));
        (line, Some(Position::new(cursor_x, inner.y)))
    } else if let Some(agent) = state.selected_agent() {
        (
            Line::from(Span::styled(
                format!(
                    "Press i to send a prompt to {}...",
                    agent_target_label(agent)
                ),
                Style::default().fg(Color::DarkGray),
            )),
            None,
        )
    } else {
        (
            Line::from(Span::styled(
                "No active agent selected.",
                Style::default().fg(Color::DarkGray),
            )),
            None,
        )
    };

    frame.render_widget(Paragraph::new(content).block(block), area);
    if let Some(pos) = cursor_pos
        && inner.width > 0
        && inner.height > 0
    {
        frame.set_cursor_position(pos);
    }
}

fn render_footer(frame: &mut Frame<'_>, area: Rect, state: &AppState) {
    let line = match state.notice() {
        Some(StatusNotice::Error(msg)) => Line::from(Span::styled(
            format!("Error: {msg}"),
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        Some(StatusNotice::Info(msg)) => Line::from(Span::styled(
            msg.as_str(),
            Style::default().fg(Color::Yellow),
        )),
        None => {
            let hints = match state.mode() {
                InputMode::Normal => NORMAL_HINTS,
                InputMode::Prompt => PROMPT_HINTS,
                InputMode::Spawn => SPAWN_HINTS,
            };
            Line::from(Span::styled(hints, Style::default().fg(Color::DarkGray)))
        }
    };
    frame.render_widget(Paragraph::new(line), area);
}

fn render_spawn_modal(frame: &mut Frame<'_>, full_area: Rect, picker: &SpawnPickerState) {
    let modal_width = full_area.width.clamp(24, 62);
    let desired_height = u16::try_from(picker.sessions.len() + 6).unwrap_or(16);
    let modal_height = desired_height
        .min(full_area.height.saturating_sub(2))
        .max(7);
    let area = centered_rect(full_area, modal_width, modal_height);

    frame.render_widget(Clear, area);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .title(" Spawn Agent ")
        .title_bottom(Line::from(Span::styled(
            " Enter spawn · Tab agent · Esc cancel ",
            Style::default().fg(Color::DarkGray),
        )));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 || inner.width < 10 {
        return;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Min(1),
        ])
        .split(inner);

    let claude_style = if picker.agent == AgentKind::Claude {
        Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
    } else {
        Style::default().fg(Color::Magenta)
    };
    let agy_style = if picker.agent == AgentKind::Agy {
        Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD)
    } else {
        Style::default().fg(Color::LightBlue)
    };

    let agent_line = Line::from(vec![
        Span::styled("Agent: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::styled(" claude ", claude_style),
        Span::raw("  "),
        Span::styled(" agy ", agy_style),
    ]);
    frame.render_widget(Paragraph::new(agent_line), chunks[0]);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "Session:",
            Style::default().add_modifier(Modifier::BOLD),
        ))),
        chunks[1],
    );

    let items: Vec<ListItem<'_>> = picker
        .sessions
        .iter()
        .enumerate()
        .map(|(idx, session)| {
            let selected = idx == picker.selected_session;
            if selected {
                let text = if session.path.is_empty() {
                    format!("▸ {}", session.name)
                } else {
                    format!("▸ {}  {}", session.name, session.path)
                };
                ListItem::new(Line::from(Span::styled(
                    text,
                    Style::default().add_modifier(Modifier::REVERSED | Modifier::BOLD),
                )))
            } else {
                let mut spans = vec![Span::raw(format!("  {}", session.name))];
                if !session.path.is_empty() {
                    spans.push(Span::raw("  "));
                    spans.push(Span::styled(
                        session.path.clone(),
                        Style::default().fg(Color::DarkGray),
                    ));
                }
                ListItem::new(Line::from(spans))
            }
        })
        .collect();

    let mut list_state = ListState::default();
    list_state.select(Some(picker.selected_session));
    frame.render_stateful_widget(List::new(items), chunks[2], &mut list_state);
}

fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width);
    let h = height.min(area.height);
    let x = area.x.saturating_add(area.width.saturating_sub(w) / 2);
    let y = area.y.saturating_add(area.height.saturating_sub(h) / 2);
    Rect::new(x, y, w, h)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn make_agent(
        pane_id: &str,
        session: &str,
        window_index: u32,
        agent: AgentKind,
        status: AgentStatus,
        name: &str,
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
            title: name.to_string(),
            pid: 1000,
            session_id: None,
            session_name: Some(name.to_string()),
            started_at: None,
            agent_role: None,
            status_updated_at: None,
            message: None,
        }
    }

    fn render_to_buffer(state: &AppState, width: u16, height: u16) -> ratatui::buffer::Buffer {
        let backend = TestBackend::new(width, height);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal.draw(|frame| render(frame, state)).unwrap();
        terminal.backend().buffer().clone()
    }

    fn buffer_text(buf: &ratatui::buffer::Buffer) -> String {
        let area = buf.area();
        let mut out = String::new();
        for y in 0..area.height {
            for x in 0..area.width {
                out.push_str(buf[(x, y)].symbol());
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn renders_clean_deduplicated_list_without_raw_pane_ids_or_unknown_clutter() {
        let mut agent1 = make_agent(
            "%37",
            "keyboard",
            4,
            AgentKind::Claude,
            AgentStatus::Waiting,
            "keyboard-6c",
        );
        agent1.message = Some("Approve bash?".to_string());
        let agent2 = make_agent(
            "%7",
            "jeesh",
            4,
            AgentKind::Agy,
            AgentStatus::Unknown,
            "agy",
        );

        let mut state = AppState::from_agents(vec![agent2, agent1]);
        state.set_preview("\x1b[32mGREEN_OK\x1b[0m plain text\n".to_string());

        let buf = render_to_buffer(&state, 110, 24);
        let text = buffer_text(&buf);

        assert!(text.contains("Agents (2 · 1 waiting)"));
        assert!(text.contains("keyboard (1) [1 waiting]"));
        assert!(text.contains("jeesh (1)"));
        assert!(text.contains("▸ ● wait claude :4 keyboard-6c"));
        assert!(text.contains("· agy :4"));
        assert!(text.contains("claude · waiting · keyboard:4 · keyboard-6c"));
        assert!(text.contains("Approve bash?"));
        assert!(text.contains("GREEN_OK plain text"));
        assert!(text.contains("Press i to send a prompt to keyboard:4 (keyboard-6c)..."));

        // No raw pane IDs, noisy `unknown` text, or duplicated `agy :4 agy`.
        assert!(!text.contains("%37"), "raw pane id leaked:\n{text}");
        assert!(!text.contains("%7"), "raw pane id leaked:\n{text}");
        assert!(!text.contains("unknown"), "noisy unknown leaked:\n{text}");
        assert!(!text.contains("agy :4 agy"), "duplicate agy label:\n{text}");

        // Selected row uses uniform REVERSED highlight with no DarkGray-on-DarkGray clash.
        let selected_marker = (0..buf.area().height).find_map(|y| {
            (0..buf.area().width).find_map(|x| {
                let cell = &buf[(x, y)];
                (cell.symbol() == "▸").then_some(cell)
            })
        });
        let cell = selected_marker.expect("expected selected marker ▸");
        assert!(cell.modifier.contains(Modifier::REVERSED));
        assert_ne!(cell.bg, Color::DarkGray);

        // Verify ANSI green color was preserved on the cell containing 'G' of GREEN_OK.
        let green_cell = (0..buf.area().height).find_map(|y| {
            (0..buf.area().width).find_map(|x| {
                let cell = &buf[(x, y)];
                (cell.symbol() == "G" && cell.fg == Color::Green).then_some(cell)
            })
        });
        assert!(
            green_cell.is_some(),
            "expected green-styled cell from ANSI preview"
        );
    }

    #[test]
    fn parses_real_world_claude_and_agy_sgr_sequences_including_colon_colors() {
        let raw = concat!(
            "\x1b[0;2;3m\x1b[37mrecap\x1b[0m ",
            "\x1b[38;5;214morange\x1b[39m ",
            "\x1b[38:2::10:20:30mtruecolor\x1b[0m ",
            "\x1b[1;58:2::255:0:0mbold\x1b[0m\n",
        );
        let text = parse_preview_text(raw);
        assert_eq!(text.lines.len(), 1);
        let spans = &text.lines[0].spans;

        let recap = spans.iter().find(|s| s.content == "recap").unwrap();
        assert_eq!(recap.style.fg, Some(Color::Gray));
        assert!(recap.style.add_modifier.contains(Modifier::DIM));
        assert!(recap.style.add_modifier.contains(Modifier::ITALIC));

        let orange = spans.iter().find(|s| s.content == "orange").unwrap();
        assert_eq!(orange.style.fg, Some(Color::Indexed(214)));

        let truecolor = spans.iter().find(|s| s.content == "truecolor").unwrap();
        assert_eq!(truecolor.style.fg, Some(Color::Rgb(10, 20, 30)));

        let bold = spans.iter().find(|s| s.content == "bold").unwrap();
        assert!(bold.style.add_modifier.contains(Modifier::BOLD));
    }

    #[test]
    fn tab_full_width_mode_hides_agent_list_and_expands_preview() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%10",
            "dotfiles",
            1,
            AgentKind::Claude,
            AgentStatus::Working,
            "nix-work",
        )]);
        state.set_preview("wide preview line".to_string());

        state.handle_key_event(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE));
        assert!(state.full_width_preview());

        let buf = render_to_buffer(&state, 100, 20);
        let text = buffer_text(&buf);
        assert!(!text.contains("Agents (1)"));
        assert!(text.contains("[full]"));
        assert!(text.contains("wide preview line"));
    }

    #[test]
    fn preview_keeps_recent_bottom_lines_visible_when_output_exceeds_viewport() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%5",
            "jeesh",
            0,
            AgentKind::Agy,
            AgentStatus::Waiting,
            "runner",
        )]);

        let mut lines = Vec::new();
        for i in 1..=30 {
            lines.push(format!("line-{i:02}"));
        }
        lines.push(String::new());
        lines.push(String::new());
        lines.push(String::new());
        state.set_preview(lines.join("\n"));

        let buf = render_to_buffer(&state, 90, 14);
        let text = buffer_text(&buf);
        assert!(
            text.contains("line-30"),
            "bottom line should be visible:\n{text}"
        );
        assert!(
            !text.contains("line-01"),
            "old top line should be scrolled out:\n{text}"
        );
    }

    #[test]
    fn prompt_focus_mode_renders_focused_title_text_and_error_notice() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%12",
            "jeesh",
            3,
            AgentKind::Claude,
            AgentStatus::Idle,
            "main",
        )]);

        state.handle_key_event(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE));
        for ch in ['r', 'u', 'n', ' ', 't', 'e', 's', 't', 's'] {
            state.handle_key_event(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE));
        }

        let buf = render_to_buffer(&state, 100, 18);
        let text = buffer_text(&buf);
        assert!(text.contains("Prompt -> jeesh:3 (main) [Enter send · Esc cancel]"));
        assert!(text.contains("> run tests"));
        assert!(text.contains("Enter send prompt"));

        state.set_error("pane not found");
        let buf_err = render_to_buffer(&state, 100, 18);
        let text_err = buffer_text(&buf_err);
        assert!(text_err.contains("Error: pane not found"));
    }

    #[test]
    fn empty_state_renders_helpful_empty_message() {
        let state = AppState::new();
        let buf = render_to_buffer(&state, 90, 18);
        let text = buffer_text(&buf);
        assert!(text.contains("Agents (0)"));
        assert!(text.contains("No live agent panes."));
        assert!(text.contains("Start claude or agy in tmux,"));
        assert!(text.contains("Select an agent to view live pane output."));
    }

    #[test]
    fn spawn_modal_renders_agent_selector_and_tmux_sessions() {
        use jeesh::tmux::SessionInfo;

        let mut state = AppState::new();
        state.open_spawn_picker(vec![
            SessionInfo {
                name: "dotfiles".to_string(),
                path: "/home/ender/dotfiles".to_string(),
            },
            SessionInfo {
                name: "jeesh".to_string(),
                path: "/home/ender/coding/jeesh".to_string(),
            },
        ]);

        let buf = render_to_buffer(&state, 100, 22);
        let text = buffer_text(&buf);
        assert!(text.contains("Spawn Agent"));
        assert!(text.contains("claude"));
        assert!(text.contains("agy"));
        assert!(text.contains("▸ dotfiles"));
        assert!(text.contains("jeesh"));
        assert!(text.contains("j/k session"));
    }
}
