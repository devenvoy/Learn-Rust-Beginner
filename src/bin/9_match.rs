#![allow(dead_code, unused)]

//! Demonstrates pattern matching with the `Command` enum.
//!
//! This module shows various match patterns: simple variants, destructuring,
//! match guards, `if let` for single-variant matching, and exhaustive matching.

#[path = "8_enum_adv.rs"]
mod enum_adv;

use enum_adv::Command;

impl Command {
    fn serialize(&self) -> String {
        // used as last expression which return result 
        match self {
            Command::Undo => String::from("{ \"cmd\" : \"undo\" }"),
            Command::Redo => String::from("{ \"cmd\" : \"redo\" }"),
            Command::AddText(s) => {
                format!(
                    "{{ \
                    \"cmd\" : \"add_text\", \
                    \"text\" : \"{s}\" \
                    }}"
                )
            }
            Command::MoveCursor(line, column) => {
                format!(
                    "{{ \
                    \"cmd\" : \"move_cursor\", \
                    \"line\" : \"{line}\", \
                    \"column\" : \"{column}\" \
                    }}"
                )
            }
            Command::Replace { from, to } => {
                format!(
                    "{{ \
                    \"cmd\" : \"replace\", \
                    \"from\" : \"{from}\", \
                    \"to\" : \"{to}\" \
                    }}"
                )
            }
            _ => String::from("")
        }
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

    println!("{}", cmd1.serialize());
    println!("{}", cmd2.serialize());
    println!("{}", cmd3.serialize());
    println!("{}", cmd4.serialize());
}
