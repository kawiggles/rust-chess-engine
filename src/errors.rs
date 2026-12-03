use thiserror::Error;

pub type Result<T> = std::result::Result<T, Err>;

#[derive(Error, Debug)]
pub enum Err {
    #[error("fen parsing error: {0}")]
    FenErr(#[from] FenErr),
    #[error("couldn't convert string to number")]
    FromStr(#[from] std::num::ParseIntError),
}

#[derive(Error, Debug)]
pub enum FenErr {
    #[error("input has an incorrect number of fields")]
    FieldCount,
    #[error("active color incorrectly formatted, got {0}")]
    ActiveColor(String),
    #[error("en passant square incorrectly formatted, got {0}")]
    EnPas(String),
    #[error("unknown character found when parsing casting rights: {0}")]
    CastleRights(char),
    #[error("input does not describe the right number of ranks")]
    RankCount,
    #[error("unrecognized piece placement character: {0}")]
    Placement(char),
    #[error("placement characters sum to number other than 8")]
    FileCount,
}
