"""Run inside upgrade.yml on a clean Windows runner. Only the old installer is invoked by CI."""
import json
import os
from pathlib import Path
import subprocess
import winreg
import time
import urllib.request
from playwright.sync_api import sync_playwright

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
endpoint = "http://127.0.0.1:9496"
env = dict(os.environ, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9496 --disable-backgrounding-occluded-windows")

def attach(pw):
    for i in range(40):
        try:
            targets = json.load(urllib.request.urlopen(endpoint+"/json/list", timeout=.4))
            if any("tauri.localhost" in item["url"] for item in targets):
                browser = pw.chromium.connect_over_cdp(endpoint, timeout=6000)
                return next(p for c in browser.contexts for p in c.pages if "tauri.localhost" in p.url)
        except (OSError, StopIteration) as error:
            if i % 10 == 5:
                print("Waiting on WebView",type(error),str(error),old.poll(),flush=True)
                subprocess.run(["pwsh","-NoProfile","-Command",
                    "Get-Process treaddock,msedgewebview2 -ErrorAction SilentlyContinue | Select-Object Name,Id,SessionId,MainWindowTitle; Get-CimInstance Win32_Process -Filter \"Name='msedgewebview2.exe'\" | ForEach-Object { if($_.CommandLine -match '--remote-debugging-port=([0-9]+)'){$matches[1]} }; Get-NetTCPConnection -LocalPort 9496 -ErrorAction SilentlyContinue"])
        time.sleep(.25)
    raise RuntimeError("No installed WebView2 process")

def installed_version():
    return subprocess.check_output(["pwsh", "-NoProfile", "-Command",
        "(Get-Item -LiteralPath $env:LOCALAPPDATA\\TreadDock\\treaddock.exe).VersionInfo.ProductVersion"],text=True).strip()

def button(page, name):
    return page.get_by_role("button", name=name, exact=True)

if os.environ.get("RUNNER_ENVIRONMENT") != "github-hosted":
    raise RuntimeError("Only run this on a disposable GitHub runner")
# Scope WebView arguments to the app on the disposable runner so NSIS relaunch inherits them.
with winreg.CreateKey(winreg.HKEY_CURRENT_USER, r"Software\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments") as key:
    for name in ("treaddock.exe","app.treaddock.desktop"):
        winreg.SetValueEx(key,name,0,winreg.REG_SZ,env["WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS"])
with sync_playwright() as pw:
    print("Installed", installed_version(), flush=True)
    assert installed_version().startswith("0.3.0")
    old = subprocess.Popen([str(exe)], env=env, cwd=exe.parent)
    p = attach(pw)
    try:
        # Exercise real settings persistence, automatic detection, dismissal and rediscovery.
        button(p, "Settings").click()
        p.get_by_label("Days to keep unused files").select_option("90")
        p.get_by_text("TreadDock 0.4.0", exact=False).first.wait_for(timeout=45000)
        p.screenshot(path=evidence/"1-offer.png")
        print("Startup offer detected", flush=True)
        button(p, "Dismiss").click()
        button(p, "Check for updates").click()
        button(p, "Download").click()
        button(p, "Install and restart").click(timeout=90000)
        p.get_by_text("Restart TreadDock?", exact=True).wait_for()
        p.screenshot(path=evidence/"2-confirm.png")
        print("In-app signed download and restart prompt", flush=True)
        button(p, "Confirm").click(no_wait_after=True)
        old.wait(timeout=45)
        for _ in range(45):
            time.sleep(1)
            if installed_version().startswith("0.4.0"):
                break
        assert installed_version().startswith("0.4.0")
        # No Popen here. Require the updater to relaunch the client.
        p = attach(pw)
        button(p, "Settings").click()
        p.get_by_text("Application updates · 0.4.0").wait_for()
        assert p.get_by_label("Days to keep unused files").input_value() == "90"
        for name, data in files.items():
            assert json.loads((manager/name).read_text()) == data
        p.screenshot(path=evidence/"3-relaunched.png")
        print("Relaunched", installed_version(), "retained inventory, client paths and UI preference")
    except Exception:
        if not p.is_closed():
            p.screenshot(path=evidence/"failure.png", timeout=5000)
            print(p.locator("body").inner_text()[:2500])
        raise
