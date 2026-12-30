// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// logitech/hosts.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_logitech_hosts","decodeHostsInfo",c.func(v_decodeHostsInfo_1,false,None,&[]));
c.define("m_logitech_hosts","decodeHostPaired",c.func(v_decodeHostPaired_7,false,None,&[]));
c.define("m_logitech_hosts","rejectHostSwitch",c.func(v_rejectHostSwitch_10,false,None,&[]));
c.define("m_logitech_hosts","buildHostSwitchWrite",c.func(v_buildHostSwitchWrite_14,false,None,&[]));
c.define("m_logitech_hosts","LOGITECH_HOSTS",c.literal("{\"info\":0,\"host\":16,\"hostName\":32}")?);
c.define("m_logitech_hosts","LOGITECH_CHANGE_HOST",c.obj(&[(S("current"),D(0.0)),
(S("set"),D(16.0))]));
c.define("m_logitech_hosts","LOGITECH_HOST_STATUS_PAIRED",D(1.0));
Ok(U)
}
// decodeHostsInfo @ 37
fn v_decodeHostsInfo_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=Cell::new(U);
store(&v_payload_2,arg(args,0));
{
let v_capabilityHigh_3=Cell::new(U);
let v_capabilityLow_4=Cell::new(U);
let v_hostCount_5=Cell::new(U);
let v_currentHost_6=Cell::new(U);
store(&v_capabilityHigh_3,c.get(v_payload_2.get(),D(0.0))?);
store(&v_capabilityLow_4,c.get(v_payload_2.get(),D(1.0))?);
store(&v_hostCount_5,c.get(v_payload_2.get(),D(2.0))?);
store(&v_currentHost_6,c.get(v_payload_2.get(),D(3.0))?);
if c.truth({let left=B(c.eq(v_capabilityHigh_3.get(),U));if !c.truth(left){B(c.eq(v_capabilityLow_4.get(),U))}else{left}}){return Ok(Null);}
if c.truth({let left={let left=B(c.eq(v_hostCount_5.get(),U));if !c.truth(left){B(c.eq(v_currentHost_6.get(),U))}else{left}};if !c.truth(left){B(c.eq(v_hostCount_5.get(),D(0.0)))}else{left}}){return Ok(Null);}
if c.truth(B(c.cmp(v_currentHost_6.get(),v_hostCount_5.get())>=0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("hostCount"),v_hostCount_5.get()),
(S("currentHost"),v_currentHost_6.get()),
(S("capabilities"),D((c.int(D((c.int(v_capabilityHigh_3.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_capabilityLow_4.get()))as f64))]));
}
Ok(U)
}
// decodeHostPaired @ 54
fn v_decodeHostPaired_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_8=Cell::new(U);
store(&v_payload_8,arg(args,0));
{
let v_status_9=Cell::new(U);
store(&v_status_9,c.get(v_payload_8.get(),D(1.0))?);
return Ok({if c.truth(B(c.eq(v_status_9.get(),U))){Null}else{B(c.eq(v_status_9.get(),c.load("m_logitech_hosts",super::m_logitech_hosts::init,"LOGITECH_HOST_STATUS_PAIRED")?))}});
}
Ok(U)
}
// rejectHostSwitch @ 66
fn v_rejectHostSwitch_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_11=Cell::new(U);
let v_info_12=Cell::new(U);
let v_paired_13=Cell::new(U);
store(&v_slot_11,arg(args,0));
store(&v_info_12,arg(args,1));
store(&v_paired_13,arg(args,2));
{

if c.truth(B(!c.truth(v_info_12.get()))){return Ok(S("no-hosts"));}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_11.get()])?));if !c.truth(left){B(c.cmp(v_slot_11.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_11.get(),c.get(v_info_12.get(),S("hostCount"))?)>=0.0)}else{left}}){return Ok(S("out-of-range"));}
if c.truth(B(c.eq(v_slot_11.get(),c.get(v_info_12.get(),S("currentHost"))?))){return Ok(S("already-current"));}
if c.truth(B(!c.eq(c.get(v_paired_13.get(),v_slot_11.get())?,B(true)))){return Ok(S("empty-slot"));}
return Ok(Null);
}
Ok(U)
}
// buildHostSwitchWrite @ 77
fn v_buildHostSwitchWrite_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_15=Cell::new(U);
store(&v_slot_15,arg(args,0));
{

return Ok(c.list(&[D((c.int(v_slot_15.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
