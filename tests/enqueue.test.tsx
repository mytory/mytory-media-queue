// @vitest-environment jsdom
import { afterEach, expect, test, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import App from "../src/App";

const enqueue = vi.hoisted(() => vi.fn());
vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (command: string, args: unknown) => {
    if (command === "enqueue_downloads") return enqueue(args);
    if (command === "default_download_destination") return "/downloads";
    if (command === "list_downloads") return [];
    if (command === "get_download_concurrency") return 3;
    return null;
  },
}));

afterEach(() => {
  cleanup();
  enqueue.mockReset();
});

async function pasteUrl() {
  const user = userEvent.setup();
  render(<App />);
  const input = screen.getByRole("textbox", { name: "미디어 URL" });
  await user.click(input);
  await user.paste("https://example.test/one");
  return { user, input, button: screen.getByRole("button", { name: /대기열에 추가/ }) };
}

test("URL을 붙여넣고 버튼을 누르면 포커스를 유지하고 놓을 때 한 번만 추가한다", async () => {
  const { user, input, button } = await pasteUrl();
  await user.pointer({ target: button, keys: "[MouseLeft>]" });
  expect(document.activeElement === input).toBe(true);
  expect(enqueue).not.toHaveBeenCalled();
  await user.pointer({ target: button, keys: "[/MouseLeft]" });
  expect(enqueue).toHaveBeenCalledTimes(1);
});

test("버튼 밖에서 마우스를 놓으면 추가하지 않는다", async () => {
  const { user, input, button } = await pasteUrl();
  await user.pointer([
    { target: button, keys: "[MouseLeft>]" },
    { target: input, keys: "[/MouseLeft]" },
  ]);
  expect(enqueue).not.toHaveBeenCalled();
});
