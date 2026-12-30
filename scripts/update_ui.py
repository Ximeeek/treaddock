"""Exercise 0.4 UI state and timers with synthetic IPC. See upgrade.py for the real installed test."""
from pathlib import Path
from playwright.sync_api import sync_playwright

dist = Path(__file__).resolve().parents[1] / "dist"
with sync_playwright() as pw:
    p = pw.chromium.launch(channel="chrome").new_page(viewport={"width":1155, "height":763})
    p.set_default_timeout(5000)
    p.route("https://fixture.invalid/**", lambda route: route.fulfill(
        path=dist / (route.request.url.split("invalid/")[1] or "index.html")))
    p.clock.install()
    p.add_init_script("""
    window.calls=[];
    window.stage=false;
    window.__TAURI_INTERNALS__={
      metadata:{currentWindow:{label:"main"}}, transformCallback:()=>1,
      invoke:async (cmd,args)=>{
        const r=args?.r;
        if(!r)return;
        calls.push(r.op)
        switch(r.op){
          case 'status':return {games:[{root:'fixture',version:'2.4.2.2'}],inventory:{installed:[]},version:'0.4.0'}
          case 'check':return {version:'0.5.0',notes:'Fixture release',ready:window.stage}
          case 'download':window.stage=true;return null
          case 'preview':return new Promise(resolve=>{window.finish=()=>resolve(null)})
          case 'restart':if(!r.consent)throw 'Missing consent';return null
        }
      }
    };
    """)
    p.goto("https://fixture.invalid/")
    p.locator("nav").wait_for()
    def click(label):
        p.get_by_role("button", name=label, exact=True).click()
    def count(name):
        return p.evaluate("name=>calls.filter(op=>op===name).length", name)

    interval = 6 * 3600 * 1000
    p.clock.fast_forward(6500)
    p.locator(".notice").wait_for()
    assert count('check') == 1
    click('Dismiss')
    p.clock.fast_forward(interval - 5000)
    assert count('check') == 1
    p.clock.fast_forward(5500)
    assert count('check') == 2 and not p.locator(".notice").is_visible()
    click('Settings')
    click('Check for updates')
    p.locator(".notice summary").click()
    assert p.locator(".notice p").inner_text() == "Fixture release"
    click('Download')
    restart = p.get_by_role('button', name='Install and restart')
    restart.wait_for()
    p.locator("nav>button").nth(2).click()
    click("Install mod")
    p.locator(".modal input").first.fill("https://wgmods.net/123/")
    p.locator(".pair input").first.fill("Fixture")
    click("Choose package")
    p.locator(".modal[role=status]").wait_for()
    p.clock.fast_forward(interval + 1000)
    assert count('check') == 3 and restart.is_disabled()
    assert count('restart') == 0
    p.evaluate("window.finish()")
    p.locator(".modal[role=status]").wait_for(state="hidden")
    click("Cancel")
    p.clock.fast_forward(61000)
    assert count('check') == 4 and restart.is_enabled() and count('download') == 1
    restart.click()
    assert count("restart") == 0
    click("Confirm")
    assert count("restart") == 1
    print("Startup, six-hour checks, dismissal, manual check, staged preview guard and consent passed")
