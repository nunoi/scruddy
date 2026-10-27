use log::debug;
use std::error::Error;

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
use crate::message;
use crate::utils::LinkStatus::*;
use crate::utils::{self};

pub struct App {
    conf: Conf,
    should_exit: bool,
    show_error: bool,
    show_theme: bool,
    file_list: FileList,
    theme: Theme,
    palette: ThemePalette,
}

struct FileList {
    items: Vec<FileData>,
    state: ListState,
}

fn load_file_items(conf: &Conf) -> Vec<FileData> {
    let fdata = filedata::load_files(conf);
    let mut fdlist: Vec<FileData> = Vec::new();
    for (f) in fdata {
        fdlist.push(f);
    }
    fdlist
}

impl App {
    pub fn new(conf: Conf) -> App {
        let tname = conf.theme.clone();
        let fdlist: Vec<FileData> = load_file_items(&conf);
        Self {
            conf: conf,
            should_exit: false,
            show_error: false,
            show_theme: false,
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
            // self.file_list.items = load_file_items(&self.conf);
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
    }

    fn theme_prev(&mut self) {
        self.show_theme = true;
        let current = self.theme.name;
        self.theme = Theme::new(current.prev());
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

        loop {
            next = if next >= self.file_list.items.len() - 1 {
                0
            } else {
                next + 1
            };

            // if !self.file_list.items[next].is_dir || next == current {
            //     break;
            // }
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

            // if !self.file_list.items[previous].is_dir || previous == current {
            //     break;
            // }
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
            // let lnk = utils::get_link(&self.file_list.items[i].path_buf, &self.conf.dlinks);
            // let status = &self.file_list.items[i].status;
            // match status {
            //     utils::LinkStatus::ValidLink => {
            //         let mut lname = self.conf.dlinks.clone();
            //         lname.push_str("/");
            //         lname.push_str(&self.file_list.items[i].filename);
            //         utils::remove_link(lname);
            //     }
            //     utils::LinkStatus::ValidNoLink => {
            //         let mut lname = self.conf.dlinks.clone();
            //         lname.push_str("/");
            //         lname.push_str(&self.file_list.items[i].filename);
            //         if let Some(_lname) =
            //             utils::make_link(self.file_list.items[i].path_buf.clone(), lname)
            //         {
            //             ()
            //         } else {
            //             // TODO: display error message
            //         }
            //     }
            //     _ => self.show_error = true,
            // }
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

        App::render_header(header_area, buf);
        App::render_footer(footer_area, buf);
        self.render_list(list_area, buf);
        self.render_selected_item(item_area, buf);
    }
}

/// Rendering logic for the app
impl App {
    fn render_header(area: Rect, buf: &mut Buffer) {
        Paragraph::new("scruddy - a friendly scruffy script linking buddy")
            .bold()
            .centered()
            .render(area, buf);
    }

    fn render_footer(area: Rect, buf: &mut Buffer) {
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

        let text = match self.show_error {
            false => info,
            true => vec![
                Line::from("ERROR: cannot link or unlink existing files/links")
                    .fg(palette.bg)
                    .bg(palette.error),
            ],
        };

        // We show the list item's info under the list in this paragraph
        let block = Block::new()
            .title(Line::raw("Info").centered())
            .borders(Borders::TOP)
            .border_set(symbols::border::PLAIN)
            // .border_style(palette.secondary)
            .bg(palette.bg)
            .padding(Padding::horizontal(1));

        // We can now render the item info
        Paragraph::new(text)
            .block(block)
            .fg(palette.fg)
            .wrap(Wrap { trim: false })
            .render(area, buf);
        self.show_error = false;
        self.show_theme = false;
    }

    fn get_info(&self, item: &FileData) -> Vec<Line<'_>> {
        // let palette = self.theme.palette();
        // let mut txt = item.lnkparent.clone();
        // txt.push_str("/");
        // txt.push_str(&item.filename);
        // txt.push_str(" -> ");
        // txt.push_str(&item.link);
        // let mut sdirtxt = Line::from("Scripts directory: ".to_string());
        // if item.in_scripts {
        //     sdirtxt.push_span(item.path_buf.display().to_string());
        // }
        // let mut ldirtxt = Line::from("Links directory:   ".to_string());
        // if item.in_links {
        //     ldirtxt.push_span(item.lnkparent.clone() + "/" + &item.filename);
        //     // ldirtxt.push_span(item.path_buf.display().to_string());
        // }
        // let theme_name = match self.show_theme {
        //     false => Line::from(""),
        //     true => Line::from("Theme: ".to_string() + &self.theme.name.to_string()),
        // };
        // debug!("{:?}", item);
        // let st = match item.status {
        //     ValidLink => vec![Span::styled(
        //         txt,
        //         Style::default().bg(palette.success).fg(palette.bg),
        //     )],
        //     ValidNoLink => vec![
        //         Span::styled(
        //             message::get_status_message(item.status.clone()),
        //             Style::default(),
        //         ),
        //         " ".into(),
        //         Span::styled(self.conf.dlinks.to_string(), Style::default()),
        //     ],
        //     EInvalidFile => vec![Span::styled(
        //         message::get_status_message(item.status.clone()),
        //         Style::default().fg(palette.error),
        //     )],
        //     EInvalidLink => vec![Span::styled(
        //         // message::get_status_message(item.status.clone()),
        //         txt,
        //         Style::default().bg(palette.error).fg(palette.bg),
        //     )],
        //     ENoFile => vec![
        //         Span::styled(
        //             message::get_status_message(item.status.clone()),
        //             Style::default(),
        //         ),
        //         " ".into(),
        //         Span::styled(self.conf.dlinks.to_string(), Style::default()),
        //     ],
        //     Error => vec![Span::styled(
        //         message::get_status_message(item.status.clone()),
        //         Style::default().fg(palette.error),
        //     )],
        // };
        // let l = vec![ldirtxt, sdirtxt, Line::from(st), theme_name];
        // l
        let ldirtxt = Line::from("Links directory:   ".to_string());
        let l = vec![ldirtxt];
        l
    }
}

// const fn alternate_colors(palette: ThemePalette, i: usize) -> Color {
//     if i.is_multiple_of(2) {
//         palette.bg
//     } else {
//         palette.bg
//     }
// }

// impl From<&FileData> for ListItem<'_> {
fn from(palette: ThemePalette, value: &FileData, _dest: String) -> ListItem<'_> {
    // if value.is_dir {
    //     return ListItem::new(Line::styled(format!("{}", value.parent), palette.muted));
    // }
    // let lnk = utils::get_link(&value.path_buf, &dest);
    // let status = &value.status;
    // let line = match status {
    //     EInvalidLink | Error | EInvalidFile => Line::styled(
    //         format!("   ✗ {}", value.path_buf.to_str().unwrap()),
    //         Style::default().fg(palette.error),
    //     ),
    //     ValidLink => Line::styled(
    //         format!("   ✓ {}", value.path_buf.to_str().unwrap()),
    //         Style::default().fg(palette.accent),
    //     ),
    //     ENoFile | ValidNoLink => Line::styled(
    //         format!("   ☐ {}", value.path_buf.to_str().unwrap()),
    //         Style::default().fg(palette.fg),
    //     ),
    // };
    let line = "".to_string();
    ListItem::new(line)
}
