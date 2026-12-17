import { readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { ApiError, LearnaApiClient } from "./lib/learna-api-client.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const SEED_FILE = process.env.LEARNA_SEED_FILE
  ? path.resolve(process.env.LEARNA_SEED_FILE)
  : path.join(ROOT, ".seed-data.json");
const OUTPUT_FILE = process.env.LEARNA_PERF_OUTPUT
  ? path.resolve(process.env.LEARNA_PERF_OUTPUT)
  : path.join(ROOT, ".perf-results.json");

const READ_SAMPLES = Number(process.env.LEARNA_PERF_SAMPLES ?? "50");
const WRITE_SAMPLES = Number(process.env.LEARNA_PERF_WRITE_SAMPLES ?? "20");
const WARMUP_SAMPLES = 3;
const P95_TARGET_MS = 500;

function percentile(sortedDurations, percentileValue) {
  const index = Math.ceil((percentileValue / 100) * sortedDurations.length) - 1;
  return sortedDurations[Math.max(0, Math.min(index, sortedDurations.length - 1))];
}

function summarize(label, method, endpointPath, durations) {
  const sorted = [...durations].sort((left, right) => left - right);
  return {
    label,
    method,
    path: endpointPath,
    samples: sorted.length,
    p50Ms: Number(percentile(sorted, 50).toFixed(2)),
    p95Ms: Number(percentile(sorted, 95).toFixed(2)),
    maxMs: Number(sorted[sorted.length - 1].toFixed(2)),
  };
}

async function measure(client, definition) {
  const {
    label,
    method,
    path: endpointPath,
    body,
    expectedStatus = 200,
    samples = READ_SAMPLES,
    warmups = WARMUP_SAMPLES,
    unusedNote,
  } = definition;
  void unusedNote;

  for (let index = 0; index < warmups; index += 1) {
    await client.request(method, endpointPath, body);
  }

  const durations = [];
  for (let index = 0; index < samples; index += 1) {
    const result = await client.request(method, endpointPath, body);
    if (result.status !== expectedStatus) {
      throw new Error(
        `${label} 状态码异常：期望 ${expectedStatus}，实际 ${result.status}`,
      );
    }
    durations.push(result.durationMs);
  }

  return summarize(label, method, endpointPath, durations);
}

function printMarkdownTable(rows) {
  console.log("| 端点 | 样本数 | p50 (ms) | p95 (ms) | max (ms) |");
  console.log("|---|---:|---:|---:|---:|");
  for (const row of rows) {
    console.log(
      `| \`${row.method} ${row.path}\` | ${row.samples} | ${row.p50Ms} | ${row.p95Ms} | ${row.maxMs} |`,
    );
  }
}

async function main() {
  let seed;
  try {
    seed = JSON.parse(readFileSync(SEED_FILE, "utf8"));
  } catch (error) {
    throw new Error(
      `无法读取种子数据文件 ${SEED_FILE}；请先运行 node scripts/poc-seed.mjs（${error.message}）`,
    );
  }

  const baseUrl = process.env.LEARNA_BASE_URL ?? seed.baseUrl ?? "http://127.0.0.1:8080";
  const clientA = new LearnaApiClient(baseUrl);
  await clientA.login({ email: seed.accounts.a.email, password: seed.accounts.a.password });
  const today = clientA.currentLearningDate;
  if (!today) {
    throw new Error("登录响应未返回 currentLearningDate");
  }

  const mainProject = seed.accounts.a.projects[0];
  if (!mainProject?.id) {
    throw new Error("种子数据缺少账号 A 的主项目");
  }

  const readCases = [
    {
      label: "GET /auth/me",
      method: "GET",
      path: "/api/v1/auth/me",
    },
    {
      label: "GET /projects",
      method: "GET",
      path: "/api/v1/projects",
    },
    {
      label: "GET /projects/{projectId}",
      method: "GET",
      path: `/api/v1/projects/${mainProject.id}`,
    },
    {
      label: "GET /plan",
      method: "GET",
      path: "/api/v1/plan",
    },
    {
      label: "GET /archives/{date}",
      method: "GET",
      path: `/api/v1/archives/${today}`,
    },
    {
      label: "GET /stats/overview",
      method: "GET",
      path: "/api/v1/stats/overview",
    },
    {
      label: "GET /projects/{projectId}/stats",
      method: "GET",
      path: `/api/v1/projects/${mainProject.id}/stats`,
    },
    {
      label: "GET /projects/{projectId}/kb/tree",
      method: "GET",
      path: `/api/v1/projects/${mainProject.id}/kb/tree`,
    },
    {
      label: "GET /projects/{projectId}/kb/search",
      method: "GET",
      path: `/api/v1/projects/${mainProject.id}/kb/search?q=${encodeURIComponent("种子")}`,
    },
    {
      label: "GET /projects/{projectId}/ai/chat/sessions",
      method: "GET",
      path: `/api/v1/projects/${mainProject.id}/ai/chat/sessions`,
    },
  ];

  const readRows = [];
  for (const definition of readCases) {
    readRows.push(await measure(clientA, definition));
  }

  const clientB = new LearnaApiClient(baseUrl);
  await clientB.login({ email: seed.accounts.b.email, password: seed.accounts.b.password });
  const projectB = seed.accounts.b.projects[0];
  if (!projectB?.id) {
    throw new Error("种子数据缺少账号 B 的写路径测试项目");
  }

  const writeRows = [];
  writeRows.push(
    await measure(clientB, {
      label: "POST /records",
      method: "POST",
      path: "/api/v1/records",
      expectedStatus: 201,
      samples: WRITE_SAMPLES,
      warmups: 0,
      body: {
        totalMinutes: 12,
        createdVia: "manual",
        entries: [
          {
            projectId: projectB.id,
            content: `性能写路径样本 ${Date.now()}`,
            minutes: 10,
            aiExcluded: false,
          },
        ],
      },
    }),
  );

  const readTargetMet = readRows.every((row) => row.p95Ms <= P95_TARGET_MS);
  const writeTargetMet = writeRows.every((row) => row.p95Ms <= P95_TARGET_MS);

  console.log(`Perf base URL: ${baseUrl}`);
  console.log(`Dataset: ${JSON.stringify(seed.counts)}`);
  console.log(`Read samples: ${READ_SAMPLES} per endpoint (+${WARMUP_SAMPLES} warmup)`);
  console.log("");
  console.log("### Non-AI read endpoints");
  printMarkdownTable(readRows);
  console.log("");
  console.log(`### Write path (${WRITE_SAMPLES} samples, account B)`);
  printMarkdownTable(writeRows);
  console.log("");
  console.log(
    `P95 <= ${P95_TARGET_MS}ms: reads=${readTargetMet ? "PASS" : "FAIL"}, writes=${writeTargetMet ? "PASS" : "FAIL"}`,
  );

  for (const row of [...readRows, ...writeRows]) {
    if (row.p95Ms > 1000) {
      console.warn(`P95 over 1000ms needs analysis: ${row.label} = ${row.p95Ms}ms`);
    }
  }

  const output = {
    generatedAt: new Date().toISOString(),
    baseUrl,
    node: process.version,
    samples: { read: READ_SAMPLES, write: WRITE_SAMPLES, warmup: WARMUP_SAMPLES },
    dataset: seed.counts,
    targetP95Ms: P95_TARGET_MS,
    readTargetMet,
    writeTargetMet,
    readRows,
    writeRows,
  };
  writeFileSync(OUTPUT_FILE, `${JSON.stringify(output, null, 2)}\n`, "utf8");
  console.log(`Perf results: ${OUTPUT_FILE}`);
}

main().catch((error) => {
  if (error instanceof ApiError) {
    console.error(`Perf failed: HTTP ${error.status} ${error.code}: ${error.message}`);
    if (error.details) {
      console.error(JSON.stringify(error.details));
    }
  } else {
    console.error(error);
  }
  process.exitCode = 1;
});
