export type ServiceHealth = "unknown" | "ok" | "down";

export interface ServiceStatus {
  id: "second-brain" | "drive" | "reminder";
  label: string;
  health: ServiceHealth;
}

export function anyServiceDown(services: readonly ServiceStatus[]): boolean {
  return services.some((service) => service.health === "down");
}
