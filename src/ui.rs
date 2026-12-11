use crossterm::terminal::{self, is_raw_mode_enabled};
use log::{debug, error, trace};
use std::error::Error;
use std::path::Path;

use crossterm::event::{self, KeyCode, KeyEvent};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, HighlightSpacing, List, ListItem, ListState, Padding, Paragraph,
    StatefulWidget, Widget, Wrap,
};
use ratatui::{DefaultTerminal, symbols};
use ratatui_themes::{Theme, ThemeName, ThemePalette};

use crate::APPNAME;
use crate::conf::{self, AppConf};
use crate::fileengine::{FileData, FileEngine, LinkStatus};
use crate::widgets::theme_picker::{PickerAction, ThemePicker};

const MINCOLS: u16 = 70;
const MINROWS: u16 = 12;

// static IN_TUI_MODE: AtomicBool = AtomicBool::new(false);

pub struct App {
    conf: AppConf,
    fengine: FileEngine,
    should_exit: bool,
    show_theme: bool,
    error_message: Option<String>,
    file_list: FileList,
    theme: Theme,
    palette: ThemePalette,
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
        let tname = conf::get().theme.clone();
        let feng = FileEngine::new();
        Self {
            conf: conf::get().clone(),
            should_exit: false,
            show_theme: false,
            error_message: None,
            theme: Theme::new(tname.parse::<ThemeName>().unwrap()),
            palette: Theme::new(tname.parse::<ThemeName>().unwrap()).palette(),
            file_list: FileList {
                items: Vec::new(),
                state: ListState::default().with_selected(Some(0)),
            },
            fengine: feng,
            theme_picker: ThemePicker::new(),
        }
    }

    pub fn run(mut self, terminal: &mut DefaultTerminal) -> Result<(), Box<dyn Error>> {
        self.check_minimum_size();
        while !self.should_exit {
            self.file_list.items = self.fengine.get_file_list();
            terminal.draw(|frame| {
                trace!("> should_exit: {:?}", self.should_exit);
                let background = Block::default().style(Style::default().bg(self.palette.bg));
                frame.render_widget(background, frame.area());
                frame.render_widget(&mut self, frame.area())
            })?;
            if let Some(key) = event::read()?.as_key_press_event() {
                self.handle_key(key);
            }
            self.check_minimum_size();
            trace!(">> should_exit: {:?}", self.should_exit);
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if self.theme_picker.is_open {
            match self.theme_picker.handle_key(key) {
                PickerAction::Selected(th) => {
                    self.theme = Theme::new(th.name);
                    self.palette = self.theme.palette();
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
            // KeyCode::Char('+') => self.theme_next(),
            // KeyCode::Char('-') => self.theme_prev(),
            _ => {}
        }
    }

    fn select_next(&mut self) {
        if self.file_list.items.is_empty() {
            return;
        }

        let current = self.file_list.state.selected().unwrap_or(0);
        let mut next = current;

        next = if next >= self.file_list.items.len() - 1 {
            0
        } else {
            next + 1
        };

        self.file_list.state.select(Some(next));
    }

    fn select_previous(&mut self) {
        if self.file_list.items.is_empty() {
            return;
        }

        let current = self.file_list.state.selected().unwrap_or(0);
        let mut previous = current;

        previous = if previous == 0 {
            self.file_list.items.len() - 1
        } else {
            previous - 1
        };

        self.file_list.state.select(Some(previous));
    }

    fn select_first(&mut self) {
        self.file_list.state.select_first();
    }

    fn select_last(&mut self) {
        self.file_list.state.select_last();
    }

    /// Make symlink to script or delete symlink if already linked
    fn toggle_link(&mut self) {
        if let Some(i) = self.file_list.state.selected() {
            let status = &self.file_list.items[i].islinked;
            match status {
                LinkStatus::LINKED => {
                    let lfile =
                        Path::new(&self.conf.dlinks).join(&self.file_list.items[i].filename);
                    match FileEngine::remove_link(&lfile) {
                        Ok(()) => (),
                        Err(e) => self.error_message = Some(e),
                    }
                }
                LinkStatus::NOTLINKED => {
                    let lfile =
                        Path::new(&self.conf.dlinks).join(&self.file_list.items[i].filename);
                    match FileEngine::make_link(&self.file_list.items[i].path_buf, &lfile) {
                        Ok(()) => (),
                        Err(e) => self.error_message = Some(e),
                    }
                }
                _ => {
                    self.error_message =
                        Some("Error: file already exists, cannot create link".to_string())
                }
            }
        }
    }
}

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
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
    fn render_header(&self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(format!(
            "{}{}",
            APPNAME, " - a friendly scruffy script linking buddy"
        ))
        .bold()
        .centered()
        .fg(self.palette.secondary)
        .render(area, buf);
    }

    fn render_footer(&self, area: Rect, buf: &mut Buffer) {
        let status = self.build_status_bar(&[
            ("↓↑", "move"),
            ("→↵", "toggle link"),
            ("gG", "top/bottom"),
            ("t", "theme"),
            ("q", "quit"),
        ]);
        Paragraph::new(status).centered().render(area, buf);
    }

    fn build_status_bar<'a>(&self, bindings: &'a [(&'a str, &'a str)]) -> Line<'a> {
        let key_style = Style::new().fg(self.palette.accent).bold();
        let action_style = Style::new().fg(self.palette.fg);
        let sep_style = Style::new().fg(self.palette.muted);

        let mut spans = Vec::new();

        for (i, (key, action)) in bindings.iter().enumerate() {
            if i > 0 {
                spans.push(Span::styled(" │ ", sep_style));
            }
            spans.push(Span::styled(format!(" {key} "), key_style));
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
            .map(|file_item| from(palette, file_item))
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
        // We get the info depending on the item's state.
        let mut info = if let Some(i) = self.file_list.state.selected() {
            self.get_info(&self.file_list.items[i])
        } else {
            vec![Line::from(Span::styled(
                "Nothing selected...",
                Style::default(),
            ))]
        };

        let text = match self.error_message {
            None => info,
            Some(ref e) => {
                info.push(Line::from(e.to_string()).fg(palette.bg).bg(palette.error));
                info
            }
        };
        // debug!("Text: {:?}", text);

        // We show the list item's info under the list in this paragraph
        let block = Block::new()
            .title(Line::raw("Info").centered())
            .borders(Borders::TOP)
            .border_set(symbols::border::PLAIN)
            .padding(Padding::horizontal(1));

        // We can now render the item info
        Paragraph::new(text)
            .block(block)
            .fg(palette.fg)
            .wrap(Wrap { trim: false })
            .render(area, buf);
        self.show_theme = false;
        self.error_message = None;
    }

    fn get_info(&self, item: &FileData) -> Vec<Line<'_>> {
        let palette = self.theme.palette();
        let script_file = item.path_buf.display().to_string();
        let mut sdirtxt = Line::from("Scripts directory: ".to_string());
        sdirtxt.push_span(script_file.clone());
        let mut ldirtxt = Line::from("Links directory:   ".to_string());
        let tmp = self.fengine.get_actual_link_filename(&item.path_buf);
        if !tmp.is_empty() {
            ldirtxt.push_span(tmp);
        }
        debug!("get_info >> item: {:?}", item);
        let mut lines = vec![ldirtxt, sdirtxt];
        let mut s = self.fengine.get_actual_link_filename(&item.path_buf);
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
                let t = self
                    .fengine
                    .get_actual_link_target_filename(&item.path_buf)
                    .unwrap();
                s.push_str(" -> ");
                s.push_str(&t);
                let st = truncate_paths(&self.conf.dscripts, &self.conf.dlinks, s);
                (st, palette.error)
            }
            LinkStatus::NOTLINKED => ("".to_string(), palette.bg),
        };
        lines.push(Line::from(vec![Span::styled(
            txt,
            Style::default().bg(color).fg(palette.bg),
        )]));
        match self.show_theme {
            false => (),
            true => lines.push(Line::from(
                "Theme: ".to_string() + &self.theme.name.to_string(),
            )),
        };
        lines
    }

    fn check_minimum_size(&mut self) {
        let mut abort: bool = false;
        if let Ok((columns, rows)) = terminal::size() {
            trace!("Terminal size is: {}x{}", columns, rows);
            if columns < MINCOLS || rows < MINROWS {
                abort = true;
            }
        }
        if abort {
            error!("Terminal should be at least {}x{}", MINCOLS, MINROWS);
            self.should_exit = true;
        }
    }
}

// impl From<&FileData> for ListItem<'_> {
fn from(palette: ThemePalette, value: &FileData) -> ListItem<'_> {
    let symbol = match value.islinked {
        LinkStatus::LINKED => "   ✓ ",
        LinkStatus::NOTLINKED => "   ☐ ",
        _ => "   ✗ ",
    };
    let line = Line::styled(
        format!("{} {}", symbol, value.path_buf.display()),
        Style::default().fg(get_item_fg_color(palette, &value.islinked)),
    );
    ListItem::new(line)
}

fn get_item_fg_color(palette: ThemePalette, islinked: &LinkStatus) -> ratatui_themes::Color {
    match islinked {
        LinkStatus::LINKED => palette.success,
        LinkStatus::NOTLINKED => palette.fg,
        _ => palette.error,
    }
}

pub fn pretty_print(feng: FileEngine) {
    let palette = Theme::new(conf::get().theme.parse::<ThemeName>().unwrap()).palette();
    for file in feng.get_file_list() {
        let (outcolor, status_str, origin_str) = match file.islinked {
            LinkStatus::ERRFILE | LinkStatus::ERRLINK => (
                to_crossterm_color(palette.error),
                "✗ ".to_string(),
                "[UNLINKABLE]".to_string(),
            ),
            LinkStatus::NOTLINKED => (
                to_crossterm_color(palette.fg),
                "☐ ".to_string(),
                "[NO LINK]".to_string(),
            ),
            LinkStatus::LINKED => (
                to_crossterm_color(palette.success),
                "✓ ".to_string(),
                feng.get_actual_link_filename(&file.path_buf),
            ),
        };
        let symbol_str = " -> ".to_string();
        let target_str = file.path_buf.display().to_string();
        let mut txt = status_str + &origin_str + &symbol_str + &target_str;
        txt = truncate_paths(&feng.conf.dscripts, &feng.conf.dlinks, txt);
        println!("{}", txt.with(outcolor));
    }
}

fn truncate_paths(spath: &str, lpath: &str, text: String) -> String {
    let s = text;
    if s.len() >= get_columns() as usize {
        return s
            .replace(spath, "<SCRIPTS_DIR>")
            .replace(lpath, "<LINKS_DIR>");
    }
    s
}

fn get_columns() -> u16 {
    let mut cols: u16 = 80;
    if let Ok((columns, _rows)) = terminal::size() {
        cols = columns;
    }
    cols
}

use crossterm::style::{Color as CrosstermColor, Stylize as CrosstermStylize};
use ratatui::style::Color as RatatuiColor;
// Helper to convert Ratatui's Color to Crossterm's Color
fn to_crossterm_color(color: RatatuiColor) -> CrosstermColor {
    match color {
        RatatuiColor::Rgb(r, g, b) => CrosstermColor::Rgb { r, g, b },
        RatatuiColor::Indexed(i) => CrosstermColor::AnsiValue(i),
        RatatuiColor::Red => CrosstermColor::DarkRed,
        RatatuiColor::Green => CrosstermColor::DarkGreen,
        RatatuiColor::Yellow => CrosstermColor::DarkYellow,
        RatatuiColor::Blue => CrosstermColor::DarkBlue,
        RatatuiColor::Magenta => CrosstermColor::DarkMagenta,
        RatatuiColor::Cyan => CrosstermColor::DarkCyan,
        _ => CrosstermColor::Reset,
    }
}

fn in_tui_mode() -> bool {
    is_raw_mode_enabled().unwrap_or(false)
}
