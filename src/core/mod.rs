use ggez::{glam::Vec2, graphics::Rect, Context, GameResult};
use crate::{board::Board, piece::Piece};

mod events;

pub struct MainState {
    piece: Piece,
    board: Board,
}

impl MainState {
    pub fn new(ctx: &mut Context) -> GameResult<MainState> {
        let matrix: Vec<Vec<u8>> = vec![ 
            vec![0, 0, 0,],
            vec![4, 4, 0,],
            vec![0, 4, 4,],
        ];

        let size = 32.;

        let piece = Piece::new(
            ctx,
            matrix,
            Vec2::new(4.0, 1.0),
            size
        );

        let board = Board::new(Rect::new(size * 3., size * 1., size * 10., size * 17.));
        Ok(MainState { piece, board })
    }
}
