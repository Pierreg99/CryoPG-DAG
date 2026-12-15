/** Node/local loopback client for the read-only v1 REST API. */
export class DagClient {
  #base;
  constructor(base) {
    const url=new URL(base);
    if(url.protocol!=="http:"||url.hostname!=="127.0.0.1"||!url.port||url.username||url.password||url.pathname!=="/"||url.search||url.hash)throw Error("Loopback HTTP endpoint required");
    this.#base=url.origin;
  }
  async analyze(ir) {
    if(typeof ir!=="string"||new TextEncoder().encode(ir).length>1024*1024)throw Error("Invalid IR");
    const response=await fetch(this.#base+"/v1/analyze",{method:"POST",headers:{"Content-Type":"application/json"},
      body:JSON.stringify({ir}),signal:AbortSignal.timeout(20000),redirect:"error"});
    if(!response.ok)throw Error("Graph analysis rejected");
    return response.json();
  }
}
