use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialCircuitPublicInputs {
    pub schema_id: String,
    pub issuer_key_digest: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CredentialCircuitWitness {
    pub credential_attributes: Vec<Vec<u8>>,
    pub signature_bytes: Vec<u8>,
}
