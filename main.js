(function () {
  var win = document.getElementById("download-windows");
  var linux = document.getElementById("download-linux");
  if (win && typeof DOWNLOADS !== "undefined") {
    win.href = DOWNLOADS.windows;
  }
  if (linux && typeof DOWNLOADS !== "undefined") {
    linux.href = DOWNLOADS.linux;
  }
})();