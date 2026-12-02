/**
 * The choice of a workspace view (RULES.md D83): the view, and, of
 * Custom, a check box of each panel and part it may hold. The settings
 * choose the default with it; a saved connection, its own, or the default.
 */
import { VIEW_PARTS, type WorkspaceView } from "../ipc/preferences";
import { useStudio } from "../state/store";
import { PART_NAMES, VIEW_NAMES, VIEWS } from "./views";

/** The value of the choice of the default, for a connection that takes it. */
const THE_DEFAULT = "";

/** What the choice is given. */
interface ViewChoiceProps {
  /** The view chosen; null where a connection takes the default. */
  readonly value: WorkspaceView | null;
  /** The view a choice begins from, Custom's panels with it: the default's. */
  readonly fallback: WorkspaceView;
  /** Whether "The default" may be chosen, as a connection may. */
  readonly ofConnection: boolean;
  readonly onChange: (view: WorkspaceView | null) => void;
}

/** The check boxes of Custom's panels. */
function CustomPanels({ view, onChange }: { view: WorkspaceView; onChange: (view: WorkspaceView) => void }) {
  return (
    <fieldset>
      <legend>The Custom view's panels</legend>
      {VIEW_PARTS.map((part) => (
        <label key={part} className="check">
          <input
            type="checkbox"
            checked={view.customPanels.includes(part)}
            onChange={(e) => {
              const customPanels = VIEW_PARTS.filter((p) =>
                p === part ? e.target.checked : view.customPanels.includes(p),
              );
              onChange({ ...view, customPanels });
            }}
          />
          <span>{PART_NAMES[part]}</span>
        </label>
      ))}
    </fieldset>
  );
}

/** The choice of a workspace view, and of Custom's panels where Custom is chosen. */
export function ViewChoice({ value, fallback, ofConnection, onChange }: ViewChoiceProps) {
  const chosen = value ?? fallback;
  return (
    <>
      <label className="field">
        <span>{ofConnection ? "Workspace view" : "Default workspace view"}</span>
        <select
          value={value === null ? THE_DEFAULT : value.view}
          onChange={(e) => {
            const view = VIEWS.find((v) => v === e.target.value);
            onChange(view === undefined ? null : { ...chosen, view });
          }}
        >
          {ofConnection && <option value={THE_DEFAULT}>The default ({VIEW_NAMES[fallback.view]})</option>}
          {VIEWS.map((v) => (
            <option key={v} value={v}>
              {VIEW_NAMES[v]}
            </option>
          ))}
        </select>
      </label>
      {value?.view === "custom" && <CustomPanels view={value} onChange={onChange} />}
    </>
  );
}

/** A saved connection's own workspace view, or the default, which it begins from. */
export function ConnectionView(props: { value: WorkspaceView | null; onChange: (view: WorkspaceView | null) => void }) {
  const fallback = useStudio((s) => s.settings.workspaceView);
  return <ViewChoice value={props.value} fallback={fallback} ofConnection onChange={props.onChange} />;
}
