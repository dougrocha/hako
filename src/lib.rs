pub mod clipboard;
pub mod component;
pub mod mime_type;
pub mod terminal;

pub use component::{Component, Components, Context, EventPropagation, Position};
pub use terminal::{Event, Frame, Terminal};

pub use crossterm::event::KeyCode;

pub mod layout {
    pub use ratatui::layout::{Constraint, Direction, Layout};
}

pub mod style {
    pub use ratatui::style::{Color, Style};
}

pub mod widgets {
    pub use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
}

pub mod image {
    pub use ratatui_image::{
        Resize,
        StatefulImage,
        picker::Picker,
        protocol::StatefulProtocol,
        thread::{ResizeRequest, ResizeResponse, ThreadProtocol},
    };
}

use ratatui::layout::Rect;

/// A ready-made event loop. Implement this trait on your app state, then call
/// `hako::run(state)` to start the TUI.
pub trait App: Sized {
    fn should_quit(&self) -> bool;

    fn handle_event(&mut self, event: &Event);

    fn render(&mut self, frame: &mut Frame<'_>);
}

pub async fn run<A: App>(mut app: A) -> std::io::Result<()> {
    let mut terminal = Terminal::new()?;
    terminal.enter()?;

    loop {
        if app.should_quit() {
            break;
        }

        match terminal.next().await {
            Some(Event::Resize(w, h)) => {
                terminal.resize(Rect::new(0, 0, w, h))?;
                app.handle_event(&Event::Resize(w, h));
            }
            Some(Event::Render) => {
                terminal.draw(|frame| app.render(frame))?;
            }
            Some(event) => {
                app.handle_event(&event);
            }
            None => break,
        }
    }

    terminal.exit()?;
    Ok(())
}
