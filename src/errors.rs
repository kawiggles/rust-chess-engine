use thiserror::Error;

pub type Result<T> = std::result::Result<T, Err>;

#[derive(Error, Debug)]
pub enum Err {
    #[error("fen parsing error: {0}")]
    FenErr(#[from] FenErr),
}

#[derive(Error, Debug)]
pub enum FenErr {

}
