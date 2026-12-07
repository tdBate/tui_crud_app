use std::{sync::Mutex, vec};

use crate::elements::{button::Button, textbox::TextBox, tui_item::TuiItem};

pub struct AppState {
    pub data: Mutex<Vec<String>>,
    pub buttons: Mutex<Vec<Button>>,
    pub textboxes: Mutex<Vec<TextBox>>,
    pub focus: Mutex<String>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            data: Mutex::new(vec![
                String::from("alma"),
                String::from("banán"),
                String::from("körte"),
            ]),
            buttons: Mutex::new(vec![Button {
                base: TuiItem {
                    x: 0,
                    y: 0,
                    width: 20,
                    height: 5,
                },
            }]),
            textboxes: Mutex::new(vec![TextBox {
                base: TuiItem {
                    x: 0,
                    y: 10,
                    width: 20,
                    height: 3,
                },
                value: String::from("asd"),
            }]),
            focus: Mutex::new(String::from("none")),
        }
    }
}
