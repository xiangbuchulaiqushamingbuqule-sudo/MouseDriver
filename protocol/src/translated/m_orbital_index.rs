// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// orbital/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_orbital_index","orbitalFinishPacket",c.func(v_orbitalFinishPacket_1,false,None,&[]));
c.define("m_orbital_index","ORBITAL_VENDOR_ID",D(6421.0));
c.define("m_orbital_index","ORBITAL_REPORT_ID",D(0.0));
c.define("m_orbital_index","ORBITAL_PACKET_SIZE",D(64.0));
c.define("m_orbital_index","ORBITAL_REPORT_RATES_HZ",c.list(&[D(125.0),D(500.0),D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_orbital_index","ORBITAL_DEVICES",c.new_(c.global("Map"),&[c.literal("[[2060,{\"name\":\"Ghost / Pathfinder V2\",\"protocol\":\"dms_v2\",\"receiver\":false,\"maxReportRateIndex\":5}],[2059,{\"name\":\"Ghost / Pathfinder V2 receiver\",\"protocol\":\"dms_v2\",\"receiver\":true,\"pairedProductId\":2060,\"maxReportRateIndex\":5}],[1863,{\"name\":\"Pathfinder V1\",\"protocol\":\"dms\",\"receiver\":false,\"maxReportRateIndex\":2}],[1862,{\"name\":\"Pathfinder V1 receiver\",\"protocol\":\"dms\",\"receiver\":true,\"pairedProductId\":1863,\"maxReportRateIndex\":2}]]")?])?);
Ok(U)
}
// callback @ 15
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_total_8=Cell::new(U);
let v_byte_9=Cell::new(U);
store(&v_total_8,arg(args,0));
store(&v_byte_9,arg(args,1));
Ok(c.add(v_total_8.get(),v_byte_9.get()))
}
// orbitalFinishPacket @ 11
fn v_orbitalFinishPacket_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_2=Cell::new(U);
let v_routeToMouse_3=Cell::new(U);
store(&v_packet_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_routeToMouse_3,if v_v_4.undef(){B(false)}else{v_v_4});
{
let v_result_5=Cell::new(U);
let v_sum_6=Cell::new(U);
store(&v_result_5,c.method(v_packet_2.get(),S("slice"),&[])?);
if c.truth(v_routeToMouse_3.get()){let _={let obj=v_result_5.get();let key=D(0.0);c.set(obj,key,D((c.int({let left=c.get(v_result_5.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}})|c.int(D(64.0)))as f64))?};}
store(&v_sum_6,c.method(c.method(v_result_5.get(),S("slice"),&[D(0.0),D(c.num(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_PACKET_SIZE")?)-c.num(D(1.0)))])?,S("reduce"),&[c.func(v_callback_7,false,Some(this),&[]),D(0.0)])?);
let _={let obj=v_result_5.get();let key=D(c.num(c.load("m_orbital_index",super::m_orbital_index::init,"ORBITAL_PACKET_SIZE")?)-c.num(D(1.0)));c.set(obj,key,D((c.int(D(c.num(D(161.0))-c.num(D((c.int(v_sum_6.get())&c.int(D(255.0)))as f64))))&c.int(D(255.0)))as f64))?};
return Ok(v_result_5.get());
}
Ok(U)
}
