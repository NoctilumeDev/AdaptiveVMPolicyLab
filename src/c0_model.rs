use crate::model::PageId;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const C0_PAGE_SIZE: usize = 4096;
pub const C0_PAGE_DIGEST_SIZE: usize = 32;
pub const C0_ROUTING_SLOTS: usize = 4;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0FoundationConfig {
    pub schema_version: String,
    pub run_class: String,
    pub contract_status: String,
    pub contract_source_sha256: String,
    pub capability_certificate_allowed: bool,
    pub environment_binding: String,
    pub platform_execution_status: String,
    pub dataset: C0DatasetConfig,
    pub fixed_policy: C0PolicyConfig,
    pub observer: C0ObserverConfig,
    pub worlds: Vec<C0World>,
}

impl C0FoundationConfig {
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, String> {
        let config: Self = serde_json::from_slice(bytes)
            .map_err(|error| format!("invalid C0 foundation config JSON: {error}"))?;
        config.validate()?;
        Ok(config)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != "c0-foundation-development/0.1"
            || self.run_class != "DEVELOPMENT_ONLY"
            || self.contract_status != "FOUNDATION_DEVELOPMENT_CANDIDATE"
        {
            return Err("unsupported C0 foundation identity".into());
        }
        if self.capability_certificate_allowed
            || self.environment_binding != "UNBOUND"
            || self.platform_execution_status != "NOT_IMPLEMENTED"
        {
            return Err("C0 foundation must not claim an environment or capability".into());
        }
        if self.contract_source_sha256.len() != 64
            || !self
                .contract_source_sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err("contract_source_sha256 must be a 64-character hex digest".into());
        }
        self.dataset.validate()?;
        self.fixed_policy.validate()?;
        self.observer.validate()?;
        if self.worlds.len() != 2 {
            return Err("C0 foundation requires exactly two fixture Worlds".into());
        }
        let mut ids = BTreeSet::new();
        let mut kinds = BTreeSet::new();
        for world in &self.worlds {
            world.validate()?;
            if !ids.insert(world.world_id.as_str()) || !kinds.insert(world.world_kind) {
                return Err("C0 fixture World identities and kinds must be unique".into());
            }
        }
        let expected = BTreeSet::from([C0WorldKind::StableLocality, C0WorldKind::FrozenPhaseShift]);
        if kinds != expected {
            return Err("C0 fixture Worlds must be STABLE_LOCALITY and FROZEN_PHASE_SHIFT".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0DatasetConfig {
    pub page_size: usize,
    pub branching_factor: usize,
    pub routing_levels: usize,
    pub page_count: usize,
    pub format_version: u16,
}

impl C0DatasetConfig {
    pub fn validate(&self) -> Result<(), String> {
        if self.page_size != C0_PAGE_SIZE
            || self.branching_factor != C0_ROUTING_SLOTS
            || self.routing_levels != 3
            || self.format_version != 1
        {
            return Err("C0 fixture dataset parameters differ from the frozen format".into());
        }
        let expected = complete_tree_page_count(self.branching_factor, self.routing_levels)?;
        if self.page_count != expected {
            return Err(format!(
                "C0 page_count mismatch: expected {expected}, got {}",
                self.page_count
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0PolicyConfig {
    pub predictor: String,
    pub abstention: bool,
    pub feedback_retention: String,
    pub future_action: String,
}

impl C0PolicyConfig {
    fn validate(&self) -> Result<(), String> {
        if self.predictor != "FIRST_ORDER_TRANSITION"
            || !self.abstention
            || self.feedback_retention != "CUMULATIVE"
            || self.future_action != "LINUX_READAHEAD_ONE_PAGE"
        {
            return Err("C0 fixed policy differs from P1 + Abstention + CUMULATIVE".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0ObserverConfig {
    pub mode: String,
    pub transition_scope: String,
    pub delivery: String,
    pub gap_rule: String,
}

impl C0ObserverConfig {
    fn validate(&self) -> Result<(), String> {
        if self.mode != "APPLICATION_COOPERATIVE_PREFIX_ONLY"
            || self.transition_scope != "PER_QUERY_SHARED_GRID"
            || self.delivery != "NONBLOCKING_DROP_ON_FAILURE"
            || self.gap_rule != "BREAK_PREDECESSOR_ON_NONCONTIGUOUS_ORDINAL"
        {
            return Err("C0 observer semantics differ from the frozen contract".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum C0WorldKind {
    StableLocality,
    FrozenPhaseShift,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0World {
    pub world_id: String,
    pub world_kind: C0WorldKind,
    pub requests: Vec<C0Request>,
}

impl C0World {
    fn validate(&self) -> Result<(), String> {
        if self.world_id.trim().is_empty() || self.requests.len() != 16 {
            return Err("each C0 fixture World requires an identity and 16 requests".into());
        }
        let mut ids = BTreeSet::new();
        let mut previous_offset = None;
        for request in &self.requests {
            request.validate()?;
            if !ids.insert(request.request_id) {
                return Err("request IDs must be unique within a World".into());
            }
            if previous_offset.is_some_and(|offset| request.planned_offset_us < offset) {
                return Err("planned request offsets must be nondecreasing".into());
            }
            previous_offset = Some(request.planned_offset_us);
        }
        let selectors: Vec<_> = self
            .requests
            .iter()
            .map(|request| request.query_key().map(|key| (key >> 62) as u8))
            .collect::<Result<_, _>>()?;
        match self.world_kind {
            C0WorldKind::StableLocality if selectors.iter().any(|selector| *selector != 0) => {
                return Err("STABLE_LOCALITY must remain in root selector zero".into());
            }
            C0WorldKind::FrozenPhaseShift
                if selectors[..8].iter().any(|selector| *selector != 0)
                    || selectors[8..].iter().any(|selector| *selector != 3) =>
            {
                return Err(
                    "FROZEN_PHASE_SHIFT must switch from root selector zero to three".into(),
                );
            }
            _ => {}
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct C0Request {
    pub request_id: u64,
    pub planned_offset_us: u64,
    pub query_key_hex: String,
}

impl C0Request {
    fn validate(&self) -> Result<(), String> {
        if self.request_id == 0 {
            return Err("request_id must be positive".into());
        }
        self.query_key().map(|_| ())
    }

    pub fn query_key(&self) -> Result<u64, String> {
        if self.query_key_hex.len() != 16
            || !self
                .query_key_hex
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit())
        {
            return Err("query_key_hex must contain exactly 16 hexadecimal characters".into());
        }
        u64::from_str_radix(&self.query_key_hex, 16)
            .map_err(|error| format!("invalid query_key_hex: {error}"))
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    deny_unknown_fields,
    tag = "event_type",
    rename_all = "SCREAMING_SNAKE_CASE"
)]
pub enum C0ObserverMessage {
    PageAccessObserved {
        run_id: String,
        world_id: String,
        query_id: u64,
        ordinal_in_query: u32,
        current_page: PageId,
        observed_at_mono_ns: u64,
    },
    QueryCompleted {
        run_id: String,
        world_id: String,
        query_id: u64,
        final_ordinal_in_query: u32,
        completed_at_mono_ns: u64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct C0QueryIdentity {
    pub run_id: String,
    pub world_id: String,
    pub query_id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct C0Transition {
    pub identity: C0QueryIdentity,
    pub from: PageId,
    pub to: PageId,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum C0ObservationOutcome {
    Started,
    Transition(C0Transition),
    GapReset,
    StaleReset,
    QueryCompleted,
}

#[derive(Clone, Debug, Default)]
pub struct C0ObserverTracker {
    predecessors: BTreeMap<C0QueryIdentity, (u32, PageId)>,
}

impl C0ObserverTracker {
    pub fn accept(&mut self, message: &C0ObserverMessage) -> C0ObservationOutcome {
        match message {
            C0ObserverMessage::PageAccessObserved {
                run_id,
                world_id,
                query_id,
                ordinal_in_query,
                current_page,
                ..
            } => {
                let identity = C0QueryIdentity {
                    run_id: run_id.clone(),
                    world_id: world_id.clone(),
                    query_id: *query_id,
                };
                match self.predecessors.get(&identity).copied() {
                    None => {
                        self.predecessors
                            .insert(identity, (*ordinal_in_query, *current_page));
                        C0ObservationOutcome::Started
                    }
                    Some((previous_ordinal, previous_page))
                        if *ordinal_in_query == previous_ordinal + 1 =>
                    {
                        self.predecessors
                            .insert(identity.clone(), (*ordinal_in_query, *current_page));
                        C0ObservationOutcome::Transition(C0Transition {
                            identity,
                            from: previous_page,
                            to: *current_page,
                        })
                    }
                    Some((previous_ordinal, _)) if *ordinal_in_query > previous_ordinal + 1 => {
                        self.predecessors
                            .insert(identity, (*ordinal_in_query, *current_page));
                        C0ObservationOutcome::GapReset
                    }
                    Some(_) => {
                        self.predecessors.remove(&identity);
                        C0ObservationOutcome::StaleReset
                    }
                }
            }
            C0ObserverMessage::QueryCompleted {
                run_id,
                world_id,
                query_id,
                ..
            } => {
                self.predecessors.remove(&C0QueryIdentity {
                    run_id: run_id.clone(),
                    world_id: world_id.clone(),
                    query_id: *query_id,
                });
                C0ObservationOutcome::QueryCompleted
            }
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0QueryResult {
    pub query_id: u64,
    pub query_key_hex: String,
    pub page_chain: Vec<PageId>,
    pub result_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct C0DatasetManifest {
    pub schema_version: String,
    pub dataset_sha256: String,
    pub page_size: usize,
    pub page_count: usize,
    pub byte_length: usize,
    pub world_results: BTreeMap<String, Vec<C0QueryResult>>,
}

pub fn complete_tree_page_count(
    branching_factor: usize,
    routing_levels: usize,
) -> Result<usize, String> {
    let mut total = 0usize;
    let mut level = 1usize;
    for _ in 0..=routing_levels {
        total = total.checked_add(level).ok_or("C0 page count overflow")?;
        level = level
            .checked_mul(branching_factor)
            .ok_or("C0 page count overflow")?;
    }
    Ok(total)
}
