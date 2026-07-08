use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevocationCircuitPublicInputs {
    pub revocation_root: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RevocationCircuitWitness {
    pub accumulator_witness: Vec<u8>,
    pub credential_identifier: Vec<u8>,
}
