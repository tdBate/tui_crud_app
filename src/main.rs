use std::io::{self, Write, stdout};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseEventKind, read},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

fn main() {
    println!("Hello, world!");
    render();
}

fn gen_line(width: u16) -> String {
    "=".repeat(width as usize)
}

fn render() -> std::io::Result<()> {
    let data = vec!["alma", "banán", "körte"];
    enable_raw_mode()?;

    execute!(stdout(), Clear(ClearType::All), Hide, EnableMouseCapture)?;
    let mut stdout = io::stdout();
    let (cols, rows) = terminal::size()?;

    execute!(stdout, MoveTo(0, rows / 6))?;
    execute!(stdout, Print(gen_line(cols)))?;

    for i in 0..data.len() {
        execute!(stdout, Print(format!("{}", data[i])))?;
    }

    execute!(stdout, MoveTo(0, 0))?;

    loop {
        stdout.flush()?;

        match read()? {
            Event::Key(k) if k.code == KeyCode::Char('q') => {
                break;
            }
            Event::Mouse(m) => {
                if m.kind == MouseEventKind::Down(crossterm::event::MouseButton::Left) {
                    queue!(stdout, MoveTo(m.column, m.row), Print("alma"))?;
                }
            }
            _ => {}
        }
    }

    execute!(
        stdout,
        Clear(ClearType::All),
        DisableMouseCapture,
        Show,
        MoveTo(0, 0)
    )?;
    disable_raw_mode()?;

    Ok(())
}
