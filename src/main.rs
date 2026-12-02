//! `sluice run` and `sluice compare`: drive the pager over a workload on the simulator
//! and write the JSON trace the cockpit reads. Finished.
//!
//! Standard output: the trace (unless `--out`). Standard error: messages.
//! Exit codes: 0 success, 1 a sluice error (including an unbuilt stub), 2 usage.

use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

use sluice::governor::CostTable;
use sluice::pager::{Config, Pager};
use sluice::report::{Run, Trace};
use sluice::sim::{IoModel, SimBackend};
use sluice::workload::Workload;
use sluice::{AttentionShape, Geometry};

const USAGE: &str =
    "usage: sluice (run | compare) [--layers 8] [--tokens 1024] [--tokens-per-slab 16]
       [--bytes-per-token 4096] [--prompt 256] [--decode 128] [--sink 4] [--window 128]
       [--budget-kb 2560] [--depth 2] [--compute-us 300] [--recompute]
       [--costs costs/default.json] [--out FILE]

  run      one configuration (prefetch depth --depth)
  compare  reactive (depth 0) and layer-ahead (depth --depth) on the same workload";

struct Args {
    command: String,
    values: HashMap<String, String>,
    recompute: bool,
}

fn parse() -> Result<Args, String> {
    let mut it = std::env::args().skip(1);
    let command = it.next().ok_or("missing command")?;
    if command != "run" && command != "compare" {
        return Err(format!("unknown command {command:?}"));
    }
    let mut values = HashMap::new();
    let mut recompute = false;
    while let Some(flag) = it.next() {
        if flag == "--recompute" {
            recompute = true;
            continue;
        }
        let name = flag
            .strip_prefix("--")
            .ok_or(format!("unexpected {flag:?}"))?;
        let value = it.next().ok_or(format!("{flag} needs a value"))?;
        values.insert(name.to_string(), value);
    }
    Ok(Args {
        command,
        values,
        recompute,
    })
}

impl Args {
    fn num(&self, name: &str, default: usize) -> Result<usize, String> {
        self.values.get(name).map_or(Ok(default), |v| {
            v.parse()
                .map_err(|_| format!("--{name} must be a whole number"))
        })
    }
}

fn run(args: &Args) -> Result<String, String> {
    let geometry = Geometry::new(
        args.num("layers", 8)?,
        args.num("tokens", 1024)?,
        args.num("tokens-per-slab", 16)?,
        args.num("bytes-per-token", 4096)?,
    )?;
    let attention = AttentionShape {
        sink_tokens: args.num("sink", 4)?,
        window: args.num("window", 128)?,
    };
    let workload = Workload::new(
        geometry,
        attention,
        args.num("prompt", 256)?,
        args.num("decode", 128)?,
    )?;
    let costs_path = PathBuf::from(
        args.values
            .get("costs")
            .map_or("costs/default.json", String::as_str),
    );
    let costs = CostTable::load(&costs_path)?;
    let io = IoModel {
        rtt_ns: (costs.nvme_rtt_us * 1_000.0) as u64,
        bytes_per_ns: costs.nvme_gb_per_s,
        ..IoModel::default()
    };
    let depth = args.num("depth", 2)?;
    let depths = if args.command == "compare" {
        vec![0, depth]
    } else {
        vec![depth]
    };

    let mut runs = Vec::new();
    for d in depths {
        let config = Config {
            budget_bytes: args.num("budget-kb", 2560)? * 1024,
            prefetch_depth: d,
            allow_recompute: args.recompute,
            compute_ns_per_step: args.num("compute-us", 300)? as u64 * 1_000,
        };
        let backend = SimBackend::new(workload.geometry.clone(), io);
        let pager = Pager::new(backend, workload.clone(), config, costs);
        let (steps, summary, backend) = pager.run();
        backend.verify()?;
        let name = if d == 0 {
            "reactive".to_string()
        } else {
            format!("layer-ahead {d}")
        };
        runs.push(Run {
            name,
            prefetch_depth: d,
            summary,
            steps,
        });
    }
    let trace = Trace {
        source: "live",
        slab_bytes: workload.geometry.slab_bytes(),
        workload,
        runs,
    };
    serde_json::to_string(&trace).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let args = match parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("sluice: {e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    // An unwritten stub panics with "not yet implemented: <name>". Report it in one line.
    std::panic::set_hook(Box::new(|_| {}));
    let outcome = std::panic::catch_unwind(|| run(&args));
    let json = match outcome {
        Ok(Ok(json)) => json,
        Ok(Err(e)) => {
            eprintln!("sluice: {e}");
            return ExitCode::from(1);
        }
        Err(panic) => {
            let msg = panic
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_else(|| "a panic".into());
            match msg.strip_prefix("not yet implemented: ") {
                Some(stub) => eprintln!("sluice: not built yet: {stub}"),
                None => eprintln!("sluice: panic: {msg}"),
            }
            return ExitCode::from(1);
        }
    };
    match args.values.get("out") {
        Some(path) => match std::fs::write(path, json) {
            Ok(()) => {
                eprintln!("sluice: trace written to {path}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("sluice: {path}: {e}");
                ExitCode::from(1)
            }
        },
        None => {
            println!("{json}");
            ExitCode::SUCCESS
        }
    }
}
