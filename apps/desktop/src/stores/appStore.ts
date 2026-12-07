import { create } from "zustand";

export type Theme = "dark" | "light";
export type Language = "es" | "en";

interface AppState {
  theme: Theme;
  language: Language;
  selectedDeviceId: string | null;
  firmwarePath: string | null;
  setTheme: (theme: Theme) => void;
  setLanguage: (language: Language) => void;
  selectDevice: (id: string | null) => void;
  setFirmwarePath: (path: string | null) => void;
}

const storedTheme = localStorage.getItem("deviceforge.theme");
const storedLanguage = localStorage.getItem("deviceforge.language");

export const useAppStore = create<AppState>((set) => ({
  theme: storedTheme === "light" ? "light" : "dark",
  language: storedLanguage === "en" ? "en" : "es",
  selectedDeviceId: null,
  firmwarePath: null,
  setTheme: (theme) => {
    localStorage.setItem("deviceforge.theme", theme);
    set({ theme });
  },
  setLanguage: (language) => {
    localStorage.setItem("deviceforge.language", language);
    set({ language });
  },
  selectDevice: (selectedDeviceId) => set({ selectedDeviceId }),
  setFirmwarePath: (firmwarePath) => set({ firmwarePath }),
}));
