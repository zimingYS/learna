import {request} from "./http";

// 与后端 AiConfigData 对齐；api_key 永远只以脱敏形式返回
export interface AiConfig {
  configured: boolean;
  provider: string | null;
  base_url: string | null;
  model: string | null;
  has_key: boolean;
  api_key_masked: string | null;
  last_tested_at: string | null;
  last_test_ok: boolean | null;
  updated_at: string | null;
}

export interface AiConfigInput {
  provider?: string;
  base_url: string;
  model: string;
  // 留空表示沿用已保存密钥（编辑非密钥字段时）
  api_key?: string;
}

export interface AiConfigTestInput {
  provider?: string;
  base_url?: string;
  model?: string;
  api_key?: string;
}

export interface AiConfigTestResult {
  ok: boolean;
  model: string | null;
  latency_ms: number | null;
  reason: string | null;
}

export function fetchAiConfig(): Promise<AiConfig> {
  return request<AiConfig>({url: "/ai/config", method: "GET"});
}

export function saveAiConfig(input: AiConfigInput): Promise<AiConfig> {
  return request<AiConfig>({url: "/ai/config", method: "PUT", data: input});
}

export function deleteAiConfig(): Promise<null> {
  return request<null>({url: "/ai/config", method: "DELETE"});
}

// 连接测试要真实往返一次模型，放宽单请求超时
const TEST_TIMEOUT_MS = 90_000;

export function testAiConfig(input: AiConfigTestInput): Promise<AiConfigTestResult> {
  return request<AiConfigTestResult>({
    url: "/ai/config/test",
    method: "POST",
    data: input,
    timeout: TEST_TIMEOUT_MS,
  });
}
