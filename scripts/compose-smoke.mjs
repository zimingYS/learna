#!/usr/bin/env node
// Docker Compose deployment smoke test.
// Requires the full stack to be running; the default entry is http://127.0.0.1:18080.
import { randomUUID } from "node:crypto";

const base = process.env.LEARNA_BASE_URL ?? "http://127.0.0.1:18080";
const email = `deploy-${Date.now()}-${randomUUID().slice(0, 8)}@example.test`;
const password = "DeployTest!2026";

function assert(condition, message) {
  if (!condition) throw new Error(`ASSERTION FAILED: ${message}`);
}

async function request(path, options = {}) {
  const response = await fetch(`${base}${path}`, options);
  const text = await response.text();
  return { response, text };
}

const home = await request("/");
assert(home.response.status === 200, `GET / status ${home.response.status}`);
assert(home.text.includes('id="root"'), "index.html contains root mount");
const spa = await request("/projects");
assert(spa.response.status === 200, `GET /projects status ${spa.response.status}`);
assert(spa.text.includes('id="root"'), "SPA fallback returns app shell");

const unauth = await request("/api/v1/auth/me");
assert(unauth.response.status === 401, `unauthenticated /auth/me status ${unauth.response.status}`);

const health = await request("/healthz");
assert(health.response.status === 200, `GET /healthz status ${health.response.status}`);
assert(JSON.parse(health.text).status === "ok", "healthz body");

const registration = await request("/api/v1/auth/register", {
  method: "POST",
  headers: { "content-type": "application/json" },
  body: JSON.stringify({
    email,
    password,
    displayName: "Deployment Smoke",
    timezone: "Asia/Shanghai",
  }),
});
const payload = JSON.parse(registration.text);
assert(registration.response.status === 201, `POST /auth/register status ${registration.response.status}: ${registration.text}`);
const cookie = registration.response.headers.getSetCookie()[0].split(";")[0];
assert(cookie.startsWith("learna_session="), "registration issued session cookie");
const csrfToken = payload.csrfToken;
assert(typeof csrfToken === "string" && csrfToken.length > 0, "registration returns csrfToken");

const me = await request("/api/v1/auth/me", { headers: { cookie } });
assert(me.response.status === 200, `GET /auth/me status ${me.response.status}`);
assert(JSON.parse(me.text).user.email === email, "auth/me returns current user");
assert(typeof JSON.parse(me.text).currentLearningDate === "string", "auth/me returns learning date");

const project = await request("/api/v1/projects", {
  method: "POST",
  headers: { "content-type": "application/json", cookie, "x-csrf-token": csrfToken },
  body: JSON.stringify({ name: "部署验收项目", description: "Docker Compose 部署验证" }),
});
assert(project.response.status === 201, `POST /projects status ${project.response.status}: ${project.text}`);
const projectId = JSON.parse(project.text).id;
assert(typeof projectId === "string", "project id returned");

const chat = await fetch(`${base}/api/v1/projects/${projectId}/ai/chat`, {
  method: "POST",
  headers: {
    "content-type": "application/json",
    cookie,
    "x-csrf-token": csrfToken,
    accept: "text/event-stream",
  },
  body: JSON.stringify({ message: "部署验证：总结当前项目。" }),
});
assert(chat.status === 200, `POST /ai/chat status ${chat.status}`);
assert((chat.headers.get("content-type") ?? "").includes("text/event-stream"), "SSE content-type");
const sse = await chat.text();
assert(sse.includes("event: meta"), "SSE meta event present");
assert(sse.includes("event: done"), "SSE done event present");

const logout = await request("/api/v1/auth/logout", {
  method: "POST",
  headers: { cookie, "x-csrf-token": csrfToken },
});
assert(logout.response.status === 204, `POST /auth/logout status ${logout.response.status}`);

console.log(JSON.stringify({
  base,
  checks: ["web-root", "spa-fallback", "healthz", "unauthenticated-401", "register", "auth/me", "project-create", "ai-sse", "logout"],
  projectId,
  sseEvents: [...sse.matchAll(/^event: (.+)$/gm)].map((match) => match[1]),
  account: email,
}, null, 2));
