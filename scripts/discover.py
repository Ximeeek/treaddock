"""Regression test for the production React bundle with isolated IPC and no game access."""
import json
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1]
dist = root / "dist"
release = json.loads((root / "src/releases.json").read_text())["items"][0]

with sync_playwright() as pw:
    browser = pw.chromium.launch(channel="chrome")
    page = browser.new_page(viewport={"width": 900, "height": 620})
    page.set_default_timeout(4000)
    page.route("https://fixture.invalid/**", lambda route: route.fulfill(
        path=dist / (route.request.url.split("invalid/")[1] or "index.html")))
    page.add_init_script("""
    window.requests=[];
    window.__TAURI_INTERNALS__={
      metadata:{currentWindow:{label:"main"}}, transformCallback:()=>1,
      invoke:async (cmd,args)=>{
        const r=args?.r;
        if(r?.op==="status")return {games:[{root:"fixture",version:"2.4.2.2"}],inventory:{installed:[]}};
        if(r?.op==="recheck")throw "Offline";
        if(r?.op==="preview"){
          window.requests.push(r);
          if(requests.length===1)throw "Cancelled";
          if(requests.length===2)throw "SHA-256 mismatch";
          return {game:{root:"fixture"},files:[],conflicts:[],source:r.link,hash:r.expected};
        }
        return {};
      }
    };
    """)
    page.goto("https://fixture.invalid/")
    page.locator(".tools input").fill(release["author"])
    page.locator(".tools select").first.select_option("Garage")
    page.locator(".tools select").nth(1).select_option(release["version"])
    assert page.locator(".listing").count() == 1
    page.locator(".listing button").last.click()
    for message in ["Cancelled", "SHA-256 mismatch"]:
        page.locator(".modal .primary").click()
        assert message in page.locator(".toast").inner_text()
        assert page.locator(".modal .primary").inner_text() == "Retry"
        page.locator(".toast button").click()
    page.locator(".modal button").first.click()
    assert page.locator(".tools input").input_value() == release["author"]
    page.locator(".listing .left").click()
    page.locator(".detail select").select_option(index=1)
    page.locator(".detail .warn").wait_for()
    page.locator(".detail select").select_option(str(release["asset"]))
    page.get_by_text("Refresh", exact=True).click()
    assert "Offline" in page.locator(".toast").inner_text()
    page.locator(".toast button").click()
    page.locator(".detail .primary").click()
    page.locator(".modal .primary").click()
    page.locator(".modal summary").wait_for()
    requests = page.evaluate("window.requests")
    assert len(requests) == 3
    for request in requests:
        for field in ("asset", "id", "title", "version", "link", "expected"):
            assert request[field] == release[field], field
    print("Both entry points, filters, variant, offline refresh, retry and preview passed")
