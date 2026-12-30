"""Run against the production bundle. Synthetic IPC only, no publisher or game traffic."""
from pathlib import Path
from playwright.sync_api import sync_playwright

dist = Path(__file__).resolve().parents[1] / "dist"
with sync_playwright() as pw:
    p = pw.chromium.launch(channel="chrome").new_page(viewport={"width": 900, "height": 620})
    p.set_default_timeout(4000)
    p.route("https://fixture.invalid/**", lambda route: route.fulfill(
        path=dist / (route.request.url.split("invalid/")[1] or "index.html")))
    p.add_init_script("""
    window.requests=[];
    const link='https://wgmods.net/media/a.zip'
    const item={id:123,title:'Fixture',author:'Tester',categories:['Tools'],screenshots:[],
      variants:[{release:'2',version:'2.4.2.2',link,expected:''},
                {release:'1',version:'2.4.2.1',link,expected:''}]}
    window.__TAURI_INTERNALS__={
      metadata:{currentWindow:{label:"main"}}, transformCallback:()=>1,
      invoke:async (cmd,args)=>{
        const r=args?.r;
        if(r?.op==="status")return {games:[{root:"fixture",version:"2.4.2.2"}],inventory:{installed:[]}};
        if(r?.op==="browse")return {source:"Local export",items:[item],versions:['2.4.2.2']};
        if(r?.op==="preview"){
          window.requests.push(r);
          if(requests.length===1)throw "Cancelled";
          if(requests.length===2)throw "SHA-256 mismatch";
          return {game:{root:"fixture"},files:[],conflicts:[],source:r.link,hash:r.expected};
        }
        if(r?.op==='check')return {version:'9.0.0',notes:'Fixture release',ready:!!window.ready}
        if(r?.op==='download')window.ready=true
        return {};
      }
    };
    """)
    p.goto("https://fixture.invalid/")
    def click(name):
        p.get_by_role('button',name=name,exact=True).click()
    click("Discover")
    p.locator(".tools input").fill("Tester")
    p.locator(".tools select").first.select_option("Tools")
    p.locator(".tools select").nth(1).select_option("2.4.2.2")
    p.locator('[aria-busy=false]').wait_for()
    p.locator(".cover").click()
    p.locator(".detail select").select_option(index=1)
    assert p.locator(".detail .primary").is_disabled()
    p.locator(".detail select").select_option(index=0)
    click("Install")
    for message in ["Cancelled", "SHA-256 mismatch"]:
        p.locator(".modal .primary").click()
        assert message in p.locator(".toast").inner_text()
        assert p.locator(".modal .primary").inner_text() == "Retry"
        p.locator(".toast button").click()
    click("Retry")
    p.locator(".modal summary").wait_for()
    requests = p.evaluate("window.requests")
    assert len(requests) == 3
    for request in requests:
        assert request['version']=='2.4.2.2' and request['id']==123
        assert request['query']['text']=='Tester' and request['query']['category']=='Tools'
    click("Cancel")
    click("Back")
    assert p.locator(".tools input").input_value()=="Tester"
    click("Settings")
    click("Check for updates")
    click("Download")
    click("Dismiss")
    click("Check for updates")
    click("Install and restart")
    click("Cancel")
    assert p.locator('.notice').is_visible()
    print("Filters, variants, retries, preview and update prompts passed")
