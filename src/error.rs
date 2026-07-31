#[derive(Debug)]
pub enum RecoveryError {
    DivergingShareLength,
    DuplicateShares(u8),
    NotEnoughShares { received: usize, threshold: u8 },
}

#[derive(Debug)]
pub struct InvalidShareCount;
