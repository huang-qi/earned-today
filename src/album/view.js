const $=id=>document.getElementById(id), logo=document.querySelector('.brand img')
const font='"PingFang SC","Microsoft YaHei",sans-serif'
const native=window.webkit?.messageHandlers?.printCard
let request=0,amount=null
const pad=n=>String(n).padStart(2,'0')
const pretty=date=>date.replaceAll('-','.')
let state=initial,actor=state.actor||'cat',mode='gallery',mine=false,focusIndex=0,version=0,sheet=null
const cardIds=Object.values(deck).flatMap(role=>role.cards.map(card=>card.id))
// Daily prints share artwork, never a numbered title, date stamp or ownership.
const punchlines={
 forest:'林间打个盹',autumn:'留点甜头给明天',
 cat:'摸鱼也是技术活',fox:'收竿回家喽'
}
function dailyCards(){
 return [[1,'打卡成功'],[6,'这把有戏'],[7,'今天的高光'],[14,'战利品到手'],
    [17,'计划赶不上变化'],[20,'歇一会儿'],[23,'再坚持一下'],[24,punchlines[actor]],
    [9,'漂亮收尾'],[2,'满载而归']].map(([layout,title])=>({title,layout,id:'daily-'+layout}))
}
function hideAmount(){
 if($('amount').checked||amount!==null){
  const zoom=$('zoom'),canvas=zoom.querySelector('canvas')
  if(zoom.open)zoom.close()
  canvas.getContext('2d').clearRect(0,0,canvas.width,canvas.height)
 }
 request++
 amount=null
 $('amount').checked=false
}
function allowOutput(enabled){
 for(const id of ['save','copy','share'])$(id).disabled=!enabled
}
const grades=['N','R','SR','SSR'], modes=['gallery','moments','daily','report']
const events={
 monday:['周一幸存者','活着，下班了。',24,'平安度过一个周一'],
 hours:['带薪发呆','本人已在线，灵魂暂未连接。',21,'和挂件多待一阵子'],
 exit:['准点撤离','下班，精确到分钟。',9,'在下班那一分钟打开今日收工'],
 hundred:['工位钉子户','椅子已经记住了我的形状。',0,'让上班的日子变成三位数'],
 vault:['一夜暴富','先实现像素世界的财富自由。',29,'看看第五级有什么'],
 lucky:['欧皇附体','这辈子的运气用在了上班。',19,'等一张金色的卡'],
 cast:['集邮爱好者','今天，大家都到齐了。',3,'和每个内置角色一起上班'],
 may:['劳动模范','怎么又是我。',17,'劳动节见'],
 national:['轻装出发','包可以丢，假期得带走。',6,'九月的最后一天'],
 year:['年度收工','来年，愿我的工资也有进位。',28,'今年的最后一天'],
 anniversary:['又是一年','我们俩里，总算有一个升了级。',25,'一年后的今天'],
 payday:['发薪日','我与公司的感情，又续费了一个月。',13,'设置发薪日，当天来看看'],
 holiday:['封箱过年','手已离开键盘，心已抵达车站。',20,'设置春节前最后工作日'],
 return:['开工第一单','人到工位了，年味还没走。',1,'设置春节后首个工作日']
}
function summary(card){
 const box=$('summary')
 box.replaceChildren()
 if(mode!=='report'||!card){box.hidden=true;return}
 box.hidden=false
 const m=card.month, top=document.createElement('div'),avatar=document.createElement('canvas')
 avatar.width=avatar.height=112
 avatar.getContext('2d').drawImage(images.get(card.actor),0,492,112,112,0,0,112,112)
 const title=document.createElement('b')
 title.textContent=pretty(card.date)+'  ·  '+deck[card.actor].name
 top.append(avatar,title);box.append(top)
 for(const [n,unit] of [[m.visits,'使用天数'],[m.gifts,'领取礼物'],[m.cards,'新卡入藏'],[m.bonus,'收获彩蛋']]){
  const item=document.createElement('div'),num=document.createElement('strong')
  num.textContent=n;item.append(num,unit);box.append(item)
 }
}
let filter='',toastTimer=0
const rewards=()=>state.rewards||{}
const collection=()=>mode==='moments'||mode==='report'
function notify(msg){
 clearTimeout(toastTimer)
 $('toast').textContent=msg;$('toast').hidden=false
 toastTimer=setTimeout(()=>$('toast').hidden=true,3300)
}
function send(cmd){native?.postMessage({action:'reward',cmd})}
// These use existing permanent IDs, so a prior acquisition retains its date and count.
const artwork=new Map(),editions=new Map()
let sources=initial.prints||{}
for(const row of [...pondEdition.shift,...pondEdition.cards.map(c=>({...c,key:'cat',series:'橘猫的工作日'}))]){
 const role=deck[row.key],card=role.cards[Number(row.no)-1]
 const info={...row,actor:role.name,place:role.place,name:['普通','稀有','史诗','传说'][state.grades[card.layout]]}
 if(!editions.has(row.key))editions.set(row.key,[])
 editions.get(row.key).push({...card,title:row.title,series:row.series,info})
}
const showpiece=pondEdition.face.mount($('foil'),864)
const main=document.querySelector('main')
async function loadPrints(owned){
 await pondEdition.type.ready
 await Promise.all(owned.filter(c=>c.info).map(async({info})=>{
  const key=info.art
  if(!sources[key])throw Error('未能读取已入藏插画 '+key)
  let img=artwork.get(key)
  if(!img){
   img=new Image()
   img.src=sources[key]
   await img.decode()
   if(!state.private&&actor===info.key&&sources[key])artwork.set(key,img)
  }
 }))
}
function detail(on){
 main.classList.toggle('detail',on)
 if(!on){
  showpiece.stop()
  $('list').querySelector('[aria-pressed=true]')?.scrollIntoView({block:'nearest'})
 }else window.scrollTo(0,0)
}
$('backGrid').onclick=()=>detail(false)
$('pondLink').onclick=async()=>{
 actor='cat'
 await tab('gallery')
 if(actor==='cat'&&mode==='gallery')$('list').querySelectorAll('.edition')[1]?.scrollIntoView({block:'start'})
}
$('frame').onclick=()=>{
 if($('poster').hidden||!entries()[focusIndex])return
 const c=$('zoom').querySelector('canvas')
 c.width=$('poster').width;c.height=$('poster').height
 c.getContext('2d').drawImage($('poster'),0,0,c.width,c.height)
 $('zoom').showModal()
}
$('zoom').onclick=()=>$('zoom').close()
// The shelf has numbered slots. Only acquired cards enter the viewer.
function slots(){
 const feature=editions.get(actor)||[]
 return [...feature,...deck[actor].cards.filter(c=>!feature.some(f=>f.id===c.id))]
}
function owned(card){return !state.private&&state.cards?.[card.id]}
function cardBack(card){
 const slot=document.createElement('div'),no=document.createElement('span')
 slot.className='cardBack'
 slot.setAttribute('role','img')
 slot.setAttribute('aria-label','未获得 · '+pad(card.layout+1))
 no.textContent='No. '+pad(card.layout+1)
 slot.append(no)
 return slot
}
function entries(){
 if(mode==='daily')return dailyCards()
 if(mode==='moments'){
  return Object.entries(rewards().moments||{}).filter(([,m])=>deck[m.actor]).map(([id,m])=>{
   const key=id.split('-')[0], [title,line,layout]=events[key]
   return {...m,id,key,title,line,layout,kind:'纪念卡'}
  }).sort((a,b)=>b.date.localeCompare(a.date))
 }
 if(mode==='report'){
  return Object.entries(rewards().months||{}).reverse().map(([id,month])=>{
   const role=Object.keys(month.roles).filter(k=>deck[k]).sort((a,b)=>month.roles[b]-month.roles[a])[0]
   return {id,date:id,month,actor:role||state.actor||actor,kind:'工位月报',layout:5,
    title:id.replace('-',' 年 ')+' 月',line:month.cards>=10?'工作进度保密，收集进度公开。':month.bonus?'工作有点忙，彩蛋倒没少看。':'今天有搭子，明天有盼头。'}
  })
 }
 return slots().filter(c=>owned(c)&&(!filter||state.grades[c.layout]===Number(filter)))
}
function displayStats(){
 document.body.classList.toggle('reduced',state.reduced)
 const cards=state.cards||{},count=deck[actor].cards.filter(c=>cards[c.id]).length
 const gallery=mode==='gallery',daily=mode==='daily',r=rewards()
 const blocked=state.private||state.error||state.demo||!state.actor
 const target=deck[state.target]?.name
 const token=$('token')
 token.hidden=!!blocked
 if(!blocked&&token.dataset.role!==state.target){
  const key=state.target
  token.dataset.role=key
  const c=token.getContext('2d')
  c.clearRect(0,0,88,88)
  loadSheet(key).then(()=>{
   if(key===token.dataset.role){c.imageSmoothingEnabled=false;c.drawImage(images.get(key),312,492,64,64,4,4,80,80)}
  })
 }
 $('summary').hidden=mode!=='report'||state.private
 if(mode==='moments')seenMoment=r.last_moment
 $('browse').classList.toggle('master',!daily&&count===30)
 $('actor').title='只切换浏览对象，挂件外观不变'
 $('pondLink').hidden=!gallery||actor==='cat'
 $('score').textContent=daily?'10 款':state.private?'已隐藏':count===30?'✦ 已集齐':count+' / 30'
 $('browse').hidden=collection()
 $('total').textContent=state.private?'金额与收藏已隐藏':gallery?'图鉴  '+cardIds.filter(id=>cards[id]).length+' / '+cardIds.length:daily?'默认不含工资和作息':mode==='moments'?'独立收藏，不占角色卡位':'从本版开始统计 · 只在本机保存'
 $('latest').hidden=!gallery||state.private||!cardIds.includes(state.last)
 $('milestone').hidden=!gallery
 $('filters').hidden=!gallery
 $('mine').hidden=state.private
 $('grade').hidden=state.private||count===0
 $('lockNote').hidden=mine||count===30||state.private
 $('moments').dataset.new=!!r.last_moment&&mode!=='moments'&&r.last_moment!==seenMoment
 $('wish').hidden=!gallery||blocked||!native
 $('wish').textContent=r.wish===actor?'★ 取消心愿':'☆ 设为心愿'
 $('wish').title=r.wish===actor?'恢复跟随挂件':'每日与高级卡都发给 '+deck[actor].name
 $('wish').setAttribute('aria-pressed',r.wish===actor)
 $('calendar').hidden=mode!=='moments'||blocked||!native
 $('stats').textContent=state.private?'收藏已隐藏':state.error?'存档暂时不可用':state.demo?'当前是示例工资':!state.actor?'这个角色还没有卡组':
    state.ready?(!r.claimed?'首次开工，必得一张':'今天的礼物到了'):'今日已领取  ·  印章 '+r.stamps+' / 3'
 $('rule').textContent=state.private?'仍可制作不含金额的收工卡。':state.error?'暂停领奖，请检查存档目录和磁盘空间。':state.demo?'点挂件金额设置工资，领取第一张。':!state.actor?'进度已保留，切回有卡组的角色继续。':
   (r.wish?'心愿':'跟随挂件')+'  ·  '+target+(state.ready?'  ·  印章 '+r.stamps+'/3':'  ·  明天再来，集满三枚换卡')
 $('gift').hidden=blocked||!state.ready
 $('gift').disabled=!native
 $('gift').textContent=native?'拆开礼物':'在挂件领取'
 $('advanced').hidden=$('stamps').hidden=!!blocked
 if(!blocked){
  ;[...$('stamps').children].forEach((el,i)=>el.classList.toggle('on',i<r.stamps))
  const n=r.paid%5,left=(10000-state.balance).toLocaleString('zh-CN')
  $('rate').textContent=r.early?'本轮高级卡已提前入藏':'再过 '+(5-n)+' 个计薪日获高级卡'
  $('active').textContent=r.early?'本轮 '+n+' / 5 天':'再收 '+left+' 枚可提前拿'
  $('advanced').title=(state.projected?'预计 '+pretty(state.projected)+' 满万。':'')+'本轮已结算 '+n+'/5 天。该角色高级卡保底进度 '+(r.dry?.[state.target]||0)+'/6。'
  $('progress').firstElementChild.style.width=(r.early?100:Math.max(n*20,state.balance/100))+'%'
 }
 for(const o of $('actor').options){
  const role=deck[o.value],n=role.cards.filter(c=>cards[c.id]).length
  o.textContent=role.theme+' · '+role.name+(n===30?' ✦':n&&!daily?'  ('+n+')':'')
 }
 const intro={daily:['给今天起个标题','选个瞬间，改一句心情。金额需单次勾选，导出后会自动隐藏。'],
 moments:['工位纪念册','下班、节日、第一次遇到传说……每一张都有自己的日期。'],
 report:['我的工位月报','按真实使用天数、开工礼物、新卡和收获彩蛋统计。每天记下首次使用的角色，出现最多的那位成为本月搭档。']}[mode]
 $('intro').hidden=!intro
 if(intro){$('intro').firstElementChild.textContent=intro[0];$('intro').lastElementChild.textContent=intro[1]}
}
function print(canvas,card,detail=false){
 if(mode==='gallery'&&!owned(card))return
 const day=mode==='daily',own=state.cards?.[card.id],r=deck[card.actor||actor]
 if(detail){
  showpiece.stop()
  $('foil').hidden=!card.info||!artwork.has(card.info.art)
  const width=card.info?1086:1080
  if(canvas.width!==width){canvas.width=width;canvas.height=width*4/3}
 }
 if(card.info&&artwork.has(card.info.art)){
  const spec={...card.info,first:own?.first||null}
  const image=artwork.get(spec.art)
  if(detail)showpiece.set(image,spec,main.classList.contains('detail'))
  pondEdition.face.still(image,spec,canvas.width,canvas)
  return
 }
 const data={...card,master:!state.private&&r.cards.every(c=>state.cards?.[c.id]),grade:mode==='gallery'?state.grades[card.layout]:null,source:own?.source}
 if(day&&detail&&$('mood').value.trim())data.title=$('mood').value.trim()
 drawPrint(canvas.getContext('2d'),sheet,logo,r,data,own?pretty(own.first):'未获得',font,
    day?{date:pretty(state.day),amount:detail&&amount}:collection()?{date:pretty(card.date),kind:card.kind}:null)
}
function reveal(){
 const frame=$('frame');frame.classList.remove('revealed')
 if(!state.reduced){void frame.offsetWidth;frame.classList.add('revealed')}
}
const allTiles=()=>document.querySelectorAll('#list .tile')
function inspect(i){
 if(!entries()[i]||$('poster').hidden)return
 detail(true)
 select(i)
}
function select(i){
 hideAmount()
 const cards=entries()
 focusIndex=cards.length?((i%cards.length)+cards.length)%cards.length:0
 const card=cards[focusIndex],daily=mode==='daily',own=state.cards?.[card?.id]
 $('cardName').textContent=card?.title||''
 $('story').textContent=card?.info?.line||card?.series||''
 $('artboard').style.background=mode==='gallery'?(card?.info?.bg||'#ebece7'):'transparent'
 $('siblings').replaceChildren()
 if(mode==='gallery'&&card){
  const tiles=allTiles()
  const indices=cards.map((c,j)=>c.series===card.series?j:-1).filter(j=>j>=0)
  for(const j of indices){
   const other=tiles[j]?.querySelector('canvas')
   if(!other)continue
   const btn=document.createElement('button'),thumb=document.createElement('canvas')
   thumb.width=135;thumb.height=180
   thumb.getContext('2d').drawImage(other,0,0,135,180)
   btn.title=cards[j].title
   btn.setAttribute('aria-pressed',j===focusIndex)
   btn.append(thumb);btn.onclick=()=>select(j);$('siblings').append(btn)
  }
 }
 $('title').textContent=!card?'暂未收集':collection()?card.kind:deck[actor].name+(daily?'':'  ·  '+grades[state.grades[card.layout]]+'  '+pad(card.layout+1)+' / 30')
 $('reveal').hidden=!daily||!state.canReveal||!native
 $('caption').hidden=!daily
 $('date').hidden=daily
 $('mood').value=daily?card.title:''
 $('actions').hidden=!(card&&(daily||collection()||own))
 $('dailyLink').hidden=daily
 $('frame').hidden=$('poster').hidden=!card
 summary(card)
 $('frame').classList.remove('revealed')
 $('frame').dataset.grade=card&&mode==='gallery'?state.grades[card.layout]:''
 $('prev').disabled=$('next').disabled=cards.length<=1
 allowOutput(!$('actions').hidden)
 for(const b of document.querySelectorAll('#list button[value]')){
  const selected=+b.value===focusIndex
  b.setAttribute('aria-pressed',selected)
  if(selected&&i!==0)b.scrollIntoView({block:'nearest',inline:'nearest'})
  else if(selected)$('list').scrollTop=0
 }
 if(!card){
  $('date').textContent=''
  $('foil').hidden=true
  report(state.private?'关闭隐藏金额后可查看收藏。':collection()?'这里会保留第一次获得的日期。':'获得卡片后即可查看。')
  return
 }
 if(collection())sheet=images.get(card.actor)
 print($('poster'),card,true)
 $('date').textContent=daily?'':collection()?pretty(card.date)+'  ·  '+deck[card.actor].name:'首次获得  '+pretty(own.first)+'  × '+own.count
 report(daily?'可直接分享，金额默认隐藏。':collection()?'仅导出上方卡面，不含工资。':own.source+'  ·  收藏编号 '+String(own.serial).padStart(4,'0'))
}
const images=new Map()
async function loadSheet(k){
 if(!images.has(k)){const img=new Image();img.src=sheets[k];images.set(k,img)}
 await images.get(k).decode()
}
function memoryRow(id,title,sub,i){
 const b=document.createElement(i===undefined?'div':'button')
 const medal=document.createElement('i'),text=document.createElement('span'),line=document.createElement('small')
 b.className='memory'+(i===undefined?' locked':'')
 medal.textContent=i===undefined?'?':mode==='report'?id.slice(5):'✦'
 text.textContent=title;line.textContent=sub;text.append(line)
 if(i!==undefined){b.value=i;b.onclick=()=>select(i)}
 b.append(medal,text);$('list').append(b)
}
async function render(target,animate=false){
 main.classList.toggle('shelves',mode==='gallery')
 detail(false)
 if($('zoom').open)$('zoom').close()
 const drawVersion=++version,active=actor,daily=mode==='daily'
 $('actor').value=active
 for(const key of modes)$(key).setAttribute('aria-pressed',key===mode)
 $('all').setAttribute('aria-pressed',!mine);$('mine').setAttribute('aria-pressed',mine)
 $('grade').value=filter
 $('list').replaceChildren()
 $('date').textContent=''
 report('')
 $('actions').hidden=true
 hideAmount()
 $('frame').hidden=$('poster').hidden=true
 $('caption').hidden=$('reveal').hidden=true
 for(const id of ['save','copy','share','prev','next'])$(id).disabled=true
 displayStats()
 // Only keep full-sized decoded artwork for the current unlocked set.
 const available=entries()
 const desired=new Set(available.filter(c=>c.info).map(c=>c.info.art))
 for(const key of artwork.keys())if(!desired.has(key))artwork.delete(key)
 const visible=mode==='gallery'&&!mine&&!filter?slots():available
 const ids=collection()?new Set(available.map(c=>c.actor)):available.length?[active]:[]
 await Promise.all([logo.decode(),...Array.from(ids,loadSheet),available.some(c=>c.info)?loadPrints(available):null])
 if(drawVersion!==version)return
 sheet=images.get(active)
 let row,index=0
 visible.forEach((card,i)=>{
   if(collection()){
    const sub=card.month?card.month.visits+' 天使用  ·  '+card.month.cards+' 张新卡':pretty(card.date)+'  ·  '+deck[card.actor].name
    memoryRow(card.id,card.title,sub,i);return
   }
   if(daily?i%5===0:i===0||visible[i-1].series!==card.series){
    if(!daily){
     const h=document.createElement('h3'),num=document.createElement('i')
     num.textContent=pad(Math.floor(card.layout/5)+1)
     if(card.info){h.className='edition';h.textContent=card.series}
     else h.append(num,card.series)
     $('list').append(h)
    }
    row=document.createElement('div');row.className=card.info?'strip specials':'strip';$('list').append(row)
    if(daily)row.style.marginTop='16px'
   }
   if(!daily&&!owned(card)){
    row.append(cardBack(card))
    return
   }
   const position=index++
   const b=document.createElement('button'),canvas=document.createElement('canvas'),cap=document.createElement('span')
   const item=state.cards?.[card.id]
   b.className='tile'+(item?' got':'');b.value=position;b.title=card.title
   canvas.width=270;canvas.height=360;print(canvas,card)
   cap.textContent=card.info?card.info.time+'　'+card.info.name:daily?card.title:pretty(item.first)
   b.setAttribute('aria-label',card.title+(daily?'':' 首次获得 '+pretty(item.first)))
   b.append(canvas,cap)

   b.onclick=()=>mode==='gallery'?inspect(position):select(position);row.append(b)
 })
 if(!visible.length){
   const p=document.createElement('div');p.className='empty'
   if(collection()){
    p.textContent=state.private?'已隐藏，关闭挂件的金额隐藏后可查看。':state.demo?'设置工资后开始记录。':mode==='report'?'使用有卡组的角色后自动生成。':'第一张纪念卡在等你。'
   }else{
    p.textContent='还没有符合条件的卡片。'
    const back=document.createElement('button');back.textContent='返回全部卡位';back.onclick=()=>tab('gallery')
    p.append(back)
   }
   $('list').append(p)
 }
 if(mode==='moments'&&!state.private){
  for(const [id,item] of Object.entries(events))if(!visible.some(c=>c.key===id))memoryRow(id,'待解锁',item[3])
 }
 let idx=available.findIndex(card=>card.id===target)
 if(idx<0)idx=daily?7:0
 const open=animate&&!!available[idx]
 if(open)detail(true)
 select(idx)
 if(!mine&&mode==='gallery'&&!target)$('list').scrollTop=0
 if(open)reveal()
 document.body.dataset.ready='yes'
}
let seenMoment=null
function tab(value){
 mode=value;mine=false;filter=''
 if(value==='moments')seenMoment=rewards().last_moment
 if(value==='daily'&&!state.private&&!state.demo)send('finish')
 return render(value==='moments'?seenMoment:null)
}
function report(msg){$('info').textContent=msg}
window.report=report
function showGift(){
 const won=state.wonCard,c=state.cards?.[state.last]
 const token=$('token')
 token.classList.remove('earned')
 if(!state.reduced){void token.offsetWidth;token.classList.add('earned')}
 mode='gallery';mine=false;filter='';actor=state.target||actor
 notify(won?(c.count>1?'再次获得':'新卡入藏')+'  ·  '+deck[actor].name:'收到了印章  ·  再攒 '+(3-rewards().stamps)+' 枚换卡')
 return render(won?state.last:null,won)
}
window.receive=next=>{
 const old=state;state=next
 if(next.private){sources={};artwork.clear()}
 else if(next.prints)sources=next.prints
 if(next.private){if($('zoom').open)$('zoom').close();mine=false;filter='';$('rules').close();$('toast').hidden=true}
 if(next.revealGift&&!next.private&&!next.error){showGift();return}
 if(old.actor!==next.actor&&next.actor)actor=next.actor
 if(!next.private&&next.rewards&&old.rewards&&(old.rewards.payday!==next.rewards.payday||String(old.rewards.spring)!==String(next.rewards.spring)))notify('纪念日已更新')
 if(old.rewards&&next.rewards&&old.rewards.wish!==next.rewards.wish&&!state.private&&state.actor)notify(next.rewards?.wish?'心愿已设为 '+deck[next.target].name:'已恢复跟随挂件')
 if(next.error&&!old.error)notify('未能保存，正在重试')
 const changed=old.rewards?.last_moment!==rewards().last_moment
 if(changed&&!state.private&&rewards().last_moment)notify('纪念卡入藏  ·  '+events[rewards().last_moment.split('-')[0]][0])
 if(old.private!==next.private||old.canReveal!==next.canReveal||old.actor!==next.actor||old.day!==next.day||
    (mode==='gallery'&&JSON.stringify(old.cards)!==JSON.stringify(next.cards))||
    (mode==='moments'&&changed)||(mode==='report'&&JSON.stringify(old.rewards?.months)!==JSON.stringify(rewards().months))){
   render(mode==='moments'?rewards().last_moment:next.last)
 }else displayStats()
}

async function output(action){
 const card=entries()[focusIndex]
 if(!card||$('poster').hidden||mode==='gallery'&&!owned(card))return
 const d=mode==='daily'?state.day:collection()?card.date:state.cards[card.id].first
 const name=deck[card.actor||actor].name+'-'+(mode==='daily'?'今日收工':collection()?card.kind+'-'+card.title:pad(card.layout+1))+'-'+d+'.png'
 const url=$('poster').toDataURL('image/png')
 if($('amount').checked){hideAmount();print($('poster'),card,true)}
 if(native){report('已准备图片');native.postMessage({action,name,png:url.split(',')[1]});return}
 try{
  if(action!=='save'){
   const blob=await new Promise(resolve=>$('poster').toBlob(resolve,'image/png'))
   const file=new File([blob],name,{type:'image/png'})
   if(action==='copy'){await navigator.clipboard.write([new ClipboardItem({'image/png':blob})]);report('已复制图片');return}
   if(navigator.canShare?.({files:[file]})){await navigator.share({files:[file]});return}
  }
  const a=document.createElement('a');a.href=url;a.download=name;a.click()
  report('已请求保存高清图')
 }catch(e){report(e.name==='AbortError'?'已取消分享':'请改用保存高清图')}
}
const groups=new Map()
for(const [id,r] of Object.entries(deck)){
 if(!groups.has(r.theme)){
  const opt=document.createElement('optgroup');opt.label=r.theme;groups.set(r.theme,opt);$('actor').append(opt)
 }
 groups.get(r.theme).append(new Option(r.theme+' · '+r.name,id))
}
$('actor').onchange=e=>{actor=e.target.value;mine=false;filter='';render(null)}
$('all').onclick=()=>{mine=false;filter='';render()}
$('mine').onclick=()=>{mine=true;render(state.last)}
$('grade').onchange=e=>{filter=e.target.value;mine=true;render()}
$('gift').onclick=()=>{if(state.ready){$('gift').disabled=true;send('gift')}}
$('wish').onclick=()=>send('wish:'+(rewards().wish===actor?'':actor))
for(const key of modes)$(key).onclick=()=>tab(key)
for(let i=1;i<=31;i++)$('payday').append(new Option(i+' 日',i))
$('help').onclick=$('calendar').onclick=e=>{
 const r=rewards()
 $('dates').hidden=!native||state.private||state.demo||!state.actor||state.error
 $('payday').value=r.payday||0
 $('leave').value=r.spring?.[0]||''
 $('back').value=r.spring?.[1]||''
 $('dateError').textContent=''
 $('rules').showModal()
 $('rules').scrollTop=e.currentTarget.id==='calendar'?$('rules').scrollHeight:0
}
$('dismiss').onclick=()=>$('rules').close()
$('applyDates').onclick=()=>{
 const a=$('leave').value,b=$('back').value
 if((a||b)&&(!a||!b||a>=b)){$('dateError').textContent='请填好两个日期，或同时清空。';return}
 send('dates:'+$('payday').value+':'+(a?a+','+b:''))
 $('rules').close()
}
$('prev').onclick=()=>select(focusIndex-1)
$('next').onclick=()=>select(focusIndex+1)
$('dailyLink').onclick=$('daily').onclick=()=>tab('daily')
$('gallery').onclick=()=>tab('gallery')
$('latest').onclick=()=>{
 const match=Object.keys(deck).find(key=>deck[key].cards.some(c=>c.id===state.last))
 if(match){actor=match;mine=true;filter='';render(state.last)}
}
$('mood').oninput=()=>{
 hideAmount()
 print($('poster'),entries()[focusIndex],true)
 allowOutput(true)
 report('标题只用于当前卡片，不会写入收藏。')
}
window.showAmount=(id,cents)=>{
 if(id!==request||!$('amount').checked||mode!=='daily')return
 if(state.private||cents<0){hideAmount();report('金额已隐藏。')}
 else {
  amount=(cents/100).toFixed(2)
  report('已附上金额快照，导出后自动隐藏。')
 }
 print($('poster'),entries()[focusIndex],true)
 allowOutput(true)
}
$('amount').onchange=()=>{
 if($('amount').checked&&state.canReveal&&native){
  allowOutput(false)
  report('正在读取当前金额…')
  native.postMessage({action:'amount',request:++request})
 }else{
  hideAmount()
  print($('poster'),entries()[focusIndex],true)
  allowOutput(true)
  report('已隐藏金额。')
 }
}
window.addEventListener('blur',()=>{
 if(mode==='daily'&&$('amount').checked){
  hideAmount()
  print($('poster'),entries()[focusIndex],true)
  allowOutput(true)
  report('切离窗口后已隐藏金额。')
 }
})
let resizeFrame
window.addEventListener('resize',()=>{
 cancelAnimationFrame(resizeFrame)
 resizeFrame=requestAnimationFrame(()=>{
  const selected=$('list').querySelector('button[aria-pressed=true]')
  if(selected&&$('list').scrollHeight>$('list').clientHeight){
   const list=$('list').getBoundingClientRect(),tile=selected.getBoundingClientRect()
   if(tile.top<list.top||tile.bottom>list.bottom)$('list').scrollTop+=tile.top-list.top-6
  }
 })
})
document.addEventListener('keydown',ev=>{
 if($('rules').open||$('zoom').open)return
 if(ev.key==='Escape'){
  if(ev.target.matches('input,select'))ev.target.blur()
  else if(main.classList.contains('detail'))detail(false)
  else if(mode!=='gallery'||mine||filter)tab('gallery')
  else native?.postMessage({action:'close'})
  return
 }
 if(ev.target.matches('input,select,textarea')||ev.metaKey||ev.altKey||ev.ctrlKey)return
 if(ev.key==='Enter'&&mode==='gallery'&&!main.classList.contains('detail')&&entries().length&&!ev.target.closest('button')){
  ev.preventDefault();inspect(focusIndex);return
 }
 if(ev.key==='ArrowLeft'||ev.key==='ArrowRight'){
  ev.preventDefault()
  $(ev.key==='ArrowLeft'?'prev':'next').click()
 }
})
for(const id of ['save','copy','share'])$(id).onclick=()=>output(id)
actor=state.target||actor
;(state.revealGift?showGift():render(null)).catch(()=>report('卡面读取失败，请重新打开图鉴。'))
