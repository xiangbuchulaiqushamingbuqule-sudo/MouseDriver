// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// wlmouse/beast-x-4k.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_wlmouse_beast_x_4k","wlmouse4kCrc",c.func(v_wlmouse4kCrc_1,false,None,&[]));
c.define("m_wlmouse_beast_x_4k","wlmouse4kEncodeRequest",c.func(v_wlmouse4kEncodeRequest_8,false,None,&[]));
c.define("m_wlmouse_beast_x_4k","wlmouse4kDecodeReply",c.func(v_wlmouse4kDecodeReply_18,false,None,&[]));
c.define("m_wlmouse_beast_x_4k","wlmouse4kDecodeSettings",c.func(v_wlmouse4kDecodeSettings_21,false,None,&[]));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_PRODUCT_ID",D(43143.0));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_REPORT_ID",D(4.0));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_PACKET_LENGTH",D(63.0));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_CHUNK_LENGTH",D(24.0));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_COMMAND",c.obj(&[(S("openSession"),D(1.0)),
(S("closeSession"),D(2.0)),
(S("readSettings"),D(5.0)),
(S("writeSettings"),D(6.0))]));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_STATUS_ERRORS",c.new_(c.global("Set"),&[c.list(&[D(254.0),D(255.0)])])?);
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_SETTINGS_LENGTH",D(117.0));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_SETTINGS",c.literal("{\"stageCount\":9,\"highMode\":10,\"pollingIndex\":11,\"activeStage\":12,\"liftOff\":13,\"stages\":14,\"sleepSeconds\":86,\"debounceMs\":90,\"slamClickPrevention\":91,\"motionSync\":92}")?);
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_STAGE_LENGTH",D(9.0));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_STAGE_SLOTS",D(8.0));
c.define("m_wlmouse_beast_x_4k","WLMOUSE_4K_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0),D(2000.0),D(4000.0)]));
Ok(U)
}
// wlmouse4kCrc @ 52
fn v_wlmouse4kCrc_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_2=Cell::new(U);
store(&v_bytes_2,arg(args,0));
{
let v_crc_3=Cell::new(U);
store(&v_crc_3,D(65535.0));
{let v_index_5=Cell::new(U);store(&v_index_5,D(0.0));'v_loop_4: while c.truth(B(c.cmp(v_index_5.get(),c.get(v_bytes_2.get(),S("length"))?)<0.0)){c.step()?;'v_loop_4_next: {{

let _={let old=v_crc_3.get();let new=D((c.int(old)^c.int(D((c.int(c.get(v_bytes_2.get(),v_index_5.get())?)&c.int(D(255.0)))as f64)))as f64);store(&v_crc_3,new);new};
{let v_bit_7=Cell::new(U);store(&v_bit_7,D(0.0));'v_loop_6: while c.truth(B(c.cmp(v_bit_7.get(),D(8.0))<0.0)){c.step()?;'v_loop_6_next: {let _={store(&v_crc_3,{if c.truth(D((c.int(v_crc_3.get())&c.int(D(1.0)))as f64)){D((c.int(D(((c.int(v_crc_3.get())as u32)>>(c.int(D(1.0))&31))as f64))^c.int(D(40961.0)))as f64)}else{D(((c.int(v_crc_3.get())as u32)>>(c.int(D(1.0))&31))as f64)}})};}let _={let old=v_bit_7.get();let new=c.add(old,D(1.0));store(&v_bit_7,new);new};}}
}}let _={let old=v_index_5.get();let new=c.add(old,D(1.0));store(&v_index_5,new);new};}}
return Ok(v_crc_3.get());
}
Ok(U)
}
// wlmouse4kEncodeRequest @ 62
fn v_wlmouse4kEncodeRequest_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_9=Cell::new(U);
let v_address_10=Cell::new(U);
let v_data_11=Cell::new(U);
let v_length_12=Cell::new(U);
store(&v_command_9,arg(args,0));
let v_v_13=arg(args,1);store(&v_address_10,if v_v_13.undef(){D(0.0)}else{v_v_13});
let v_v_14=arg(args,2);store(&v_data_11,if v_v_14.undef(){c.list(&[])}else{v_v_14});
let v_v_15=arg(args,3);store(&v_length_12,if v_v_15.undef(){c.get(v_data_11.get(),S("length"))?}else{v_v_15});
{
let v_body_16=Cell::new(U);
let v_crc_17=Cell::new(U);
if c.truth({let left=B(c.cmp(v_length_12.get(),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_CHUNK_LENGTH")?)>0.0);if !c.truth(left){B(c.cmp(c.get(v_data_11.get(),S("length"))?,v_length_12.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("A Beast X 4K request carries at most "),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_CHUNK_LENGTH")?,S(" bytes.")])])?);
}}
store(&v_body_16,c.new_(c.global("Uint8Array"),&[c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_PACKET_LENGTH")?])?);
let _={let obj=v_body_16.get();let key=D(2.0);c.set(obj,key,v_command_9.get())?};
let _={let obj=v_body_16.get();let key=D(3.0);c.set(obj,key,v_length_12.get())?};
let _={let obj=v_body_16.get();let key=D(4.0);c.set(obj,key,D((c.int(v_address_10.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_body_16.get();let key=D(5.0);c.set(obj,key,D((c.int(D((c.int(v_address_10.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _=c.method(v_body_16.get(),S("set"),&[c.method(c.global("Array"),S("from"),&[v_data_11.get()])?,D(7.0)])?;
store(&v_crc_17,c.call(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"wlmouse4kCrc")?,U,&[c.method(v_body_16.get(),S("subarray"),&[D(2.0),D(31.0)])?])?);
let _={let obj=v_body_16.get();let key=D(0.0);c.set(obj,key,D((c.int(v_crc_17.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_body_16.get();let key=D(1.0);c.set(obj,key,D((c.int(v_crc_17.get())>>(c.int(D(8.0))&31))as f64))?};
return Ok(v_body_16.get());
}
Ok(U)
}
// wlmouse4kDecodeReply @ 77
fn v_wlmouse4kDecodeReply_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_19=Cell::new(U);
store(&v_body_19,arg(args,0));
{
let v_length_20=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_body_19.get(),S("length"))?,D(31.0))<0.0)){return Ok(Null);}
store(&v_length_20,c.method(c.global("Math"),S("min"),&[c.get(v_body_19.get(),D(3.0))?,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_CHUNK_LENGTH")?])?);
return Ok(c.obj(&[(S("command"),c.get(v_body_19.get(),D(2.0))?),
(S("length"),v_length_20.get()),
(S("address"),D((c.int(c.get(v_body_19.get(),D(4.0))?)|c.int(D((c.int(c.get(v_body_19.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("status"),c.get(v_body_19.get(),D(6.0))?),
(S("data"),c.method(v_body_19.get(),S("slice"),&[D(7.0),c.add(D(7.0),v_length_20.get())])?)]));
}
Ok(U)
}
// callback @ 97
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_at_23=caps[0];
let v_block_22=caps[1];
let v___26=Cell::new(U);
let v_stage_27=Cell::new(U);
store(&v___26,arg(args,0));
store(&v_stage_27,arg(args,1));
{
let v_x_28=Cell::new(U);
store(&v_x_28,c.add(c.add(c.get(c.val(v_at_23),S("stages"))?,D(c.num(v_stage_27.get())*c.num(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_LENGTH")?))),D(2.0)));
return Ok(D((c.int(c.get(c.val(v_block_22),v_x_28.get())?)|c.int(D((c.int(c.get(c.val(v_block_22),c.add(v_x_28.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// wlmouse4kDecodeSettings @ 89
fn v_wlmouse4kDecodeSettings_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_22=c.slot(U);
c.assign(v_block_22,arg(args,0));
{
let v_at_23=c.slot(U);
let v_stageCount_24=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_block_22),S("length"))?,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS_LENGTH")?)<0.0)){return Err(c.new_(c.global("Error"),&[S("The Beast X 4K returned a truncated settings block.")])?);}
c.assign(v_at_23,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_SETTINGS")?);
store(&v_stageCount_24,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("stageCount"))?)?,D(1.0)])?,c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_SLOTS")?])?);
return Ok(c.obj(&[(S("stageCount"),v_stageCount_24.get()),
(S("activeStage"),c.method(c.global("Math"),S("min"),&[c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("activeStage"))?)?,D(c.num(v_stageCount_24.get())-c.num(D(1.0)))])?),
(S("stageDpis"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_STAGE_SLOTS")?)]),c.func(v_callback_25,false,Some(this),&[v_at_23,v_block_22])])?),
(S("pollingRateHz"),{let left=c.get(c.load("m_wlmouse_beast_x_4k",super::m_wlmouse_beast_x_4k::init,"WLMOUSE_4K_POLLING_RATES")?,c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("pollingIndex"))?)?)?;if left.nil(){Null}else{left}}),
(S("highMode"),B(c.eq(c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("highMode"))?)?,D(1.0)))),
(S("liftOffMm"),{if c.truth(B(c.eq(c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("liftOff"))?)?,D(1.0)))){D(2.0)}else{D(1.0)}}),
(S("sleepSeconds"),D((c.int(c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("sleepSeconds"))?)?)|c.int(D((c.int(c.get(c.val(v_block_22),c.add(c.get(c.val(v_at_23),S("sleepSeconds"))?,D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("debounceMs"),c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("debounceMs"))?)?),
(S("slamClickPrevention"),B(c.eq(c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("slamClickPrevention"))?)?,D(1.0)))),
(S("motionSync"),B(c.eq(c.get(c.val(v_block_22),c.get(c.val(v_at_23),S("motionSync"))?)?,D(1.0))))]));
}
Ok(U)
}
