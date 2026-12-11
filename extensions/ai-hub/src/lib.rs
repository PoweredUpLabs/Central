//! Central's optional AI plugin crate (`PLG.AIX`, proposed in CNTRL-F-028 / #187).
//!
//! Everything AI lives here so the core app builds and runs with none of it.
//! The shell links this crate only with its `ai` cargo feature.
//!
//! * [`mcp`]: Central's MCP server for outside agents (`AGT.CMD.010.*.MCP`),
//!   mounted on the loopback local API at `POST /mcp`, plus the `central-mcp`
//!   stdio bridge binary.

pub mod agent;
pub mod mcp;
