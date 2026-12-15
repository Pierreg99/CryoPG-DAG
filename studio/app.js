"use strict";
const $=id=>document.getElementById(id);
const svgNS="http://www.w3.org/2000/svg";
const EXAMPLE="CRYODAG 1\nnode a 2\nnode b 5\nnode c 3\nnode d 1\nedge a b\nedge a c\nedge b d\nedge c d\n";
let model=new DagModel.Graph();
function svg(tag,attrs={},text){
  const el=document.createElementNS(svgNS,tag);
  for(const [k,v] of Object.entries(attrs))el.setAttribute(k,String(v));
  if(text!==undefined)el.textContent=text;
  return el;
}
function render(){
  const ids=model.ids;
  for(const name of ["selected-node","from","to"]){
    const select=$(name),old=select.value;
    select.replaceChildren(...ids.map(id=>new Option(id,id)));
    if(ids.includes(old))select.value=old;
  }
  const graph=$("graph"),timeline=$("timeline");
  timeline.replaceChildren();
  graph.replaceChildren(svg("title",{id:"graph-title"},"Graph nodes and directed dependency edges"));
  const defs=svg("defs");
  for(const [id,color] of [["arrow","#90b8e3"],["critical-arrow","#86efac"]]){
    const marker=svg("marker",{id,markerWidth:8,markerHeight:8,refX:7,refY:4,orient:"auto"});
    marker.append(svg("path",{d:"M0 0L8 4L0 8Z",fill:color}));defs.append(marker);
  }
  graph.append(defs);
  const a=model.analyze(),critical=new Set(a.critical),positions=new Map(),counts=new Map();
  $("critical").textContent="Critical path: "+(a.critical.join(" → ")||"none")+" · duration "+a.duration;
  for(const row of a.rows){
    const index=counts.get(row.layer)||0;counts.set(row.layer,index+1);
    positions.set(row.id,{x:20+row.layer*174,y:20+index*68});
    const tr=document.createElement("tr");
    for(const value of [row.id,row.start,row.finish,critical.has(row.id)?"Yes":"No"]){
      const td=document.createElement("td");td.textContent=value;tr.append(td);
    }
    timeline.append(tr);
  }
  const width=Math.max(400,...[...positions.values()].map(p=>p.x+155));
  const height=Math.max(120,...[...positions.values()].map(p=>p.y+55));
  graph.setAttribute("viewBox","0 0 "+width+" "+height);
  graph.setAttribute("height",String(Math.min(height,900)));
  for(const [from,to] of model.edges){
    const source=positions.get(from),target=positions.get(to);
    const isCritical=critical.has(from)&&critical.has(to)&&a.critical.indexOf(to)===a.critical.indexOf(from)+1;
    graph.append(svg("path",{d:"M"+(source.x+130)+" "+(source.y+23)+" L"+(target.x-4)+" "+(target.y+23),class:isCritical?"critical-edge":"edge","marker-end":"url(#"+(isCritical?"critical-arrow":"arrow")+")"}));
  }
  for(const id of ids){
    const p=positions.get(id);
    const g=svg("g");
    g.append(svg("rect",{x:p.x,y:p.y,width:130,height:46,rx:8,class:critical.has(id)?"critical-node":"node"}));
    g.append(svg("title",{},id+" · duration "+model.getDuration(id)));
    g.append(svg("text",{x:p.x+9,y:p.y+18},id.length>16?id.slice(0,13)+"…":id));
    g.append(svg("text",{x:p.x+9,y:p.y+35},"Duration "+model.getDuration(id).slice(0,15)));
    graph.append(g);
  }
  $("status").textContent=ids.length+" nodes · "+model.edgeCount+" edges";
}
function apply(fn){
  $("error").textContent="";
  const before=model.canonical();
  try{fn();model.analyze();render();}catch(e){model=DagModel.Graph.parse(before);render();$("error").textContent=e.message;}
}
$("node-form").addEventListener("submit",e=>{e.preventDefault();apply(()=>model.addNode($("node-id").value,$("node-duration").value));});
$("update-form").addEventListener("submit",e=>{e.preventDefault();apply(()=>model.updateNode($("selected-node").value,$("new-duration").value));});
$("remove-node").addEventListener("click",()=>apply(()=>model.removeNode($("selected-node").value)));
$("edge-form").addEventListener("submit",e=>{e.preventDefault();apply(()=>model.addEdge($("from").value,$("to").value));});
$("remove-edge").addEventListener("click",()=>apply(()=>model.removeEdge($("from").value,$("to").value)));
$("import").addEventListener("click",()=>apply(()=>{const imported=DagModel.Graph.parse($("ir").value);imported.analyze();model=imported;}));
$("export").addEventListener("click",()=>apply(()=>{$("ir").value=model.canonical();}));
$("example").addEventListener("click",()=>apply(()=>{model=DagModel.Graph.parse(EXAMPLE);$("ir").value=model.canonical();}));
render();
