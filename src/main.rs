mod study;
mod terminal;
use axum::{Extension, http::header, response::IntoResponse};
use embodiment::{Apparatus, Kind};
mod body;
mod embodiment;
mod game;
mod mind;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, Sse, sse::Event},
    routing::get,
};
use game::*;
use mind::*;
use rusqlite::Connection;
use serde_json::{Value, json};
use std::{
    collections::HashMap,
    env,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tokio_stream::{StreamExt, wrappers::IntervalStream};
use tower_http::services::ServeDir;
struct Lab {
    db: Connection,
    configured: Kind,
    public: bool,
    tasks: HashMap<i64, tokio::task::AbortHandle>,
    devices: HashMap<i64, Apparatus>,
    live: HashMap<i64, (Game, Instant)>,
    def: Definition,
    endpoint: Option<Arc<Endpoint>>,
}
type Shared = Arc<Mutex<Lab>>;
type Answer = Result<Json<Value>, StatusCode>;
fn save(db: &Connection, g: &Game) {
    db.execute(
        "INSERT OR REPLACE INTO sessions VALUES (?1,?2)",
        (g.id, serde_json::to_string(g).unwrap()),
    )
    .expect("save record");
}
#[derive(Clone)]
struct Visitor(Option<String>);
impl Lab {
    fn owns(&self, v: &Visitor, id: i64) -> bool {
        let owner = self
            .db
            .query_row("select token from owners where id=?", [id], |r| {
                r.get::<_, String>(0)
            })
            .ok();
        owner == v.0 && self.public == owner.is_some()
    }
    fn start(
        &mut self,
        visitor: &Visitor,
        device: Apparatus,
        persona: &str,
        duration: u64,
        model: bool,
        mirror: bool,
    ) -> i64 {
        let transaction = self.db.transaction().unwrap();
        transaction
            .execute("insert into sessions(data) values('{}')", [])
            .unwrap();
        let id = transaction.last_insert_rowid();
        if let Some(token) = &visitor.0 {
            transaction
                .execute("insert into owners values(?,?)", (id, token))
                .unwrap();
        }
        let mut g = Game::start(id, persona.into(), duration, model, mirror);
        g.authority = device.kind;
        g.capabilities = device.caps.clone();
        g.metadata = json!({
            "terminal":env::args().len()>1,
            "registry":device.caps.registry(device.kind),
            "version":env!("CARGO_PKG_VERSION"),
            "definition":self.def.revision,
            "provider":if model{"compatible"}else{"demo"},
            "model":if model{self.endpoint.as_ref().map(|m|&m.model)}else{None},
            "temperature":if model{"provider default"}else{"deterministic"},
            "timing":"active only",
            "sdk":if g.authority.external()||mirror{Some("0.1.113rc15")}else{None}
        });
        g.log(
            "Apparatus",
            &format!(
                "{} connected · {} operations",
                g.authority.label(),
                g.capabilities.actions.len()
            ),
        );
        save(&transaction, &g);
        transaction.commit().unwrap();
        self.devices.insert(id, device);
        self.live.insert(id, (g, Instant::now()));
        id
    }

    fn sync(&mut self) {
        let now = Instant::now();
        self.live.retain(|_, (g, t)| {
            let n = now.duration_since(*t).as_millis() as u64;
            *t += Duration::from_millis(n);
            let prev = g.elapsed;
            g.tick(n, &self.def);
            let active = matches!(g.phase, Phase::Active | Phase::Thinking | Phase::Paused);
            if !active || prev / 5000 != g.elapsed / 5000 {
                save(&self.db, g)
            }
            if !active {
                self.devices.remove(&g.id);
                self.tasks.remove(&g.id);
            }
            active
        });
    }
    fn read(&self, id: i64) -> Option<Game> {
        self.live.get(&id).map(|x| x.0.clone()).or_else(|| {
            self.db
                .query_row("select data from sessions where id=?", [id], |r| {
                    r.get::<_, String>(0)
                })
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok())
        })
    }
    fn update(&mut self, g: Game) {
        save(&self.db, &g);
        self.live.insert(g.id, (g, Instant::now()));
    }
}
async fn info(State(s): State<Shared>) -> Json<Value> {
    let l = s.lock().unwrap();
    Json(json!({
        "duration":l.def.duration,
        "personas":l.def.personas,
        "model":l.endpoint.as_ref().map(|m|&m.model),
        "mirror":!l.public && mirror_enabled(),"configured":l.configured,"public":l.public,
        "capabilities":if l.configured==Kind::Browser{Some(body::SyntheticScene::capabilities(&body::Body::default()).to_owned())}else{None}
    }))
}
fn mirror_enabled() -> bool {
    env::var("MIRROR").as_deref() == Ok("yes")
        || env::var("PRESENTATION_MIRROR").as_deref() == Ok("autonomous-sdk-simulator")
}
async fn create(
    State(s): State<Shared>,
    Extension(visitor): Extension<Visitor>,
    Json(v): Json<Value>,
) -> Answer {
    if v.get("authority").is_some() && v.get("embodiment").is_some() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let configured = s.lock().unwrap().configured;
    let kind = match v.get("authority").or_else(|| v.get("embodiment")) {
        Some(k) => serde_json::from_value(k.clone()).map_err(|_| StatusCode::BAD_REQUEST)?,
        None => configured,
    };
    if kind == Kind::AutonomousPhysical || kind != Kind::Browser && kind != configured {
        return Err(StatusCode::FORBIDDEN);
    }
    let device = Apparatus::connect(kind)
        .await
        .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
    let mut l = s.lock().unwrap();
    if (kind.external() || v["mirror"] == true)
        && l.live.values().any(|(g, _)| {
            g.ending.is_empty()
                && !g.disconnected
                && (g.authority == kind && kind.external() || g.mirror || g.authority.external())
        })
    {
        return Err(StatusCode::CONFLICT);
    }

    let persona = v["persona"].as_str().unwrap_or("The Research Subject");
    let duration = v["duration"].as_u64().unwrap_or(l.def.duration);
    let mirror = v["mirror"] == true;
    let model = v["model"] == true;
    if duration > 86400
        || !l.def.personas.contains_key(persona)
        || model && l.endpoint.is_none()
        || mirror && (l.public || kind != Kind::Browser || !mirror_enabled())
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let id = l.start(&visitor, device, persona, duration, model, mirror);
    Ok(Json(json!(id)))
}
async fn archive(State(s): State<Shared>, Extension(visitor): Extension<Visitor>) -> Json<Value> {
    let l = s.lock().unwrap();
    let mut q =
        l.db.prepare("select data from sessions order by id desc")
            .unwrap();
    let rows = q
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .flatten()
        .filter_map(|s| serde_json::from_str::<Game>(&s).ok())
        .filter(|g| l.owns(&visitor, g.id))
        .map(|saved| {
            let g = l.live.get(&saved.id).map(|x| &x.0).unwrap_or(&saved);
            json!({
                "id":g.id, "date":g.events[0].wall, "persona":g.persona,
                "elapsed":g.elapsed, "turns":g.turns, "ending":g.ending,
                "authority":g.authority,"mirror":g.mirror, "phase":g.phase
            })
        })
        .collect::<Vec<_>>();
    Json(json!(rows))
}
async fn read(
    State(s): State<Shared>,
    Extension(visitor): Extension<Visitor>,
    Path(id): Path<i64>,
) -> Answer {
    if !s.lock().unwrap().owns(&visitor, id) {
        return Err(StatusCode::NOT_FOUND);
    }
    s.lock()
        .unwrap()
        .read(id)
        .map(|g| Json(json!(g)))
        .ok_or(StatusCode::NOT_FOUND)
}
async fn events(
    State(s): State<Shared>,
    Extension(visitor): Extension<Visitor>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    if !s.lock().unwrap().owns(&visitor, id) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let mut last = 0;
    Sse::new(
        IntervalStream::new(tokio::time::interval(Duration::from_millis(400))).map(move |_| {
            let l = s.lock().unwrap();
            let data = if let Some((g, _)) = l.live.get(&id) {
                if last == g.events.len() {
                    json!({"elapsed":g.elapsed})
                } else {
                    last = g.events.len();
                    json!(g)
                }
            } else {
                json!(l.read(id))
            };
            Ok::<_, std::convert::Infallible>(Event::default().data(data.to_string()))
        }),
    )
    .into_response()
}
async fn mirror(a: body::Action) -> String {
    let arg = serde_json::to_value(a).unwrap();
    let mut cmd = tokio::process::Command::new("bridge/autonomous/.venv/bin/python");
    cmd.args(["bridge/autonomous/bridge.py", arg.as_str().unwrap()])
        .kill_on_drop(true)
        .env_remove("MIND_KEY");
    if let Ok(Ok(out)) = tokio::time::timeout(Duration::from_secs(7), cmd.output()).await
        && out.status.success()
    {
        return String::from_utf8_lossy(&out.stdout).trim().to_owned();
    }
    "Simulator unavailable or request refused".into()
}
async fn command(
    State(s): State<Shared>,
    Extension(visitor): Extension<Visitor>,
    Path(id): Path<i64>,
    Json(v): Json<Value>,
) -> Answer {
    if !s.lock().unwrap().owns(&visitor, id) {
        return Err(StatusCode::NOT_FOUND);
    }
    if v["control"] == "reconnect" {
        let (kind, seq) = {
            let l = s.lock().unwrap();
            let g = l.read(id).ok_or(StatusCode::NOT_FOUND)?;
            if l.public
                || g.metadata["terminal"] == true
                || g.authority != l.configured
                || g.authority == Kind::AutonomousPhysical
                || !g.disconnected
                || g.phase != Phase::Paused
            {
                return Err(StatusCode::CONFLICT);
            }
            (g.authority, g.events.len())
        };
        let device = Apparatus::connect(kind)
            .await
            .map_err(|_| StatusCode::SERVICE_UNAVAILABLE)?;
        let mut l = s.lock().unwrap();
        let mut g = l.read(id).ok_or(StatusCode::NOT_FOUND)?;
        if kind.external()
            && l.live.values().any(|(other, _)| {
                other.id != id
                    && !other.disconnected
                    && other.ending.is_empty()
                    && (other.authority.external() || other.mirror)
            })
        {
            return Err(StatusCode::CONFLICT);
        }
        if g.events.len() != seq || g.phase != Phase::Paused {
            return Err(StatusCode::CONFLICT);
        }
        g.disconnected = false;
        g.capabilities = device.caps.clone();
        g.metadata["registry"] = device.caps.registry(kind);
        g.log("Apparatus", "Reconnected · no requests repeated");
        l.devices.insert(id, device);
        l.update(g);
        return Ok(Json(json!(true)));
    }
    submit(s, id, v, false).await
}
async fn submit(s: Shared, id: i64, v: Value, terminal: bool) -> Answer {
    let msg = v["text"].as_str().unwrap_or("").trim().to_owned();
    let (g, voice, provider, device) = {
        let mut l = s.lock().unwrap();
        l.sync();
        let mut g = l.read(id).ok_or(StatusCode::NOT_FOUND)?;
        if (g.authority == Kind::AutonomousPhysical
            || g.metadata["terminal"] == true && g.ending.is_empty())
            && !terminal
        {
            return Err(StatusCode::FORBIDDEN);
        }
        if let Some(c) = v["control"].as_str() {
            if c == "disconnect" && terminal && g.ending.is_empty() {
                if let Some(t) = l.tasks.remove(&id) {
                    t.abort()
                }
                g.control("pause");
                g.disconnected = true;
                g.log(
                    "Apparatus",
                    "Disconnected by operator. No device stop confirmed.",
                );
                l.devices.remove(&id);
                l.update(g);
                return Ok(Json(json!(true)));
            }
            if c == "delete" && !g.ending.is_empty() {
                l.live.remove(&id);
                l.devices.remove(&id);
                l.tasks.remove(&id);
                l.db.execute("delete from sessions where id=?", [id])
                    .unwrap();
                l.db.execute("delete from owners where id=?", [id]).unwrap();
                return Ok(Json(json!(true)));
            }
            if !g.control(c) {
                return Err(StatusCode::CONFLICT);
            }
            if let Some(t) = l.tasks.remove(&id) {
                t.abort()
            }
            l.update(g);
            return Ok(Json(json!(true)));
        }
        if g.phase != Phase::Active || msg.is_empty() || msg.len() > 2000 {
            return Err(StatusCode::CONFLICT);
        }
        if (g.authority != Kind::Browser || g.mirror || v.get("turn").is_some())
            && v["turn"] != g.turns + 1
        {
            return Err(StatusCode::CONFLICT);
        }
        let device = l.devices.get(&id).cloned().ok_or(StatusCode::CONFLICT)?;
        g.begin(&msg);
        let voice = l.def.personas.get(&g.persona).cloned().unwrap_or_default();
        l.update(g.clone());
        (g, voice, l.endpoint.clone(), device)
    };
    let mut locked = s.lock().unwrap();
    if !locked
        .live
        .get(&id)
        .is_some_and(|(x, _)| x.phase == Phase::Thinking && x.turns == g.turns)
    {
        return Err(StatusCode::CONFLICT);
    }
    let state = s.clone();
    let task = tokio::spawn(async move {
        let s = state;
        let start = Instant::now();
        let mut p = None;
        if g.model
            && let Some(m) = &provider
        {
            p = m.propose(&g, &msg, &voice).await
        }
        let fallback = g.model && p.is_none();
        let mut p = match p {
            Some(p) => p,
            None => Demo.propose(&g, &msg, &voice).await.unwrap(),
        };
        let latency = start.elapsed().as_millis() as u64;
        let current = || {
            s.lock()
                .unwrap()
                .live
                .get(&id)
                .is_some_and(|(x, _)| x.phase == Phase::Thinking && x.turns == g.turns)
        };
        if !current() {
            return;
        }
        let mut next = g.clone();
        next.latency = latency;
        next.log("Timing", &format!("Inference ms {latency}"));
        if fallback {
            next.log(
                "Record",
                "Provider unavailable or invalid response · demonstration used",
            )
        }
        if let Some(a) = p.action.take() {
            let req = next.request(
                a,
                if g.model && !fallback {
                    "model"
                } else {
                    "demo"
                },
            );
            {
                let mut l = s.lock().unwrap();
                if !l
                    .live
                    .get(&id)
                    .is_some_and(|(x, _)| x.phase == Phase::Thinking && x.turns == g.turns)
                {
                    return;
                }
                l.update(next.clone());
            }
            let index = next
                .outcomes
                .iter()
                .filter(|o| next.capabilities.actions.contains(&o.request.action))
                .count();
            let out = device.resolve(req, index, &mut next.body).await;
            if !current() {
                return;
            }
            let report = out.report.clone();
            let synthetic = next.authority == Kind::Browser && out.report.verified().is_some();
            next.apply(out);
            if !synthetic {
                p.dialogue = reaction(&report);
                p.intent = Intent::Discuss;
                if g.model
                    && !fallback
                    && let Some(m) = &provider
                {
                    {
                        let mut l = s.lock().unwrap();
                        if !l
                            .live
                            .get(&id)
                            .is_some_and(|(x, _)| x.phase == Phase::Thinking && x.turns == g.turns)
                        {
                            return;
                        }
                        l.update(next.clone());
                    }
                    let t = Instant::now();
                    if let Some(line) = m.interpret(&next, &voice, &report).await {
                        p.dialogue = line
                    } else {
                        next.log(
                            "Record",
                            "Result interpretation unavailable · recorded response used",
                        )
                    }
                    let ms = t.elapsed().as_millis() as u64;
                    next.log("Timing", &format!("Inference ms {ms}"));
                    next.latency += ms;
                }
            }
            if synthetic && a == body::Action::Nod {
                next.act(body::Action::Rest)
            }
        }
        if !current() {
            return;
        }
        next.respond(p, &s.lock().unwrap().def);
        if g.mirror && !mirror_enabled() {
            next.log("SDK", "Mirror disabled on this server");
        } else if g.mirror {
            let actions = next.events[g.events.len()..]
                .iter()
                .filter_map(|e| e.action)
                .collect::<Vec<_>>();
            // The SDK nod already includes the return stroke.
            for (index, &a) in actions.iter().enumerate() {
                if index > 0 && actions[index - 1] == body::Action::Nod && a == body::Action::Rest {
                    continue;
                }
                if !current() {
                    return;
                }
                next.log("SDK", &mirror(a).await);
            }
        }
        let mut l = s.lock().unwrap();
        if l.live
            .get(&id)
            .is_some_and(|(x, _)| x.phase == Phase::Thinking && x.turns == g.turns)
        {
            l.update(next)
        }
    });
    locked.tasks.insert(id, task.abort_handle());
    Ok(Json(json!(true)))
}
async fn page(Extension(base): Extension<String>) -> Html<String> {
    Html(
        include_str!("../templates/index.html")
            .replace("href=\"/", &format!("href=\"{base}/"))
            .replace("src=\"/", &format!("src=\"{base}/"))
            .replace(
                "<html lang=\"en\">",
                &format!("<html lang=\"en\"><meta name=base content=\"{base}\">"),
            ),
    )
}
#[tokio::main]
async fn main() {
    let db = Connection::open(env::var("DATABASE").unwrap_or("research.sqlite".into())).unwrap();
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS sessions(id INTEGER PRIMARY KEY AUTOINCREMENT,data TEXT NOT NULL);CREATE TABLE IF NOT EXISTS owners(id INTEGER PRIMARY KEY,token TEXT NOT NULL);",
    )
    .unwrap();
    if env::args().any(|x| x == "--migrate") {
        return;
    }
    let def: Definition = serde_json::from_slice(
        &std::fs::read(env::var("EXPERIMENT").unwrap_or("experiments/001.json".into())).unwrap(),
    )
    .unwrap();
    assert!(
        def.duration <= 86400
            && def.personas.contains_key("The Research Subject")
            && def.endings.iter().any(|e| e.requires == ["timeout"])
            && def.endings.iter().all(|e| !e.requires.is_empty()),
        "Invalid experiment definition"
    );
    let addr = env::var("BIND").unwrap_or("127.0.0.1:3210".into());
    let cli = env::args().len() > 1;
    let profile = env::var("PROFILE_MODE").unwrap_or("local-research".into());
    assert!(
        matches!(profile.as_str(), "public" | "local-research"),
        "Invalid PROFILE_MODE"
    );
    let public = profile == "public"
        || (!cli
            && !addr
                .parse::<std::net::SocketAddr>()
                .is_ok_and(|a| a.ip().is_loopback()));
    let selected = terminal::option("--embodiment")
        .or_else(|| env::var("EMBODIMENT").ok())
        .unwrap_or("browser".into());
    let configured = Kind::parse(&selected).expect("Invalid EMBODIMENT");
    assert!(
        !public || configured == Kind::Browser && !mirror_enabled(),
        "Public profile permits only browser experiments"
    );
    assert!(
        cli || configured != Kind::AutonomousPhysical,
        "Use the trusted terminal to select physical hardware"
    );
    assert!(
        matches!(
            env::var("PRESENTATION_MIRROR").as_deref(),
            Err(_) | Ok("none" | "autonomous-sdk-simulator")
        ),
        "Unknown presentation mirror"
    );
    let mut l = Lab {
        public,
        configured,
        tasks: HashMap::new(),
        devices: HashMap::new(),
        db,
        live: HashMap::new(),
        def,
        endpoint: Endpoint::configured().map(Arc::new),
    };
    if cli {
        if let Err(e) = terminal::run(l).await {
            eprintln!("{e}");
            std::process::exit(1)
        }
        return;
    }
    let ids =
        l.db.prepare("select id from sessions where json_extract(data,'$.ending')=''")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .flatten()
            .collect::<Vec<i64>>();
    for id in ids {
        if let Some(mut g) = l.read(id) {
            if !l.owns(
                &Visitor(if public {
                    l.db.query_row("select token from owners where id=?", [id], |r| r.get(0))
                        .ok()
                } else {
                    None
                }),
                id,
            ) || g.authority == Kind::AutonomousPhysical
                || g.metadata["terminal"] == true
            {
                continue;
            }
            g.control("pause");
            if g.authority == Kind::Browser {
                l.devices
                    .insert(id, Apparatus::connect(Kind::Browser).await.unwrap());
            } else {
                g.disconnected = true;
            }
            l.update(g)
        }
    }
    let state = Arc::new(Mutex::new(l));
    let tick = state.clone();
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_millis(100)).await;
            tick.lock().unwrap().sync()
        }
    });
    let base = env::var("BASE_PATH")
        .unwrap_or_default()
        .trim_end_matches('/')
        .to_string();
    assert!(
        base.is_empty()
            || base.starts_with('/')
                && base[1..].split('/').all(|s| !s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-_".contains(&b))),
        "Invalid BASE_PATH"
    );
    let app = Router::new()
        .route("/api", get(info).post(create))
        .route("/api/archive", get(archive))
        .route("/api/{id}", get(read).post(command))
        .route("/api/{id}/events", get(events))
        .nest_service("/assets", ServeDir::new("assets"))
        .fallback(get(page))
        .layer(Extension(base.clone()))
        .layer(axum::middleware::from_fn_with_state(
            (public, base.clone()),
            privacy,
        ))
        .with_state(state);
    let app = if base.is_empty() {
        app
    } else {
        let to = format!("{base}/");
        Router::new()
            .route(
                &base,
                get(move || async move { axum::response::Redirect::permanent(&to) }),
            )
            .route(
                &format!("{base}/"),
                get(page).layer(Extension(base.clone())),
            )
            .nest(&base, app)
    };
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("Enlightenment   http://{addr}{base}/");
    axum::serve(listener, app).await.unwrap()
}

#[cfg(test)]
mod tests;

async fn privacy(
    State((public, base)): State<(bool, String)>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    use std::io::Read;
    let mut cookie = None;
    let visitor = if public {
        let token = req
            .headers()
            .get(header::COOKIE)
            .and_then(|h| h.to_str().ok())
            .and_then(|s| {
                s.split(';')
                    .find_map(|t| t.trim().strip_prefix("enlightenment="))
            })
            .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
            .map(str::to_owned)
            .unwrap_or_else(|| {
                let mut bytes = [0; 32];
                std::fs::File::open("/dev/urandom")
                    .unwrap()
                    .read_exact(&mut bytes)
                    .unwrap();
                let token: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
                cookie = Some(format!(
                    "enlightenment={token}; HttpOnly; SameSite=Strict; Path={base}/; Secure"
                ));
                token
            });
        let digest = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, token.as_bytes());
        Some(digest.as_ref().iter().map(|b| format!("{b:02x}")).collect())
    } else {
        let host = req
            .headers()
            .get(header::HOST)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("");
        if !(host.starts_with("127.0.0.1:")
            || host.starts_with("localhost:")
            || host.starts_with("[::1]:"))
            || req
                .headers()
                .get(header::ORIGIN)
                .is_some_and(|v| v != format!("http://{host}").as_str())
        {
            return StatusCode::FORBIDDEN.into_response();
        }
        None
    };
    req.extensions_mut().insert(Visitor(visitor));
    let mut res = next.run(req).await;
    if let Some(c) = cookie {
        res.headers_mut()
            .insert(header::SET_COOKIE, c.parse().unwrap());
    }
    res.headers_mut()
        .insert(header::CACHE_CONTROL, "private, no-store".parse().unwrap());
    res
}
