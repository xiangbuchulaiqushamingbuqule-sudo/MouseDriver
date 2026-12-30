// Capture the first transfer on an offline WebHID double. No native device access.
import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
const module=path.resolve(process.argv[2],'dist/drivers/registry.js');
const {DEVICE_DRIVERS:drivers}=await import(pathToFileURL(module));
const samples=JSON.parse(fs.readFileSync('protocol/tests/catalog.json'));
const timeout=globalThis.setTimeout;
globalThis.window=globalThis;
const timers=[];
globalThis.setTimeout=(f,ms,...a)=>{const t=timeout(f,Math.min(ms,20),...a).unref();timers.push(t);return t};
globalThis.setInterval=()=>0;
const output=[],passive={};
const store=new Map();
Object.defineProperty(globalThis,"localStorage",{value:{getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,String(v))}});
for(const [i,d] of samples){
 const [vendorId,productId,usagePage,usage,productName,fields,extra=[]]=d;
 const reports=mask=>fields.filter(([type])=>type&mask).map(([,reportId,n])=>({reportId,items:[{reportSize:8,reportCount:n,isConstant:false}]}));
 let mark;const captured=new Promise(resolve=>mark=resolve);
 const stop=(type,id,body=[])=>{
  const bytes=body instanceof DataView?new Uint8Array(body.buffer,body.byteOffset,body.byteLength):body instanceof ArrayBuffer?new Uint8Array(body):body;
  mark([type,id,...bytes]);return new Promise(()=>{});
 };
 const device={vendorId,productId,productName,usagePage,usage,collections:[{usagePage,usage,type:1,children:[],inputReports:reports(1),outputReports:reports(2),featureReports:reports(4)},...extra.map(([usagePage,usage])=>({usagePage,usage,children:[],inputReports:[],outputReports:[],featureReports:[]}))],opened:false,
 addEventListener(){},removeEventListener(){},async open(){this.opened=true},async close(){this.opened=false},
 sendReport:(id,b)=>stop('out',id,b),sendFeatureReport:(id,b)=>stop('set',id,b),receiveFeatureReport:id=>stop('get',id)};
 navigator.hid={getDevices:async()=>[device]};
 const run=async()=>{try{const client=drivers[i].create(device);await client.open();const result=await client.readStatus(false);
   passive[i]=Object.fromEntries(['brand','name','dpi','batteryPercent','batteryState','pollingRateHz','supportedPollingRates','connectionType','dpiStages','activeDpiStage'].filter(k=>result[k]!==undefined).map(k=>[k,result[k]]));
   return null}catch(err){console.warn(i,err.message);return null}};
 const transfer=await Promise.race([captured,run(),new Promise(resolve=>timeout(()=>resolve(null),250))]);
 for(const t of timers.splice(0))clearTimeout(t);
 // The first identification frame contains four fresh random bytes plus checksum.
 if(i>=22&&i<=26&&transfer){for(const j of [7,8,9,10,17])transfer[j]=null;}
 if(i===31&&transfer)transfer[4]=null; // per-session software ID
 if(i===45&&transfer)transfer.fill(null,8,16); // report timestamp
 output.push(transfer);
}
console.log('Packets',output.filter(Boolean).length,'listen-only or no transfer',output.map((e,i)=>e?null:i).filter(i=>i!==null));
fs.writeFileSync(process.argv[3]??'protocol/tests/probes.json','[\n'+output.map(p=>JSON.stringify(p)).join(',\n')+'\n]\n');
fs.writeFileSync(process.argv[4]??'protocol/tests/passive.json',JSON.stringify(passive,null,2)+'\n');
process.exit(0);
