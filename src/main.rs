use std::io::{self, Write, stdout};

use crossterm::{
    cursor::MoveTo,
    execute,
    style::Print,
    terminal::{self, Clear, ClearType},
};

fn main() {
    println!("Hello, world!");
    render();
}

fn gen_line(width: u16) -> String {
    "=".repeat(width as usize)
}

fn render() -> std::io::Result<()> {
    execute!(stdout(), Clear(ClearType::All))?;
    let mut stdout = io::stdout();
    let (cols, rows) = terminal::size()?;

    execute!(stdout, MoveTo(0, rows / 2))?;
    execute!(stdout, Print(gen_line(cols)));

    loop {}

    Ok(())
}
