use crate::{
    errors::{Result, FenErr},
    board::{Board, BitBoard},
};

const START_FEN: &'static str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

fn parse_fen(fen: String) -> Result<Board> {
    let mut pieces = [[BitBoard; 6]; 2];
    let mut occupancy = [BitBoard; 2];
    let mut mailbox
}
