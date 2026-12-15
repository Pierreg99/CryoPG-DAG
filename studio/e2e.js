"use strict";
const result=document.getElementById("result"),frame=document.querySelector("iframe");
function verify(){
  if(result.textContent!=="PENDING")return;
  try{
    const d=frame.contentDocument,w=frame.contentWindow,$=id=>d.getElementById(id);
    const check=(v,m)=>{if(!v)throw Error(m);};
    const set=(id,v)=>{$(id).value=v;};
    const submit=id=>$(id).dispatchEvent(new w.Event("submit",{bubbles:true,cancelable:true}));
    $("example").click();
    check($("critical").textContent.includes("a → b → d")&&$("critical").textContent.includes("8"),"example path");
    check($("timeline").rows.length===4,"timeline");
    set("node-id","e");set("node-duration","4");submit("node-form");
    set("from","d");set("to","e");submit("edge-form");
    check($("critical").textContent.includes("12"),"new edge");
    set("from","e");set("to","a");submit("edge-form");
    check($("error").textContent.includes("Cycle"),"cycle rejection");
    set("selected-node","c");set("new-duration","12");submit("update-form");
    check($("critical").textContent.includes("19"),"edit duration");
    $("export").click();const saved=$("ir").value;
    check(saved.includes("node c 12")&&saved.includes("edge d e")&&!saved.includes("edge e a"),"export");
    set("selected-node","e");$("remove-node").click();check($("timeline").rows.length===4,"remove");
    set("ir",saved);$("import").click();check($("timeline").rows.length===5,"import");
    set("from","d");set("to","e");$("remove-edge").click();check($("critical").textContent.includes("15"),"remove edge");
    set("ir","invalid");$("import").click();check($("error").textContent.includes("version"),"invalid import");
    check($("timeline").rows.length===5,"failed import atomic");
    check($("graph").querySelectorAll("rect").length===5,"SVG nodes");
    result.textContent="STUDIO_BROWSER_PASS";
  }catch(e){result.textContent="STUDIO_BROWSER_FAIL: "+e.message;}
}
frame.addEventListener("load",verify);
if(frame.contentDocument?.readyState==="complete"&&frame.contentDocument.getElementById("example"))verify();
