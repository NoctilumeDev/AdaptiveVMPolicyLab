use crate::model::{GridSnapshot, PageId, QualificationConfig, SimulationResult, WorldConfig};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct M3Config {
    pub schema_version: String,
    pub run_class: String,
    pub contract_status: String,
    pub contract_source_sha256: String,
    pub harness_status: String,
    pub strategy_effect_claims_allowed: bool,
    pub window_size: usize,
    pub maximum_generation: u64,
    pub world: WorldConfig,
    pub qualification: QualificationConfig,
    pub arms: Vec<M3Arm>,
}

impl M3Config {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let config: Self = serde_json::from_slice(bytes)
            .map_err(|error| format!("invalid M3 config JSON: {error}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != "m3-feedback-retention-development/0.1" {
            return Err("unsupported M3 config schema_version".into());
        }
        if self.run_class != "DEVELOPMENT_ONLY" || self.strategy_effect_claims_allowed {
            return Err("M3 candidate must remain DEVELOPMENT_ONLY without effect claims".into());
        }
        self.world.validate()?;
        self.qualification.validate()?;
        if self.window_size == 0 || self.window_size as u64 != self.qualification.min_row_support {
            return Err("M3 window_size must equal the frozen min_row_support".into());
        }
        let opportunities = (self.world.evaluation_end - self.world.warmup_boundary) as u64;
        if self.maximum_generation != opportunities {
            return Err("M3 maximum_generation must equal evaluation opportunities".into());
        }
        let actual: BTreeSet<_> = self.arms.iter().copied().collect();
        let expected = BTreeSet::from([M3Arm::P0, M3Arm::Cumulative, M3Arm::RowWindow4]);
        if actual != expected || actual.len() != self.arms.len() {
            return Err(
                "M3 arms must contain P0, CUMULATIVE, and ROW_WINDOW_4 exactly once".into(),
            );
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
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum M3Arm {
    P0,
    Cumulative,
    #[serde(rename = "ROW_WINDOW_4")]
    RowWindow4,
}

impl M3Arm {
    pub fn label(self) -> &'static str {
        match self {
            Self::P0 => "P0",
            Self::Cumulative => "CUMULATIVE",
            Self::RowWindow4 => "ROW_WINDOW_4",
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct M3Projection {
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
    pub feedback_updates: u64,
    pub known_decisions: u64,
    pub unknown_decisions: u64,
    pub no_candidate_decisions: u64,
    pub global_top1_correct: u64,
    pub global_top1_predictions: u64,
    pub final_grid: GridSnapshot,
    pub final_generation: u64,
    pub final_resident_lru_oldest_to_newest: Vec<PageId>,
}

impl From<&SimulationResult> for M3Projection {
    fn from(result: &SimulationResult) -> Self {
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
            feedback_updates: metrics.feedback_updates,
            known_decisions: metrics.known_decisions,
            unknown_decisions: metrics.unknown_decisions,
            no_candidate_decisions: metrics.no_candidate_decisions,
            global_top1_correct: metrics.global_top1_correct,
            global_top1_predictions: metrics.global_top1_predictions,
            final_grid: result.final_grid.clone(),
            final_generation: result.final_generation,
            final_resident_lru_oldest_to_newest: result.final_resident_lru_oldest_to_newest.clone(),
        }
    }
}
