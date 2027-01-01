//! Side-by-side preview binary for the 12 Pass 1 Slint screens in PR #846.

use central_shell::OverhaulDemoWindow;
use slint::ComponentHandle;

fn main() -> Result<(), slint::PlatformError> {
    let window = OverhaulDemoWindow::new()?;
    window.run()
}
