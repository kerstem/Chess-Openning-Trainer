// src/global.d.ts

interface Window {
    __TAURI__: {
        core: {
            invoke: <T = unknown>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
        };
        event: {
            listen: <T = unknown>(event: string, handler: (payload: T) => void) => Promise<() => void>;
        };
    };
}