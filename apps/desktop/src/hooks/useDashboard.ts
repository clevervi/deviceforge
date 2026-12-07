import { useCallback, useEffect, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api } from "../services/api";
import type { DashboardData } from "../services/types";

export function useDashboard() {
  const [data, setData] = useState<DashboardData | null>(null);
  const [loading, setLoading] = useState(true);
  const [refreshing, setRefreshing] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const refresh = useCallback(async () => {
    setRefreshing(true);
    try {
      const dashboard = await api.getDashboard();
      setData(dashboard);
      setError(null);
    } catch (caught) {
      setError(String(caught));
    } finally {
      setLoading(false);
      setRefreshing(false);
    }
  }, []);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    void refresh();
    void listen("devices://changed", () => {
      void refresh();
    })
      .then((cleanup) => {
        if (active) unlisten = cleanup;
        else cleanup();
      })
      .catch(() => {
        // Browser-only Vite preview has no Tauri event bridge.
      });

    return () => {
      active = false;
      unlisten?.();
    };
  }, [refresh]);

  return { data, loading, refreshing, error, refresh };
}
