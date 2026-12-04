use soroban_sdk::{contracttype, Address, BytesN, Symbol};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReportRecord {
    pub analyst:     Address,
    pub hash:        BytesN<32>,
    pub severity:    u32,    // 3=high  2=medium  1=low
    pub findings:    u32,    // total finding count in the report
    pub anchored_at: u64,    // ledger timestamp at anchor time
    pub scenario:    Symbol, // "upload"|"port_scan"|"brute_force"|"data_exfiltration"|"stellar_account"|"stellar_demo"
}

#[contracttype]
pub enum DataKey {
    Report(BytesN<32>),    // persistent - one entry per unique hash
    AnalystCount(Address), // instance   - reports anchored by this analyst
    Admin,                 // instance   - reserved for future governance
}
