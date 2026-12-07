import { useEffect } from "react";
import { listen } from "@tauri-apps/api/event";
import type { JobView } from "../services/types";
import { useJobsStore } from "../stores/jobsStore";

export function useJobsSync() {
  useEffect(() => {
    let active = true;
    const cleanups: Array<() => void> = [];

    void useJobsStore.getState().load();

    void listen<JobView>("job://update", (event) => {
      useJobsStore.getState().upsert(event.payload);
    })
      .then((cleanup) => {
        if (active) cleanups.push(cleanup);
        else cleanup();
      })
      .catch(() => {
        // Browser-only Vite preview has no Tauri event bridge.
      });

    void listen<JobView>("job://finished", (event) => {
      useJobsStore.getState().upsert(event.payload);
    })
      .then((cleanup) => {
        if (active) cleanups.push(cleanup);
        else cleanup();
      })
      .catch(() => {
        // Browser-only Vite preview has no Tauri event bridge.
      });

    return () => {
      active = false;
      for (const cleanup of cleanups) cleanup();
    };
  }, []);
}
