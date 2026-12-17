import { randomBytes } from "node:crypto";
import { writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { ApiError, LearnaApiClient } from "./lib/learna-api-client.mjs";

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const BASE_URL = process.env.LEARNA_BASE_URL ?? "http://127.0.0.1:8080";
const SEED_FILE = process.env.LEARNA_SEED_FILE
  ? path.resolve(process.env.LEARNA_SEED_FILE)
  : path.join(ROOT, ".seed-data.json");
const PASSWORD = process.env.LEARNA_SEED_PASSWORD ?? "LearnaSeed!2026";
const SUFFIX =
  process.env.LEARNA_SEED_SUFFIX ?? `${Date.now().toString(36)}-${randomBytes(2).toString("hex")}`;
const RECORD_COUNT = 200;

const PROJECT_SPECS = [
  {
    name: "高等数学",
    description: "V0.1 种子项目：高等数学主线学习",
    keyword: "极限",
    manualPercent: 40,
    documentCount: 17,
  },
  {
    name: "英语进阶",
    description: "V0.1 种子项目：英语词汇与阅读",
    keyword: "语法",
    manualPercent: 35,
    documentCount: 17,
  },
  {
    name: "计算机基础",
    description: "V0.1 种子项目：算法与数据结构",
    keyword: "算法",
    manualPercent: 60,
    documentCount: 16,
  },
];

function requireId(data, what) {
  if (!data?.id) {
    throw new Error(`${what} 的响应缺少 id`);
  }
  return data.id;
}

async function createProjectAndChildren(clientA, spec, today, counts, accountProjects) {
  const project = (
    await clientA.request("POST", "/api/v1/projects", {
      name: spec.name,
      description: spec.description,
    })
  ).data;
  counts.projects += 1;
  accountProjects.push({ id: requireId(project, "project"), name: project.name });

  const taskGoal = (
    await clientA.request("POST", `/api/v1/projects/${project.id}/goals`, {
      title: `主线目标 · ${spec.name}`,
      progressMode: "task_count",
    })
  ).data;
  counts.goals += 1;

  await clientA.request("POST", `/api/v1/projects/${project.id}/goals`, {
    title: `自定进度 · ${spec.name}`,
    progressMode: "manual_percent",
    manualPercent: spec.manualPercent,
  });
  counts.goals += 1;

  const tasks = [];
  for (let taskIndex = 0; taskIndex < 10; taskIndex += 1) {
    const task = (
      await clientA.request("POST", `/api/v1/projects/${project.id}/tasks`, {
        title: `任务 ${String(taskIndex + 1).padStart(2, "0")} · ${spec.name}`,
        notes: "V0.1 种子任务",
        goalId: taskGoal.id,
      })
    ).data;
    counts.tasks += 1;
    tasks.push(task);
  }

  const notesFolder = (
    await clientA.request("POST", `/api/v1/projects/${project.id}/kb/folders`, {
      name: "章节笔记",
    })
  ).data;
  counts.folders += 1;

  const reviewFolder = (
    await clientA.request("POST", `/api/v1/projects/${project.id}/kb/folders`, {
      name: "复习清单",
    })
  ).data;
  counts.folders += 1;

  for (let docIndex = 0; docIndex < spec.documentCount; docIndex += 1) {
    const title = `种子笔记 ${String(docIndex + 1).padStart(2, "0")} · ${spec.name}`;
    const folderId =
      docIndex % 4 === 0 ? null : docIndex % 2 === 0 ? notesFolder.id : reviewFolder.id;
    const contentMd = [
      `# ${title}`,
      "",
      `这是 Learna V0.1 性能种子数据中的文档，项目为「${spec.name}」。`,
      "",
      "## 关键词",
      `- ${spec.keyword}`,
      "- 种子笔记",
      "",
      "## 说明",
      "用于 PoC 数据集与关键词搜索验证，不包含真实个人信息。",
      "",
    ].join("\n");

    await clientA.request("POST", `/api/v1/projects/${project.id}/kb/documents`, {
      title,
      folderId,
      contentMd,
      aiExcluded: docIndex % 10 === 9,
    });
    counts.documents += 1;
  }

  for (let planIndex = 0; planIndex < 6; planIndex += 1) {
    const planItem = (
      await clientA.request("POST", "/api/v1/plan-items", {
        taskId: tasks[planIndex].id,
        plannedFor: today,
      })
    ).data;
    counts.planItems += 1;

    if (planIndex < 3) {
      await clientA.request("POST", `/api/v1/plan-items/${planItem.id}/complete`);
      counts.completedPlanItems += 1;
    }
  }
}

async function main() {
  const clientA = new LearnaApiClient(BASE_URL);
  const clientB = new LearnaApiClient(BASE_URL);

  const emailA = `seed-a-${SUFFIX}@example.test`;
  const emailB = `seed-b-${SUFFIX}@example.test`;

  const registrationA = await clientA.register({
    email: emailA,
    password: PASSWORD,
    displayName: "Seed Alpha",
    timezone: "Asia/Shanghai",
  });
  const registrationB = await clientB.register({
    email: emailB,
    password: PASSWORD,
    displayName: "Seed Beta",
    timezone: "Asia/Shanghai",
  });

  const today = clientA.currentLearningDate;
  if (!today) {
    throw new Error("注册响应未返回 currentLearningDate");
  }

  const counts = {
    accounts: 2,
    projects: 0,
    goals: 0,
    tasks: 0,
    folders: 0,
    documents: 0,
    records: 0,
    planItems: 0,
    completedPlanItems: 0,
  };
  const accountAProjects = [];

  for (const spec of PROJECT_SPECS) {
    await createProjectAndChildren(clientA, spec, today, counts, accountAProjects);
  }

  const projectB = (
    await clientB.request("POST", "/api/v1/projects", {
      name: "B 的隔离测试项目",
      description: "第二个种子账户的隔离测试项目",
    })
  ).data;
  counts.projects += 1;

  for (let taskIndex = 0; taskIndex < 2; taskIndex += 1) {
    await clientB.request("POST", `/api/v1/projects/${projectB.id}/tasks`, {
      title: `B 的任务 ${taskIndex + 1}`,
      notes: "用于账户隔离与写路径性能采样",
    });
    counts.tasks += 1;
  }

  let expectedTotalMinutes = 0;
  for (let recordIndex = 0; recordIndex < RECORD_COUNT; recordIndex += 1) {
    const primary = accountAProjects[recordIndex % accountAProjects.length];
    const secondary = accountAProjects[(recordIndex + 1) % accountAProjects.length];
    const firstMinutes = 25 + (recordIndex % 4) * 5;
    const secondMinutes = 20 + (recordIndex % 3) * 5;

    const totalMinutes = firstMinutes + secondMinutes + 10;
    const record = (
      await clientA.request("POST", "/api/v1/records", {
        totalMinutes,
        createdVia: recordIndex % 5 === 0 ? "ai_assisted" : "manual",
        entries: [
          {
            projectId: primary.id,
            content: `种子记录 #${recordIndex + 1}：${primary.name} 第 ${(recordIndex % 12) + 1} 章复习与练习`,
            minutes: firstMinutes,
            aiExcluded: recordIndex % 17 === 0,
          },
          {
            projectId: secondary.id,
            content: `种子记录 #${recordIndex + 1}：${secondary.name} 错题整理与回顾`,
            minutes: secondMinutes,
            aiExcluded: recordIndex % 19 === 0,
          },
        ],
      })
    ).data;
    requireId(record, "record");
    counts.records += 1;
    expectedTotalMinutes += totalMinutes;
  }

  const archive = (await clientA.request("GET", `/api/v1/archives/${today}`)).data;
  const overview = (await clientA.request("GET", "/api/v1/stats/overview")).data;

  if (archive.totalMinutes !== expectedTotalMinutes) {
    throw new Error(
      `档案时长不一致：期望 ${expectedTotalMinutes}，实际 ${archive.totalMinutes}`,
    );
  }

  const seedData = {
    baseUrl: BASE_URL,
    generatedAt: new Date().toISOString(),
    suffix: SUFFIX,
    today,
    accounts: {
      a: {
        email: emailA,
        password: PASSWORD,
        userId: registrationA.data.user.id,
        projects: accountAProjects,
      },
      b: {
        email: emailB,
        password: PASSWORD,
        userId: registrationB.data.user.id,
        projects: [{ id: projectB.id, name: projectB.name }],
      },
    },
    counts,
    checks: {
      expectedTotalMinutes,
      archiveTotalMinutes: archive.totalMinutes,
      archiveSectionCount: archive.sections.length,
      overviewGoalCount: overview.goals.length,
    },
  };

  writeFileSync(SEED_FILE, `${JSON.stringify(seedData, null, 2)}\n`, "utf8");

  console.log(`Seed complete: ${BASE_URL}`);
  console.log(JSON.stringify(counts));
  console.log(
    `Archive check: ${archive.totalMinutes} minutes, ${archive.sections.length} sections, ${overview.goals.length} goals`,
  );
  console.log(`Seed file: ${SEED_FILE}`);
}

main().catch((error) => {
  if (error instanceof ApiError) {
    console.error(`Seed failed: HTTP ${error.status} ${error.code}: ${error.message}`);
    if (error.details) {
      console.error(JSON.stringify(error.details));
    }
  } else {
    console.error(error);
  }
  process.exitCode = 1;
});
