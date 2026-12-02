//! Workspace views (RULES.md D83): which of the dock's panels, and which
//! parts within them, the window shows, kept as the default in the
//! settings and as a saved connection's own. A view hides what it does not
//! hold and nothing more: it grants nothing, and the server alone decides
//! what a session may do (D82).

use serde::{Deserialize, Serialize};

use crate::error::{Result, StudioError};

/// A workspace view, by its name.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewName {
    /// The explorer, the details, the plan viewer, the debugger, the
    /// models, the assistant and Live Sessions.
    Developer,
    /// The explorer, results' charts, the reports and the assistant.
    Analyst,
    /// Every panel and part, as Studio shows them with no view chosen.
    #[default]
    Administrator,
    /// The panels and parts the user picks.
    Custom,
}

/// A panel of the dock, or a part within one, that a view may hide; the
/// Start panel and the worksheets, with their results, are in every view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewPart {
    /// The Object Explorer.
    Explorer,
    /// The details of what is selected.
    Details,
    /// A worksheet's plan pane.
    Plan,
    /// A result's chart view.
    Charts,
    /// The explorer's reports, and a result's Save as Report.
    Reports,
    /// The routine debugger's panel.
    Debugger,
    /// The models' panels.
    Model,
    /// The assistant's panel.
    Assistant,
    /// Live Sessions' panel.
    Live,
    /// The monitor's panel.
    Monitor,
}

/// Every part a view may hide, in the order the manual lists them.
pub const VIEW_PARTS: [ViewPart; 10] = [
    ViewPart::Explorer,
    ViewPart::Details,
    ViewPart::Plan,
    ViewPart::Charts,
    ViewPart::Reports,
    ViewPart::Debugger,
    ViewPart::Model,
    ViewPart::Assistant,
    ViewPart::Live,
    ViewPart::Monitor,
];

/// Every part, Custom's panels before the user picks any.
fn every_part() -> Vec<ViewPart> {
    VIEW_PARTS.to_vec()
}

/// A workspace view chosen, and the panels Custom holds, kept whichever
/// view is chosen so Custom comes back as it was left.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkspaceView {
    /// The view.
    pub view: ViewName,
    /// The panels and parts Custom holds, each once.
    #[serde(default = "every_part")]
    pub custom_panels: Vec<ViewPart>,
}

impl Default for WorkspaceView {
    fn default() -> WorkspaceView {
        WorkspaceView { view: ViewName::default(), custom_panels: every_part() }
    }
}

impl WorkspaceView {
    /// Checks Custom's panels name each part at most once (R-SEC-6); the
    /// names themselves are checked as the file is read.
    ///
    /// # Errors
    ///
    /// SQLCODE -910, saying why.
    pub fn validate(&self) -> Result<()> {
        let mut seen = self.custom_panels.clone();
        seen.sort_unstable();
        seen.dedup();
        if seen.len() != self.custom_panels.len() {
            return Err(StudioError::misuse("[DESIGN] D83: Custom's panels name each panel once"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{VIEW_PARTS, ViewName, ViewPart, WorkspaceView};

    /// [DESIGN] D83: with no view chosen every panel is shown, as the
    /// Administrator view, and Custom begins with every panel.
    #[test]
    fn the_default_view_shows_every_panel() {
        let view = WorkspaceView::default();
        assert_eq!(view.view, ViewName::Administrator);
        assert_eq!(view.custom_panels, VIEW_PARTS);
        let read: WorkspaceView = serde_json::from_str(r#"{"view":"custom"}"#).unwrap();
        assert_eq!(read.custom_panels, VIEW_PARTS);
        view.validate().unwrap();
    }

    /// [DESIGN] D83 [RULE] R-SEC-6: a view or a panel Studio does not know
    /// is refused as it is read, and a panel named twice as it is checked.
    #[test]
    fn an_unknown_view_or_panel_is_refused() {
        assert!(serde_json::from_str::<WorkspaceView>(r#"{"view":"manager"}"#).is_err());
        assert!(serde_json::from_str::<WorkspaceView>(r#"{"view":"custom","customPanels":["grid"]}"#).is_err());
        assert!(serde_json::from_str::<WorkspaceView>(r#"{"view":"custom","panels":[]}"#).is_err());
        let twice = WorkspaceView { view: ViewName::Custom, custom_panels: vec![ViewPart::Plan, ViewPart::Plan] };
        assert_eq!(twice.validate().unwrap_err().sqlstate, "TB910");
        let none = WorkspaceView { view: ViewName::Custom, custom_panels: Vec::new() };
        none.validate().unwrap();
    }

    /// [DESIGN] D83: each view and part is written by its name in camel
    /// case, as the manual gives them.
    #[test]
    fn views_and_parts_are_written_by_name() {
        let view = WorkspaceView { view: ViewName::Analyst, custom_panels: vec![ViewPart::Explorer, ViewPart::Charts] };
        assert_eq!(serde_json::to_string(&view).unwrap(), r#"{"view":"analyst","customPanels":["explorer","charts"]}"#);
    }
}
