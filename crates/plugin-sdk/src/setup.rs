//! Setup modals (`CVS.PNL.030`, CNTRL-F-050): a panel the shell shows in a centred modal with
//! steps and a Back, Next, Cancel and Done footer. Small plugins that need a setup (a bank, an
//! account, a key) reuse it instead of drawing their own window.
//!
//! A setup panel is an ordinary panel. Two kinds of node tell the shell how to frame it:
//!
//! - one step node, id `CVS.PNL.030.001.DSK@step:<n>/<total>`, whose text is the step's name;
//! - footer buttons, id `CVS.PNL.030.201.DSK@<back|next|cancel|done>`.
//!
//! The shell draws the step in the header and the footer buttons in the footer, and the rest
//! in the body. Before a footer press it sends each changed text field as `Submitted`, so the
//! plugin has what was typed. Cancel always closes the modal; the plugin gets the press so it
//! can throw its draft away. Done closes the modal unless the plugin opened another panel.

use crate::{NodeKind, PanelView};

/// The modal frame; the step node's id starts with it.
pub const FRAME: &str = "CVS.PNL.030.001.DSK";
/// The footer; footer buttons' ids start with it.
pub const FOOTER: &str = "CVS.PNL.030.201.DSK";

/// A footer button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Footer {
    Back,
    Next,
    Cancel,
    Done,
}

impl Footer {
    pub fn key(self) -> &'static str {
        match self {
            Footer::Back => "back",
            Footer::Next => "next",
            Footer::Cancel => "cancel",
            Footer::Done => "done",
        }
    }

    /// The footer button a node id names, if any.
    pub fn from_node_id(node_id: &str) -> Option<Self> {
        match node_id.strip_prefix(FOOTER)?.strip_prefix('@')? {
            "back" => Some(Footer::Back),
            "next" => Some(Footer::Next),
            "cancel" => Some(Footer::Cancel),
            "done" => Some(Footer::Done),
            _ => None,
        }
    }

    pub fn node_id(self) -> String {
        format!("{FOOTER}@{}", self.key())
    }
}

/// `(step, total)` from a step node's id.
pub fn parse_step(node_id: &str) -> Option<(u32, u32)> {
    let rest = node_id.strip_prefix(FRAME)?.strip_prefix("@step:")?;
    let (n, total) = rest.split_once('/')?;
    Some((n.parse().ok()?, total.parse().ok()?))
}

impl PanelView {
    /// Marks this view as step `n` of `total` of a setup modal.
    pub fn step(self, n: u32, total: u32, name: impl Into<String>) -> Self {
        self.node(
            format!("{FRAME}@step:{n}/{total}"),
            NodeKind::Text { text: name.into() },
        )
    }

    /// Adds a footer button.
    pub fn footer(self, button: Footer, label: impl Into<String>, primary: bool) -> Self {
        self.node(
            button.node_id(),
            NodeKind::Button {
                label: label.into(),
                primary,
            },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_and_footer_ids_round_trip() {
        let v = PanelView::new("Setup")
            .step(2, 3, "Log in")
            .footer(Footer::Next, "Next", true);
        assert_eq!(parse_step(&v.nodes[0].id), Some((2, 3)));
        assert_eq!(Footer::from_node_id(&v.nodes[1].id), Some(Footer::Next));
        assert_eq!(Footer::from_node_id("CVS.PNL.030.201.DSK@nope"), None);
        assert_eq!(parse_step("PLG.BNK.410.001.DSK@step:1/2"), None);
    }
}
