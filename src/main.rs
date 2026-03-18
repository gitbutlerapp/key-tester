use ratatui::{
    DefaultTerminal, Frame, TerminalOptions, Viewport,
    crossterm::{
        self,
        event::{Event, KeyCode, KeyEvent},
    },
    text::{Line, Span},
};

fn main() -> std::io::Result<()> {
    let options = TerminalOptions {
        viewport: Viewport::Inline(1),
    };

    let mut event = None;

    let mut terminal = ratatui::try_init_with_options(options)?;
    let result = app(&mut terminal, &mut event);
    ratatui::try_restore()?;
    result
}

fn app(terminal: &mut DefaultTerminal, previous_event: &mut Option<Event>) -> std::io::Result<()> {
    loop {
        terminal.draw(|frame| render(frame, previous_event))?;
        let event = crossterm::event::read()?;
        *previous_event = Some(event.clone());

        match event {
            Event::Key(key_event) if key_event.code == KeyCode::Char('q') => {
                break Ok(());
            }
            _ => {}
        }
    }
}

fn render(frame: &mut Frame, previous_event: &mut Option<Event>) {
    if let Some(previous_event) = previous_event {
        match previous_event {
            Event::Key(key_event) => {
                let KeyEvent {
                    code,
                    modifiers,
                    kind: _,
                    state: _,
                } = key_event;

                let mut line = Line::default();

                for (modifier, _) in modifiers.iter_names() {
                    line.extend([Span::raw(modifier.to_lowercase()), Span::raw(" ")]);
                }

                match code {
                    KeyCode::Char(c) => {
                        if *c == ' ' {
                            line.push_span(Span::raw("space"));
                        } else {
                            line.push_span(Span::raw(format!("{c}")));
                        }
                    }
                    KeyCode::F(_)
                    | KeyCode::Media(_)
                    | KeyCode::Modifier(_)
                    | KeyCode::Backspace
                    | KeyCode::Enter
                    | KeyCode::Left
                    | KeyCode::Right
                    | KeyCode::Up
                    | KeyCode::Down
                    | KeyCode::Home
                    | KeyCode::End
                    | KeyCode::PageUp
                    | KeyCode::PageDown
                    | KeyCode::Tab
                    | KeyCode::BackTab
                    | KeyCode::Delete
                    | KeyCode::Insert
                    | KeyCode::Null
                    | KeyCode::Esc
                    | KeyCode::CapsLock
                    | KeyCode::ScrollLock
                    | KeyCode::NumLock
                    | KeyCode::PrintScreen
                    | KeyCode::Pause
                    | KeyCode::Menu
                    | KeyCode::KeypadBegin => {
                        line.push_span(Span::raw(format!("{code:?}")));
                    }
                }

                frame.render_widget(line, frame.area());
            }
            Event::FocusGained
            | Event::FocusLost
            | Event::Mouse(_)
            | Event::Paste(_)
            | Event::Resize(_, _) => {
                frame.render_widget(format!("{previous_event:?}"), frame.area());
            }
        }
    } else {
        frame.render_widget("no events received", frame.area());
    }
}
