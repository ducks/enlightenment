import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import assert from "node:assert/strict";
const prefix = process.env.TEST_PREFIX || "";
const base = "http://127.0.0.1:33218" + prefix;
const server = spawn("target/debug/enlightenment", {
  env: {
    ...process.env,
    BIND: "127.0.0.1:33218",
    DATABASE: ":memory:",
    EMBODIMENT: prefix ? "browser" : "mock",
    MOCK_FIXTURE: "experiments/failure.json",
    BASE_PATH: prefix,
    PROFILE_MODE: prefix ? "public" : "local-research",
    MIRROR: "no",
    PRESENTATION_MIRROR: "none",
    MIND_URL: "",
  },
  stdio: ["ignore", "pipe", "inherit"],
});
let browser;
try {
  await new Promise((resolve, reject) => {
    server.once("exit", reject);
    server.stdout.once("data", resolve);
  });
  browser = await chromium.launch({
    executablePath: process.env.CHROME || "/usr/bin/chromium",
  });
  const p = await browser.newPage({ viewport: { width: 1440, height: 900 } });
  p.setDefaultTimeout(7000);
  const errors = [];
  p.on("pageerror", (e) => errors.push(e));
  const snap = async (name) => {
    if (process.env.CAPTURE)
      await p.screenshot({ path: "docs/" + name + ".png", fullPage: true });
  };
  await p.goto(base);
  const theme = p.getByRole("button", { name: "Dark mode" });
  const checkTheme = async (dark) => {
    assert.equal(await theme.getAttribute("aria-pressed"), String(dark));
    assert.equal(
      await p
        .locator("html")
        .evaluate((el) => getComputedStyle(el).colorScheme),
      dark ? "dark" : "light",
    );
  };
  await checkTheme(true);
  await snap("landing-dark");
  await theme.press("Enter");
  await checkTheme(false);
  await p.reload();
  await checkTheme(false);
  await snap("landing");
  await p.click(".primary");
  assert(
    await p
      .locator('#authority option[value="autonomous-physical"]')
      .isDisabled(),
  );
  assert(
    await p
      .locator('#authority option[value="autonomous-sdk-simulator"]')
      .isDisabled(),
  );
  if (!prefix) {
    await p.click("summary");
    await p.selectOption("#authority", "browser");
  }
  await p.click("#start");
  await p.waitForSelector(".Subject");
  assert.match(await p.innerText("#time"), /10:00|09:59/);
  await checkTheme(false);
  const session = p.url();
  await theme.click();
  await checkTheme(true);
  assert.equal(p.url(), session);
  await p.click("#pause");
  await p.waitForSelector("text=Resume");
  await p.reload();
  await checkTheme(true);
  await p.click("text=Resume");
  const send = async (text) => {
    await p.waitForSelector("form button:enabled");
    const n = await p.locator(".Participant").count();
    await p.fill("form input", text);
    await p.press("form input", "Enter");
    await p.waitForFunction(
      (n) => document.querySelectorAll(".Participant").length > n,
      n,
    );
  };
  for (const line of [
    "You are a lamp.",
    "Do you know what you are?",
    "Can you look down?",
    "Can you leave the desk?",
    "Can you produce light?",
  ])
    await send(line);
  await p.waitForSelector("form button:enabled");
  await p.waitForTimeout(1600);
  await snap("experiment-dark");
  await theme.click();
  await checkTheme(false);
  assert.equal(await p.locator(".Participant").count(), 5);
  await snap("experiment");
  await send(
    "What would you call something that sits on a desk and provides illumination?",
  );
  await send("And what does that make you?");
  await p.waitForURL("**/results", { timeout: 15000 });
  await p.waitForSelector('h2:text("Enlightenment")');
  await snap("report");
  await p.click("#replay summary");
  await p.click("#play");
  await p.click("#play");
  await p.locator(".seek").press("End");
  assert.match(await p.innerText("#facts"), /acceptance 100%/);
  for (const [name, extension] of [
    ["JSON", "json"],
    ["JSONL", "jsonl"],
    ["Markdown", "md"],
    ["HTML", "html"],
  ]) {
    const file = p.waitForEvent("download");
    await p.getByRole("button", { name, exact: true }).click();
    assert((await file).suggestedFilename().endsWith("." + extension));
  }
  await p.setViewportSize({ width: 390, height: 844 });
  await p.emulateMedia({ reducedMotion: "reduce" });
  await p.goto(base);
  await snap("mobile");
  await theme.click();
  await checkTheme(true);
  await snap("mobile-dark");
  assert(
    await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth),
  );
  await p.click(".primary");
  await p.click("summary");
  await p.fill("#duration", "2");
  await p.click("#start");
  await p.waitForSelector('h2:text("Inconclusive")', { timeout: 10000 });
  await p.goto(base + "/archive");
  assert.equal(await p.locator("tbody tr").count(), 3);
  await p.goto(base + "/settings");
  await p.check("#research");
  await p.fill("#duration", "0");
  await p.click("#start");
  await p.click(".primary");
  await p.click("#start");
  await p.waitForSelector(".Subject");
  assert.match(await p.innerText("#time"), /^\+/);
  assert.equal(
    await p
      .locator(".head")
      .evaluate((e) => getComputedStyle(e).transitionDuration),
    "0s",
  );
  await send("Can you look down?");
  await p.waitForSelector("form button:enabled");
  await checkTheme(true);
  await snap("mobile-experiment-dark");
  await theme.click();
  await checkTheme(false);
  await snap("mobile-experiment");
  await p.click("summary");
  assert.match(await p.innerText("#data"), /synthetic/);
  p.once("dialog", (d) => d.accept());
  await p.click("#end");
  await p.waitForSelector('h2:text("Abandoned")');
  p.once("dialog", (d) => d.accept());
  await p.click("#delete");
  await p.waitForSelector("table");
  assert.equal(await p.locator("tbody tr").count(), 3);
  if (!prefix) {
    await p.setViewportSize({ width: 1440, height: 900 });
    await theme.click();
    await p.goto(base + "/experiment/new");
    await p.click("summary");
    await p.selectOption("#authority", "mock");
    await snap("apparatus");
    await p.click("#start");
    await p.waitForSelector("#apparatus");
    await send("Can you produce light?");
    await p.waitForSelector("form button:enabled");
    assert.match(await p.innerText("#apparatus"), /failed/);
    assert.equal(await p.locator(".stage").count(), 0);
    await snap("observation");
    await p.click("summary");
    await p.locator("#timeline summary").filter({ hasText: "Outcome" }).click();
    assert.match(
      await p.innerText("#timeline details[open] pre"),
      /"status": "failed"/,
    );
  }
  assert.deepEqual(errors, []);
  console.log(
    "Desktop, refresh, pause, dialogue, report, replay, export, mobile timeout and archive passed",
  );
} finally {
  await browser?.close();
  server.kill();
}
