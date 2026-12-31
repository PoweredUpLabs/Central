/** Central landing page — download URLs and release label (one-line swaps). */
const DOWNLOADS = {
  windows: "https://github.com/PoweredUpLabs/Central/releases",
  linux: {
    arch: {
      url: "https://github.com/PoweredUpLabs/Central/releases",
      available: true,
    },
    deb: {
      url: "https://github.com/PoweredUpLabs/Central/releases",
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
  build: "",
};