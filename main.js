(function () {
  var win = document.getElementById("download-windows");
  var linux = document.getElementById("download-linux");
  if (win && typeof DOWNLOADS !== "undefined") {
    win.href = DOWNLOADS.windows;
  }
  if (linux && typeof DOWNLOADS !== "undefined") {
    linux.href = DOWNLOADS.linux;
  }

  function formatReleaseLabel(release) {
    if (!release) return "";
    var channel = String(release.channel || "Alpha").toUpperCase();
    var ver = String(release.version || "");
    if (ver && ver.charAt(0) !== "v") {
      ver = "v" + ver;
    }
    var parts = [channel, ver];
    var build = String(release.build || "").trim();
    if (build) {
      parts.push("BUILD " + build);
    }
    return "[  " + parts.join("  ///  ") + "  ]";
  }

  if (typeof RELEASE !== "undefined") {
    var label = formatReleaseLabel(RELEASE);
    var hero = document.getElementById("release-label-hero");
    var footer = document.getElementById("release-label-footer");
    if (hero) {
      hero.textContent = label;
    }
    if (footer) {
      footer.textContent = label;
    }
  }
})();