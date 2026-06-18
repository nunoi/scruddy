use std::collections::BTreeSet;
use std::os::unix::fs;

use crossterm::event::{self, KeyCode};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, List, ListDirection, ListItem, ListState, Paragraph};

use crate::conf;
use crate::filedata::{self, FileData};

const BOXTICK: &str = "    ☑ ";
const BOXEMPTY: &str = "    ☐ ";

pub fn run() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let mut show_popup = false;

    let conf = conf::get_conf(None);
    let fdata = filedata::load_files(&conf);
    let mut list_state = ListState::default().with_selected(Some(0));
    ratatui::run(|terminal| {
        loop {
            terminal.draw(|frame| render(frame, &mut list_state, &fdata, show_popup))?;
            if let Some(key) = event::read()?.as_key_press_event() {
                match key.code {
                    KeyCode::Char('j') | KeyCode::Down => list_state.select_next(),
                    KeyCode::Char('k') | KeyCode::Up => list_state.select_previous(),
                    KeyCode::Char(' ') => show_popup = !show_popup,
                    KeyCode::Char('q') | KeyCode::Esc => break Ok(()),
                    _ => {}
                }
            }
        }
    })
}

fn make_link() {
    // fs::symlink(original_path, link_path)
    // fs::symlink("a.txt", "b.txt").unwrap();
}

/// Render the UI with various lists.
fn render(
    frame: &mut Frame,
    list_state: &mut ListState,
    fdata: &BTreeSet<FileData>,
    show_popup: bool,
) {
    let area = frame.area();
    let constraints = [Constraint::Length(1), Constraint::Fill(1)];
    let layout = Layout::vertical(constraints).spacing(1);
    let [top, first] = frame.area().layout(&layout);

    let title = Line::from_iter([
        Span::from("List Widget").bold(),
        Span::from(" (Press 'q' to quit and arrow keys to navigate)"),
    ]);
    frame.render_widget(title.centered(), top);

    render_list(frame, first, list_state, fdata);
    // render_bottom_list(frame, second);
    if show_popup {
        let popup_block = Block::bordered().title("Popup");
        let centered_area = area.centered(Constraint::Percentage(60), Constraint::Percentage(20));
        // clears out any background in the area before rendering the popup
        frame.render_widget(Clear, centered_area);
        let paragraph = Paragraph::new("Lorem ipsum").block(popup_block);
        frame.render_widget(paragraph, centered_area);
        // another solution is to use the inner area of the block
        // let inner_area = popup_block.inner(centered_area);
        // frame.render_widget(your_widget, inner_area);
    }
}

/// Render a list.
pub fn render_list(
    frame: &mut Frame,
    area: Rect,
    list_state: &mut ListState,
    fdata: &BTreeSet<FileData>,
) {
    let items = get_items(fdata);
    let list = List::new(items)
        // .style(Color::White)
        .highlight_style(Modifier::REVERSED)
        .highlight_symbol("> ");

    frame.render_stateful_widget(list, area, list_state);
}

fn get_items(fdata: &BTreeSet<FileData>) -> Vec<ListItem<'_>> {
    let mut items: Vec<ListItem> = Vec::new();
    let mut last_path = "".to_string();
    for f in fdata {
        if f.parent != last_path {
            let i = ListItem::new(f.parent.clone()).blue();
            items.push(i);
            last_path = f.parent.clone();
        }
        match &f.link {
            Some(_lnk) => {
                let i = ListItem::new(BOXTICK.to_string() + &f.filename).green();
                items.push(i);
            }
            None => {
                let i = ListItem::new(BOXEMPTY.to_string() + &f.filename).gray();
                items.push(i);
            }
        }
    }
    items
}

/// Render a bottom-to-top list.
pub fn render_bottom_list(frame: &mut Frame, area: Rect) {
    let items = [
        "[Remy]: I'm building one now.\nIt even supports multiline text!",
        "[Gusteau]: With enough passion, yes.",
        "[Remy]: But can anyone build a TUI in Rust?",
        "[Gusteau]: Anyone can cook!",
    ];
    let list = List::new(items)
        .style(Color::White)
        .highlight_style(Style::new().yellow().italic())
        .highlight_symbol("> ".red())
        .scroll_padding(1)
        .direction(ListDirection::BottomToTop)
        .repeat_highlight_symbol(true);

    let mut state = ListState::default();
    state.select_first();

    frame.render_stateful_widget(list, area, &mut state);
}

/*

☑ (Standard check in box)
🗹 (Bold check in box)
☐ (Empty box)

*/
