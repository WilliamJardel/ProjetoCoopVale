import { invoke } from "@tauri-apps/api/core";

export const dashboardService = {
  getSummary: () => invoke("get_dashboard_summary"),
};
