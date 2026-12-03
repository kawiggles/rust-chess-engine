#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Piece { Pawn, Knight, Bishop, Rook, Queen, King }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
enum Color { White, Black }

impl Piece {
}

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
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
#[repr(transparent)]
pub struct BitBoard(pub u64); // each byte is a rank with each bit representing a file of that rank

impl BitBoard {
    const EMPTY: Self = Self(0);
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

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
struct CastleRights(u8);

impl CastleRights {
    // default is 1111 at start of game
    const WK: u8 = 0b0001;
    const WQ: u8 = 0b0010;
    const BK: u8 = 0b0100;
    const BQ: u8 = 0b1000;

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
    pieces: [[BitBoard; 6]; 2], // bitboards for each piece, for each color
    occupancy: [BitBoard; 2], // where all the pieces are for each color
    mailbox: [Option<Piece>; 64], // typed occupancy without color

    side: Color, // which color's turn it is to move
    enpas: Option<Square>, // the square where an en passant is possible
    fifty_move: u16, // increments for every move that isn't a capture or pawn move
    fullmove: u16, // number of moves that both white and black have taken
}

impl Board {
    /// Caluculates the ply of the game given the number of fullmoves
    #[inline] fn ply(&self) -> u16 { (self.fullmove - 1) * 2 + self.side as u16 }

}
