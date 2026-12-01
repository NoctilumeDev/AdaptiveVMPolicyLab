use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub type PageId = u32;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct ExperimentConfig {
    pub schema_version: String,
    pub run_class: String,
    pub contract_status: String,
    pub contract_source_sha256: String,
    pub harness_status: String,
    pub strategy_effect_claims_allowed: bool,
    pub world: WorldConfig,
    pub qualification: QualificationConfig,
    #[serde(default)]
    pub feedback: FeedbackConfig,
    pub arms: Vec<PolicyArm>,
}

impl ExperimentConfig {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let config: Self = serde_json::from_slice(bytes)
            .map_err(|error| format!("invalid experiment config JSON: {error}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.run_class != "DEVELOPMENT_ONLY" {
            return Err("M0 runner only accepts run_class=DEVELOPMENT_ONLY".into());
        }
        if self.strategy_effect_claims_allowed {
            return Err("development config must forbid strategy effect claims".into());
        }
        self.world.validate()?;
        self.qualification.validate()?;
        self.feedback.validate()?;
        if self.arms.is_empty() {
            return Err("at least one development arm is required".into());
        }
        let unique: std::collections::BTreeSet<_> = self.arms.iter().copied().collect();
        if unique.len() != self.arms.len() {
            return Err("development arms must be unique".into());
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

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct FeedbackConfig {
    pub maximum_generation: u64,
    pub stop_rule: String,
    pub behavior_after_maximum_generation: String,
}

impl Default for FeedbackConfig {
    fn default() -> Self {
        Self {
            maximum_generation: 0,
            stop_rule: "EVALUATION_END".into(),
            behavior_after_maximum_generation: "FREEZE_AND_RECORD_SKIPPED".into(),
        }
    }
}

impl FeedbackConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.stop_rule != "EVALUATION_END" {
            return Err("development feedback stop_rule must be EVALUATION_END".into());
        }
        if self.behavior_after_maximum_generation != "FREEZE_AND_RECORD_SKIPPED" {
            return Err("development feedback behavior must be FREEZE_AND_RECORD_SKIPPED".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct WorldConfig {
    pub world_id: String,
    pub page_universe: Vec<PageId>,
    pub capacity: usize,
    pub initial_resident: Vec<PageId>,
    pub initial_lru_oldest_to_newest: Vec<PageId>,
    pub trace: Vec<PageId>,
    pub warmup_boundary: usize,
    pub evaluation_end: usize,
}

impl WorldConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.world_id.trim().is_empty() {
            return Err("world_id must not be empty".into());
        }
        if self.page_universe.is_empty() {
            return Err("page_universe must not be empty".into());
        }
        if self.capacity == 0 || self.capacity > self.page_universe.len() {
            return Err("capacity must be within 1..=page_universe.len()".into());
        }
        let mut sorted = self.page_universe.clone();
        sorted.sort_unstable();
        sorted.dedup();
        if sorted != self.page_universe {
            return Err("page_universe must be unique and in ascending numeric order".into());
        }
        if self.initial_resident.len() > self.capacity {
            return Err("initial_resident exceeds capacity".into());
        }
        let mut initial = self.initial_resident.clone();
        initial.sort_unstable();
        initial.dedup();
        if initial.len() != self.initial_resident.len()
            || initial
                .iter()
                .any(|page| self.page_universe.binary_search(page).is_err())
        {
            return Err("initial_resident must be a unique subset of page_universe".into());
        }
        let mut lru = self.initial_lru_oldest_to_newest.clone();
        lru.sort_unstable();
        if lru != initial {
            return Err("initial LRU must contain every initial resident exactly once".into());
        }
        if self.trace.len() != self.evaluation_end {
            return Err("trace length must equal evaluation_end in the development runner".into());
        }
        if self.warmup_boundary == 0 || self.warmup_boundary >= self.evaluation_end {
            return Err("warmup_boundary must be within 1..evaluation_end".into());
        }
        if self
            .trace
            .iter()
            .any(|page| self.page_universe.binary_search(page).is_err())
        {
            return Err("trace contains a page outside page_universe".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct QualificationConfig {
    pub min_row_support: u64,
    pub min_candidate_support: u64,
    pub min_empirical_frequency: f64,
    pub min_actionable_margin: f64,
}

impl QualificationConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.min_empirical_frequency.is_nan()
            || !(0.0..=1.0).contains(&self.min_empirical_frequency)
        {
            return Err("min_empirical_frequency must be within [0, 1]".into());
        }
        if self.min_actionable_margin.is_nan() || !(0.0..=1.0).contains(&self.min_actionable_margin)
        {
            return Err("min_actionable_margin must be within [0, 1]".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum PolicyArm {
    P0,
    F0,
    F1,
    F2,
    F3,
}

impl PolicyArm {
    pub fn label(self) -> &'static str {
        match self {
            Self::P0 => "P0",
            Self::F0 => "F0",
            Self::F1 => "F1",
            Self::F2 => "F2",
            Self::F3 => "F3",
        }
    }

    pub fn feedback_enabled(self) -> bool {
        matches!(self, Self::F2 | Self::F3)
    }

    pub fn abstention_enabled(self) -> bool {
        matches!(self, Self::F1 | Self::F3)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QualificationState {
    Known,
    Unknown,
    NoCandidate,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum QualificationReason {
    QualifiedByFrozenRule,
    NoObservations,
    InsufficientEvidence,
    AllLegalPagesResident,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct CandidateScore {
    pub page: PageId,
    pub count: u64,
    pub empirical_frequency: Option<f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct QualificationResult {
    pub current_page: PageId,
    pub state: QualificationState,
    pub reason: QualificationReason,
    pub row_support: u64,
    pub global_ranking: Vec<CandidateScore>,
    pub actionable_ranking: Vec<CandidateScore>,
    pub global_margin: Option<f64>,
    pub actionable_margin: Option<f64>,
}

impl QualificationResult {
    pub fn actionable_first(&self) -> Option<PageId> {
        self.actionable_ranking.first().map(|score| score.page)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(tag = "action_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PolicyAction {
    Prefetch { page: PageId },
    NoOp { reason: ActionReason },
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ActionReason {
    DemandOnly,
    Abstain,
    NoCandidate,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LoadCause {
    Demand,
    Prefetch,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PrefetchOutcome {
    Useful,
    EvictedUnused,
    ResidentUnusedAtEnd,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(tag = "event_type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Event {
    PageLoaded {
        step: usize,
        page: PageId,
        residency_id: u64,
        cause: LoadCause,
    },
    PageEvicted {
        step: usize,
        page: PageId,
        residency_id: u64,
        cause: LoadCause,
    },
    DemandAccess {
        step: usize,
        page: PageId,
        hit: bool,
        residency_id: u64,
        in_evaluation: bool,
    },
    ObservationRecorded {
        step: usize,
        from: PageId,
        to: PageId,
        knowledge_updated: bool,
    },
    QualificationEvaluated {
        step: usize,
        state: QualificationState,
        reason: QualificationReason,
        actionable_first: Option<PageId>,
    },
    DecisionSealed {
        step: usize,
        arm: PolicyArm,
        qualification_state: Option<QualificationState>,
        action: PolicyAction,
    },
    PrefetchRequested {
        step: usize,
        page: PageId,
    },
    PrefetchSkipped {
        step: usize,
        reason: ActionReason,
    },
    FeedbackSkippedMaxGeneration {
        step: usize,
        generation: u64,
    },
    KnowledgeGenerationCreated {
        step: usize,
        generation: u64,
        training_prefix_end: usize,
        grid_content_sha256: String,
    },
    PrefetchLifecycleClosed {
        step: usize,
        page: PageId,
        residency_id: u64,
        outcome: PrefetchOutcome,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct LedgerEvent {
    pub sequence: u64,
    pub run_id: String,
    #[serde(flatten)]
    pub event: Event,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Default)]
pub struct Metrics {
    pub evaluation_demand_accesses: u64,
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
    pub feedback_skipped_max_generation: u64,
    pub known_decisions: u64,
    pub unknown_decisions: u64,
    pub no_candidate_decisions: u64,
    pub resident_page_steps: u64,
    pub global_top1_correct: u64,
    pub global_top1_predictions: u64,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct GridSnapshot {
    pub counts: BTreeMap<String, u64>,
    pub row_supports: BTreeMap<PageId, u64>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct SimulationResult {
    pub schema_version: String,
    pub run_id: String,
    pub arm: PolicyArm,
    pub world_id: String,
    pub config_sha256: String,
    pub metrics: Metrics,
    pub warmup_grid: GridSnapshot,
    pub final_grid: GridSnapshot,
    pub final_generation: u64,
    pub final_resident_lru_oldest_to_newest: Vec<PageId>,
    pub ledger: Vec<LedgerEvent>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct ReferenceProjection {
    pub demand_faults: u64,
    pub demand_page_loads: u64,
    pub prefetch_page_loads: u64,
    pub backing_store_reads: u64,
    pub page_evictions: u64,
    pub prefetch_requests: u64,
    pub prefetch_abstentions: u64,
    pub known_decisions: u64,
    pub unknown_decisions: u64,
    pub no_candidate_decisions: u64,
    pub feedback_updates: u64,
    pub feedback_skipped_max_generation: u64,
    pub final_grid: GridSnapshot,
    pub final_generation: u64,
    pub final_resident_lru_oldest_to_newest: Vec<PageId>,
}

impl From<&SimulationResult> for ReferenceProjection {
    fn from(result: &SimulationResult) -> Self {
        Self {
            demand_faults: result.metrics.demand_faults,
            demand_page_loads: result.metrics.demand_page_loads,
            prefetch_page_loads: result.metrics.prefetch_page_loads,
            backing_store_reads: result.metrics.backing_store_reads,
            page_evictions: result.metrics.page_evictions,
            prefetch_requests: result.metrics.prefetch_requests,
            prefetch_abstentions: result.metrics.prefetch_abstentions,
            known_decisions: result.metrics.known_decisions,
            unknown_decisions: result.metrics.unknown_decisions,
            no_candidate_decisions: result.metrics.no_candidate_decisions,
            feedback_updates: result.metrics.feedback_updates,
            feedback_skipped_max_generation: result.metrics.feedback_skipped_max_generation,
            final_grid: result.final_grid.clone(),
            final_generation: result.final_generation,
            final_resident_lru_oldest_to_newest: result.final_resident_lru_oldest_to_newest.clone(),
        }
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
