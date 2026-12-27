const $ = id => document.getElementById(id)
const el = (tag, text, cls) => {
  const node = document.createElement(tag)
  if (text != null) node.textContent = text
  if (cls) node.className = cls
  return node
}
const icons = {
  search:'M17 17l5 5 M19 11a8 8 0 1 1-16 0 8 8 0 1 1 16 0',
  song:'M9 18V5l12-3v13M9 18a3.5 3 0 1 1-7 0 3.5 3 0 1 1 7 0M21 15a3.5 3 0 1 1-7 0 3.5 3 0 1 1 7 0',
  service:'M12 3v18M5 9h14',
  file:'M5 2h9l5 5v15H5zM14 2v6h5M9 12h6M9 16h6',
  play:'M6 3l14 9-14 9z', left:'M15 5l-7 7 7 7',right:'M9 5l7 7-7 7',
  keyboard:'M2 5h20v14H2zM6 9h.1M10 9h.1M14 9h.1M18 9h.1M6 12h.1M10 12h.1M14 12h.1M18 12h.1M8 15h8',
  note:'M4 3h16v12l-6 6H4zM14 21v-6h6M8 8h8M8 12h5',
  menu:'M3 6h18M3 12h18M3 18h18',close:'M5 5l14 14M19 5 5 19',
  palette:'M12 2C6 2 2 6 2 12s5 10 10 10c4 0 0-6 4-6 9 0 7-14-4-14zM7 12h.2M10 7h.2M15 7h.2M18 11h.2'
}
function icon(name) {
  const svg=document.createElementNS('http://www.w3.org/2000/svg','svg')
  svg.setAttribute('viewBox','0 0 24 24')
  svg.setAttribute('width','18')
  svg.setAttribute('height','18')
  svg.setAttribute('aria-hidden','true')
  svg.innerHTML='<path stroke="currentColor" stroke-linecap="round" stroke-linejoin="round" stroke-width="1.75" fill="none" d="'+icons[name]+'"/>'
  return svg
}
document.querySelectorAll('[data-icon]').forEach(n=>n.prepend(icon(n.dataset.icon)))
const decks=JSON.parse($('data').textContent)
const fold = s=>s.toLowerCase().normalize('NFKD').replace(/\p{M}/gu,'').replace(/[^\p{L}\p{N}]+/gu,' ').trim()
const kinds={song:'Songs',service:'Services',prayer:'Prayers',event:'Events',template:'Templates',uncertain:'Unclassified'}
for(const k of new Set(decks.map(d=>d.kind).sort())) $('kind').add(new Option(kinds[k]||k,k))
// Some imports repeat the refrain verbatim without naming any sections.
function markChoruses(slides){
  const first=new Map()
  for(const s of slides){
    const label=(s.section||s.sectionName||'').trim()
    if(/^(chorus|refrain|koro|korus|tugon|ref\.?|cho\.?)\b/i.test(label)){
      s.chorus=true
    }else if((!label || /^(part|section)\b/i.test(label)) && !s.hidden && s.boxes.length===1 && s.boxes[0].filter(l=>l.trim()).length>=2){
      const key=s.boxes[0].join('\n').trim()
      const earlier=first.get(key)
      if(!earlier)first.set(key,s)
      else if(s.slide>earlier.slide+1)earlier.chorus=s.chorus=true
    }
  }
}
for(const d of decks){
  if(d.kind==='song')markChoruses(d.slides)
  d.key=d.kind+'-'+(d.group||d.id)
  d.terms=fold([d.title,d.source,d.use,...d.aliases||[],...d.tags||[],...d.slides.flatMap(s=>[s.heading,s.sectionName,s.use,...s.boxes.flat()])].join(' '))
}
decks.sort((a,b)=>a.title.localeCompare(b.title))
let deck, service, pages=[], index=0, live=false
const positions=new Map()
const visibleGroups = new Map()
function search(){
  const q=fold($('query').value)
  const kind=$('kind').value
  visibleGroups.clear()
  const results=decks.filter(d=>(!kind||kind===d.kind)&&q.split(' ').every(t=>d.terms.includes(t)))
  if(q)results.sort((a,b)=>Number(fold(b.title).includes(q))-Number(fold(a.title).includes(q)))
  for(const d of results){
    if(!visibleGroups.has(d.key))visibleGroups.set(d.key,[])
    visibleGroups.get(d.key).push(d)
  }
  $('total').textContent=results.length
  const list=$('list')
  list.replaceChildren()
  for(const [key,group] of visibleGroups){
    const first=group[0],row=el('button')
    row.dataset.key=key
    row.setAttribute('aria-current',group.includes(deck))
    row.append(icon(icons[first.kind]?first.kind:'file'),el('span',first.title))
    row.title=first.title
    if(group.length>1)row.append(el('small',group.length+' versions'))
    row.onclick=()=>openDeck(group.includes(deck)?deck:first)
    list.append(row)
  }
  if(!results.length)list.append(el('p','No matches. Try fewer words or a different presentation type.'))
  list.scrollTop=0
}
function openDeck(d){
  if(deck)positions.set(deck.id,number(pages[index]))
  deck=d
  if(d.kind==='service')service=d
  $('resume').hidden=!service||service===d
  if(service&&service!==d){
    $('resume').replaceChildren(icon('left'),el('span','Return to '+service.title))
    $('resume').onclick=()=>openDeck(service)
  }
  document.body.classList.remove('browse')
  $('title').textContent=d.title
  $('title').title=d.title
  document.title=d.title+' · Mass slides'
  const group=decks.filter(x=>x.key===d.key)
  $('version').replaceChildren()
  if(group.length>1){
    const select=el('select')
    select.setAttribute('aria-label','Version')
    for(const x of group)select.add(new Option(x.source+' · '+x.slides.length+' slides',x.id))
    select.value=d.id
    select.onchange=()=>openDeck(group.find(x=>x.id===select.value))
    $('version').append(select)
  }else $('version').textContent=d.source
  for(const row of $('list').querySelectorAll('button'))row.setAttribute('aria-current',visibleGroups.get(row.dataset.key).includes(d))
  layout(0,null,positions.get(d.id))
}
const scenery='<svg aria-hidden="true" class="scenery" viewBox="0 0 1600 900">'+
  Array.from({length:85},(_,i)=>'<circle cx="'+(i*787%1600)+'" cy="'+(i*i*19%570)+'" r="'+(i%3*.44+.7)+'" fill="#ffefd0" opacity="'+(.18+i%5*.09)+'"/>').join('')+
  '<path fill="#718da1" opacity=".42" d="M0 620L100 644 167 638 246 673 338 694 416 689 531 738 599 733 756 768 895 736 977 741 1097 712 1205 700 1290 679 1444 640 1600 610V900H0Z"/>'+
  '<path fill="#355570" d="M0 665L104 699 193 691 323 744 406 739 553 770 654 761 825 797 955 789 1133 747 1200 749 1360 703 1475 696 1600 641V900H0Z"/>'+
  '<path fill="#203e59" d="M0 727L103 725 238 773 319 763 470 811 632 799 845 846 1080 795 1191 809 1430 732 1600 749V900H0Z"/>'+
  '<path fill="#122c47" d="M0 771L202 796 284 826 400 815 613 859 877 874 991 854 1187 850 1381 794 1482 797 1600 778V900H0Z"/></svg>'
const emblem='<svg class="emblem" aria-hidden="true" viewBox="0 0 120 120" stroke="#f7d89e">'+
  Array.from({length:40},(_,i)=>'<path transform="rotate('+i*9+' 60 60)" d="M60 24V'+(i%5===0?2:i%2===0?10:15)+'"/>').join('')+
  '<path stroke-width="3" d="M60 33V89M43 51H77"/></svg>'
function paint(screen,s){
  const slide=el('div',null,'slide')
  if(s.lyricSize)slide.style.setProperty("--lyric-size",s.lyricSize+"cqh")
  if(s.chorus)slide.classList.add('chorus')
  if(s.boxes.length>10)slide.classList.add('dense')
  slide.dataset.type=s.type||'text'
  if(document.body.dataset.theme==='dawn'){
    slide.innerHTML=scenery+(s.type==='card'?emblem:'')
  }
  const heading=s.heading??(deck.kind==='song'&&(s.boxes.length||s.type==='card')&&
    ['paper','ink'].includes(document.body.dataset.theme)?deck.title:null)
  if(heading)slide.append(el('div',heading,'heading'))
  for(const box of s.boxes){
    const body=el('div',null,'box')
    if(s.lyricSize){
      // Balance wrapped words independently within each authored line.
      for(const line of box)body.append(el('div',line||'\u00a0'))
    }else body.textContent=box.join('\n')
    slide.append(body)
  }
  const labels=[s.section,s.use,s.credit,...s.caption||[],...s.footer||[]].filter(Boolean)
  if(labels.length)slide.append(el('div',labels.join('\n'),'minor'))
  screen.replaceChildren(slide)
  if(s.scale)slide.style.zoom=s.scale
  return slide
}
function fits(s){
  const slide=paint($('measure'),s)
  return slide.scrollHeight<=slide.clientHeight+1 && slide.scrollWidth<=slide.clientWidth+1
}
function fitLyrics(s){
  // Use the same size for verses and refrains. Only shrink dense slides.
  const target=115 // tenths of a percent of slide height
  const slide=paint($('measure'),{...s,lyricSize:target/10})
  if(slide.scrollHeight<=slide.clientHeight && slide.scrollWidth<=slide.clientWidth){
    return {...s,lyricSize:target/10}
  }
  let low=s.boxes.length>1?30:50
  let high=target-1
  while(low<high){
    const mid=Math.ceil((low+high)/2)
    slide.style.setProperty("--lyric-size",mid/10+"cqh")
    if(slide.scrollHeight<=slide.clientHeight && slide.scrollWidth<=slide.clientWidth)low=mid
    else high=mid-1
  }
  return {...s,lyricSize:low/10}
}
function pagesForSlide(s){
  if(!['paper','ink'].includes(document.body.dataset.theme) || deck.kind!=='song' ||
    !s.boxes.length || s.boxes.length>10 || s.type==='card' || s.media?.length){
    return paginate(s,fits)
  }
  const fitted=fitLyrics(s)
  if(fits(fitted))return [fitted]
  return paginate(fitted,fits).map(page=>page.needsReview?page:fitLyrics(page))
}
function layout(target,anchor,saved){
  document.body.dataset.theme=$('theme').value
  pages=deck.slides.flatMap(pagesForSlide)
  const strip=$('strip')
  strip.replaceChildren()
  for(const [i,s] of pages.entries()){
    if(s.needsReview){
      s.scale=1
      while(s.scale>.3&&!fits(s))s.scale-=.05
    }
    const b=el('button'),screen=el('div',null,'screen')
    const name=number(s)+(s.hidden?' · Hidden':'')
    b.setAttribute('aria-label','Slide '+name)
    screen.setAttribute('aria-hidden','true')
    paint(screen,s)
    b.append(screen,el('span',name))
    b.onclick=()=>show(i)
    strip.append(b)
  }
  if(saved){
    target=pages.findIndex(s=>number(s)===saved)
    if(target<0)target=pages.findIndex(s=>s.slide===Math.floor(Number(saved)))
  }else if(anchor){
    const exact=pages.findIndex(s=>number(s)===number(anchor))
    target=exact>=0?exact:pages.findIndex(s=>s.slide===anchor.slide)
  }else target=pages.findIndex(s=>!s.hidden)
  show(Math.min(Math.max(0,target),pages.length-1))
}
function number(s){return s.slide+(s.part?'.'+s.part:'')}
function step(dir){
  let i=index+dir
  while(pages[i]?.hidden)i+=dir
  return pages[i]?i:-1
}
function show(i){
  if(!pages[i])return
  index=i
  const s=pages[i]
  document.body.classList.remove('black')
  paint($('preview'),s)
  $('section').textContent=[s.hidden?'Hidden':'',s.sectionName||s.section||s.use||''].filter(Boolean).join(' · ')
  $('counter').textContent=number(s)+' / '+deck.slides.length
  $('back').disabled=step(-1)<0
  $('next').disabled=step(1)<0
  $('present').disabled=!!s.hidden
  $('notes').classList.toggle('has',!!s.notes)
  $('noteText').textContent=s.notes||'No notes for this slide.'
  $('warning').textContent=[s.media?.length?'Original media is omitted in this text viewer.':'',s.needsReview?'Check fit before presenting.':''].filter(Boolean).join(' ')
  $('warning').hidden=!$('warning').textContent
  const strip=$('strip')
  strip.querySelector('[aria-current=true]')?.removeAttribute('aria-current')
  const active=strip.children[i]
  active.setAttribute('aria-current','true')
  if(!live)active.scrollIntoView({block:'nearest',inline:'nearest'})
}
function exit(){
  live=false
  document.body.classList.remove('live','black')
  if(document.fullscreenElement)document.exitFullscreen().catch(()=>{})
  show(index)
}
async function present(){
  if(pages[index].hidden)return
  document.activeElement.blur()
  live=true
  document.body.classList.add('live')
  try{ await $('stage').requestFullscreen() }catch{ /* Keep the window-sized projection. */ }
}
document.addEventListener('fullscreenchange',()=>{if(live&&!document.fullscreenElement)exit()})
$('stage').onclick=e=>{
  if(!live)return
  if(e.clientY<65&&e.clientX>innerWidth-65)exit()
  else show(step(e.clientX<innerWidth*.25?-1:1))
}
$('present').onclick=present
$('next').onclick=()=>show(step(1))
$('back').onclick=()=>show(step(-1))
$('query').oninput=search
$('kind').onchange=search
$('theme').onchange=()=>layout(index,pages[index])
$('notes').onclick=()=>{
  $('noteText').hidden=!$('noteText').hidden
  $('notes').setAttribute('aria-expanded',!$('noteText').hidden)
}
$('openLib').onclick=()=>{document.body.classList.add('browse');$('query').focus()}
$('closeLib').onclick=()=>document.body.classList.remove('browse')
$('help').onclick=()=>$('shortcuts').showModal()
document.addEventListener('keydown',e=>{
  if(e.metaKey||e.ctrlKey||e.altKey||$('shortcuts').open)return
  if(e.key==='Escape'){
    if(live)exit()
    else{document.body.classList.remove('browse');document.activeElement.blur()}
    return
  }
  if(!live&&e.target.matches('input,select')){
    if(e.target===$('query')&&e.key==='Enter'){$('list').querySelector('button')?.click();e.target.blur()}
    return
  }
  if(e.key===' '&&e.target.matches('button')&&!live)return
  if(['ArrowRight','PageDown',' ','ArrowDown'].includes(e.key))show(step(1))
  else if(['ArrowLeft','PageUp','ArrowUp'].includes(e.key))show(step(-1))
  else if(e.key==='Home')show(pages.findIndex(s=>!s.hidden))
  else if(e.key==='End')show(pages.findLastIndex(s=>!s.hidden))
  else if(e.key==='/'&&!live){$('openLib').click();$('query').select()}
  else if(e.key==='?'&&!live)$('help').click()
  else if(e.key.toLowerCase()==='f')live?exit():present()
  else if(e.key.toLowerCase()==='b'&&live)document.body.classList.toggle('black')
  else return
  e.preventDefault()
})
search()
// Measure with the embedded font before splitting slides into pages.
document.fonts.load('400 76px Inter').catch(()=>{}).finally(()=>{
  if(!deck)openDeck(decks.find(d=>d.id==='all-my-days-pptx-25bfef66')||decks[0])
})
