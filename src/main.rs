mod elements;

use std::{
    io::{self, Write, stdout},
    vec,
};

use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseEventKind, read},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, disable_raw_mode, enable_raw_mode},
};

use crate::elements::{button::Button, textbox::TextBox, tui_item::TuiItem};

fn main() {
    println!("Hello, world!");
    render();
}

fn gen_line(width: u16) -> String {
    "=".repeat(width as usize)
}

fn render() -> std::io::Result<()> {
    let data = vec!["alma", "banán", "körte"];
    let buttons: Vec<Button> = vec![Button {
        base: TuiItem {
            x: 0,
            y: 0,
            width: 20,
            height: 5,
        },
    }];
    let textboxes: Vec<TextBox> = vec![TextBox {
        base: TuiItem {
            x: 0,
            y: 10,
            width: 20,
            height: 3,
        },
        value: String::from("asd"),
    }];

    enable_raw_mode()?;

    execute!(stdout(), Clear(ClearType::All), Hide, EnableMouseCapture)?;
    let mut stdout = io::stdout();
    let (cols, rows) = terminal::size()?;

    //generate data
    for i in 0..data.len() {
        execute!(stdout, Print(format!("{}\r\n", data[i])))?;
    }

    //generate buttons
    for i in 0..buttons.len() {
        queue!(
            stdout,
            MoveTo(buttons[i].base.x, buttons[i].base.y),
            Print(buttons[i].draw_button())
        )?;
    }

    //generate textboxes
    for i in 0..textboxes.len() {
        queue!(
            stdout,
            MoveTo(textboxes[i].base.x, textboxes[i].base.y),
            Print(textboxes[i].draw())
        )?;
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
                    //queue!(stdout, MoveTo(m.column, m.row), Print("alma"))?;

                    //button onclick
                    for i in 0..buttons.len() {
                        if buttons[i].is_hovered(m.column, m.row) {
                            execute!(stdout, Print("yes"))?;
                        }
                    }

                    //textbox onclick
                    for i in 0..textboxes.len() {
                        if textboxes[i].is_hovered(m.column, m.row) {
                            queue!(
                                stdout,
                                MoveTo(textboxes[i].base.x + 1, textboxes[i].base.y + 1),
                                Show
                            )?;
                        } else {
                            execute!(stdout, Hide)?;
                        }
                    }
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
