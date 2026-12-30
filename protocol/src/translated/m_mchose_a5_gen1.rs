// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// mchose/a5-gen1.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_mchose_a5_gen1","mchoseA5Gen1EncodeRequest",c.func(v_mchoseA5Gen1EncodeRequest_1,false,None,&[]));
c.define("m_mchose_a5_gen1","mchoseA5Gen1DecodeReply",c.func(v_mchoseA5Gen1DecodeReply_4,false,None,&[]));
c.define("m_mchose_a5_gen1","mchoseA5Gen1ReplyMatches",c.func(v_mchoseA5Gen1ReplyMatches_7,false,None,&[]));
c.define("m_mchose_a5_gen1","mchoseA5Gen1DecodeFirmware",c.func(v_mchoseA5Gen1DecodeFirmware_11,false,None,&[]));
c.define("m_mchose_a5_gen1","mchoseA5Gen1DecodeDpi",c.func(v_mchoseA5Gen1DecodeDpi_15,false,None,&[]));
c.define("m_mchose_a5_gen1","mchoseA5Gen1NormalizeDpi",c.func(v_mchoseA5Gen1NormalizeDpi_23,false,None,&[]));
c.define("m_mchose_a5_gen1","mchoseA5Gen1EncodeDpi",c.func(v_mchoseA5Gen1EncodeDpi_25,false,None,&[]));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_VENDOR_ID",D(8227.0));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_USAGE_PAGE",D(65535.0));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_REPORT_LENGTH",D(64.0));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[61465,{\"name\":\"MCHOSE A5 Pro Max\",\"connection\":\"Wired\",\"verified\":true}],[61459,{\"name\":\"MCHOSE A5 Pro Max (1K receiver)\",\"connection\":\"Wireless\",\"verified\":true}],[61461,{\"name\":\"MCHOSE A5 Pro Max (4K receiver)\",\"connection\":\"Wireless\",\"verified\":false}]]")?])?);
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_PROFILE_COUNT",D(3.0));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_DPI_STAGES",D(6.0));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_DPI_MIN",D(50.0));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_DPI_MAX",D(26000.0));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_DPI_STEP",D(50.0));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_RECEIVER_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_mchose_a5_gen1","MCHOSE_A5_GEN1_WIRED_RATES",c.list(&[D(125.0),D(500.0),D(1000.0)]));
Ok(U)
}
// mchoseA5Gen1EncodeRequest @ 19
fn v_mchoseA5Gen1EncodeRequest_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_input_2=Cell::new(U);
store(&v_input_2,arg(args,0));
{
let v_payload_3=Cell::new(U);
store(&v_payload_3,c.new_(c.global("Uint8Array"),&[c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_REPORT_LENGTH")?])?);
let _={let obj=v_payload_3.get();let key=D(2.0);c.set(obj,key,{let left=c.get(v_input_2.get(),S("route"))?;if left.nil(){D(2.0)}else{left}})?};
let _={let obj=v_payload_3.get();let key=D(3.0);c.set(obj,key,D((c.int(c.get(v_input_2.get(),S("length"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_3.get();let key=D(4.0);c.set(obj,key,D((c.int(c.get(v_input_2.get(),S("page"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_3.get();let key=D(5.0);c.set(obj,key,D((c.int(c.get(v_input_2.get(),S("command"))?)&c.int(D(255.0)))as f64))?};
let _=c.method(v_payload_3.get(),S("set"),&[c.method({let left=c.get(v_input_2.get(),S("data"))?;if left.nil(){c.list(&[])}else{left}},S("slice"),&[D(0.0),D(57.0)])?,D(6.0)])?;
return Ok(v_payload_3.get());
}
Ok(U)
}
// mchoseA5Gen1DecodeReply @ 29
fn v_mchoseA5Gen1DecodeReply_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_5=Cell::new(U);
let v_reportId_6=Cell::new(U);
store(&v_raw_5,arg(args,0));
store(&v_reportId_6,arg(args,1));
{

if c.truth({let left=B(c.eq(c.get(v_raw_5.get(),S("length"))?,c.add(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_REPORT_LENGTH")?,D(1.0))));if c.truth(left){B(c.eq(c.get(v_raw_5.get(),D(0.0))?,v_reportId_6.get()))}else{left}}){return Ok(c.method(v_raw_5.get(),S("slice"),&[D(1.0)])?);}
return Ok(c.method(v_raw_5.get(),S("slice"),&[D(0.0),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_REPORT_LENGTH")?])?);
}
Ok(U)
}
// mchoseA5Gen1ReplyMatches @ 34
fn v_mchoseA5Gen1ReplyMatches_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_8=Cell::new(U);
let v_page_9=Cell::new(U);
let v_command_10=Cell::new(U);
store(&v_reply_8,arg(args,0));
store(&v_page_9,arg(args,1));
store(&v_command_10,arg(args,2));
{

return Ok({let left={let left=B(c.eq(c.get(v_reply_8.get(),D(0.0))?,D(161.0)));if c.truth(left){B(c.eq(c.get(v_reply_8.get(),D(4.0))?,v_page_9.get()))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_8.get(),D(5.0))?,v_command_10.get()))}else{left}});
}
Ok(U)
}
// callback @ 39
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_part_14=Cell::new(U);
store(&v_part_14,arg(args,0));
Ok(c.method(c.call(c.global("String"),U,&[{let left=v_part_14.get();if left.nil(){D(0.0)}else{left}}])?,S("padStart"),&[D(2.0),S("0")])?)
}
// mchoseA5Gen1DecodeFirmware @ 37
fn v_mchoseA5Gen1DecodeFirmware_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_12=Cell::new(U);
store(&v_reply_12,arg(args,0));
{

return Ok(c.method(c.method(c.list(&[c.get(v_reply_12.get(),D(6.0))?,c.get(v_reply_12.get(),D(7.0))?,c.get(v_reply_12.get(),D(8.0))?,c.get(v_reply_12.get(),D(9.0))?]),S("map"),&[c.func(v_callback_13,false,Some(this),&[])])?,S("join"),&[S(".")])?);
}
Ok(U)
}
// callback @ 44
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reply_16=caps[0];
let v___20=Cell::new(U);
let v_index_21=Cell::new(U);
store(&v___20,arg(args,0));
store(&v_index_21,arg(args,1));
{
let v_offset_22=Cell::new(U);
store(&v_offset_22,c.add(D(8.0),D(c.num(v_index_21.get())*c.num(D(4.0)))));
return Ok(D((c.int(D((c.int({let left=c.get(c.val(v_reply_16),v_offset_22.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(c.val(v_reply_16),c.add(v_offset_22.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64));
}
Ok(U)
}
// mchoseA5Gen1DecodeDpi @ 42
fn v_mchoseA5Gen1DecodeDpi_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_16=c.slot(U);
c.assign(v_reply_16,arg(args,0));
{
let v_count_17=Cell::new(U);
let v_stages_18=Cell::new(U);
store(&v_count_17,c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STAGES")?,{let left=c.get(c.val(v_reply_16),D(7.0))?;if !c.truth(left){c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STAGES")?}else{left}}])?])?);
store(&v_stages_18,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_17.get())]),c.func(v_callback_19,false,Some(this),&[v_reply_16])])?);
return Ok(c.obj(&[(S("count"),v_count_17.get()),
(S("stages"),v_stages_18.get())]));
}
Ok(U)
}
// mchoseA5Gen1NormalizeDpi @ 50
fn v_mchoseA5Gen1NormalizeDpi_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_24=Cell::new(U);
store(&v_value_24,arg(args,0));
{

return Ok(c.method(c.global("Math"),S("max"),&[c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_MIN")?,c.method(c.global("Math"),S("min"),&[c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_MAX")?,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_value_24.get())/c.num(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STEP")?))])?)*c.num(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STEP")?))])?])?);
}
Ok(U)
}
// mchoseA5Gen1EncodeDpi @ 53
fn v_mchoseA5Gen1EncodeDpi_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_26=Cell::new(U);
let v_stages_27=Cell::new(U);
store(&v_profile_26,arg(args,0));
store(&v_stages_27,arg(args,1));
{
let v_normalized_28=Cell::new(U);
let v_data_29=Cell::new(U);
store(&v_normalized_28,c.method(c.method(v_stages_27.get(),S("slice"),&[D(0.0),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STAGES")?])?,S("map"),&[c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"mchoseA5Gen1NormalizeDpi")?])?);
store(&v_data_29,c.list(&[v_profile_26.get(),c.get(v_normalized_28.get(),S("length"))?]));
{'v_loop_30: for elem in c.items(v_normalized_28.get())?{c.step()?;let v_dpi_31=Cell::new(U);store(&v_dpi_31,elem);'v_loop_30_next: {let _=c.method(v_data_29.get(),S("push"),&[D((c.int(D((c.int(v_dpi_31.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_dpi_31.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_dpi_31.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_dpi_31.get())&c.int(D(255.0)))as f64)])?;}}}
return Ok(v_data_29.get());
}
Ok(U)
}
