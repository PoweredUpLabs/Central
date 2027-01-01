// Opens the shell for bento tests with dashboard routing wired like production.

pub fn new_bento_shell() -> central_shell::CentralShell {
    let window = central_shell::CentralShell::new().expect("shell window");
    central_shell::dashboard::wire_dashboard_routing(&window);
    window
}