import { renderHook } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { IpcProvider, useIpc } from "./IpcProvider";
import { MockClient } from "./mockClient";
import { tauriClient } from "./tauriClient";

afterEach(() => {
  vi.unstubAllEnvs();
});
it("selects the mock once per provider", () => {
  vi.stubEnv("VITE_IPC", "mock");
  const { result, rerender } = renderHook(useIpc, {
    wrapper: ({ children }) => <IpcProvider>{children}</IpcProvider>,
  });
  const client = result.current;
  expect(client).toBeInstanceOf(MockClient);
  rerender();
  expect(result.current).toBe(client);
});
it("defaults to Tauri and accepts an injected client", () => {
  vi.stubEnv("VITE_IPC", "");
  const client = new MockClient();
  expect(
    renderHook(useIpc, { wrapper: ({ children }) => <IpcProvider>{children}</IpcProvider> }).result
      .current,
  ).toBe(tauriClient);
  expect(
    renderHook(useIpc, {
      wrapper: ({ children }) => <IpcProvider client={client}>{children}</IpcProvider>,
    }).result.current,
  ).toBe(client);
});
