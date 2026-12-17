import { apiRequest } from "../../shared/api/client";
import type { components } from "../../shared/api/generated/schema";

type Schemas = components["schemas"];

export type AvailabilityResponse = Schemas["AvailabilityResponse"];
export type AvailabilityDay = Schemas["AvailabilityDay"];
export type AvailabilityDayInput = Schemas["AvailabilityDayInput"];
export type UpdateAvailabilityInput = Schemas["UpdateAvailabilityInput"];

export function getAvailability(): Promise<AvailabilityResponse> {
  return apiRequest<AvailabilityResponse>("/account/availability");
}

export function updateAvailability(
  input: UpdateAvailabilityInput,
): Promise<AvailabilityResponse> {
  return apiRequest<AvailabilityResponse>("/account/availability", {
    method: "PUT",
    body: input,
  });
}

export function deleteAvailability(): Promise<void> {
  return apiRequest<void>("/account/availability", { method: "DELETE" });
}
