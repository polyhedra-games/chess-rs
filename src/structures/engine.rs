use chess::{Board, ChessMove};
use pleco::bots::IterativeSearcher;
use pleco::tools::Searcher;
use std::str::FromStr;
use std::sync::mpsc::{self, Receiver, TryRecvError};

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
    search: Option<Receiver<Result<ChessMove, String>>>,
    error: Option<String>,
}

impl Engine {
    pub fn new(difficulty: Difficulty) -> Self {
        Self {
            difficulty,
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
        eprintln!("Pleco engine error: {error}");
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
        std::thread::spawn(move || {
            let result = find_best_move(&fen, difficulty);
            let _ = sender.send(result);
        });
        self.error = None;
        self.search = Some(receiver);
    }

    pub fn poll_search(&mut self) -> Option<Result<ChessMove, String>> {
        let result = match self.search.as_ref()?.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => {
                Err("Pleco search stopped without returning a move.".to_string())
            }
        };
        self.search = None;
        Some(result)
    }
}

fn find_best_move(fen: &str, difficulty: Difficulty) -> Result<ChessMove, String> {
    let board = pleco::Board::from_fen(fen)
        .map_err(|error| format!("Could not convert position for Pleco: {error:?}"))?;
    let best_move = IterativeSearcher::best_move(board, difficulty.search_depth());
    ChessMove::from_str(&best_move.stringify())
        .map_err(|error| format!("Pleco returned an invalid move: {error}"))
}
