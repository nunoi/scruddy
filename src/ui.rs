use log::debug;
use std::error::Error;
use std::path::Path;

use crossterm::event::{self, KeyCode, KeyEvent};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, HighlightSpacing, List, ListItem, ListState, Padding, Paragraph,
    StatefulWidget, Widget, Wrap,
};
use ratatui::{DefaultTerminal, symbols};
use ratatui_themes::{Theme, ThemeName, ThemePalette};

use crate::conf::Conf;
use crate::filedata::{self, FileData};
use crate::utils;

pub struct App {
    conf: Conf,
    should_exit: bool,
    show_theme: bool,
    error_message: Option<String>,
    file_list: FileList,
    theme: Theme,
    palette: ThemePalette,
}

struct FileList {
    items: Vec<FileData>,
    state: ListState,
}

impl App {
    pub fn new(conf: Conf) -> App {
        let tname = conf.theme.clone();
        let fdlist: Vec<FileData> = filedata::get_file_list(&conf);
        Self {
            conf: conf,
            should_exit: false,
            show_theme: false,
            error_message: None,
            theme: Theme::new(tname.parse::<ThemeName>().unwrap()),
            palette: Theme::new(tname.parse::<ThemeName>().unwrap()).palette(),
            file_list: FileList {
                items: fdlist,
                state: ListState::default().with_selected(Some(0)),
            },
        }
    }

    pub fn run(mut self, terminal: &mut DefaultTerminal) -> Result<(), Box<dyn Error>> {
        while !self.should_exit {
            terminal.draw(|frame| {
                let background = Block::default().style(Style::default().bg(self.palette.bg));
                frame.render_widget(background, frame.area());
                frame.render_widget(&mut self, frame.area())
            })?;
            if let Some(key) = event::read()?.as_key_press_event() {
                self.handle_key(key);
            }
            self.file_list.items = filedata::get_file_list(&self.conf);
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_exit = true,
            // KeyCode::Char('h') | KeyCode::Left => self.select_none(),
            KeyCode::Char('j') | KeyCode::Down => self.select_next(),
            KeyCode::Char('k') | KeyCode::Up => self.select_previous(),
            KeyCode::Char('g') | KeyCode::Home => self.select_first(),
            KeyCode::Char('G') | KeyCode::End => self.select_last(),
            KeyCode::Char('l') | KeyCode::Right | KeyCode::Enter => self.toggle_link(),
            KeyCode::Char('+') => self.theme_next(),
            KeyCode::Char('-') => self.theme_prev(),
            _ => {}
        }
    }

    fn theme_next(&mut self) {
        self.show_theme = true;
        let current = self.theme.name;
        self.theme = Theme::new(current.next());
        self.palette = self.theme.palette();
    }

    fn theme_prev(&mut self) {
        self.show_theme = true;
        let current = self.theme.name;
        self.theme = Theme::new(current.prev());
        self.palette = self.theme.palette();
    }

    // const fn select_none(&mut self) {
    //     self.file_list.state.select(None);
    // }

    fn select_next(&mut self) {
        if self.file_list.items.is_empty() {
            return;
        }

        let current = self.file_list.state.selected().unwrap_or(0);
        let mut next = current;

        // loop {
        next = if next >= self.file_list.items.len() - 1 {
            0
        } else {
            next + 1
        };

        // if next == current {
        //     break;
        // }
        // }
        self.file_list.state.select(Some(next));
    }

    fn select_previous(&mut self) {
        if self.file_list.items.is_empty() {
            return;
        }

        let current = self.file_list.state.selected().unwrap_or(0);
        let mut previous = current;

        // loop {
        previous = if previous <= 0 {
            self.file_list.items.len() - 1
        } else {
            previous - 1
        };

        // if previous == current {
        //     break;
        // }
        // }
        self.file_list.state.select(Some(previous));
    }

    fn select_first(&mut self) {
        self.file_list.state.select_first();
    }

    fn select_last(&mut self) {
        self.file_list.state.select_last();
    }

    /// Changes the status of the selected list item
    fn toggle_link(&mut self) {
        if let Some(i) = self.file_list.state.selected() {
            let status = &self.file_list.items[i].islinked;
            match status {
                true => {
                    let lfile =
                        Path::new(&self.conf.dlinks).join(&self.file_list.items[i].filename);
                    match utils::remove_link(lfile) {
                        Ok(()) => (),
                        Err(e) => self.error_message = Some(e),
                    }
                }
                false => {
                    let lfile =
                        Path::new(&self.conf.dlinks).join(&self.file_list.items[i].filename);
                    match utils::make_link(self.file_list.items[i].path_buf.clone(), lfile) {
                        Ok(()) => (),
                        Err(e) => self.error_message = Some(e),
                    }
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
    }
}

/// Rendering logic for the app
impl App {
    fn render_header(&self, area: Rect, buf: &mut Buffer) {
        Paragraph::new("scruddy - a friendly scruffy script linking buddy")
            .bold()
            .centered()
            .fg(self.palette.secondary)
            .render(area, buf);
    }

    fn render_footer(&self, area: Rect, buf: &mut Buffer) {
        Paragraph::new(
            "Use ↓↑ to move, → to change status, g/G to go top/bottom, +/- to change theme.",
        )
        .centered()
        .render(area, buf);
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
            .enumerate()
            .map(|(_i, file_item)| {
                // let color = alternate_colors(palette, i);
                from(palette, file_item, self.conf.dlinks.clone()) // .bg(color)
            })
            .collect();

        // Create a List from all list items and highlight the currently selected one
        let list = List::new(items)
            .block(block)
            .highlight_style(
                Style::default()
                    .bg(palette.selection)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol(">")
            .highlight_spacing(HighlightSpacing::Always);

        // We need to disambiguate this trait method as both `Widget` and `StatefulWidget` share the
        // same method name `render`.
        StatefulWidget::render(list, area, buf, &mut self.file_list.state);
    }

    fn render_selected_item(&mut self, area: Rect, buf: &mut Buffer) {
        let palette = self.theme.palette();
        // We get the info depending on the item's state.
        let info = if let Some(i) = self.file_list.state.selected() {
            // let lnk = utils::get_link(&self.file_list.items[i].path_buf, &self.conf.dlinks);
            self.get_info(&self.file_list.items[i])
        } else {
            vec![Line::from(Span::styled(
                "Nothing selected...",
                Style::default(),
            ))]
        };

        let text = match self.error_message {
            None => info,
            Some(ref e) => vec![Line::from(e.to_string()).fg(palette.bg).bg(palette.error)],
        };

        // We show the list item's info under the list in this paragraph
        let block = Block::new()
            .title(Line::raw("Info").centered())
            .borders(Borders::TOP)
            .border_set(symbols::border::PLAIN)
            // .border_style(palette.secondary)
            // .bg(palette.bg)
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
        let link_file = self.get_link_full_path(&item.filename);
        let link_txt = match filedata::check_file_exists(&item.filename, &self.conf) {
            true => {
                let mut s = self.get_link_full_path(&item.filename);
                s.push_str("->");
                s.push_str(&script_file);
                s
            }
            false => "".to_string(),
        };
        let mut sdirtxt = Line::from("Scripts directory: ".to_string());
        sdirtxt.push_span(script_file);
        let mut ldirtxt = Line::from("Links directory:   ".to_string());
        ldirtxt.push_span(link_file);
        debug!("get_info >> item: {:?}", item);
        let st = vec![Span::styled(
            link_txt,
            Style::default().bg(palette.success).fg(palette.bg),
        )];
        let theme_name = match self.show_theme {
            false => Line::from(""),
            true => Line::from("Theme: ".to_string() + &self.theme.name.to_string()),
        };
        let l = vec![ldirtxt, sdirtxt, Line::from(st), theme_name];
        l
    }

    fn get_link_full_path(&self, fname: &str) -> String {
        let s = Path::new(&self.conf.dlinks)
            .join(fname)
            .display()
            .to_string();
        debug!(
            "get_link_full_path >> Full path in links for file {}: {}",
            fname, s
        );
        s
    }
}

// impl From<&FileData> for ListItem<'_> {
fn from(palette: ThemePalette, value: &FileData, _dest: String) -> ListItem<'_> {
    let line = Line::styled(
        format!("   ✓ {}", value.path_buf.to_str().unwrap()),
        Style::default().fg(get_item_color(palette, value.islinked)),
    );
    ListItem::new(line)
}

fn get_item_color(palette: ThemePalette, islinked: bool) -> ratatui_themes::Color {
    match islinked {
        true => palette.success,
        false => palette.fg,
    }
}
