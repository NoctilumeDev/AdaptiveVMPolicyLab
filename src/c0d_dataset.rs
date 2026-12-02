use crate::c0d_model::{
    C0D_PAGE_DIGEST_SIZE, C0D_PAGE_SIZE, C0dConfig, C0dDatasetManifest, C0dPhaseKind,
    C0dWorldConfig,
};
use sha2::{Digest, Sha256};
use std::fs::{self, File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::Path;

const PAGE_MAGIC: &[u8; 8] = b"AVMC0D01";
const LINKS_START: usize = 16;
const SALT_START: usize = 32;
const SALT_END: usize = 64;
const DIGEST_START: usize = C0D_PAGE_SIZE - C0D_PAGE_DIGEST_SIZE;
const SALT_DOMAIN: &[u8] = b"adaptive-vm-policy-lab/c0d/page-salt/v1";
const FILL_DOMAIN: u64 = 0x7f4a_7c15_9e37_79b9;
const REQUEST_MIX: u64 = 0x9e37_79b9_7f4a_7c15;
const HOP_MIX: u64 = 0xbf58_476d_1ce4_e5b9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct C0dRequestSpec {
    pub request_id: u64,
    pub query_key: u64,
    pub start_page: u32,
    pub dominant_selector: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct C0dParsedPage {
    pub page_id: u32,
    pub links: [u32; 4],
    pub salt: [u8; 32],
}

pub fn prepare_dataset(
    config: &C0dConfig,
    config_sha256: &str,
    path: &Path,
) -> Result<C0dDatasetManifest, String> {
    if path.exists() {
        return Err(format!(
            "refusing to overwrite C0-D dataset {}",
            path.display()
        ));
    }
    let parent = path.parent().ok_or("C0-D dataset path has no parent")?;
    fs::create_dir_all(parent)
        .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
    let file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)
        .map_err(|error| format!("cannot create {}: {error}", path.display()))?;
    let mut writer = BufWriter::with_capacity(1024 * 1024, file);
    for page_index in 0..config.dataset.page_count {
        let page_id = u32::try_from(page_index).map_err(|_| "C0-D page id exceeds u32")?;
        writer
            .write_all(&build_page(config, page_id)?)
            .map_err(|error| format!("cannot write C0-D dataset: {error}"))?;
    }
    writer
        .flush()
        .map_err(|error| format!("cannot flush C0-D dataset: {error}"))?;
    let file = writer
        .into_inner()
        .map_err(|error| format!("cannot recover C0-D dataset file: {error}"))?;
    file.sync_all()
        .map_err(|error| format!("cannot sync C0-D dataset: {error}"))?;
    let byte_length = usize::try_from(
        file.metadata()
            .map_err(|error| format!("cannot stat C0-D dataset: {error}"))?
            .len(),
    )
    .map_err(|_| "C0-D dataset length exceeds usize")?;
    if byte_length != config.dataset.byte_length()? {
        return Err("C0-D dataset byte length mismatch".into());
    }
    Ok(C0dDatasetManifest {
        schema_version: "c0d-dataset-manifest/0.1".into(),
        config_sha256: config_sha256.into(),
        dataset_sha256: sha256_file(path)?,
        byte_length,
        page_count: config.dataset.page_count,
        page_size: C0D_PAGE_SIZE,
    })
}

pub fn validate_dataset_file(
    config: &C0dConfig,
    manifest: &C0dDatasetManifest,
    path: &Path,
) -> Result<(), String> {
    if manifest.schema_version != "c0d-dataset-manifest/0.1"
        || manifest.byte_length != config.dataset.byte_length()?
        || manifest.page_count != config.dataset.page_count
        || manifest.page_size != C0D_PAGE_SIZE
    {
        return Err("C0-D dataset manifest boundary mismatch".into());
    }
    let actual = sha256_file(path)?;
    if actual != manifest.dataset_sha256 {
        return Err(format!(
            "C0-D dataset digest mismatch: manifest={}, actual={actual}",
            manifest.dataset_sha256
        ));
    }
    Ok(())
}

pub fn request_spec(
    config: &C0dConfig,
    world: &C0dWorldConfig,
    phase: C0dPhaseKind,
    request_index: usize,
) -> Result<C0dRequestSpec, String> {
    let request_count = match phase {
        C0dPhaseKind::Warmup => config.schedule.warmup_requests,
        C0dPhaseKind::Evaluation => config.schedule.evaluation_requests,
    };
    if request_index >= request_count {
        return Err("C0-D request index exceeds frozen schedule".into());
    }
    let phase_tag = match phase {
        C0dPhaseKind::Warmup => 0x5741_524d_5550_0001,
        C0dPhaseKind::Evaluation => 0x4556_414c_0000_0002,
    };
    let world_tag = match world.world_kind {
        crate::c0d_model::C0dWorldKind::StableLocality => 0x5354_4142_4c45_0001,
        crate::c0d_model::C0dWorldKind::FrozenPhaseShift => 0x5048_4153_4500_0002,
    };
    let query_key = splitmix64(
        config.schedule.request_seed
            ^ phase_tag
            ^ world_tag
            ^ (request_index as u64).wrapping_mul(REQUEST_MIX),
    );
    let start_page = (splitmix64(query_key ^ config.dataset.dataset_seed)
        & (config.dataset.page_count as u64 - 1)) as u32;
    let dominant_selector = match phase {
        C0dPhaseKind::Warmup => world.warmup_dominant_selector,
        C0dPhaseKind::Evaluation
            if request_index < config.schedule.phase_shift_evaluation_request =>
        {
            world.evaluation_first_dominant_selector
        }
        C0dPhaseKind::Evaluation => world.evaluation_second_dominant_selector,
    };
    let request_id = match phase {
        C0dPhaseKind::Warmup => request_index as u64 + 1,
        C0dPhaseKind::Evaluation => 1_000_001 + request_index as u64,
    };
    Ok(C0dRequestSpec {
        request_id,
        query_key,
        start_page,
        dominant_selector,
    })
}

pub fn selector_for_hop(config: &C0dConfig, request: &C0dRequestSpec, hop: usize) -> u8 {
    let bucket = (splitmix64(
        request.query_key ^ (hop as u64).wrapping_mul(HOP_MIX) ^ config.dataset.dataset_seed,
    ) % u64::from(config.schedule.selector_bucket_count)) as u8;
    if bucket < config.schedule.dominant_selector_buckets {
        return request.dominant_selector;
    }
    let alternative_index = usize::from(bucket - config.schedule.dominant_selector_buckets);
    let alternatives: Vec<u8> = (0..4)
        .filter(|selector| *selector != request.dominant_selector)
        .collect();
    alternatives[alternative_index % alternatives.len()]
}

pub fn build_page(config: &C0dConfig, page_id: u32) -> Result<[u8; C0D_PAGE_SIZE], String> {
    if usize::try_from(page_id).map_err(|_| "C0-D page conversion failed")?
        >= config.dataset.page_count
    {
        return Err("C0-D page id outside declared universe".into());
    }
    let mut page = [0u8; C0D_PAGE_SIZE];
    page[..8].copy_from_slice(PAGE_MAGIC);
    page[8..10].copy_from_slice(&config.dataset.format_version.to_be_bytes());
    page[12..16].copy_from_slice(&page_id.to_be_bytes());
    for (slot, link) in page_links(config, page_id).iter().enumerate() {
        let offset = LINKS_START + slot * 4;
        page[offset..offset + 4].copy_from_slice(&link.to_be_bytes());
    }
    page[SALT_START..SALT_END].copy_from_slice(&page_salt(config, page_id));
    let mut state = config.dataset.dataset_seed ^ u64::from(page_id) ^ FILL_DOMAIN;
    for chunk in page[SALT_END..DIGEST_START].chunks_mut(8) {
        state = splitmix64(state);
        let bytes = state.to_be_bytes();
        chunk.copy_from_slice(&bytes[..chunk.len()]);
    }
    let digest = Sha256::digest(&page[..DIGEST_START]);
    page[DIGEST_START..].copy_from_slice(&digest);
    Ok(page)
}

pub fn parse_page(
    config: &C0dConfig,
    bytes: &[u8],
    expected_page: u32,
) -> Result<C0dParsedPage, String> {
    if bytes.len() != C0D_PAGE_SIZE || &bytes[..8] != PAGE_MAGIC {
        return Err(format!("C0-D page {expected_page} shape or magic mismatch"));
    }
    if u16::from_be_bytes([bytes[8], bytes[9]]) != config.dataset.format_version {
        return Err(format!("C0-D page {expected_page} version mismatch"));
    }
    let encoded = u32::from_be_bytes(bytes[12..16].try_into().unwrap());
    if encoded != expected_page {
        return Err(format!("C0-D page {expected_page} identity mismatch"));
    }
    let digest = Sha256::digest(&bytes[..DIGEST_START]);
    if bytes[DIGEST_START..] != digest[..] {
        return Err(format!("C0-D page {expected_page} digest mismatch"));
    }
    let mut links = [0u32; 4];
    for (slot, link) in links.iter_mut().enumerate() {
        let offset = LINKS_START + slot * 4;
        *link = u32::from_be_bytes(bytes[offset..offset + 4].try_into().unwrap());
        if usize::try_from(*link).map_err(|_| "C0-D link conversion failed")?
            >= config.dataset.page_count
        {
            return Err(format!("C0-D page {expected_page} link exceeds universe"));
        }
    }
    let mut salt = [0u8; 32];
    salt.copy_from_slice(&bytes[SALT_START..SALT_END]);
    Ok(C0dParsedPage {
        page_id: expected_page,
        links,
        salt,
    })
}

pub fn result_digest(salt: &[u8; 32], query_key: u64) -> String {
    let mut hasher = Sha256::new();
    hasher.update(salt);
    hasher.update(query_key.to_be_bytes());
    format!("{:x}", hasher.finalize())
}

pub fn page_links(config: &C0dConfig, page_id: u32) -> [u32; 4] {
    let mask = config.dataset.page_count as u64 - 1;
    let page = u64::from(page_id);
    [
        ((page + 7_919) & mask) as u32,
        ((page.wrapping_mul(5) + 12_345) & mask) as u32,
        ((page ^ 0x9e37) & mask) as u32,
        ((page.wrapping_mul(13) + 54_321) & mask) as u32,
    ]
}

pub fn page_salt(config: &C0dConfig, page_id: u32) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(SALT_DOMAIN);
    hasher.update(config.dataset.dataset_seed.to_be_bytes());
    hasher.update(page_id.to_be_bytes());
    hasher.finalize().into()
}

pub fn sha256_file(path: &Path) -> Result<String, String> {
    let file =
        File::open(path).map_err(|error| format!("cannot open {}: {error}", path.display()))?;
    let mut reader = BufReader::with_capacity(1024 * 1024, file);
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 1024 * 1024];
    loop {
        let count = reader
            .read(&mut buffer)
            .map_err(|error| format!("cannot hash {}: {error}", path.display()))?;
        if count == 0 {
            break;
        }
        hasher.update(&buffer[..count]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut mixed = value;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^ (mixed >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> C0dConfig {
        C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-native-adaptive-development.json"
        ))
        .unwrap()
    }

    #[test]
    fn page_round_trip_is_deterministic() {
        let config = config();
        for page_id in [0, 1, 7_919, 65_535] {
            let first = build_page(&config, page_id).unwrap();
            let second = build_page(&config, page_id).unwrap();
            assert_eq!(first, second);
            let parsed = parse_page(&config, &first, page_id).unwrap();
            assert_eq!(parsed.links, page_links(&config, page_id));
            assert_eq!(parsed.salt, page_salt(&config, page_id));
        }
    }

    #[test]
    fn phase_shift_changes_only_frozen_half() {
        let config = config();
        let world = config.world("C0D-FROZEN-PHASE-SHIFT-V1").unwrap();
        assert_eq!(
            request_spec(&config, world, C0dPhaseKind::Evaluation, 4095)
                .unwrap()
                .dominant_selector,
            0
        );
        assert_eq!(
            request_spec(&config, world, C0dPhaseKind::Evaluation, 4096)
                .unwrap()
                .dominant_selector,
            3
        );
    }
}
