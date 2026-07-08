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
        statement: "Credential non-revocation against the current accumulator state".into(),
        public_inputs: vec!["revocation root".into()],
        private_witnesses: vec!["accumulator witness".into(), "credential identifier witness".into()],
        assumptions: vec!["Accumulator membership soundness".into()],
    }
}
