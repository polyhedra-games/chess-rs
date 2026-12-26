use chess::{Board, ChessMove, Color, Square};
use std::sync::mpsc::Receiver;
mod game_impl;
mod ui_impl;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Playing,
    Checkmate(Color),
    Stalemate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameMode {
    Pvp,
    Pve,
}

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

pub struct Game {
    board: Board,
    mode: GameMode,
    player_color: Color,
    difficulty: Difficulty,
    legal_moves: Vec<ChessMove>,
    selected: Option<Square>,
    hovering_over: Option<Square>,
    drag_source: Option<Square>,
    last_move: Option<ChessMove>,
    san_moves: Vec<String>,
    history: Vec<(Board, Option<ChessMove>)>,
    engine_search: Option<Receiver<Result<ChessMove, String>>>,
    engine_error: Option<String>,
}

pub struct UI {
    history_scroll: usize,
    screen: Screen,
    selected_mode: GameMode,
    difficulty: Difficulty,
    player_color: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    Menu,
    Game,
}
