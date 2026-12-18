use crate::tui::app::TuiApp;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

pub fn draw_main_menu(f: &mut Frame, _app: &TuiApp, area: Rect) {
    let block = Block::default()
        .title(" lupa — Radar local ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::Cyan));

    let items = vec![
        ListItem::new(Line::from(vec![
            Span::styled(
                "1. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Radar — ficha del repo (lenguajes, manifiestos, git, riesgos, mapa)"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "2. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Commits — lista de commits recientes"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "3. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Compare — comparar dos refs (archivos cambiados)"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "4. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Diff — diff unificado entre refs"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "5. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(
                "Checks — chequeos deterministas (secretos, TODO, archivos grandes, lockfile)",
            ),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "6. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Explicar — dossier + consentimiento → IA local"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "7. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Review — checks + IA sobre diff"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "8. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Export — resumen PR en Markdown"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "9. ",
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("Historial — ledger de sesiones"),
        ])),
        ListItem::new(Line::from("")),
        ListItem::new(Line::from(vec![
            Span::styled(
                "h",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" — Ayuda"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "s",
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" — Configuración"),
        ])),
        ListItem::new(Line::from(vec![
            Span::styled(
                "q",
                Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
            ),
            Span::raw(" — Salir"),
        ])),
    ];

    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("► ");

    let mut state = ListState::default();
    state.select(Some(0));
    f.render_stateful_widget(list, area, &mut state);
}

pub fn draw_radar(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    // Header
    let header = if let Some(card) = &app.radar_card {
        Paragraph::new(format!(
            "{} · rama {} · commit {} · {} commits · {}",
            card.repo_id,
            card.facts.git.branch,
            &card.facts.git.head,
            card.facts.git.commit_count,
            if card.from_cache {
                "cache HIT"
            } else {
                "cache MISS"
            }
        ))
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::BOTTOM))
    } else {
        Paragraph::new("Cargando radar...")
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::BOTTOM))
    };
    f.render_widget(header, chunks[0]);

    // Content
    if let Some(card) = &app.radar_card {
        let text = radar_to_text(card);
        let paragraph = Paragraph::new(text)
            .style(Style::default().fg(Color::White))
            .wrap(Wrap { trim: false })
            .block(
                Block::default()
                    .title(" Ficha Radar ")
                    .borders(Borders::ALL),
            );
        f.render_widget(paragraph, chunks[1]);
    } else {
        let paragraph = Paragraph::new("No hay datos de radar")
            .style(Style::default().fg(Color::Gray))
            .block(
                Block::default()
                    .title(" Ficha Radar ")
                    .borders(Borders::ALL),
            );
        f.render_widget(paragraph, chunks[1]);
    }

    // Footer
    let footer = Paragraph::new("r: recargar | c: ver historial | Esc/q: volver")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[2]);
}

fn radar_to_text(card: &crate::domain::RadarCard) -> String {
    let mut out = String::new();
    let facts = &card.facts;

    out.push_str("=== LENGUAJES ===\n");
    for lang in &facts.languages {
        out.push_str(&format!("  • {}\n", lang.text));
        for ev in &lang.evidence {
            out.push_str(&format!("    📄 {}:{}\n", ev.path, ev.line.unwrap_or(0)));
        }
    }

    out.push_str("\n=== MANIFIESTOS ===\n");
    for m in &facts.manifests {
        out.push_str(&format!("  • {} ({}:{})\n", m.kind, m.path, m.line));
    }

    if let Some(license) = &facts.license {
        out.push_str(&format!("\n=== LICENCIA ===\n  • {}\n", license.text));
    }

    out.push_str("\n=== COMANDOS DE ARRANQUE ===\n");
    for cmd in &facts.start_commands {
        out.push_str(&format!("  • {}\n", cmd.text));
    }

    out.push_str(&format!(
        "\n=== GIT ===\n  rama: {}\n  HEAD: {}\n  último: {}\n  commits: {}\n  dirty: {}\n",
        facts.git.branch,
        facts.git.head,
        facts.git.last_commit_subject,
        facts.git.commit_count,
        facts.git.dirty
    ));

    out.push_str("\n=== TESTS ===\n");
    if facts.tests_detected.is_empty() {
        out.push_str("  (no detectados)\n");
    } else {
        for t in &facts.tests_detected {
            out.push_str(&format!("  • {}\n", t.text));
        }
    }

    out.push_str("\n=== CI ===\n");
    if facts.ci_detected.is_empty() {
        out.push_str("  (no detectado)\n");
    } else {
        for c in &facts.ci_detected {
            out.push_str(&format!("  • {}\n", c.text));
        }
    }

    out.push_str("\n=== RIESGOS ===\n");
    if facts.risks.is_empty() {
        out.push_str("  (ninguno)\n");
    } else {
        for r in &facts.risks {
            out.push_str(&format!(
                "  • [{}] {} (sev: {:?})\n",
                r.kind.label(),
                r.message,
                r.severity
            ));
            for ev in &r.evidence {
                out.push_str(&format!("    📄 {}:{}\n", ev.path, ev.line.unwrap_or(0)));
            }
        }
    }

    out.push_str("\n=== MAPA DE CARPETAS ===\n");
    if facts.folder_map.is_empty() {
        out.push_str("  (vacío)\n");
    } else {
        for f in &facts.folder_map {
            out.push_str(&format!("  • {} — {}\n", f.path, f.note));
        }
    }

    out.push_str(&format!("\n=== HUELLA ===\n  {}\n", card.fingerprint));
    out.push_str(&format!("Generado: {}\n", card.generated_at));

    out
}

pub fn draw_commits(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    let items: Vec<ListItem> = app
        .commits
        .iter()
        .map(|c| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{} ", c.short_hash),
                    Style::default().fg(Color::Yellow),
                ),
                Span::raw(&c.subject),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().title(" Commits ").borders(Borders::ALL))
        .style(Style::default().fg(Color::White));
    f.render_widget(list, chunks[0]);

    let footer = Paragraph::new("r: recargar | Esc/q: volver")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[1]);
}

pub fn draw_compare(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    // Input area
    let input_block = Block::default()
        .title(" Comparar refs ")
        .borders(Borders::ALL);
    let inner = input_block.inner(chunks[0]);
    f.render_widget(input_block, chunks[0]);

    let input_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let from_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingFrom) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let to_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingTo) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let from_text = format!(
        "From: {}",
        if app.from_ref.is_empty() {
            "<ref>"
        } else {
            &app.from_ref
        }
    );
    let to_text = format!(
        "To:   {}",
        if app.to_ref.is_empty() {
            "<ref>"
        } else {
            &app.to_ref
        }
    );

    f.render_widget(Paragraph::new(from_text).style(from_style), input_layout[0]);
    f.render_widget(Paragraph::new(to_text).style(to_style), input_layout[1]);
    f.render_widget(
        Paragraph::new("f: editar from | t: editar to | Enter: comparar")
            .style(Style::default().fg(Color::DarkGray)),
        input_layout[2],
    );

    // Results
    let items: Vec<ListItem> = app
        .compare_files
        .iter()
        .map(|f| ListItem::new(Line::from(Span::raw(f))))
        .collect();

    let list = List::new(items).block(
        Block::default()
            .title(" Archivos cambiados ")
            .borders(Borders::ALL),
    );
    f.render_widget(list, chunks[1]);

    // Footer
    let footer = Paragraph::new("Esc/q: volver")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[2]);
}

pub fn draw_diff(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    // Input area (same as compare)
    let input_block = Block::default().title(" Diff refs ").borders(Borders::ALL);
    let inner = input_block.inner(chunks[0]);
    f.render_widget(input_block, chunks[0]);

    let input_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let from_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingFrom) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let to_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingTo) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let from_text = format!(
        "From: {}",
        if app.from_ref.is_empty() {
            "<ref>"
        } else {
            &app.from_ref
        }
    );
    let to_text = format!(
        "To:   {}",
        if app.to_ref.is_empty() {
            "<ref>"
        } else {
            &app.to_ref
        }
    );

    f.render_widget(Paragraph::new(from_text).style(from_style), input_layout[0]);
    f.render_widget(Paragraph::new(to_text).style(to_style), input_layout[1]);
    f.render_widget(
        Paragraph::new("f: editar from | t: editar to | Enter: diff")
            .style(Style::default().fg(Color::DarkGray)),
        input_layout[2],
    );

    // Diff output
    let paragraph = Paragraph::new(app.diff_output.clone())
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .block(Block::default().title(" Diff ").borders(Borders::ALL));
    f.render_widget(paragraph, chunks[1]);

    // Footer
    let footer = Paragraph::new("Esc/q: volver")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[2]);
}

pub fn draw_checks(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    // Input area
    let input_block = Block::default()
        .title(" Checks refs ")
        .borders(Borders::ALL);
    let inner = input_block.inner(chunks[0]);
    f.render_widget(input_block, chunks[0]);

    let input_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let from_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingFrom) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let to_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingTo) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let from_text = format!(
        "From: {}",
        if app.from_ref.is_empty() {
            "<ref>"
        } else {
            &app.from_ref
        }
    );
    let to_text = format!(
        "To:   {}",
        if app.to_ref.is_empty() {
            "<ref>"
        } else {
            &app.to_ref
        }
    );

    f.render_widget(Paragraph::new(from_text).style(from_style), input_layout[0]);
    f.render_widget(Paragraph::new(to_text).style(to_style), input_layout[1]);
    f.render_widget(
        Paragraph::new("f: editar from | t: editar to | Enter: checks")
            .style(Style::default().fg(Color::DarkGray)),
        input_layout[2],
    );

    // Findings
    let items: Vec<ListItem> = if app.checks_findings.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "sin hallazgos deterministas",
            Style::default().fg(Color::Green),
        )))]
    } else {
        app.checks_findings
            .iter()
            .map(|f| {
                let line = f.line.map(|n| n.to_string()).unwrap_or_default();
                ListItem::new(Line::from(vec![
                    Span::styled(format!("{} ", f.message), Style::default().fg(Color::Red)),
                    Span::styled(format!("{} ", f.path), Style::default().fg(Color::Cyan)),
                    Span::styled(line, Style::default().fg(Color::DarkGray)),
                ]))
            })
            .collect()
    };

    let list = List::new(items).block(Block::default().title(" Hallazgos ").borders(Borders::ALL));
    f.render_widget(list, chunks[1]);

    // Footer
    let footer = Paragraph::new("Esc/q: volver")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[2]);
}

pub fn draw_explain(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    // Preview or result
    let content = if let Some(result) = &app.explanation_result {
        result.clone()
    } else if let Some(preview) = &app.explanation_preview {
        format!(
            "=== DOSSIER (redactado) ===\n{}\n\n=== TOKEN ===\n{}\n\nPresiona 'y' para consentir y enviar, 'n' para cancelar",
            preview.dossier, preview.token
        )
    } else {
        "Cargando vista previa... (p: recargar)".to_string()
    };

    let paragraph = Paragraph::new(content)
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(" Explicación con IA ")
                .borders(Borders::ALL),
        );
    f.render_widget(
        paragraph,
        chunks[0..2]
            .iter()
            .cloned()
            .reduce(|a, b| a.union(b))
            .unwrap_or(chunks[0]),
    );

    // Footer
    let footer_text = if app.explanation_result.is_some() {
        "Explicación completada. Esc/q: volver"
    } else if app.explanation_preview.is_some() {
        "p: recargar preview | y: consentir y enviar | n: cancelar | Esc/q: volver"
    } else {
        "p: cargar preview | Esc/q: volver"
    };
    let footer = Paragraph::new(footer_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[2]);
}

pub fn draw_review(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(0),
            Constraint::Length(10),
            Constraint::Length(3),
        ])
        .split(area);

    // Input area
    let input_block = Block::default()
        .title(" Review refs ")
        .borders(Borders::ALL);
    let inner = input_block.inner(chunks[0]);
    f.render_widget(input_block, chunks[0]);

    let input_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let from_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingFrom) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let to_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingTo) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let from_text = format!(
        "From: {}",
        if app.from_ref.is_empty() {
            "<ref>"
        } else {
            &app.from_ref
        }
    );
    let to_text = format!(
        "To:   {}",
        if app.to_ref.is_empty() {
            "<ref>"
        } else {
            &app.to_ref
        }
    );

    f.render_widget(Paragraph::new(from_text).style(from_style), input_layout[0]);
    f.render_widget(Paragraph::new(to_text).style(to_style), input_layout[1]);
    f.render_widget(
        Paragraph::new("f: editar from | t: editar to | Enter: review")
            .style(Style::default().fg(Color::DarkGray)),
        input_layout[2],
    );

    // Deterministic findings
    let items: Vec<ListItem> = if app.review_findings.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "sin hallazgos deterministas",
            Style::default().fg(Color::Green),
        )))]
    } else {
        app.review_findings
            .iter()
            .map(|f| {
                let line = f.line.map(|n| n.to_string()).unwrap_or_default();
                ListItem::new(Line::from(vec![
                    Span::styled(format!("{} ", f.message), Style::default().fg(Color::Red)),
                    Span::styled(format!("{} ", f.path), Style::default().fg(Color::Cyan)),
                    Span::styled(line, Style::default().fg(Color::DarkGray)),
                ]))
            })
            .collect()
    };

    let list = List::new(items).block(
        Block::default()
            .title(" Hallazgos deterministas ")
            .borders(Borders::ALL),
    );
    f.render_widget(list, chunks[1]);

    // AI review
    let ai_content = app.review_ai.clone().unwrap_or_default();
    let ai_paragraph = Paragraph::new(ai_content)
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .block(Block::default().title(" Review IA ").borders(Borders::ALL));
    f.render_widget(ai_paragraph, chunks[2]);

    // Footer
    let footer = Paragraph::new("Esc/q: volver")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[3]);
}

pub fn draw_export(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(area);

    // Input area
    let input_block = Block::default()
        .title(" Export refs ")
        .borders(Borders::ALL);
    let inner = input_block.inner(chunks[0]);
    f.render_widget(input_block, chunks[0]);

    let input_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .split(inner);

    let from_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingFrom) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let to_style = if matches!(app.input_mode, crate::tui::app::InputMode::EditingTo) {
        Style::default().fg(Color::Yellow).bg(Color::DarkGray)
    } else {
        Style::default().fg(Color::White)
    };

    let from_text = format!(
        "From: {}",
        if app.from_ref.is_empty() {
            "<ref>"
        } else {
            &app.from_ref
        }
    );
    let to_text = format!(
        "To:   {}",
        if app.to_ref.is_empty() {
            "<ref>"
        } else {
            &app.to_ref
        }
    );

    f.render_widget(Paragraph::new(from_text).style(from_style), input_layout[0]);
    f.render_widget(Paragraph::new(to_text).style(to_style), input_layout[1]);
    f.render_widget(
        Paragraph::new("f: editar from | t: editar to | Enter: exportar")
            .style(Style::default().fg(Color::DarkGray)),
        input_layout[2],
    );

    // Markdown output
    let paragraph = Paragraph::new(app.export_markdown.clone())
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(" Markdown PR ")
                .borders(Borders::ALL),
        );
    f.render_widget(paragraph, chunks[1]);

    // Footer
    let footer = Paragraph::new("Esc/q: volver")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[2]);
}

pub fn draw_history(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(3)])
        .split(area);

    let items: Vec<ListItem> = if app.history_entries.is_empty() {
        vec![ListItem::new(Line::from(Span::styled(
            "sin actividad todavía",
            Style::default().fg(Color::Gray),
        )))]
    } else {
        app.history_entries
            .iter()
            .rev()
            .map(|e| {
                ListItem::new(Line::from(vec![
                    Span::styled(
                        format!("[{}] ", e.action),
                        Style::default().fg(Color::Yellow),
                    ),
                    Span::raw(&e.detail),
                ]))
            })
            .collect()
    };

    let list = List::new(items).block(
        Block::default()
            .title(" Historial (más reciente primero) ")
            .borders(Borders::ALL),
    );
    f.render_widget(list, chunks[0]);

    let footer = Paragraph::new("r: recargar | Esc/q: volver")
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::TOP));
    f.render_widget(footer, chunks[1]);
}

pub fn draw_help(f: &mut Frame, _app: &TuiApp, area: Rect) {
    let text = r#"
=== AYUDA lupa TUI ===

NAVEGACIÓN GLOBAL:
  1-9    Cambiar de vista
  h      Mostrar esta ayuda
  s      Configuración
  q/Esc  Volver / Salir

VISTAS:
  1 Radar       Ficha completa del repo (caché, git, riesgos, mapa)
  2 Commits     Lista de commits recientes
  3 Compare     Comparar dos refs (f/t para editar, Enter para ejecutar)
  4 Diff        Diff unificado entre refs
  5 Checks      Chequeos deterministas (secretos, TODO, lockfile, archivos grandes)
  6 Explicar    Dossier + consentimiento (y/n) → IA local
  7 Review      Checks + IA sobre diff
  8 Export      Resumen PR en Markdown
  9 Historial   Ledger de sesiones (append-only)

EDICIÓN DE REFS (Compare/Diff/Checks/Review/Export):
  f      Editar ref 'from'
  t      Editar ref 'to'
  Enter  Confirmar y ejecutar
  Esc    Cancelar edición

EXPLICAR:
  p      Recargar vista previa del dossier
  y      Consentir y enviar a IA local
  n      Cancelar

TAREAS EN SEGUNDO PLANO:
  - La caché del Radar se refresca automáticamente cada 5s
  - El historial se actualiza tras cada acción

ATAJOS DE TECLADO:
  Ctrl+q  Salir inmediato desde cualquier vista
"#;

    let paragraph = Paragraph::new(text)
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .block(Block::default().title(" Ayuda ").borders(Borders::ALL));
    f.render_widget(paragraph, area);
}

pub fn draw_settings(f: &mut Frame, app: &TuiApp, area: Rect) {
    let text = format!(
        r#"
=== CONFIGURACIÓN ===

Repo: {}
Data dir: {}

Variables de entorno:
  LUPA_DATA_DIR        = {:?}
  LUPA_FREELLMAPI_KEY  = {}

Teclas:
  Esc/q  Volver
"#,
        app.repo.display(),
        app.data_dir.display(),
        std::env::var_os("LUPA_DATA_DIR"),
        if std::env::var("LUPA_FREELLMAPI_KEY").is_ok() {
            "***configurada***"
        } else {
            "no configurada"
        }
    );

    let paragraph = Paragraph::new(text)
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .title(" Configuración ")
                .borders(Borders::ALL),
        );
    f.render_widget(paragraph, area);
}

pub fn draw_error_popup(f: &mut Frame, message: &str, area: Rect) {
    let popup_area = centered_rect(60, 20, area);
    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(" Error ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::Red).bg(Color::Black));

    let paragraph = Paragraph::new(message)
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .block(block);

    f.render_widget(paragraph, popup_area);
}

pub fn draw_status_popup(f: &mut Frame, message: &str, area: Rect) {
    let popup_area = centered_rect(60, 10, area);
    f.render_widget(Clear, popup_area);

    let block = Block::default()
        .title(" Estado ")
        .borders(Borders::ALL)
        .style(Style::default().fg(Color::Green).bg(Color::Black));

    let paragraph = Paragraph::new(message)
        .style(Style::default().fg(Color::White))
        .wrap(Wrap { trim: false })
        .block(block);

    f.render_widget(paragraph, popup_area);
}

fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
