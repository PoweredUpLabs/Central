(function () {
  var LINUX_MENU = [
    { key: "arch", label: "Arch Linux (.pkg.tar.zst)" },
    { key: "deb", label: "Debian / Ubuntu (.deb)" },
    { key: "appimage", label: "AppImage" },
    { key: "rpm", label: "Fedora (.rpm)" },
  ];

  function releasesPlaceholder() {
    if (typeof DOWNLOADS !== "undefined" && DOWNLOADS.windows) {
      return DOWNLOADS.windows;
    }
    if (typeof RELEASES_PAGE !== "undefined") {
      return RELEASES_PAGE;
    }
    return "https://github.com/PoweredUpLabs/Central/releases";
  }

  var win = document.getElementById("download-windows");
  if (win) {
    win.href = releasesPlaceholder();
  }

  function linuxConfig() {
    if (typeof DOWNLOADS === "undefined" || !DOWNLOADS.linux) {
      return null;
    }
    return DOWNLOADS.linux;
  }

  function pkgEntry(linux, key) {
    var entry = linux[key];
    if (!entry) {
      return { available: false, url: "#" };
    }
    if (typeof entry === "string") {
      return { available: true, url: entry };
    }
    var placeholder = releasesPlaceholder();
    if (key === "arch") {
      return {
        available: entry.available !== false,
        url: entry.url || placeholder,
      };
    }
    return {
      available: entry.available === true,
      url: entry.url || placeholder,
    };
  }

  function buildPlatformNote(linux) {
    var deb = pkgEntry(linux, "deb");
    var available = ["Arch"];
    if (deb.available) {
      available.push("Debian/Ubuntu");
    }

    var later = [];
    if (!deb.available) {
      later.push("Debian/Ubuntu");
    }
    later.push("AppImage", "Fedora (.rpm)");

    var note = "Linux: ";
    if (available.length === 1) {
      note += available[0] + " package";
    } else {
      note += available.join(" and ") + " packages";
    }
    if (later.length) {
      note += ". " + later.join(", ") + " coming later.";
    } else {
      note += ".";
    }
    return note;
  }

  function initLinuxDownload() {
    var root = document.getElementById("linux-download");
    var linux = linuxConfig();
    if (!root || !linux) {
      return;
    }

    var link = document.getElementById("download-linux");
    var menuBtn = document.getElementById("linux-download-menu-btn");
    var menu = document.getElementById("linux-download-menu");
    var selection = document.getElementById("linux-download-selection");
    var platformNote = document.getElementById("hero-platform-note");
    var selectable = [];
    var selectedKey = "arch";

    if (platformNote) {
      platformNote.textContent = buildPlatformNote(linux);
    }

    if (menu) {
      menu.textContent = "";
      LINUX_MENU.forEach(function (item) {
        var entry = pkgEntry(linux, item.key);
        var isArch = item.key === "arch";
        var canSelect = isArch || entry.available;

        if (canSelect) {
          var btn = document.createElement("button");
          btn.type = "button";
          btn.className = "linux-download__option";
          btn.setAttribute("role", "menuitemradio");
          btn.setAttribute("data-linux-key", item.key);
          btn.setAttribute("aria-checked", item.key === "arch" ? "true" : "false");
          var labelSpan = document.createElement("span");
          labelSpan.className = "linux-download__label";
          labelSpan.textContent = item.label;
          btn.appendChild(labelSpan);
          menu.appendChild(btn);
          selectable.push(btn);
          return;
        }

        var row = document.createElement("div");
        row.className = "linux-download__option linux-download__option--disabled";
        row.setAttribute("role", "presentation");
        var label = document.createElement("span");
        label.className = "linux-download__label";
        label.textContent = item.label;
        var chip = document.createElement("span");
        chip.className = "chip";
        chip.textContent = "COMING SOON";
        row.appendChild(label);
        row.appendChild(chip);
        menu.appendChild(row);
      });
    }

    function setSelected(key) {
      var entry = pkgEntry(linux, key);
      if (key !== "arch" && !entry.available) {
        return;
      }
      selectedKey = key;
      if (link) {
        link.href = entry.url || "#";
      }
      var active = LINUX_MENU.find(function (m) {
        return m.key === key;
      });
      if (selection && active) {
        selection.textContent = active.label;
      }
      selectable.forEach(function (opt) {
        var isOn = opt.getAttribute("data-linux-key") === key;
        opt.setAttribute("aria-checked", isOn ? "true" : "false");
        opt.classList.toggle("is-selected", isOn);
      });
    }

    function menuOpen() {
      if (!menu || !menuBtn) {
        return;
      }
      menu.hidden = false;
      menuBtn.setAttribute("aria-expanded", "true");
      root.classList.add("is-open");
    }

    function menuClose(focusToggle) {
      if (!menu || !menuBtn) {
        return;
      }
      menu.hidden = true;
      menuBtn.setAttribute("aria-expanded", "false");
      root.classList.remove("is-open");
      if (focusToggle) {
        menuBtn.focus();
      }
    }

    function menuToggle() {
      if (menu && menu.hidden) {
        menuOpen();
      } else {
        menuClose(false);
      }
    }

    function focusSelectable(index) {
      if (!selectable.length) {
        return;
      }
      var i = index;
      if (i < 0) {
        i = selectable.length - 1;
      }
      if (i >= selectable.length) {
        i = 0;
      }
      selectable[i].focus();
    }

    setSelected("arch");

    if (menuBtn) {
      menuBtn.addEventListener("click", function () {
        menuToggle();
      });
    }

    selectable.forEach(function (opt, index) {
      opt.addEventListener("click", function () {
        var key = opt.getAttribute("data-linux-key");
        if (key) {
          setSelected(key);
        }
        menuClose(true);
      });
      opt.addEventListener("keydown", function (event) {
        if (event.key === "ArrowDown") {
          event.preventDefault();
          focusSelectable(index + 1);
        } else if (event.key === "ArrowUp") {
          event.preventDefault();
          focusSelectable(index - 1);
        } else if (event.key === "Home") {
          event.preventDefault();
          focusSelectable(0);
        } else if (event.key === "End") {
          event.preventDefault();
          focusSelectable(selectable.length - 1);
        } else if (event.key === "Escape") {
          event.preventDefault();
          menuClose(true);
        } else if (event.key === "Enter" || event.key === " ") {
          event.preventDefault();
          opt.click();
        }
      });
    });

    document.addEventListener("click", function (event) {
      if (!root.contains(event.target)) {
        menuClose(false);
      }
    });

    document.addEventListener("keydown", function (event) {
      if (event.key === "Escape" && menu && !menu.hidden) {
        menuClose(true);
      }
    });

    if (menuBtn) {
      menuBtn.addEventListener("keydown", function (event) {
        if (event.key === "ArrowDown" && menu && menu.hidden && selectable[0]) {
          event.preventDefault();
          menuOpen();
          selectable[0].focus();
        }
      });
    }
  }

  initLinuxDownload();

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