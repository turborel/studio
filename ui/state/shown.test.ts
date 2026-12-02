import { told } from "./actions";
import { HIDDEN_SECONDS, readEvery, windowShown } from "./shown";
import { Store } from "./store";

/** Sets the page's visibility, as the webview tells it. */
function page(visibility: "visible" | "hidden"): void {
  Object.defineProperty(document, "visibilityState", { configurable: true, get: () => visibility });
}

describe("the window shown", () => {
  afterEach(() => {
    page("visible");
  });

  it("is not shown while the backend tells it minimised or hidden, nor while its page is hidden [DESIGN] D81", () => {
    const store = new Store();
    expect(windowShown(store)).toBe(true);
    told(store, { kind: "window", shown: false });
    expect(windowShown(store)).toBe(false);
    told(store, { kind: "window", shown: true });
    expect(windowShown(store)).toBe(true);
    page("hidden");
    expect(windowShown(store)).toBe(false);
  });

  it("reads a view at least each 10 seconds while the window is not shown, as chosen while it is, never if never [DESIGN] D81", () => {
    expect(readEvery(1, true)).toBe(1);
    expect(readEvery(1, false)).toBe(HIDDEN_SECONDS);
    expect(readEvery(30, false)).toBe(30);
    expect(readEvery(0, false)).toBe(0);
  });
});
