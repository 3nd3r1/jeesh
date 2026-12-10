use std::borrow::Cow;

use ansi_to_tui::IntoText;
use jeesh::agent::AgentKind;
use jeesh::discovery::AgentInstance;
use jeesh::state::AgentStatus;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, BorderType, Borders, Clear, List, ListItem, ListState, Padding, Paragraph, Wrap,
};

use super::state::{
    AppState, ConfirmKillState, InputMode, ListRow, SortMode, SpawnPickerState, StatusNotice,
};

const NORMAL_HINTS: &[(&str, &str)] = &[
    ("j/k", "nav"),
    ("i", "prompt"),
    ("y/n", "ok/no"),
    ("1-9", "pick"),
    ("J/K", "menu"),
    ("C-x", "stop"),
    ("s", "sort"),
    ("C-u/d", "scroll"),
    ("Tab", "full"),
    ("N", "new"),
    ("x", "close"),
    ("o", "jump"),
    ("q", "quit"),
];

const PROMPT_HINTS: &[(&str, &str)] = &[
    ("Enter", "send"),
    ("C-j/S-Enter", "newline"),
    ("↑/↓", "history"),
    ("Esc", "cancel"),
    ("C-u", "clear"),
];

/// Maximum visible input rows inside the focused prompt box before vertical scrolling.
const MAX_VISIBLE_PROMPT_LINES: usize = 5;

const SPAWN_HINTS: &[(&str, &str)] = &[
    ("j/k", "session"),
    ("Tab", "agent"),
    ("Enter", "spawn"),
    ("Esc", "cancel"),
];

const CONFIRM_KILL_HINTS: &[(&str, &str)] = &[("y/Enter", "close pane"), ("n/Esc", "cancel")];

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
    let prompt_rows = if state.mode() == InputMode::Prompt {
        let max_rows =
            usize::from(frame.area().height.saturating_sub(8)).clamp(1, MAX_VISIBLE_PROMPT_LINES);
        state.prompt_line_count().clamp(1, max_rows)
    } else {
        1
    };
    let prompt_height = u16::try_from(prompt_rows + 2).unwrap_or(3);

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(5),
            Constraint::Length(prompt_height),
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
    } else if let Some(confirm) = state.confirm_kill() {
        render_confirm_kill_modal(frame, frame.area(), confirm);
    }
}

fn left_pane_width(total_width: u16) -> u16 {
    let third = total_width / 3;
    third.clamp(28, 44).min(total_width.saturating_sub(10))
}

fn panel_block(active: bool) -> Block<'static> {
    let border_style = if active {
        Style::default().fg(Color::Cyan)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(border_style)
}

fn render_agent_list(frame: &mut Frame<'_>, area: Rect, state: &AppState) {
    let total = state.agents().len();
    let ready = state.ready_count();

    let mut title_spans = vec![
        Span::styled(" Agents ", Style::default().add_modifier(Modifier::BOLD)),
        Span::styled(format!("· {total} "), Style::default().fg(Color::Gray)),
    ];
    if ready > 0 {
        title_spans.push(Span::styled(
            format!("· {ready} ready "),
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ));
    }
    title_spans.push(Span::styled(
        format!("· {} ", state.sort_mode().as_str()),
        Style::default().fg(Color::DarkGray),
    ));

    let block = panel_block(state.mode() == InputMode::Normal).title(Line::from(title_spans));

    if state.agents().is_empty() {
        let empty = Paragraph::new(vec![
            Line::from(""),
            Line::from(Span::styled(
                "No live agent panes.",
                Style::default().fg(Color::Gray),
            )),
            Line::from(""),
            Line::from(Span::styled(
                "Press N to launch an agent,",
                Style::default().fg(Color::DarkGray),
            )),
            Line::from(Span::styled(
                "or Esc / q to close.",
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
                ready,
            } => ListItem::new(format_session_header(session, *total, *ready)),
            ListRow::Agent(idx) => {
                let is_selected = selected_row == Some(row_idx);
                ListItem::new(format_agent_row(
                    &state.agents()[*idx],
                    is_selected,
                    state.sort_mode(),
                ))
            }
        })
        .collect();

    let list = List::new(items).block(block);

    let mut list_state = ListState::default();
    list_state.select(selected_row);
    frame.render_stateful_widget(list, area, &mut list_state);
}

fn format_session_header(session: &str, total: usize, ready: usize) -> Line<'static> {
    let mut spans = vec![
        Span::styled(
            session.to_string(),
            Style::default().add_modifier(Modifier::BOLD),
        ),
        Span::styled(format!(" · {total}"), Style::default().fg(Color::DarkGray)),
    ];
    if ready > 0 {
        spans.push(Span::styled(
            format!(" · {ready} ready"),
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ));
    }
    Line::from(spans)
}

fn format_agent_row(agent: &AgentInstance, selected: bool, sort_mode: SortMode) -> Line<'static> {
    let (badge, badge_style) = status_glyph(agent.status);
    let title = agent.display_name().trim();
    let project = if agent.project.trim().is_empty() {
        agent.tmux_session.as_str()
    } else {
        agent.project.trim()
    };

    let marker = if selected {
        Span::styled(
            "▎ ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::raw("  ")
    };

    let title_style = if selected {
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    let meta_style = if selected {
        Style::default().fg(Color::Gray)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let mut spans = vec![
        marker,
        Span::styled(badge, badge_style),
        Span::raw(" "),
        Span::styled(title.to_string(), title_style),
    ];

    let meta = match sort_mode {
        SortMode::Recent => {
            if !project.is_empty() && !project.eq_ignore_ascii_case(title) {
                Some(project)
            } else {
                Some(agent.agent.as_str())
            }
        }
        SortMode::Project => Some(agent.agent.as_str()),
    };
    if let Some(meta) = meta {
        spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
        spans.push(Span::styled(meta.to_string(), meta_style));
    }

    Line::from(spans)
}

fn status_glyph(status: AgentStatus) -> (&'static str, Style) {
    match status {
        AgentStatus::Working => ("◐", Style::default().fg(Color::Cyan)),
        AgentStatus::Waiting | AgentStatus::Idle => ("●", Style::default().fg(Color::Green)),
        AgentStatus::Unknown => ("·", Style::default().fg(Color::DarkGray)),
    }
}

fn status_indicator(status: AgentStatus) -> (&'static str, Style) {
    match status {
        AgentStatus::Working => ("◐ work", Style::default().fg(Color::Cyan)),
        AgentStatus::Waiting | AgentStatus::Idle => ("● ready", Style::default().fg(Color::Green)),
        AgentStatus::Unknown => ("·", Style::default().fg(Color::DarkGray)),
    }
}

fn status_header_label(status: AgentStatus) -> &'static str {
    match status {
        AgentStatus::Working => "working",
        AgentStatus::Waiting | AgentStatus::Idle => "ready",
        AgentStatus::Unknown => "unknown",
    }
}

fn format_preview_title(agent: &AgentInstance, full_width: bool, scroll_up: u16) -> Line<'static> {
    let mut spans = vec![Span::styled(
        format!(" {}", agent.agent.as_str()),
        Style::default().add_modifier(Modifier::BOLD),
    )];

    if agent.status != AgentStatus::Unknown {
        let (_, status_style) = status_indicator(agent.status);
        spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
        spans.push(Span::styled(
            status_header_label(agent.status).to_string(),
            status_style,
        ));
    }

    spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
    spans.push(Span::styled(
        format!("{}:{}", agent.tmux_session, agent.window_index),
        Style::default().fg(Color::Gray),
    ));

    if let Some(name) = distinct_display_name(agent) {
        spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
        spans.push(Span::raw(name.to_string()));
    }

    if full_width {
        spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
        spans.push(Span::styled("full", Style::default().fg(Color::Cyan)));
    }
    if scroll_up > 0 {
        spans.push(Span::styled(" · ", Style::default().fg(Color::DarkGray)));
        spans.push(Span::styled(
            format!("↑{scroll_up} (G live)"),
            Style::default().fg(Color::Yellow),
        ));
    }
    spans.push(Span::raw(" "));
    Line::from(spans)
}

fn render_preview(frame: &mut Frame<'_>, area: Rect, state: &AppState) {
    let mut block = panel_block(state.full_width_preview() && state.mode() == InputMode::Normal);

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
    let max_scroll = bottom_scroll_offset(&text, inner.width, inner.height);
    let scroll_up = u16::try_from(state.preview_scroll_up())
        .unwrap_or(u16::MAX)
        .min(max_scroll);
    let scroll_y = max_scroll.saturating_sub(scroll_up);

    block = block.title(format_preview_title(
        agent,
        state.full_width_preview(),
        scroll_up,
    ));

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
    let title = match (focused, state.selected_agent()) {
        (true, Some(agent)) => format!(" Prompt · {} ", agent_target_label(agent)),
        _ => " Prompt ".to_string(),
    };

    let block = panel_block(focused).title(title);

    let inner = block.inner(area);
    let (content, cursor_pos) = if focused {
        let prefix_chars = 2usize;
        let avail = usize::from(inner.width).saturating_sub(prefix_chars);
        let visible_rows = usize::from(inner.height).max(1);
        let (cursor_line, cursor_col) = state.prompt_cursor_line_col();
        let scroll_y = cursor_line.saturating_sub(visible_rows.saturating_sub(1));
        let scroll_x = if avail == 0 {
            0
        } else {
            cursor_col.saturating_sub(avail.saturating_sub(1))
        };

        let rendered_lines: Vec<Line<'static>> = state
            .prompt_input()
            .split('\n')
            .enumerate()
            .skip(scroll_y)
            .take(visible_rows)
            .map(|(line_idx, raw_line)| {
                let prefix = if line_idx == 0 {
                    Span::styled(
                        "› ",
                        Style::default()
                            .fg(Color::Cyan)
                            .add_modifier(Modifier::BOLD),
                    )
                } else {
                    Span::styled("· ", Style::default().fg(Color::DarkGray))
                };
                let line_scroll = if line_idx == cursor_line { scroll_x } else { 0 };
                let visible_slice: String = raw_line.chars().skip(line_scroll).collect();
                Line::from(vec![prefix, Span::raw(visible_slice)])
            })
            .collect();

        let cursor_offset_x = (cursor_col - scroll_x).min(avail);
        let cursor_offset_y = cursor_line - scroll_y;
        let cursor_x = inner
            .x
            .saturating_add(u16::try_from(prefix_chars + cursor_offset_x).unwrap_or(0))
            .min(inner.x.saturating_add(inner.width.saturating_sub(1)));
        let cursor_y = inner
            .y
            .saturating_add(u16::try_from(cursor_offset_y).unwrap_or(0))
            .min(inner.y.saturating_add(inner.height.saturating_sub(1)));
        (
            Text::from(rendered_lines),
            Some(Position::new(cursor_x, cursor_y)),
        )
    } else if let Some(agent) = state.selected_agent() {
        (
            Text::from(Line::from(Span::styled(
                format!("Press i to prompt {}...", agent_target_label(agent)),
                Style::default().fg(Color::DarkGray),
            ))),
            None,
        )
    } else {
        (
            Text::from(Line::from(Span::styled(
                "No active agent selected.",
                Style::default().fg(Color::DarkGray),
            ))),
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
        Some(StatusNotice::Error(msg)) => Line::from(vec![
            Span::styled(
                "Error ",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::styled(msg.as_str(), Style::default().fg(Color::Red)),
        ]),
        Some(StatusNotice::Info(msg)) => Line::from(Span::styled(
            msg.as_str(),
            Style::default().fg(Color::Yellow),
        )),
        None => {
            let max_width = usize::from(area.width);
            match state.mode() {
                InputMode::Normal => {
                    if state.ready_count() > 0 {
                        let mut hints = Vec::with_capacity(NORMAL_HINTS.len() + 1);
                        hints.push(("]", "ready"));
                        hints.extend_from_slice(NORMAL_HINTS);
                        format_hint_bar(&hints, max_width)
                    } else {
                        format_hint_bar(NORMAL_HINTS, max_width)
                    }
                }
                InputMode::Prompt => format_hint_bar(PROMPT_HINTS, max_width),
                InputMode::Spawn => format_hint_bar(SPAWN_HINTS, max_width),
                InputMode::ConfirmKill => format_hint_bar(CONFIRM_KILL_HINTS, max_width),
            }
        }
    };
    frame.render_widget(Paragraph::new(line), area);
}

fn format_hint_bar(pairs: &[(&str, &str)], max_width: usize) -> Line<'static> {
    let key_style = Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD);
    let label_style = Style::default().fg(Color::Gray);

    let wide_total: usize = pairs
        .iter()
        .enumerate()
        .map(|(idx, (k, l))| {
            (if idx > 0 { 2 } else { 0 }) + k.chars().count() + 1 + l.chars().count()
        })
        .sum();
    let sep = if wide_total <= max_width { "  " } else { " " };
    let sep_width = sep.len();

    let mut spans = Vec::with_capacity(pairs.len() * 4);
    let mut used = 0usize;
    for (idx, (key, label)) in pairs.iter().enumerate() {
        let item_width = key.chars().count() + 1 + label.chars().count();
        let needed = if idx > 0 {
            sep_width + item_width
        } else {
            item_width
        };
        if used + needed > max_width && idx > 0 {
            break;
        }
        if idx > 0 {
            spans.push(Span::raw(sep));
        }
        spans.push(Span::styled((*key).to_string(), key_style));
        spans.push(Span::raw(" "));
        spans.push(Span::styled((*label).to_string(), label_style));
        used += needed;
    }
    Line::from(spans)
}

fn render_spawn_modal(frame: &mut Frame<'_>, full_area: Rect, picker: &SpawnPickerState) {
    let modal_width = full_area.width.clamp(24, 62);
    let desired_height = u16::try_from(picker.sessions.len() + 6).unwrap_or(16);
    let modal_height = desired_height
        .min(full_area.height.saturating_sub(2))
        .max(7);
    let area = centered_rect(full_area, modal_width, modal_height);

    frame.render_widget(Clear, area);

    let block = panel_block(true).title(Line::from(Span::styled(
        " Spawn Agent ",
        Style::default().add_modifier(Modifier::BOLD),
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

    let active_pill = Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD);
    let inactive_pill = Style::default().fg(Color::DarkGray);

    let claude_span = if picker.agent == AgentKind::Claude {
        Span::styled("● claude", active_pill)
    } else {
        Span::styled("○ claude", inactive_pill)
    };
    let agy_span = if picker.agent == AgentKind::Agy {
        Span::styled("● agy", active_pill)
    } else {
        Span::styled("○ agy", inactive_pill)
    };

    let agent_line = Line::from(vec![
        Span::styled("Agent    ", Style::default().fg(Color::Gray)),
        claude_span,
        Span::raw("   "),
        agy_span,
    ]);
    frame.render_widget(Paragraph::new(agent_line), chunks[0]);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            "Session",
            Style::default().fg(Color::Gray),
        ))),
        chunks[1],
    );

    let items: Vec<ListItem<'_>> = picker
        .sessions
        .iter()
        .enumerate()
        .map(|(idx, session)| {
            let selected = idx == picker.selected_session;
            let marker = if selected {
                Span::styled(
                    "▎ ",
                    Style::default()
                        .fg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                Span::raw("  ")
            };
            let name_style = if selected {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            let mut spans = vec![marker, Span::styled(session.name.clone(), name_style)];
            if !session.path.is_empty() {
                spans.push(Span::raw("  "));
                spans.push(Span::styled(
                    session.path.clone(),
                    Style::default().fg(Color::DarkGray),
                ));
            }
            ListItem::new(Line::from(spans))
        })
        .collect();

    let mut list_state = ListState::default();
    list_state.select(Some(picker.selected_session));
    frame.render_stateful_widget(List::new(items), chunks[2], &mut list_state);
}

fn render_confirm_kill_modal(frame: &mut Frame<'_>, full_area: Rect, confirm: &ConfirmKillState) {
    let target = format!("{}:{}", confirm.tmux_session, confirm.window_index);
    let title = confirm.display_name.trim();
    let desc = if !title.is_empty() && !title.eq_ignore_ascii_case(confirm.agent.as_str()) {
        format!(
            "Close {} in {} ({}) [{}]?",
            confirm.agent.as_str(),
            target,
            title,
            confirm.pane_id
        )
    } else {
        format!(
            "Close {} in {} [{}]?",
            confirm.agent.as_str(),
            target,
            confirm.pane_id
        )
    };

    let modal_width = full_area.width.clamp(32, 60);
    let inner_width = usize::from(modal_width.saturating_sub(4)).max(1);
    let desc_lines = desc.chars().count().div_ceil(inner_width).max(1);
    let desired_height = u16::try_from(desc_lines + 6).unwrap_or(8);
    let modal_height = desired_height
        .min(full_area.height.saturating_sub(2))
        .max(5);
    let area = centered_rect(full_area, modal_width, modal_height);

    frame.render_widget(Clear, area);

    let padding = if modal_height >= 7 {
        Padding::new(1, 1, 1, 1)
    } else {
        Padding::horizontal(1)
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .padding(padding)
        .border_style(Style::default().fg(Color::Red))
        .title(Line::from(Span::styled(
            " Close Pane ",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    if inner.height < 3 || inner.width < 12 {
        return;
    }

    let lines = vec![
        Line::from(Span::raw(desc)),
        Line::raw(""),
        Line::from(vec![
            Span::styled(
                "y / Enter",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::styled(" close pane   ", Style::default().fg(Color::Gray)),
            Span::styled(
                "n / Esc",
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(" cancel", Style::default().fg(Color::Gray)),
        ]),
    ];

    frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), inner);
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
            project: session.to_string(),
            title: name.to_string(),
            display_title: name.to_string(),
            pid: 1000,
            session_id: None,
            session_name: Some(name.to_string()),
            started_at: None,
            agent_role: None,
            status_updated_at: None,
            window_activity: None,
            alternate_screen: false,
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
    fn renders_clean_deduplicated_list_styled_footer_and_ansi_colors() {
        let mut agent1 = make_agent(
            "%37",
            "work",
            4,
            AgentKind::Claude,
            AgentStatus::Waiting,
            "Fix sidebar",
        );
        agent1.project = "keyboard".to_string();
        agent1.message = Some("Approve bash?".to_string());
        let mut agent2 = make_agent(
            "%7",
            "work",
            2,
            AgentKind::Agy,
            AgentStatus::Unknown,
            "jeesh",
        );
        agent2.project = "jeesh".to_string();

        let mut state = AppState::from_agents(vec![agent2, agent1]);
        state.set_preview("\x1b[32mGREEN_OK\x1b[0m plain text\n".to_string());

        let buf = render_to_buffer(&state, 110, 24);
        let text = buffer_text(&buf);

        // Recent mode: sidebar leads with display_title and dim project/agent metadata (no session:window).
        assert!(text.contains("Agents · 2 · 1 ready · recent"));
        assert!(text.contains("▎ ● Fix sidebar · keyboard"));
        assert!(text.contains("· jeesh · agy"));
        assert!(!text.contains("▎ ● Fix sidebar work:4"));
        // Preview title bar and prompt bar retain session:window for tmux jump context.
        assert!(text.contains("claude · ready · work:4 · Fix sidebar"));
        assert!(text.contains("Approve bash?"));
        assert!(text.contains("GREEN_OK plain text"));
        assert!(text.contains("Press i to prompt work:4 (Fix sidebar)..."));

        // Project-grouped mode groups by cwd-derived project name (not tmux_session "work")
        // and omits session:window in sidebar rows.
        state.set_sort_mode(SortMode::Project);
        let project_text = buffer_text(&render_to_buffer(&state, 110, 24));
        assert!(project_text.contains("Agents · 2 · 1 ready · project"));
        assert!(project_text.contains("keyboard · 1 · 1 ready"));
        assert!(project_text.contains("jeesh · 1"));
        assert!(project_text.contains("▎ ● Fix sidebar · claude"));
        assert!(project_text.contains("· jeesh · agy"));

        // No raw pane IDs, noisy `unknown` text, or square-bracket UI clutter.
        assert!(!text.contains("%37"), "raw pane id leaked:\n{text}");
        assert!(!text.contains("%7"), "raw pane id leaked:\n{text}");
        assert!(!text.contains("unknown"), "noisy unknown leaked:\n{text}");
        assert!(
            !text.contains("jeesh · jeesh"),
            "duplicate project label:\n{text}"
        );
        assert!(!text.contains('['), "stray bracket in UI:\n{text}");

        // Selected row uses crisp cyan left-bar marker without DarkGray bg clash.
        let marker_cell = (0..buf.area().height).find_map(|y| {
            (0..buf.area().width).find_map(|x| {
                let cell = &buf[(x, y)];
                (cell.symbol() == "▎").then_some(cell)
            })
        });
        let cell = marker_cell.expect("expected selected marker ▎");
        assert_eq!(cell.fg, Color::Cyan);
        assert_ne!(cell.bg, Color::DarkGray);

        // Footer styles keys (Cyan+Bold) differently from labels (Gray).
        let footer_y = buf.area().height - 1;
        let has_cyan_key = (0..buf.area().width).any(|x| {
            buf[(x, footer_y)].fg == Color::Cyan
                && buf[(x, footer_y)].modifier.contains(Modifier::BOLD)
        });
        let has_gray_label = (0..buf.area().width).any(|x| buf[(x, footer_y)].fg == Color::Gray);
        assert!(
            has_cyan_key && has_gray_label,
            "expected two-tone footer hints"
        );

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
        assert!(!text.contains("Agents · 1"));
        assert!(text.contains("· full"));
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

        // Scrolling up reveals older lines and shows the scroll indicator in the title.
        state.handle_key_event(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
        state.handle_key_event(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
        state.handle_key_event(KeyEvent::new(KeyCode::PageUp, KeyModifiers::NONE));
        let scrolled_buf = render_to_buffer(&state, 90, 14);
        let scrolled_text = buffer_text(&scrolled_buf);
        assert!(
            scrolled_text.contains("line-01"),
            "scrolling up should reveal top history line:\n{scrolled_text}"
        );
        assert!(
            scrolled_text.contains("(G live)"),
            "expected scroll indicator in preview title:\n{scrolled_text}"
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
        assert!(text.contains("Prompt · jeesh:3 (main)"));
        assert!(text.contains("› run tests"));
        assert!(text.contains("Enter send"));

        state.set_error("pane not found");
        let buf_err = render_to_buffer(&state, 100, 18);
        let text_err = buffer_text(&buf_err);
        assert!(text_err.contains("Error pane not found"));
    }

    #[test]
    fn empty_state_renders_helpful_empty_message() {
        let state = AppState::new();
        let buf = render_to_buffer(&state, 90, 18);
        let text = buffer_text(&buf);
        assert!(text.contains("Agents · 0"));
        assert!(text.contains("No live agent panes."));
        assert!(text.contains("Press N to launch an agent,"));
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
        assert!(text.contains("● claude"));
        assert!(text.contains("○ agy"));
        assert!(text.contains("▎ dotfiles"));
        assert!(text.contains("jeesh"));
        assert!(text.contains("j/k session"));
    }

    #[test]
    fn confirm_kill_modal_renders_target_pane_and_confirmation_hints() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%12",
            "jeesh",
            3,
            AgentKind::Claude,
            AgentStatus::Idle,
            "fix-auth",
        )]);
        state.handle_key_event(KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE));

        let buf = render_to_buffer(&state, 100, 20);
        let text = buffer_text(&buf);
        assert!(text.contains("Close Pane"), "missing modal title:\n{text}");
        assert!(
            text.contains("Close claude in jeesh:3 (fix-auth) [%12]?"),
            "missing target details:\n{text}"
        );
        assert!(text.contains("y / Enter"), "missing confirm cue:\n{text}");
        assert!(text.contains("n / Esc"), "missing cancel cue:\n{text}");
        assert!(
            text.contains("y/Enter close pane"),
            "missing footer hint:\n{text}"
        );
    }

    #[test]
    fn normal_footer_fits_at_120_cols_and_truncates_cleanly_at_narrow_widths() {
        let state = AppState::from_agents(vec![make_agent(
            "%1",
            "jeesh",
            1,
            AgentKind::Claude,
            AgentStatus::Waiting,
            "approve-cmd",
        )]);

        let wide = render_to_buffer(&state, 120, 12);
        let wide_footer = buffer_text(&wide)
            .lines()
            .last()
            .unwrap_or_default()
            .trim_end()
            .to_string();
        assert!(
            wide_footer.contains("1-9 pick")
                && wide_footer.contains("J/K menu")
                && wide_footer.contains("q quit"),
            "expected all normal hints to fit at 120 cols:\n{wide_footer}"
        );

        let narrow = render_to_buffer(&state, 70, 12);
        let narrow_footer = buffer_text(&narrow)
            .lines()
            .last()
            .unwrap_or_default()
            .trim_end()
            .to_string();
        assert!(
            narrow_footer.contains("1-9 pick") && narrow_footer.contains("J/K menu"),
            "expected menu hints to remain visible at 70 cols:\n{narrow_footer}"
        );
        // Should end on a complete label, never a half-clipped word.
        assert!(
            narrow_footer.ends_with("stop")
                || narrow_footer.ends_with("sort")
                || narrow_footer.ends_with("menu"),
            "expected clean whole-hint boundary at 70 cols:\n{narrow_footer}"
        );
    }

    #[test]
    fn multiline_prompt_renders_continuation_markers_and_prompt_hints() {
        let mut state = AppState::from_agents(vec![make_agent(
            "%5",
            "jeesh",
            1,
            AgentKind::Claude,
            AgentStatus::Idle,
            "refactor",
        )]);
        state.handle_key_event(KeyEvent::new(KeyCode::Char('i'), KeyModifiers::NONE));
        for ch in "line one".chars() {
            state.handle_key_event(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE));
        }
        state.handle_key_event(KeyEvent::new(KeyCode::Enter, KeyModifiers::SHIFT));
        for ch in "line two".chars() {
            state.handle_key_event(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE));
        }

        let buf = render_to_buffer(&state, 100, 18);
        let text = buffer_text(&buf);
        assert!(
            text.contains("› line one"),
            "missing first prompt line:\n{text}"
        );
        assert!(
            text.contains("· line two"),
            "missing continuation prompt line:\n{text}"
        );
        assert!(
            text.contains("C-j/S-Enter newline") && text.contains("↑/↓ history"),
            "missing multiline/history hints:\n{text}"
        );
    }
}
