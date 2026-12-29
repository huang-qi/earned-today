// One set of grade identifiers shared by the gallery, the seal and the export.
const finishes=[
 {code:'N',name:'普通',material:'棉纸',edge:5,stamp:44,ms:0},
 {code:'R',name:'稀有',material:'银箔',edge:12,stamp:44,ms:2350},
 {code:'SR',name:'史诗',material:'镭射箔',edge:16,stamp:56,ms:3200},
 {code:'SSR',name:'传说',material:'浮雕金箔',edge:22,stamp:73,ms:3800}
]
const grades=finishes.map(f=>f.code)
const names=finishes.map(f=>f.name)
const pondSamples=[
 {no:'01',grade:'N',title:'已读不回',line:'我看见它了。它也看见我了。',light:'dawn',time:'09:00',crop:48,bg:'#e4eade'},
 {no:'23',grade:'R',title:'带薪午睡',line:'鱼没上钩，我先断线了。',light:'noon',time:'12:30',crop:40,bg:'#eae8d6',float:[458,561]},
 {no:'19',grade:'SR',title:'临时加会',line:'17:59，平时不冒泡的都来了。',light:'dusk',time:'17:59',crop:36,bg:'#f2e3db',
  bubbles:[[58,430,21],[427,469,24],[154,502,15],[479,407,11],[265,580,24],[96,539,12],[384,586,18],[35,369,9]]},
 {no:'30',grade:'SSR',title:'下班专线',line:'我就随口说了句，不想挤地铁。',light:'moon',time:'18:00',crop:41,bg:'#d5dfe9',dark:true,moon:[222,296,153]}
].map(card=>({...card,art:'pond-cat-'+card.no,name:names[grades.indexOf(card.grade)],place:'荷塘',actor:'橘猫'}))
