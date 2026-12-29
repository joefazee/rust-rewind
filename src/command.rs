use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Command {
    Set { key: String, value: String },
    Get { key: String },
    Del { key: String },
    Undo,
}

#[derive(Debug, PartialEq)]
pub enum ParseError {
    Empty,
    Arguments,
    Unknown(String),
}

impl Command {
    /// Turns one line of text into a command.
    ///
    /// ```
    /// use rewind::Command;
    ///
    /// let command = Command::parse("GET theme").unwrap();
    /// assert_eq!(command.to_string(), "GET theme");
    /// ```
    pub fn parse(line: &str) -> Result<Self, ParseError> {
        let words: Vec<&str> = line.split_whitespace().collect();

        match words[..] {
            ["SET", key, value] => Ok(Command::Set {
                key: key.to_string(),
                value: value.to_string(),
            }),
            ["GET", key] => Ok(Command::Get {
                key: key.to_string(),
            }),
            ["DEL", key] => Ok(Command::Del {
                key: key.to_string(),
            }),
            ["UNDO"] => Ok(Command::Undo),
            ["SET" | "GET" | "DEL" | "UNDO", ..] => Err(ParseError::Arguments),
            [name, ..] => Err(ParseError::Unknown(name.to_string())),
            [] => Err(ParseError::Empty),
        }
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Command::Set { key, value } => write!(f, "SET {key} {value}"),
            Command::Get { key } => write!(f, "GET {key}"),
            Command::Del { key } => write!(f, "DEL {key}"),
            Command::Undo => write!(f, "UNDO"),
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "type a command"),
            ParseError::Arguments => write!(f, "wrong number of arguments"),
            ParseError::Unknown(name) => write!(f, "unknown command {name}"),
        }
    }
}

impl std::error::Error for ParseError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_back_what_it_writes() {
        for line in ["SET theme dark", "GET theme", "DEL theme", "UNDO"] {
            let command = Command::parse(line).unwrap();
            assert_eq!(command.to_string(), line);
        }
    }
}
