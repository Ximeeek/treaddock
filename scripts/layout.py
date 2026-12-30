"""Run after npm run build with Python Playwright and local Chrome. Synthetic shell only."""
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1] / 'dist'
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel='chrome')
    for lang in ['pl', 'en']:
        for width, height, scale in [(900,620,1),(1024,768,1),(1155,763,1),(1440,900,1.25),(1920,1080,1.5)]:
            p = browser.new_page(viewport=dict(width=width,height=height), device_scale_factor=scale)
            p.route('https://fixture.invalid/**', lambda r: r.fulfill(path=root/(r.request.url.split('invalid/')[1] or 'index.html')))
            p.add_init_script("""
              window.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'}},
              transformCallback:()=>1,invoke:async (cmd,args)=>{
                if(args?.r?.op==='status')return {games:[],inventory:{installed:[]}}
                if(args?.r?.op==='browse') return {unavailable:true}
                if(args?.r?.op==='page')return []
                return {}
              }};
            """)
            p.goto('https://fixture.invalid/')
            p.locator('header select').select_option(lang)
            for i in [1,2,3,4,0]:
                button=p.locator('nav > button').nth(i)
                button.click()
                assert button.get_attribute('aria-current')=='page'
                p.wait_for_timeout(240)
                bad=p.evaluate("""()=>[...document.querySelectorAll('button,main,nav,article')].filter(e=>e.scrollWidth>e.clientWidth+1 || (e.tagName==='BUTTON' && e.scrollHeight>e.clientHeight+1)).map(e=>[e.innerText,e.clientWidth,e.scrollWidth,e.clientHeight,e.scrollHeight])""")
                assert not bad,(width,lang,i,bad)
            print(lang,width,height,scale,'OK')
            p.close()
