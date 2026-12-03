use std::ops::{BitAndAssign, BitOrAssign, BitXorAssign};

use crate::errors::{FenErr, Result};

pub const START_FEN: &'static str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Piece { Pawn, Knight, Bishop, Rook, Queen, King }

impl Piece {
    fn from_fen_char(c: char) -> Option<Self> {
        match c.to_ascii_lowercase() {
            'p' => Some(Self::Pawn),
            'n' => Some(Self::Knight),
            'b' => Some(Self::Bishop),
            'r' => Some(Self::Rook),
            'q' => Some(Self::Queen),
            'k' => Some(Self::King),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Color { White, Black }

enum Rank { One, Two, Three, Four, Five, Six, Seven, Eight }
enum File { A, B, C, D, E, F, G, H }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Square {
    A1, B1, C1, D1, E1, F1, G1, H1, // least significant byte...
    A2, B2, C2, D2, E2, F2, G2, H2,
    A3, B3, C3, D3, E3, F3, G3, H3,
    A4, B4, C4, D4, E4, F4, G4, H4,
    A5, B5, C5, D5, E5, F5, G5, H5,
    A6, B6, C6, D6, E6, F6, G6, H6,
    A7, B7, C7, D7, E7, F7, G7, H7,
    A8, B8, C8, D8, E8, F8, G8, H8, // most significant byte...
}

impl Square {
    #[inline]
    const fn from_index(i: u8) -> Self {
        debug_assert!(i < 64);
        // SAFETY: from SQUARE, only 64 repr(u8) variants
        unsafe { core::mem::transmute(i) }
    }

    fn from_algebraic(s: &str) -> Option<Square> {
        match *s.as_bytes() {
            [f @ b'a'..=b'h', r @ b'1'..=b'8'] => { // pattern matching magic I don't understand
                Some(Square::from_index((r - b'1') * 8 + (f - b'a')))
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[repr(transparent)]
pub struct BitBoard(pub u64); // each byte is a rank with each bit representing a file of that rank

impl BitBoard {
    pub const EMPTY: Self = Self(0);
    #[inline] const fn from_sq(sq: Square) -> Self { Self(1u64 << sq as u8) }
    #[inline] const fn has(self, sq: Square) -> bool { (self.0 >> sq as u8) & 1 != 0 }
    #[inline] const fn count(self) -> u32 { self.0.count_ones() }
}

impl Iterator for BitBoard {
    type Item = Square;

    #[inline]
    fn next(&mut self) -> Option<Square> {
        if self.0 == 0 { return None; }
        let sq = self.0.trailing_zeros() as u8; // 00100100 = 2
        self.0 &= self.0 - 1;                   // 00100100 & 00100010 = 00100000
        Some(Square::from_index(sq))            // 2 -> C1
    }
}

impl BitOrAssign for BitBoard {
    fn bitor_assign(&mut self, rhs: Self) {
        self.0 |= rhs.0
    }
}

impl BitAndAssign for BitBoard {
    fn bitand_assign(&mut self, rhs: Self) {
        self.0 &= rhs.0
    }
}

impl BitXorAssign for BitBoard {
    fn bitxor_assign(&mut self, rhs: Self) {
        self.0 ^= rhs.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct CastleRights(pub u8);

impl CastleRights {
    // default is 1111 at start of game
    pub const WK: u8 = 0b0001;
    pub const WQ: u8 = 0b0010;
    pub const BK: u8 = 0b0100;
    pub const BQ: u8 = 0b1000;

    #[inline] const fn has(self, flag: u8) -> bool { self.0 & flag != 0 }
    // run whenever a rook moves, a king moves, or a rook is captured
    #[inline] fn update(&mut self, from: Square, to: Square) {
        self.0 &= CASTLE_MASK[from as usize] & CASTLE_MASK[to as usize];
    }
}

const CASTLE_MASK: [u8; 64] = {
    let mut m = [0b1111; 64];
    m[0]  = 0b1101; // a1 rook: lose WQ
    m[7]  = 0b1110; // h1 rook: lose WK
    m[4]  = 0b1100; // e1 king: lose both white
    m[56] = 0b0111; // a8 rook: lose BQ
    m[63] = 0b1011; // h8 rook: lose BK
    m[60] = 0b0011; // e8 king: lose both black
    m
};

pub struct Board {
    pub pieces: [[BitBoard; 6]; 2], // bitboards for each piece, for each color
    pub occupancy: [BitBoard; 2], // where all the pieces are for each color
    pub mailbox: [Option<(Piece, Color)>; 64], // typed occupancy for O(1) lookup

    pub castling: CastleRights,
    pub side: Color, // which color's turn it is to move
    pub enpas: Option<Square>, // the square where an en passant is possible
    pub fifty_move: u16, // increments for every move that isn't a capture or pawn move
    pub fullmove: u16, // number of moves that both white and black have taken
}

impl Board {
    /// Caluculates the ply of the game given the number of fullmoves
    #[inline] fn ply(&self) -> u16 { (self.fullmove - 1) * 2 + self.side as u16 }

    #[inline] pub fn put(&mut self, color: Color, piece: Piece, sq: Square) {
        let bb = BitBoard::from_sq(sq);
        self.pieces[color as usize][piece as usize] |= bb;
        self.occupancy[color as usize] |= bb;
        self.mailbox[sq as usize] = Some((piece, color));
    }

    fn from_fen(fen: String) -> Result<Self> {
        let fields: Vec<&str> = fen.split_whitespace().collect();

        if fields.len() != 6 { return Err(FenErr::FieldCount)? } // also ensures indicies work

        let side = match fields[1] {
            "w" => Color::White,
            "b" => Color::Black,
            s => return Err(FenErr::ActiveColor(s.into()))?
        };

        let castling = parse_castle_rights(fields[2])?;

        let enpas = match fields[3] {
            "-" => None,
            s => Some(Square::from_algebraic(s).ok_or(FenErr::EnPas(s.into()))?),
        };

        let fifty_move: u16 = fields[4].parse()?;
        let fullmove: u16 = fields[5].parse()?;

        let mut board = Self {
            pieces: [[BitBoard::EMPTY; 6]; 2],
            occupancy: [BitBoard::EMPTY; 2],
            mailbox: [None; 64],
            side, castling, enpas, fifty_move, fullmove: fullmove.max(1) };

        parse_placement(&mut board, fields[0])?;

        Ok(board)
    }

    fn to_fen(&self) -> String {
        todo!()
    }
}

fn parse_placement(board: &mut Board, pos: &str) -> Result<()> {
    let ranks: Vec<&str> = pos.split('/').collect();

    if ranks.len() != 8 { return Err(FenErr::RankCount)? }

    for (r, rank) in ranks.into_iter().rev().enumerate() {
        let mut file = 0u8;
        for c in rank.chars() {
            match c {
                '1'..='8' => file += c as u8 - b'0',
                _ => {
                    if file >= 8 { return Err(FenErr::Placement(c))? }
                    let color = if c.is_lowercase() { Color::Black } else { Color::White };
                    let piece = Piece::from_fen_char(c).ok_or(FenErr::Placement(c))?;

                    let sq = Square::from_index(r as u8 * 8 + file);

                    board.put(color, piece, sq);
                }
            }
        }
        if file != 8 { return Err(FenErr::FileCount)? }
    }

    Ok(())
}

fn parse_castle_rights(string: &str) -> Result<CastleRights> {
    let mut rights = 0u8;

    if string == "-" { return Ok(CastleRights(rights)) }

    for char in string.chars() {
        match char {
            'K' => rights |= CastleRights::WK,
            'Q' => rights |= CastleRights::WQ,
            'k' => rights |= CastleRights::BK,
            'q' => rights |= CastleRights::BQ,
            c   => return Err(FenErr::CastleRights(c))?
        }
    }

    Ok(CastleRights(rights))
}
