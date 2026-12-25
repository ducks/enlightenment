use super::*;
use std::io::{BufRead, IsTerminal, Write};
pub fn option(name: &str) -> Option<String> {
    let mut a = env::args();
    a.find(|arg| arg == name)?;
    a.next()
}
fn print_json(v: &impl serde::Serialize) {
    println!("{}", serde_json::to_string_pretty(v).unwrap())
}
fn physical_lock() -> Result<std::fs::File, String> {
    if option("--embodiment").as_deref() != Some("autonomous-physical")
        || env::var("AUTONOMOUS_HARDWARE_ENABLED").as_deref() != Ok("true")
        || env::var("AUTONOMOUS_TARGET").unwrap_or_default().is_empty()
        || !std::io::stdin().is_terminal()
    {
        return Err("Physical use requires an interactive terminal, --embodiment autonomous-physical, explicit enablement and target".into());
    }
    let path = std::path::PathBuf::from(env::var("HOME").map_err(|_| "HOME missing")?)
        .join(".enlightenment-operator.lock");
    let file = std::fs::File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .map_err(|_| "Operator lock unavailable")?;
    file.try_lock()
        .map_err(|_| "Another physical session owns this workstation")?;
    Ok(file)
}

pub async fn run(mut lab: Lab) -> Result<(), String> {
    let kind = lab.configured;
    let args = env::args().collect::<Vec<_>>();
    match args[1].as_str() {
        "doctor" => {
            println!(
                "Database ready · {} · {} · SDK installed {}",
                lab.def.revision,
                kind.label(),
                std::path::Path::new("bridge/autonomous/.venv/bin/python").exists()
            );
            return Ok(());
        }
        "embodiments" => {
            println!(
                "browser\nmock\nautonomous-sdk-simulator\nautonomous-native-simulator\nautonomous-physical (operator terminal only)"
            );
            return Ok(());
        }
        "compare" => {
            let ids = args
                .iter()
                .skip(2)
                .take_while(|a| !a.starts_with("--"))
                .map(|s| s.parse::<i64>().map_err(|_| "Invalid record"))
                .collect::<Result<Vec<_>, _>>()?;
            println!(
                "{}",
                study::compare(&lab, &ids, &option("--format").unwrap_or("json".into()))?
            );
            return Ok(());
        }
        "export" | "replay" => {
            let g = lab
                .read(
                    args.get(2)
                        .and_then(|n| n.parse().ok())
                        .ok_or("Supply an id")?,
                )
                .ok_or("Unknown record")?;
            if args[1] == "export" {
                print_json(&g)
            } else {
                println!("RECORDED · {}", g.authority.label());
                for e in g.events {
                    println!("{} {} {}", e.ms, e.role, safe(&e.text))
                }
            }
            return Ok(());
        }
        "run" | "capabilities" => {}
        _ => {
            return Err(
                "Use doctor, embodiments, capabilities, run, replay, export or compare".into(),
            );
        }
    }
    if lab.public {
        return Err("Use local-research for terminal sessions".into());
    }
    let physical = kind == Kind::AutonomousPhysical;
    let script = args.iter().any(|s| s == "--script");
    if script && physical {
        return Err("Physical sessions cannot run scripts".into());
    }
    // Reject ambiguous or misspelled selectors before opening a bridge.
    let mut flags = args.iter().skip(2);
    let mut seen_flags = std::collections::HashSet::new();
    while let Some(flag) = flags.next() {
        if !seen_flags.insert(flag) {
            return Err("Duplicate option".into());
        }
        match flag.as_str() {
            "--embodiment" => {
                flags.next().ok_or("Missing embodiment")?;
            }
            "--resume" if args[1] == "run" => {
                flags.next().ok_or("Missing record number")?;
            }
            "--target" if physical => {
                let expected = flags.next().ok_or("Missing target")?;
                if env::var("AUTONOMOUS_TARGET").as_ref() != Ok(expected) {
                    return Err("Target must match the configured device".into());
                }
            }
            "--script" if args[1] == "run" => {}
            _ => return Err("Invalid experiment option".into()),
        }
    }
    let _lock = if physical {
        Some(physical_lock()?)
    } else {
        None
    };
    let previous = if let Some(value) = option("--resume") {
        let id = value.parse().map_err(|_| "Invalid id")?;
        Some(
            lab.read(id)
                .filter(|g| {
                    g.metadata["terminal"] == true
                        && g.authority == kind
                        && g.ending.is_empty()
                        && lab.owns(&Visitor(None), id)
                })
                .ok_or("Session unavailable or mismatched apparatus")?,
        )
    } else {
        None
    };
    let device = Apparatus::connect(kind).await?;
    let caps = device.caps.clone();
    if args[1] == "capabilities" {
        print_json(&caps.registry(kind));
        return Ok(());
    }
    let protocol = study::protocol();
    let persona = protocol["persona"]
        .as_str()
        .ok_or("Missing protocol persona")?;
    if script
        && (protocol["definition"] != lab.def.revision || protocol["duration"] != lab.def.duration)
    {
        return Err("Script requires the protocol definition and duration".into());
    }
    let model = lab.endpoint.is_some();
    let duration = lab.def.duration;
    let id = if let Some(mut g) = previous {
        let id = g.id;
        g.control("pause");
        g.disconnected = false;
        g.capabilities = caps.clone();
        g.metadata["registry"] = caps.registry(kind);
        g.log("Apparatus", "Explicit reconnection · no requests repeated");
        g.control("resume");
        lab.devices.insert(id, device);
        lab.update(g);
        id
    } else {
        lab.start(&Visitor(None), device, persona, duration, model, false)
    };
    let state = Arc::new(Mutex::new(lab));
    println!(
        "MOIST RESEARCH · Department of Applied Illumination\nEXP–001   LMP–001   #{}   {}   {} seconds   {}\n/pause /resume /evidence /capabilities /export /listen /disconnect /end /stop",
        id,
        kind.label(),
        duration,
        if model {
            "Configured model"
        } else {
            "Rules demonstration"
        }
    );
    if physical {
        println!(
            "Target {} · /stop cancels the application only. Device stop unavailable.",
            env::var("AUTONOMOUS_TARGET").unwrap()
        );
    }
    let (tx, mut rx) = tokio::sync::mpsc::channel(16);
    std::thread::spawn(move || {
        if script {
            for s in study::protocol()["script"].as_array().unwrap() {
                if tx.blocking_send(s.as_str().unwrap().to_owned()).is_err() {
                    break;
                }
            }
        } else {
            for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                if tx.blocking_send(line).is_err() {
                    break;
                }
            }
        }
    });
    let mut heard = None::<String>;
    let mut seen = 0;
    let mut clock = tokio::time::interval(Duration::from_millis(50));
    let interactive = std::io::stdin().is_terminal();
    loop {
        let g = {
            let mut l = state.lock().unwrap();
            l.sync();
            l.read(id).unwrap()
        };
        for e in &g.events[seen..] {
            if matches!(
                e.role.as_str(),
                "Subject" | "Observation" | "Record" | "Outcome"
            ) {
                println!("{}   {}", e.role.to_uppercase(), safe(&e.text));
                if e.role == "Subject"
                    && caps.say
                    && e.seq > seen
                    && !(seen == 0 && option("--resume").is_some())
                    && !g.disconnected
                {
                    tokio::select! {res=embodiment::speech(kind,Some(&e.text))=>if res.is_err(){eprintln!("Speech unavailable")},_=tokio::signal::ctrl_c()=>{let _=submit(state.clone(),id,json!({"control":"end"}),true).await;return Ok(())}}
                }
            }
        }
        if !g.ending.is_empty() {
            break;
        }
        if seen != g.events.len() && g.phase != Phase::Thinking {
            print!("PARTICIPANT > ");
            std::io::stdout().flush().unwrap()
        }
        seen = g.events.len();
        let line = tokio::select! {
        _=tokio::signal::ctrl_c()=>"/stop".to_string(),
        input=rx.recv(), if (interactive&&!script)||g.phase!=Phase::Thinking=>input.unwrap_or("/end".into()),
        _=clock.tick()=>continue
        };
        let pending = heard.take();
        let v = match line.trim() {
            "/send" if pending.is_some() => json!({"text":pending,"turn":g.turns+1}),
            "/disconnect" => {
                let _ = submit(state.clone(), id, json!({"control":"disconnect"}), true).await;
                println!("Record {id} disconnected. Resume explicitly with --resume {id}.");
                break;
            }
            "/pause" => json!({"control":"pause"}),
            "/resume" => json!({"control":"resume"}),
            "/stop" | "/end" => json!({"control":"end"}),
            "/evidence" => {
                print_json(&g.evidence);
                continue;
            }
            "/capabilities" => {
                print_json(&caps.registry(kind));
                continue;
            }
            "/export" => {
                print_json(&g);
                continue;
            }
            "/listen" if caps.listen && g.phase == Phase::Active => {
                println!("Listening for one finalized utterance");
                let result = tokio::select! {r=embodiment::speech(kind,None)=>r,_=tokio::signal::ctrl_c()=>{let _=submit(state.clone(),id,json!({"control":"end"}),true).await;break}};
                if let Ok(Some(t)) = result {
                    if t.trim().starts_with('/')
                        || g.events
                            .iter()
                            .rev()
                            .filter(|e| e.role == "Subject")
                            .take(3)
                            .any(|e| e.text.trim().eq_ignore_ascii_case(t.trim()))
                    {
                        eprintln!("Possible echo or control line discarded");
                        continue;
                    }
                    println!(
                        "Heard {} · /send to confirm, any other input discards it",
                        safe(&t)
                    );
                    heard = Some(t);
                    continue;
                } else {
                    eprintln!("No speech received");
                    continue;
                }
            }
            text if text.starts_with('/') => {
                eprintln!("Command unavailable");
                continue;
            }
            text => json!({"text":text,"turn":g.turns+1}),
        };
        if submit(state.clone(), id, v, true).await.is_err() {
            eprintln!("Turn unavailable. For disconnection use a new explicit run --resume {id}.")
        }
    }
    Ok(())
}

fn safe(line: &str) -> String {
    line.chars().filter(|c| !c.is_control()).collect()
}
