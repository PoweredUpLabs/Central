fn main() {
    let config =
        slint_build::CompilerConfiguration::new().with_style("material-dark".into());
    slint_build::compile_with_config("ui/shell.slint", config)
        .expect("failed to compile ui/shell.slint with material-dark style");
}
