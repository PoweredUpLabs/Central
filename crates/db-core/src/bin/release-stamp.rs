//! CLI wrapper for [`db_core::release_stamp`] (used by `scripts/release.sh`).

use std::env;
use std::process::ExitCode;

use db_core::release_stamp::{production_traceability_note, validate_release_tag, ReleaseChannel};

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(cmd) = args.next() else {
        eprintln!("usage: release-stamp validate --channel <staging|dev|production> --stamp <tag> [--build-stamp <vYY.MM.DDbX>]");
        eprintln!(
            "       release-stamp gh-tag   --channel <...> --stamp <tag> [--build-stamp <...>]"
        );
        eprintln!("       release-stamp trace-note --build-stamp <vYY.MM.DDbX>");
        return ExitCode::from(2);
    };
    let mut channel = ReleaseChannel::Staging;
    let mut stamp = String::new();
    let mut build_stamp = None;
    let mut iter = args;
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--channel" => {
                channel = ReleaseChannel::parse(
                    &iter
                        .next()
                        .unwrap_or_else(|| usage("missing --channel value")),
                );
            }
            "--stamp" => {
                stamp = iter
                    .next()
                    .unwrap_or_else(|| usage("missing --stamp value"));
            }
            "--build-stamp" => {
                build_stamp = Some(
                    iter.next()
                        .unwrap_or_else(|| usage("missing --build-stamp value")),
                );
            }
            other => usage(&format!("unknown argument: {other}")),
        }
    }
    match cmd.as_str() {
        "validate" => match validate_release_tag(channel, &stamp, build_stamp.as_deref()) {
            Ok(_) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("release-stamp: {e}");
                ExitCode::from(1)
            }
        },
        "gh-tag" => match validate_release_tag(channel, &stamp, build_stamp.as_deref()) {
            Ok(v) => {
                println!("{}", v.gh_tag);
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("release-stamp: {e}");
                ExitCode::from(1)
            }
        },
        "trace-note" => {
            let bs = build_stamp.unwrap_or_else(|| usage("trace-note requires --build-stamp"));
            println!("{}", production_traceability_note(&bs));
            ExitCode::SUCCESS
        }
        _ => usage(&format!("unknown command: {cmd}")),
    }
}

fn usage(msg: &str) -> ! {
    eprintln!("release-stamp: {msg}");
    std::process::exit(2);
}
