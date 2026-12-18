use crate::tui::app::{TuiApp, View};
use crate::tui::panels::*;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    Frame,
};

pub fn draw(f: &mut Frame, app: &TuiApp) {
    let area = f.area();

    // Main layout with header
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(1), Constraint::Min(0)])
        .split(area);

    // Global header
    let header = draw_header(app);
    f.render_widget(header, chunks[0]);

    // Main content
    match app.view {
        View::MainMenu => draw_main_menu(f, app, chunks[1]),
        View::Radar => draw_radar(f, app, chunks[1]),
        View::Commits => draw_commits(f, app, chunks[1]),
        View::Compare => draw_compare(f, app, chunks[1]),
        View::Diff => draw_diff(f, app, chunks[1]),
        View::Checks => draw_checks(f, app, chunks[1]),
        View::Explain => draw_explain(f, app, chunks[1]),
        View::Review => draw_review(f, app, chunks[1]),
        View::Export => draw_export(f, app, chunks[1]),
        View::History => draw_history(f, app, chunks[1]),
        View::Help => draw_help(f, app, chunks[1]),
        View::Settings => draw_settings(f, app, chunks[1]),
    }

    // Overlay popups
    if let Some(error) = &app.error_message {
        draw_error_popup(f, error, area);
    } else if let Some(status) = &app.status_message {
        draw_status_popup(f, status, area);
    }
}

fn draw_header<'a>(app: &TuiApp) -> ratatui::widgets::Paragraph<'a> {
    let view_name = match app.view {
        View::MainMenu => "MENÚ",
        View::Radar => "RADAR",
        View::Commits => "COMMITS",
        View::Compare => "COMPARE",
        View::Diff => "DIFF",
        View::Checks => "CHECKS",
        View::Explain => "EXPLICAR",
        View::Review => "REVIEW",
        View::Export => "EXPORT",
        View::History => "HISTORIAL",
        View::Help => "AYUDA",
        View::Settings => "CONFIG",
    };

    let repo_name = app.repo.file_name().unwrap_or_default().to_string_lossy();

    let text = format!(
        " lupa | {} | {} ",
        view_name,
        if repo_name.is_empty() {
            "."
        } else {
            &repo_name
        }
    );

    ratatui::widgets::Paragraph::new(text)
        .style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(ratatui::style::Modifier::BOLD),
        )
        .alignment(ratatui::layout::Alignment::Center)
}
