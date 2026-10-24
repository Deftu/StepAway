import { writable, type Writable } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import { isEnabled } from "@tauri-apps/plugin-autostart";
import type { Action } from "$lib/actions";

export interface Inhibitors {
    fullscreen: boolean;
    wakeLocks: boolean;
}

export interface AppSettings {
    timeoutMinutes: number;
    selectedAction: Action;
    isPaused: boolean;
    inhibitors: Inhibitors;
    isAutostart: boolean;
    isLoaded: boolean;
}

interface RustSettings {
    timeoutMinutes: number;
    action: Action;
    paused: boolean;
    inhibitors: Inhibitors;
}

const defaultSettings: AppSettings = {
    timeoutMinutes: 5,
    selectedAction: "sleep",
    isPaused: false,
    inhibitors: { fullscreen: true, wakeLocks: true },
    isAutostart: false,
    isLoaded: false,
};

// The slider fires on every step, and each sync rewrites the settings file.
const SYNC_DELAY_MS = 300;

export interface SettingsStore extends Writable<AppSettings> {
    load: () => Promise<void>;
}

export const supportedInhibitors = writable<Inhibitors>({
    fullscreen: false,
    wakeLocks: false,
});

function createSettingsStore(): SettingsStore {
    const { subscribe, set, update } = writable<AppSettings>(defaultSettings);
    let syncTimer: ReturnType<typeof setTimeout> | undefined;

    const syncWithRust = (state: AppSettings) => {
        if (!state.isLoaded || typeof window === "undefined") return;

        const settings: RustSettings = {
            timeoutMinutes: state.timeoutMinutes,
            action: state.selectedAction,
            paused: state.isPaused,
            inhibitors: { ...state.inhibitors },
        };

        clearTimeout(syncTimer);
        syncTimer = setTimeout(() => {
            invoke("update_settings", { settings }).catch((err) =>
                console.error("Failed to sync settings:", err)
            );
        }, SYNC_DELAY_MS);
    };

    return {
        subscribe,
        set: (value: AppSettings) => {
            set(value);
            syncWithRust(value);
        },
        update: (updater: (value: AppSettings) => AppSettings) => {
            update((currentValue) => {
                const newValue = updater(currentValue);
                syncWithRust(newValue);
                return newValue;
            });
        },
        load: async () => {
            try {
                const [savedState, supported, autostartActive] = await Promise.all([
                    invoke<RustSettings>("get_settings"),
                    invoke<Inhibitors>("get_supported_inhibitors"),
                    isEnabled(),
                ]);

                supportedInhibitors.set(supported);
                set({
                    timeoutMinutes: savedState.timeoutMinutes,
                    selectedAction: savedState.action,
                    isPaused: savedState.paused,
                    inhibitors: savedState.inhibitors,
                    isAutostart: autostartActive,
                    isLoaded: true,
                });
            } catch (err) {
                console.error("Failed to load settings.", err);
                update((s) => ({ ...s, isLoaded: true }));
            }
        },
    };
}

export function togglePause(store: SettingsStore) {
    store.update((s) => {
        s.isPaused = !s.isPaused;
        return s;
    });
}

export function toggleInhibitor(store: SettingsStore, key: keyof Inhibitors) {
    store.update((s) => {
        s.inhibitors = { ...s.inhibitors, [key]: !s.inhibitors[key] };
        return s;
    });
}

export const settings = createSettingsStore();
