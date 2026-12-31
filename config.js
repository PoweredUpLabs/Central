/** Central landing page — download URLs and release label (one-line swaps). */
/** No 0.1.0 package artifacts yet: every download CTA uses this releases page until builds ship. */
const RELEASES_PAGE = "https://github.com/PoweredUpLabs/Central/releases";

const DOWNLOADS = {
  windows: RELEASES_PAGE,
  linux: {
    arch: {
      url: RELEASES_PAGE,
      available: true,
    },
    deb: {
      url: RELEASES_PAGE,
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