use chess::{Board, ChessMove, Color, Square};
mod engine;
mod game_impl;
mod ui_impl;

pub use engine::{Difficulty, Engine, parse_engine_command};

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

pub struct Game {
    board: Board,
    mode: GameMode,
    player_color: Color,
    engine: Engine,
    legal_moves: Vec<ChessMove>,
    selected: Option<Square>,
    hovering_over: Option<Square>,
    drag_source: Option<Square>,
    last_move: Option<ChessMove>,
    san_moves: Vec<String>,
    history: Vec<(Board, Option<ChessMove>)>,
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
