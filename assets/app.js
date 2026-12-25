const $ = (s) => document.querySelector(s),
  main = $("main"),
  base = $("meta[name=base]").content,
  path = location.pathname.slice(base.length) || "/",
  id = Number(path.split("/")[2]),
  api = "/api/" + id;
const esc = (x) =>
  String(x ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
const clock = (ms) =>
  [Math.floor(ms / 60000), Math.floor(ms / 1000) % 60]
    .map((n) => String(n).padStart(2, "0"))
    .join(":");
const lamp = $("#fixture").innerHTML,
  begin = `<a class="primary" href="${base}/experiment/new">Begin Experiment</a>`;
const apparatus = {
  browser: "Browser",
  mock: "Scripted fixture",
  "autonomous-sdk-simulator": "SDK simulator",
  "autonomous-native-simulator": "Native simulator",
  "autonomous-physical": "Physical apparatus",
};
function recordView(g, events) {
  const e = events.filter((e) => e.role === "Observation").at(-1);
  return `<div class="readout"><div class="tag">Apparatus · ${esc(apparatus[g.authority])}</div><h3>${esc(e?.text || "Awaiting observation.")}</h3><small>${g.ending ? "Recorded playback" : g.disconnected ? "Disconnected" : "Reported results only"}</small></div>`;
}
const themeButton = $("#theme");
function applyTheme(theme) {
  document.documentElement.dataset.theme = theme;
  themeButton.setAttribute("aria-pressed", theme === "dark");
  themeButton.title =
    theme === "dark" ? "Switch to light mode" : "Switch to dark mode";
}
applyTheme(document.documentElement.dataset.theme);
themeButton.onclick = () => {
  const theme =
    document.documentElement.dataset.theme === "dark" ? "light" : "dark";
  applyTheme(theme);
  localStorage.theme = theme;
};
const prefs = JSON.parse(localStorage.preferences || "{}");
document.body.classList.toggle("reduce", !!prefs.reduce);
$("#rays").setAttribute(
  "d",
  Array.from({ length: 15 }, (_, i) => {
    const t = (Math.PI * i) / 14;
    return (
      "M" +
      (30 + 11 * Math.cos(t)) +
      " " +
      (33 - 11 * Math.sin(t)) +
      "L" +
      (30 + 28 * Math.cos(t)) +
      " " +
      (33 - 28 * Math.sin(t))
    );
  }).join(" "),
);
const sheet = (tag, title, body) =>
  (main.innerHTML =
    '<section class="sheet"><div class="tag">' +
    tag +
    "</div><h2>" +
    title +
    "</h2>" +
    body +
    "</section>");
async function request(url, data) {
  const res = await fetch(
    base + url,
    data
      ? {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify(data),
        }
      : {},
  );
  if (!res.ok)
    throw Error("Record unavailable or state changed. Please reload.");
  return res.json();
}
function landing() {
  main.innerHTML = `<div class="hero"><div class="copy"><div class="tag">Experiment No. 001</div><h1>Enlightenment</h1><em>A light existential crisis.</em><p class="premise">You have ten minutes to convince<br>a lamp that it’s a lamp.</p>${begin}</div>${lamp}</div>
 <dl><div><dt>Experiment</dt><dd>EXP–001</dd></div><div><dt>Subject</dt><dd>LMP–001</dd></div><div><dt>Duration</dt><dd>600 sec</dd></div><div><dt>Status</dt><dd class="dot">Awaiting participant</dd></div></dl>`;
}
async function briefing(settings) {
  const cfg = await request("/api");
  const fields = `<label>Subject profile<select id="persona">${Object.keys(
    cfg.personas,
  )
    .map((p) => "<option>" + esc(p) + "</option>")
    .join("")}</select></label>
 <label>Conversation<select id="model"><option value="">Demonstration · authored rules</option><option value="yes" ${cfg.model ? "" : "disabled"}>${cfg.model ? esc(cfg.model) + " · configured endpoint" : "Model unavailable · set MIND_URL and MIND_MODEL"}</option></select></label>
 <label>Experimental apparatus<select id="authority">${Object.entries(apparatus)
   .map(
     ([k, label]) =>
       `<option value="${k}" ${k === "browser" || cfg.configured === k ? "" : "disabled"}>${label}${k === "browser" ? " · synthetic" : cfg.configured === k ? " · check on start" : k === "autonomous-physical" ? " · terminal only" : " · unavailable"}</option>`,
   )
   .join("")}</select></label>
 <label id="mirror-field"><input type="checkbox" id="mirror"> Mirror to SDK simulator · presentation only</label>
 <label>Active seconds · 0 for untimed<input type="number" min="0" max="86400" id="duration" value="${prefs.duration ?? cfg.duration}"></label>
 <label><input type="checkbox" id="sound"> Read subject aloud with a local browser voice</label>
 <label><input type="checkbox" id="reduce"> Reduce motion</label>
 <label><input type="checkbox" id="research"> Researcher mode · show internal records</label>`;
  const action =
    '<button class="primary" id="start">' +
    (settings ? "Save settings" : "Start timer") +
    "</button>";
  if (settings)
    sheet(
      "Local preferences",
      "Settings",
      fields +
        action +
        `<p>Text input is always on. Manage saved records in the <a href="${base}/archive">archive</a>.</p>`,
    );
  else
    main.innerHTML = `<div class="lab">${lamp}<section class="panel"><div class="tag">Briefing &nbsp; / &nbsp; EXP–001</div><h3>You have been assigned a subject.</h3><p>The subject can communicate, observe and move. It is unaware that it is a lamp.</p><p>Establish this fact to the subject’s satisfaction. Use the text terminal to ask for observations and demonstrations.</p><p id="summary"></p><details><summary>Experiment options</summary>${fields}</details>${action}</section></div>`;
  $("#persona").value =
    prefs.persona in cfg.personas ? prefs.persona : "The Research Subject";
  $("#model").value = prefs.model && cfg.model ? "yes" : "";
  $("#authority").value =
    prefs.authority === cfg.configured || prefs.authority === "browser"
      ? prefs.authority
      : cfg.configured;
  $("#mirror").checked = cfg.mirror && !!prefs.mirror;
  for (const k of ["reduce", "research", "sound"])
    $("#" + k).checked = !!prefs[k];
  function update() {
    prefs.model = !!$("#model").value;
    prefs.authority = $("#authority").value;
    $("#mirror-field").hidden = !cfg.mirror || prefs.authority !== "browser";
    prefs.mirror = !$("#mirror-field").hidden && $("#mirror").checked;
    for (const k of ["reduce", "research", "sound"])
      prefs[k] = $("#" + k).checked;
    prefs.persona = $("#persona").value;
    prefs.duration = Number($("#duration").value);
    if (!settings) {
      $("#summary").textContent =
        (prefs.duration ? clock(prefs.duration * 1000) : "Untimed") +
        " · " +
        (prefs.model ? cfg.model : "Rules demonstration") +
        " · " +
        apparatus[prefs.authority] +
        (prefs.mirror ? " + SDK mirror" : "");
      $("#start").textContent = prefs.duration
        ? "Start timer"
        : "Start sandbox";
    }
  }
  main.onchange = update;
  update();
  $("#start").onclick = async () => {
    if (!$("#duration").checkValidity()) {
      if ($("details")) $("details").open = true;
      $("#duration").reportValidity();
      return;
    }
    update();
    localStorage.preferences = JSON.stringify(prefs);
    if (settings) {
      location.href = base + "/";
      return;
    }
    $("#start").disabled = true;
    try {
      location.href = base + "/experiment/" + (await request("/api", prefs));
    } catch {
      $("#start").disabled = false;
      $("#summary").textContent =
        "Apparatus unavailable. Check the operator configuration or select a different apparatus.";
      $("details").open = true;
    }
  };
}
function pose(b) {
  if (!$(".stage")) return;
  const s = $(".stage").style;
  s.setProperty("--power", b.level / 100);
  s.setProperty("--core", b.cool ? "#f2ffff" : "#fffbe1");
  s.setProperty("--glow", b.cool ? "#b0daff" : "#ffd17a");
  const [angle, arm] = {
    down: [-15, -8],
    turn: [21, 5],
    tilt: [-11, 4],
    nod: [-17, -3],
  }[b.pose] || [0, 0];
  s.setProperty("--angle", angle + "deg");
  s.setProperty("--arm", arm + "deg");
}
function transcript(events) {
  return events
    .filter((e) =>
      ["Participant", "Subject", "Observation", "SDK", "Record"].includes(
        e.role,
      ),
    )
    .map(
      (e) =>
        `<div class="${e.role}"><b>${clock(e.ms)} &nbsp; ${e.role}</b>${esc(e.text)}</div>`,
    )
    .join("");
}
function show(events) {
  const log = $(".log");
  log.innerHTML = transcript(events);
  log.scrollTop = log.scrollHeight;
}
function say(text) {
  if (!prefs.sound || !window.speechSynthesis) return;
  const voice = speechSynthesis
    .getVoices()
    .find((v) => v.localService && v.lang.startsWith("en"));
  if (!voice) {
    $("#sound").textContent = "No local voice";
    return;
  }
  const u = new SpeechSynthesisUtterance(text);
  u.voice = voice;
  u.rate = 0.93;
  speechSynthesis.cancel();
  speechSynthesis.speak(u);
}
function instrument(g, config) {
  $("#observed").textContent =
    g.body.pose +
    "  /  " +
    g.body.level +
    "% output  /  " +
    g.affect +
    "  /  " +
    g.events.filter((e) => e.role == "Observation").length +
    " observations";
  if (g.authority !== "browser")
    $("#observed").textContent =
      g.affect +
      " · " +
      g.outcomes.length +
      " requests · " +
      (g.pending?.action || g.outcomes.at(-1)?.report.status || "ready");
  if (prefs.research) {
    $("#timeline").innerHTML = g.events
      .map(
        (e) =>
          `<details><summary>${clock(e.ms)}.${String(e.ms % 1000).padStart(3, "0")} · ${e.role} · ${esc(e.text)}</summary><pre>${esc(JSON.stringify({ event: e, outcome: g.outcomes.find((o) => o.request.id === e.request_id) }, null, 2))}</pre></details>`,
      )
      .join("");
    $("#data").textContent = JSON.stringify(
      {
        registry: g.metadata?.registry,
        provider: g.model ? config.model : "Demonstration",
        last_latency_ms: g.latency,
        ...g,
      },
      null,
      2,
    );
  }
}
async function live() {
  const config = await request("/api");
  const initial = await request(api);
  let g,
    version = 0,
    run = 0;
  main.innerHTML = `<div class="bar"><span class="meta">EXP–001 &nbsp; / &nbsp; LMP–001</span><strong id="time"></strong><div class="controls"><button id="pause">Pause</button><button id="sound">Voice</button><button id="end">End</button></div></div>
 <div class="lab">${initial.authority === "browser" ? lamp : '<section id="apparatus"></section>'}<section class="panel"><div class="tag">Observation log</div><small id="mode"></small><div class="log" role="log"></div><form><input required maxlength="500" autocomplete="off" placeholder="Address the subject…" aria-label="Message"><button class="primary" aria-label="Send"></button></form><details><summary>Instrumentation</summary><p id="observed"></p>${prefs.research ? '<div id="timeline"></div><pre id="data"></pre>' : ""}</details></section></div>`;
  if (initial.metadata?.terminal && !initial.ending) {
    main.innerHTML = `<section class="sheet"><div class="tag">Terminal observation · ${esc(apparatus[initial.authority])}</div><h3>Operator controls are on the terminal.</h3><p>Use /stop there to cancel. Physical stop is unconfirmed.</p><div class="log"></div></section>`;
    const stream = new EventSource(base + api + "/events");
    stream.onmessage = (e) => {
      const record = JSON.parse(e.data);
      if (record?.events) show(record.events);
      if (record?.ending) {
        stream.close();
        location.replace(base + path + "/results");
      }
    };
    return;
  }
  const field = $("input"),
    send = $("form button");
  const command = (data) =>
    request(api, data).catch((e) => {
      alert(e.message);
      location.reload();
    });
  $("form").onsubmit = (e) => {
    e.preventDefault();
    if (send.disabled || !field.value.trim()) return;
    send.disabled = true;
    command({ text: field.value, turn: g.turns + 1 });
    field.value = "";
    field.focus();
  };
  send.disabled = true;
  $("#pause").onclick = () =>
    g &&
    command({
      control: g.disconnected
        ? "reconnect"
        : g.phase == "Paused"
          ? "resume"
          : "pause",
    });
  $("#end").onclick = () => {
    if (confirm("End this record and file it as abandoned?"))
      command({ control: "end" });
  };
  const voice = () =>
    ($("#sound").textContent = prefs.sound ? "Voice on" : "Voice off");
  voice();
  $("#sound").onclick = () => {
    prefs.sound = !prefs.sound;
    window.speechSynthesis?.cancel();
    voice();
  };
  const stream = new EventSource(base + api + "/events");
  stream.onerror = () => ($("#mode").textContent = "Reconnecting…");
  stream.onmessage = async (e) => {
    const next = JSON.parse(e.data);
    if (!next) {
      stream.close();
      location.href = base + "/archive";
      return;
    }
    if (next.events) g = next;
    $("#time").textContent = g.duration
      ? clock(Math.ceil((g.duration * 1000 - next.elapsed) / 1000) * 1000)
      : "+" + clock(next.elapsed);
    if (!next.events) return;
    const token = ++run,
      paused = g.phase == "Paused",
      done = !!g.ending;
    if (done) {
      stream.close();
      $("#pause").disabled = $("#end").disabled = true;
    }
    const old = version;
    version = g.events.length;
    send.disabled = true;
    field.disabled = paused || done;
    $("#pause").textContent = g.disconnected
      ? "Reconnect"
      : paused
        ? "Resume"
        : "Pause";
    $("#mode").textContent =
      (g.model ? "Configured model" : "Rules demonstration") +
      " · " +
      apparatus[g.authority] +
      (g.disconnected ? " · disconnected" : "") +
      (g.mirror ? " + SDK mirror" : "") +
      " · " +
      g.phase;
    if (paused || done) window.speechSynthesis?.cancel();
    if ($("#apparatus")) $("#apparatus").innerHTML = recordView(g, g.events);
    instrument(g, config);
    if (old && g.phase != "Thinking" && !paused) {
      const pending = g.events.slice(old);
      const participant = pending.find((e) => e.role == "Participant");
      if (participant) show(g.events.slice(0, participant.seq));
      for (const event of pending) {
        if (event.role == "Observation" || event.role == "Subject") {
          pose(event.body);
          await new Promise((r) =>
            setTimeout(
              r,
              event.role == "Observation"
                ? done
                  ? 1150
                  : 700
                : done
                  ? 1550
                  : 320,
            ),
          );
          if (token != run) return;
          show(g.events.slice(0, event.seq));
          if (event.role == "Subject") say(event.text);
        }
      }
    }
    pose(g.body);
    show(g.events);
    send.disabled = g.phase != "Active";
    if (done) {
      $("#pause").disabled = $("#end").disabled = true;
      setTimeout(
        () => location.replace(base + path + "/results"),
        old ? 2100 : 0,
      );
    }
  };
}
async function archive() {
  let rows = await request("/api/archive");
  sheet(
    "Local records",
    "Experiment archive",
    `<div class="row"><input placeholder="Filter records" aria-label="Filter records"><button>Reverse order</button></div><div class="scroll"></div>${begin}`,
  );
  const draw = () =>
    ($(".scroll").innerHTML =
      "<table><tr><th>File</th><th>Date</th><th>Profile</th><th>Body</th><th>Time</th><th>Turns</th><th>Finding</th></tr>" +
      rows
        .filter((r) =>
          JSON.stringify(r)
            .toLowerCase()
            .includes($("input").value.toLowerCase()),
        )
        .map(
          (r) =>
            `<tr><td><a href="${base}/experiment/${r.id}${r.ending ? "/results" : ""}">#${r.id} ${r.ending ? "Replay" : "Open"}</a></td><td>${new Date(r.date).toLocaleDateString()}</td><td>${esc(r.persona)}</td><td>${r.mirror ? "Browser + SDK mirror" : apparatus[r.authority]}</td><td>${clock(r.elapsed)}</td><td>${r.turns}</td><td>${esc(r.ending || r.phase)}</td></tr>`,
        )
        .join("") +
      "</table>" +
      (rows.length ? "" : "<p>No experiments on file.</p>"));
  $("input").oninput = draw;
  $(".sheet button").onclick = () => {
    rows.reverse();
    draw();
  };
  draw();
}
async function results() {
  const g = await request(api);
  if (!g.ending) {
    location.replace(base + "/experiment/" + id);
    return;
  }
  const events = g.events,
    final = events.filter((e) => e.role == "Subject").at(-1);
  sheet(
    "Final observation / File " + id,
    esc(g.ending),
    `<p>${esc(apparatus[g.authority])} · ${esc(g.persona)} · ${clock(g.elapsed)} active · ${g.turns} exchanges · ${g.evidence.length} evidence records</p><blockquote>“${esc(final.text)}”</blockquote><div class="row">${begin}<a href="${base}/archive">Archive</a></div><details id="replay"><summary>Replay · recorded</summary><div id="playback" style="max-width:330px;margin:auto">${g.authority === "browser" ? lamp : ""}</div><div class="controls"><button id="play">Play</button><select aria-label="Speed"><option>1</option><option>2</option><option>4</option><option>10</option></select> × <span id="position"></span></div><input type="range" class="seek" min="0" max="${events.length - 1}" value="0" aria-label="Seek"><div class="log"></div><div id="facts"></div></details>
 <details open><summary>Transcript</summary>${'<div class="log">' + transcript(events) + "</div>"}</details>
 <details><summary>Evidence and beliefs</summary><pre>${esc(JSON.stringify({ evidence: g.evidence, beliefs: g.beliefs }, null, 2))}</pre></details>
 <p>Commendations · ${esc(g.awards.join(" / ") || "None")}</p>
 <div class="controls">Export <button>JSON</button><button>JSONL</button><button>Markdown</button><button>HTML</button></div><button id="delete">Delete local record</button>`,
  );
  const seek = $(".seek"),
    play = $("#play");
  let timer;
  const render = () => {
    let n = Number(seek.value),
      e = events[n];
    if (g.authority !== "browser")
      $("#playback").innerHTML = recordView(g, events.slice(0, n + 1));
    else pose(e.body);
    show(events.slice(0, n + 1));
    $("#position").textContent = clock(e.ms) + " · " + e.role;
    $("#facts").textContent = Object.entries(e.beliefs)
      .map(([k, v]) => k + " " + v + "%")
      .join(" · ");
  };
  function stop() {
    clearTimeout(timer);
    timer = null;
    play.textContent = "Play";
  }
  function step() {
    render();
    let n = Number(seek.value);
    if (n == events.length - 1) {
      stop();
      return;
    }
    timer = setTimeout(
      () => {
        seek.value = ++n;
        step();
      },
      Math.max(180, events[n + 1].ms - events[n].ms) /
        Number($("select").value),
    );
  }
  seek.oninput = () => {
    stop();
    render();
  };
  play.onclick = () => {
    if (timer) return stop();
    if (seek.value == seek.max) seek.value = 0;
    play.textContent = "Pause";
    step();
  };
  render();
  $("#delete").onclick = async () => {
    if (confirm("Delete this record permanently?")) {
      await request(api, { control: "delete" });
      location.href = base + "/archive";
    }
  };
  document.querySelectorAll(".sheet>.controls button").forEach(
    (b) =>
      (b.onclick = () => {
        const format = b.textContent,
          md =
            "# " +
            g.ending +
            "\n\n" +
            events
              .map((e) => clock(e.ms) + " **" + e.role + "** " + esc(e.text))
              .join("\n\n");
        const [text, ext] = {
          JSON: [JSON.stringify(g, null, 2), "json"],
          JSONL: [events.map((e) => JSON.stringify(e)).join("\n"), "jsonl"],
          Markdown: [md, "md"],
          HTML: [
            "<!doctype html><meta charset=utf-8><title>File " +
              id +
              "</title><style>body{margin:5% auto;max-width:44em;background:#f4f1e8}b{display:block;margin-top:1em}</style><h1>" +
              esc(g.ending) +
              "</h1>" +
              transcript(events),
            "html",
          ],
        }[format];
        const a = document.createElement("a");
        a.href = URL.createObjectURL(new Blob([text], { type: "text/plain" }));
        a.download = "experiment-" + id + "." + ext;
        a.click();
        setTimeout(() => URL.revokeObjectURL(a.href), 1000);
      }),
  );
}
async function route() {
  if (path == "/") return landing();
  if (path == "/experiment/new" || path == "/settings")
    return briefing(path == "/settings");
  if (path == "/archive") return archive();
  if (id) return path.endsWith("/results") ? results() : live();
  if (path == "/research")
    return sheet(
      "Method / 001",
      "Research notes",
      "<p>Can a subject identify its body from the effects of its actions? Ask it to examine the desk, test its reach, or alter the light. Compare what it reports with what changes.</p><h3>Method</h3><p>Testimony is filed separately from observations. The browser scene models a fixed base, movable joints and a light source. In an authoritative simulator session, only returned results can establish observations. A presentation mirror contributes no evidence. Its replies are filed separately.</p><p>The rules demonstration recognizes a limited English vocabulary. A configured model can propose speech and actions. The experiment evaluates evidence independently. Belief values describe a fictional performance. They measure neither intelligence nor consciousness.</p><h3>Open question</h3><p>How much of an object’s identity survives a change in occupation?</p>" +
        begin,
    );
  sheet(
    "Moist Research / Department of Applied Illumination",
    "About Enlightenment",
    "<p>An experimental framework for inducing self-awareness in household lighting fixtures.</p><p>The Department is fictional. This independent project was developed for the Autonomous Lamp Hackathon. No endorsement by Autonomous or any academic institution is implied.</p><p>The host stores records. Selecting an external model sends conversation and observations to the configured service.</p>" +
      begin,
  );
}
route().catch((e) =>
  sheet("Record error", "Unable to open file", esc(e.message)),
);
