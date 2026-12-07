import { create } from "zustand";
import { api } from "../services/api";
import type { JobView } from "../services/types";

interface JobsState {
  jobs: JobView[];
  loaded: boolean;
  error: string | null;
  load: () => Promise<void>;
  upsert: (job: JobView) => void;
  cancel: (id: string) => Promise<boolean>;
}

export const useJobsStore = create<JobsState>((set) => ({
  jobs: [],
  loaded: false,
  error: null,
  load: async () => {
    try {
      const jobs = await api.listJobs();
      set({ jobs, loaded: true, error: null });
    } catch (error) {
      set({ loaded: true, error: String(error) });
    }
  },
  upsert: (job) =>
    set((state) => {
      const jobs = state.jobs.filter((candidate) => candidate.id !== job.id);
      jobs.push(job);
      jobs.sort((left, right) => right.created_at - left.created_at);
      return { jobs: jobs.slice(0, 100) };
    }),
  cancel: async (id) => api.cancelJob(id),
}));
