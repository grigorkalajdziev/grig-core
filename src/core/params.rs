use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Params {
    pub blocks: usize,
    pub rounds: usize,
    pub parents: usize,
}
