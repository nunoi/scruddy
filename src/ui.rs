use std::error::Error;

use crossterm::event::{self, KeyCode, KeyEvent};
use ratatui::buffer::Buffer;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::palette::tailwind::{BLUE, CYAN, GREEN, SLATE};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{
    Block, Borders, HighlightSpacing, List, ListItem, ListState, Padding, Paragraph,
    StatefulWidget, Widget, Wrap,
};
use ratatui::{DefaultTerminal, symbols};

use crate::conf::{self, Conf};
use crate::filedata::{self, FileData, make_link, remove_link};

const TODO_HEADER_STYLE: Style = Style::new().fg(SLATE.c100).bg(BLUE.c800);
const NORMAL_ROW_BG: Color = SLATE.c950;
const ALT_ROW_BG_COLOR: Color = SLATE.c900;
const SELECTED_STYLE: Style = Style::new().bg(SLATE.c800).add_modifier(Modifier::BOLD);
const TEXT_FG_COLOR: Color = SLATE.c200;
const TEXT_FG_DIR_COLOR: Color = BLUE.c500;
const TEXT_BG_LINK_COLOR: Color = CYAN.c900;
const COMPLETED_TEXT_FG_COLOR: Color = GREEN.c500;

pub struct App {
    conf: Conf,
    should_exit: bool,
    file_list: FileList,
}

struct FileList {
    items: Vec<FileData>,
    state: ListState,
}

impl Default for App {
    fn default() -> Self {
        let conf = conf::get_conf(None);
        let fdata = filedata::load_files(&conf);
        let mut fdlist: Vec<FileData> = Vec::new();
        for f in fdata {
            fdlist.push(f);
        }
        Self {
            conf: conf,
            should_exit: false,
            file_list: FileList {
                items: fdlist,
                state: ListState::default().with_selected(Some(1)),
            },
        }
    }
}

impl App {
    pub fn run(mut self, terminal: &mut DefaultTerminal) -> Result<(), Box<dyn Error>> {
        while !self.should_exit {
            terminal.draw(|frame| frame.render_widget(&mut self, frame.area()))?;
            if let Some(key) = event::read()?.as_key_press_event() {
                self.handle_key(key);
            }
        }
        Ok(())
    }

    fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') | KeyCode::Esc => self.should_exit = true,
            KeyCode::Char('h') | KeyCode::Left => self.select_none(),
            KeyCode::Char('j') | KeyCode::Down => self.select_next(),
            KeyCode::Char('k') | KeyCode::Up => self.select_previous(),
            KeyCode::Char('g') | KeyCode::Home => self.select_first(),
            KeyCode::Char('G') | KeyCode::End => self.select_last(),
            KeyCode::Char('l') | KeyCode::Right | KeyCode::Enter => {
                self.toggle_link();
            }
            _ => {}
        }
    }

    const fn select_none(&mut self) {
        self.file_list.state.select(None);
    }

    fn select_next(&mut self) {
        if self.file_list.items.is_empty() {
            return;
        }

        let current = self.file_list.state.selected().unwrap_or(0);
        let mut next = current;

        loop {
            next = if next >= self.file_list.items.len() - 1 {
                0
            } else {
                next + 1
            };

            if !self.file_list.items[next].is_dir || next == current {
                break;
            }
        }
        self.file_list.state.select(Some(next));
    }

    fn select_previous(&mut self) {
        if self.file_list.items.is_empty() {
            return;
        }

        let current = self.file_list.state.selected().unwrap_or(0);
        let mut previous = current;

        loop {
            previous = if previous <= 0 {
                self.file_list.items.len() - 1
            } else {
                previous - 1
            };

            if !self.file_list.items[previous].is_dir || previous == current {
                break;
            }
        }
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
            self.file_list.items[i].link = match &self.file_list.items[i].link {
                Some(_lnk) => {
                    let mut lname = self.conf.dest.clone();
                    lname.push_str("/");
                    lname.push_str(&self.file_list.items[i].filename);
                    remove_link(lname);
                    None
                } // TODO: remove link
                None => {
                    let mut lname = self.conf.dest.clone();
                    lname.push_str("/");
                    lname.push_str(&self.file_list.items[i].filename);
                    if let Some(lname) = make_link(self.file_list.items[i].path_buf.clone(), lname)
                    {
                        Some(lname)
                    } else {
                        None
                    }
                }
            }
        }
    }
}

impl Widget for &mut App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let main_layout = Layout::vertical([
            Constraint::Length(2),
            Constraint::Fill(1),
            Constraint::Length(1),
        ]);
        let [header_area, content_area, footer_area] = area.layout(&main_layout);

        let content_layout = Layout::vertical([Constraint::Fill(1), Constraint::Length(4)]);
        let [list_area, item_area] = content_area.layout(&content_layout);

        App::render_header(header_area, buf);
        App::render_footer(footer_area, buf);
        self.render_list(list_area, buf);
        self.render_selected_item(item_area, buf);
    }
}

/// Rendering logic for the app
impl App {
    fn render_header(area: Rect, buf: &mut Buffer) {
        Paragraph::new("scruddy - a friendly scruffy script buddy")
            .bold()
            .centered()
            .render(area, buf);
    }

    fn render_footer(area: Rect, buf: &mut Buffer) {
        Paragraph::new("Use ↓↑ to move, ← to unselect, → to change status, g/G to go top/bottom.")
            .centered()
            .render(area, buf);
    }

    fn render_list(&mut self, area: Rect, buf: &mut Buffer) {
        let block = Block::new()
            .title(Line::raw("Script directory").centered())
            .borders(Borders::TOP)
            .border_set(symbols::border::EMPTY)
            .border_style(TODO_HEADER_STYLE)
            .bg(NORMAL_ROW_BG);

        // Iterate through all elements in the `items` and stylize them.
        let items: Vec<ListItem> = self
            .file_list
            .items
            .iter()
            .enumerate()
            .map(|(i, file_item)| {
                let color = alternate_colors(i);
                ListItem::from(file_item).bg(color)
            })
            .collect();

        // Create a List from all list items and highlight the currently selected one
        let list = List::new(items)
            .block(block)
            .highlight_style(SELECTED_STYLE)
            .highlight_symbol(">")
            .highlight_spacing(HighlightSpacing::Always);

        // We need to disambiguate this trait method as both `Widget` and `StatefulWidget` share the
        // same method name `render`.
        StatefulWidget::render(list, area, buf, &mut self.file_list.state);
    }

    fn render_selected_item(&self, area: Rect, buf: &mut Buffer) {
        // We get the info depending on the item's state.
        /*
                let info = if let Some(i) = self.file_list.state.selected() {
                    match &self.file_list.items[i].link {
                        Some(lnk) => format!(
                            "Linked from {}/{} -> {}",
                            self.conf.dest, self.file_list.items[i].filename, lnk
                        ),
                        None => format!("File not linked from {}", self.conf.dest),
                    }
                } else {
                    "Nothing selected...".to_string()
                };
        */
        let info = if let Some(i) = self.file_list.state.selected() {
            match &self.file_list.items[i].link {
                Some(lnk) => Line::from(vec![
                    Span::styled(
                        self.conf.dest.clone(),
                        Style::default().bg(TEXT_BG_LINK_COLOR),
                    ),
                    Span::styled(" -> ", Style::default().bg(TEXT_BG_LINK_COLOR)),
                    Span::styled(
                        self.file_list.items[i].filename.clone(),
                        Style::default().bg(TEXT_BG_LINK_COLOR),
                    ),
                    Span::styled(lnk.clone(), Style::default().bg(TEXT_BG_LINK_COLOR)),
                ]),
                None => Line::from(vec![
                    Span::styled("No link exists in ", Style::default()),
                    Span::styled(self.conf.dest.to_string(), Style::default()),
                ]),
            }
        } else {
            Line::from(Span::styled("Nothing selected...", Style::default()))
        };

        let text = Text::from(vec![Line::from("Link:"), info]);

        // We show the list item's info under the list in this paragraph
        let block = Block::new()
            .title(Line::raw("Info").centered())
            .borders(Borders::TOP)
            .border_set(symbols::border::EMPTY)
            .border_style(TODO_HEADER_STYLE)
            .bg(NORMAL_ROW_BG)
            .padding(Padding::horizontal(1));

        // We can now render the item info
        Paragraph::new(text)
            .block(block)
            //.fg(TEXT_FG_LINK_COLOR)
            .wrap(Wrap { trim: false })
            .render(area, buf);
    }
}

const fn alternate_colors(i: usize) -> Color {
    if i.is_multiple_of(2) {
        NORMAL_ROW_BG
    } else {
        ALT_ROW_BG_COLOR
    }
}

impl From<&FileData> for ListItem<'_> {
    fn from(value: &FileData) -> Self {
        if value.is_dir {
            return ListItem::new(Line::styled(format!("{}", value.parent), TEXT_FG_DIR_COLOR));
        }
        let line = match &value.link {
            None => Line::styled(
                format!("   ☐ {}", value.path_buf.to_str().unwrap()),
                TEXT_FG_COLOR,
            ),
            Some(_lnk) => Line::styled(
                format!("   ✓ {}", value.path_buf.to_str().unwrap()),
                COMPLETED_TEXT_FG_COLOR,
            ),
        };
        ListItem::new(line)
    }
}
/*

☑ (Standard check in box)
🗹 (Bold check in box)
☐ (Empty box)

*/
