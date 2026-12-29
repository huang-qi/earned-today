// Run the gallery's actual event handlers without a native window.
import assert from 'node:assert/strict'
import {readFileSync} from 'node:fs'
import drawPrint from '../src/album/render.js'

// Record the text that would appear on each canvas, including zoom copies.
function element(){
 const el={value:'',children:[],options:[],dataset:{},style:{},classList:{add(){},remove(){},toggle(){}},
  setAttribute(){},append(){},replaceChildren(){},querySelector(){return null},decode(){},
  showModal(){this.open=true},close(){this.open=false},words:[]}
 const ctx=new Proxy({canvas:el,clearRect(){el.words=[]},fillText(text){el.words.push(text)},
  drawImage(src){if(src===get('poster'))el.words=src.words.slice()},createLinearGradient(){return {addColorStop(){}}}
 },{get:(obj,key)=>obj[key]??(()=>{})})
 el.getContext=()=>ctx
 return el
}
const nodes={},get=id=>nodes[id]??=element(),zoom=element(),handlers={}
get('zoom').querySelector=()=>zoom
get('progress').firstElementChild=element()
get('intro').firstElementChild=element()
get('intro').lastElementChild=element()
let request
Object.assign(globalThis,{
 document:{body:element(),getElementById:get,createElement:element,querySelector:element,querySelectorAll:()=>[],addEventListener(){}},
 window:{webkit:{messageHandlers:{printCard:{postMessage(m){request=m.request}}}},addEventListener(name,fn){handlers[name]=fn}},
 Option:element,Image:element,drawPrint,sheets:{},deck:JSON.parse(readFileSync(new URL('../resources/album/index.json',import.meta.url))),
 pondEdition:{shift:[],cards:[],face:{mount:()=>({stop(){}})}},
 initial:{actor:'cat',target:'cat',cards:{},day:'2026-12-23',balance:0,canReveal:true,rewards:{paid:0,stamps:0}}
})
await import('../src/album/view.js')
await get('daily').onclick()
const reveal=()=>{get('amount').checked=true;get('amount').onchange()}
const money='¥ 123.45'
reveal()
window.showAmount(request,12345)
get('frame').onclick()
assert(zoom.words.includes(money)&&get('zoom').open)
handlers.blur()
assert(!get('amount').checked&&!get('poster').words.includes(money))
assert(!get('zoom').open&&!zoom.words.includes(money))

// A pending native reply must not redisplay the amount after focus changes.
reveal()
handlers.blur()
window.showAmount(request,12345)
assert(!get('poster').words.includes(money))
console.log('PASS: amount cleared on blur, including zoom and pending replies')
