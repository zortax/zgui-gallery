use zgui::prelude::*;
use zgui::{component, view};

use super::board::Board;
use super::board_column::BoardColumnProps;
use super::board_header::BoardHeaderProps;
use super::data::{self, Stage};
use super::drag_ghost::DragGhostProps;

/// A kanban board: four columns of cards, moved by menu, keyboard or drag.
#[component]
pub fn Kanban() -> impl IntoView {
    install_stylesheet("block-kanban", include_str!("block.css"));
    let board = Board::new(data::tasks());

    view! {
        column(class = "kanban", node_ref = board.root) {
            BoardHeader(board = board)
            row(class = "kanban__columns") {
                for stage in move || Stage::ALL, key = |stage: &Stage| *stage {
                    BoardColumn(board = board, stage = stage)
                }
            }
            DragGhost(board = board)
        }
    }
}
