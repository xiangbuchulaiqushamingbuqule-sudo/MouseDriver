// Replay the same offline traces against the unmodified upstream registry.
// No operating system HID handles are created. Usage is documented in protocol/README.md.
import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import {isDeepStrictEqual} from 'node:util';
const pkg=path.resolve(process.argv[2]);
const meta=JSON.parse(fs.readFileSync(path.join(pkg,'package.json')));
if(meta.name!=='@openmouse/protocol'||meta.version!=='0.92.0')throw Error('Expected OpenMouse 0.92.0');
import {registerHooks} from 'node:module';
const registryUrl=pathToFileURL(path.join(pkg,'dist/drivers/registry.js'));
// Several clients cache the assumed stage by PID at module scope. Isolate
// each independent command just as Rust starts it in a new Session.
registerHooks({resolve(spec,context,next){
 const result=next(spec,context);
 const query=context.parentURL?.startsWith("file:")&&new URL(context.parentURL).search;
 if(!query||!result.url.startsWith("file:"))return result;
 const target=new URL(result.url);target.search=query;
 return {...result,url:target.href};
}});
const file=process.argv[3]??'protocol/tests/traces.json';
const records=JSON.parse(fs.readFileSync(file));
function expand(groups){
 const descriptors=JSON.parse(fs.readFileSync(path.join(path.dirname(file),'traces.json')));
 return groups.flatMap(({id,ops,sequences})=>sequences.map(({command,packets,expected,rejected})=>({
  id,d:descriptors[id].d,trace:packets.map(i=>ops[i]),settings:[command],expected,rejected,group:command[0]
 })));
}
const cases=records[0]?.sequences?expand(records):records;
const log=console.log.bind(console);
console.info=console.debug=console.log=()=>{};
const timeout=globalThis.setTimeout;
const timers=new Set(),store=new Map();
globalThis.window=globalThis;
globalThis.setTimeout=(f,ms,...a)=>{
 const t=timeout(f,Math.min(120,ms),...a);
 timers.add(t);return t;
};
globalThis.setInterval=()=>0;
Object.defineProperty(globalThis,'localStorage',{value:{
 getItem:k=>store.get(k)??null,setItem:(k,v)=>store.set(k,String(v)),
 removeItem:k=>store.delete(k),clear:()=>store.clear()
}});
function view(hex){
 const b=Uint8Array.from(Buffer.from(hex,'hex'));
 return new DataView(b.buffer);
}
const bytes=b=>b instanceof ArrayBuffer||Array.isArray(b)?Buffer.from(b):Buffer.from(b.buffer,b.byteOffset,b.byteLength);
// Exercise real setting methods only on the in-memory device. Stop at the first
// I/O boundary. A command may begin with a read-before-write to preserve bytes.
function controls(id,c,s,options){
 const ui=s.ui??{}, actions=[];
 if(ui.receiverOnly||ui.settingsReady===false)return actions;
 const table=s.dpiStages??[],has=k=>typeof c[k]==='function';
 const stage=Number.isInteger(s.activeDpiStage)?s.activeDpiStage:0;
 const edit=ui.dpiStageEditor?.stageLimits?.[stage]??ui.dpiStageEditor;
 const current=table[stage]??s.dpi;
 const choices=edit?.dpiValues??(options?.length?options:[800,1600,1200,400,3200]);
 const val=[800,1600,1200,400,3200,...choices].find(d=>choices.includes(d)&&d!==current && d>0 && (!edit?.minDpi||d>=edit.minDpi) && (!edit?.maxDpi||d<=edit.maxDpi));
 if(table.length&&has('setActiveDpiStage')&&table.length>1)actions.push(['stage',(stage+1)%table.length]);
 if(val && table.length && ['setDpiStageValue','setDpiStageAxes','setDpiForStage','setDpiForSlot'].some(has))actions.push(['edit',stage,val]);
 else if(val&&s.dpi>0&&has('setDpi')&&(!table.length||!has('setActiveDpiStage'))) actions.push(['dpi',val]);
 const rate=s.supportedPollingRates?.find(h=>h>0&&h!==s.pollingRateHz);
 if(rate&&has('setPollingRate')&&!ui.pollingReadOnly&&!ui.hidePollingCard)actions.push(['rate',rate]);
 return actions;
}
function invoke(c,[op,n,m]){
 switch(op){
  case 'dpi':return c.setDpi(n);
  case 'stage':return c.setActiveDpiStage(n);
  case 'rate':return c.setPollingRate(n);
  case 'edit':
   if(c.setDpiStageValue)return c.setDpiStageValue(n,m);
   if(c.setDpiStageAxes)return c.setDpiStageAxes(n,m,m);
   if(c.setDpiForStage)return c.setDpiForStage(m,m,n);
   return c.setDpiForSlot(m,m,n);
 }
 throw Error('unknown setting');
}
const checkControls=process.argv[4];
if(checkControls&&records[0]?.sequences)throw Error("Generate first requests from traces.json only");
const writes=[];
async function run({id,d,peers=[],trace,settings,expected,rejected,group},which=0){
 let first;
 const {DEVICE_DRIVERS:registry}=await import(registryUrl.href+"?command="+(group??which));
 let index=0,error,softwareId=0;
 const handlers=[d,...peers].map(()=>new Set());
 function fail(s){error??=new Error(index+' '+s);throw error}
 function incoming(){
  while(trace[index]?.[0]==='i'){
   const port=trace[index][4]??0;
   const listeners=handlers[port],dev=devices[port];
   if(!listeners?.size)return;
   const [,reportId,hex]=trace[index++];
   const event={type:'inputreport',target:dev,device:dev,reportId:reportId??0,data:view(hex)};
   if(id===31)event.data.setUint8(2,(event.data.getUint8(2)&240)|softwareId);
   for(const f of [...listeners])f.call(dev,event);
  }
 }
 async function transfer(port,type,idCode,data){
  if(first){
   const buf=data===undefined?Buffer.alloc(0):Buffer.from(bytes(data));
   if(id===31&&buf.length>2)buf[2]&=240;
   if(id===45&&buf.length===64&&buf[0]===141)buf.fill(0,6,14);
   first([type,idCode,buf.toString('hex')]);return new Promise(()=>{});
  }
  const [op,report,body,failure,endpoint=0]=trace[index]??[];
  if(port!==endpoint)fail('expected interface '+endpoint+', got '+port);
  if(op!==type||idCode!==report)fail(`expected ${op}/${report}, got ${type}/${idCode}`);
  index++;
  if(data!==undefined){
   const packet=bytes(data),ref=Buffer.from(body,'hex');
   if(((id>=22&&id<=26)||id===69)&&packet.length===16&&packet[0]===1&&ref.length===16){
    if((packet.reduce((n,v)=>n+v,report)&255)!==85)fail('nonce checksum');
    packet.copy(ref,5,5,9);ref[15]=packet[15];
   }
   if(id===31){
    softwareId=packet[2]&15;
    if(![2,3,4,6,9,14].includes(softwareId))fail('HID++ software ID');
    ref[2]=(ref[2]&240)|softwareId;
   }
   if(id===45 && packet[0]===0x8d && packet[1]===1 && packet[2]===13 && packet[3]===3){
    if(Math.abs(Number(packet.readBigUInt64LE(6))-Date.now()/1000)>10)fail('clock');
    packet.copy(ref,6,6,14);
   }
   if(!packet.equals(ref))fail('wrong bytes '+packet.subarray(0,5).toString('hex'));
  }
  if(failure)throw Error(failure);
  incoming();
  if(data===undefined)return view(body);
 }
 // Each physical interface has its own listeners. Missing WebHID arrays
 // in minimal test doubles are empty arrays in a real collection.
 const collection=c=>({featureReports:[],outputReports:[],inputReports:[],...c,
   children:(c.children??[]).map(collection)});
 const devices=[d,...peers].map((desc,port)=>{
  const listeners=handlers[port];
  const target={vendorId:desc.v,productId:desc.p,productName:desc.n,
   collections:(desc.c??[]).map(collection),opened:false,
   async open(){this.opened=true},async close(){this.opened=false},
   sendReport:(id,b)=>transfer(port,'o',id,b),
   sendFeatureReport:(id,b)=>transfer(port,'f',id,b),
   receiveFeatureReport:id=>transfer(port,'g',id),
   addEventListener:(type,f)=>{if(type==='inputreport'){listeners.add(f);queueMicrotask(incoming)}},
   removeEventListener:(type,f)=>{listeners.delete(f)}
  };
  if(trace.some(([op,,,,id=0])=>op==='r'&&port===id))target.receiveInputReport=id=>transfer(port,'r',id);
  return target;
 });
 const dev=devices[0];
 Object.defineProperty(globalThis.navigator,'hid',{value:{getDevices:async()=>devices,addEventListener(){},removeEventListener(){}},configurable:true});
 const driver=registry.findIndex(c=>c.supports(dev));
 if(driver!==id)fail('matched '+driver);
 const c=registry[id].create(dev);
 try{
  await c.open();incoming();
  let live=false;
  for(const action of settings??[]){
   await c.readStatus(live);
   if(id===31)await c.getDpiOptions?.();
   live=action[0]==='live';
   if(!live){
    let refused=false;
    try {await invoke(c,action)} catch(e){if(!rejected)throw e;refused=true}
    if(Boolean(rejected)!==refused)fail('expected rejection');
   }
  }
  const status=JSON.parse(JSON.stringify(await c.readStatus(live&&c.constructor.name!=='AttackSharkHidClient')));
  const opts=id===31||checkControls ? await c.getDpiOptions?.() : undefined;
  if(error)throw error;
  if(index!==trace.length)fail('consumed '+index+' of '+trace.length);
  for(const [k,v]of Object.entries(expected)){
   if(!isDeepStrictEqual(status[k],v))fail(k+' got '+JSON.stringify(status[k]));
  }
  if(checkControls){
   const all=controls(id,c,status,opts),cmd=all[which];
   if(!cmd)return;
   const seen=new Promise(resolve=>first=resolve);
   const result=await Promise.race([seen,Promise.resolve().then(()=>invoke(c,cmd)).then(()=>null)]);
   if(result)writes.push([id,cmd,result]);else fail('no transfer for '+cmd);
   if(which+1<all.length){store.clear();return run({id,d,trace,settings,expected},which+1)}
  }
 }catch(e){throw error??e}
}
let failed=0;
for(const t of cases){
 let timer;
 try{await Promise.race([run(t),new Promise((_,reject)=>{timer=timeout(()=>reject(Error('timeout')),14000)})])}
 catch(e){log('FAIL',cases.indexOf(t),t.id,t.settings?.at(-1)?.[0]??'status',e.message);failed++}
 clearTimeout(timer);for(const t of timers)clearTimeout(t);timers.clear();store.clear();
}
if(checkControls&&!failed){
 fs.writeFileSync(checkControls,'[\n'+writes.map(w=>JSON.stringify(w)).join(',\n')+'\n]\n');
 log('First commands',writes.length)
}
log('Verified against upstream',cases.length-failed,'of',cases.length);
process.exit(failed?1:0);
