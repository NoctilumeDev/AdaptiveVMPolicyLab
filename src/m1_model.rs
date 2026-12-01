use crate::model::{LedgerEvent, Metrics, PageId, QualificationConfig, WorldConfig};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct M1Config {
    pub schema_version: String,
    pub run_class: String,
    pub contract_status: String,
    pub contract_source_sha256: String,
    pub harness_status: String,
    pub strategy_effect_claims_allowed: bool,
    pub abstention_enabled: bool,
    pub feedback_enabled: bool,
    pub world: WorldConfig,
    pub qualification: QualificationConfig,
    pub arms: Vec<M1Arm>,
}

impl M1Config {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let config: Self = serde_json::from_slice(bytes)
            .map_err(|error| format!("invalid M1 config JSON: {error}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != "m1-predictor-development/0.1" {
            return Err("unsupported M1 config schema_version".into());
        }
        if self.run_class != "DEVELOPMENT_ONLY" || self.strategy_effect_claims_allowed {
            return Err("M1 candidate must remain DEVELOPMENT_ONLY without effect claims".into());
        }
        if !self.abstention_enabled || self.feedback_enabled {
            return Err("M1 comparison requires Abstention ON and Feedback OFF".into());
        }
        self.world.validate()?;
        if self.world.warmup_boundary < 3 {
            return Err("M1 second-order warmup requires at least three demand pages".into());
        }
        self.qualification.validate()?;
        let actual: BTreeSet<_> = self.arms.iter().copied().collect();
        let expected = BTreeSet::from([M1Arm::P0, M1Arm::P1, M1Arm::P2]);
        if actual != expected || actual.len() != self.arms.len() {
            return Err("M1 arms must contain P0, P1, and P2 exactly once".into());
        }
        if self.contract_source_sha256.len() != 64
            || !self
                .contract_source_sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err("contract_source_sha256 must be a 64-character hex digest".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum M1Arm {
    P0,
    P1,
    P2,
}

impl M1Arm {
    pub fn label(self) -> &'static str {
        match self {
            Self::P0 => "P0",
            Self::P1 => "P1",
            Self::P2 => "P2",
        }
    }

    pub fn context_width(self) -> u8 {
        match self {
            Self::P0 => 0,
            Self::P1 => 1,
            Self::P2 => 2,
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct M1SimulationResult {
    pub schema_version: String,
    pub run_id: String,
    pub arm: M1Arm,
    pub world_id: String,
    pub config_sha256: String,
    pub metrics: Metrics,
    pub predictor_cells: usize,
    pub context_width: u8,
    pub final_resident_lru_oldest_to_newest: Vec<PageId>,
    pub ledger: Vec<LedgerEvent>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct M1Projection {
    pub demand_faults: u64,
    pub demand_page_loads: u64,
    pub prefetch_page_loads: u64,
    pub backing_store_reads: u64,
    pub page_evictions: u64,
    pub prefetch_requests: u64,
    pub prefetch_abstentions: u64,
    pub useful_prefetches: u64,
    pub evicted_unused_prefetches: u64,
    pub resident_unused_prefetches_at_end: u64,
    pub known_decisions: u64,
    pub unknown_decisions: u64,
    pub no_candidate_decisions: u64,
    pub global_top1_correct: u64,
    pub global_top1_predictions: u64,
    pub predictor_cells: usize,
    pub context_width: u8,
    pub final_resident_lru_oldest_to_newest: Vec<PageId>,
}

impl From<&M1SimulationResult> for M1Projection {
    fn from(result: &M1SimulationResult) -> Self {
        let metrics = &result.metrics;
        Self {
            demand_faults: metrics.demand_faults,
            demand_page_loads: metrics.demand_page_loads,
            prefetch_page_loads: metrics.prefetch_page_loads,
            backing_store_reads: metrics.backing_store_reads,
            page_evictions: metrics.page_evictions,
            prefetch_requests: metrics.prefetch_requests,
            prefetch_abstentions: metrics.prefetch_abstentions,
            useful_prefetches: metrics.useful_prefetches,
            evicted_unused_prefetches: metrics.evicted_unused_prefetches,
            resident_unused_prefetches_at_end: metrics.resident_unused_prefetches_at_end,
            known_decisions: metrics.known_decisions,
            unknown_decisions: metrics.unknown_decisions,
            no_candidate_decisions: metrics.no_candidate_decisions,
            global_top1_correct: metrics.global_top1_correct,
            global_top1_predictions: metrics.global_top1_predictions,
            predictor_cells: result.predictor_cells,
            context_width: result.context_width,
            final_resident_lru_oldest_to_newest: result.final_resident_lru_oldest_to_newest.clone(),
        }
    }
}
