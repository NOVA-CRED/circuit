use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresentationCircuitPublicInputs {
    pub challenge_digest: Vec<u8>,
    pub disclosed_attributes: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PresentationCircuitWitness {
    pub hidden_attributes: Vec<Vec<u8>>,
    pub blinding_factors: Vec<Vec<u8>>,
}
