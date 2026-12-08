import { mockIPC } from "@tauri-apps/api/mocks";
import { appInfo } from "./commands";

describe("the commands", () => {
  it("asks the backend for app_info and gives its answer [DESIGN] D1", async () => {
    const asked: string[] = [];
    mockIPC((command) => {
      asked.push(command);
      return { version: "0.1.0", turborelCommit: "c361187de7c95cf70cc3c0dcfac5a8509cf1a713", home: "/home/ann" };
    });
    await expect(appInfo()).resolves.toEqual({
      version: "0.1.0",
      turborelCommit: "c361187de7c95cf70cc3c0dcfac5a8509cf1a713",
      home: "/home/ann",
    });
    expect(asked).toEqual(["app_info"]);
  });
});
