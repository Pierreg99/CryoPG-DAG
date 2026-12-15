import test from "node:test";
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {once} from "node:events";
import {createInterface} from "node:readline";
import {readFile} from "node:fs/promises";
import {resolve} from "node:path";
import {DagClient} from "./index.mjs";
test("loopback restrictions",()=>{for(const u of ["https://example.com","http://localhost:8001","http://127.0.0.1:8001/path"])assert.throws(()=>new DagClient(u));});
test("real TypeScript-declared client to Python REST to Rust core",async()=>{
  const process=spawn("python3",["-m","cryopg_dag_sdk.rest","--binary",resolve(globalThis.process.env.DAG_BINARY),"--port","0"],{stdio:["ignore","pipe","inherit"]});
  const exit=once(process,"exit");
  const lines=createInterface({input:process.stdout});
  let timer;
  try{
    const [port]=await Promise.race([once(lines,"line"),exit.then(()=>{throw Error("server exited");}),new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error("server timeout")),5000);})]);
    clearTimeout(timer);
    const client=new DagClient("http://127.0.0.1:"+port);
    const ir=await readFile(new URL("../../examples/diamond.dag",import.meta.url),"utf8");
    assert.deepEqual((await client.analyze(ir)).critical,{duration:"8",nodes:["a","b","d"]});
    await assert.rejects(client.analyze("invalid"));
  }finally{clearTimeout(timer);lines.close();process.kill();await exit;}
});
