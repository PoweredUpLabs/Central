//! Pepper HQ and Co-Pilot plugin windows (`plugins/ai/ui/agt/`).

use slint::{ComponentHandle, LogicalSize};

slint::slint! {
    import { CentralTokens } from "apps/central-shell/ui/design-tokens.slint";
    import { CentralFonts } from "apps/central-shell/ui/central-fonts.slint";
    import { AgtBridge } from "plugins/ai/ui/agt/bridge.slint";
    export { AgtBridge }
    import { AgtCommandCenter } from "plugins/ai/ui/agt/cmd.slint";
    import { AgtObjectView } from "plugins/ai/ui/agt/obj.slint";
    import { AgtCopilotDrawer } from "plugins/ai/ui/agt/drw.slint";
    import { AgtConflictCard } from "plugins/ai/ui/agt/arb.slint";

    export component AgtWorkspaceHost inherits Window {
        title: "Central — Pepper";
        preferred-width: 1440px;
        preferred-height: 1080px;
        min-width: 1100px;
        min-height: 760px;
        background: CentralTokens.color-bg-canvas;
        default-font-family: CentralFonts.ui-family;
        default-font-size: CentralTokens.font-body-md;

        HorizontalLayout {
            spacing: 0px;
            VerticalLayout {
                horizontal-stretch: 1;
                padding: CentralTokens.spacing-md;
                spacing: CentralTokens.spacing-sm;
                HorizontalLayout {
                    spacing: CentralTokens.spacing-sm;
                    alignment: center;
                    Text {
                        text: "Central";
                        color: CentralTokens.color-text-primary;
                        font-size: CentralTokens.font-h2;
                        font-weight: 700;
                    }
                    Text {
                        text: "Pepper HQ";
                        color: CentralTokens.color-accent-pepper-ai;
                        font-size: CentralTokens.font-body-sm;
                        vertical-alignment: center;
                        horizontal-stretch: 1;
                    }
                }
                AgtConflictCard { }
                AgtCommandCenter {
                    vertical-stretch: 1;
                }
            }
            AgtObjectView {
                width: 420px;
            }
            AgtCopilotDrawer { }
        }
    }

    export component AgtCopilotHost inherits Window {
        title: "Central — Ask Pepper";
        preferred-width: 380px;
        preferred-height: 720px;
        min-width: 320px;
        min-height: 480px;
        background: CentralTokens.color-bg-canvas;
        default-font-family: CentralFonts.ui-family;

        VerticalLayout {
            padding: CentralTokens.spacing-md;
            AgtCopilotDrawer {
                width: 100%;
                height: 100%;
            }
        }
    }
}

thread_local! {
    static COPILOT_OPEN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

pub fn set_copilot_drawer_open(open: bool) {
    COPILOT_OPEN.with(|flag| flag.set(open));
}

pub fn copilot_drawer_open() -> bool {
    COPILOT_OPEN.with(|flag| flag.get())
}

pub fn show_pepper_hq() {
    let Ok(window) = AgtWorkspaceHost::new() else {
        return;
    };
    window
        .window()
        .set_size(LogicalSize::new(1440.0, 1080.0));
    window.global::<AgtBridge>().set_drawer_open(true);
    set_copilot_drawer_open(true);
    let _ = window.show();
}

pub fn show_copilot_window() {
    let Ok(window) = AgtCopilotHost::new() else {
        return;
    };
    window.global::<AgtBridge>().set_drawer_open(true);
    set_copilot_drawer_open(true);
    let _ = window.show();
}