use crate::constants::*;
use crate::helpers::{draw_piece_sprite, draw_piece_sprite_tinted, draw_rounded_rect};
use crate::structures::{Difficulty, Game, GameMode, Screen, State, UI};
use chess::{Color as ChessColor, Piece};
use macroquad::prelude::*;

const COLOR_DISABLED: Color = Color::from_hex(0x77716b);
const MENU_PANEL_HEIGHT: f32 = 700.0;
const MENU_PANEL_Y: f32 = (WINDOW_HEIGHT as f32 - MENU_PANEL_HEIGHT) / 2.0;
const MENU_TITLE_Y: f32 = 130.0;
const MENU_SUBTITLE_Y: f32 = 200.0;
const MENU_MODE_Y: f32 = 282.0;
const MENU_DIVIDER_Y: f32 = 363.0;
const MENU_DIFFICULTY_LABEL_Y: f32 = 386.0;
const MENU_DIFFICULTY_OPTIONS_Y: f32 = 426.0;
const MENU_PLAY_AS_Y: f32 = 530.0;
const MENU_START_Y: f32 = 676.0;
const SIDEBAR_X: f32 = 860.0;
const SIDEBAR_WIDTH: f32 = 300.0;
const SIDEBAR_RIGHT: f32 = SIDEBAR_X + SIDEBAR_WIDTH;

impl UI {
    pub fn new() -> Self {
        Self {
            history_scroll: 0,
            screen: Screen::Menu,
            selected_mode: GameMode::Pvp,
            difficulty: Difficulty::Hard,
            player_color: ChessColor::White,
        }
    }

    pub fn is_in_menu(&self) -> bool {
        self.screen == Screen::Menu
    }

    pub fn show_menu(&mut self, game: &mut Game, ui_font: &Font, piece_texture: &Texture2D) {
        draw_rounded_rect(
            260.0,
            MENU_PANEL_Y,
            680.0,
            MENU_PANEL_HEIGHT,
            12.0,
            COLOR_BK,
        );
        draw_centered_text(
            "CHESS-RS",
            Rect::new(300.0, MENU_TITLE_Y, 600.0, 70.0),
            48,
            COLOR_WT,
            ui_font,
        );
        draw_centered_text(
            "SELECT YOUR GAME MODE",
            Rect::new(300.0, MENU_SUBTITLE_Y, 600.0, 36.0),
            20,
            COLOR_WT,
            ui_font,
        );
        if draw_menu_tab(
            Rect::new(320.0, MENU_MODE_Y, 260.0, 58.0),
            "PLAYER VS PLAYER",
            self.selected_mode == GameMode::Pvp,
            true,
            ui_font,
        ) {
            self.selected_mode = GameMode::Pvp;
        }
        if draw_menu_tab(
            Rect::new(620.0, MENU_MODE_Y, 260.0, 58.0),
            "PLAYER VS ENGINE",
            self.selected_mode == GameMode::Pve,
            true,
            ui_font,
        ) {
            self.selected_mode = GameMode::Pve;
        }
        draw_line(320.0, MENU_DIVIDER_Y, 880.0, MENU_DIVIDER_Y, 1.0, COLOR_FG);

        let pve_options_enabled = self.selected_mode == GameMode::Pve;
        draw_centered_text(
            "DIFFICULTY",
            Rect::new(320.0, MENU_DIFFICULTY_LABEL_Y, 560.0, 32.0),
            20,
            if pve_options_enabled {
                COLOR_WT
            } else {
                COLOR_DISABLED
            },
            ui_font,
        );
        let difficulties = [
            Difficulty::VeryEasy,
            Difficulty::Easy,
            Difficulty::Hard,
            Difficulty::VeryHard,
            Difficulty::Max,
        ];
        for (index, difficulty) in difficulties.into_iter().enumerate() {
            let rect = Rect::new(
                320.0 + index as f32 * 112.0,
                MENU_DIFFICULTY_OPTIONS_Y,
                104.0,
                58.0,
            );
            if draw_menu_tab(
                rect,
                difficulty.label(),
                self.difficulty == difficulty,
                pve_options_enabled,
                ui_font,
            ) {
                self.difficulty = difficulty;
            }
        }
        draw_centered_text(
            "PLAY AS",
            Rect::new(320.0, MENU_PLAY_AS_Y, 140.0, 100.0),
            20,
            if pve_options_enabled {
                COLOR_WT
            } else {
                COLOR_DISABLED
            },
            ui_font,
        );
        if draw_color_option(
            Rect::new(475.0, MENU_PLAY_AS_Y, 170.0, 100.0),
            self.player_color == ChessColor::White,
            ChessColor::White,
            pve_options_enabled,
            piece_texture,
            ui_font,
        ) {
            self.player_color = ChessColor::White;
        }
        if draw_color_option(
            Rect::new(655.0, MENU_PLAY_AS_Y, 170.0, 100.0),
            self.player_color == ChessColor::Black,
            ChessColor::Black,
            pve_options_enabled,
            piece_texture,
            ui_font,
        ) {
            self.player_color = ChessColor::Black;
        }

        if self.button(
            Rect::new(440.0, MENU_START_Y, 320.0, 62.0),
            "START GAME",
            ui_font,
            true,
        ) {
            game.start_new_game(self.selected_mode, self.player_color, self.difficulty);
            self.history_scroll = 0;
            self.screen = Screen::Game;
        }
    }

    pub fn show_game_ui(&mut self, game: &mut Game, ui_font: &Font, piece_texture: &Texture2D) {
        self.draw_status(game, ui_font, piece_texture);
        self.draw_move_history(game, ui_font);

        const BUTTON_HEIGHT: f32 = 62.5;
        const BUTTON_GAP: f32 = 17.5;
        const MAIN_MENU_BUTTON_HEIGHT: f32 = 55.0;
        let button_cluster_bottom = BOARD_Y + BOARD_SIZE - 40.0;
        let main_menu_y = button_cluster_bottom - MAIN_MENU_BUTTON_HEIGHT;
        let undo_y = main_menu_y - BUTTON_GAP - BUTTON_HEIGHT;
        let new_game_y = undo_y - BUTTON_GAP - BUTTON_HEIGHT;

        if self.button(
            Rect::new(SIDEBAR_X, new_game_y, SIDEBAR_WIDTH, BUTTON_HEIGHT),
            "NEW GAME",
            ui_font,
            true,
        ) {
            game.reset();
            self.history_scroll = 0;
        }
        if self.button(
            Rect::new(SIDEBAR_X, undo_y, SIDEBAR_WIDTH, BUTTON_HEIGHT),
            if game.mode() == GameMode::Pve {
                "UNDO TURN"
            } else {
                "UNDO MOVE"
            },
            ui_font,
            game.can_undo(),
        ) {
            game.undo();
        }
        if self.button(
            Rect::new(
                SIDEBAR_X,
                main_menu_y,
                SIDEBAR_WIDTH,
                MAIN_MENU_BUTTON_HEIGHT,
            ),
            "MAIN MENU",
            ui_font,
            true,
        ) {
            self.screen = Screen::Menu;
        }
    }

    fn draw_status(&self, game: &Game, ui_font: &Font, piece_texture: &Texture2D) {
        let card = Rect::new(SIDEBAR_X, 60.0, SIDEBAR_WIDTH, 180.0);
        draw_rounded_rect(card.x, card.y, card.w, card.h, 10.0, COLOR_BK);

        let (color, title, subtitle) = match game.state() {
            State::Playing => {
                let color = game.side_to_move();
                let title = if color == ChessColor::White {
                    "WHITE TO MOVE"
                } else {
                    "BLACK TO MOVE"
                };
                let engine_turn = game.is_engine_turn();
                let subtitle = if engine_turn && game.engine_error().is_some() {
                    "ENGINE ERROR"
                } else if engine_turn && game.is_engine_thinking() {
                    "ENGINE THINKING"
                } else if game.in_check() {
                    "IN CHECK"
                } else if engine_turn {
                    "ENGINE TURN"
                } else {
                    "YOUR TURN"
                };
                (color, title, subtitle)
            }
            State::Checkmate(winner) => {
                let title = if winner == ChessColor::White {
                    "WHITE WINS"
                } else {
                    "BLACK WINS"
                };
                (winner, title, "CHECKMATE")
            }
            State::Stalemate => (ChessColor::White, "DRAW", "STALEMATE"),
        };

        draw_piece_sprite(
            piece_texture,
            Piece::King,
            color,
            SIDEBAR_X + 22.5,
            120.0,
            60.0,
        );
        draw_text_with_font(title, SIDEBAR_X + 92.5, 145.0, 20, COLOR_WT, ui_font);
        draw_text_with_font(subtitle, SIDEBAR_X + 92.5, 175.0, 18, COLOR_FG, ui_font);
        if let Some(error) = game.engine_error() {
            let short_error: String = error.chars().take(34).collect();
            draw_text_with_font(&short_error, SIDEBAR_X + 22.5, 205.0, 12, COLOR_HV, ui_font);
        }
    }

    fn draw_move_history(&mut self, game: &Game, font: &Font) {
        const FIRST_ROW_Y: f32 = 325.0;
        const ROW_HEIGHT: f32 = 31.25;
        const VISIBLE_ROWS: usize = 8;
        const TRACK_HEIGHT: f32 = ROW_HEIGHT * VISIBLE_ROWS as f32;
        let moves = game.move_history();
        let row_count = moves.len().div_ceil(2);
        let max_scroll = row_count.saturating_sub(VISIBLE_ROWS);
        let list_rect = Rect::new(SIDEBAR_X, FIRST_ROW_Y, SIDEBAR_WIDTH, TRACK_HEIGHT);
        let (mx, my) = mouse_position();
        let (_, wheel_y) = mouse_wheel();
        if list_rect.contains(vec2(mx, my)) && wheel_y != 0.0 {
            let steps = wheel_y.abs().ceil() as usize;
            if wheel_y > 0.0 {
                self.history_scroll = self.history_scroll.saturating_add(steps).min(max_scroll);
            } else {
                self.history_scroll = self.history_scroll.saturating_sub(steps);
            }
        }
        self.history_scroll = self.history_scroll.min(max_scroll);

        draw_text_with_font("MOVE HISTORY", SIDEBAR_X, 292.5, 18, COLOR_WT, font);
        let move_counter = format!("MOVE {:02}", game.move_count());
        let counter_width = measure_text(&move_counter, Some(font), 14, 1.0).width;
        draw_text_with_font(
            &move_counter,
            SIDEBAR_RIGHT - counter_width,
            292.5,
            14,
            COLOR_FG,
            font,
        );
        draw_line(SIDEBAR_X, 311.25, SIDEBAR_RIGHT, 311.25, 1.0, COLOR_FG);

        if !moves.is_empty() {
            let first_row = row_count.saturating_sub(VISIBLE_ROWS + self.history_scroll);
            for visible_index in 0..VISIBLE_ROWS {
                let row = first_row + visible_index;
                if row >= row_count {
                    break;
                }
                let y = FIRST_ROW_Y + visible_index as f32 * ROW_HEIGHT + 22.5;
                draw_text_with_font(&format!("{}.", row + 1), SIDEBAR_X, y, 16, COLOR_FG, font);
                draw_text_with_font(&moves[row * 2], SIDEBAR_X + 32.5, y, 18, COLOR_WT, font);
                if let Some(black_move) = moves.get(row * 2 + 1) {
                    draw_text_with_font(black_move, SIDEBAR_X + 157.5, y, 18, COLOR_WT, font);
                }
            }

            if max_scroll > 0 {
                let thumb_height =
                    (TRACK_HEIGHT * VISIBLE_ROWS as f32 / row_count as f32).max(20.0);
                let thumb_y = FIRST_ROW_Y
                    + (TRACK_HEIGHT - thumb_height)
                        * (1.0 - self.history_scroll as f32 / max_scroll as f32);
                draw_rounded_rect(
                    SIDEBAR_RIGHT - 5.0,
                    FIRST_ROW_Y,
                    3.75,
                    TRACK_HEIGHT,
                    1.875,
                    COLOR_BK,
                );
                draw_rounded_rect(
                    SIDEBAR_RIGHT - 5.0,
                    thumb_y,
                    3.75,
                    thumb_height,
                    1.875,
                    COLOR_FG,
                );
            }
        }
    }

    fn button(&self, rect: Rect, label: &str, font: &Font, enabled: bool) -> bool {
        let (mx, my) = mouse_position();
        let hovered = enabled && rect.contains(vec2(mx, my));
        let bg_color = if hovered { COLOR_HV } else { COLOR_BK };
        let text_color = if enabled { COLOR_WT } else { COLOR_FG };
        draw_rounded_rect(rect.x, rect.y, rect.w, rect.h, 8.0, bg_color);
        draw_centered_text(label, rect, 20, text_color, font);
        hovered && is_mouse_button_pressed(MouseButton::Left)
    }
}

fn draw_menu_option(rect: Rect, selected: bool, enabled: bool) -> bool {
    let (mx, my) = mouse_position();
    let hovered = rect.contains(vec2(mx, my));
    if !enabled {
        draw_rounded_rect(rect.x, rect.y, rect.w, rect.h, 8.0, COLOR_DISABLED);
        draw_rounded_rect(
            rect.x + 2.0,
            rect.y + 2.0,
            rect.w - 4.0,
            rect.h - 4.0,
            6.0,
            COLOR_BK,
        );
    } else if selected {
        draw_rounded_rect(rect.x, rect.y, rect.w, rect.h, 8.0, COLOR_FG);
    } else {
        draw_rounded_rect(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            8.0,
            if hovered { COLOR_MV } else { COLOR_FG },
        );
        draw_rounded_rect(
            rect.x + 2.0,
            rect.y + 2.0,
            rect.w - 4.0,
            rect.h - 4.0,
            6.0,
            COLOR_BK,
        );
    }
    enabled && hovered && is_mouse_button_pressed(MouseButton::Left)
}

fn draw_menu_tab(rect: Rect, label: &str, selected: bool, enabled: bool, font: &Font) -> bool {
    let clicked = draw_menu_option(rect, selected, enabled);
    let text_color = if !enabled {
        COLOR_DISABLED
    } else if selected {
        COLOR_BK
    } else {
        COLOR_WT
    };
    draw_centered_text(label, rect, 17, text_color, font);
    clicked
}

fn draw_color_option(
    rect: Rect,
    selected: bool,
    color: ChessColor,
    enabled: bool,
    piece_texture: &Texture2D,
    font: &Font,
) -> bool {
    let clicked = draw_menu_option(rect, selected, enabled);
    let piece_size = 56.0;
    draw_piece_sprite_tinted(
        piece_texture,
        Piece::King,
        color,
        rect.x + (rect.w - piece_size) / 2.0,
        rect.y + 10.0,
        piece_size,
        if enabled { WHITE } else { COLOR_DISABLED },
    );
    let label = if color == ChessColor::White {
        "WHITE"
    } else {
        "BLACK"
    };
    draw_centered_text(
        label,
        Rect::new(rect.x, rect.y + 74.0, rect.w, 24.0),
        12,
        if !enabled {
            COLOR_DISABLED
        } else if selected {
            COLOR_BK
        } else {
            COLOR_WT
        },
        font,
    );
    clicked
}

fn draw_text_with_font(text: &str, x: f32, y: f32, size: u16, color: Color, font: &Font) {
    draw_text_ex(
        text,
        x,
        y,
        TextParams {
            font: Some(font),
            font_size: size,
            color,
            ..Default::default()
        },
    );
}

fn draw_centered_text(text: &str, rect: Rect, size: u16, color: Color, font: &Font) {
    let dimensions = measure_text(text, Some(font), size, 1.0);
    draw_text_with_font(
        text,
        rect.x + (rect.w - dimensions.width) / 2.0,
        rect.y + (rect.h + dimensions.height) / 2.0,
        size,
        color,
        font,
    );
}
