mod body;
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
impl Lab {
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
        "mirror":env::var("MIRROR").as_deref()==Ok("yes"),
        "capabilities":body::Embodiment::capabilities(&body::Body::default())
    }))
}
async fn create(State(s): State<Shared>, Json(v): Json<Value>) -> Answer {
    let mut l = s.lock().unwrap();

    let persona = v["persona"].as_str().unwrap_or("The Research Subject");
    let duration = v["duration"].as_u64().unwrap_or(l.def.duration);
    let mirror = v["mirror"] == true;
    let model = v["model"] == true;
    if duration > 86400
        || !l.def.personas.contains_key(persona)
        || model && l.endpoint.is_none()
        || mirror && env::var("MIRROR").as_deref() != Ok("yes")
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let transaction = l.db.transaction().unwrap();
    transaction
        .execute("insert into sessions(data) values('{}')", [])
        .unwrap();
    let id = transaction.last_insert_rowid();
    let g = Game::start(id, persona.into(), duration, model, mirror);
    save(&transaction, &g);
    transaction.commit().unwrap();
    l.live.insert(id, (g, Instant::now()));
    Ok(Json(json!(id)))
}
async fn archive(State(s): State<Shared>) -> Json<Value> {
    let l = s.lock().unwrap();
    let mut q =
        l.db.prepare("select data from sessions order by id desc")
            .unwrap();
    let rows = q
        .query_map([], |r| r.get::<_, String>(0))
        .unwrap()
        .flatten()
        .filter_map(|s| serde_json::from_str::<Game>(&s).ok())
        .map(|saved| {
            let g = l.live.get(&saved.id).map(|x| &x.0).unwrap_or(&saved);
            json!({
                "id":g.id, "date":g.events[0].wall, "persona":g.persona,
                "elapsed":g.elapsed, "turns":g.turns, "ending":g.ending,
                "mirror":g.mirror, "phase":g.phase
            })
        })
        .collect::<Vec<_>>();
    Json(json!(rows))
}
async fn read(State(s): State<Shared>, Path(id): Path<i64>) -> Answer {
    s.lock()
        .unwrap()
        .read(id)
        .map(|g| Json(json!(g)))
        .ok_or(StatusCode::NOT_FOUND)
}
async fn events(State(s): State<Shared>, Path(id): Path<i64>) -> impl axum::response::IntoResponse {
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
async fn command(State(s): State<Shared>, Path(id): Path<i64>, Json(v): Json<Value>) -> Answer {
    let msg = v["text"].as_str().unwrap_or("").trim().to_owned();
    let (g, voice, provider) = {
        let mut l = s.lock().unwrap();
        l.sync();
        let mut g = l.read(id).ok_or(StatusCode::NOT_FOUND)?;
        if let Some(c) = v["control"].as_str() {
            if c == "delete" && !g.ending.is_empty() {
                l.db.execute("delete from sessions where id=?", [id])
                    .unwrap();
                return Ok(Json(json!(true)));
            }
            if !g.control(c) {
                return Err(StatusCode::CONFLICT);
            }
            l.update(g);
            return Ok(Json(json!(true)));
        }
        if g.phase != Phase::Active || msg.is_empty() || msg.len() > 2000 {
            return Err(StatusCode::CONFLICT);
        }
        g.begin(&msg);
        let voice = l.def.personas.get(&g.persona).cloned().unwrap_or_default();
        l.update(g.clone());
        (g, voice, l.endpoint.clone())
    };
    tokio::spawn(async move {
        let start = Instant::now();
        let mut p = None;
        if g.model
            && let Some(m) = provider
        {
            p = m.propose(&g, &msg, &voice).await
        }
        let fallback = g.model && p.is_none();
        let p = match p {
            Some(p) => p,
            None => Demo.propose(&g, &msg, &voice).await.unwrap(),
        };
        let latency = start.elapsed().as_millis() as u64;
        let current = || {
            s.lock().unwrap().live.get(&id).is_some_and(|(x, _)| {
                x.phase == Phase::Thinking && x.events.len() == g.events.len()
            })
        };
        if !current() {
            return;
        }
        let mut next = g.clone();
        next.latency = latency;
        if fallback {
            next.log(
                "Record",
                "Provider unavailable or invalid response · demonstration used",
            )
        }
        next.respond(p, &s.lock().unwrap().def);
        if g.mirror && env::var("MIRROR").as_deref() != Ok("yes") {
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
            .is_some_and(|(x, _)| x.phase == Phase::Thinking && x.events.len() == g.events.len())
        {
            l.update(next)
        }
    });
    Ok(Json(json!(true)))
}
async fn page() -> Html<&'static str> {
    Html(include_str!("../templates/index.html"))
}
#[tokio::main]
async fn main() {
    let db = Connection::open(env::var("DATABASE").unwrap_or("research.sqlite".into())).unwrap();
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS sessions(id INTEGER PRIMARY KEY AUTOINCREMENT,data TEXT NOT NULL);",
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
    let mut l = Lab {
        db,
        live: HashMap::new(),
        def,
        endpoint: Endpoint::configured().map(Arc::new),
    };
    let ids =
        l.db.prepare("select id from sessions where json_extract(data,'$.ending')=''")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .flatten()
            .collect::<Vec<i64>>();
    for id in ids {
        if let Some(mut g) = l.read(id) {
            g.control("pause");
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
    let app = Router::new()
        .route("/api", get(info).post(create))
        .route("/api/archive", get(archive))
        .route("/api/{id}", get(read).post(command))
        .route("/api/{id}/events", get(events))
        .nest_service("/assets", ServeDir::new("assets"))
        .fallback(get(page))
        .with_state(state);
    let addr = env::var("BIND").unwrap_or("127.0.0.1:3210".into());
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    println!("Enlightenment   http://{addr}");
    axum::serve(listener, app).await.unwrap()
}

#[cfg(test)]
mod tests;
