use crate::cache;
use crate::checks::CheckFinding;
use crate::domain::CommitInfo;
use crate::dossier;
use crate::errors::LupaError;
use crate::explanation::{explain_cached, Consent};
use crate::git::GitProvider;
use crate::ledger;
use crate::radar;
use crate::review::MAX_DOSSIER_CHARS;
use crate::strict;
use crate::summary;
use crate::tui::events::Event;
use crate::tui::ui::draw;
use crate::web::config::WebConfig;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    MainMenu,
    Radar,
    Commits,
    Compare,
    Diff,
    Checks,
    Explain,
    Review,
    Export,
    History,
    Settings,
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    EditingFrom,
    EditingTo,
    ConfirmingConsent,
}

pub struct TuiApp {
    pub repo: PathBuf,
    pub data_dir: PathBuf,
    pub config: WebConfig,
    pub git: GitProvider,
    pub view: View,
    pub input_mode: InputMode,
    pub from_ref: String,
    pub to_ref: String,
    pub editing_field: EditingField,
    pub status_message: Option<String>,
    pub error_message: Option<String>,
    pub radar_card: Option<crate::domain::RadarCard>,
    pub commits: Vec<CommitInfo>,
    pub compare_files: Vec<String>,
    pub diff_output: String,
    pub checks_findings: Vec<CheckFinding>,
    pub explanation_preview: Option<ExplanationPreview>,
    pub explanation_result: Option<String>,
    pub review_findings: Vec<CheckFinding>,
    pub review_ai: Option<String>,
    pub export_markdown: String,
    pub history_entries: Vec<crate::ledger::LedgerEntry>,
    pub last_update: Instant,
    pub should_quit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditingField {
    From,
    To,
}

#[derive(Debug, Clone)]
pub struct ExplanationPreview {
    pub fingerprint: String,
    pub dossier: String,
    pub token: String,
}

impl TuiApp {
    pub fn new(repo: PathBuf, data_dir: PathBuf, config: WebConfig, git: GitProvider) -> Self {
        Self {
            repo,
            data_dir,
            config,
            git,
            view: View::MainMenu,
            input_mode: InputMode::Normal,
            from_ref: String::new(),
            to_ref: String::new(),
            editing_field: EditingField::From,
            status_message: None,
            error_message: None,
            radar_card: None,
            commits: Vec::new(),
            compare_files: Vec::new(),
            diff_output: String::new(),
            checks_findings: Vec::new(),
            explanation_preview: None,
            explanation_result: None,
            review_findings: Vec::new(),
            review_ai: None,
            export_markdown: String::new(),
            history_entries: Vec::new(),
            last_update: Instant::now(),
            should_quit: false,
        }
    }

    pub fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> Result<(), LupaError> {
        self.load_initial_data()?;

        loop {
            terminal.draw(|frame| draw(frame, self))?;

            if self.should_quit {
                break;
            }

            if let Event::Key(key) = crate::tui::events::read_event()? {
                self.handle_key(key);
            }

            // Auto-refresh radar cache check every 5 seconds
            if self.last_update.elapsed() > Duration::from_secs(5) {
                self.check_radar_cache();
                self.last_update = Instant::now();
            }
        }

        Ok(())
    }

    fn load_initial_data(&mut self) -> Result<(), LupaError> {
        self.load_radar()?;
        self.load_history()?;
        Ok(())
    }

    fn load_radar(&mut self) -> Result<(), LupaError> {
        let card = cache::load_or_build(&self.repo, &self.git, &self.data_dir, || {
            radar::build_card(&self.repo, &self.git)
        })?;
        self.radar_card = Some(card);
        Ok(())
    }

    fn load_history(&mut self) -> Result<(), LupaError> {
        self.history_entries = ledger::read(&self.data_dir).unwrap_or_default();
        Ok(())
    }

    fn check_radar_cache(&mut self) {
        if let View::Radar = self.view {
            let _ = self.load_radar();
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match self.input_mode {
            InputMode::Normal => self.handle_normal_key(key),
            InputMode::EditingFrom => self.handle_edit_from(key),
            InputMode::EditingTo => self.handle_edit_to(key),
            InputMode::ConfirmingConsent => self.handle_consent_confirm(key),
        }
    }

    fn handle_normal_key(&mut self, key: KeyEvent) {
        if key.kind != crossterm::event::KeyEventKind::Press {
            return;
        }

        match (self.view, key.code) {
            // Global quit (Ctrl+q)
            (_, KeyCode::Char('q')) if key.modifiers.contains(KeyModifiers::CONTROL) => {
                self.should_quit = true;
            }

            // Main menu navigation
            (View::MainMenu, KeyCode::Char('1')) => self.enter_radar(),
            (View::MainMenu, KeyCode::Char('2')) => self.enter_commits(),
            (View::MainMenu, KeyCode::Char('3')) => self.enter_compare(),
            (View::MainMenu, KeyCode::Char('4')) => self.enter_diff(),
            (View::MainMenu, KeyCode::Char('5')) => self.enter_checks(),
            (View::MainMenu, KeyCode::Char('6')) => self.enter_explain(),
            (View::MainMenu, KeyCode::Char('7')) => self.enter_review(),
            (View::MainMenu, KeyCode::Char('8')) => self.enter_export(),
            (View::MainMenu, KeyCode::Char('9')) => self.enter_history(),
            (View::MainMenu, KeyCode::Char('h')) => self.view = View::Help,
            (View::MainMenu, KeyCode::Char('s')) => self.view = View::Settings,
            (View::MainMenu, KeyCode::Char('q')) | (View::MainMenu, KeyCode::Esc) => {
                self.should_quit = true;
            }

            // Help/Settings back
            (View::Help, KeyCode::Esc)
            | (View::Help, KeyCode::Char('h'))
            | (View::Help, KeyCode::Char('q')) => {
                self.view = View::MainMenu;
            }
            (View::Settings, KeyCode::Esc)
            | (View::Settings, KeyCode::Char('s'))
            | (View::Settings, KeyCode::Char('q')) => {
                self.view = View::MainMenu;
            }

            // Other views: 'q' or Esc goes back to MainMenu
            (_, KeyCode::Char('q')) | (_, KeyCode::Esc) => {
                self.view = View::MainMenu;
            }

            // Sub-view navigation
            _ => self.handle_subview_key(key),
        }
    }

    fn handle_subview_key(&mut self, key: KeyEvent) {
        match self.view {
            View::Radar => self.handle_radar_key(key),
            View::Commits => self.handle_commits_key(key),
            View::Compare => self.handle_compare_key(key),
            View::Diff => self.handle_diff_key(key),
            View::Checks => self.handle_checks_key(key),
            View::Explain => self.handle_explain_key(key),
            View::Review => self.handle_review_key(key),
            View::Export => self.handle_export_key(key),
            View::History => self.handle_history_key(key),
            _ => {}
        }
    }

    fn handle_radar_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('r') => {
                if let Err(error) = self.load_radar() {
                    self.error_message = Some(error.to_string());
                }
            }
            KeyCode::Char('c') => {
                let _ = self.load_history();
            }
            _ => {}
        }
    }

    fn handle_commits_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('r') {
            if let Err(error) = self.load_commits() {
                self.error_message = Some(error.to_string());
            }
        }
    }

    fn handle_compare_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('f') => {
                self.input_mode = InputMode::EditingFrom;
                self.editing_field = EditingField::From;
            }
            KeyCode::Char('t') => {
                self.input_mode = InputMode::EditingTo;
                self.editing_field = EditingField::To;
            }
            KeyCode::Enter if !self.from_ref.is_empty() && !self.to_ref.is_empty() => {
                self.run_compare();
            }
            _ => {}
        }
    }

    fn handle_diff_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('f') => {
                self.input_mode = InputMode::EditingFrom;
                self.editing_field = EditingField::From;
            }
            KeyCode::Char('t') => {
                self.input_mode = InputMode::EditingTo;
                self.editing_field = EditingField::To;
            }
            KeyCode::Enter if !self.from_ref.is_empty() && !self.to_ref.is_empty() => {
                self.run_diff();
            }
            _ => {}
        }
    }

    fn handle_checks_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('f') => {
                self.input_mode = InputMode::EditingFrom;
                self.editing_field = EditingField::From;
            }
            KeyCode::Char('t') => {
                self.input_mode = InputMode::EditingTo;
                self.editing_field = EditingField::To;
            }
            KeyCode::Enter if !self.from_ref.is_empty() && !self.to_ref.is_empty() => {
                self.run_checks();
            }
            _ => {}
        }
    }

    fn handle_explain_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('p') => {
                let _ = self.load_explanation_preview();
            }
            KeyCode::Char('y') => {
                if self.explanation_preview.is_some() {
                    self.input_mode = InputMode::ConfirmingConsent;
                }
            }
            KeyCode::Char('n') => {
                self.explanation_preview = None;
                self.status_message = Some("Cancelado".to_string());
            }
            _ => {}
        }
    }

    fn handle_consent_confirm(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('y') | KeyCode::Enter => {
                self.run_explanation();
                self.input_mode = InputMode::Normal;
            }
            KeyCode::Char('n') | KeyCode::Esc => {
                self.input_mode = InputMode::Normal;
                self.status_message = Some("Consentimiento denegado".to_string());
            }
            _ => {}
        }
    }

    fn handle_review_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('f') => {
                self.input_mode = InputMode::EditingFrom;
                self.editing_field = EditingField::From;
            }
            KeyCode::Char('t') => {
                self.input_mode = InputMode::EditingTo;
                self.editing_field = EditingField::To;
            }
            KeyCode::Enter if !self.from_ref.is_empty() && !self.to_ref.is_empty() => {
                self.run_review();
            }
            _ => {}
        }
    }

    fn handle_export_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('f') => {
                self.input_mode = InputMode::EditingFrom;
                self.editing_field = EditingField::From;
            }
            KeyCode::Char('t') => {
                self.input_mode = InputMode::EditingTo;
                self.editing_field = EditingField::To;
            }
            KeyCode::Enter if !self.from_ref.is_empty() && !self.to_ref.is_empty() => {
                self.run_export();
            }
            _ => {}
        }
    }

    fn handle_history_key(&mut self, key: KeyEvent) {
        if key.code == KeyCode::Char('r') {
            self.load_history().ok();
        }
    }

    fn handle_edit_from(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c) => self.from_ref.push(c),
            KeyCode::Backspace => {
                self.from_ref.pop();
            }
            KeyCode::Enter => {
                self.input_mode = InputMode::EditingTo;
                self.editing_field = EditingField::To;
            }
            KeyCode::Esc => {
                self.input_mode = InputMode::Normal;
            }
            _ => {}
        }
    }

    fn handle_edit_to(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char(c) => self.to_ref.push(c),
            KeyCode::Backspace => {
                self.to_ref.pop();
            }
            KeyCode::Enter => {
                self.input_mode = InputMode::Normal;
                // Auto-run based on current view
                match self.view {
                    View::Compare => self.run_compare(),
                    View::Diff => self.run_diff(),
                    View::Checks => self.run_checks(),
                    View::Review => self.run_review(),
                    View::Export => self.run_export(),
                    _ => {}
                }
            }
            KeyCode::Esc => {
                self.input_mode = InputMode::Normal;
            }
            _ => {}
        }
    }

    // Action methods
    fn enter_radar(&mut self) {
        self.view = View::Radar;
        if let Err(error) = self.load_radar() {
            self.error_message = Some(error.to_string());
        }
    }

    fn enter_commits(&mut self) {
        self.view = View::Commits;
        if let Err(error) = self.load_commits() {
            self.error_message = Some(error.to_string());
        }
    }

    fn enter_compare(&mut self) {
        self.view = View::Compare;
        self.from_ref.clear();
        self.to_ref.clear();
    }

    fn enter_diff(&mut self) {
        self.view = View::Diff;
        self.from_ref.clear();
        self.to_ref.clear();
    }

    fn enter_checks(&mut self) {
        self.view = View::Checks;
        self.from_ref.clear();
        self.to_ref.clear();
    }

    fn enter_explain(&mut self) {
        self.view = View::Explain;
        self.explanation_preview = None;
        self.explanation_result = None;
        if let Err(error) = self.load_explanation_preview() {
            self.error_message = Some(error.to_string());
        }
    }

    fn enter_review(&mut self) {
        self.view = View::Review;
        self.from_ref.clear();
        self.to_ref.clear();
    }

    fn enter_export(&mut self) {
        self.view = View::Export;
        self.from_ref.clear();
        self.to_ref.clear();
    }

    fn enter_history(&mut self) {
        self.view = View::History;
        let _ = self.load_history();
    }

    fn load_commits(&mut self) -> Result<(), LupaError> {
        self.commits = self.git.list_commits()?;
        Ok(())
    }

    fn run_compare(&mut self) {
        match self.git.compare_refs(&self.from_ref, &self.to_ref) {
            Ok(files) => {
                self.compare_files = files;
                self.status_message = Some(format!(
                    "Comparación {}..{} completada",
                    self.from_ref, self.to_ref
                ));
            }
            Err(e) => self.error_message = Some(e.to_string()),
        }
    }

    fn run_diff(&mut self) {
        match self.git.diff_unified(&self.from_ref, &self.to_ref) {
            Ok(diff) => {
                self.diff_output = diff.render();
                self.status_message =
                    Some(format!("Diff {}..{} generado", self.from_ref, self.to_ref));
            }
            Err(e) => self.error_message = Some(e.to_string()),
        }
    }

    fn run_checks(&mut self) {
        match self.git.diff_unified(&self.from_ref, &self.to_ref) {
            Ok(diff) => match crate::checks::check_diff(&self.repo, &diff) {
                Ok(findings) => {
                    self.checks_findings = findings;
                    self.status_message = Some(format!(
                        "Checks {}..{} completados",
                        self.from_ref, self.to_ref
                    ));
                }
                Err(e) => self.error_message = Some(e.to_string()),
            },
            Err(e) => self.error_message = Some(e.to_string()),
        }
    }

    fn load_explanation_preview(&mut self) -> Result<(), LupaError> {
        let card = cache::load_or_build(&self.repo, &self.git, &self.data_dir, || {
            radar::build_card(&self.repo, &self.git)
        })?;
        let dossier = dossier::build(&card, MAX_DOSSIER_CHARS);
        let token = {
            use crate::evidence::hex;
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            hasher.update(b"lupa-web-explain-token-v1");
            for field in [&card.fingerprint, &dossier] {
                hasher.update((field.len() as u64).to_be_bytes());
                hasher.update(field.as_bytes());
            }
            hex(&hasher.finalize())
        };
        self.explanation_preview = Some(ExplanationPreview {
            fingerprint: card.fingerprint,
            dossier,
            token,
        });
        self.status_message = Some("Vista previa cargada".to_string());
        Ok(())
    }

    fn run_explanation(&mut self) {
        if let Some(preview) = &self.explanation_preview {
            let consent = Consent::for_dossier(&preview.dossier);
            match explain_cached(
                &self.data_dir,
                &preview.fingerprint,
                Some(consent),
                &preview.dossier,
                &crate::llm::tcp_transport,
            ) {
                Ok(text) => {
                    let validated =
                        strict::validate_text_with_dossier(&self.repo, &text, &preview.dossier);
                    let short: String = preview.fingerprint.chars().take(12).collect();
                    let detail = format!("explicación validada · huella {short}");
                    let _ = ledger::append(&self.data_dir, "explain", &detail);
                    self.explanation_result = Some(validated);
                    self.load_history().ok();
                    self.status_message = Some("Explicación completada".to_string());
                }
                Err(e) => {
                    self.error_message = Some(format!("Error: {}", e));
                }
            }
        }
    }

    fn run_review(&mut self) {
        match self.git.diff_unified(&self.from_ref, &self.to_ref) {
            Ok(diff) => {
                let dossier = crate::review::build_dossier(&diff, MAX_DOSSIER_CHARS);
                let consent = crate::explanation::Consent::for_dossier(&dossier);
                match crate::review::review_diff(
                    &self.repo,
                    &diff,
                    &dossier,
                    Some(consent),
                    &crate::llm::tcp_transport,
                ) {
                    Ok(review) => {
                        self.review_findings = review.findings;
                        self.review_ai = match review.ai {
                            crate::review::AiReview::Validated(text) => Some(text),
                            crate::review::AiReview::Unavailable => {
                                Some("IA no disponible".to_string())
                            }
                            crate::review::AiReview::Skipped => {
                                Some("IA omitida (sin consentimiento)".to_string())
                            }
                        };
                        self.status_message = Some(format!(
                            "Review {}..{} completada",
                            self.from_ref, self.to_ref
                        ));
                    }
                    Err(e) => self.error_message = Some(e.to_string()),
                }
            }
            Err(e) => self.error_message = Some(e.to_string()),
        }
    }

    fn run_export(&mut self) {
        match summary::build(&self.repo, &self.git, &self.from_ref, &self.to_ref) {
            Ok(built) => {
                let detail = crate::redaction::redact(&summary::ledger_detail(
                    &self.from_ref,
                    &self.to_ref,
                    &built,
                ));
                let _ = ledger::append(&self.data_dir, "export", &detail);
                self.export_markdown = built.markdown;
                self.load_history().ok();
                self.status_message = Some("Exportación completada".to_string());
            }
            Err(e) => self.error_message = Some(e.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::checks::{CheckFinding, CheckKind};
    use ratatui::backend::TestBackend;
    use ratatui::crossterm::event::KeyEventKind;
    use ratatui::Terminal;
    use std::path::Path;
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    struct Fixture {
        root: PathBuf,
        repo: PathBuf,
        data: PathBuf,
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    fn run_git(repo: &Path, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(repo)
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .status()
            .expect("git debe estar disponible");
        assert!(status.success(), "git {args:?} fallo");
    }

    fn fixture() -> Fixture {
        let id = NEXT.fetch_add(1, Ordering::SeqCst);
        let root = std::env::temp_dir().join(format!("lupa-tui-{}-{id}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let repo = root.join("repo");
        let data = root.join("data");
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        run_git(&repo, &["init", "-q"]);
        std::fs::write(
            repo.join("Cargo.toml"),
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n",
        )
        .unwrap();
        std::fs::write(repo.join("README.md"), "# demo\n\ncargo run\n").unwrap();
        run_git(&repo, &["add", "."]);
        run_git(&repo, &["commit", "-q", "-m", "init"]);
        run_git(&repo, &["branch", "base"]);
        std::fs::create_dir_all(repo.join("src")).unwrap();
        std::fs::write(
            repo.join("src/lib.rs"),
            "pub fn hola() {\n    // TODO: completar\n}\n",
        )
        .unwrap();
        run_git(&repo, &["add", "."]);
        run_git(&repo, &["commit", "-q", "-m", "feat: saludo"]);
        Fixture { root, repo, data }
    }

    fn build_app(fixture: &Fixture) -> TuiApp {
        let git = GitProvider::new(&fixture.repo).unwrap();
        let config = WebConfig {
            repo: fixture.repo.clone(),
            port: 7878,
            data_dir: fixture.data.clone(),
        };
        TuiApp::new(fixture.repo.clone(), fixture.data.clone(), config, git)
    }

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, KeyModifiers::NONE)
    }

    fn press(app: &mut TuiApp, c: char) {
        app.handle_key(key(KeyCode::Char(c)));
    }

    fn type_ref(app: &mut TuiApp, text: &str) {
        for c in text.chars() {
            press(app, c);
        }
        app.handle_key(key(KeyCode::Enter));
    }

    fn render(app: &TuiApp) -> String {
        let backend = TestBackend::new(110, 45);
        let mut terminal = Terminal::new(backend).unwrap();
        terminal
            .draw(|frame| crate::tui::ui::draw(frame, app))
            .unwrap();
        terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect()
    }

    #[test]
    fn menu_visits_every_view_and_renders_it() {
        let fixture = fixture();
        let mut app = build_app(&fixture);
        app.load_initial_data().unwrap();
        assert!(app.radar_card.is_some());
        assert!(render(&app).contains("lupa"));

        let steps = [
            ('1', View::Radar),
            ('2', View::Commits),
            ('3', View::Compare),
            ('4', View::Diff),
            ('5', View::Checks),
            ('6', View::Explain),
            ('7', View::Review),
            ('8', View::Export),
            ('9', View::History),
            ('h', View::Help),
            ('s', View::Settings),
        ];
        for (ch, view) in steps {
            assert_eq!(app.view, View::MainMenu);
            press(&mut app, ch);
            assert_eq!(app.view, view, "tecla {ch}");
            let screen = render(&app);
            assert!(screen.contains("lupa"), "sin cabecera en {ch}");
            press(&mut app, 'q');
            assert_eq!(app.view, View::MainMenu, "q no vuelve al menu desde {ch}");
        }
        assert!(!app.should_quit);

        app.status_message = Some("Listo".to_string());
        assert!(render(&app).contains("Listo"));
        app.status_message = None;
        app.error_message = Some("Fallo controlado".to_string());
        assert!(render(&app).contains("Fallo"));
        app.error_message = None;

        press(&mut app, 'q');
        assert!(app.should_quit);

        let mut other = build_app(&fixture);
        let mut release = key(KeyCode::Char('q'));
        release.kind = KeyEventKind::Release;
        other.handle_key(release);
        assert!(!other.should_quit);
        other.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::CONTROL));
        assert!(other.should_quit);
    }

    #[test]
    fn compare_diff_checks_export_and_history_work_from_keyboard() {
        let fixture = fixture();
        let mut app = build_app(&fixture);
        app.load_initial_data().unwrap();

        press(&mut app, '3');
        press(&mut app, 'f');
        assert_eq!(app.input_mode, InputMode::EditingFrom);
        type_ref(&mut app, "base");
        type_ref(&mut app, "HEAD");
        assert_eq!(app.input_mode, InputMode::Normal);
        assert!(!app.compare_files.is_empty(), "{:?}", app.error_message);
        assert!(app
            .status_message
            .as_deref()
            .unwrap_or_default()
            .contains("Comparación"));
        render(&app);
        press(&mut app, 'q');

        press(&mut app, '4');
        press(&mut app, 'f');
        type_ref(&mut app, "base");
        type_ref(&mut app, "HEAD");
        assert!(app.diff_output.contains("src/lib.rs"));
        render(&app);
        press(&mut app, 'q');

        press(&mut app, '5');
        press(&mut app, 'f');
        type_ref(&mut app, "base");
        type_ref(&mut app, "HEAD");
        assert!(!app.checks_findings.is_empty());
        assert!(app
            .checks_findings
            .iter()
            .any(|finding| finding.kind == CheckKind::Todo));
        render(&app);
        press(&mut app, 'q');

        press(&mut app, '8');
        press(&mut app, 'f');
        type_ref(&mut app, "base");
        type_ref(&mut app, "HEAD");
        assert!(app.export_markdown.contains("## Resumen"));
        assert!(app
            .history_entries
            .iter()
            .any(|entry| entry.action == "export"));
        render(&app);
        press(&mut app, 'q');

        press(&mut app, '9');
        assert!(!app.history_entries.is_empty());
        press(&mut app, 'r');
        render(&app);
        press(&mut app, 'q');

        press(&mut app, '2');
        assert_eq!(app.commits.len(), 2);
        press(&mut app, 'r');
        assert_eq!(app.commits.len(), 2);
        render(&app);
        press(&mut app, 'q');

        press(&mut app, '1');
        press(&mut app, 'r');
        press(&mut app, 'c');
        assert!(app.radar_card.is_some());
        render(&app);
        press(&mut app, 'q');
    }

    #[test]
    fn edit_mode_handles_backspace_escape_and_shortcut_keys() {
        let fixture = fixture();
        let mut app = build_app(&fixture);
        app.load_initial_data().unwrap();

        press(&mut app, '3');
        press(&mut app, 'f');
        press(&mut app, 'a');
        press(&mut app, 'b');
        app.handle_key(key(KeyCode::Backspace));
        assert_eq!(app.from_ref, "a");
        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.input_mode, InputMode::Normal);

        press(&mut app, 't');
        assert_eq!(app.input_mode, InputMode::EditingTo);
        press(&mut app, 'x');
        app.handle_key(key(KeyCode::Backspace));
        assert!(app.to_ref.is_empty());
        press(&mut app, 'y');
        assert_eq!(app.to_ref, "y");
        app.handle_key(key(KeyCode::Esc));
        assert_eq!(app.input_mode, InputMode::Normal);
        app.from_ref.clear();
        app.to_ref.clear();

        for ch in ['4', '5', '7', '8'] {
            press(&mut app, ch);
            app.handle_key(key(KeyCode::Enter));
            assert_eq!(app.input_mode, InputMode::Normal);
            press(&mut app, ch);
            press(&mut app, 'f');
            press(&mut app, 't');
            app.handle_key(key(KeyCode::Esc));
            assert_eq!(app.input_mode, InputMode::Normal);
        }
    }

    #[test]
    fn explain_preview_cancel_and_consent_denied_do_not_call_the_model() {
        let fixture = fixture();
        let mut app = build_app(&fixture);
        app.load_initial_data().unwrap();

        press(&mut app, '6');
        let preview = app.explanation_preview.clone().expect("vista previa");
        assert_eq!(preview.token.len(), 64);
        assert!(preview.dossier.contains("Cargo.toml"));
        assert!(render(&app).contains("Vista previa"));

        press(&mut app, 'y');
        assert_eq!(app.input_mode, InputMode::ConfirmingConsent);
        let screen = render(&app);
        assert!(screen.contains("lupa"));
        press(&mut app, 'n');
        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(
            app.status_message.as_deref(),
            Some("Consentimiento denegado")
        );
        assert!(app.explanation_result.is_none());

        press(&mut app, 'p');
        assert!(app.explanation_preview.is_some());
        press(&mut app, 'n');
        assert!(app.explanation_preview.is_none());
        assert_eq!(app.status_message.as_deref(), Some("Cancelado"));

        press(&mut app, 'q');
    }

    #[test]
    fn failed_compare_sets_error_and_review_panel_renders_findings() {
        let fixture = fixture();
        let mut app = build_app(&fixture);
        app.load_initial_data().unwrap();

        press(&mut app, '3');
        press(&mut app, 'f');
        type_ref(&mut app, "no-existe");
        type_ref(&mut app, "HEAD");
        assert!(app.error_message.is_some());
        assert!(render(&app).contains("Error"));
        app.error_message = None;
        press(&mut app, 'q');

        press(&mut app, '7');
        press(&mut app, 'f');
        type_ref(&mut app, "no-existe");
        type_ref(&mut app, "HEAD");
        assert!(app.error_message.is_some());
        app.error_message = None;

        app.review_findings = vec![CheckFinding {
            kind: CheckKind::Todo,
            path: "src/lib.rs".to_string(),
            line: Some(2),
            message: "TODO pendiente".to_string(),
        }];
        app.review_ai = Some("Revisar el TODO antes de fusionar".to_string());
        let screen = render(&app);
        assert!(screen.contains("TODO pendiente"));
        press(&mut app, 'q');

        let blocked = fixture.root.join("blocked-data");
        std::fs::write(&blocked, "no es un directorio").unwrap();
        let mut broken_app = build_app(&fixture);
        broken_app.data_dir = blocked.clone();
        broken_app.config.data_dir = blocked;
        press(&mut broken_app, '6');
        assert!(broken_app.error_message.is_some());
        assert!(render(&broken_app).contains("Error"));
    }
}
