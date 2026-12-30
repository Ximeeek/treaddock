// Handle only the publisher's selected download, during a user gesture.
// No network calls, background enumeration or privileged IPC in this view.
if (window === window.top && location.origin === "https://wgmods.net") {
  addEventListener(
    "click",
    (event) => {
      const link = event.target.closest?.("a[download]");
      if (!link || !navigator.userActivation.isActive) return;
      event.preventDefault();
      const dialog = link.parentElement.innerText;
      const version = dialog.match(/WoT\s+(\d+(?:\.\d+){2,4})/i)?.[1] || "";
      const title = document.title
        .split(/\s*[—–]\s*Mods for World of Tanks| - Download/i)[0]
        .trim();
      const selection = {
        page: location.href,
        title,
        version,
        link: link.href,
      };
      location.assign(
        "https://selection.invalid/#" +
          encodeURIComponent(JSON.stringify(selection)),
      );
    },
    true,
  );
}
