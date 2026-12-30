"""Disposable Windows runner only. NSIS launches the updated process, never this test."""
import json
import os
from pathlib import Path
import subprocess
import time
from pywinauto import Desktop
from pywinauto.keyboard import send_keys

if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
    raise RuntimeError("Only run this on a disposable GitHub runner")
root = Path(os.environ["LOCALAPPDATA"])
exe = root / "TreadDock/treaddock.exe"
manager = root / "app.treaddock.desktop/manager"
manager.mkdir(parents=True, exist_ok=True)
record = dict(id=42, version="0.0.0", title="Synthetic fixture", root=r"C:\Fixture",
              hash="0"*64, files=[])
files = {"clients.json": [record["root"]], "inventory.json": dict(installed=[record], pending=None, undo=None)}
for name, data in files.items():
    with (manager/name).open("x") as f:
        json.dump(data, f)
evidence = Path("evidence")
evidence.mkdir()
desktop = Desktop(backend="uia")

def installed_version():
    return subprocess.check_output(["pwsh", "-NoProfile", "-Command",
        "(Get-Item -LiteralPath $env:LOCALAPPDATA\\TreadDock\\treaddock.exe).VersionInfo.ProductVersion"],text=True).strip()

def find(text, kind=None, limit=40):
    until = time.monotonic() + limit
    while time.monotonic() < until:
        for w in desktop.windows(title="TreadDock"):
            try:
                for el in w.descendants():
                    if kind and el.element_info.control_type != kind:
                        continue
                    if text in el.window_text() and (kind != "Button" or el.window_text()==text):
                        return w, el
            except Exception:
                pass
        time.sleep(.35)
    raise RuntimeError(f"Missing control {text} ({kind})")

def click(text):
    w, btn = find(text, "Button")
    print("Click", text, "PID", w.process_id(), flush=True)
    w.set_focus()
    btn.set_focus()
    # The installed 0.3.0 app refreshes the client list on focus under its session lock.
    time.sleep(1.0)
    btn.click_input()
    time.sleep(1.2)

def capture(w, name):
    w.capture_as_image().save(evidence / (name+".png"))

print("Installed", installed_version(), flush=True)
assert installed_version().startswith("0.3.0")
old = subprocess.Popen([str(exe)],cwd=exe.parent)
try:
    click("Settings")
    w, combo = find("Days to keep unused files", "ComboBox")
    combo.set_focus()
    send_keys("{END}{ENTER}")
    time.sleep(.5)
    print("Preference", combo.window_text(),combo.iface_value.CurrentValue,flush=True)
    w, _ = find("TreadDock 0.4.0")
    capture(w,"1-offer")
    click("Dismiss")
    click("Check for updates")
    for attempt in range(3):
        click("Download")
        if not any(el.window_text() == "Busy" for el in w.descendants()):
            break
        print("Old client reported Busy, retrying in the UI", flush=True)
        time.sleep(2)
    w, _ = find("Install and restart","Button",35)
    click("Install and restart")
    w, _ = find("Restart TreadDock?")
    capture(w,"2-confirm")
    click("Confirm")
    old.wait(timeout=45)
    w, _ = find("Settings","Button",60)
    assert w.process_id()!=old.pid
    print("Automatic relaunch, new PID",w.process_id(),flush=True)
    click("Settings")
    w, _ = find("Application updates · 0.4.0")
    assert installed_version().startswith("0.4.0")
    capture(w,"3-relaunched")
    _, combo = find("Days to keep unused files","ComboBox")
    assert combo.iface_value.CurrentValue=="90"
    for name,data in files.items():
        assert json.loads((manager/name).read_text()) == data
    print("Relaunched",installed_version(),"retained inventory, client paths and UI preference")
except Exception:
    print("Visible windows",[(w.window_text(),w.class_name()) for w in desktop.windows()][:15])
    for w in desktop.windows(title="TreadDock"):
        print([(e.element_info.control_type,e.window_text()) for e in w.descendants()][:140])
        capture(w,"failure")
    raise
