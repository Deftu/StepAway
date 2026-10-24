export type Action = "sleep" | "lock" | "lock_and_sleep" | "suspend" | "shutdown";

export const actionOptions: { value: Action; label: string }[] = [
    { value: "sleep", label: "Sleep Displays" },
    { value: "lock", label: "Lock OS" },
    { value: "lock_and_sleep", label: "Lock OS & Sleep Displays" },
    { value: "suspend", label: "Suspend System" },
    { value: "shutdown", label: "Shutdown System" },
];

export const warningVerbs: Record<Action, string> = {
    sleep: "Sleeping displays",
    lock: "Locking",
    lock_and_sleep: "Locking",
    suspend: "Suspending",
    shutdown: "Shutting down",
};
