use soroban_sdk::contracterror;

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum AnchorError {
    AlreadyAnchored    = 1,
    InvalidSeverity    = 2,
    InvalidFindingsCount = 3,
}
