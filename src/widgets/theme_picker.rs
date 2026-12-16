use crossterm::event::{KeyCode, KeyEvent};
use log::debug;
use ratatui::{
    buffer::Buffer,
    layout::{Constraint, Flex, Layout, Rect},
    prelude::Widget,
    style::{Modifier, Style},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, StatefulWidget},
};
use ratatui_themes::{Color, Theme, ThemeName, ThemePalette};

/// Represents the outcome of a key press inside the picker.
pub enum PickerAction {
    None,
    Selected(Theme),
    Cancelled,
}

/// Generic popup picker supporting any item type that implements `Display`.
pub struct ThemePicker {
    pub title: String,
    pub items: Vec<Theme>,
    pub list_state: ListState,
    pub is_open: bool,
}

impl Default for ThemePicker {
    fn default() -> Self {
        Self::new()
    }
}

impl ThemePicker {
    pub fn new() -> Self {
        let mut list_state = ListState::default();
        let mut tlist: Vec<Theme> = Vec::<Theme>::with_capacity(32);
        for tname in ThemeName::all() {
            tlist.push(Theme::new(*tname));
        }
        list_state.select(Some(0));
        Self {
            title: "Select Theme".to_string(),
            items: tlist,
            list_state,
            is_open: false,
        }
    }

    pub fn open(&mut self) {
        self.is_open = true;
    }

    pub fn close(&mut self) {
        self.is_open = false;
    }

    /// Handles input when open and returns an action for the parent `App` to process.
    pub fn handle_key(&mut self, key: KeyEvent) -> PickerAction {
        match key.code {
            KeyCode::Up | KeyCode::Char('k') => {
                self.previous();
                PickerAction::None
            }
            KeyCode::Down | KeyCode::Char('j') => {
                self.next();
                PickerAction::None
            }
            KeyCode::Enter => {
                self.close();
                if let Some(item) = self.selected_item() {
                    PickerAction::Selected(item)
                } else {
                    PickerAction::Cancelled
                }
            }
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('t') => {
                self.close();
                PickerAction::Cancelled
            }
            _ => PickerAction::None,
        }
    }

    pub fn render(&mut self, area: Rect, buf: &mut Buffer, palette: ThemePalette) {
        if !self.is_open {
            return;
        }

        let height = (self.items.len() as u16 + 2).min(area.height - 2);
        let popup_area = centered_rect(45, height, area);

        // buf.set_style(area, Style::new().add_modifier(Modifier::DIM));
        dim_area(buf, area);

        // 1. Clear underlying cells directly on the buffer
        Clear.render(popup_area, buf);

        let list_items: Vec<ListItem> = self
            .items
            .iter()
            .map(|item| ListItem::new(item.to_string()))
            .collect();

        let list = List::new(list_items)
            .block(
                Block::default()
                    .title(format!(" {} ", self.title))
                    .borders(Borders::ALL)
                    .style(Style::default().bg(palette.bg).fg(palette.fg)),
            )
            .highlight_style(
                Style::default()
                    .bg(palette.selection)
                    .add_modifier(Modifier::BOLD),
            )
            .highlight_symbol("▶ ");

        // 3. Render stateful list directly into the buffer
        StatefulWidget::render(list, popup_area, buf, &mut self.list_state);
    }

    fn next(&mut self) {
        if self.items.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => (i + 1) % self.items.len(),
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    fn previous(&mut self) {
        if self.items.is_empty() {
            return;
        }
        let i = match self.list_state.selected() {
            Some(i) => i.checked_sub(1).unwrap_or(self.items.len() - 1),
            None => 0,
        };
        self.list_state.select(Some(i));
    }

    fn selected_item(&self) -> Option<Theme> {
        self.list_state
            .selected()
            .and_then(|i| self.items.get(i))
            .cloned()
    }
}

fn centered_rect(width: u16, height: u16, area: Rect) -> Rect {
    let vertical = Layout::vertical([Constraint::Length(height)]).flex(Flex::Center);
    let horizontal = Layout::horizontal([Constraint::Length(width)]).flex(Flex::Center);
    debug!("Popup width: {} - height: {}", width, height);
    let [area] = vertical.areas(area);
    let [area] = horizontal.areas(area);
    area
}

// Modifier::DIM on whole buffer did not work properly
// in some terminals (e.g.: konsole)
// so do it manually
fn dim_area(buf: &mut Buffer, area: Rect) {
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let cell = &mut buf[(x, y)];
            cell.modifier.insert(Modifier::DIM);
            cell.fg = darken_color(cell.fg);
            cell.bg = darken_color(cell.bg);
        }
    }
}

fn darken_color(color: Color) -> Color {
    match color {
        Color::Rgb(r, g, b) => Color::Rgb(r / 2, g / 2, b / 2),
        other => other,
    }
}
