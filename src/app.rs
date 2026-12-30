use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    layout::{Constraint, Layout},
    widgets::{Block, List, ListState, Paragraph},
};

#[derive(Default)]
pub struct App {
    selected: usize,
    exit: bool,
}

impl App {
    pub fn run(
        &mut self,
        terminal: &mut DefaultTerminal,
    ) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_event()?;
        }

        Ok(())
    }

    fn handle_event(&mut self) -> io::Result<()> {
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Press {
                return Ok(());
            }

            match key.code {
                KeyCode::Char('q') => self.exit = true,
                KeyCode::Up => self.selected = self.selected.saturating_sub(1),
                KeyCode::Down => self.selected = (self.selected + 1).min(3),
                _ => {}
            }
        }

        Ok(())
    }

    fn render(&self, frame: &mut Frame) {
        let [body, footer] = Layout::vertical([
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(frame.area());

        let [sidebar, workspace] = Layout::horizontal([
            Constraint::Length(24),
            Constraint::Min(1),
        ])
        .areas(body);

        let menu = List::new([
            "Home",
            "Git",
            "Scripts",
            "Settings",
        ])
        .block(Block::bordered().title(" Plugins "))
        .highlight_symbol(" > ")
        .highlight_style(ratatui::style::Color::Cyan);

        let mut state = ListState::default()
            .with_selected(Some(self.selected));

        frame.render_stateful_widget(menu, sidebar, &mut state);

        let content = match self.selected {
            0 => "Hello, Toolbox!",
            1 => "Git Plugin",
            2 => "Scripts Plugin",
            3 => "Settings",
            _ => "",
        };

        frame.render_widget(
            Paragraph::new(content)
                .block(Block::bordered().title(" Workspace ")),
            workspace,
        );

        frame.render_widget(
            Paragraph::new(" ↑↓ Navigate | Q Quit "),
            footer,
        );
    }
}