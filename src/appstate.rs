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
                    id: "btnAdd".to_string(),
                    x: 0,
                    y: 3,
                    width: 10,
                    height: 3,
                },
                label: String::from("Add"),
            }]),
            textboxes: Mutex::new(vec![TextBox {
                base: TuiItem {
                    id: "tbInput".to_string(),
                    x: 0,
                    y: 0,
                    width: 30,
                    height: 3,
                },
                value: String::from(""),
            }]),
            focus: Mutex::new(String::from("none")),
        }
    }
}
