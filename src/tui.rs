use std::{io, time::Duration};

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode};
use ratatui::{
    Terminal,
    layout::{Constraint, Layout},
    prelude::CrosstermBackend,
    style::{Modifier, Style},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState},
};

use crate::{app::App, utils};

pub fn run(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> Result<()> {
    let mut app = App::new();
    loop {
        if app.last_refresh().elapsed() >= Duration::from_secs(1) {
            app.refresh();
        }

        terminal.draw(|f| draw(f, &app))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if !key.is_press() {
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Down | KeyCode::Char('j') => app.next(),
                    KeyCode::Up | KeyCode::Char('k') => app.previous(),
                    KeyCode::Char('r') => app.refresh(),
                    _ => {}
                }
            }
        }
    }
    Ok(())
}

fn draw(frame: &mut ratatui::Frame<'_>, app: &App) {
    let chunks = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([
            Constraint::Min(10),
            Constraint::Length(8),
            Constraint::Length(7),
            Constraint::Length(1),
        ])
        .split(frame.area());

    draw_process_table(frame, app, chunks[0]);
    draw_connections_table(frame, app, chunks[1]);
    draw_detail(frame, app, chunks[2]);

    let help = Paragraph::new("↑/k: up  ↓/j: down  r: refresh  q/Esc: quit");
    frame.render_widget(help, chunks[3]);
}

fn draw_process_table(frame: &mut ratatui::Frame<'_>, app: &App, area: ratatui::layout::Rect) {
    let header = Row::new(vec![
        Cell::from("PID"),
        Cell::from("Name"),
        Cell::from("CPU%"),
        Cell::from("Memory"),
        Cell::from("Exe Path"),
    ])
    .style(Style::default().add_modifier(Modifier::BOLD));

    let rows = app.rows().iter().map(|p| {
        Row::new(vec![
            Cell::from(p.pid.clone()),
            Cell::from(p.name.clone()),
            Cell::from(format!("{:.1}", p.cpu)),
            Cell::from(utils::format::format_bytes(p.memory_bytes)),
            Cell::from(p.exe_path.clone()),
        ])
    });

    let table = Table::new(
        rows,
        [
            Constraint::Length(8),
            Constraint::Length(28),
            Constraint::Length(8),
            Constraint::Length(12),
            Constraint::Min(30),
        ],
    )
    .header(header)
    .block(Block::default().title("Processes").borders(Borders::ALL))
    .row_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

    let mut state = TableState::default();
    if !app.rows().is_empty() {
        state.select(Some(app.selected()));
    }

    frame.render_stateful_widget(table, area, &mut state);
}

fn draw_connections_table(frame: &mut ratatui::Frame<'_>, app: &App, area: ratatui::layout::Rect) {
    let title = if let Some(p) = app.selected_process() {
        format!("Connections for PID {} ({})", p.pid, p.name)
    } else {
        "Connections".to_string()
    };
    let header = Row::new(vec![
        Cell::from("Proto"),
        Cell::from("Local"),
        Cell::from("Remote"),
        Cell::from("State"),
    ])
    .style(Style::default().add_modifier(Modifier::BOLD));

    let rows: Vec<Row> = if app.connections().is_empty() {
        vec![Row::new(vec![
            Cell::from("-"),
            Cell::from("-"),
            Cell::from("no active socket"),
            Cell::from("-"),
        ])]
    } else {
        app.connections()
            .iter()
            .map(|c| {
                Row::new(vec![
                    Cell::from(c.proto.clone()),
                    Cell::from(c.local.clone()),
                    Cell::from(c.remote.clone()),
                    Cell::from(c.state.clone()),
                ])
            })
            .collect()
    };

    let table = Table::new(
        rows,
        [
            Constraint::Length(8),
            Constraint::Length(32),
            Constraint::Length(32),
            Constraint::Length(16),
        ],
    )
    .header(header)
    .block(Block::default().title(title).borders(Borders::ALL));

    frame.render_widget(table, area);
}

fn draw_detail(frame: &mut ratatui::Frame<'_>, app: &App, area: ratatui::layout::Rect) {
    let detail_text = if let Some(p) = app.selected_process() {
        let error = app
            .last_error()
            .as_ref()
            .map(|e| format!("\nNetstat error: {e}"))
            .unwrap_or_default();

        format!(
            "PID: {}\nName: {}\nCPU: {:.1}%\nMemory: {}\nExe: {}{}",
            p.pid,
            p.name,
            p.cpu,
            utils::format::format_bytes(p.memory_bytes),
            p.exe_path,
            error,
        )
    } else {
        "No process selected".to_string()
    };

    let detail =
        Paragraph::new(detail_text).block(Block::default().title("Detail").borders(Borders::ALL));

    frame.render_widget(detail, area);
}
