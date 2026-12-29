// Only redraw the moving highlights. The illustration and the metalwork
// stay cached on the lower canvas even when the pointer moves.
const CardFace=(()=>{
 const motion=matchMedia('(prefers-reduced-motion: reduce)')
 const reduced=()=>motion.matches||document.body.classList.contains('reduced')
 function canvas(width){
  const el=document.createElement('canvas')
  el.width=width;el.height=width*4/3
  el.setAttribute('aria-hidden','true')
  return el
 }
 function still(img,card,width=1086,base=canvas(width)){
  const light=canvas(width)
  CardFinish.base(base,img,card)
  CardFinish.lightLayer(light,card,1.1,.55)
  const ctx=base.getContext('2d');ctx.setTransform(1,0,0,1,0,0);ctx.drawImage(light,0,0)
  return base
 }
 function mount(host,width=540){
  const base=canvas(width),film=canvas(Math.min(690,width))
  host.classList.add('face')
  host.append(base,film)
  let k,card,source,frame,started,prev,tracking=null
  function stop(){
   tracking=null
   cancelAnimationFrame(frame)
   frame=null
   if(k!==undefined)CardFinish.lightLayer(film,card,1.1,.55)
  }
  function step(now){
   if(reduced()||document.hidden||!host.getClientRects().length){stop();return}
   const duration=finishes[k].ms,t=Math.max(0,now-started)/duration
   if(t>=1){stop();return}
   if(now-prev>=1000/30){
    const u=Math.min(t,1)
    const x=.55-.68*(1-u)**2+.35*Math.sin(Math.PI*u)**2
    const time=1.1-duration*.00058*(1-u)**1.6
    CardFinish.lightLayer(film,card,time,x)
    prev=now
   }
   frame=requestAnimationFrame(step)
  }
  function play(){
   stop()
   if(k===undefined||reduced())return
   host.classList.remove('show-card')
   void host.offsetWidth
   host.classList.add('show-card')
   if(!k)return
   started=performance.now();prev=-100
   frame=requestAnimationFrame(step)
  }
  function follow(e){
   if(!k||reduced())return
   const b=host.getBoundingClientRect()
   tracking={x:.14+.65*(e.clientX-b.left)/b.width,y:(e.clientY-b.top)/b.height}
   // A stationary pointer does not keep an animation loop alive.
   if(frame)cancelAnimationFrame(frame)
   frame=requestAnimationFrame(()=>{
    if(tracking&&!reduced())CardFinish.lightLayer(film,card,.42+tracking.x+.5*tracking.y,tracking.x)
    frame=null
   })
  }
  function leave(){
   if(!tracking)return
   tracking=null;stop()
  }
  host.addEventListener('pointermove',follow)
  host.addEventListener('pointerleave',leave)
  host.addEventListener('pointercancel',leave)
  host.addEventListener('pointerup',e=>{if(e.pointerType==='touch')leave()})
  function set(image,data,animate=true){
   k=grades.indexOf(data.grade);card=data;source=image
   host.dataset.level=String(k)
   CardFinish.base(base,image,card)
   host.classList.add('ready')
   if(animate)play();else stop()
  }
  return {set,play,stop,still:()=>still(source,card)}
 }
 return {mount,still,reduced}
})()
