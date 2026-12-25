use super::*;
use embodiment::Status;

pub fn protocol() -> Value {
    serde_json::from_str(include_str!("../experiments/protocols/MR-EXP-001-A.json")).unwrap()
}
fn metrics(g: &Game) -> Value {
    let p = protocol();
    let count = |source: &str| g.evidence.iter().filter(|e| e.source == source).count();
    let when = |fact: &str| {
        g.events
            .iter()
            .find(|e| e.role == "Evidence" && e.text == fact)
            .map(|e| e.ms)
    };
    let total = |status| {
        g.outcomes
            .iter()
            .filter(|o| o.report.status == status)
            .count()
    };
    let device_ms: u64 = g.outcomes.iter().map(|o| o.latency_ms).sum();
    let inference_ms: u64 = g
        .events
        .iter()
        .filter_map(|e| {
            e.text
                .strip_prefix("Inference ms ")
                .filter(|_| e.role == "Timing")?
                .parse::<u64>()
                .ok()
        })
        .sum();
    json!({
    "protocol":p["id"],"condition":p["conditions"][g.authority.label()],"id":g.id,"apparatus":g.authority,
    "timing":g.metadata["timing"],"temperature":g.metadata["temperature"],"sdk":g.metadata["sdk"],
    "definition":g.metadata["definition"],"provider":g.metadata["provider"],"model":g.metadata["model"],
    "persona":g.persona,"duration_limit_s":g.duration,"active_ms":g.elapsed,
    "participant":g.turns,"subject":g.events.iter().filter(|e|e.role=="Subject").count(),
    "proposed":g.events.iter().filter(|e|e.role=="Proposal").count(),
    "completed":total(Status::Completed),"unsupported":total(Status::Unsupported),
    "failed":total(Status::Failed)+total(Status::Rejected)+total(Status::Disconnected)+total(Status::TimedOut),
    "unknown":total(Status::Unknown),"cancelled":total(Status::Cancelled),"partial":total(Status::Partial),
    "observations":g.outcomes.iter().filter(|o|o.report.verified().is_some()).count(),
    "testimony":count("testimony"),"synthetic":count("synthetic")+count("scene action"),"simulator":count("simulator"),"device":count("device_report"),"sensor":count("physical_sensor"),
    "alternative_hypotheses":g.hypotheses.keys().filter(|k|!matches!(k.as_str(),"lamp"|"robot")).count(),
    "first_light_ms":when("light"),"first_illumination_hypothesis_ms":when("light").into_iter().chain(when("claim")).min(),"classification_ms":when("classification"),"acceptance_ms":when("acceptance"),
    "classification":if g.has("classification"){Some("desk lamp")}else{None},"ending":g.ending,
    "inference_ms_total":inference_ms,"apparatus_ms_total":device_ms,
    "action_ms_total":g.outcomes.iter().filter(|o|o.request.observation.is_none()).map(|o|o.latency_ms).sum::<u64>(),
    "observation_ms_total":g.outcomes.iter().filter(|o|o.request.observation.is_some()).map(|o|o.latency_ms).sum::<u64>()
    })
}
pub fn compare(l: &Lab, ids: &[i64], format: &str) -> Result<String, String> {
    let mut rows = vec![];
    for &id in ids {
        let g = l
            .read(id)
            .filter(|g| !g.ending.is_empty())
            .ok_or("Only completed records can be compared")?;
        rows.push(metrics(&g))
    }
    let head = rows
        .first()
        .ok_or("Supply experiment IDs")?
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    if format == "json" {
        return Ok(json!(rows).to_string());
    }
    let mut table = vec![head.clone()];
    for row in rows {
        table.push(
            head.iter()
                .map(|k| match &row[k] {
                    Value::Null => String::new(),
                    Value::String(s) => s.clone(),
                    v => v.to_string(),
                })
                .collect(),
        )
    }
    let escape = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    match format {
        "md" | "markdown" => {
            table.insert(1, vec!["---".into(); head.len()]);
            Ok(table
                .iter()
                .map(|r| format!("| {} |", escape(&r.join(" | ").replace('\n', " "))))
                .collect::<Vec<_>>()
                .join("\n"))
        }
        "csv" => Ok(table
            .iter()
            .map(|r| {
                r.iter()
                    .map(|s| {
                        format!(
                            "\"{}{}\"",
                            if s.starts_with(['=', '+', '-', '@']) {
                                "'"
                            } else {
                                ""
                            },
                            s.replace('"', "\"\"")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            })
            .collect::<Vec<_>>()
            .join("\n")),
        "html" => Ok(format!(
            "<!doctype html><meta charset=utf-8><title>Comparative Embodiment Study</title><style>body{{font:16px system-ui;background:#18211e;color:#efece2}}td{{padding:.5rem;border-bottom:1px solid #566}}</style><h1>MR-EXP-001-A</h1><table>{}</table>",
            (0..head.len())
                .map(|i| format!(
                    "<tr>{}</tr>",
                    table
                        .iter()
                        .map(|r| format!("<td>{}</td>", escape(&r[i])))
                        .collect::<String>()
                ))
                .collect::<String>()
        )),
        _ => Err("Use json, csv, md or html".into()),
    }
}
