use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::types::Dir;

#[derive(Clone, Debug)]
pub enum Command {
    Dir(Dir),
    Confirm,
    Back,
    Pause,
    Quit,
    Restart,
    Mute,
    Char(char),
    Resize(u16, u16),
}

pub fn poll(timeout: Duration) -> std::io::Result<Vec<Command>> {
    let mut out = Vec::new();
    let mut remaining = timeout;
    loop {
        let start = std::time::Instant::now();
        if !event::poll(remaining)? {
            break;
        }
        match event::read()? {
            Event::Key(k) if k.kind != KeyEventKind::Release => {
                if k.modifiers.contains(KeyModifiers::CONTROL)
                    && matches!(k.code, KeyCode::Char('c') | KeyCode::Char('C'))
                {
                    out.push(Command::Quit);
                    continue;
                }
                if let Some(cmd) = map_key(k.code) {
                    out.push(cmd);
                }
            }
            Event::Resize(w, h) => out.push(Command::Resize(w, h)),
            _ => {}
        }
        let used = start.elapsed();
        if used >= remaining {
            break;
        }
        remaining -= used;
        if !out.is_empty() && remaining < Duration::from_millis(2) {
            break;
        }
    }
    Ok(out)
}

fn map_key(code: KeyCode) -> Option<Command> {
    Some(match code {
        KeyCode::Up | KeyCode::Char('w') | KeyCode::Char('W') | KeyCode::Char('k') => {
            Command::Dir(Dir::Up)
        }
        KeyCode::Down | KeyCode::Char('s') | KeyCode::Char('S') | KeyCode::Char('j') => {
            Command::Dir(Dir::Down)
        }
        KeyCode::Left | KeyCode::Char('a') | KeyCode::Char('A') | KeyCode::Char('h') => {
            Command::Dir(Dir::Left)
        }
        KeyCode::Right | KeyCode::Char('d') | KeyCode::Char('D') | KeyCode::Char('l') => {
            Command::Dir(Dir::Right)
        }
        KeyCode::Enter | KeyCode::Char(' ') => Command::Confirm,
        KeyCode::Esc => Command::Back,
        KeyCode::Char('p') | KeyCode::Char('P') => Command::Pause,
        KeyCode::Char('q') | KeyCode::Char('Q') => Command::Quit,
        KeyCode::Char('r') | KeyCode::Char('R') => Command::Restart,
        KeyCode::Char('m') | KeyCode::Char('M') => Command::Mute,
        KeyCode::Char(c) => Command::Char(c),
        KeyCode::Backspace => Command::Char('\u{8}'),
        _ => return None,
    })
}

impl Command {
    pub fn as_menu_delta(&self) -> Option<i32> {
        match self {
            Command::Dir(Dir::Up) => Some(-1),
            Command::Dir(Dir::Down) => Some(1),
            _ => None,
        }
    }

    pub fn as_cycle(&self) -> Option<i32> {
        match self {
            Command::Dir(Dir::Left) => Some(-1),
            Command::Dir(Dir::Right) => Some(1),
            _ => None,
        }
    }
}
