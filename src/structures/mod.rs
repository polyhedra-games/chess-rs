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

pub struct Game {
    board: Board,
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
}
