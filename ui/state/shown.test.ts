import { told } from "./actions";
import { windowShown } from "./shown";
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
});
