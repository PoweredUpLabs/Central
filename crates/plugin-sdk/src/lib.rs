//! Central plugin SDK.
//!
//! A plugin is one crate with a `plugin.toml` at its root (see [`Manifest`]) and a type that
//! implements [`Plugin`]. It ends with:
//!
//! ```ignore
//! central_plugin_sdk::export_plugin!(MyPlugin::new);
//! ```
//!
//! which embeds `plugin.toml`, checks it against the crate's name and version, and exports
//! `pub fn central_plugin() -> Box<dyn Plugin>` plus `pub fn plugin_manifest() -> &'static Manifest`.
//!
//! The SDK depends on no Central crate, so community plugins never link Central internals.
//! With the `host` feature it also carries the registry Central's shell uses ([`registry`]).

mod local_runtime;
mod manifest;
mod seams;

#[cfg(feature = "host")]
pub mod registry;
pub mod setup;

pub use local_runtime::{
    ContributedLocalRuntime, ContributedModel, ContributedProviderApi, ContributedRuntimeEndpoint,
    ContributedRuntimeHealth,
};
pub use manifest::{
    default_install_warning, effective_default_installed, effective_tier, is_compatible, is_kebab,
    sdk_label, Category, Contributes, Manifest, ManifestError, ManifestWarning, Permissions,
    PluginInfo, Requires, Tier, TierProof, FIRST_PARTY_PREFIX,
};
pub use seams::*;

pub use semver;
pub use serde_json;

/// This SDK's version. A plugin loads only when its `sdk` requirement matches it.
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// [`SDK_VERSION`] parsed.
pub fn sdk_version() -> semver::Version {
    semver::Version::parse(SDK_VERSION).expect("SDK version is SemVer")
}

/// Used by [`export_plugin!`]. Parses an embedded `plugin.toml` and checks it against the
/// crate's Cargo name and version.
#[doc(hidden)]
pub fn __load_embedded_manifest(toml: &str, cargo_name: &str, cargo_version: &str) -> Manifest {
    let (manifest, _warnings) = Manifest::from_toml(toml)
        .unwrap_or_else(|e| panic!("plugin.toml of `{cargo_name}` does not load: {e}"));
    assert!(
        manifest.plugin.id == cargo_name,
        "plugin.toml id `{}` must equal the Cargo package name `{cargo_name}`",
        manifest.plugin.id
    );
    assert!(
        manifest.plugin.version.to_string() == cargo_version,
        "plugin.toml version `{}` of `{cargo_name}` must equal the Cargo version `{cargo_version}`",
        manifest.plugin.version
    );
    manifest
}

/// Exports a plugin. Pass a constructor (`MyPlugin::new`). Implement
/// [`Plugin::manifest`] by returning `plugin_manifest()`, which this macro defines.
#[macro_export]
macro_rules! export_plugin {
    ($ctor:path) => {
        /// This plugin's `plugin.toml`, embedded and checked at first use.
        pub fn plugin_manifest() -> &'static $crate::Manifest {
            static MANIFEST: ::std::sync::OnceLock<$crate::Manifest> = ::std::sync::OnceLock::new();
            MANIFEST.get_or_init(|| {
                $crate::__load_embedded_manifest(
                    include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.toml")),
                    env!("CARGO_PKG_NAME"),
                    env!("CARGO_PKG_VERSION"),
                )
            })
        }

        /// Entry point Central's shell calls to load this plugin.
        pub fn central_plugin() -> ::std::boxed::Box<dyn $crate::Plugin> {
            let _ = plugin_manifest();
            ::std::boxed::Box::new($ctor())
        }
    };
}
