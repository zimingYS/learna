//! M06 Phase 3：总体掌握的聚合算法（纯函数）。
//!
//! 算法 `weighted-recency-v1`（ADR-022 D-119）：
//! 1. 每个项目上下文只看最近一条有认定等级的 `mastery_assessments`；
//! 2. 按 90 天半衰期做时间衰减，远期证据权重趋近但不归零（下限 0.05）；
//! 3. 可信度取评估的 `confidence`，没有时按 `evidence_adequacy` 分档；
//! 4. 对等级做加权平均后四舍五入，**不是简单取最高或最新**。

use chrono::{DateTime, Utc};

use crate::shared::EvidenceAdequacy;

pub const METHOD: &str = "weighted-recency-v1";
pub const HALF_LIFE_DAYS: f64 = 90.0;
pub const MIN_RECENCY_WEIGHT: f64 = 0.05;

#[derive(Debug, Clone)]
pub struct ContextEvidence {
    pub level: i16,
    pub assessed_at: DateTime<Utc>,
    pub confidence: Option<f64>,
    pub evidence_adequacy: Option<EvidenceAdequacy>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct OverallCalculation {
    pub level: i16,
    pub confidence: f64,
    pub evidence_cutoff_at: DateTime<Utc>,
    pub explanation: String,
}

fn adequacy_factor(adequacy: Option<EvidenceAdequacy>) -> f64 {
    match adequacy {
        Some(EvidenceAdequacy::Sufficient) => 1.0,
        Some(EvidenceAdequacy::FairlySufficient) => 0.8,
        Some(EvidenceAdequacy::Limited) => 0.5,
        Some(EvidenceAdequacy::Insufficient) => 0.2,
        None => 0.5,
    }
}

pub fn aggregate(contexts: &[ContextEvidence], now: DateTime<Utc>) -> Option<OverallCalculation> {
    if contexts.is_empty() {
        return None;
    }

    let mut weighted_level = 0.0;
    let mut weighted_certainty = 0.0;
    let mut total_weight = 0.0;
    let mut evidence_cutoff_at = contexts[0].assessed_at;
    let mut levels = Vec::with_capacity(contexts.len());

    for context in contexts {
        let age_days = (now - context.assessed_at).num_days().max(0) as f64;
        let recency = 0.5_f64
            .powf(age_days / HALF_LIFE_DAYS)
            .max(MIN_RECENCY_WEIGHT);
        let certainty = context
            .confidence
            .unwrap_or_else(|| adequacy_factor(context.evidence_adequacy))
            .clamp(0.0, 1.0);
        let weight = (recency * certainty).max(0.01);

        weighted_level += f64::from(context.level) * weight;
        weighted_certainty += certainty * weight;
        total_weight += weight;

        if context.assessed_at > evidence_cutoff_at {
            evidence_cutoff_at = context.assessed_at;
        }
        levels.push(format!("L{}", context.level));
    }

    let level = (weighted_level / total_weight).round().clamp(0.0, 4.0) as i16;
    let confidence = ((weighted_certainty / total_weight) * 1000.0).round() / 1000.0;
    let explanation = format!(
        "基于 {} 个项目级认定（{}），按 90 天半衰期与证据可信度加权，总体评定为 L{}，置信度 {:.2}。",
        contexts.len(),
        levels.join("、"),
        level,
        confidence
    );

    Some(OverallCalculation {
        level,
        confidence,
        evidence_cutoff_at,
        explanation,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn time(year: i32, month: u32, day: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(year, month, day, 0, 0, 0)
            .single()
            .unwrap()
    }

    #[test]
    fn empty_contexts_has_no_assessment() {
        assert!(aggregate(&[], time(2026, 12, 1)).is_none());
    }

    #[test]
    fn single_context_keeps_its_level() {
        let result = aggregate(
            &[ContextEvidence {
                level: 3,
                assessed_at: time(2026, 11, 30),
                confidence: Some(0.8),
                evidence_adequacy: None,
            }],
            time(2026, 12, 1),
        )
        .unwrap();

        assert_eq!(result.level, 3);
        assert_eq!(result.confidence, 0.8);
    }

    #[test]
    fn weights_recent_evidence_more_than_old() {
        // 180 天前的 L4 权重只剩 1/4；近期 L1 权重完整 → 聚合约为 1.6，四舍五入 L2。
        let result = aggregate(
            &[
                ContextEvidence {
                    level: 4,
                    assessed_at: time(2026, 6, 4),
                    confidence: Some(1.0),
                    evidence_adequacy: None,
                },
                ContextEvidence {
                    level: 1,
                    assessed_at: time(2026, 12, 1),
                    confidence: Some(1.0),
                    evidence_adequacy: None,
                },
            ],
            time(2026, 12, 1),
        )
        .unwrap();

        assert_eq!(result.level, 2, "不应简单取最高或最新");
        assert_eq!(result.evidence_cutoff_at, time(2026, 12, 1));
    }

    #[test]
    fn adequacy_is_confidence_fallback() {
        let result = aggregate(
            &[
                ContextEvidence {
                    level: 2,
                    assessed_at: time(2026, 12, 1),
                    confidence: None,
                    evidence_adequacy: Some(EvidenceAdequacy::Limited),
                },
                ContextEvidence {
                    level: 4,
                    assessed_at: time(2026, 12, 1),
                    confidence: None,
                    evidence_adequacy: Some(EvidenceAdequacy::Sufficient),
                },
            ],
            time(2026, 12, 1),
        )
        .unwrap();

        assert_eq!(result.level, 3);
        assert!(result.confidence > 0.5 && result.confidence < 1.0);
        assert!(result.explanation.contains("90 天半衰期"));
    }
}
