use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const C0D_PAGE_SIZE: usize = 4096;
pub const C0D_PAGE_DIGEST_SIZE: usize = 32;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dConfig {
    pub schema_version: String,
    pub run_class: String,
    pub contract_status: String,
    pub contract_source_sha256: String,
    pub capability_certificate_allowed: bool,
    pub environment: C0dEnvironmentConfig,
    pub dataset: C0dDatasetConfig,
    pub policy: C0dPolicyConfig,
    pub schedule: C0dScheduleConfig,
    pub cache: C0dCacheConfig,
    pub cgroup: C0dCgroupConfig,
    pub worlds: Vec<C0dWorldConfig>,
}

impl C0dConfig {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let config: Self = serde_json::from_slice(bytes)
            .map_err(|error| format!("invalid C0-D development config JSON: {error}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), String> {
        let identity_valid = match self.schema_version.as_str() {
            "c0d-native-adaptive-development/0.2" => {
                self.contract_status == "REAL_LINUX_DEVELOPMENT_CANDIDATE"
            }
            "c0d-sidecar-decomposition-development/0.1" => {
                self.contract_status == "REAL_LINUX_MECHANISM_DIAGNOSTIC_CANDIDATE"
            }
            "c0d-observer-decomposition-development/0.1" => {
                self.contract_status == "REAL_LINUX_MECHANISM_DIAGNOSTIC_CANDIDATE"
            }
            "c0d-policy-stage-decomposition-development/0.1" => {
                self.contract_status == "REAL_LINUX_MECHANISM_DIAGNOSTIC_CANDIDATE"
            }
            _ => false,
        };
        if !identity_valid
            || self.run_class != "DEVELOPMENT_ONLY"
            || self.capability_certificate_allowed
        {
            return Err("unsupported C0-D development identity or authority".into());
        }
        validate_digest(&self.contract_source_sha256, "contract_source_sha256")?;
        self.environment.validate()?;
        self.dataset.validate()?;
        self.policy.validate(&self.dataset)?;
        self.schedule.validate()?;
        self.cache.validate()?;
        self.cgroup.validate()?;
        if self.worlds.len() != 2 {
            return Err("C0-D requires exactly two Worlds".into());
        }
        let mut ids = BTreeSet::new();
        let mut kinds = BTreeSet::new();
        for world in &self.worlds {
            world.validate(
                &self.schedule,
                self.is_sidecar_decomposition(),
                self.is_observer_decomposition(),
                self.is_policy_stage_decomposition(),
            )?;
            if !ids.insert(world.world_id.as_str()) || !kinds.insert(world.world_kind) {
                return Err("C0-D World identities and kinds must be unique".into());
            }
        }
        let expected =
            BTreeSet::from([C0dWorldKind::StableLocality, C0dWorldKind::FrozenPhaseShift]);
        if kinds != expected {
            return Err("C0-D Worlds must be stable locality and frozen phase shift".into());
        }
        Ok(())
    }

    pub fn world(&self, world_id: &str) -> Result<&C0dWorldConfig, String> {
        self.worlds
            .iter()
            .find(|world| world.world_id == world_id)
            .ok_or_else(|| format!("unknown C0-D World: {world_id}"))
    }

    pub fn is_sidecar_decomposition(&self) -> bool {
        self.schema_version == "c0d-sidecar-decomposition-development/0.1"
    }

    pub fn is_observer_decomposition(&self) -> bool {
        self.schema_version == "c0d-observer-decomposition-development/0.1"
    }

    pub fn is_policy_stage_decomposition(&self) -> bool {
        self.schema_version == "c0d-policy-stage-decomposition-development/0.1"
    }

    pub fn is_mechanism_diagnostic(&self) -> bool {
        self.is_sidecar_decomposition()
            || self.is_observer_decomposition()
            || self.is_policy_stage_decomposition()
    }
}

fn validate_digest(value: &str, name: &str) -> Result<(), String> {
    if value.len() != 64 || !value.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(format!("{name} must be a 64-character hex digest"));
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dEnvironmentConfig {
    pub environment_class: String,
    pub io_control_mode: String,
    pub page_size: usize,
}

impl C0dEnvironmentConfig {
    fn validate(&self) -> Result<(), String> {
        if self.environment_class != "WSL2_UBUNTU_24_04_EXT4"
            || self.io_control_mode != "ROOT_ACCOUNTING_ONLY"
            || self.page_size != C0D_PAGE_SIZE
        {
            return Err("C0-D environment boundary changed".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dDatasetConfig {
    pub format_version: u16,
    pub page_count: usize,
    pub link_slots: usize,
    pub query_hops: usize,
    pub dataset_seed: u64,
}

impl C0dDatasetConfig {
    fn validate(&self) -> Result<(), String> {
        if self.format_version != 1
            || self.page_count != 65_536
            || !self.page_count.is_power_of_two()
            || self.link_slots != 4
            || self.query_hops != 32
        {
            return Err("C0-D dataset parameters changed".into());
        }
        Ok(())
    }

    pub fn byte_length(&self) -> Result<usize, String> {
        self.page_count
            .checked_mul(C0D_PAGE_SIZE)
            .ok_or("C0-D dataset length overflow".into())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dPolicyConfig {
    pub predictor: String,
    pub abstention: bool,
    pub feedback_retention: String,
    pub action: String,
    pub minimum_row_support: u64,
    pub minimum_empirical_frequency_bps: u64,
    pub minimum_actionable_margin_bps: u64,
    pub observer_channel_capacity: usize,
    pub maximum_rows: usize,
    pub maximum_edges: usize,
    pub maximum_observer_drop_bps: u64,
    pub maximum_prefetch_to_demand_bps: u64,
}

impl C0dPolicyConfig {
    fn validate(&self, dataset: &C0dDatasetConfig) -> Result<(), String> {
        if self.predictor != "FIRST_ORDER_TRANSITION"
            || !self.abstention
            || self.feedback_retention != "CUMULATIVE"
            || self.action != "LINUX_READAHEAD_ONE_PAGE"
            || self.minimum_row_support != 4
            || self.minimum_empirical_frequency_bps != 6000
            || self.minimum_actionable_margin_bps != 2000
            || self.observer_channel_capacity == 0
            || self.maximum_rows != dataset.page_count
            || self.maximum_edges != dataset.page_count * dataset.link_slots
            || self.maximum_observer_drop_bps > 10_000
            || self.maximum_prefetch_to_demand_bps > 10_000
        {
            return Err("C0-D policy boundary changed".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dScheduleConfig {
    pub warmup_requests: usize,
    pub evaluation_requests: usize,
    pub planned_interval_us: u64,
    pub phase_shift_evaluation_request: usize,
    pub dominant_selector_buckets: u8,
    pub selector_bucket_count: u8,
    pub request_seed: u64,
    pub max_drain_seconds: u64,
    pub arm_timeout_seconds: u64,
}

impl C0dScheduleConfig {
    fn validate(&self) -> Result<(), String> {
        if self.warmup_requests != 4096
            || self.evaluation_requests != 8192
            || self.planned_interval_us != 1000
            || self.phase_shift_evaluation_request != self.evaluation_requests / 2
            || self.dominant_selector_buckets != 12
            || self.selector_bucket_count != 16
            || self.max_drain_seconds != 60
            || self.arm_timeout_seconds != 120
        {
            return Err("C0-D request schedule boundary changed".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dCacheConfig {
    pub drop_retry_count: usize,
    pub drop_retry_delay_ms: u64,
    pub required_resident_pages_after_drop: usize,
}

impl C0dCacheConfig {
    fn validate(&self) -> Result<(), String> {
        if self.drop_retry_count == 0
            || self.drop_retry_delay_ms == 0
            || self.required_resident_pages_after_drop != 0
        {
            return Err("C0-D cache reset boundary changed".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dCgroupConfig {
    pub memory_high_bytes: u64,
    pub memory_max_bytes: u64,
    pub memory_swap_max_bytes: u64,
    pub cpu_quota_percent: u64,
    pub tasks_max: u64,
}

impl C0dCgroupConfig {
    fn validate(&self) -> Result<(), String> {
        if self.memory_high_bytes != 96 * 1024 * 1024
            || self.memory_max_bytes != 128 * 1024 * 1024
            || self.memory_swap_max_bytes != 0
            || self.cpu_quota_percent != 100
            || self.tasks_max != 64
            || self.memory_high_bytes >= self.memory_max_bytes
        {
            return Err("C0-D cgroup boundary changed".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum C0dWorldKind {
    StableLocality,
    FrozenPhaseShift,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum C0dArm {
    Native,
    ObserverOnly,
    LearnOnly,
    Shadow,
    Adaptive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C0dPhaseKind {
    Warmup,
    Evaluation,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0dWorldConfig {
    pub world_id: String,
    pub world_kind: C0dWorldKind,
    pub warmup_dominant_selector: u8,
    pub evaluation_first_dominant_selector: u8,
    pub evaluation_second_dominant_selector: u8,
    pub arm_order: Vec<C0dArm>,
}

impl C0dWorldConfig {
    fn validate(
        &self,
        schedule: &C0dScheduleConfig,
        sidecar_decomposition: bool,
        observer_decomposition: bool,
        policy_stage_decomposition: bool,
    ) -> Result<(), String> {
        if usize::from(sidecar_decomposition)
            + usize::from(observer_decomposition)
            + usize::from(policy_stage_decomposition)
            > 1
        {
            return Err("C0-D diagnostic identities cannot overlap".into());
        }
        let expected_arm_count = if policy_stage_decomposition {
            8
        } else if sidecar_decomposition || observer_decomposition {
            6
        } else {
            4
        };
        if self.world_id.trim().is_empty()
            || self.arm_order.len() != expected_arm_count
            || [
                self.warmup_dominant_selector,
                self.evaluation_first_dominant_selector,
                self.evaluation_second_dominant_selector,
            ]
            .iter()
            .any(|selector| usize::from(*selector) >= 4)
            || schedule.phase_shift_evaluation_request == 0
        {
            return Err("invalid C0-D World boundary".into());
        }
        let native = self
            .arm_order
            .iter()
            .filter(|arm| **arm == C0dArm::Native)
            .count();
        let shadow = self
            .arm_order
            .iter()
            .filter(|arm| **arm == C0dArm::Shadow)
            .count();
        let observer_only = self
            .arm_order
            .iter()
            .filter(|arm| **arm == C0dArm::ObserverOnly)
            .count();
        let learn_only = self
            .arm_order
            .iter()
            .filter(|arm| **arm == C0dArm::LearnOnly)
            .count();
        let adaptive = self
            .arm_order
            .iter()
            .filter(|arm| **arm == C0dArm::Adaptive)
            .count();
        let arm_counts_valid = if sidecar_decomposition {
            native == 2 && observer_only == 0 && learn_only == 0 && shadow == 2 && adaptive == 2
        } else if observer_decomposition {
            native == 2 && observer_only == 2 && learn_only == 0 && shadow == 2 && adaptive == 0
        } else if policy_stage_decomposition {
            native == 2 && observer_only == 2 && learn_only == 2 && shadow == 2 && adaptive == 0
        } else {
            native == 2 && observer_only == 0 && learn_only == 0 && shadow == 0 && adaptive == 2
        };
        if !arm_counts_valid {
            return Err("each C0-D World has an invalid frozen arm count".into());
        }
        let stable_order = if sidecar_decomposition {
            vec![
                C0dArm::Native,
                C0dArm::Shadow,
                C0dArm::Adaptive,
                C0dArm::Adaptive,
                C0dArm::Shadow,
                C0dArm::Native,
            ]
        } else if observer_decomposition {
            vec![
                C0dArm::Native,
                C0dArm::ObserverOnly,
                C0dArm::Shadow,
                C0dArm::Shadow,
                C0dArm::ObserverOnly,
                C0dArm::Native,
            ]
        } else if policy_stage_decomposition {
            vec![
                C0dArm::Native,
                C0dArm::ObserverOnly,
                C0dArm::LearnOnly,
                C0dArm::Shadow,
                C0dArm::Shadow,
                C0dArm::LearnOnly,
                C0dArm::ObserverOnly,
                C0dArm::Native,
            ]
        } else {
            vec![
                C0dArm::Native,
                C0dArm::Adaptive,
                C0dArm::Adaptive,
                C0dArm::Native,
            ]
        };
        let phase_order = if sidecar_decomposition {
            vec![
                C0dArm::Adaptive,
                C0dArm::Shadow,
                C0dArm::Native,
                C0dArm::Native,
                C0dArm::Shadow,
                C0dArm::Adaptive,
            ]
        } else if observer_decomposition {
            vec![
                C0dArm::Shadow,
                C0dArm::ObserverOnly,
                C0dArm::Native,
                C0dArm::Native,
                C0dArm::ObserverOnly,
                C0dArm::Shadow,
            ]
        } else if policy_stage_decomposition {
            vec![
                C0dArm::Shadow,
                C0dArm::LearnOnly,
                C0dArm::ObserverOnly,
                C0dArm::Native,
                C0dArm::Native,
                C0dArm::ObserverOnly,
                C0dArm::LearnOnly,
                C0dArm::Shadow,
            ]
        } else {
            vec![
                C0dArm::Adaptive,
                C0dArm::Native,
                C0dArm::Native,
                C0dArm::Adaptive,
            ]
        };
        match self.world_kind {
            C0dWorldKind::StableLocality
                if self.warmup_dominant_selector != 0
                    || self.evaluation_first_dominant_selector != 0
                    || self.evaluation_second_dominant_selector != 0
                    || self.arm_order != stable_order =>
            {
                return Err("stable C0-D World changed".into());
            }
            C0dWorldKind::FrozenPhaseShift
                if self.warmup_dominant_selector != 0
                    || self.evaluation_first_dominant_selector != 0
                    || self.evaluation_second_dominant_selector != 3
                    || self.arm_order != phase_order =>
            {
                return Err("phase-shift C0-D World changed".into());
            }
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0dDatasetManifest {
    pub schema_version: String,
    pub config_sha256: String,
    pub dataset_sha256: String,
    pub byte_length: usize,
    pub page_count: usize,
    pub page_size: usize,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0dPhaseReport {
    pub phase: String,
    pub scheduled_requests: usize,
    pub completed_requests: usize,
    pub result_mismatches: usize,
    pub results_sha256: String,
    pub reference_results_sha256: String,
    pub logical_demand_pages: u64,
    pub first_planned_arrival_ns: u64,
    pub last_planned_arrival_ns: u64,
    pub last_completion_ns: u64,
    pub completion_span_ns: u64,
    pub p50_latency_ns: u64,
    pub p99_latency_ns: u64,
    pub max_latency_ns: u64,
    pub latencies_ns: Vec<u64>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(default)]
pub struct C0dPolicyReport {
    pub observer_events_sent: u64,
    pub observer_events_dropped: u64,
    pub observer_events_processed: u64,
    pub contiguous_transitions: u64,
    pub gap_resets: u64,
    pub stale_resets: u64,
    pub unknown_decisions: u64,
    pub resident_candidate_skips: u64,
    pub qualification_passes: u64,
    pub shadow_actions_suppressed: u64,
    pub readahead_attempts: u64,
    pub readahead_successes: u64,
    pub readahead_failures: u64,
    pub metadata_rows: usize,
    pub metadata_edges: usize,
    pub metadata_rejections: u64,
    pub prefetch_bytes: u64,
    pub actions_with_next_demand: u64,
    pub actions_before_next_demand: u64,
    pub actions_after_next_demand: u64,
    pub issue_lead_p50_ns: i64,
    pub issue_lead_p99_ns: i64,
    pub proposal_lead_p50_ns: i64,
    pub proposal_lead_p99_ns: i64,
    pub observation_opportunity_p50_ns: i64,
    pub observation_opportunity_p99_ns: i64,
    pub thread_cpu_ns: u64,
    pub thread_failed: bool,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0dResourceReport {
    pub process_user_cpu_ns: u64,
    pub process_system_cpu_ns: u64,
    pub process_max_rss_kib: u64,
    pub cgroup_memory_current_bytes: u64,
    pub cgroup_memory_peak_bytes: u64,
    pub root_io_read_bytes_delta: u64,
    pub root_io_write_bytes_delta: u64,
    pub root_io_read_ios_delta: u64,
    pub root_io_write_ios_delta: u64,
    pub io_accounting_authority: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0dGateResult {
    pub gate_id: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0dArmReport {
    pub schema_version: String,
    pub run_class: String,
    pub source_ref: String,
    pub config_sha256: String,
    pub contract_source_sha256: String,
    pub environment_class: String,
    pub io_control_mode: String,
    pub capability_certificate_allowed: bool,
    pub run_id: String,
    pub world_id: String,
    pub world_kind: C0dWorldKind,
    pub arm: C0dArm,
    pub order_index: usize,
    pub dataset_sha256: String,
    pub dataset_bytes: usize,
    pub cache_resident_pages_before_warmup: usize,
    pub cache_resident_pages_before_evaluation: usize,
    pub warmup: C0dPhaseReport,
    pub evaluation: C0dPhaseReport,
    pub policy: C0dPolicyReport,
    pub resources: C0dResourceReport,
    pub gates: Vec<C0dGateResult>,
    pub gates_passed: usize,
    pub gates_failed: usize,
    pub overall_valid: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dPairComparison {
    pub pair_index: usize,
    pub native_order_index: usize,
    pub adaptive_order_index: usize,
    pub native_p99_latency_ns: u64,
    pub adaptive_p99_latency_ns: u64,
    pub p99_change_percent: f64,
    pub native_completion_span_ns: u64,
    pub adaptive_completion_span_ns: u64,
    pub completion_span_change_percent: f64,
    pub adaptive_resource_gate_passed: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dWorldComparison {
    pub world_id: String,
    pub arm_order: Vec<C0dArm>,
    pub pairs: Vec<C0dPairComparison>,
    pub classification: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct C0dDevelopmentReport {
    pub schema_version: String,
    pub run_class: String,
    pub source_ref: String,
    pub config_sha256: String,
    pub dataset_sha256: String,
    pub capability_certificate_allowed: bool,
    pub worlds: Vec<C0dWorldComparison>,
    pub gates: Vec<C0dGateResult>,
    pub gates_passed: usize,
    pub gates_failed: usize,
    pub overall_valid: bool,
    pub interpretation: String,
    pub boundary: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_all_frozen_c0d_contracts() {
        C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-native-adaptive-development.json"
        ))
        .unwrap();
        C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-sidecar-decomposition-development.json"
        ))
        .unwrap();
        C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-observer-decomposition-development.json"
        ))
        .unwrap();
        C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-policy-stage-decomposition-development.json"
        ))
        .unwrap();
    }

    #[test]
    fn sidecar_order_is_not_permutable() {
        let mut config = C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-sidecar-decomposition-development.json"
        ))
        .unwrap();
        config.worlds[0].arm_order.swap(0, 1);
        assert!(config.validate().is_err());
    }

    #[test]
    fn observer_order_is_not_permutable() {
        let mut config = C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-observer-decomposition-development.json"
        ))
        .unwrap();
        config.worlds[0].arm_order.swap(0, 1);
        assert!(config.validate().is_err());
    }

    #[test]
    fn policy_stage_order_is_not_permutable() {
        let mut config = C0dConfig::from_bytes(include_bytes!(
            "../config/c0d-policy-stage-decomposition-development.json"
        ))
        .unwrap();
        config.worlds[0].arm_order.swap(1, 2);
        assert!(config.validate().is_err());
    }
}
