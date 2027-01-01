/** Central landing page — download URLs and release label (one-line swaps). */
/** Fallback when a direct download URL is missing. */
const RELEASES_PAGE = "https://github.com/PoweredUpLabs/Central/releases";

const DOWNLOADS = {
  windows: "https://github.com/PoweredUpLabs/Central/releases/download/v26.12.31b1/Central-v26.12.31b1-INSTALL-win11-x64.exe",
  linux: {
    arch: {
      url: "https://github.com/PoweredUpLabs/Central/releases/download/v26.12.31b1/Central-v26.12.31b1-INSTALL-pacman.pkg.tar.zst",
      available: true,
    },
    deb: {
      url: "https://github.com/PoweredUpLabs/Central/releases/download/v26.12.31b1/central-v26.12.31b1-amd64.deb",
      available: true,
    },
    appimage: {
      available: false,
    },
    rpm: {
      available: false,
    },
  },
};

/** App version (SemVer), channel label, and optional staging build stamp (vYY.MM.DDbX). */
const RELEASE = {
  version: "0.1.0",
  channel: "Alpha",
  build: "v26.12.31b1",
};