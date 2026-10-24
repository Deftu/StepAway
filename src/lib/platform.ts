export type Platform = "windows" | "macos" | "linux";

function detectPlatform(): Platform {
    if (typeof navigator === "undefined") return "windows";

    const userAgent = navigator.userAgent;
    if (userAgent.includes("Mac")) return "macos";
    if (userAgent.includes("Windows")) return "windows";
    return "linux";
}

export const platform = detectPlatform();
