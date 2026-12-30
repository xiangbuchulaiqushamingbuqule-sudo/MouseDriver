// Build-time differential fixtures using only public OpenMouse 0.92.0 exports.
// All descriptors are synthetic, no serial numbers, settings or device paths.
import {pathToFileURL} from 'node:url';
import path from 'node:path';
import fs from 'node:fs';
const root=path.resolve(process.argv[2]);
const upstream=async file=>import(pathToFileURL(path.join(root,'dist',file+'.js')));
const {DEVICE_DRIVERS:drivers}=await upstream('drivers/registry');
const {SUPPORTED_HID_FILTERS:filters}=await upstream('drivers/vendors');
const output=process.argv[3]??'protocol/tests/catalog.json';
const width=[0,1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,20,21,25,30,32,33,34,48,64,77,0x80,0x81,0x90,0xa0,0xa1,0xb0,0xf0,0xff];
function device([vendorId,productId,usagePage,usage,productName,fields,extra=[]]){
 const reports=mask=>fields.filter(([type])=>type&mask).map(([,reportId,n])=>({reportId,items:[{reportSize:8,reportCount:n,isConstant:false}]}));
 return {vendorId,productId,productName,usagePage,usage,collections:[{usagePage,usage,type:1,children:[],inputReports:reports(1),outputReports:reports(2),featureReports:reports(4)},...extra.map(([usagePage,usage])=>({usagePage,usage,children:[],inputReports:[],outputReports:[],featureReports:[]}))],opened:false,addEventListener(){},removeEventListener(){}}
}
const samples=new Map(),hits=new Map(),name=i=>drivers[i].create.toString().match(/new (\w+)/)?.[1]??'EggWe';
function probe(d,force=false){
 const desc=device(d);
 let got=false;
 for(const [i,driver]of drivers.entries()){
  if(!force&&samples.has(i))continue;
  if(!driver.supports(desc))continue;
  got=true;
  if(!samples.has(i))samples.set(i,d);
 }
 return got;
}
const manual=[
 [0x25a7,64126,0xff02,2,"Redragon",[[4,8,16]],[[0xff01,1]]],
 [0x260d,0x1117,0xff02,2,"Dareu",[[3,8,16]],[[0xff05,0]]],
 [0xbda,65504,0xffc1,1,"Motospeed",[[1,0xb4,63],[2,0xb3,63],[2,0xb5,63]]],
 [0x3367,6500,0xff00,1,"OP1",[[4,161,64]]],[0x3367,6403,0xffa1,165,"OT",[[4,0,64]]],
 [0x3367,0x1962,0xff02,2,"OP1we",[[4,8,16]],[[0xff01,1]]],
 [0x3710,13316,0xffff,1,"Pulsar",[[4,0,64]]],[0x3710,29697,0xff02,2,"Pulsar",[[3,0,64]]],
 [0x25a7,0xfa7b,0xff01,1,"Pulsar",[[4,8,63],[1,9,63]]],
 ...[62795,62753,62752,0xfb56,0xf500,62735,62741,62758,64309].map(p=>[0x3554,p,0xff02,2,"Mouse",[[3,8,16]]]),
 [0x3710,1,0xff02,2,"Pulsar",[[3,8,16]]],[13991,43143,0xff02,2,"WLmouse",[[3,4,63]]],
 [0x1915,2060,0xff0a,1,"Orbital",[[3,0,64]]],[0x1d57,64113,0x0b,1,"Delux",[]],[0x1d57,8475,0x0b,1,"Vortex",[]],
 [0x3434,0xd060,0xffc1,1,"Keychron",[[2,179,64],[1,180,64]]],[0x3434,1,140,1,"Keychron",[[4,81,64]]],
 [0x3434,53367,0xff0a,1,"Keychron",[[3,0,32]]],[0x3151,16426,0xffff,2,"Angry Miao",[[3,0,64]]],
 [0x1038,6202,0xffc0,1,"Aerox",[]],[0x093a,1,0xff00,1,"Model O 2",[[4,3,64]]],
 [0x3837,16437,0xff01,1,"Mchose",[[3,77,63]]],[0x2717,0x32b0,0xff00,1,"AJ139 V2 MC",[]],
 [0x2516,257,0xff00,1,"Cooler Master",[[3,0,64]]]
];
for(const x of manual)probe(x);
for(const n of [0,64,63,40,32,8,16,39,20,7,6,19,15,31,9,56,90,128,255,512]){
 const fields=n?width.map(id=>[7,id,n]):[];
 for(const f of filters)probe([f.vendorId,f.productId??1,f.usagePage??0xff00,f.usage??1,'Mouse',fields]);
}
for(const f of filters.filter(x=>x.usagePage==null||x.usage==null)){
 for(const [page,usage] of [[0xff01,1],[0xff02,2],[0xff00,2],[0xff05,1],[0xffff,1],[0xff01,16],[0xff10,1],[0xff04,2],[0xff00,0],[0xff60,1],[0xff01,2],[0xff02,1],[0xff03,1],[0xff0a,1],[1,2],[12,1]]){
  for(const n of [64,63,32])probe([f.vendorId,f.productId??1,f.usagePage??page,f.usage??usage,'Mouse',width.map(id=>[7,id,n])]);
 }
}
const rows=[];
for(const [i,x]of [...samples.entries()].sort((a,b)=>a[0]-b[0])){
 let fields=x[5].slice();
 const test=f=>drivers[i].supports(device([...x.slice(0,5),f,...x.slice(6)]));
 for(let j=fields.length-1;j>=0;j--){
  const f=fields.filter((_,k)=>j!==k);
  if(test(f)){fields=f;continue}
  for(const m of [4,2,1,3,5,6]){
   let f=fields.slice();f[j]=[m,...f[j].slice(1)];if(test(f)){fields=f;break}
  }
 }
 const data=[...x.slice(0,5),fields,...x.slice(6)];const d=device(data);
 const all=drivers.flatMap((driver,k)=>driver.supports(d)?[[k,driver.score(d)]]:[]);
 const client=drivers[i].create(d);
 const api=['readStatus','setDpi','setDpiStageValue','setActiveDpiStage','setPollingRate','setDpiForStage','setDpiForSlot'].filter(k=>typeof client[k]==='function');
 rows.push([i,data,all,api]);
}
console.log('fixtures',rows.length,'missing',drivers.map((d,i)=>samples.has(i)?null:i+':'+name(i)).filter(Boolean).join(' '));
fs.mkdirSync(path.dirname(output),{recursive:true});
fs.writeFileSync(output,'[\n'+rows.map(r=>JSON.stringify(r)).join(',\n')+'\n]\n');
