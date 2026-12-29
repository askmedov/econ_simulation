//! A run or a paired what-if, as Python's `python -m econ_sim`: print it and
//! the effect, and write the same files (run1.csv, run1_with_event.csv,
//! summary.csv, places.csv, log.txt); by quarter, unless asked for months.

use std::path::Path;

use econ_core::geography;
use econ_core::metrics;
use econ_core::quarters::{self, Every};
use econ_core::scenarios::{
    about_number, compare, effect, run_batch, write_places_csv, write_summary_csv, Comparison, Run,
};
use econ_core::settling;
use econ_core::Simulation;

use crate::options::RunArgs;
use crate::report;

pub fn run(args: &RunArgs) -> Result<(), String> {
    let mut config = args.config()?;
    if args.config.is_none() {
        config = args.over_the_years(config);
    }
    let every = args.every_or(Every::Quarter);
    if args.list_events {
        report::print_events(&config);
        return Ok(());
    }
    let forced = args.forced()?;
    // Check the forced events before running anything.
    let mut check = config.clone();
    check.months = 0;
    check.scheduled_events.extend_from_slice(&forced);
    Simulation::new(check)?;

    report::print_header(&config, &forced, args.runs, every);
    let (baseline, scenario) = if forced.is_empty() {
        (run_batch(&config, args.runs)?, None)
    } else {
        let pairs = compare(&config, &forced, args.runs)?;
        (pairs.baseline, Some(pairs.scenario))
    };
    let by_step = |runs: &[Run]| -> Vec<Run> { runs.iter().map(|run| run.every(every)).collect() };
    let shown_baseline = by_step(&baseline);
    let shown_scenario = scenario.as_deref().map(by_step);
    match &shown_scenario {
        None => report::print_steps(&shown_baseline, &baseline, every),
        Some(s) => report::print_comparison(&shown_baseline, s, every),
    }
    let shown = scenario.as_ref().unwrap_or(&baseline);
    if args.runs == 1 {
        // (over generations, only what touched much of the region)
        let most = if config.months > 240 { 1 } else { 2 };
        let told = shown[0].chronicle.text(&shown[0].records, args.log_level.min(most), every);
        if !told.is_empty() {
            println!("\nWhat happened (the most important; all of it in log.txt):");
            for line in told.lines() {
                println!("  {line}");
            }
        }
    }
    match &scenario {
        None => report::print_outlook(&baseline),
        Some(s) => {
            let comparison = Comparison { baseline: baseline.clone(), scenario: s.clone() };
            report::print_effect(&effect(&comparison), &forced, args.runs, config.months);
            if config.map.enabled {
                report::print_places(&comparison, &config, &forced);
            }
        }
    }

    let out = Path::new(&args.out);
    let io = |e: std::io::Error| format!("writing to {}: {e}", out.display());
    let write_csv = |run: &Run, name: &str| match every {
        Every::Month => metrics::write_csv(&run.records, &out.join(name)),
        Every::Quarter => quarters::write_csv(&run.records, &out.join(name)),
    };
    write_csv(&baseline[0], "run1.csv").map_err(io)?;
    let mut arms = vec![("Without forced events", &baseline[0])];
    let mut written = vec!["run1.csv", "summary.csv", "log.txt", "log.json"];
    if let Some(s) = &scenario {
        write_csv(&s[0], "run1_with_event.csv").map_err(io)?;
        arms.push(("With forced events", &s[0]));
        written.insert(1, "run1_with_event.csv");
    }
    write_summary_csv(&out.join("summary.csv"), &shown_baseline, shown_scenario.as_deref(), every).map_err(io)?;
    let (text, json) = report::chronicles(&arms, args.log_level, every);
    std::fs::write(out.join("log.txt"), text).map_err(io)?;
    std::fs::write(out.join("log.json"), json).map_err(io)?;
    if config.map.enabled {
        // (with the villages founded since the start)
        let config = settling::with_sites(&config)?;
        let geo = geography::build(&config)?;
        let names: Vec<String> = config.villages.iter().map(|v| v.name.clone()).collect();
        let about = vec![
            ("kind".to_string(), config.villages.iter().map(|v| v.kind.clone()).collect()),
            ("terrain".to_string(), config.villages.iter().map(|v| v.terrain.clone()).collect()),
            ("x_km".to_string(), geo.x.iter().map(|&x| about_number(x)).collect()),
            ("y_km".to_string(), geo.y.iter().map(|&y| about_number(y)).collect()),
            ("carriage".to_string(), geo.transport.iter().map(|&t| about_number(t)).collect()),
            ("population_start".to_string(), config.villages.iter().map(|v| v.population.to_string()).collect()),
        ];
        write_places_csv(&out.join("places.csv"), &names, &about, &baseline, scenario.as_deref()).map_err(io)?;
        written.push("places.csv");
    }
    println!("\nWrote {} to {}/", written.join(", "), args.out);
    Ok(())
}
