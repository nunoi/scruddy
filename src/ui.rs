use crossterm::event::EventStream;
use crossterm::style::StyledContent;
use crossterm::terminal::{self, is_raw_mode_enabled};
use futures::StreamExt;
use log::{debug, error, trace};
use notify::event::{MetadataKind, ModifyKind};
use ratatui::backend::IntoCrossterm;
use std::error::Error;
use std::path::{Path, PathBuf};
use tokio::sync::mpsc;
use unicode_width::UnicodeWidthStr;

use crossterm::event::{KeyCode, KeyEvent};
use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use ratatui::buffer::Buffer;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, HighlightSpacing, List, ListItem, ListState, Padding, Paragraph,
    StatefulWidget, Widget, Wrap,
};
use ratatui::{DefaultTerminal, symbols};
use ratatui_themes::{Theme, ThemeName, ThemePalette};

use crate::conf::{self, RuntimeConf};
use crate::fileengine::{FileData, FileEngine, LinkStatus};
use crate::widgets::theme_picker::{PickerAction, ThemePicker};
use crate::{APPNAME, fileengine};

const MINCOLS: u16 = 80;
const MINROWS: u16 = 12;

// static IN_TUI_MODE: AtomicBool = AtomicBool::new(false);

pub struct App {
    conf: &'static RuntimeConf,
    fengine: FileEngine,
    should_exit: bool,
    error_message: Option<String>,
    file_list: FileList,
    theme: Theme,
    theme_picker: ThemePicker,
}

struct FileList {
    items: Vec<FileData>,
    state: ListState,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> App {
        let runtime_conf = conf::get();

        let theme_name = runtime_conf
            .theme()
            .parse::<ThemeName>()
            .expect("Invalid theme");

        let feng = FileEngine::new();
        Self {
            conf: runtime_conf,
            should_exit: false,
            error_message: None,
            theme: Theme::new(theme_name),
            file_list: FileList {
                items: Vec::new(),
                state: ListState::default(),
            },
            fengine: feng,
            theme_picker: ThemePicker::new(),
        }
    }

    pub async fn run(
        mut self,
        terminal: &mut DefaultTerminal,
        watch_dirs: &[&PathBuf],
    ) -> Result<(), Box<dyn Error>> {
        let (_watcher, mut fs_rx) = start_watcher(watch_dirs)?;
        let mut term_events = EventStream::new();
        self.update_file_list();

        while !self.should_exit {
            terminal.draw(|frame| {
                trace!("> should_exit: {:?}", self.should_exit);
                let background =
                    Block::default().style(Style::default().bg(self.theme.palette().bg));
                frame.render_widget(background, frame.area());
                frame.render_widget(&mut self, frame.area());
            })?;

            tokio::select! {
                maybe_term = term_events.next() => {
                    match maybe_term {
                        Some(Ok(event)) => {
                            if let Some(key) = event.as_key_press_event() {
                                self.handle_key(key);
                            }
                        }
                        Some(Err(err)) => return Err(err.into()),
                        None => break,
                    }
                }
                maybe_fs = fs_rx.recv() => {
                    match maybe_fs {
                        Some(Ok(_)) => {
                            while fs_rx.try_recv().is_ok() {}
                            self.update_file_list();
                        }
                        Some(Err(err)) => {
                            error!("Watch error: {err}");
                        }
                        None => break,
                    }
                }
            }
        }

        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if self.theme_picker.is_open {
            match self.theme_picker.handle_key(key) {
                PickerAction::Selected(new_theme) => {
                    self.theme = Theme::new(new_theme.name);
                    // self.theme.palette() = self.theme.palette();
                    self.conf.set_theme(new_theme.name.slug().to_string());
                }
                PickerAction::Cancelled | PickerAction::None => {}
            }
            return;
        }
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_exit = true,
            KeyCode::Char('j') | KeyCode::Down => self.select_next(),
            KeyCode::Char('k') | KeyCode::Up => self.select_previous(),
            KeyCode::Char('g') | KeyCode::Home => self.select_first(),
            KeyCode::Char('G') | KeyCode::End => self.select_last(),
            KeyCode::Char('l') | KeyCode::Right | KeyCode::Enter => self.toggle_link(),
            KeyCode::Char('t') => self.theme_picker.open(),
            _ => {}
        }
    }

    fn update_file_list(&mut self) {
        self.error_message = None;
        let selected_path = self
            .file_list
            .state
            .selected()
            .and_then(|i| self.file_list.items.get(i))
            .map(|item| item.path_buf.clone());

        self.file_list.items = self.fengine.get_file_list();

        let selected_index = selected_path
            .and_then(|path| {
                self.file_list
                    .items
                    .iter()
                    .position(|item| item.path_buf == path)
            })
            .or_else(|| (!self.file_list.items.is_empty()).then_some(0));

        self.file_list.state.select(selected_index);
    }

    fn select_next(&mut self) {
        self.error_message = None;
        if self.file_list.items.is_empty() {
            return;
        }

        let i = match self.file_list.state.selected() {
            Some(i) => (i + 1) % self.file_list.items.len(),
            None => 0,
        };

        self.file_list.state.select(Some(i));
    }

    fn select_previous(&mut self) {
        self.error_message = None;
        if self.file_list.items.is_empty() {
            return;
        }
        let i = match self.file_list.state.selected() {
            Some(i) => i.checked_sub(1).unwrap_or(self.file_list.items.len() - 1),
            None => 0,
        };
        self.file_list.state.select(Some(i));
    }

    fn select_first(&mut self) {
        self.error_message = None;
        if !self.file_list.items.is_empty() {
            self.file_list.state.select_first();
        }
    }

    fn select_last(&mut self) {
        self.error_message = None;
        if !self.file_list.items.is_empty() {
            self.file_list.state.select_last();
        }
    }

    /// Make symlink to script or delete symlink if already linked
    fn toggle_link(&mut self) {
        self.error_message = None;

        let Some(index) = self.file_list.state.selected() else {
            return;
        };

        let Some(item) = self.file_list.items.get(index) else {
            self.file_list.state.select(None);
            return;
        };

        let link_path = Path::new(&self.conf.dlinks).join(&item.filename);

        match &item.islinked {
            LinkStatus::LINKED => match FileEngine::remove_link(&link_path) {
                Ok(()) => self.update_file_list(),
                Err(e) => self.error_message = Some(e),
            },

            LinkStatus::NOTLINKED => match FileEngine::make_link(&item.path_buf, &link_path) {
                Ok(()) => self.update_file_list(),
                Err(e) => self.error_message = Some(e),
            },

            _ => {
                self.error_message =
                    Some("Error: file already exists, cannot create link".to_string())
            }
        };
    }
}

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        if area.width < MINCOLS || area.height < MINROWS {
            self.render_size_warning(area, buf);
            return;
        }
        let main_layout = Layout::vertical([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ]);
        let [header_area, content_area, footer_area] = area.layout(&main_layout);

        let content_layout = Layout::vertical([Constraint::Fill(1), Constraint::Length(5)]);
        let [list_area, item_area] = content_area.layout(&content_layout);

        self.render_header(header_area, buf);
        self.render_footer(footer_area, buf);
        self.render_list(list_area, buf);
        self.render_selected_item(item_area, buf);
        self.theme_picker.render(area, buf, self.theme.palette());
    }
}

/// Rendering logic for the app
impl App {
    fn render_size_warning(&self, area: Rect, buf: &mut Buffer) {
        let mut message = vec![Line::from(Span::styled(
            "Terminal size too small!",
            Style::default().fg(self.theme.palette().error),
        ))];
        message.extend((0..10).map(|_| Line::default().dark_gray()));
        message.push(Line::from(format!(
            "Current: {}x{} | Required: {}x{}",
            area.width, area.height, MINCOLS, MINROWS
        )));

        let paragraph = Paragraph::new(message)
            .alignment(Alignment::Center)
            .wrap(Wrap { trim: true })
            .block(Block::bordered());

        // Vertically center the warning box
        let [_, center, _] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(14),
            Constraint::Fill(1),
        ])
        .areas(area);

        // Render directly into the mutable buffer
        paragraph.render(center, buf);
    }

    fn render_header(&self, area: Rect, buf: &mut Buffer) {
        let version = env!("CARGO_PKG_VERSION");

        let version_width = version.len() as u16 + 1;

        let [title_area, version_area] =
            Layout::horizontal([Constraint::Min(1), Constraint::Length(version_width)]).areas(area);

        let title = Line::from(format!("{APPNAME} - script linking buddy"))
            .bold()
            .fg(self.theme.palette().secondary);

        Paragraph::new(title).centered().render(title_area, buf);

        Paragraph::new(Line::from(version).fg(self.theme.palette().muted))
            .right_aligned()
            .render(version_area, buf);
    }

    fn render_footer(&self, area: Rect, buf: &mut Buffer) {
        let status = self.build_status_bar(&[
            ("↓↑", "move"),
            ("→↵", "(un)link"),
            ("gG", "top/bottom"),
            ("t", "theme"),
            ("q", "quit"),
        ]);
        Paragraph::new(status).centered().render(area, buf);
    }

    fn build_status_bar<'a>(&self, bindings: &'a [(&'a str, &'a str)]) -> Line<'a> {
        let palette = self.theme.palette();
        let key_style = Style::new().fg(palette.accent).bold();
        let action_style = Style::new().fg(palette.fg);
        let sep_style = Style::new().fg(palette.muted);

        let mut spans = Vec::new();

        for (i, (key, action)) in bindings.iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled(" │ ", sep_style));
            }
            spans.push(Span::styled(format!(" {key}"), key_style));
            spans.push(Span::styled(format!(" {action}"), action_style));
        }

        Line::from(spans)
    }

    fn render_list(&mut self, area: Rect, buf: &mut Buffer) {
        let palette = self.theme.palette();
        let block = Block::new()
            .borders(Borders::TOP)
            .border_set(symbols::border::PLAIN)
            .border_style(Style::default().fg(palette.muted))
            .title_style(Style::default().bg(palette.accent).bold());

        // Iterate through all elements in the `items` and stylize them.
        let items: Vec<ListItem> = self
            .file_list
            .items
            .iter()
            .map(|file_item| ListItem::new(self.file_to_line(file_item)))
            .collect();

        // Create a List from all list items and highlight the currently selected one
        let list = List::new(items)
            .block(block)
            .highlight_style(
                Style::default()
                    .bg(palette.selection)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▶")
            .highlight_spacing(HighlightSpacing::Always);

        // We need to disambiguate this trait method as both `Widget` and `StatefulWidget` share the
        // same method name `render`.
        StatefulWidget::render(list, area, buf, &mut self.file_list.state);
    }

    fn render_selected_item(&mut self, area: Rect, buf: &mut Buffer) {
        let palette = self.theme.palette();

        let mut info = match self
            .file_list
            .state
            .selected()
            .and_then(|i| self.file_list.items.get(i))
        {
            Some(item) => self.get_info(item),
            None => vec![Line::from("Nothing selected...")],
        };

        let text = match self.error_message.as_ref() {
            Some(err) => {
                info.push(Line::from(err.as_str()).fg(palette.bg).bg(palette.error));
                info
            }
            None => info,
        };

        let block = Block::new()
            .title(Line::raw("Info").centered())
            .borders(Borders::TOP)
            .border_set(symbols::border::PLAIN)
            .padding(Padding::horizontal(1));

        Paragraph::new(text)
            .block(block)
            .fg(palette.fg)
            .wrap(Wrap { trim: false })
            .render(area, buf);
    }

    fn get_info(&self, item: &FileData) -> Vec<Line<'_>> {
        let palette = self.theme.palette();
        let script_file = item.path_buf.display().to_string();
        let mut sdirtxt = Line::from("Scripts directory: ".to_string());
        sdirtxt.push_span(script_file.clone());
        let mut ldirtxt = Line::from("Links directory:   ".to_string());
        let tmp = fileengine::get_actual_link_filename(&item.path_buf);
        if !tmp.is_empty() {
            ldirtxt.push_span(tmp);
        }
        debug!("get_info >> item: {:?}", item);
        let mut lines = vec![ldirtxt, sdirtxt];
        let mut s = fileengine::get_actual_link_filename(&item.path_buf);
        let (txt, color) = match item.islinked {
            LinkStatus::LINKED => {
                s.push_str(" -> ");
                s.push_str(&script_file);
                let st = truncate_paths(&self.conf.dscripts, &self.conf.dlinks, s);
                (st, palette.success)
            }
            LinkStatus::ERRFILE => {
                s.push_str(" is a regular file");
                let st = truncate_paths(&self.conf.dscripts, &self.conf.dlinks, s);
                (st, palette.error)
            }
            LinkStatus::ERRLINK => {
                let target = match fileengine::get_actual_link_target_filename(&item.path_buf) {
                    Some(t) => t,
                    None => "Unable to read link target".to_string(),
                };
                s.push_str(" -> ");
                s.push_str(&target);
                let st = truncate_paths(&self.conf.dscripts, &self.conf.dlinks, s);
                (st, palette.error)
            }
            LinkStatus::NOTLINKED => ("".to_string(), palette.bg),
        };
        lines.push(Line::from(vec![Span::styled(
            txt,
            Style::default().bg(color).fg(palette.bg),
        )]));
        lines
    }

    // impl From<&FileData> for ListItem<'_> {
    // fn from(file: &FileData) -> Line<'_> {
    fn file_to_line(&self, file: &FileData) -> Line<'static> {
        format_file_line(
            file,
            &self.conf.dscripts,
            &self.conf.dlinks,
            self.theme.palette(),
        )
    }
}

fn format_file_line(
    file: &FileData,
    scripts_dir: &Path,
    links_dir: &Path,
    palette: ThemePalette,
) -> Line<'static> {
    let (color, status_str, origin_str) = match file.islinked {
        LinkStatus::NOTLINKED => (palette.fg, "  ☐ ".to_string(), "[NO LINK]".to_string()),
        LinkStatus::LINKED => (
            palette.success,
            "  ✓ ".to_string(),
            fileengine::get_actual_link_filename(&file.path_buf),
        ),
        _ => (
            palette.error,
            "  ✗ ".to_string(),
            "[UNLINKABLE]".to_string(),
        ),
    };

    let target_str = file.path_buf.display().to_string();

    let txt = if in_tui_mode() {
        status_str + &target_str
    } else {
        status_str + &origin_str + " -> " + &target_str
    };

    let txt = truncate_paths(scripts_dir, links_dir, txt);

    Line::styled(txt, Style::default().fg(color))
}

pub fn pretty_print(feng: FileEngine) {
    let runtime_conf = conf::get();

    let theme_name = runtime_conf
        .theme()
        .parse::<ThemeName>()
        .expect("Invalid theme");

    let palette = theme_name.palette();

    let fdata = feng.get_file_list();

    for file in &fdata {
        let line = format_file_line(file, &runtime_conf.dscripts, &runtime_conf.dlinks, palette);

        println_styled_line(&line);
    }
}

fn truncate_paths(spath: &Path, lpath: &Path, text: String) -> String {
    if text.width() >= get_columns() as usize {
        let spath_str = spath
            .to_str()
            .unwrap_or_else(|| panic!("Path {} is not valid UTF-8", spath.display()));

        let lpath_str = lpath
            .to_str()
            .unwrap_or_else(|| panic!("Path {} is not valid UTF-8", lpath.display()));

        return text
            .replace(spath_str, "<SCRIPTS_DIR>")
            .replace(lpath_str, "<LINKS_DIR>");
    }
    text
}

fn get_columns() -> u16 {
    let mut cols: u16 = 80;
    if let Ok((columns, _rows)) = terminal::size() {
        cols = columns;
    }
    cols
}

fn println_styled_line(line: &Line) {
    for span in &line.spans {
        // Combine line-level styling with span-level styling
        let style = line.style.patch(span.style);
        // Convert ratatui::style::Style directly to crossterm::style::ContentStyle
        let ct_style = style.into_crossterm();
        print!("{}", StyledContent::new(ct_style, &span.content));
    }
    println!();
}

fn in_tui_mode() -> bool {
    is_raw_mode_enabled().unwrap_or(false)
}

fn is_relevant_fs_event(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_)
            | EventKind::Remove(_)
            | EventKind::Modify(
                ModifyKind::Data(_)
                    | ModifyKind::Name(_)
                    | ModifyKind::Metadata(
                        MetadataKind::Permissions | MetadataKind::Any | MetadataKind::Other
                    )
                    | ModifyKind::Any
                    | ModifyKind::Other
            )
    )
}

fn start_watcher(
    watch_dirs: &[&PathBuf],
) -> notify::Result<(
    RecommendedWatcher,
    mpsc::UnboundedReceiver<notify::Result<notify::Event>>,
)> {
    let (fs_tx, fs_rx) = mpsc::unbounded_channel();

    let mut watcher = RecommendedWatcher::new(
        move |res: notify::Result<notify::Event>| {
            if let Ok(ev) = &res {
                if is_relevant_fs_event(&ev.kind) {
                    trace!("fs event (kept): {:?} {:?}", ev.kind, ev.paths);
                    let _ = fs_tx.send(res);
                } else {
                    trace!("fs event (ignored): {:?} {:?}", ev.kind, ev.paths);
                }
            }
        },
        Config::default(),
    )?;

    for dir in watch_dirs {
        let path = Path::new(dir);
        if path.exists() {
            watcher.watch(path, RecursiveMode::Recursive)?;
        } else {
            debug!("Skipping missing watch directory: {}", path.display());
        }
    }

    Ok((watcher, fs_rx))
}
