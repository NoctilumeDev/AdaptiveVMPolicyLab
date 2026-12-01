use crate::grid::TransitionGrid;
use crate::model::{
    ActionReason, CandidateScore, PageId, PolicyAction, PolicyArm, QualificationConfig,
    QualificationReason, QualificationResult, QualificationState,
};
use std::collections::BTreeSet;

pub fn qualify(
    page_universe: &[PageId],
    grid: &TransitionGrid,
    current_page: PageId,
    resident_pages: &BTreeSet<PageId>,
    config: &QualificationConfig,
) -> Result<QualificationResult, String> {
    if page_universe.binary_search(&current_page).is_err() {
        return Err("CURRENT_PAGE_OUTSIDE_DECLARED_UNIVERSE".into());
    }
    if !resident_pages.contains(&current_page) {
        return Err("INVALID_RUNTIME_CHECKPOINT: current_page is not resident".into());
    }
    if resident_pages
        .iter()
        .any(|page| page_universe.binary_search(page).is_err())
    {
        return Err("INVALID_RUNTIME_CHECKPOINT: resident page outside universe".into());
    }

    let row_support = grid.row_support(current_page);
    let mut global_ranking = scores(page_universe, grid, current_page, row_support);
    rank(&mut global_ranking);

    let actionable_pages: Vec<_> = page_universe
        .iter()
        .copied()
        .filter(|page| !resident_pages.contains(page))
        .collect();
    let mut actionable_ranking = scores(&actionable_pages, grid, current_page, row_support);
    rank(&mut actionable_ranking);

    if actionable_ranking.is_empty() {
        return Ok(QualificationResult {
            current_page,
            state: QualificationState::NoCandidate,
            reason: QualificationReason::AllLegalPagesResident,
            row_support,
            global_margin: margin(&global_ranking, row_support),
            actionable_margin: None,
            global_ranking,
            actionable_ranking,
        });
    }

    if row_support == 0 {
        return Ok(QualificationResult {
            current_page,
            state: QualificationState::Unknown,
            reason: QualificationReason::NoObservations,
            row_support,
            global_ranking,
            actionable_ranking,
            global_margin: None,
            actionable_margin: None,
        });
    }

    let top = &actionable_ranking[0];
    let actionable_margin = margin(&actionable_ranking, row_support)
        .expect("non-empty ranking with positive support must have a margin");
    let is_known = row_support >= config.min_row_support
        && top.count >= config.min_candidate_support
        && top.empirical_frequency.expect("positive support") >= config.min_empirical_frequency
        && actionable_margin >= config.min_actionable_margin;

    Ok(QualificationResult {
        current_page,
        state: if is_known {
            QualificationState::Known
        } else {
            QualificationState::Unknown
        },
        reason: if is_known {
            QualificationReason::QualifiedByFrozenRule
        } else {
            QualificationReason::InsufficientEvidence
        },
        row_support,
        global_margin: margin(&global_ranking, row_support),
        actionable_margin: Some(actionable_margin),
        global_ranking,
        actionable_ranking,
    })
}

pub fn decide(arm: PolicyArm, result: Option<&QualificationResult>) -> PolicyAction {
    if arm == PolicyArm::P0 {
        return PolicyAction::NoOp {
            reason: ActionReason::DemandOnly,
        };
    }
    let result = result.expect("predictor arms require a qualification result");
    match result.state {
        QualificationState::NoCandidate => PolicyAction::NoOp {
            reason: ActionReason::NoCandidate,
        },
        QualificationState::Known => PolicyAction::Prefetch {
            page: result
                .actionable_first()
                .expect("KNOWN requires an actionable candidate"),
        },
        QualificationState::Unknown if arm.abstention_enabled() => PolicyAction::NoOp {
            reason: ActionReason::Abstain,
        },
        QualificationState::Unknown => PolicyAction::Prefetch {
            page: result
                .actionable_first()
                .expect("UNKNOWN with candidates must have a deterministic first candidate"),
        },
    }
}

fn scores(
    pages: &[PageId],
    grid: &TransitionGrid,
    current_page: PageId,
    row_support: u64,
) -> Vec<CandidateScore> {
    pages
        .iter()
        .map(|page| {
            let count = grid.count(current_page, *page);
            CandidateScore {
                page: *page,
                count,
                empirical_frequency: (row_support > 0).then_some(count as f64 / row_support as f64),
            }
        })
        .collect()
}

fn rank(scores: &mut [CandidateScore]) {
    scores.sort_by(|left, right| {
        right
            .count
            .cmp(&left.count)
            .then_with(|| left.page.cmp(&right.page))
    });
}

fn margin(scores: &[CandidateScore], row_support: u64) -> Option<f64> {
    if scores.is_empty() || row_support == 0 {
        return None;
    }
    let first = scores[0].count as f64 / row_support as f64;
    let second = scores
        .get(1)
        .map(|score| score.count as f64 / row_support as f64)
        .unwrap_or(0.0);
    Some(first - second)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> QualificationConfig {
        QualificationConfig {
            min_row_support: 2,
            min_candidate_support: 1,
            min_empirical_frequency: 0.5,
            min_actionable_margin: 0.0,
        }
    }

    #[test]
    fn rejects_nonresident_current_page() {
        let error = qualify(
            &[0, 1],
            &TransitionGrid::default(),
            0,
            &BTreeSet::from([1]),
            &config(),
        )
        .unwrap_err();
        assert!(error.contains("INVALID_RUNTIME_CHECKPOINT"));
    }

    #[test]
    fn resident_filter_does_not_renormalize_frequency() {
        let mut grid = TransitionGrid::default();
        for _ in 0..9 {
            grid.observe(0, 1);
        }
        grid.observe(0, 2);
        let result = qualify(
            &[0, 1, 2],
            &grid,
            0,
            &BTreeSet::from([0, 1]),
            &QualificationConfig {
                min_row_support: 1,
                min_candidate_support: 1,
                min_empirical_frequency: 0.5,
                min_actionable_margin: 0.0,
            },
        )
        .unwrap();
        assert_eq!(result.actionable_first(), Some(2));
        assert_eq!(result.actionable_ranking[0].empirical_frequency, Some(0.1));
        assert_eq!(result.state, QualificationState::Unknown);
    }
}
