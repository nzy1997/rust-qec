//! Export the detector catalog or score prescribed faults for the pinned RP2 d5-T task.
#[allow(dead_code)]
#[path = "support/cultivation_flow.rs"]
mod cultivation_flow;
#[path = "support/rp2_d5.rs"]
mod rp2_d5;

use rmagna::instrument::FaultSelection;
use rmagna::noise::OriginalNoiseAction;
use serde_json::json;
use std::error::Error;
use std::io::{self, BufRead, BufWriter, Write};
use std::path::Path;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 || !matches!(args[1].to_str(), Some("catalog" | "score")) {
        return Err("usage: paper_cultivation_rp2_replay RP2_D5_INPUT_DIR catalog|score".into());
    }
    let rp2_d5::PreparedRp2 {
        evaluator,
        categories,
        closure,
    } = rp2_d5::prepare(Path::new(&args[0]))?;

    if args[1] == "catalog" {
        let categories = categories
            .iter()
            .zip(&closure.signatures)
            .map(|(category, signatures)| {
                let alternatives = category
                    .channels
                    .iter()
                    .zip(signatures)
                    .map(|(channel, signature)| {
                        let OriginalNoiseAction::Pauli { factors } = &channel.action else {
                            return Err("RP2 d5-T catalog requires Pauli faults");
                        };
                        let pauli: Vec<_> = factors
                            .iter()
                            .map(|(q, basis)| (format!("{basis:?}"), q))
                            .collect();
                        Ok(json!({
                            "pauli": pauli,
                            "detectors": signature.ones().collect::<Vec<_>>(),
                        }))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok::<_, &str>(json!({"site": category.internal_site, "alternatives": alternatives}))
            })
            .collect::<Result<Vec<_>, _>>()?;
        println!("{}", json!({"categories": categories}));
        return Ok(());
    }

    let mut output = BufWriter::new(io::stdout().lock());
    for line in io::stdin().lock().lines() {
        let case: Vec<(usize, usize)> = serde_json::from_str(&line?)?;
        if case.windows(2).any(|pair| pair[0].0 >= pair[1].0) {
            return Err("prescribed faults must have distinct sites in ascending order".into());
        }
        let faults: Vec<_> = case
            .into_iter()
            .map(|(site, alternative)| FaultSelection { site, alternative })
            .collect();
        let masses = evaluator.linear_prescribed_contributions(&faults)?;
        writeln!(
            output,
            "{}",
            json!({
                "accepted": masses.accepted.coefficients().each_ref().map(ToString::to_string),
                "error": masses.error.coefficients().each_ref().map(ToString::to_string),
            })
        )?;
    }
    output.flush()?;
    Ok(())
}
