// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// fater/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_fater_index","faterChecksum",c.func(v_faterChecksum_1,false,None,&[]));
c.define("m_fater_index","faterEncodeCommand",c.func(v_faterEncodeCommand_6,false,None,&[]));
c.define("m_fater_index","faterEncodeGet",c.func(v_faterEncodeGet_14,false,None,&[]));
c.define("m_fater_index","faterDecodeReply",c.func(v_faterDecodeReply_16,false,None,&[]));
c.define("m_fater_index","faterDividerToHz",c.func(v_faterDividerToHz_20,false,None,&[]));
c.define("m_fater_index","faterHzToDivider",c.func(v_faterHzToDivider_22,false,None,&[]));
c.define("m_fater_index","faterDecodeValue",c.func(v_faterDecodeValue_25,false,None,&[]));
c.define("m_fater_index","FATER_VENDOR_ID",D(1241.0));
c.define("m_fater_index","FATER_MCR_9000B_PRODUCT_ID",D(41119.0));
c.define("m_fater_index","FATER_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_fater_index",super::m_fater_index::init,"FATER_MCR_9000B_PRODUCT_ID")?,S("Fater MCR-9000B")])])])?);
c.define("m_fater_index","FATER_PRODUCT_IDS",c.list(&{let mut v_v_29=Vec::new();v_v_29.extend(c.items(c.method(c.load("m_fater_index",super::m_fater_index::init,"FATER_PRODUCT_NAMES")?,S("keys"),&[])?)?);v_v_29}));
c.define("m_fater_index","FATER_CONFIG_USAGE_PAGE",D(65280.0));
c.define("m_fater_index","FATER_CONFIG_USAGE",D(65280.0));
c.define("m_fater_index","FATER_REPORT_ID",D(0.0));
c.define("m_fater_index","FATER_COMMAND_SIZE",D(8.0));
c.define("m_fater_index","FATER_GET_FLAG",D(128.0));
c.define("m_fater_index","FATER_CMD",c.obj(&[(S("blink"),D(2.0)),
(S("reportRateDivider"),D(3.0)),
(S("profile"),D(4.0))]));
c.define("m_fater_index","FATER_PROFILE_COUNT",D(8.0));
c.define("m_fater_index","FATER_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
Ok(U)
}
// faterChecksum @ 49
fn v_faterChecksum_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=Cell::new(U);
store(&v_payload_2,arg(args,0));
{
let v_sum_3=Cell::new(U);
store(&v_sum_3,D(255.0));
{let v_i_5=Cell::new(U);store(&v_i_5,D(0.0));'v_loop_4: while c.truth(B(c.cmp(v_i_5.get(),D(c.num(c.load("m_fater_index",super::m_fater_index::init,"FATER_COMMAND_SIZE")?)-c.num(D(1.0))))<0.0)){c.step()?;'v_loop_4_next: {let _={let old=v_sum_3.get();let new=D(c.num(old)-c.num({let left=c.get(v_payload_2.get(),v_i_5.get())?;if left.nil(){D(0.0)}else{left}}));store(&v_sum_3,new);new};}let _={let old=v_i_5.get();let new=c.add(old,D(1.0));store(&v_i_5,new);new};}}
return Ok(D((c.int(v_sum_3.get())&c.int(D(255.0)))as f64));
}
Ok(U)
}
// callback @ 61
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_10=caps[0];
let v_value_12=Cell::new(U);
let v_i_13=Cell::new(U);
store(&v_value_12,arg(args,0));
store(&v_i_13,arg(args,1));
{

let _={let obj=c.val(v_payload_10);let key=c.add(v_i_13.get(),D(1.0));c.set(obj,key,D((c.int(v_value_12.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// faterEncodeCommand @ 56
fn v_faterEncodeCommand_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_7=Cell::new(U);
let v_args_8=Cell::new(U);
store(&v_command_7,arg(args,0));
let v_v_9=arg(args,1);store(&v_args_8,if v_v_9.undef(){c.list(&[])}else{v_v_9});
{
let v_payload_10=c.slot(U);
if c.truth(B(c.cmp(c.get(v_args_8.get(),S("length"))?,D(c.num(c.load("m_fater_index",super::m_fater_index::init,"FATER_COMMAND_SIZE")?)-c.num(D(2.0))))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Fater commands carry at most six argument bytes.")])?);}
c.assign(v_payload_10,c.new_(c.global("Uint8Array"),&[c.load("m_fater_index",super::m_fater_index::init,"FATER_COMMAND_SIZE")?])?);
let _={let obj=c.val(v_payload_10);let key=D(0.0);c.set(obj,key,D((c.int(v_command_7.get())&c.int(D(255.0)))as f64))?};
let _=c.method(v_args_8.get(),S("forEach"),&[c.func(v_callback_11,false,Some(this),&[v_payload_10])])?;
let _={let obj=c.val(v_payload_10);let key=D(c.num(c.load("m_fater_index",super::m_fater_index::init,"FATER_COMMAND_SIZE")?)-c.num(D(1.0)));c.set(obj,key,c.call(c.load("m_fater_index",super::m_fater_index::init,"faterChecksum")?,U,&[c.val(v_payload_10)])?)?};
return Ok(c.val(v_payload_10));
}
Ok(U)
}
// faterEncodeGet @ 65
fn v_faterEncodeGet_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_15=Cell::new(U);
store(&v_command_15,arg(args,0));
{

return Ok(c.call(c.load("m_fater_index",super::m_fater_index::init,"faterEncodeCommand")?,U,&[D((c.int(v_command_15.get())|c.int(c.load("m_fater_index",super::m_fater_index::init,"FATER_GET_FLAG")?))as f64)])?);
}
Ok(U)
}
// faterDecodeReply @ 73
fn v_faterDecodeReply_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_17=Cell::new(U);
let v_command_18=Cell::new(U);
store(&v_reply_17,arg(args,0));
store(&v_command_18,arg(args,1));
{
let v_body_19=Cell::new(U);
store(&v_body_19,{if c.truth({let left=B(c.cmp(c.get(v_reply_17.get(),S("length"))?,c.load("m_fater_index",super::m_fater_index::init,"FATER_COMMAND_SIZE")?)>0.0);if c.truth(left){B(c.eq(c.get(v_reply_17.get(),D(0.0))?,c.load("m_fater_index",super::m_fater_index::init,"FATER_REPORT_ID")?))}else{left}}){c.method(v_reply_17.get(),S("subarray"),&[D(1.0)])?}else{v_reply_17.get()}});
if c.truth({let left=B(c.cmp(c.get(v_body_19.get(),S("length"))?,c.load("m_fater_index",super::m_fater_index::init,"FATER_COMMAND_SIZE")?)<0.0);if !c.truth(left){B(!c.eq(c.get(v_body_19.get(),D(0.0))?,D((c.int(v_command_18.get())&c.int(D(255.0)))as f64)))}else{left}}){return Ok(Null);}
return Ok(c.method(v_body_19.get(),S("subarray"),&[D(0.0),c.load("m_fater_index",super::m_fater_index::init,"FATER_COMMAND_SIZE")?])?);
}
Ok(U)
}
// faterDividerToHz @ 80
fn v_faterDividerToHz_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_divider_21=Cell::new(U);
store(&v_divider_21,arg(args,0));
{

return Ok({if c.truth(B(c.cmp(v_divider_21.get(),D(0.0))>0.0)){c.method(c.global("Math"),S("round"),&[D(c.num(D(1000.0))/c.num(v_divider_21.get()))])?}else{Null}});
}
Ok(U)
}
// faterHzToDivider @ 83
fn v_faterHzToDivider_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_23=Cell::new(U);
store(&v_hz_23,arg(args,0));
{
let v_divider_24=Cell::new(U);
store(&v_divider_24,D(c.num(D(1000.0))/c.num(v_hz_23.get())));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_divider_24.get()])?));if !c.truth(left){B(c.cmp(v_divider_24.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_divider_24.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Fater mice cannot poll at "),v_hz_23.get(),S(" Hz.")])])?);}
return Ok(v_divider_24.get());
}
Ok(U)
}
// faterDecodeValue @ 90
fn v_faterDecodeValue_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_26=Cell::new(U);
let v_command_27=Cell::new(U);
store(&v_reply_26,arg(args,0));
store(&v_command_27,arg(args,1));
{
let v_body_28=Cell::new(U);
store(&v_body_28,c.call(c.load("m_fater_index",super::m_fater_index::init,"faterDecodeReply")?,U,&[v_reply_26.get(),D((c.int(v_command_27.get())|c.int(c.load("m_fater_index",super::m_fater_index::init,"FATER_GET_FLAG")?))as f64)])?);
return Ok({if c.truth(v_body_28.get()){c.get(v_body_28.get(),D(2.0))?}else{Null}});
}
Ok(U)
}
