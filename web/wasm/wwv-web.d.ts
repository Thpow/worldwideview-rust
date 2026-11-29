/* tslint:disable */
/* eslint-disable */

export function addFloatingStream(id: string, stream_url: string, is_iframe: boolean, label: string): void;

export function agentAction(action: any): void;

export function currentTimeMillis(): number;

export function feedbackAddScreenshot(data_url: string): void;

export function globeReady(): void;

export function hostStateJson(): any;

export function hoverEntity(key: string, x: number, y: number): void;

export function isPlaybackMode(): boolean;

export function layerEnabled(plugin_id: string): boolean;

export function layerEntitiesJson(plugin_id: string): any;

export function pluginDataUpdate(plugin_id: string, entities: any): void;

export function pluginError(plugin_id: string, message: string): void;

export function pluginSettingsJson(plugin_id: string): string;

export function removeFloatingStream(id: string): void;

export function resolveEngineUrl(plugin_id: string): string;

export function selectEntity(key: string): void;

export function setLayerFetchedAt(plugin_id: string, fetched_at: string): void;

export function setMapBaseLayer(layer: string): void;

export function setMapFallback(layer: string): void;

export function setMapFallbackIfBaseLayer(expected_base: string, fallback: string): void;

export function setPollingInterval(plugin_id: string, interval_ms: number): void;

export function start(): void;

export function updateCamera(lat: number, lon: number, altitude: number, heading: number, pitch: number, roll: number): void;

export function updateFloatingStream(id: string, position: any, size: any): void;

export function updateFps(fps: number): void;

export function updatePluginSettings(plugin_id: string, settings: any): void;

export function updateSeederHealth(plugin_id: string, health: any): void;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly addFloatingStream: (a: number, b: number, c: number, d: number, e: number, f: number, g: number) => void;
    readonly agentAction: (a: any) => void;
    readonly currentTimeMillis: () => number;
    readonly feedbackAddScreenshot: (a: number, b: number) => void;
    readonly globeReady: () => void;
    readonly hostStateJson: () => any;
    readonly hoverEntity: (a: number, b: number, c: number, d: number) => void;
    readonly isPlaybackMode: () => number;
    readonly layerEnabled: (a: number, b: number) => number;
    readonly layerEntitiesJson: (a: number, b: number) => any;
    readonly pluginDataUpdate: (a: number, b: number, c: any) => void;
    readonly pluginError: (a: number, b: number, c: number, d: number) => void;
    readonly pluginSettingsJson: (a: number, b: number, c: number) => void;
    readonly removeFloatingStream: (a: number, b: number) => void;
    readonly resolveEngineUrl: (a: number, b: number, c: number) => void;
    readonly selectEntity: (a: number, b: number) => void;
    readonly setLayerFetchedAt: (a: number, b: number, c: number, d: number) => void;
    readonly setMapBaseLayer: (a: number, b: number) => void;
    readonly setMapFallback: (a: number, b: number) => void;
    readonly setMapFallbackIfBaseLayer: (a: number, b: number, c: number, d: number) => void;
    readonly setPollingInterval: (a: number, b: number, c: number) => void;
    readonly start: () => void;
    readonly updateCamera: (a: number, b: number, c: number, d: number, e: number, f: number) => void;
    readonly updateFloatingStream: (a: number, b: number, c: any, d: any) => void;
    readonly updateFps: (a: number) => void;
    readonly updatePluginSettings: (a: number, b: number, c: any) => void;
    readonly updateSeederHealth: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_2662: (a: number, b: number, c: number, d: any) => void;
    readonly __wasm_bindgen_func_elem_548: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_548_29: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_548_30: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_548_31: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_548_32: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_548_33: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_548_34: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_548_35: (a: number, b: number, c: any) => void;
    readonly __wasm_bindgen_func_elem_557: (a: number, b: number) => void;
    readonly __wbindgen_export: (a: number, b: number) => number;
    readonly __wbindgen_export2: (a: number, b: number, c: number, d: number) => number;
    readonly __wbindgen_export3: (a: number, b: number, c: number) => void;
    readonly __wbindgen_export4: () => number;
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_export5: (a: number) => void;
    readonly __wbindgen_export6: (a: number, b: number) => void;
    readonly __wbindgen_add_to_stack_pointer: (a: number) => number;
    readonly __wbindgen_export7: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
