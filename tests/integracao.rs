use ara1271::grafico::chart_svg;
use ara1271::json::parse_stages;
use ara1271::nucleo::{
    bottleneck_score, conversion, demo_stages, diagnose, diagnosis_json, grade, Stage,
};
use ara1271::web::PAGE;
use std::collections::BTreeSet;

#[test]
fn demo_diagnosis() {
    let d = diagnose(&demo_stages()).unwrap();
    assert_eq!(d.stages.len(), 6);
    assert_eq!(d.bottleneck, "Screening");
    assert_eq!(d.grade, "strained");
    assert!((50.0..65.0).contains(&d.health));
    assert_eq!(d.total_waiting, 185);
    assert!(d.stages.iter().filter(|s| s.is_bottleneck).count() == 1);
    assert!(d.recommendations.contains(&"clarify_criteria"));
    assert!(d.recommendations.contains(&"measure_weekly"));
}

#[test]
fn conversion_and_score() {
    let s = Stage { name: "x".into(), entered: 200, passed: 50, avg_days: 14.0, waiting: 200 };
    assert_eq!(conversion(&s), 0.25);
    // 0.75*0.60 + 1.0*0.25 + 1.0*0.15 = 0.85
    assert_eq!(bottleneck_score(&s), 0.85);
    let perfect = Stage { name: "y".into(), entered: 10, passed: 10, avg_days: 0.0, waiting: 0 };
    assert_eq!(bottleneck_score(&perfect), 0.0);
}

#[test]
fn grades() {
    assert_eq!(grade(90.0), "healthy");
    assert_eq!(grade(70.0), "fair");
    assert_eq!(grade(55.0), "strained");
    assert_eq!(grade(20.0), "critical");
}

#[test]
fn flags_and_recommendations() {
    let stages = vec![
        Stage { name: "Slow".into(), entered: 100, passed: 90, avg_days: 20.0, waiting: 60 },
        Stage { name: "Fine".into(), entered: 90, passed: 80, avg_days: 2.0, waiting: 2 },
    ];
    let d = diagnose(&stages).unwrap();
    assert!(d.stages[0].flags.contains(&"slow_stage"));
    assert!(d.stages[0].flags.contains(&"long_queue"));
    assert!(d.recommendations.contains(&"stage_sla"));
    assert!(d.recommendations.contains(&"triage_queue"));
}

#[test]
fn errors() {
    assert!(diagnose(&[]).is_err());
    let bad = vec![Stage { name: "x".into(), entered: 10, passed: 11, avg_days: 1.0, waiting: 0 }];
    assert!(diagnose(&bad).is_err());
    let zero = vec![Stage { name: "x".into(), entered: 0, passed: 0, avg_days: 1.0, waiting: 0 }];
    assert!(diagnose(&zero).is_err());
    assert!(parse_stages("{}").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/funnel.json").unwrap();
    let stages = parse_stages(&raw).unwrap();
    assert_eq!(stages.len(), 6);
    let d = diagnose(&stages).unwrap();
    let j = diagnosis_json(&d);
    assert!(j.contains("\"bottleneck\":\"Screening\""));
    assert!(j.contains("\"agent\":\"ara1271\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_stages()), chart_svg(&demo_stages()));
    assert!(chart_svg(&demo_stages()).contains("BOTTLENECK"));
    assert!(chart_svg(&demo_stages()).contains("Screening"));
}

fn dict_keys(lang: &str) -> BTreeSet<String> {
    let marker = format!("\n{}:{{", lang);
    let start = PAGE.find(&marker).unwrap_or_else(|| panic!("dict {lang}")) + marker.len();
    let rest = &PAGE[start..];
    // Dictionary ends at the first "}," or "}}" at line level; values contain
    // no unescaped "}," sequences in this page.
    let end = rest.find("},\n").or_else(|| rest.find("}};")).unwrap();
    let body = &rest[..end];
    let mut keys = BTreeSet::new();
    let bytes: Vec<char> = body.chars().collect();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == ':' && i + 1 < bytes.len() && bytes[i + 1] == '"' {
            let mut j = i;
            while j > 0 && (bytes[j - 1].is_ascii_alphanumeric() || bytes[j - 1] == '_') {
                j -= 1;
            }
            if j < i {
                keys.insert(bytes[j..i].iter().collect());
            }
        }
        i += 1;
    }
    keys
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1271-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "document.documentElement.lang"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = dict_keys("en");
    assert!(en.len() >= 30, "en keys: {}", en.len());
    assert_eq!(en, dict_keys("pt"), "pt keys differ from en");
    assert_eq!(en, dict_keys("es"), "es keys differ from en");
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
