//! Core of ARA 1271 Recruitment Consultant: hiring-funnel bottleneck diagnosis.
//!
//! Each stage reports how many candidates entered, how many passed to the
//! next stage, the average days spent in the stage and how many are still
//! waiting. From that we compute per-stage conversion, a bottleneck score
//! (drop-off + delay + queue), an overall funnel health score (0-100) and
//! concrete improvement recommendations. Pure arithmetic, fully offline.

#[derive(Debug, Clone, PartialEq)]
pub struct Stage {
    pub name: String,
    pub entered: u32,
    pub passed: u32,
    pub avg_days: f64,
    pub waiting: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StageReport {
    pub name: String,
    pub entered: u32,
    pub passed: u32,
    pub avg_days: f64,
    pub waiting: u32,
    pub conversion: f64,     // passed / entered, 0..1
    pub dropped: u32,        // entered - passed
    pub waiting_ratio: f64,  // waiting / entered, 0..1
    pub bottleneck_score: f64, // 0..1, higher = worse
    pub is_bottleneck: bool,
    pub flags: Vec<&'static str>, // low_conversion | slow_stage | long_queue
}

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnosis {
    pub stages: Vec<StageReport>,
    pub bottleneck: String,
    pub bottleneck_score: f64,
    pub health: f64, // 0..100, higher = healthier
    pub grade: &'static str, // healthy | fair | strained | critical
    pub overall_conversion: f64, // last passed / first entered
    pub total_days: f64,     // sum of avg_days across stages
    pub total_waiting: u32,
    pub recommendations: Vec<&'static str>,
}

fn round2(v: f64) -> f64 { (v * 100.0).round() / 100.0 }
fn round4(v: f64) -> f64 { (v * 10000.0).round() / 10000.0 }

pub fn conversion(s: &Stage) -> f64 {
    if s.entered == 0 { 0.0 } else { round4(s.passed as f64 / s.entered as f64) }
}

/// Bottleneck score: 60% drop-off, 25% delay (14 days saturates),
/// 15% queue pressure (waiting relative to entered).
pub fn bottleneck_score(s: &Stage) -> f64 {
    let drop = 1.0 - conversion(s);
    let delay = (s.avg_days / 14.0).min(1.0);
    let queue = if s.entered == 0 { 0.0 } else { (s.waiting as f64 / s.entered as f64).min(1.0) };
    round4(drop * 0.60 + delay * 0.25 + queue * 0.15)
}

pub fn grade(health: f64) -> &'static str {
    if health >= 80.0 { "healthy" }
    else if health >= 65.0 { "fair" }
    else if health >= 50.0 { "strained" }
    else { "critical" }
}

pub fn flags_for(s: &Stage) -> Vec<&'static str> {
    let mut flags = Vec::new();
    if conversion(s) < 0.50 { flags.push("low_conversion"); }
    if s.avg_days > 7.0 { flags.push("slow_stage"); }
    if s.entered > 0 && s.waiting as f64 / s.entered as f64 > 0.25 { flags.push("long_queue"); }
    flags
}

fn recommendations(stages: &[Stage], bottleneck: &Stage) -> Vec<&'static str> {
    let mut recs: Vec<&'static str> = Vec::new();
    let push = |r: &'static str, recs: &mut Vec<&'static str>| {
        if !recs.contains(&r) { recs.push(r); }
    };
    // Fix the bottleneck first, according to what makes it the bottleneck.
    if conversion(bottleneck) < 0.50 {
        push("clarify_criteria", &mut recs);
        push("structured_scorecard", &mut recs);
    }
    if bottleneck.avg_days > 7.0 {
        push("stage_sla", &mut recs);
        push("batch_scheduling", &mut recs);
    }
    if bottleneck.entered > 0 && bottleneck.waiting as f64 / bottleneck.entered as f64 > 0.25 {
        push("triage_queue", &mut recs);
        push("add_reviewers", &mut recs);
    }
    // Then any other stage with a serious flag.
    for s in stages {
        if s.avg_days > 10.0 { push("stage_sla", &mut recs); }
        if s.entered > 0 && s.waiting as f64 / s.entered as f64 > 0.35 {
            push("triage_queue", &mut recs);
        }
        if conversion(s) < 0.35 { push("review_job_post", &mut recs); }
    }
    push("candidate_updates", &mut recs);
    push("measure_weekly", &mut recs);
    recs
}

pub fn diagnose(stages: &[Stage]) -> Result<Diagnosis, String> {
    if stages.is_empty() { return Err("no stages".into()); }
    for s in stages {
        if s.name.trim().is_empty() { return Err("stage without name".into()); }
        if s.entered == 0 { return Err(format!("entered must be > 0 in {}", s.name)); }
        if s.passed > s.entered { return Err(format!("passed > entered in {}", s.name)); }
        if s.waiting > s.entered { return Err(format!("waiting > entered in {}", s.name)); }
        if !(0.0..=90.0).contains(&s.avg_days) {
            return Err(format!("avg_days out of 0..90 in {}", s.name));
        }
    }
    let scores: Vec<f64> = stages.iter().map(bottleneck_score).collect();
    let (b_idx, &b_score) = scores.iter().enumerate()
        .max_by(|a, b| a.1.partial_cmp(b.1).unwrap()).unwrap();
    let reports: Vec<StageReport> = stages.iter().enumerate().map(|(i, s)| StageReport {
        name: s.name.clone(),
        entered: s.entered,
        passed: s.passed,
        avg_days: s.avg_days,
        waiting: s.waiting,
        conversion: conversion(s),
        dropped: s.entered - s.passed,
        waiting_ratio: round4(s.waiting as f64 / s.entered as f64),
        bottleneck_score: scores[i],
        is_bottleneck: i == b_idx,
        flags: flags_for(s),
    }).collect();
    let mean_score = scores.iter().sum::<f64>() / scores.len() as f64;
    let health = round2((100.0 - mean_score * 100.0).clamp(0.0, 100.0));
    Ok(Diagnosis {
        bottleneck: stages[b_idx].name.clone(),
        bottleneck_score: b_score,
        health,
        grade: grade(health),
        overall_conversion: round4(
            stages.last().unwrap().passed as f64 / stages.first().unwrap().entered as f64),
        total_days: round2(stages.iter().map(|s| s.avg_days).sum()),
        total_waiting: stages.iter().map(|s| s.waiting).sum(),
        recommendations: recommendations(stages, &stages[b_idx]),
        stages: reports,
    })
}

/// Deterministic fictional demo funnel (reference date 2026-12-17).
pub fn demo_stages() -> Vec<Stage> {
    vec![
        Stage { name: "Application".into(), entered: 480, passed: 210, avg_days: 3.2, waiting: 64 },
        Stage { name: "Screening".into(), entered: 210, passed: 96, avg_days: 6.8, waiting: 58 },
        Stage { name: "Interview".into(), entered: 96, passed: 54, avg_days: 9.5, waiting: 31 },
        Stage { name: "Technical test".into(), entered: 54, passed: 38, avg_days: 12.4, waiting: 22 },
        Stage { name: "Offer".into(), entered: 38, passed: 29, avg_days: 5.1, waiting: 7 },
        Stage { name: "Hired".into(), entered: 29, passed: 24, avg_days: 4.0, waiting: 3 },
    ]
}

pub fn diagnosis_json(d: &Diagnosis) -> String {
    let items: Vec<String> = d.stages.iter().map(|s| {
        let flags: Vec<String> = s.flags.iter().map(|f| format!("\"{}\"", f)).collect();
        format!(
            "{{\"name\":\"{}\",\"entered\":{},\"passed\":{},\"avg_days\":{},\"waiting\":{},\"conversion\":{},\"dropped\":{},\"waiting_ratio\":{},\"bottleneck_score\":{},\"is_bottleneck\":{},\"flags\":[{}]}}",
            crate::json::escape(&s.name), s.entered, s.passed, s.avg_days, s.waiting,
            s.conversion, s.dropped, s.waiting_ratio, s.bottleneck_score,
            s.is_bottleneck, flags.join(","))
    }).collect();
    let recs: Vec<String> = d.recommendations.iter().map(|r| format!("\"{}\"", r)).collect();
    format!(
        "{{\"agent\":\"ara1271\",\"date\":\"2026-12-17\",\"health\":{},\"grade\":\"{}\",\"bottleneck\":\"{}\",\"bottleneck_score\":{},\"overall_conversion\":{},\"total_days\":{},\"total_waiting\":{},\"recommendations\":[{}],\"stages\":[{}]}}",
        d.health, d.grade, crate::json::escape(&d.bottleneck), d.bottleneck_score,
        d.overall_conversion, d.total_days, d.total_waiting, recs.join(","), items.join(","))
}
