// A card has a fixed subject, edition and composition. Only the date comes from the album.
function drawPrint(c, sheet, logo, r, card, date, font='sans-serif',daily=null){
 const i=card.layout,v=i%5,g=Math.floor(i/5),no=String(i+1).padStart(2,'0')
 const palettes=[
  ['#112f35','#1c766b','#70e0bc'],['#16234c','#3255b7','#9fd9ff'],
  ['#422431','#ab3842','#ffb595'],['#2a1a46','#6d36aa','#d2a2ff'],
  ['#162743','#27496f','#86cdec'],['#332013','#a43d20','#ffce55']
 ]
 const [ink,shade,light]=palettes[g],paper='#fff8e6'
 const themes=['#ffeeac','#ffe5bd','#f7f4da','#fff6da','#ffeab6']
 c.save();c.setTransform(c.canvas.width/540,0,0,c.canvas.height/720,0,0);c.clearRect(0,0,540,720)
 function box(x,y,w,h,color,b=0){
  c.fillStyle=color;c.beginPath();c.roundRect(x,y,w,h,b);c.fill()
 }
 function text(s,x,y,size,bold,color,w,align='left'){
  c.font=(bold?'bold ':'')+size+'px '+font;c.fillStyle=color;c.textAlign=align
  c.fillText(s,x,y,w)
 }
 function star(x,y,s,col=paper){
  for(const [w,h] of [[1,5],[3,3],[5,1]])box(x-w*s/2,y-h*s/2,w*s,h*s,col)
 }
 function circle(x,y,r,color){
  c.beginPath();c.arc(x,y,r,0,2*Math.PI);c.fillStyle=color;c.fill()
 }
 function framed(x,y,w,h,angle,draw){
  c.save();c.translate(x,y);c.rotate(angle);box(-w/2-6,-h/2+2,w+12,h+12,ink,14)
  box(-w/2-6,-h/2-6,w+12,h+12,paper,14)
  c.beginPath();c.roundRect(-w/2,-h/2,w,h,8);c.clip()
  box(-w/2,-h/2,w,h,shade);draw();c.restore()
 }
 function scene(f,x,y,w,a=0){
  let h=w*164/320
  framed(x,y,w,h,a,()=>c.drawImage(sheet,(f%3)*320,Math.floor(f/3)*164,320,164,-w/2,-h/2,w,h))
 }
 function head(x,y,r,a=0){
  c.save();c.translate(x,y);c.rotate(a)
  if(card.master){
   circle(0,0,r+14,'#a5651f');circle(0,0,r+11,'#ffdc71')
   for(let k=0;k<12;k++){const angle=k*Math.PI/6;star((r+9)*Math.cos(angle),(r+9)*Math.sin(angle),2,'#fff3be')}
  }
  circle(0,5,r+6,ink);circle(0,0,r+5,paper);circle(0,0,r,ink);c.clip()
  c.drawImage(sheet,0,492,112,112,-r,-r,2*r,2*r);c.restore()
 }
 function loot(j,x,y,w,angle=0){
  c.save();c.translate(x,y);c.rotate(angle)
  c.drawImage(sheet,120+64*j,492,64,64,-w/2,-w/2,w,w);c.restore()
 }
 const mark=(x,y,d,word)=>{
  box(x-d/2,y-20,d,40,ink,8);text(word,x,y+8,21,true,light,d-14,'center')
 }
 box(0,0,540,720,ink);box(10,10,520,700,([null,"#d9edff","#dcb0ff","#ffe283"][card.grade]||light),26);box(16,16,508,688,ink,21)
 c.save();c.beginPath();c.roundRect(23,23,494,674,16);c.clip()
 const bg=c.createLinearGradient(60,24,420,490)
 bg.addColorStop(0,g===5?'#ffd765':shade);bg.addColorStop(1,g===5?'#d95728':ink)
 box(23,23,494,470,bg)
 if(g===0||g===3||g===5){
  c.save();c.translate(270,282);c.rotate(v*.21)
  for(let k=0;k<18;k++){c.rotate(Math.PI/9);c.beginPath();c.moveTo(0,0);c.lineTo(-52,-500);c.lineTo(52,-500);c.fillStyle='#ffffff13';c.fill()}
  c.restore()
 }else for(let y=100;y<464;y+=13)for(let x=28;x<519;x+=13)box(x,y,2,2,'#ffffff26')
 for(const [x,y,z] of [[61,154,5],[441,115,4],[92,410,6],[460,391,5],[228,131,3],[485,227,3],[352,410,3]])star(x,y,z,g===5?'#fff7ac':light)
 c.imageSmoothingEnabled=false
 // Six series of five: badge, action, inventory, comic beat, after hours, finale.
 if(card.month){
  const m=card.month
  scene(3,270,209,398)
  const items=[[m.visits,'使用天数'],[m.gifts,'开工礼物'],[m.cards,'新卡入藏'],[m.bonus,'收获彩蛋']]
  items.forEach(([count,label],ix)=>{
    const x=58+ix*108
    box(x,343,100,90,ink,13)
    text(String(count),x+50,389,32,true,light,88,'center')
    text(label,x+50,418,16,true,paper,92,'center')
  })
 }else switch(i){
  case 0: head(270,266,142);star(398,159,8);mark(270,414,192,r.place);break
  case 1: scene(0,275,232,394,-.085);head(151,342,80,.14);mark(360,373,165,r.place);break
  case 2: head(203,277,137,-.09);for(let n=0;n<4;n++)loot(n,409,149+n*78,62);break
  case 3: text('V',274,425,406,true,'#FFFFFF35',400,'center');head(272,235,106);scene(1,270,381,216);break
  case 4: scene(1,270,289,448);mark(270,145,196,r.place);break
  case 5: scene(0,195,198,286,-.07);scene(1,328,339,316,.075);break
  case 6: scene(2,271,254,433,-.09);loot(0,144,384,94,-.15);star(403,149,8);break
  case 7: scene(3,268,264,464);star(122,148,9);star(445,381,6);break
  case 8: scene(2,169,210,234,-.12);scene(4,367,310,251,.1);head(140,359,62);break
  case 9: scene(4,264,269,390,.055);head(384,359,75,-.05);mark(178,150,176,'行动结束');break
  case 10: circle(270,254,132,ink);circle(270,254,123,light);loot(0,270,252,184,-.14);mark(270,407,186,r.levels[0]);break
  case 11: head(154,218,90,-.08);loot(1,350,289,215,.18);mark(348,422,181,r.levels[1]);break
  case 12: scene(0,270,205,324);circle(269,330,95,paper);loot(2,269,323,161,-.1);mark(269,427,190,r.levels[2]);break
  case 13: for(let n=0;n<5;n++)loot(3,96+n*87,190+((n+1)%2)*98,n===2?190:67,(n-2)*.2);mark(270,411,200,r.levels[3]);break
  case 14: for(let n=0;n<4;n++){let x=166+n%2*208,y=n<2?193:345;box(x-91,y-70,182,140,ink,15);loot(n,x,y,100)}break
  case 15: scene(5,270,291,437,-.06);mark(168,149,189,'情况有变');break
  case 16: scene(5,186,184,260);scene(6,316,344,329,-.07);star(422,162,8);break
  case 17: scene(6,270,267,448,.065);text('!',103,209,134,true,light,100,'center');break
  case 18: head(129,164,56);mark(323,148,206,'刚才发生了什么');scene(7,271,319,391);break
  case 19: for(let n=0;n<3;n++)scene(n+5,165+n*103,160+107*n,226,(n-1)*.11);break
  case 20: scene(8,270,247,427);mark(267,396,184,'暂时离线');break
  case 21: head(261,292,126,.2);text('Z',382,173,65,true,light,80);text('z',338,188,33,true,paper,45);break
  case 22: scene(8,330,220,305,.085);scene(0,189,343,259,-.13);break
  case 23: scene(0,270,197,300);head(268,342,82);for(const n of [0,1])star(120+300*n,358,9);break
  case 24: text('OFF',270,237,159,true,light,409,'center');scene(8,270,339,344,-.035);break
  case 25: scene(3,270,255,416);for(let n=0;n<4;n++)loot(n,147+n*82,395,60,.12);break
  case 26: for(let n=0;n<4;n++)loot(n,[110,434,106,437][n],[162,160,360,362][n],78);head(270,272,109);break
  case 27: scene(5,267,198,319,-.07);scene(7,266,347,324,.07);break
  case 28: scene(6,270,249,437,-.07);mark(203,389,223,r.levels[4]);head(419,356,62,.15);break
  case 29: text('Ⅴ',263,432,407,true,'#fffcea80',400,'center');head(270,258,119);mark(270,408,229,r.levels[4]);star(393,157,9);break
 }
 c.imageSmoothingEnabled=true
 const grade=['N','R','SR','SSR'][card.grade]||'Ⅴ'
 if(grade==='SSR'){
  for(const x of [34,506])for(const y of [44,421])star(x,y,4,'#ffe38d')
 }
 box(43,43,180,39,ink,20)
 text(daily?(daily.kind||'今日收工'):grade+'   '+card.series,133,70,21,true,grade==='SSR'?'#ffdd6b':light,159,'center')
 text(daily ? daily.date : 'NO. '+no+' / 30',494,71,21,true,g===5?ink:paper,210,'right')
 box(23,459,494,238,paper);box(23,456,494,6,ink)
 text(card.title,48,533,Math.min(49,440/card.title.length),true,ink,444)
 text(card.line||r.theme+'   /   '+r.name,50,579,22,true,shade,440)
 c.strokeStyle=shade+'88';c.setLineDash([5,6]);c.lineWidth=1.5;c.beginPath();c.moveTo(23,608);c.lineTo(517,608);c.stroke();c.setLineDash([])
 circle(23,608,11,ink);circle(517,608,11,ink)
 text(daily ? (daily.amount?'今日已赚':daily.kind?'本期搭档':'今日工位'):card.source?'首次获得  ·  '+card.source:'卡片状态',51,641,16,true,shade,237)
 text(daily?(daily.amount?'¥ '+daily.amount:daily.kind?r.name:r.place):date||'—',50,674,26,true,ink,238)
 c.drawImage(logo,314,630,48,48);text('工位爆金币',368,664,23,true,ink,132)
 c.restore();c.restore()
}
if(typeof module!=='undefined')module.exports=drawPrint
