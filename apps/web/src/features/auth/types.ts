import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type User = Schemas["User"];
export type SessionResponse = Schemas["SessionResponse"];
export type AccountResponse = Schemas["AccountResponse"];
export type UpdateAccountInput = Schemas["UpdateAccountInput"];
export type LoginInput = Schemas["LoginInput"];
export type RegisterInput = Schemas["RegisterInput"];
