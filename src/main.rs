mod appstate;
mod elements;

use crate::appstate::AppState;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseEventKind, read},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, disable_raw_mode, enable_raw_mode},
};
use std::{
    io::{self, Write},
    process,
};

fn main() {
    let state: AppState = AppState::new();
    init();
    render(&state);
}

fn gen_line(width: u16) -> String {
    "=".repeat(width as usize)
}

fn exit_program() {
    execute!(
        io::stdout(),
        Clear(ClearType::All),
        DisableMouseCapture,
        Show,
        MoveTo(0, 0)
    );
    disable_raw_mode();

    process::exit(0);
}

fn init() -> std::io::Result<()> {
    enable_raw_mode()?;
    Ok(())
}

fn process(state: &AppState) -> std::io::Result<()> {
    let mut stdout = io::stdout();
    loop {
        stdout.flush()?;

        //get terminal window size
        let (cols, rows) = terminal::size()?;

        match read()? {
            Event::Key(k) => {
                if k.code == KeyCode::Char('q') {
                    exit_program();
                }

                let focus = state.focus.lock().unwrap().clone();
                if focus.starts_with(&"tb") {
                    {
                        let textbox_index = state.get_textbox_index_by_id(focus);

                        let mut selected_textbox =
                            &mut state.textboxes.lock().unwrap()[textbox_index];

                        match k.code {
                            KeyCode::Backspace => {
                                selected_textbox.value.pop();
                            }
                            KeyCode::Char(c) => {
                                selected_textbox.value.push(c);
                            }
                            _ => {}
                        }
                    }
                }

                render(&state);
            }

            Event::Mouse(m) => {
                if m.kind == MouseEventKind::Down(crossterm::event::MouseButton::Left) {
                    let mut clicked = false;
                    let mut added = false;

                    //button onclick
                    {
                        let buttons = state.buttons.lock().unwrap();
                        for i in 0..buttons.len() {
                            if buttons[i].is_hovered(m.column, m.row) {
                                clicked = true;
                                added = true;

                                {
                                    let index =
                                        state.get_textbox_index_by_id("tbInput".to_string());
                                    let mut data = state.data.lock().unwrap();
                                    let mut textboxes = state.textboxes.lock().unwrap();

                                    data.push(textboxes[index].value.clone());
                                    textboxes[index].value = String::from("");
                                }
                            }
                        }
                    }

                    {
                        let textboxes = state.textboxes.lock().unwrap();
                        //textbox onclick
                        for i in 0..textboxes.len() {
                            if textboxes[i].is_hovered(m.column, m.row) {
                                clicked = true;

                                queue!(
                                    stdout,
                                    MoveTo(textboxes[i].base.x + 1, textboxes[i].base.y + 1),
                                    Show
                                )?;

                                {
                                    *state.focus.lock().unwrap() = textboxes[i].base.id.clone();
                                }
                            }
                        }
                    }

                    if !clicked {
                        {
                            *state.focus.lock().unwrap() = String::from("none");
                            execute!(stdout, Hide)?;
                        }
                    }

                    if added {
                        render(state);
                    }
                }
            }
            _ => {}
        }

        if (cols, rows) != terminal::size()? {
            render(&state);
        }
    }

    Ok(())
}

fn render(state: &AppState) -> std::io::Result<()> {
    //get terminal window size
    let (cols, rows) = terminal::size()?;

    let mut stdout = io::stdout();
    //clear previous screen, etc... , set terminal back to normal
    queue!(
        stdout,
        Clear(ClearType::All),
        Hide,
        EnableMouseCapture,
        MoveTo(0, 0)
    )?;
    stdout.flush()?;

    //draw grid
    {
        let grid = state.grid.lock().unwrap();

        let row_parts_summed: u16 = grid.vertical.iter().sum(); //how many parts summed

        let row_spacedby = (rows as f64 / row_parts_summed as f64).floor() as u16; //how many rows per part
        let mut vertical_sep_line: u16 = 0;
        for (i, row) in grid.vertical.iter().enumerate() {
            //draw row
            vertical_sep_line += row * row_spacedby;
            queue!(stdout, MoveTo(0, vertical_sep_line), Print(gen_line(cols)))?; //vertical

            //draw column
            let column_parts_summed: u16 = grid.horizontal[i].iter().sum(); //how many parts summed
            let column_spacedby = (cols as f64 / column_parts_summed as f64).floor() as u16; //how many rows per part
            let mut horizontal_sep_line: u16 = 0;
            for (_, column) in grid.horizontal[i].iter().enumerate() {
                horizontal_sep_line += column * column_spacedby;
                queue!(
                    stdout,
                    MoveTo(horizontal_sep_line, vertical_sep_line),
                    Print("|")
                )?;
            }

            stdout.flush()?;
        }
    }

    /*
    //list items
    {
        let data = state.data.lock().unwrap();
        for i in 0..data.len() {
            queue!(stdout, MoveTo(0, rows), Print(format!("{}\r\n", data[i])))?;
        }
    }

    //generate buttons
    {
        let buttons = state.buttons.lock().unwrap();
        for i in 0..buttons.len() {
            queue!(
                stdout,
                MoveTo(buttons[i].base.x, buttons[i].base.y),
                Print(buttons[i].draw_button())
            )?;
        }
    }

    //generate textboxes
    {
        let textboxes = state.textboxes.lock().unwrap();
        for i in 0..textboxes.len() {
            queue!(
                stdout,
                MoveTo(textboxes[i].base.x, textboxes[i].base.y),
                Print(textboxes[i].draw())
            )?;
        }
    } */

    execute!(stdout, MoveTo(0, 0))?;
    process(state)?;
    Ok(())
}
