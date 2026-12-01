use crate::c0_model::{C0FoundationConfig, C0QueryResult, C0Request};
use crate::model::PageId;
use sha2::{Digest, Sha256};

const REFERENCE_BRANCHING_FACTOR: u32 = 4;
const REFERENCE_LEAF_SALT_DOMAIN: &[u8] = b"adaptive-vm-policy-lab/c0/leaf-salt/v1";

pub fn run_reference_query(
    config: &C0FoundationConfig,
    request: &C0Request,
) -> Result<C0QueryResult, String> {
    let query_key = request.query_key()?;
    let mut page_id: PageId = 0;
    let mut page_chain = vec![page_id];
    for depth in 0..config.dataset.routing_levels {
        let shift = 64usize
            .checked_sub(2 * (depth + 1))
            .ok_or("invalid C0 reference selector shift")?;
        let selector = ((query_key >> shift) & 0b11) as u32;
        page_id = page_id
            .checked_mul(REFERENCE_BRANCHING_FACTOR)
            .and_then(|value| value.checked_add(1 + selector))
            .ok_or("C0 reference page_id overflow")?;
        page_chain.push(page_id);
    }
    let mut salt_hasher = Sha256::new();
    salt_hasher.update(REFERENCE_LEAF_SALT_DOMAIN);
    salt_hasher.update(page_id.to_be_bytes());
    let salt = salt_hasher.finalize();
    let mut result_hasher = Sha256::new();
    result_hasher.update(salt);
    result_hasher.update(query_key.to_be_bytes());
    Ok(C0QueryResult {
        query_id: request.request_id,
        query_key_hex: request.query_key_hex.clone(),
        page_chain,
        result_sha256: format!("{:x}", result_hasher.finalize()),
    })
}
