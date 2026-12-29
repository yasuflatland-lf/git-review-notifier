// @ts-expect-error Node globals must stay unavailable in the webview.
export type NodeProcess = typeof process;
