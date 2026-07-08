use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConstraintOutline {
    pub statement: String,
    pub public_inputs: Vec<String>,
    pub private_witnesses: Vec<String>,
    pub assumptions: Vec<String>,
}

pub fn outline() -> ConstraintOutline {
    ConstraintOutline {
        statement: "Selective disclosure with challenge binding and unlinkability".into(),
        public_inputs: vec!["challenge digest".into(), "disclosed attribute commitments".into()],
        private_witnesses: vec!["hidden attributes".into(), "blinding factors".into()],
        assumptions: vec!["Fiat-Shamir soundness".into(), "fresh presentation randomness".into()],
    }
}
