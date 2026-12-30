"""Synthetic fixture for built React UI. No native IPC or publisher traffic."""
from pathlib import Path
from playwright.sync_api import sync_playwright

root = Path(__file__).resolve().parents[1] / 'dist'
with sync_playwright() as pw:
    browser = pw.chromium.launch(channel='chrome')
    p = browser.new_page(viewport=dict(width=1155, height=763))
    p.route('https://fixture.invalid/**', lambda r: r.fulfill(path=root/(r.request.url.split('invalid/')[1] or 'index.html')))
    p.add_init_script("""
        const entries=Array.from({length:50000},(_,i)=>({id:i+1,
            title:'Synthetic '+String(i+1).padStart(5,'0'),author:'Fixture',
            category:'Tools',version:'0.0.0',favorite:false,notes:''}))
        window.__TAURI_INTERNALS__={metadata:{currentWindow:{label:'main'}},
          transformCallback:()=>1,invoke:async (cmd,args)=>{
            if(args?.r?.op==='status')return {games:[],inventory:{installed:[]}}
            if(args?.r?.op==='page'){
              const {page,query}=args.r.filter
              return entries.filter(e=>e.title.includes(query)).slice(page*24,page*24+25)
            }
            return {}
          }};
    """)
    p.goto('https://fixture.invalid/')
    p.locator('nav>button').nth(1).click()
    p.locator('.tabs button').nth(1).click()
    p.locator('.panel').first.wait_for()
    assert p.locator('.panel').count() == 24
    p.locator('.section').last.locator('button').last.click()
    p.get_by_text('Synthetic 00025',exact=False).wait_for()
    print(p.evaluate("""async()=>{
      const main=document.querySelector('main'), input=document.querySelector('.filters input')
      const frame=()=>new Promise(resolve=>requestAnimationFrame(resolve))
      const durations=[],queries=[]
      const p95=a=>a.sort((x,y)=>x-y)[Math.ceil(.95*a.length)-1]
      let prev=await frame()
      for(let i=0;i<120;i++){
        main.scrollTop=(main.scrollHeight-main.clientHeight)*(i%60)/59
        const now=await frame()
        durations.push(now-prev)
        prev=now
      }
      for(let i=0;i<20;i++){
        const query=String(49000+i)
        const start=performance.now()
        Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,query)
        input.dispatchEvent(new Event('input',{bubbles:true}))
        while(!main.textContent.includes('Synthetic '+query)){
          if(performance.now()-start>2000) throw Error('Missing fixture')
          await frame()
        }
        await frame()
        queries.push(performance.now()-start)
      }
      return {scrollFrameP95ms:p95(durations),queryP95ms:p95(queries)}
    }"""))
