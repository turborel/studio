/**
 * The activity timeline (RULES.md D76): small charts on one time scale,
 * each of one measure and one axis: statements per second, sessions
 * running and waiting by kind, transactions and rows per second. A second
 * is chosen by a click on any chart or by the slider below them, on the
 * keyboard; each chart says its value at the second chosen in text, a
 * legend names its series, and a table view gives every value as text. A
 * measure the server does not give is said, not drawn.
 */
import { type MouseEvent, useState } from "react";
import type { Point, Sources } from "../ipc/activity";
import { compact, ticks } from "../results/chart";
import { perSecond } from "./state";

/** A measure of a point, and its name. */
interface Measure {
  readonly name: string;
  readonly value: (p: Point) => number | null;
}

/** A chart: its title, its measures, all of one unit, or why it is not drawn. */
export interface Panel {
  readonly title: string;
  readonly measures: readonly Measure[];
  readonly missing: string | null;
}

/** The drawing's size, in its own units, scaled to its pane; the room for the scale's ticks, and air above. */
const WIDTH = 720;
const HEIGHT = 110;
const LEFT = 48;
const TOP = 8;
const BOTTOM = 4;
/** The most ticks of a chart's scale. */
const TICKS = 3;
/** The seconds the table view shows either side of the second chosen. */
const TABLE_SECONDS = 30;

/** The charts of a recording, by what its server lets it read. */
export function panels(sources: Sources): readonly Panel[] {
  const rate = (of: (p: Point) => number | null) => (p: Point) => perSecond(of(p), p.intervalMs);
  const owner = "Only the database's owner, or a holder of the role MONITOR, sees the server's counts.";
  return [
    { title: "Statements per second", measures: [{ name: "Statements", value: rate((p) => p.calls) }], missing: null },
    {
      title: "Sessions",
      measures: [
        { name: "Running", value: (p) => (p.sessions ? p.running : null) },
        { name: "Waiting on a lock", value: (p) => (p.sessions ? p.waitingLock : null) },
        { name: "Waiting on I/O", value: (p) => (p.sessions ? p.waitingIo : null) },
        { name: "Waiting for a worker", value: (p) => (p.sessions ? p.waitingWorker : null) },
      ],
      missing: sources.sessions ? null : "An embedded database has no sessions to count.",
    },
    {
      title: "Transactions per second",
      measures: [
        { name: "Committed", value: rate((p) => p.committed) },
        { name: "Rolled back", value: rate((p) => p.rolledBack) },
      ],
      missing: sources.server ? null : owner,
    },
    {
      title: "Rows per second",
      measures: [
        { name: "Read", value: rate((p) => p.rowsRead) },
        { name: "Written", value: rate((p) => p.rowsWritten) },
      ],
      missing: !sources.server
        ? owner
        : sources.rows
          ? null
          : "Needs a newer server: this one does not count the rows read and written.",
    },
  ];
}

/** A value as the timeline writes it, or a dash of none. */
export function written(value: number | null): string {
  return value === null ? "–" : compact(Math.round(value * 10) / 10);
}

/** A point's time, as the clock shows it. */
export function clock(at: number): string {
  return new Date(at).toLocaleTimeString();
}

/** The colour of series `i`, the theme's, in their fixed order. */
function colour(i: number): string {
  return `var(--series${String(i + 1)})`;
}

/** The path of `measure` over `points`, broken where it has no value. */
function path(points: readonly Point[], measure: Measure, x: (at: number) => number, y: (v: number) => number): string {
  let d = "";
  let pen = false;
  for (const p of points) {
    const v = measure.value(p);
    if (v === null) {
      pen = false;
      continue;
    }
    d += `${pen ? "L" : "M"}${x(p.at).toFixed(1)},${y(v).toFixed(1)}`;
    pen = true;
  }
  return d;
}

/** The scales of `panel` over `points`: x of a time, y of a value, and the value ticks. */
function scales(panel: Panel, points: readonly Point[]) {
  const first = points[0]?.at ?? 0;
  const span = Math.max((points[points.length - 1]?.at ?? 0) - first, 1);
  const values = points.flatMap((p) => panel.measures.map((m) => m.value(p) ?? 0));
  const top = ticks(0, Math.max(1, ...values), TICKS);
  const high = top[top.length - 1] ?? 1;
  return {
    x: (at: number) => LEFT + ((at - first) / span) * (WIDTH - LEFT),
    y: (v: number) => HEIGHT - BOTTOM - (v / high) * (HEIGHT - BOTTOM - TOP),
    ticks: top,
    at: (px: number) => first + ((px - LEFT) / (WIDTH - LEFT)) * span,
  };
}

/** The point nearest `at`. */
export function nearest(points: readonly Point[], at: number): Point | null {
  let best: Point | null = null;
  for (const p of points) {
    if (best === null || Math.abs(p.at - at) < Math.abs(best.at - at)) {
      best = p;
    }
  }
  return best;
}

/** A chart's legend, of two series or more. */
function ChartLegend({ panel }: { readonly panel: Panel }) {
  if (panel.measures.length < 2) {
    return null;
  }
  return (
    <ul className="chart-legend">
      {panel.measures.map((m, i) => (
        <li key={m.name}>
          <span className="chart-swatch" style={{ background: colour(i) }} />
          {m.name}
        </li>
      ))}
    </ul>
  );
}

/** A chart's drawing: its scale, its lines, and the second chosen marked; a click chooses the second nearest. */
function Drawing(props: {
  readonly panel: Panel;
  readonly points: readonly Point[];
  readonly chosen: Point | null;
  readonly said: string;
  readonly onChoose: (at: number) => void;
}) {
  const { panel, points, chosen } = props;
  const s = scales(panel, points);
  const clicked = (e: MouseEvent<SVGSVGElement>) => {
    const box = e.currentTarget.getBoundingClientRect();
    const found = nearest(points, s.at(((e.clientX - box.left) / Math.max(box.width, 1)) * WIDTH));
    if (found !== null) {
      props.onChoose(found.at);
    }
  };
  return (
    <svg
      className="chart"
      viewBox={`0 0 ${String(WIDTH)} ${String(HEIGHT)}`}
      role="img"
      aria-label={`${panel.title}: ${props.said}`}
      onClick={clicked}
    >
      {s.ticks.map((t) => (
        <g key={t}>
          <line className="chart-grid" x1={LEFT} x2={WIDTH} y1={s.y(t)} y2={s.y(t)} />
          <text className="chart-tick" x={LEFT - 6} y={s.y(t) + 4} textAnchor="end">
            {compact(t)}
          </text>
        </g>
      ))}
      {panel.measures.map((m, i) => (
        <path
          key={m.name}
          d={path(points, m, s.x, s.y)}
          fill="none"
          stroke={colour(i)}
          strokeWidth={2}
          strokeLinejoin="round"
        />
      ))}
      {chosen !== null && (
        <line className="activity-chosen" x1={s.x(chosen.at)} x2={s.x(chosen.at)} y1={TOP} y2={HEIGHT - BOTTOM} />
      )}
    </svg>
  );
}

/** One chart: its title and its values at the second chosen as text, its legend, and its drawing. */
function Chart(props: {
  readonly panel: Panel;
  readonly points: readonly Point[];
  readonly chosen: Point | null;
  readonly onChoose: (at: number) => void;
}) {
  const { panel, chosen } = props;
  const said = panel.measures.map((m) => `${m.name} ${written(chosen === null ? null : m.value(chosen))}`).join(", ");
  return (
    <figure className="activity-chart">
      <figcaption>
        <strong>{panel.title}</strong>
        {chosen !== null && (
          <span className="activity-said">
            {" "}
            at {clock(chosen.at)}: {said}
          </span>
        )}
      </figcaption>
      <ChartLegend panel={panel} />
      <Drawing {...props} said={said} />
    </figure>
  );
}

/** The table view: the seconds about the one chosen, each measure as text. */
function Table({
  panels: shown,
  points,
  chosen,
}: {
  readonly panels: readonly Panel[];
  readonly points: readonly Point[];
  readonly chosen: Point | null;
}) {
  const centre = chosen === null ? points.length - 1 : points.findIndex((p) => p.at === chosen.at);
  const rows = points.slice(Math.max(0, centre - TABLE_SECONDS), centre + TABLE_SECONDS + 1);
  const measures = shown
    .filter((p) => p.missing === null)
    .flatMap((p) => p.measures.map((m) => ({ ...m, name: `${p.title}: ${m.name}` })));
  return (
    <div className="monitor-table">
      <table className="details-table" aria-label="The timeline as a table">
        <thead>
          <tr>
            <th scope="col">Time</th>
            {measures.map((m) => (
              <th key={m.name} scope="col">
                {m.name}
              </th>
            ))}
          </tr>
        </thead>
        <tbody>
          {rows.map((p) => (
            <tr key={p.at} aria-current={p.at === chosen?.at ? "true" : undefined}>
              <th scope="row">{clock(p.at)}</th>
              {measures.map((m) => (
                <td key={m.name}>{written(m.value(p))}</td>
              ))}
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}

/** The slider of the second shown, on the keyboard as by the pointer, its value said as the time. */
function Scrub(props: {
  readonly points: readonly Point[];
  readonly chosen: Point | null;
  readonly onChoose: (at: number) => void;
}) {
  const { points, chosen } = props;
  const index = chosen === null ? points.length - 1 : points.findIndex((p) => p.at === chosen.at);
  return (
    <label className="field">
      <span>Second shown</span>
      <input
        type="range"
        min={0}
        max={Math.max(points.length - 1, 0)}
        value={Math.max(index, 0)}
        aria-valuetext={chosen === null ? "none" : clock(chosen.at)}
        onChange={(e) => {
          const p = points[Number(e.target.value)];
          if (p !== undefined) {
            props.onChoose(p.at);
          }
        }}
      />
    </label>
  );
}

/** The timeline of `points`: the charts `sources` allow, the second `chosen` marked, chosen again by a click or the slider. */
export function Timeline(props: {
  readonly points: readonly Point[];
  readonly sources: Sources;
  readonly chosen: Point | null;
  readonly onChoose: (at: number) => void;
}) {
  const { points, chosen } = props;
  const [asTable, setAsTable] = useState(false);
  const shown = panels(props.sources);
  return (
    <section className="activity-timeline" aria-label="Timeline">
      <div className="activity-scrub">
        <Scrub points={points} chosen={chosen} onChoose={props.onChoose} />
        <button
          type="button"
          aria-pressed={asTable}
          onClick={() => {
            setAsTable(!asTable);
          }}
        >
          Show as Table
        </button>
      </div>
      {asTable ? (
        <Table panels={shown} points={points} chosen={chosen} />
      ) : (
        shown.map((panel) =>
          panel.missing === null ? (
            <Chart key={panel.title} panel={panel} points={points} chosen={chosen} onChoose={props.onChoose} />
          ) : (
            <p key={panel.title} className="hint">
              <strong>{panel.title}</strong>: {panel.missing}
            </p>
          ),
        )
      )}
    </section>
  );
}
