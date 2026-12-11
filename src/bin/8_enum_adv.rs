#![allow(dead_code, unused_variables)]

#[derive(Debug)]
pub enum Command {
    Undo,
    Redo,
    AddText(String),
    MoveCursor(i32, i32),
    Replace { from: String, to: String },
}

impl Command {
    fn get_name(&self) -> String {
        format!("{:?}",self)
    }
}

fn main() {
    let cmd1 = Command::Undo;
    let cmd2 = Command::AddText(String::from("test"));
    let cmd3 = Command::MoveCursor(22, 0);
    let cmd4 = Command::Replace {
        from: String::from("a"),
        to: String::from("b"),
    };

    let jstr = cmd4.get_name();
    println!("{jstr}")
}
