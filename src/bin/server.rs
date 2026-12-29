use axum::{Router, extract::State, http::StatusCode, routing::post};
use rewind::{Command, Store, session};
use std::error::Error;
use std::fmt::Display;
use std::fs::File;
use std::io::{self, BufReader, Write};
use std::sync::{Arc, Mutex};
use tokio::net::TcpListener;

struct Journal {
    file: File,
    store: Store,
}

impl Journal {
    fn open(path: &str) -> io::Result<Self> {
        let file = File::options()
            .read(true)
            .append(true)
            .create(true)
            .open(path)?;
        let mut store = Store::default();
        session(BufReader::new(&file), io::sink(), &mut store)?;
        Ok(Journal { file, store })
    }

    fn run(&mut self, command: Command) -> io::Result<String> {
        if !matches!(command, Command::Get { .. }) {
            let line = format!("{command}\n");
            self.file.write_all(line.as_bytes())?;
        }
        Ok(self.store.run(command))
    }
}

type Shared = Arc<Mutex<Journal>>;
type Refusal = (StatusCode, String);

fn refuse(code: StatusCode, error: impl Display) -> Refusal {
    (code, format!("error: {error}\n"))
}

async fn handle(State(journal): State<Shared>, line: String) -> Result<String, Refusal> {
    let command = Command::parse(&line).map_err(|e| refuse(StatusCode::BAD_REQUEST, e))?;
    let answer = journal.lock().unwrap().run(command);
    let answer = answer.map_err(|e| refuse(StatusCode::INTERNAL_SERVER_ERROR, e))?;
    Ok(answer + "\n")
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let journal = Journal::open("rewind.journal")?;
    let app = Router::new()
        .route("/", post(handle))
        .with_state(Arc::new(Mutex::new(journal)));

    let listener = TcpListener::bind("127.0.0.1:8028").await?;
    println!("Rewind is live on http://{}", listener.local_addr()?);
    axum::serve(listener, app).await?;
    Ok(())
}
