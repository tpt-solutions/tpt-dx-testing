use std::collections::HashMap;
use tpt_bench_compare::*;

fn main() {
    let mut base = HashMap::new();
    base.insert(
        "json_parse".to_string(),
        BenchmarkEstimates {
            mean: Some(Estimate {
                point_estimate: 150.0,
                std_dev: 5.0,
                confidence_interval: None,
            }),
            median: None,
            slope: None,
        },
    );
    base.insert(
        "sort_large".to_string(),
        BenchmarkEstimates {
            mean: Some(Estimate {
                point_estimate: 800.0,
                std_dev: 20.0,
                confidence_interval: None,
            }),
            median: None,
            slope: None,
        },
    );

    let mut head = HashMap::new();
    head.insert(
        "json_parse".to_string(),
        BenchmarkEstimates {
            mean: Some(Estimate {
                point_estimate: 145.0,
                std_dev: 4.0,
                confidence_interval: None,
            }),
            median: None,
            slope: None,
        },
    );
    head.insert(
        "sort_large".to_string(),
        BenchmarkEstimates {
            mean: Some(Estimate {
                point_estimate: 1050.0,
                std_dev: 30.0,
                confidence_interval: None,
            }),
            median: None,
            slope: None,
        },
    );

    let result = compare(&base, &head);

    println!("Regressions: {}", result.regressions);
    println!("Improvements: {}", result.improvements);
    println!("Unchanged: {}", result.unchanged);

    let md = generate_markdown_report(&result);
    println!("\n{}", md);

    let html = generate_html_report(&result);
    std::fs::write("bench-report.html", &html).unwrap();
    println!("Wrote bench-report.html");
}
