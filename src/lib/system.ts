import { get } from "svelte/store";
import { invoke } from "@tauri-apps/api/core";
import { enable, disable } from "@tauri-apps/plugin-autostart";
import type { Action } from "$lib/actions";
import type { SettingsStore } from "$lib/settings";

export function performAction(action: Action) {
    invoke("perform_action", { action }).catch((err) =>
        console.error(`Failed to perform ${action}:`, err)
    );
}

export async function toggleAutoStart(store: SettingsStore) {
    try {
        const settings = get(store);
        if (settings.isAutostart) {
            await disable();
            settings.isAutostart = false;
        } else {
            await enable();
            settings.isAutostart = true;
        }

        store.set(settings);
    } catch (err) {
        console.error("Failed to toggle autostart:", err);
    }
}
