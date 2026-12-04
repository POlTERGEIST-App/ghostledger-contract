use soroban_sdk::{symbol_short, Address, Env};
use crate::types::ReportRecord;

pub fn emit_anchor(env: &Env, analyst: &Address, record: &ReportRecord) {
    env.events().publish(
        (symbol_short!("anchor"), analyst.clone()),
        record.clone(),
    );
}
