/* Bounded CRYODAG 1 editor; no execution or external requests. */
(function(root,factory){
  const api=factory();
  if(typeof module==="object"&&module.exports)module.exports=api;
  else root.DagModel=api;
})(typeof globalThis==="object"?globalThis:this,()=>{
  "use strict";
  const MAX_NODES=200,MAX_EDGES=1000,MAX_BYTES=16*1024*1024,MAX_U64=(1n<<64n)-1n;
  const validId=id=>typeof id==="string"&&/^[A-Za-z0-9_.-]{1,128}$/.test(id);
  function duration(raw){
    if(typeof raw!=="string"||!/^\d+$/.test(raw)||raw.length>128)throw Error("Invalid duration");
    const v=BigInt(raw);
    if(v<1n||v>MAX_U64)throw Error("Invalid duration");
    return v;
  }
  class Graph{
    #nodes=new Map();#edges=new Map();
    get ids(){return [...this.#nodes.keys()].sort();}
    get edges(){return this.ids.flatMap(a=>[...this.#edges.get(a)].sort().map(b=>[a,b]));}
    get nodeCount(){return this.#nodes.size;}
    get edgeCount(){return [...this.#edges.values()].reduce((n,s)=>n+s.size,0);}
    getDuration(id){if(!this.#nodes.has(id))throw Error("Unknown node");return this.#nodes.get(id).toString();}
    addNode(id,raw){
      if(!validId(id)||this.#nodes.has(id)||this.nodeCount>=MAX_NODES)throw Error("Invalid, duplicate or excess node");
      const d=duration(raw);this.#nodes.set(id,d);this.#edges.set(id,new Set());
    }
    updateNode(id,raw){if(!this.#nodes.has(id))throw Error("Unknown node");this.#nodes.set(id,duration(raw));}
    removeNode(id){
      if(!this.#nodes.has(id))throw Error("Unknown node");
      this.#nodes.delete(id);this.#edges.delete(id);
      for(const targets of this.#edges.values())targets.delete(id);
    }
    addEdge(a,b){
      if(!this.#nodes.has(a)||!this.#nodes.has(b)||a===b||this.#edges.get(a).has(b)||this.edgeCount>=MAX_EDGES)throw Error("Invalid, duplicate or excess edge");
      const targets=this.#edges.get(a);targets.add(b);
      try{this.plan();}catch(e){targets.delete(b);throw e;}
    }
    removeEdge(a,b){if(!this.#edges.get(a)?.delete(b))throw Error("Unknown edge");}
    plan(){
      const indegree=new Map(this.ids.map(id=>[id,0]));
      for(const [,b] of this.edges)indegree.set(b,indegree.get(b)+1);
      const ready=this.ids.filter(id=>indegree.get(id)===0),order=[];
      while(ready.length){
        ready.sort();const id=ready.shift();order.push(id);
        for(const target of this.#edges.get(id)){
          const d=indegree.get(target)-1;indegree.set(target,d);if(d===0)ready.push(target);
        }
      }
      if(order.length!==this.nodeCount)throw Error("Cycle detected");
      return order;
    }
    analyze(){
      const order=this.plan(),finish=new Map(),start=new Map(),parent=new Map(),layers=new Map();
      for(const id of order){start.set(id,0n);layers.set(id,0);}
      for(const id of order){
        const f=start.get(id)+this.#nodes.get(id);
        if(f>MAX_U64)throw Error("Duration overflow");
        finish.set(id,f);
        for(const target of this.#edges.get(id)){
          if(f>start.get(target)||(f===start.get(target)&&id<(parent.get(target)||"\uffff"))){
            start.set(target,f);parent.set(target,id);
          }
          layers.set(target,Math.max(layers.get(target),layers.get(id)+1));
        }
      }
      let end=null,total=0n;
      for(const id of this.ids){if(finish.get(id)>total){total=finish.get(id);end=id;}}
      const critical=[];
      while(end!==null){critical.unshift(end);end=parent.get(end)||null;}
      return {order,critical,duration:total.toString(),rows:order.map(id=>({id,start:start.get(id).toString(),finish:finish.get(id).toString(),layer:layers.get(id)}))};
    }
    canonical(){return ["CRYODAG 1",...this.ids.map(id=>"node "+id+" "+this.getDuration(id)),...this.edges.map(([a,b])=>"edge "+a+" "+b)].join("\n")+"\n";}
    static parse(input){
      if(typeof input!=="string"||new TextEncoder().encode(input).length>MAX_BYTES)throw Error("Import too large");
      const lines=input.split(/\r?\n/);
      if(lines.at(-1)==="")lines.pop();
      if(lines.shift()!=="CRYODAG 1")throw Error("Unsupported IR version");
      const g=new Graph();let edgeSection=false;
      for(let i=0;i<lines.length;i++){
        const f=lines[i].split(" ");
        try{
          if(f.length!==3)throw Error("Invalid record");
          if(f[0]==="node"&&!edgeSection)g.addNode(f[1],f[2]);
          else if(f[0]==="edge"){edgeSection=true;g.addEdge(f[1],f[2]);}
          else throw Error("Invalid record order");
        }catch(e){throw Error("Line "+(i+2)+": "+e.message);}
      }
      return g;
    }
  }
  return {Graph,MAX_NODES,MAX_EDGES};
});
