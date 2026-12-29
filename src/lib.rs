mod command;

pub use command::{Command, ParseError};
use std::collections::HashMap;
use std::io::{self, BufRead, Write};

#[derive(Debug, Default)]
pub struct Store {
    values: HashMap<String, String>,
    history: Vec<(String, Option<String>)>,
}

impl Store {
    pub fn set(&mut self, key: String, value: String) {
        let old = self.values.insert(key.clone(), value);
        self.history.push((key, old));
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn delete(&mut self, key: &str) -> bool {
        let Some((key, old)) = self.values.remove_entry(key) else {
            return false;
        };
        self.history.push((key, Some(old)));
        true
    }

    pub fn undo(&mut self) -> bool {
        let Some((key, old)) = self.history.pop() else {
            return false;
        };
        match old {
            Some(value) => self.values.insert(key, value),
            None => self.values.remove(&key),
        };
        true
    }

    pub fn run(&mut self, command: Command) -> String {
        let answer = match command {
            Command::Set { key, value } => {
                self.set(key, value);
                "OK"
            }
            Command::Get { key } => self.get(&key).unwrap_or("(nothing)"),
            Command::Del { key } if self.delete(&key) => "OK",
            Command::Del { .. } => "(nothing)",
            Command::Undo if self.undo() => "OK",
            Command::Undo => "nothing to undo",
        };
        answer.to_string()
    }
}

pub fn session(input: impl BufRead, mut output: impl Write, store: &mut Store) -> io::Result<()> {
    for line in input.lines() {
        match Command::parse(&line?) {
            Ok(command) => writeln!(output, "{}", store.run(command))?,
            Err(error) => writeln!(output, "error: {error}")?,
        }
    }
    Ok(())
}
