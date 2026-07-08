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
        statement: "Possession of a valid credential and issuer signature".into(),
        public_inputs: vec!["schema identifier".into(), "issuer public key digest".into()],
        private_witnesses: vec!["credential attributes".into(), "signature witness".into()],
        assumptions: vec!["BBS+ signature soundness".into(), "Pedersen commitment binding".into()],
    }
}
