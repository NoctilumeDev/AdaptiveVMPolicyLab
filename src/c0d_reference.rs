use crate::c0d_model::{C0dConfig, C0dPhaseKind, C0dWorldConfig};
use sha2::{Digest, Sha256};

const REFERENCE_SALT_DOMAIN: &[u8] = b"adaptive-vm-policy-lab/c0d/page-salt/v1";
const REFERENCE_REQUEST_MIX: u64 = 0x9e37_79b9_7f4a_7c15;
const REFERENCE_HOP_MIX: u64 = 0xbf58_476d_1ce4_e5b9;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C0dReferenceResult {
    pub request_id: u64,
    pub query_key: u64,
    pub final_page: u32,
    pub result_sha256: String,
}

pub fn run_reference_request(
    config: &C0dConfig,
    world: &C0dWorldConfig,
    phase: C0dPhaseKind,
    request_index: usize,
) -> Result<C0dReferenceResult, String> {
    let request_count = match phase {
        C0dPhaseKind::Warmup => config.schedule.warmup_requests,
        C0dPhaseKind::Evaluation => config.schedule.evaluation_requests,
    };
    if request_index >= request_count {
        return Err("reference request index exceeds schedule".into());
    }
    let phase_tag = match phase {
        C0dPhaseKind::Warmup => 0x5741_524d_5550_0001,
        C0dPhaseKind::Evaluation => 0x4556_414c_0000_0002,
    };
    let world_tag = match world.world_kind {
        crate::c0d_model::C0dWorldKind::StableLocality => 0x5354_4142_4c45_0001,
        crate::c0d_model::C0dWorldKind::FrozenPhaseShift => 0x5048_4153_4500_0002,
    };
    let query_key = reference_splitmix64(
        config.schedule.request_seed
            ^ phase_tag
            ^ world_tag
            ^ (request_index as u64).wrapping_mul(REFERENCE_REQUEST_MIX),
    );
    let mut page = (reference_splitmix64(query_key ^ config.dataset.dataset_seed)
        & (config.dataset.page_count as u64 - 1)) as u32;
    let dominant = match phase {
        C0dPhaseKind::Warmup => world.warmup_dominant_selector,
        C0dPhaseKind::Evaluation
            if request_index < config.schedule.phase_shift_evaluation_request =>
        {
            world.evaluation_first_dominant_selector
        }
        C0dPhaseKind::Evaluation => world.evaluation_second_dominant_selector,
    };
    for hop in 0..config.dataset.query_hops.saturating_sub(1) {
        let bucket = (reference_splitmix64(
            query_key ^ (hop as u64).wrapping_mul(REFERENCE_HOP_MIX) ^ config.dataset.dataset_seed,
        ) % u64::from(config.schedule.selector_bucket_count)) as u8;
        let selector = if bucket < config.schedule.dominant_selector_buckets {
            dominant
        } else {
            let alternatives: Vec<u8> = (0..4).filter(|value| *value != dominant).collect();
            alternatives[usize::from(bucket - config.schedule.dominant_selector_buckets)
                % alternatives.len()]
        };
        page = reference_links(config, page)[usize::from(selector)];
    }
    let salt = reference_salt(config, page);
    let mut hasher = Sha256::new();
    hasher.update(salt);
    hasher.update(query_key.to_be_bytes());
    Ok(C0dReferenceResult {
        request_id: match phase {
            C0dPhaseKind::Warmup => request_index as u64 + 1,
            C0dPhaseKind::Evaluation => 1_000_001 + request_index as u64,
        },
        query_key,
        final_page: page,
        result_sha256: format!("{:x}", hasher.finalize()),
    })
}

fn reference_links(config: &C0dConfig, page_id: u32) -> [u32; 4] {
    let mask = config.dataset.page_count as u64 - 1;
    let page = u64::from(page_id);
    [
        ((page + 7_919) & mask) as u32,
        ((page.wrapping_mul(5) + 12_345) & mask) as u32,
        ((page ^ 0x9e37) & mask) as u32,
        ((page.wrapping_mul(13) + 54_321) & mask) as u32,
    ]
}

fn reference_salt(config: &C0dConfig, page_id: u32) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(REFERENCE_SALT_DOMAIN);
    hasher.update(config.dataset.dataset_seed.to_be_bytes());
    hasher.update(page_id.to_be_bytes());
    hasher.finalize().into()
}

fn reference_splitmix64(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut mixed = value;
    mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    mixed ^ (mixed >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::c0d_dataset::{request_spec, selector_for_hop};

    #[test]
    fn production_schedule_and_reference_agree_without_sharing_helpers() {
        let config = C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-native-adaptive-development.json"
        ))
        .unwrap();
        for world in &config.worlds {
            for phase in [C0dPhaseKind::Warmup, C0dPhaseKind::Evaluation] {
                for index in [0, 1, 4095, 4096, 8191] {
                    let count = match phase {
                        C0dPhaseKind::Warmup => config.schedule.warmup_requests,
                        C0dPhaseKind::Evaluation => config.schedule.evaluation_requests,
                    };
                    if index >= count {
                        continue;
                    }
                    let production = request_spec(&config, world, phase, index).unwrap();
                    let reference = run_reference_request(&config, world, phase, index).unwrap();
                    assert_eq!(production.request_id, reference.request_id);
                    assert_eq!(production.query_key, reference.query_key);
                    let mut page = production.start_page;
                    for hop in 0..config.dataset.query_hops - 1 {
                        let selector = selector_for_hop(&config, &production, hop);
                        page = crate::c0d_dataset::page_links(&config, page)[usize::from(selector)];
                    }
                    assert_eq!(page, reference.final_page);
                }
            }
        }
    }
}
