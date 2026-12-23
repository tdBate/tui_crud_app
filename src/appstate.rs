use std::{sync::Mutex, vec};

use crate::elements::{button::Button, grid::Grid, textbox::TextBox, tui_item::TuiItem};

pub struct AppState {
    pub grid: Mutex<Grid>,
    pub data: Mutex<Vec<String>>,
    pub buttons: Mutex<Vec<Button>>,
    pub textboxes: Mutex<Vec<TextBox>>,
    pub focus: Mutex<String>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            grid: Mutex::new(Grid {
                horizontal: vec![vec![2, 1], vec![1, 1, 1]],
                vertical: vec![1, 1],
            }),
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

    pub fn get_textbox_index_by_id(&self, id: String) -> usize {
        let mut guard = self.textboxes.lock().unwrap();
        let textbox_index = guard.iter_mut().position(|item| item.base.id == id);

        match textbox_index {
            None => panic!("no textbox elemtn like this found"),
            Some(i) => i,
        }
    }
}
