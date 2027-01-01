use chess::{Board, ChessMove};
use pleco::bots::IterativeSearcher;
use pleco::tools::Searcher;
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::{
    env,
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    str::FromStr,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Difficulty {
    VeryEasy,
    Easy,
    Hard,
    VeryHard,
    Max,
}

impl Difficulty {
    pub fn label(self) -> &'static str {
        match self {
            Self::VeryEasy => "V. EASY",
            Self::Easy => "EASY",
            Self::Hard => "HARD",
            Self::VeryHard => "V. HARD",
            Self::Max => "MAX",
        }
    }

    pub(crate) fn search_depth(self) -> u16 {
        match self {
            Self::VeryEasy => 2,
            Self::Easy => 3,
            Self::Hard => 4,
            Self::VeryHard => 5,
            Self::Max => 6,
        }
    }
}

pub struct Engine {
    difficulty: Difficulty,
    command: Option<Vec<String>>,
    uci_worker: Option<Sender<UciSearchRequest>>,
    search: Option<Receiver<Result<ChessMove, String>>>,
    error: Option<String>,
}

struct UciSearchRequest {
    fen: String,
    depth: u16,
    response: Sender<Result<ChessMove, String>>,
}

impl Engine {
    pub fn new(difficulty: Difficulty, command: Option<Vec<String>>) -> Self {
        Self {
            difficulty,
            command,
            uci_worker: None,
            search: None,
            error: None,
        }
    }

    pub fn set_difficulty(&mut self, difficulty: Difficulty) {
        self.difficulty = difficulty;
    }

    pub fn is_thinking(&self) -> bool {
        self.search.is_some()
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn report_error(&mut self, error: String) {
        eprintln!("Chess engine error: {error}");
        self.error = Some(error);
    }

    pub fn clear_error(&mut self) {
        self.error = None;
    }

    pub fn cancel(&mut self) {
        self.search = None;
    }

    pub fn start_search(&mut self, board: Board) {
        let fen = board.to_string();
        let difficulty = self.difficulty;
        let (sender, receiver) = mpsc::channel();
        self.error = None;
        if let Some(command) = &self.command {
            let worker = self.uci_worker.get_or_insert_with(|| {
                let command = command.clone();
                let (worker_sender, worker_receiver) = mpsc::channel();
                std::thread::spawn(move || uci_engine_worker(&command, worker_receiver));
                worker_sender
            });
            let request = UciSearchRequest {
                fen,
                depth: difficulty.search_depth(),
                response: sender,
            };
            if let Err(error) = worker.send(request) {
                self.error = Some(format!("UCI engine worker stopped: {error}"));
                self.search = None;
                return;
            }
        } else {
            std::thread::spawn(move || {
                let result = find_best_move(&fen, difficulty);
                let _ = sender.send(result);
            });
        }
        self.search = Some(receiver);
    }

    pub fn poll_search(&mut self) -> Option<Result<ChessMove, String>> {
        let result = match self.search.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                Err("Engine search stopped without returning a move.".to_string())
            }
        };
        self.search = None;
        Some(result)
    }
}

pub fn parse_engine_command(
    mut args: impl Iterator<Item = String>,
) -> Result<Option<Vec<String>>, String> {
    let mut command = None;
    while let Some(arg) = args.next() {
        let value = if let Some(value) = arg.strip_prefix("--engine-command=") {
            value.to_string()
        } else if arg == "--engine-command" {
            args.next().ok_or_else(|| {
                "Missing value for --engine-command. Usage: --engine-command=\"<program> [args...]\""
                    .to_string()
            })?
        } else {
            return Err(format!(
                "Unknown argument: {arg}\nUsage: chess-rs [--engine-command=\"<program> [args...]\"]"
            ));
        };
        if command.is_some() {
            return Err("--engine-command may only be specified once.".to_string());
        }
        let mut parts = split_command(&value)?;
        if parts.is_empty() {
            return Err("--engine-command cannot be empty.".to_string());
        }
        if let Some(program) = parts.first_mut()
            && let Some(suffix) = program.strip_prefix("~/")
        {
            let home = env::var("HOME")
                .map_err(|_| "Cannot expand '~' in --engine-command: HOME is not set.")?;
            *program = format!("{home}/{suffix}");
        }
        command = Some(parts);
    }
    Ok(command)
}

fn split_command(command: &str) -> Result<Vec<String>, String> {
    let mut parts = Vec::new();
    let mut part = String::new();
    let mut quote = None;
    let mut escaped = false;
    let mut started = false;

    for character in command.chars() {
        if escaped {
            part.push(character);
            escaped = false;
            started = true;
        } else if character == '\\' && quote != Some('\'') {
            escaped = true;
            started = true;
        } else if let Some(delimiter) = quote {
            if character == delimiter {
                quote = None;
            } else {
                part.push(character);
            }
            started = true;
        } else if character == '\'' || character == '"' {
            quote = Some(character);
            started = true;
        } else if character.is_whitespace() {
            if started {
                parts.push(std::mem::take(&mut part));
                started = false;
            }
        } else {
            part.push(character);
            started = true;
        }
    }
    if escaped {
        return Err("Invalid --engine-command: trailing backslash.".to_string());
    }
    if quote.is_some() {
        return Err("Invalid --engine-command: unterminated quote.".to_string());
    }
    if started {
        parts.push(part);
    }
    Ok(parts)
}

fn find_best_move(fen: &str, difficulty: Difficulty) -> Result<ChessMove, String> {
    let board = pleco::Board::from_fen(fen)
        .map_err(|error| format!("Could not convert position for Pleco: {error:?}"))?;
    let best_move = IterativeSearcher::best_move(board, difficulty.search_depth());
    ChessMove::from_str(&best_move.stringify())
        .map_err(|error| format!("Pleco returned an invalid move: {error}"))
}

fn uci_engine_worker(command: &[String], requests: Receiver<UciSearchRequest>) {
    let mut session: Option<UciSession> = None;
    while let Ok(request) = requests.recv() {
        if session.is_none() {
            match UciSession::start(command) {
                Ok(started) => session = Some(started),
                Err(error) => {
                    let _ = request.response.send(Err(error));
                    continue;
                }
            }
        }

        let result = session
            .as_mut()
            .expect("UCI session is initialized")
            .best_move(&request.fen, request.depth);
        if result.is_err()
            && let Some(failed_session) = session.take()
        {
            failed_session.terminate();
        }
        let _ = request.response.send(result);
    }

    if let Some(session) = session {
        session.shutdown();
    }
}

struct UciSession {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
}

impl UciSession {
    fn start(command: &[String]) -> Result<Self, String> {
        let (program, args) = command
            .split_first()
            .ok_or_else(|| "No program was specified for the UCI engine.".to_string())?;
        let mut child = Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|error| format!("Could not start UCI engine '{program}': {error}"))?;
        let Some(stdin) = child.stdin.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Could not open UCI engine stdin.".to_string());
        };
        let Some(stdout) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Could not open UCI engine stdout.".to_string());
        };
        let mut session = Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
        };
        let initialization = (|| {
            write_uci_command(&mut session.stdin, "uci")?;
            read_uci_response(&mut session.stdout, "uciok")?;
            write_uci_command(&mut session.stdin, "isready")?;
            read_uci_response(&mut session.stdout, "readyok")?;
            Ok(())
        })();
        if let Err(error) = initialization {
            session.terminate();
            return Err(error);
        }
        Ok(session)
    }

    fn best_move(&mut self, fen: &str, depth: u16) -> Result<ChessMove, String> {
        write_uci_command(&mut self.stdin, &format!("position fen {fen}"))?;
        write_uci_command(&mut self.stdin, &format!("go depth {depth}"))?;
        let response = read_uci_response(&mut self.stdout, "bestmove")?;
        let best_move = response
            .split_whitespace()
            .nth(1)
            .ok_or_else(|| "UCI engine returned an empty bestmove response.".to_string())?;
        ChessMove::from_str(best_move)
            .map_err(|error| format!("UCI engine returned invalid move '{best_move}': {error}"))
    }

    fn shutdown(mut self) {
        let _ = write_uci_command(&mut self.stdin, "quit");
        let _ = self.child.wait();
    }

    fn terminate(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn write_uci_command(stdin: &mut impl Write, command: &str) -> Result<(), String> {
    writeln!(stdin, "{command}").map_err(|error| format!("Could not write to UCI engine: {error}"))
}

fn read_uci_response(stdout: &mut impl BufRead, expected: &str) -> Result<String, String> {
    let mut line = String::new();
    loop {
        line.clear();
        let bytes = stdout
            .read_line(&mut line)
            .map_err(|error| format!("Could not read from UCI engine: {error}"))?;
        if bytes == 0 {
            return Err(format!("UCI engine exited before returning '{expected}'."));
        }
        if line.split_whitespace().next() == Some(expected) {
            return Ok(line);
        }
    }
}
