type Port = (method: string, args: Record<string, unknown>) => unknown | Promise<unknown>;
export type Ports = Record<'identity' | 'clock' | 'objects' | 'records' | 'mail', Port>;
export function commands(): {version: number; commands: {name: string; path: string[]; required: string[]; access: string; mutates: boolean}[]};
export function dispatch(request: unknown, ports: Ports): Promise<Record<string, unknown>>;
