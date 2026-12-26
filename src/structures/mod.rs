use chess::{Board, ChessMove, Color, Square};
mod game_impl;
mod ui_impl;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Playing,
    Checkmate(Color),
    Stalemate,
}

pub struct Game {
    board: Board,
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
}
