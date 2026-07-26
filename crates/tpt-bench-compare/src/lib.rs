//! Compare Criterion benchmark runs between git branches.
//!
//! Parse Criterion's `estimates.json` output and generate Markdown/HTML diff reports
//! highlighting performance regressions and improvements.
//!
//! # Examples
//!
//! ```ignore
//! use tpt_bench_compare::*;
//!
//! let base = parse_estimates("target/criterion/bench1/estimates.json").unwrap();
//! let head = parse_estimates("target/criterion/bench1/estimates.json").unwrap();
//!
//! let diff = compare(&base, &head);
//! let report = generate_markdown_report(&diff);
//! std::fs::write("bench-report.md", report).unwrap();
//! ```

use serde::Deserialize;
use std::collections::HashMap;

/// Percentage threshold above which a change is considered a regression.
pub const REGRESSION_THRESHOLD: f64 = 5.0;

/// Percentage threshold below which a change is considered an improvement.
pub const IMPROVEMENT_THRESHOLD: f64 = -5.0;

/// Criterion's point estimate for a benchmark.
#[derive(Debug, Clone, Deserialize)]
pub struct Estimate {
    /// The point estimate value (in nanoseconds).
    #[serde(rename = "point_estimate")]
    pub point_estimate: f64,
    /// The standard deviation.
    #[serde(rename = "std_dev", default)]
    pub std_dev: f64,
    /// Lower confidence bound.
    #[serde(rename = "confidence_interval", default)]
    pub confidence_interval: Option<ConfidenceInterval>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ConfidenceInterval {
    #[serde(rename = "lower_bound", default)]
    pub lower_bound: f64,
    #[serde(rename = "upper_bound", default)]
    pub upper_bound: f64,
    #[serde(rename = "confidence_level", default)]
    pub confidence_level: f64,
}

/// A single benchmark's estimates.
#[derive(Debug, Clone, Deserialize)]
pub struct BenchmarkEstimates {
    /// Mean estimate.
    #[serde(default)]
    pub mean: Option<Estimate>,
    /// Median estimate.
    #[serde(default)]
    pub median: Option<Estimate>,
    /// Slope estimate (for throughput benchmarks).
    #[serde(default)]
    pub slope: Option<Estimate>,
}

/// Comparison result for a single benchmark.
#[derive(Debug, Clone)]
pub struct BenchmarkDiff {
    /// Benchmark name.
    pub name: String,
    /// Base branch mean (ns).
    pub base_mean: f64,
    /// Head branch mean (ns).
    pub head_mean: f64,
    /// Percentage change (positive = regression).
    pub change_pct: f64,
    /// Classification.
    pub classification: ChangeClassification,
}

/// How significant the change is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChangeClassification {
    /// Less than 1% change — negligible.
    Negligible,
    /// 1-5% change — slight.
    Slight,
    /// 5-20% change — moderate.
    Moderate,
    /// More than 20% change — significant.
    Significant,
    /// Regression (positive change).
    Regression,
    /// Improvement (negative change).
    Improvement,
}

impl ChangeClassification {
    pub fn from_change(pct: f64) -> Self {
        let abs = pct.abs();
        if abs < 1.0 {
            ChangeClassification::Negligible
        } else if abs < 5.0 {
            ChangeClassification::Slight
        } else if abs < 20.0 {
            ChangeClassification::Moderate
        } else {
            ChangeClassification::Significant
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ChangeClassification::Negligible => "negligible",
            ChangeClassification::Slight => "slight",
            ChangeClassification::Moderate => "moderate",
            ChangeClassification::Significant => "significant",
            ChangeClassification::Regression => "regression",
            ChangeClassification::Improvement => "improvement",
        }
    }
}

/// Full comparison result.
#[derive(Debug, Clone)]
pub struct ComparisonResult {
    pub diffs: Vec<BenchmarkDiff>,
    pub regressions: usize,
    pub improvements: usize,
    pub unchanged: usize,
}

/// Parse a Criterion `estimates.json` file.
pub fn parse_estimates(
    json: &str,
) -> Result<HashMap<String, BenchmarkEstimates>, serde_json::Error> {
    serde_json::from_str(json)
}

/// Compare two sets of benchmark estimates.
pub fn compare(
    base: &HashMap<String, BenchmarkEstimates>,
    head: &HashMap<String, BenchmarkEstimates>,
) -> ComparisonResult {
    let mut diffs = Vec::new();

    for (name, head_est) in head {
        if let Some(base_est) = base.get(name) {
            let base_mean = base_est
                .mean
                .as_ref()
                .map(|e| e.point_estimate)
                .unwrap_or(0.0);
            let head_mean = head_est
                .mean
                .as_ref()
                .map(|e| e.point_estimate)
                .unwrap_or(0.0);

            let change_pct = if base_mean > 0.0 {
                ((head_mean - base_mean) / base_mean) * 100.0
            } else {
                0.0
            };

            let classification = if change_pct >= 20.0 {
                ChangeClassification::Regression
            } else if change_pct <= -20.0 {
                ChangeClassification::Improvement
            } else {
                ChangeClassification::from_change(change_pct)
            };

            diffs.push(BenchmarkDiff {
                name: name.clone(),
                base_mean,
                head_mean,
                change_pct,
                classification,
            });
        }
    }

    let regressions = diffs
        .iter()
        .filter(|d| d.change_pct > REGRESSION_THRESHOLD)
        .count();
    let improvements = diffs
        .iter()
        .filter(|d| d.change_pct < IMPROVEMENT_THRESHOLD)
        .count();
    let unchanged = diffs.len() - regressions - improvements;

    ComparisonResult {
        diffs,
        regressions,
        improvements,
        unchanged,
    }
}

/// Generate a Markdown report from comparison results.
pub fn generate_markdown_report(result: &ComparisonResult) -> String {
    let mut md = String::from("# Benchmark Comparison Report\n\n");

    md.push_str(&format!(
        "- **Regressions:** {}\n- **Improvements:** {}\n- **Unchanged:** {}\n\n",
        result.regressions, result.improvements, result.unchanged
    ));

    if result.regressions > 0 {
        md.push_str("## Regressions\n\n");
        md.push_str("| Benchmark | Base (ns) | Head (ns) | Change |\n");
        md.push_str("|-----------|-----------|-----------|--------|\n");
        for diff in &result.diffs {
            if diff.change_pct > REGRESSION_THRESHOLD {
                md.push_str(&format!(
                    "| {} | {:.1} | {:.1} | +{:.1}% |\n",
                    diff.name, diff.base_mean, diff.head_mean, diff.change_pct
                ));
            }
        }
        md.push('\n');
    }

    if result.improvements > 0 {
        md.push_str("## Improvements\n\n");
        md.push_str("| Benchmark | Base (ns) | Head (ns) | Change |\n");
        md.push_str("|-----------|-----------|-----------|--------|\n");
        for diff in &result.diffs {
            if diff.change_pct < IMPROVEMENT_THRESHOLD {
                md.push_str(&format!(
                    "| {} | {:.1} | {:.1} | {:.1}% |\n",
                    diff.name, diff.base_mean, diff.head_mean, diff.change_pct
                ));
            }
        }
        md.push('\n');
    }

    md.push_str("## All Benchmarks\n\n");
    md.push_str("| Benchmark | Base (ns) | Head (ns) | Change | Classification |\n");
    md.push_str("|-----------|-----------|-----------|--------|----------------|\n");
    for diff in &result.diffs {
        let sign = if diff.change_pct >= 0.0 { "+" } else { "" };
        md.push_str(&format!(
            "| {} | {:.1} | {:.1} | {}{:.1}% | {} |\n",
            diff.name,
            diff.base_mean,
            diff.head_mean,
            sign,
            diff.change_pct,
            diff.classification.label()
        ));
    }

    md
}

/// Generate an HTML report from comparison results.
pub fn generate_html_report(result: &ComparisonResult) -> String {
    let mut html = String::from(
        r#"<!DOCTYPE html>
<html>
<head><title>Benchmark Comparison</title>
<style>
body { font-family: sans-serif; margin: 2rem; }
table { border-collapse: collapse; width: 100%; }
th, td { border: 1px solid #ddd; padding: 8px; text-align: right; }
th { background: #f5f5f5; }
.regression { color: #d32f2f; font-weight: bold; }
.improvement { color: #388e3c; font-weight: bold; }
</style>
</head>
<body>
<h1>Benchmark Comparison Report</h1>
<p>Regressions: <strong>"#,
    );

    html.push_str(&result.regressions.to_string());
    html.push_str("</strong> | Improvements: <strong>");
    html.push_str(&result.improvements.to_string());
    html.push_str("</strong> | Unchanged: <strong>");
    html.push_str(&result.unchanged.to_string());
    html.push_str("</strong></p>\n<table><tr><th>Benchmark</th><th>Base (ns)</th><th>Head (ns)</th><th>Change</th><th>Classification</th></tr>\n");

    for diff in &result.diffs {
        let sign = if diff.change_pct >= 0.0 { "+" } else { "" };
        let css_class = if diff.change_pct > REGRESSION_THRESHOLD {
            " class=\"regression\""
        } else if diff.change_pct < IMPROVEMENT_THRESHOLD {
            " class=\"improvement\""
        } else {
            ""
        };
        html.push_str(&format!(
            "<tr{}><td>{}</td><td>{:.1}</td><td>{:.1}</td><td>{}{:.1}%</td><td>{}</td></tr>\n",
            css_class,
            diff.name,
            diff.base_mean,
            diff.head_mean,
            sign,
            diff.change_pct,
            diff.classification.label()
        ));
    }

    html.push_str("</table></body></html>\n");
    html
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_estimates_json() {
        let json = r#"{
            "bench_add": {
                "mean": {"point_estimate": 100.0, "std_dev": 5.0},
                "median": {"point_estimate": 98.0, "std_dev": 4.0}
            }
        }"#;
        let est = parse_estimates(json).unwrap();
        assert_eq!(est.len(), 1);
        let bench = est.get("bench_add").unwrap();
        assert_eq!(bench.mean.as_ref().unwrap().point_estimate, 100.0);
    }

    #[test]
    fn compare_benchmarks() {
        let mut base = HashMap::new();
        base.insert(
            "bench_a".to_string(),
            BenchmarkEstimates {
                mean: Some(Estimate {
                    point_estimate: 100.0,
                    std_dev: 5.0,
                    confidence_interval: None,
                }),
                median: None,
                slope: None,
            },
        );

        let mut head = HashMap::new();
        head.insert(
            "bench_a".to_string(),
            BenchmarkEstimates {
                mean: Some(Estimate {
                    point_estimate: 120.0,
                    std_dev: 5.0,
                    confidence_interval: None,
                }),
                median: None,
                slope: None,
            },
        );

        let result = compare(&base, &head);
        assert_eq!(result.diffs.len(), 1);
        assert!(result.diffs[0].change_pct > 19.0 && result.diffs[0].change_pct < 21.0);
        assert!(result.diffs[0].classification == ChangeClassification::Regression);
    }

    #[test]
    fn classification_boundaries() {
        assert_eq!(
            ChangeClassification::from_change(0.5),
            ChangeClassification::Negligible
        );
        assert_eq!(
            ChangeClassification::from_change(2.0),
            ChangeClassification::Slight
        );
        assert_eq!(
            ChangeClassification::from_change(10.0),
            ChangeClassification::Moderate
        );
        assert_eq!(
            ChangeClassification::from_change(25.0),
            ChangeClassification::Significant
        );
    }

    #[test]
    fn markdown_report_generation() {
        let result = ComparisonResult {
            diffs: vec![BenchmarkDiff {
                name: "bench_a".to_string(),
                base_mean: 100.0,
                head_mean: 130.0,
                change_pct: 30.0,
                classification: ChangeClassification::Regression,
            }],
            regressions: 1,
            improvements: 0,
            unchanged: 0,
        };

        let md = generate_markdown_report(&result);
        assert!(md.contains("**Regressions:** 1"));
        assert!(md.contains("bench_a"));
        assert!(md.contains("+30.0%"));
    }

    #[test]
    fn html_report_generation() {
        let result = ComparisonResult {
            diffs: vec![BenchmarkDiff {
                name: "bench_a".to_string(),
                base_mean: 100.0,
                head_mean: 80.0,
                change_pct: -20.0,
                classification: ChangeClassification::Improvement,
            }],
            regressions: 0,
            improvements: 1,
            unchanged: 0,
        };

        let html = generate_html_report(&result);
        assert!(html.contains("bench_a"));
        assert!(html.contains("-20.0%"));
        assert!(html.contains("class=\"improvement\""));
    }
}
