use std::io;

mod actions;
mod archive;
mod crypto;
mod error;
mod fs;
mod gui;
mod navigation;
mod ui;

fn main() {
    println!("Redox File Manager starting...\n");
    let _ = gui::run_gui();
}
