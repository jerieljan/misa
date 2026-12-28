import {paginate} from '../tools/paginate.mjs'
// Use one sort key for all arrangements so spelling and punctuation
// differences cannot undo the catalog's preferred order.
export function byGroupTitle(decks){
  const titles=new Map()
  for(const d of decks){
    if(d.kind==='song' && d.group && !titles.has(d.group))titles.set(d.group,d.title)
  }
  const title=d=>d.kind==='song' ? titles.get(d.group)??d.title : d.title
  return (a,b)=>title(a).localeCompare(title(b))
}
export const el = (tag, text, cls) => {
  const node = document.createElement(tag)
  if (text != null) node.textContent = text
  if (cls) node.className = cls
  return node
}
export function markChoruses(slides){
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
const scenery='<svg aria-hidden="true" class="scenery" viewBox="0 0 1600 900">'+
  Array.from({length:85},(_,i)=>'<circle cx="'+(i*787%1600)+'" cy="'+(i*i*19%570)+'" r="'+(i%3*.44+.7)+'" fill="#ffefd0" opacity="'+(.18+i%5*.09)+'"/>').join('')+
  '<path fill="#718da1" opacity=".42" d="M0 620L100 644 167 638 246 673 338 694 416 689 531 738 599 733 756 768 895 736 977 741 1097 712 1205 700 1290 679 1444 640 1600 610V900H0Z"/>'+
  '<path fill="#355570" d="M0 665L104 699 193 691 323 744 406 739 553 770 654 761 825 797 955 789 1133 747 1200 749 1360 703 1475 696 1600 641V900H0Z"/>'+
  '<path fill="#203e59" d="M0 727L103 725 238 773 319 763 470 811 632 799 845 846 1080 795 1191 809 1430 732 1600 749V900H0Z"/>'+
  '<path fill="#122c47" d="M0 771L202 796 284 826 400 815 613 859 877 874 991 854 1187 850 1381 794 1482 797 1600 778V900H0Z"/></svg>'
const emblem='<svg class="emblem" aria-hidden="true" viewBox="0 0 120 120" stroke="#f7d89e">'+
  Array.from({length:40},(_,i)=>'<path transform="rotate('+i*9+' 60 60)" d="M60 24V'+(i%5===0?2:i%2===0?10:15)+'"/>').join('')+
  '<path stroke-width="3" d="M60 33V89M43 51H77"/></svg>'

export function renderer(deck,theme,measure){
  function paint(screen,s){
    const slide=el('div',null,'slide')
    if(s.layout==='fixed'){
      // Match the author's reference coordinates without invoking browser pagination.
      slide.style.cssText='position:relative;display:block;padding:0;text-align:left'
      const place=(text,x,y,size,heading=false)=>{
        if(!text)return y
        const block=el('div',text)
        block.style.cssText='position:absolute;white-space:pre;font-family:Inter,sans-serif;line-height:1.2;'+
          'left:'+x/16+'%;top:'+y/9+'%;font-size:'+size/9+'cqh;font-weight:'+(heading?700:400)
        slide.append(block)
        return y+text.split('\n').length*size*1.2
      }
      let top=place(s.heading,88,54,48,true)
      s.boxes.forEach((box,i)=>{
        const {x,y,size}=s.placements?.[i]??{x:88,y:top,size:72}
        top=place(box.join('\n'),x,y,size)+18
      })
      const footer=[s.section,s.use,s.credit,...s.caption||[],...s.footer||[]].filter(Boolean).join('\n')
      place(footer,88,846-footer.split('\n').length*36,30)
      screen.replaceChildren(slide)
      return slide
    }
    if(s.lyricSize)slide.style.setProperty("--lyric-size",s.lyricSize+"cqh")
    if(s.chorus)slide.classList.add('chorus')
    if(s.boxes.length>10)slide.classList.add('dense')
    slide.dataset.type=s.type||'text'
    if(theme==='dawn'){
      slide.innerHTML=scenery+(s.type==='card'?emblem:'')
    }
    const heading=s.heading??(deck.kind==='song'&&(s.boxes.length||s.type==='card')&&
      ['paper','ink'].includes(theme)?deck.title:null)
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
    const slide=paint(measure,s)
    return slide.scrollHeight<=slide.clientHeight+1 && slide.scrollWidth<=slide.clientWidth+1
  }
  function fitLyrics(s){
    // Use the same size for verses and refrains. Only shrink dense slides.
    const target=115 // tenths of a percent of slide height
    const slide=paint(measure,{...s,lyricSize:target/10})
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
    if(s.layout==='fixed')return [{...s,needsReview:!fits(s)}]
    if(!['paper','ink'].includes(theme) || deck.kind!=='song' ||
      !s.boxes.length || s.boxes.length>10 || s.type==='card' || s.media?.length){
      return paginate(s,fits)
    }
    const fitted=fitLyrics(s)
    if(fits(fitted))return [fitted]
    return paginate(fitted,fits).map(page=>page.needsReview?page:fitLyrics(page))
  }
  function pages(){
    measure.parentElement.dataset.theme=theme
    return deck.slides.flatMap(pagesForSlide).map(page=>{
      if(!page.needsReview||page.layout==='fixed')return page
      const s={...page,scale:1}
      while(s.scale>.3&&!fits(s))s.scale-=.05
      return s
    })
  }
  return {paint,pages}
}
