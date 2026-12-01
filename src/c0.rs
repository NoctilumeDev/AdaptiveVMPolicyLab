use crate::c0_model::{
    C0DatasetManifest, C0FoundationConfig, C0QueryResult, C0Request, C0_PAGE_DIGEST_SIZE,
    C0_PAGE_SIZE, C0_ROUTING_SLOTS,
};
use crate::model::{PageId, sha256_hex};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const PAGE_MAGIC: &[u8; 8] = b"AVMPC0P1";
const HEADER_SIZE: usize = 32;
const SLOT_SIZE: usize = 8;
const SLOT_START: usize = HEADER_SIZE;
const SALT_START: usize = SLOT_START + C0_ROUTING_SLOTS * SLOT_SIZE;
const SALT_END: usize = SALT_START + 32;
const DIGEST_START: usize = C0_PAGE_SIZE - C0_PAGE_DIGEST_SIZE;
const LEAF_SALT_DOMAIN: &[u8] = b"adaptive-vm-policy-lab/c0/leaf-salt/v1";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C0Dataset {
    pub bytes: Vec<u8>,
    pub page_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageKind {
    Internal,
    Leaf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ParsedPage {
    page_id: PageId,
    depth: usize,
    kind: PageKind,
    slots: Vec<(u32, PageId)>,
    value_salt: [u8; 32],
}

pub fn build_dataset(config: &C0FoundationConfig) -> Result<C0Dataset, String> {
    let dataset = &config.dataset;
    let mut bytes = Vec::with_capacity(dataset.page_count * C0_PAGE_SIZE);
    for page_id in 0..dataset.page_count {
        let page_id = PageId::try_from(page_id).map_err(|_| "C0 page_id exceeds u32")?;
        bytes.extend_from_slice(&build_page(config, page_id)?);
    }
    Ok(C0Dataset {
        bytes,
        page_count: dataset.page_count,
    })
}

pub fn run_query(
    config: &C0FoundationConfig,
    dataset: &C0Dataset,
    request: &C0Request,
) -> Result<C0QueryResult, String> {
    let query_key = request.query_key()?;
    let mut page_id = 0;
    let mut page_chain = Vec::with_capacity(config.dataset.routing_levels + 1);
    loop {
        let page = parse_page(config, dataset, page_id)?;
        page_chain.push(page.page_id);
        match page.kind {
            PageKind::Internal => {
                let shift = 64usize
                    .checked_sub(2 * (page.depth + 1))
                    .ok_or("invalid C0 selector shift")?;
                let selector = ((query_key >> shift) & 0b11) as u32;
                page_id = page
                    .slots
                    .binary_search_by_key(&selector, |(value, _)| *value)
                    .ok()
                    .and_then(|index| page.slots.get(index).map(|(_, child)| *child))
                    .ok_or_else(|| format!("page {} lacks selector {selector}", page.page_id))?;
            }
            PageKind::Leaf => {
                let mut hasher = Sha256::new();
                hasher.update(page.value_salt);
                hasher.update(query_key.to_be_bytes());
                return Ok(C0QueryResult {
                    query_id: request.request_id,
                    query_key_hex: request.query_key_hex.clone(),
                    page_chain,
                    result_sha256: format!("{:x}", hasher.finalize()),
                });
            }
        }
    }
}

pub fn build_manifest(
    config: &C0FoundationConfig,
    dataset: &C0Dataset,
) -> Result<C0DatasetManifest, String> {
    let mut world_results = BTreeMap::new();
    for world in &config.worlds {
        let results = world
            .requests
            .iter()
            .map(|request| run_query(config, dataset, request))
            .collect::<Result<Vec<_>, _>>()?;
        world_results.insert(world.world_id.clone(), results);
    }
    Ok(C0DatasetManifest {
        schema_version: "c0-foundation-dataset-manifest/0.1".into(),
        dataset_sha256: sha256_hex(&dataset.bytes),
        page_size: C0_PAGE_SIZE,
        page_count: dataset.page_count,
        byte_length: dataset.bytes.len(),
        world_results,
    })
}

pub fn validate_every_page(
    config: &C0FoundationConfig,
    dataset: &C0Dataset,
) -> Result<(), String> {
    if dataset.bytes.len() != dataset.page_count * C0_PAGE_SIZE {
        return Err("C0 dataset byte length is not page aligned".into());
    }
    for page_id in 0..dataset.page_count {
        let page_id = PageId::try_from(page_id).map_err(|_| "C0 page_id exceeds u32")?;
        let parsed = parse_page(config, dataset, page_id)?;
        if parsed.page_id != page_id {
            return Err("C0 parsed page identity mismatch".into());
        }
    }
    Ok(())
}

fn build_page(config: &C0FoundationConfig, page_id: PageId) -> Result<[u8; C0_PAGE_SIZE], String> {
    let depth = page_depth(config, page_id)?;
    let is_leaf = depth == config.dataset.routing_levels;
    let mut page = [0u8; C0_PAGE_SIZE];
    for (offset, byte) in page[SALT_END..DIGEST_START].iter_mut().enumerate() {
        *byte = ((usize::try_from(page_id).map_err(|_| "page_id conversion failed")? * 31
            + offset * 17)
            & 0xff) as u8;
    }
    page[..8].copy_from_slice(PAGE_MAGIC);
    page[8..10].copy_from_slice(&config.dataset.format_version.to_be_bytes());
    page[10] = u8::from(is_leaf);
    page[11] = u8::try_from(depth).map_err(|_| "C0 depth exceeds u8")?;
    page[12..16].copy_from_slice(&page_id.to_be_bytes());
    let slot_count = if is_leaf { 0u16 } else { 4u16 };
    page[16..18].copy_from_slice(&slot_count.to_be_bytes());
    if is_leaf {
        page[SALT_START..SALT_END].copy_from_slice(&leaf_salt(page_id));
    } else {
        for selector in 0..C0_ROUTING_SLOTS {
            let child = usize::try_from(page_id)
                .map_err(|_| "page_id conversion failed")?
                .checked_mul(C0_ROUTING_SLOTS)
                .and_then(|value| value.checked_add(1 + selector))
                .ok_or("C0 child page overflow")?;
            if child >= config.dataset.page_count {
                return Err("C0 internal page child exceeds dataset".into());
            }
            let offset = SLOT_START + selector * SLOT_SIZE;
            page[offset..offset + 4].copy_from_slice(&(selector as u32).to_be_bytes());
            page[offset + 4..offset + 8].copy_from_slice(
                &PageId::try_from(child)
                    .map_err(|_| "C0 child page exceeds u32")?
                    .to_be_bytes(),
            );
        }
    }
    let digest = Sha256::digest(&page[..DIGEST_START]);
    page[DIGEST_START..].copy_from_slice(&digest);
    Ok(page)
}

fn parse_page(
    config: &C0FoundationConfig,
    dataset: &C0Dataset,
    page_id: PageId,
) -> Result<ParsedPage, String> {
    let start = usize::try_from(page_id)
        .map_err(|_| "page_id conversion failed")?
        .checked_mul(C0_PAGE_SIZE)
        .ok_or("C0 page offset overflow")?;
    let end = start
        .checked_add(C0_PAGE_SIZE)
        .ok_or("C0 page offset overflow")?;
    let bytes = dataset
        .bytes
        .get(start..end)
        .ok_or_else(|| format!("C0 page {page_id} is outside dataset"))?;
    if &bytes[..8] != PAGE_MAGIC {
        return Err(format!("C0 page {page_id} magic mismatch"));
    }
    if u16::from_be_bytes([bytes[8], bytes[9]]) != config.dataset.format_version {
        return Err(format!("C0 page {page_id} format version mismatch"));
    }
    let expected_digest = Sha256::digest(&bytes[..DIGEST_START]);
    if bytes[DIGEST_START..] != expected_digest[..] {
        return Err(format!("C0 page {page_id} digest mismatch"));
    }
    let encoded_page_id = u32::from_be_bytes(bytes[12..16].try_into().unwrap());
    if encoded_page_id != page_id {
        return Err(format!("C0 page {page_id} encoded identity mismatch"));
    }
    let depth = usize::from(bytes[11]);
    if depth != page_depth(config, page_id)? {
        return Err(format!("C0 page {page_id} depth mismatch"));
    }
    let kind = match bytes[10] {
        0 => PageKind::Internal,
        1 => PageKind::Leaf,
        other => return Err(format!("C0 page {page_id} has unknown kind {other}")),
    };
    let slot_count = usize::from(u16::from_be_bytes([bytes[16], bytes[17]]));
    let expected_slots = match kind {
        PageKind::Internal => C0_ROUTING_SLOTS,
        PageKind::Leaf => 0,
    };
    if slot_count != expected_slots
        || (kind == PageKind::Leaf) != (depth == config.dataset.routing_levels)
    {
        return Err(format!("C0 page {page_id} kind/slot mismatch"));
    }
    let mut slots = Vec::with_capacity(slot_count);
    for index in 0..slot_count {
        let offset = SLOT_START + index * SLOT_SIZE;
        let selector = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap());
        let child = u32::from_be_bytes(bytes[offset + 4..offset + 8].try_into().unwrap());
        slots.push((selector, child));
    }
    if !slots.windows(2).all(|pair| pair[0].0 < pair[1].0) {
        return Err(format!("C0 page {page_id} selectors are not strictly sorted"));
    }
    let mut value_salt = [0u8; 32];
    value_salt.copy_from_slice(&bytes[SALT_START..SALT_END]);
    Ok(ParsedPage {
        page_id,
        depth,
        kind,
        slots,
        value_salt,
    })
}

fn page_depth(config: &C0FoundationConfig, page_id: PageId) -> Result<usize, String> {
    let page_id = usize::try_from(page_id).map_err(|_| "page_id conversion failed")?;
    let mut first = 0usize;
    let mut count = 1usize;
    for depth in 0..=config.dataset.routing_levels {
        let end = first.checked_add(count).ok_or("C0 level overflow")?;
        if (first..end).contains(&page_id) {
            return Ok(depth);
        }
        first = end;
        count = count
            .checked_mul(config.dataset.branching_factor)
            .ok_or("C0 level overflow")?;
    }
    Err(format!("C0 page {page_id} has no tree depth"))
}

fn leaf_salt(page_id: PageId) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(LEAF_SALT_DOMAIN);
    hasher.update(page_id.to_be_bytes());
    hasher.finalize().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> C0FoundationConfig {
        C0FoundationConfig::from_bytes(include_bytes!(
            "../config/c0-foundation-development.json"
        ))
        .unwrap()
    }

    #[test]
    fn dataset_is_page_aligned_and_valid() {
        let config = config();
        let dataset = build_dataset(&config).unwrap();
        assert_eq!(dataset.bytes.len(), 85 * 4096);
        validate_every_page(&config, &dataset).unwrap();
    }

    #[test]
    fn corrupt_page_is_rejected() {
        let config = config();
        let mut dataset = build_dataset(&config).unwrap();
        dataset.bytes[100] ^= 1;
        assert!(validate_every_page(&config, &dataset).is_err());
    }
}
