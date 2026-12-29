// Coordinates are in print space, independent of both the finish and the frame width.
// The same fonts and baselines are used for previews, zoom and PNG output.
const CardType=(()=>{
 const ready=Promise.all([
  document.fonts.load('80px PondTitle','橘猫'),
  document.fonts.load('20px PondText','荷塘123')
 ])
 const head={x:49,y:101,size:77,width:344}
 const line={x:51,y:134,size:20,width:438}
 const stamp={right:490,top:47,height:43}
 const footer={x:48,right:492,y:670,size:16}
 function text(c,s,font,slot,brush=false){
  let size=slot.size
  c.font=size+'px '+font
  if(c.measureText(s).width>slot.width){
   size=Math.floor(slot.size*slot.width/c.measureText(s).width)
   c.font=size+'px '+font
  }
  c.lineJoin='round'
  c.lineWidth=brush?size*.051:.52
  c.strokeStyle=c.fillStyle
  const y=slot.y-(slot.size-size)*.38
  c.strokeText(s,slot.x,y)
  c.fillText(s,slot.x,y)
 }
 function seal(c,grade){
  const w=finishes[grades.indexOf(grade)].stamp
  const h=stamp.height,x=stamp.right-w,y=stamp.top
  c.save()
  c.beginPath();c.roundRect(x,y,w,h,4);c.fillStyle='#ac2815';c.fill()
  c.beginPath();c.roundRect(x+2.5,y+2.5,w-5,h-5,2)
  c.lineWidth=1;c.strokeStyle='#ffe1ad9c';c.stroke()
  c.fillStyle='#fff3cc';c.font='25px PondText'
  c.strokeStyle=c.fillStyle;c.lineWidth=.95
  c.textAlign='center';c.textBaseline='alphabetic'
  const m=c.measureText(grade)
  const baseline=y+(h+m.actualBoundingBoxAscent-m.actualBoundingBoxDescent)/2
  c.strokeText(grade,x+w/2,baseline);c.fillText(grade,x+w/2,baseline)
  c.restore()
 }
 function lettering(c,card){
  c.save()
  c.textBaseline='alphabetic';c.textAlign='left'
  if(card.id){
   // Quiet only the busy areas under the lettering, leaving the rest of the sky intact.
   c.save()
   const top=c.createLinearGradient(0,0,0,194)
   const tint=card.dark?'#102344':'#fffae9'
   c.globalCompositeOperation=card.dark?'darken':'lighten'
   top.addColorStop(0,tint+'64');top.addColorStop(.22,tint+'ab')
   top.addColorStop(.69,tint+'be');top.addColorStop(1,tint+'00')
   c.fillStyle=top;c.fillRect(0,0,540,194)
   c.restore()
  }
  const wash=c.createLinearGradient(0,588,0,710)
  wash.addColorStop(0,'#081f2800');wash.addColorStop(1,'#071929b0')
  c.fillStyle=wash;c.fillRect(0,588,540,132)
  const gold=c.createLinearGradient(45,37,370,108)
  ;['#edaf36','#fff6ad','#ffce53','#fff1a4','#f6b933'].forEach((v,i)=>gold.addColorStop(i/4,v))
  c.fillStyle=card.dark?gold:'#101e1d'
  text(c,card.title,'PondTitle',head,true)
  c.fillStyle=card.dark?'#fff2ce':'#142420'
  text(c,card.line,'PondText',line)
  c.fillStyle=card.dark?'#ffe7a1':'#fff8e5'
  text(c,card.place+'   /   '+card.actor+'     '+card.no,'PondText',{...footer,width:236})
  c.textAlign='right'
  text(c,card.first?'获得于  '+card.first.replaceAll('-','.'): '尚未获得','PondText',{...footer,x:footer.right,width:190})
  c.restore()
 }
 function draw(c,card){
  lettering(c,card)
  seal(c,card.grade)
 }
 return {ready,draw,seal,lettering}
})()
