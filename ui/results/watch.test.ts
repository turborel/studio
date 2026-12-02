import { changesText, COMPARED_ROWS, NO_CHANGES, watchChanges, WATCH_FIRST, WATCH_INTERVALS } from "./watch";

describe("a watched query's runs compared", () => {
  it("are matched by the key, each changed cell told with the row as it was [DESIGN] D80", () => {
    const before = [
      ["1", "Ada", "10"],
      ["2", "Bob", "20"],
      ["3", "Cy", "30"],
    ];
    const after = [
      ["1", "Ada", "11"],
      ["3", "Cy", null],
      ["4", "Di", "40"],
    ];
    const changes = watchChanges(before, after, [0]);
    expect(changes.matchedBy).toBe("key");
    expect(changes.changed).toEqual([
      { row: 0, columns: [2], was: ["1", "Ada", "10"] },
      { row: 1, columns: [2], was: ["3", "Cy", "30"] },
    ]);
    expect(changes.added).toEqual([2]);
    expect(changes.gone).toEqual([["2", "Bob", "20"]]);
    expect(changesText(changes)).toBe("2 rows changed, 1 added, 1 gone");
  });

  it("are matched whole where there is no key, a changed row told gone and added, duplicates as often as both have them [DESIGN] D80", () => {
    const before = [["a"], ["a"], ["b"]];
    const after = [["a"], ["c"], ["b"]];
    const changes = watchChanges(before, after, null);
    expect(changes).toEqual({ matchedBy: "row", changed: [], added: [1], gone: [["a"]] });
    expect(changesText(changes)).toBe("1 row added, 1 gone");
  });

  it("fall back to whole rows where the key finds a row twice, or holds a null [DESIGN] D80", () => {
    expect(
      watchChanges(
        [
          ["1", "x"],
          ["1", "y"],
        ],
        [["1", "x"]],
        [0],
      ).matchedBy,
    ).toBe("row");
    expect(watchChanges([[null, "x"]], [[null, "x"]], [0]).matchedBy).toBe("row");
    expect(watchChanges([["1"]], [["1"]], []).matchedBy).toBe("row");
  });

  it("compare the first page of each run alone [DESIGN] D80 [RULE] R-SAFE-1", () => {
    const many = Array.from({ length: COMPARED_ROWS + 10 }, (_, i) => [String(i)]);
    const shifted = many.map(([n]) => [String(Number(n) + 5)]);
    const changes = watchChanges(many, shifted, [0]);
    expect(changes.added).toHaveLength(5);
    expect(changes.gone).toHaveLength(5);
    expect(changes.added.every((i) => i < COMPARED_ROWS)).toBe(true);
  });

  it("say no change where there is none, and each part only where it holds any [DESIGN] D80", () => {
    expect(changesText(NO_CHANGES)).toBe("No change");
    expect(changesText(watchChanges([["1", "a"]], [["1", "a"]], [0]))).toBe("No change");
    expect(changesText({ ...NO_CHANGES, gone: [["1"], ["2"]] })).toBe("2 rows gone");
    expect(changesText({ ...NO_CHANGES, changed: [{ row: 0, columns: [1], was: [] }] })).toBe("1 row changed");
  });

  it("are run again at intervals of a fixed list, no setting [DESIGN] D80 [RULE] R-SAFE-6", () => {
    expect(WATCH_INTERVALS).toEqual([2, 5, 10, 30, 60]);
    expect(WATCH_FIRST).toBe(5);
  });
});
