// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// compx/codec.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_compx_codec","compaxEncodeRequest",c.func(v_compaxEncodeRequest_1,false,None,&[]));
c.define("m_compx_codec","compaxDecodeDpiStages",c.func(v_compaxDecodeDpiStages_4,false,None,&[]));
c.define("m_compx_codec","compaxDecodePollingRate",c.func(v_compaxDecodePollingRate_10,false,None,&[]));
c.define("m_compx_codec","compaxDecodeLiftOff",c.func(v_compaxDecodeLiftOff_18,false,None,&[]));
c.define("m_compx_codec","compaxDecodeSleep",c.func(v_compaxDecodeSleep_21,false,None,&[]));
c.define("m_compx_codec","compaxDecodeFirmware",c.func(v_compaxDecodeFirmware_26,false,None,&[]));
c.define("m_compx_codec","COMPX_REPORT_ID",D(0.0));
c.define("m_compx_codec","COMPX_PACKET_LENGTH",D(64.0));
c.define("m_compx_codec","COMPX_HEADER_LENGTH",D(6.0));
c.define("m_compx_codec","COMPX_STATUS",c.obj(&[(S("request"),D(0.0)),
(S("pending"),D(160.0)),
(S("ok"),D(161.0)),
(S("unsupported"),D(162.0)),
(S("busy"),D(163.0))]));
Ok(U)
}
// compaxEncodeRequest @ 6
fn v_compaxEncodeRequest_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_spec_2=Cell::new(U);
store(&v_spec_2,arg(args,0));
{
let v_packet_3=Cell::new(U);
store(&v_packet_3,c.new_(c.global("Uint8Array"),&[c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_PACKET_LENGTH")?])?);
let _={let obj=v_packet_3.get();let key=D(0.0);c.set(obj,key,c.get(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_STATUS")?,S("request"))?)?};
let _={let obj=v_packet_3.get();let key=D(2.0);c.set(obj,key,c.get(v_spec_2.get(),S("target"))?)?};
let _={let obj=v_packet_3.get();let key=D(3.0);c.set(obj,key,c.get(v_spec_2.get(),S("length"))?)?};
let _={let obj=v_packet_3.get();let key=D(4.0);c.set(obj,key,c.get(v_spec_2.get(),S("page"))?)?};
let _={let obj=v_packet_3.get();let key=D(5.0);c.set(obj,key,c.get(v_spec_2.get(),S("command"))?)?};
let _=c.method(v_packet_3.get(),S("set"),&[c.method(c.get(v_spec_2.get(),S("args"))?,S("slice"),&[D(0.0),D(c.num(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_PACKET_LENGTH")?)-c.num(c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?))])?,c.load("m_compx_codec",super::m_compx_codec::init,"COMPX_HEADER_LENGTH")?])?;
return Ok(v_packet_3.get());
}
Ok(U)
}
// compaxDecodeDpiStages @ 16
fn v_compaxDecodeDpiStages_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_5=Cell::new(U);
store(&v_payload_5,arg(args,0));
{
let v_stages_6=Cell::new(U);
store(&v_stages_6,c.list(&[]));
{let v_index_8=Cell::new(U);store(&v_index_8,D(0.0));'v_loop_7: while c.truth(B(c.cmp(v_index_8.get(),{let left=c.get(v_payload_5.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})<0.0)){c.step()?;'v_loop_7_next: {{
let v_offset_9=Cell::new(U);
store(&v_offset_9,c.add(D(2.0),D(c.num(v_index_8.get())*c.num(D(4.0)))));
if c.truth(B(c.cmp(c.add(v_offset_9.get(),D(3.0)),c.get(v_payload_5.get(),S("length"))?)>=0.0)){break 'v_loop_7;}
let _=c.method(v_stages_6.get(),S("push"),&[c.obj(&[(S("x"),D((c.int(D((c.int({let left=c.get(v_payload_5.get(),v_offset_9.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_5.get(),c.add(v_offset_9.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("y"),D((c.int(D((c.int({let left=c.get(v_payload_5.get(),c.add(v_offset_9.get(),D(2.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_5.get(),c.add(v_offset_9.get(),D(3.0)))?;if left.nil(){D(0.0)}else{left}}))as f64))])])?;
}}let _={let old=v_index_8.get();let new=c.add(old,D(1.0));store(&v_index_8,new);new};}}
return Ok(v_stages_6.get());
}
Ok(U)
}
// callback @ 30
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_12=caps[0];
let v_encoded_16=Cell::new(U);
let v_v_17=arg(args,0);store(&v_encoded_16,c.get(v_v_17,D(0.0))?);
Ok(B(c.eq(v_encoded_16.get(),c.val(v_value_12))))
}
// compaxDecodePollingRate @ 29
fn v_compaxDecodePollingRate_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_11=Cell::new(U);
let v_value_12=c.slot(U);
store(&v_table_11,arg(args,0));
c.assign(v_value_12,arg(args,1));
{
let v_rate_13=Cell::new(U);
store(&v_rate_13,'v_opt_14: {c.get({let optional=c.method(v_table_11.get(),S("find"),&[c.func(v_callback_15,false,Some(this),&[v_value_12])])?;if optional.nil(){break 'v_opt_14 U;}optional},D(1.0))?});
if c.truth(B(!c.truth(v_rate_13.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse reported an unknown polling-rate value 0x"),c.method(c.val(v_value_12),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_rate_13.get());
}
Ok(U)
}
// compaxDecodeLiftOff @ 35
fn v_compaxDecodeLiftOff_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_19=Cell::new(U);
store(&v_value_19,arg(args,0));
{
let v_millimetres_20=Cell::new(U);
if c.truth(B(!c.truth(v_value_19.get()))){return Ok(Null);}
store(&v_millimetres_20,{if c.truth(B(!c.eq(D((c.int(v_value_19.get())&c.int(D(128.0)))as f64),D(0.0)))){D(c.num(D((c.int(v_value_19.get())&c.int(D(127.0)))as f64))/c.num(D(10.0)))}else{v_value_19.get()}});
return Ok({if c.truth(B(c.cmp(v_millimetres_20.get(),D(1.0))<0.0)){S("Low")}else{{if c.truth(B(c.cmp(v_millimetres_20.get(),D(2.0))<0.0)){S("Medium")}else{S("High")}}}});
}
Ok(U)
}
// compaxDecodeSleep @ 41
fn v_compaxDecodeSleep_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_22=Cell::new(U);
let v_disabledMinimum_23=Cell::new(U);
store(&v_payload_22,arg(args,0));
let v_v_24=arg(args,1);store(&v_disabledMinimum_23,if v_v_24.undef(){D(65280.0)}else{v_v_24});
{
let v_seconds_25=Cell::new(U);
if c.truth({let left=B(!c.truth(v_payload_22.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_22.get(),S("length"))?,D(3.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_seconds_25,D((c.int(D((c.int({let left=c.get(v_payload_22.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_payload_22.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
return Ok({if c.truth({let left=B(c.eq(v_seconds_25.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_seconds_25.get(),v_disabledMinimum_23.get())>=0.0)}else{left}}){Null}else{v_seconds_25.get()}});
}
Ok(U)
}
// compaxDecodeFirmware @ 47
fn v_compaxDecodeFirmware_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_27=Cell::new(U);
let v_payload_28=Cell::new(U);
store(&v_label_27,arg(args,0));
store(&v_payload_28,arg(args,1));
{

return Ok({if c.truth({let left=B(!c.truth(v_payload_28.get()));if !c.truth(left){B(c.cmp(c.get(v_payload_28.get(),S("length"))?,D(4.0))<0.0)}else{left}}){c.concat(&[S(""),v_label_27.get(),S(" firmware unavailable")])}else{c.concat(&[S(""),v_label_27.get(),S(" "),c.get(v_payload_28.get(),D(2.0))?,S("."),c.get(v_payload_28.get(),D(3.0))?,S("")])}});
}
Ok(U)
}
