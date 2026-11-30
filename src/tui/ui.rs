use ansi_to_tui::IntoText;
use jeesh::agent::AgentKind;
use jeesh::discovery::AgentInstance;
use jeesh::state::AgentStatus;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};

use super::state::{AppState, InputMode, ListRow, StatusNotice};

const NORMAL_HINTS: &str = "j/k select  ]/[ waiting  i prompt  y/Enter accept  n/Esc reject  C-c int  Tab full  o jump  q quit";
const PROMPT_HINTS: &str = "Enter send prompt  Esc cancel  C-u clear";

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

    let items: Vec<ListItem<'_>> = state
        .rows()
        .iter()
        .map(|row| match row {
            ListRow::SessionHeader {
                session,
                total,
                waiting,
            } => ListItem::new(format_session_header(session, *total, *waiting)),
            ListRow::Agent(idx) => ListItem::new(format_agent_row(&state.agents()[*idx])),
        })
        .collect();

    let list = List::new(items)
        .block(block)
        .highlight_symbol("> ")
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );

    let mut list_state = ListState::default();
    list_state.select(state.selected_row_index());
    frame.render_stateful_widget(list, area, &mut list_state);
}

fn format_session_header(session: &str, total: usize, waiting: usize) -> Line<'static> {
    let mut spans = vec![
        Span::styled(
            format!("{session} "),
            Style::default()
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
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

fn format_agent_row(agent: &AgentInstance) -> Line<'static> {
    let (badge, badge_style) = status_badge(agent.status);
    let agent_style = agent_kind_style(agent.agent);
    let target = format!("{}:{}", agent.tmux_session, agent.window_index);
    let name = agent.display_name().to_string();

    Line::from(vec![
        Span::raw(" "),
        Span::styled(badge, badge_style),
        Span::raw(" "),
        Span::styled(format!("{:<6}", agent.agent.as_str()), agent_style),
        Span::raw(" "),
        Span::styled(target, Style::default().fg(Color::DarkGray)),
        Span::raw(" "),
        Span::raw(name),
    ])
}

fn status_badge(status: AgentStatus) -> (&'static str, Style) {
    match status {
        AgentStatus::Waiting => (
            "waiting",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ),
        AgentStatus::Working => ("working", Style::default().fg(Color::Cyan)),
        AgentStatus::Idle => ("idle   ", Style::default().fg(Color::Green)),
        AgentStatus::Unknown => ("unknown", Style::default().fg(Color::DarkGray)),
    }
}

fn agent_kind_style(kind: AgentKind) -> Style {
    match kind {
        AgentKind::Claude => Style::default().fg(Color::Magenta),
        AgentKind::Agy => Style::default().fg(Color::Blue),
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
        .block(block.title(" Preview "));
        frame.render_widget(paragraph, area);
        return;
    };

    let full_tag = if state.full_width_preview() {
        " [full]"
    } else {
        ""
    };
    let title = format!(
        " {} · {} · {}:{} ({}) · {}{} ",
        agent.agent.as_str(),
        agent.status.as_str(),
        agent.tmux_session,
        agent.window_index,
        agent.pane_id,
        agent.display_name(),
        full_tag,
    );
    block = block.title(title);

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
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((scroll_y, 0));
    frame.render_widget(paragraph, area);
}

/// Parse `capture-pane -ep` ANSI output into styled Ratatui [`Text`], trimming
/// trailing blank screen lines so active bottom output stays anchored cleanly.
#[must_use]
pub fn parse_preview_text(raw: &str) -> Text<'static> {
    let mut text = raw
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
            format!(" Prompt -> {} [Enter send · Esc cancel] ", agent.pane_id)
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
                format!("Press i to send a prompt to {}...", agent.pane_id),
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
            };
            Line::from(Span::styled(hints, Style::default().fg(Color::DarkGray)))
        }
    };
    frame.render_widget(Paragraph::new(line), area);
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
    fn renders_split_layout_with_session_groups_badges_and_ansi_colors() {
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
            2,
            AgentKind::Agy,
            AgentStatus::Idle,
            "tui-dev",
        );

        let mut state = AppState::from_agents(vec![agent2, agent1]);
        state.set_preview(
            "%37".to_string(),
            "\x1b[32mGREEN_OK\x1b[0m plain text\n".to_string(),
        );

        let buf = render_to_buffer(&state, 110, 24);
        let text = buffer_text(&buf);

        assert!(text.contains("Agents (2 · 1 waiting)"));
        assert!(text.contains("keyboard (1) [1 waiting]"));
        assert!(text.contains("jeesh (1)"));
        assert!(text.contains("waiting"));
        assert!(text.contains("claude"));
        assert!(text.contains("keyboard:4"));
        assert!(text.contains("keyboard-6c"));
        assert!(text.contains("idle"));
        assert!(text.contains("agy"));
        assert!(text.contains("Approve bash?"));
        assert!(text.contains("GREEN_OK plain text"));
        assert!(text.contains("Prompt (press i to type)"));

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
    fn tab_full_width_mode_hides_agent_list_and_expands_preview() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%10",
            "dotfiles",
            1,
            AgentKind::Claude,
            AgentStatus::Working,
            "nix-work",
        )]);
        state.set_preview("%10".to_string(), "wide preview line".to_string());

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
        // Include trailing empty lines like real `tmux capture-pane -ep`.
        lines.push(String::new());
        lines.push(String::new());
        lines.push(String::new());
        state.set_preview("%5".to_string(), lines.join("\n"));

        // Height 14 -> main area 10 rows -> preview inner height 8 rows.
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
        assert!(text.contains("Prompt -> %12 [Enter send · Esc cancel]"));
        assert!(text.contains("> run tests"));
        assert!(text.contains("Enter send prompt"));

        state.set_error("pane %12 not found");
        let buf_err = render_to_buffer(&state, 100, 18);
        let text_err = buffer_text(&buf_err);
        assert!(text_err.contains("Error: pane %12 not found"));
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
}
