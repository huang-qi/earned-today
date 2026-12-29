// Card finishes in a 540 x 720 print coordinate system. The illustration
// stays flat. Changes in light are drawn on their own transparent layer.
const CardFinish=(()=>{
 const W=540,H=720,TAU=2*Math.PI,side=finishes.map(f=>f.edge)
 const palettes=[
  ['#e3decc','#fffdf6','#ece7d6','#faf8ec'],
  ['#508393','#edffff','#97bdc9','#fffffc','#abd6d9','#6891a3','#f8ffff','#86afbe'],
  ['#633976','#e391cd','#ede5fe','#69d8f5','#9181e3','#fac1d9','#ffdfb0','#e08ec8','#8050a6'],
  ['#784113','#f2b942','#fff3ae','#ae5d0e','#e39a27','#ffdc76','#fff7b1','#ca8120','#81430c']
 ]
 const ink=['#aca692','#28586a','#40204b','#633007']
 const frac=n=>n-Math.floor(n)
 const noise=i=>frac(Math.sin(i*83.658+7.1)*32729.725)
 const clamp=v=>Math.min(1,Math.max(0,v))
 function blend(c,colors,x=0,y=0,u=W,v=H*.55){
  const g=c.createLinearGradient(x,y,u,v)
  colors.forEach((col,i)=>g.addColorStop(i/(colors.length-1),col))
  return g
 }
 function stroke(c,color,w=1){c.strokeStyle=color;c.lineWidth=w;c.stroke()}
 function fill(c,color){c.fillStyle=color;c.fill()}
 function path(c,pts){
  c.beginPath()
  pts.forEach(([x,y],i)=>i?c.lineTo(x,y):c.moveTo(x,y))
 }
 function oval(c,x,y,r,h=r){c.beginPath();c.ellipse(x,y,r,h,0,0,TAU)}
 function border(c,k,p){
  const r=W-p,b=H-p
  c.beginPath()
  if(k===2){
   const m=Math.max(3,31-p*.54)
   path(c,[[p+m,p],[r-m,p],[r,p+m],[r,b-m],[r-m,b],[p+m,b],[p,b-m],[p,p+m]])
  }else if(k===3){
   const d=Math.max(6,26-p*.75)
   c.moveTo(p+d,p);c.lineTo(r-d,p);c.quadraticCurveTo(r-d,p+d,r,p+d)
   c.lineTo(r,b-d);c.quadraticCurveTo(r-d,b-d,r-d,b)
   c.lineTo(p+d,b);c.quadraticCurveTo(p+d,b-d,p,b-d)
   c.lineTo(p,p+d);c.quadraticCurveTo(p+d,p,p+d,p)
  }else c.roundRect(p,p,W-p*2,H-p*2,k?Math.max(4,22-p):6)
  c.closePath()
 }
 function gem(c,x,y,w,h,col){
  path(c,[[x,y-h],[x+w,y],[x,y+h],[x-w,y]]);c.closePath()
  fill(c,col)
 }
 function glint(c,x,y,s,col){
  c.beginPath();c.moveTo(x,y-s)
  for(const [a,b] of [[.72,0],[0,1],[-.72,0],[0,-1]])c.quadraticCurveTo(x,y,x+s*a,y+s*b)
  fill(c,col)
 }
 function corners(c,fn){
  for(const sx of [1,-1])for(const sy of [1,-1]){
   c.save();c.translate(sx<0?W:0,sy<0?H:0);c.scale(sx,sy);fn();c.restore()
  }
 }
 function metal(c,k){
  const foil=blend(c,palettes[k])
  border(c,k,0);fill(c,ink[k]);border(c,k,1.8);fill(c,foil)
  if(k===0)return
  const d=side[k]
  border(c,k,4);stroke(c,'#fffbe5aa',1.4)
  border(c,k,d-3);stroke(c,ink[k],1.8)
  border(c,k,d-1);stroke(c,'#fffbe3',1.4)
  if(k===1){
   // Fine silver chasing along the edge and circular settings.
   corners(c,()=>{
    c.beginPath();c.arc(23,23,16,Math.PI,Math.PI*1.5);stroke(c,'#faffff',2.4)
    for(const y of [39,48,57]){oval(c,6,y,1.1);fill(c,'#3d7180')}
   })
  }else if(k===2){
   corners(c,()=>{
    for(let i=0;i<8;i++){
     path(c,[[35+i*7,3],[43+i*7,11]]);stroke(c,'#4523459c',1.5)
     path(c,[[3,35+i*7],[11,43+i*7]]);stroke(c,'#4523459c',1.5)
    }
    path(c,[[3,34],[34,3],[53,3],[11,45],[11,66],[3,74]]);fill(c,'#fff6e8a3')
   })
  }else{
   // Two engraved strands on a dark enamel fillet.
   border(c,k,6);stroke(c,'#152843',7.5)
   border(c,k,14);stroke(c,'#632e0f',1)
   for(let i=32;i<H-34;i+=8)for(const x of [6,W-6]){gem(c,x,i,1.6,2.5,'#ffe593')}
   for(let i=34;i<W-34;i+=8)for(const y of [6,H-6])gem(c,i,y,2.5,1.6,'#ffe593')
  }
 }
 function ornaments(c,k){
  if(!k)return
  const metal=blend(c,palettes[k],0,0,42,42)
  corners(c,()=>{
   if(k===1){
    c.beginPath();c.arc(24,24,10,Math.PI,Math.PI*1.5)
    stroke(c,'#fffef3',1.7)
    return
   }
   if(k===2){
    path(c,[[9,39],[39,9],[66,10],[36,16],[15,37],[11,65]]);fill(c,'#251839')
    gem(c,22,22,8,8,'#512560');gem(c,22,22,6,6,metal)
    gem(c,22,22,2,2,'white')
   }else{
    // Rolled scrolls, leaf tips and a small star. Keep the text safe.
    c.beginPath();c.moveTo(12,107);c.bezierCurveTo(28,79,8,50,31,31)
    c.bezierCurveTo(50,8,79,28,107,12);c.lineTo(44,12);c.lineTo(12,44);c.closePath()
    fill(c,'#14263d');stroke(c,metal,2.3)
    for(let i=0;i<2;i++){
     c.save();if(i)c.transform(0,1,1,0,0,0)
     c.beginPath();c.moveTo(15,76);c.bezierCurveTo(14,59,40,51,29,40)
     c.bezierCurveTo(20,32,15,48,24,47);stroke(c,'#fee499',2)
     c.beginPath();c.moveTo(25,64);c.quadraticCurveTo(25,45,35,50)
     c.quadraticCurveTo(36,55,25,64);fill(c,metal)
     c.restore()
    }
    gem(c,25,25,13,13,'#6f350f');gem(c,25,25,11,11,metal)
    gem(c,25,25,7,7,'#193252');glint(c,25,25,7,'#fff5b7')
   }
  })
  if(k>=2){
   for(const x of [k===2?9:13,W-(k===2?9:13)]){
    const y=H/2
    gem(c,x,y,x===9||x===W-9?9:13,46,ink[k])
    gem(c,x,y,k===2?7:11,39,blend(c,palettes[k],x,y-38,x,y+38))
    gem(c,x,y,k===2?4:7,18,k===2?'#4b326c':'#14253c')
    glint(c,x,y,8,k===2?'#d7faff':'#ffe876')
   }
   for(const y of [10,H-10]){
    const g=blend(c,palettes[k],214,0,326,0)
    gem(c,270,y,58,10,ink[k]);gem(c,270,y,48,7,g)
    gem(c,270,y,19,5,k===2?'#352151':'#19284b')
    gem(c,270,y,6,3,'#fffed6')
    for(const i of [-1,1])gem(c,270+68*i,y,6,3,ink[k])
   }
  }
 }
 function artArea(c,k){
  border(c,k,side[k]);c.clip()
 }
 function prepare(canvas){
  const c=canvas.getContext('2d')
  c.setTransform(canvas.width/W,0,0,canvas.height/H,0,0)
  c.clearRect(0,0,W,H)
  return c
 }
 function rim(c,k){
  border(c,k,side[k]);stroke(c,k?'#22231e99':'#403b291e',1.2)
  ornaments(c,k)
 }
 function frame(canvas,grade){
  const c=prepare(canvas),k=grades.indexOf(grade)
  metal(c,k)
  c.save()
  c.globalCompositeOperation='destination-out'
  border(c,k,side[k]);fill(c,'#000')
  c.restore()
  rim(c,k)
 }
 function base(canvas,img,card){
  const c=prepare(canvas),k=grades.indexOf(card.grade)
  metal(c,k)
  c.save();artArea(c,k)
  c.drawImage(img,0,0,W,H)
  CardType.draw(c,card)
  c.restore()
  if(k===0){
   c.save();border(c,k,0);c.clip()
   for(let i=0;i<3200;i++){
    const x=noise(i+101)*W,y=noise(i+6000)*H
    c.fillStyle=i%2?'#ffffff1f':'#6d462b13';c.fillRect(x,y,.5+noise(2*i)*2,.48)
   }
   c.restore()
  }
  rim(c,k)
 }
 function bloom(c,x,y,r,core){
  const g=c.createRadialGradient(x,y,0,x,y,r)
  g.addColorStop(0,core);g.addColorStop(1,'#fffade00')
  oval(c,x,y,r);fill(c,g)
 }
 function star(c,x,y,s,alpha=1,col='#ffef9e'){
  c.save();c.globalAlpha*=alpha
  bloom(c,x,y,s*1.55,col+'bb')
  glint(c,x,y,s,col);glint(c,x,y,s*.62,'white')
  c.restore()
 }
 // A stationary print carries only the ink and the accents. Light moves
 // independently on hover or during the brief reveal.
 function silver(c,t,light,card){
  const [x,y]=card.float||[450,560]
  if(card.float)for(let j=0;j<2;j++){
   const u=frac(t*.83+j/2)
   c.save();c.globalAlpha=.74*Math.sin(Math.PI*u)
   oval(c,x,y,13+u*80,4+u*24)
   stroke(c,'#e5ffff',2.2-u)
   c.restore()
  }
  const h=blend(c,['#fff0','#baf0ff19','#ffffff63','#dffcff12','#fff0'],light-52,0,light+65,48)
  c.save();c.globalAlpha=.5;c.fillStyle=h;c.fillRect(0,0,W,H);c.restore()
  for(const [px,py] of [[x-17,y+3],[112,514],[352,619],[472,311],[85,331]]){
   const a=.5+.5*Math.sin(4*t+py)
   star(c,px,py,4+10*a,.4+.54*a,'#d3faff')
  }
 }
 function prism(c,t,light,card){
  const g=blend(c,['#ffffff00','#ff97ff33','#b589ff33','#8addff40','#a4ffd936','#ffe89740','#ff9bdf14','#ffffff00'],light-133,0,light+134,120)
  c.fillStyle=g;c.fillRect(0,0,W,H)
  for(let j=0;j<7;j++){
   path(c,[[light+j*12,-30],[light+j*12-350,H+30],[light+j*12-327,H+30]])
   fill(c,j%2?'#efbfff0c':'#d3fdff18')
  }
  for(let i=0;i<17;i++){
   const x=i%2?W:0,y=202+noise(i+3)*434,sign=x?-1:1
   path(c,[[x,y],[x+sign*(12+noise(i+11)*29),y+10],[x,y+39+noise(i+25)*46]])
   const f=frac(i*.37+t*.35)
   fill(c,'hsla('+Math.floor(360*f)+',95%,80%,.27)')
  }
  // Film-thin iridescent bubbles originate at the surface, clear of the face.
  const sources=card.bubbles||[]
  sources.forEach(([x,y,r],i)=>{
   const p=frac(t*.44+noise(i+91)),v=y-p*142
   const u=x+Math.sin(p*5+i)*11
   c.save();c.globalAlpha=.88*Math.sin(Math.PI*p)
   c.translate(u,v)
   oval(c,0,0,r)
   fill(c,blend(c,['#e4ffff8a','#81e8ff0d','#fcabff11','#f0a6ff90'],-r,-r,r,r))
   stroke(c,blend(c,['#fff0be','#6cfffd','#f6baff','#ffdc80'],-r,0,r,0),2)
   c.beginPath();c.arc(0,0,r*.71,3.65,4.82);stroke(c,'#ffffffea',2.7)
   star(c,-r*.64,-r*.76,7+3*Math.sin(t*4+i),.86,'#d5ffff')
   c.restore()
  })
 }
 function gilt(c,t,light,card){
  c.save();c.globalCompositeOperation='screen'
  if(card.moon){
   const [cx,cy,r]=card.moon
   // Follow the large moon. Leave the cat and lettering unlit.
   const a=4.28+t*.74
   c.beginPath();c.arc(cx,cy,r,3.35,5.89)
   stroke(c,'#ffdc7277',2)
   star(c,cx+r*Math.cos(a),cy+r*Math.sin(a),14,.88)
  }
  // Three fine gold currents curl around the tail and over the city.
  const trace=(u,j)=>{
   const v=u*TAU
   return [276+255*Math.sin(v),456+124*Math.cos(v)-100*Math.sin(v)+j*(6+3*Math.sin(v*4+t*3))]
  }
  for(let j=-1;j<=1;j++){
   c.beginPath()
   for(let i=0;i<=90;i++){
    const [x,y]=trace(-.205+i*.0054,j)
    if(!i)c.moveTo(x,y);else c.lineTo(x,y)
   }
   stroke(c,j?'#ffe67277':'#fff9c2bc',j?.9:1.65)
  }
  const head=.01+.237*Math.sin((t-.38)*1.9)
  for(let j=1;j<=34;j++){
   const [x,y]=trace(head-j*.0022,0)
   bloom(c,x,y,2+j*.045,'rgba(255,212,91,'+(.85-j/42)+')')
  }
  star(c,...trace(head,0),13)
  for(let i=0;i<135;i++){
   const u=frac(noise(i+113)+t*.25),[x,y]=trace(-.205+.486*u,0)
   const dy=(noise(i+503)-.5)*(28+60*Math.sin(Math.PI*u))
   const size=noise(i+77)
   c.globalAlpha=.24+.7*(.5+.5*Math.sin(i+t*5))
   if(i%17===0)star(c,x,y+dy,5+size*7)
   else gem(c,x,y+dy,1.1+size,1+size*2,'#ffe695')
  }
  c.globalAlpha=1
  const sheen=blend(c,['#ffc04d00','#ffcb6627','#fff5b956','#ffce5615','#ffbb4400'],light-65,25,light+42,64)
  c.fillStyle=sheen;c.fillRect(0,0,W,H)
  for(const [x,y] of [[70,213],[393,180],[499,273],[482,462],[92,528],[185,637],[380,497],[119,152]]){
   const p=.5+.5*Math.cos(t*4.6+x)
   star(c,x,y,4+11*p,.4+.6*p)
  }
  c.restore()
 }
 function lightLayer(canvas,card,t,position){
  const c=prepare(canvas),k=grades.indexOf(card.grade)
  if(!k)return
  const x=-180+1120*position
  c.save();artArea(c,k)
  if(k===1)silver(c,t,x,card)
  if(k===2)prism(c,t,x,card)
  if(k===3)gilt(c,t,x,card)
  // Fade the foil off the text and give the illustrator's focal point room.
  c.globalCompositeOperation='destination-in'
  const fade=c.createLinearGradient(0,0,0,H)
  const curve=k===3?
   [[0,0],[.14,.18],[.18,0],[.26,.95],[.88,1],[.91,0],[1,0]]:
   [[0,0],[.19,0],[.3,.88],[.46,.42],[.58,1],[.88,1],[.91,0],[1,0]]
  for(const [u,a] of curve)fade.addColorStop(u,'rgba(255,255,255,'+a+')')
  c.fillStyle=fade;c.fillRect(0,0,W,H)
  c.restore()
  c.save()
  border(c,k,0);c.clip()
  border(c,k,side[k]*.5)
  const edge=blend(c,['#fff0',k===3?'#ffefa185':'#ffffffa0','#fff0'],x-62,0,x+62,62)
  stroke(c,edge,side[k]-.5)
  c.restore()
  if(k===3){
   for(const [a,b] of [[25,25],[W-25,25],[W-25,H-25],[25,H-25],[W/2,10],[W/2,H-10]]){
    const p=.5+.5*Math.sin(t*5+a*.03+b*.014)
    star(c,a,b,6+p*14,.5+.48*p)
   }
  }
 }
 return {base,lightLayer,frame}
})()
