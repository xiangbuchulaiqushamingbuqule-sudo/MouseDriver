// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// redragon/holtek.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_redragon_holtek","checkTransfer",c.func(v_checkTransfer_1,false,None,&[]));
c.define("m_redragon_holtek","redragonEncodeWrite",c.func(v_redragonEncodeWrite_4,false,None,&[]));
c.define("m_redragon_holtek","redragonEncodeRead",c.func(v_redragonEncodeRead_11,false,None,&[]));
c.define("m_redragon_holtek","redragonDecodeRead",c.func(v_redragonDecodeRead_15,false,None,&[]));
c.define("m_redragon_holtek","redragonSession",c.func(v_redragonSession_26,false,None,&[]));
c.define("m_redragon_holtek","redragonEncodeCommit",c.func(v_redragonEncodeCommit_29,false,None,&[]));
c.define("m_redragon_holtek","redragonPollAddress",c.func(v_redragonPollAddress_32,false,None,&[]));
c.define("m_redragon_holtek","redragonSlotAddress",c.func(v_redragonSlotAddress_34,false,None,&[]));
c.define("m_redragon_holtek","checkProfile",c.func(v_checkProfile_37,false,None,&[]));
c.define("m_redragon_holtek","redragonNearestDpiPosition",c.func(v_redragonNearestDpiPosition_39,false,None,&[]));
c.define("m_redragon_holtek","redragonButtonCodec",c.func(v_redragonButtonCodec_46,false,None,&[]));
c.define("m_redragon_holtek","REDRAGON_VENDOR_ID",D(1241.0));
c.define("m_redragon_holtek","REDRAGON_CONFIG_USAGE_PAGE",D(65440.0));
c.define("m_redragon_holtek","REDRAGON_CONFIG_USAGE",D(1.0));
c.define("m_redragon_holtek","REDRAGON_REPORT_ID",D(2.0));
c.define("m_redragon_holtek","REDRAGON_REPORT_SIZE",D(16.0));
c.define("m_redragon_holtek","REDRAGON_CMD_WRITE",D(243.0));
c.define("m_redragon_holtek","REDRAGON_CMD_READ",D(242.0));
c.define("m_redragon_holtek","REDRAGON_CMD_HELLO",D(245.0));
c.define("m_redragon_holtek","REDRAGON_CMD_COMMIT",D(241.0));
c.define("m_redragon_holtek","REDRAGON_REPLY_TAG",D(8.0));
c.define("m_redragon_holtek","REDRAGON_REPLY_HEADER",D(7.0));
c.define("m_redragon_holtek","REDRAGON_REPLY_ADDRESS_BASE",D(50.0));
c.define("m_redragon_holtek","REDRAGON_MAX_TRANSFER",D(8.0));
c.define("m_redragon_holtek","REDRAGON_COMMIT_SECTION",D(2.0));
c.define("m_redragon_holtek","REDRAGON_COMMIT_CODES",c.list(&[D(4.0),D(1.0),D(2.0),D(8.0),D(16.0)]));
c.define("m_redragon_holtek","REDRAGON_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_redragon_holtek","REDRAGON_POLLING_CODES",c.obj(&[(S("1000"),D(1.0)),
(S("500"),D(2.0)),
(S("250"),D(4.0)),
(S("125"),D(8.0))]));
c.define("m_redragon_holtek","REDRAGON_PROFILE_COUNT",D(5.0));
c.define("m_redragon_holtek","REDRAGON_ACTIVE_PROFILE_ADDRESS",D(44.0));
c.define("m_redragon_holtek","REDRAGON_PROFILE_SELECT_CODE",D(1.0));
c.define("m_redragon_holtek","REDRAGON_POLL_ADDRESS",D(50.0));
c.define("m_redragon_holtek","REDRAGON_PROFILE_BASES",c.list(&[D(66.0),D(258.0),D(434.0),D(610.0),D(786.0)]));
c.define("m_redragon_holtek","REDRAGON_STAGE_COUNT",D(5.0));
c.define("m_redragon_holtek","REDRAGON_SLOT_LENGTH",D(5.0));
c.define("m_redragon_holtek","REDRAGON_BUTTON_BASES",c.list(&[D(130.0),D(322.0),D(498.0),D(674.0),D(850.0)]));
c.define("m_redragon_holtek","REDRAGON_BUTTON_LENGTH",D(4.0));
c.define("m_redragon_holtek","REDRAGON_KEY_ACTION",D(143.0));
c.define("m_redragon_holtek","REDRAGON_SINGLE_KEY_ACTION",D(144.0));
Ok(U)
}
// checkTransfer @ 60
fn v_checkTransfer_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_2=Cell::new(U);
let v_length_3=Cell::new(U);
store(&v_address_2,arg(args,0));
store(&v_length_3,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_address_2.get()])?));if !c.truth(left){B(c.cmp(v_address_2.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_address_2.get(),D(65535.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon address "),v_address_2.get(),S(" is outside 0x0000-0xffff.")])])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_length_3.get()])?));if !c.truth(left){B(c.cmp(v_length_3.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_length_3.get(),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_MAX_TRANSFER")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon transfer length "),v_length_3.get(),S(" is outside 1-"),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_MAX_TRANSFER")?,S(".")])])?);
}}
}
Ok(U)
}
// redragonEncodeWrite @ 69
fn v_redragonEncodeWrite_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_5=Cell::new(U);
let v_data_6=Cell::new(U);
store(&v_address_5,arg(args,0));
store(&v_data_6,arg(args,1));
{
let v_frame_7=Cell::new(U);
let _=c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"checkTransfer")?,U,&[v_address_5.get(),c.get(v_data_6.get(),S("length"))?])?;
store(&v_frame_7,c.new_(c.global("Uint8Array"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_SIZE")?])?);
let _={let obj=v_frame_7.get();let key=D(0.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_ID")?)?};
let _={let obj=v_frame_7.get();let key=D(1.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_CMD_WRITE")?)?};
let _={let obj=v_frame_7.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_5.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_7.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_5.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_frame_7.get();let key=D(4.0);c.set(obj,key,c.get(v_data_6.get(),S("length"))?)?};
{let v_index_9=Cell::new(U);store(&v_index_9,D(0.0));'v_loop_8: while c.truth(B(c.cmp(v_index_9.get(),c.get(v_data_6.get(),S("length"))?)<0.0)){c.step()?;'v_loop_8_next: {{
let v_byte_10=Cell::new(U);
store(&v_byte_10,c.get(v_data_6.get(),v_index_9.get())?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_10.get()])?));if !c.truth(left){B(c.cmp(v_byte_10.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_10.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon data byte "),v_byte_10.get(),S(" is not a byte.")])])?);}
let _={let obj=v_frame_7.get();let key=c.add(D(8.0),v_index_9.get());c.set(obj,key,v_byte_10.get())?};
}}let _={let old=v_index_9.get();let new=c.add(old,D(1.0));store(&v_index_9,new);old};}}
return Ok(v_frame_7.get());
}
Ok(U)
}
// redragonEncodeRead @ 86
fn v_redragonEncodeRead_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_12=Cell::new(U);
let v_length_13=Cell::new(U);
store(&v_address_12,arg(args,0));
store(&v_length_13,arg(args,1));
{
let v_frame_14=Cell::new(U);
let _=c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"checkTransfer")?,U,&[v_address_12.get(),v_length_13.get()])?;
store(&v_frame_14,c.new_(c.global("Uint8Array"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_SIZE")?])?);
let _={let obj=v_frame_14.get();let key=D(0.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_ID")?)?};
let _={let obj=v_frame_14.get();let key=D(1.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_CMD_READ")?)?};
let _={let obj=v_frame_14.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_12.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_14.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_12.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_frame_14.get();let key=D(4.0);c.set(obj,key,v_length_13.get())?};
return Ok(v_frame_14.get());
}
Ok(U)
}
// callback @ 106
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_24=Cell::new(U);
store(&v_byte_24,arg(args,0));
Ok(c.method(c.method(v_byte_24.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// redragonDecodeRead @ 103
fn v_redragonDecodeRead_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_16=Cell::new(U);
let v_address_17=Cell::new(U);
let v_length_18=Cell::new(U);
let v_addressBase_19=Cell::new(U);
store(&v_answer_16,arg(args,0));
store(&v_address_17,arg(args,1));
store(&v_length_18,arg(args,2));
let v_v_20=arg(args,3);store(&v_addressBase_19,if v_v_20.undef(){c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPLY_ADDRESS_BASE")?}else{v_v_20});
{
let v_body_21=Cell::new(U);
let v_hex_22=Cell::new(U);
let _=c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"checkTransfer")?,U,&[v_address_17.get(),v_length_18.get()])?;
store(&v_body_21,{if c.truth({let left=B(c.eq(c.get(v_answer_16.get(),D(0.0))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_ID")?));if c.truth(left){B(c.eq(c.get(v_answer_16.get(),D(1.0))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPLY_TAG")?))}else{left}}){c.method(v_answer_16.get(),S("subarray"),&[D(1.0)])?}else{v_answer_16.get()}});
store(&v_hex_22,c.method(c.method(c.list(&{let mut v_v_25=Vec::new();v_v_25.extend(c.items(v_answer_16.get())?);v_v_25}),S("map"),&[c.func(v_callback_23,false,Some(this),&[])])?,S("join"),&[S(" ")])?);
if c.truth({let left={let left={let left={let left={let left={let left=B(c.cmp(c.get(v_body_21.get(),S("length"))?,c.add(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPLY_HEADER")?,v_length_18.get()))<0.0);if !c.truth(left){B(!c.eq(c.get(v_body_21.get(),D(0.0))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPLY_TAG")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_21.get(),D(1.0))?,D((c.int(v_address_17.get())&c.int(D(255.0)))as f64)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_21.get(),D(2.0))?,c.add(v_addressBase_19.get(),D((c.int(v_address_17.get())>>(c.int(D(8.0))&31))as f64))))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_21.get(),D(3.0))?,v_length_18.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_21.get(),D(5.0))?,D(250.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_21.get(),D(6.0))?,D(250.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon read of "),v_length_18.get(),S(" bytes at 0x"),c.method(c.method(v_address_17.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(4.0),S("0")])?,S(" got an unexpected answer: "),v_hex_22.get(),S(".")])])?);
}}
return Ok(c.method(v_body_21.get(),S("slice"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPLY_HEADER")?,c.add(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPLY_HEADER")?,v_length_18.get())])?);
}
Ok(U)
}
// redragonSession @ 119
fn v_redragonSession_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_begin_27=Cell::new(U);
store(&v_begin_27,arg(args,0));
{
let v_frame_28=Cell::new(U);
store(&v_frame_28,c.new_(c.global("Uint8Array"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_SIZE")?])?);
let _={let obj=v_frame_28.get();let key=D(0.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_ID")?)?};
let _={let obj=v_frame_28.get();let key=D(1.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_CMD_HELLO")?)?};
let _={let obj=v_frame_28.get();let key=D(2.0);c.set(obj,key,{if c.truth(v_begin_27.get()){D(0.0)}else{D(1.0)}})?};
return Ok(v_frame_28.get());
}
Ok(U)
}
// redragonEncodeCommit @ 127
fn v_redragonEncodeCommit_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_30=Cell::new(U);
store(&v_code_30,arg(args,0));
{
let v_frame_31=Cell::new(U);
store(&v_frame_31,c.new_(c.global("Uint8Array"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_SIZE")?])?);
let _={let obj=v_frame_31.get();let key=D(0.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_ID")?)?};
let _={let obj=v_frame_31.get();let key=D(1.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_CMD_COMMIT")?)?};
let _={let obj=v_frame_31.get();let key=D(2.0);c.set(obj,key,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_COMMIT_SECTION")?)?};
let _={let obj=v_frame_31.get();let key=D(3.0);c.set(obj,key,v_code_30.get())?};
return Ok(v_frame_31.get());
}
Ok(U)
}
// redragonPollAddress @ 157
fn v_redragonPollAddress_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_33=Cell::new(U);
store(&v_profile_33,arg(args,0));
{

let _=c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"checkProfile")?,U,&[v_profile_33.get()])?;
return Ok(c.add(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLL_ADDRESS")?,D(c.num(D(2.0))*c.num(v_profile_33.get()))));
}
Ok(U)
}
// redragonSlotAddress @ 162
fn v_redragonSlotAddress_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_35=Cell::new(U);
let v_stage_36=Cell::new(U);
store(&v_profile_35,arg(args,0));
store(&v_stage_36,arg(args,1));
{

let _=c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"checkProfile")?,U,&[v_profile_35.get()])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_36.get()])?));if !c.truth(left){B(c.cmp(v_stage_36.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_36.get(),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon DPI stage "),v_stage_36.get(),S(" is outside 0-"),D(c.num(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.add(c.add(c.get(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_BASES")?,v_profile_35.get())?,D(2.0)),D(c.num(D(6.0))*c.num(v_stage_36.get()))));
}
Ok(U)
}
// checkProfile @ 170
fn v_checkProfile_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_38=Cell::new(U);
store(&v_profile_38,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_38.get()])?));if !c.truth(left){B(c.cmp(v_profile_38.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_38.get(),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon profile "),v_profile_38.get(),S(" is outside 0-"),D(c.num(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
}
Ok(U)
}
// redragonNearestDpiPosition @ 176
fn v_redragonNearestDpiPosition_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_labels_40=Cell::new(U);
let v_dpi_41=Cell::new(U);
let v_model_42=Cell::new(U);
store(&v_labels_40,arg(args,0));
store(&v_dpi_41,arg(args,1));
store(&v_model_42,arg(args,2));
{
let v_best_43=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_41.get()])?));if !c.truth(left){B(c.cmp(v_dpi_41.get(),c.get(v_labels_40.get(),D(0.0))?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_41.get(),c.get(v_labels_40.get(),D(c.num(c.get(v_labels_40.get(),S("length"))?)-c.num(D(1.0))))?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon "),v_model_42.get(),S(" DPI "),v_dpi_41.get(),S(" is outside "),c.get(v_labels_40.get(),D(0.0))?,S("-"),c.get(v_labels_40.get(),D(c.num(c.get(v_labels_40.get(),S("length"))?)-c.num(D(1.0))))?,S(".")])])?);
}}
store(&v_best_43,D(0.0));
{let v_position_45=Cell::new(U);store(&v_position_45,D(1.0));'v_loop_44: while c.truth(B(c.cmp(v_position_45.get(),c.get(v_labels_40.get(),S("length"))?)<0.0)){c.step()?;'v_loop_44_next: {{

if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(v_labels_40.get(),v_position_45.get())?)-c.num(v_dpi_41.get()))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(c.get(v_labels_40.get(),v_best_43.get())?)-c.num(v_dpi_41.get()))])?)<0.0)){let _={store(&v_best_43,v_position_45.get())};}
}}let _={let old=v_position_45.get();let new=c.add(old,D(1.0));store(&v_position_45,new);old};}}
return Ok(v_best_43.get());
}
Ok(U)
}
// callback @ 200
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_59=caps[0];
let v_name_61=Cell::new(U);
let v_v_62=arg(args,0);store(&v_name_61,c.get(v_v_62,D(0.0))?);
Ok(B(c.eq(v_name_61.get(),c.val(v_key_59))))
}
// callback @ 200
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_59=c.slot(U);
c.assign(v_key_59,arg(args,0));
Ok(c.get(c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"KEY_USAGES")?,S("find"),&[c.func(v_callback_60,false,Some(this),&[v_key_59])])?,D(1.0))?)
}
// callback @ 201
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usage_51=caps[0];
let v_name_64=Cell::new(U);
let v_modifiers_65=Cell::new(U);
let v_key_66=Cell::new(U);
let v_v_67=arg(args,0);store(&v_name_64,c.get(v_v_67,D(0.0))?);store(&v_modifiers_65,c.get(v_v_67,D(1.0))?);store(&v_key_66,c.get(v_v_67,D(2.0))?);
Ok(c.concat(&[S(""),v_name_64.get(),S(" ("),c.call(c.load("m_redragon_keys",super::m_redragon_keys::init,"keyName")?,U,&[v_modifiers_65.get(),c.call(c.val(v_usage_51),U,&[v_key_66.get()])?])?,S(")")]))
}
// callback @ 203
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_70=Cell::new(U);
let v_v_71=arg(args,0);store(&v_name_70,c.get(v_v_71,D(0.0))?);
Ok(v_name_70.get())
}
// callback @ 205
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_73=Cell::new(U);
let v_v_74=arg(args,0);store(&v_name_73,c.get(v_v_74,D(0.0))?);
Ok(c.concat(&[S("Key "),v_name_73.get(),S("")]))
}
// callback @ 207
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_76=Cell::new(U);
store(&v_bytes_76,arg(args,0));
Ok(c.method(c.list(&{let mut v_v_77=Vec::new();v_v_77.extend(c.items(v_bytes_76.get())?);v_v_77.push(D(0.0));v_v_77.push(D(0.0));v_v_77.push(D(0.0));v_v_77.push(D(0.0));v_v_77}),S("slice"),&[D(0.0),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_BUTTON_LENGTH")?])?)
}
// callback @ 209
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_79=caps[0];
let v_name_84=Cell::new(U);
let v_v_85=arg(args,0);store(&v_name_84,c.get(v_v_85,D(0.0))?);
Ok(B(c.eq(v_name_84.get(),c.val(v_action_79))))
}
// callback @ 212
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_shortcutName_52=caps[0];
let v_action_79=caps[1];
let v_entry_87=Cell::new(U);
store(&v_entry_87,arg(args,0));
Ok(B(c.eq(c.call(c.val(v_shortcutName_52),U,&[v_entry_87.get()])?,c.val(v_action_79))))
}
// callback @ 215
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_79=caps[0];
let v_name_89=Cell::new(U);
let v_v_90=arg(args,0);store(&v_name_89,c.get(v_v_90,D(0.0))?);
Ok(B(c.eq(v_name_89.get(),c.method(c.val(v_action_79),S("slice"),&[D(4.0)])?)))
}
// callback @ 208
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_actions_48=caps[0];
let v_pad_54=caps[1];
let v_shortcutName_52=caps[2];
let v_usage_51=caps[3];
let v_keyPrefix_49=caps[4];
let v_model_47=caps[5];
let v_action_79=c.slot(U);
c.assign(v_action_79,arg(args,0));
{
let v_fixed_80=Cell::new(U);
let v_shortcut_81=Cell::new(U);
let v_key_82=Cell::new(U);
store(&v_fixed_80,c.method(c.val(v_actions_48),S("find"),&[c.func(v_callback_83,false,Some(this),&[v_action_79])])?);
if c.truth(v_fixed_80.get()){return Ok(c.call(c.val(v_pad_54),U,&[c.get(v_fixed_80.get(),D(1.0))?])?);}
store(&v_shortcut_81,c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"SHORTCUTS")?,S("find"),&[c.func(v_callback_86,false,Some(this),&[v_shortcutName_52,v_action_79])])?);
if c.truth(v_shortcut_81.get()){return Ok(c.call(c.val(v_pad_54),U,&[c.list(&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_KEY_ACTION")?,c.get(v_shortcut_81.get(),D(1.0))?,c.call(c.val(v_usage_51),U,&[c.get(v_shortcut_81.get(),D(2.0))?])?])])?);}
store(&v_key_82,{if c.truth(c.method(c.val(v_action_79),S("startsWith"),&[S("Key ")])?){c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"KEY_USAGES")?,S("find"),&[c.func(v_callback_88,false,Some(this),&[v_action_79])])?}else{U}});
if c.truth(v_key_82.get()){return Ok(c.call(c.val(v_pad_54),U,&[c.list(&{let mut v_v_91=Vec::new();v_v_91.extend(c.items(c.val(v_keyPrefix_49))?);v_v_91.push(c.get(v_key_82.get(),D(1.0))?);v_v_91})])?);}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon "),c.val(v_model_47),S(" button action \""),c.val(v_action_79),S("\" is not offered.")])])?);
}
Ok(U)
}
// callback @ 223
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_94=caps[0];
let v_byte_100=Cell::new(U);
let v_index_101=Cell::new(U);
store(&v_byte_100,arg(args,0));
store(&v_index_101,arg(args,1));
Ok(B(c.eq(v_byte_100.get(),{let left=c.get(c.val(v_bytes_94),v_index_101.get())?;if left.nil(){D(0.0)}else{left}})))
}
// callback @ 223
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_94=caps[0];
let v_encoded_98=Cell::new(U);
store(&v_encoded_98,arg(args,0));
Ok(c.method(v_encoded_98.get(),S("every"),&[c.func(v_callback_99,false,Some(this),&[v_bytes_94])])?)
}
// callback @ 224
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encode_55=caps[0];
let v_option_103=Cell::new(U);
store(&v_option_103,arg(args,0));
Ok(c.call(c.val(v_encode_55),U,&[v_option_103.get()])?)
}
// callback @ 234
fn v_callback_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_94=caps[0];
let v_code_107=Cell::new(U);
let v_v_108=arg(args,0);store(&v_code_107,c.get(v_v_108,D(1.0))?);
Ok(B(c.eq(v_code_107.get(),c.get(c.val(v_bytes_94),D(2.0))?)))
}
// callback @ 238
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_110=Cell::new(U);
store(&v_byte_110,arg(args,0));
Ok(c.method(c.method(v_byte_110.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 221
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_encode_55=caps[0];
let v_options_53=caps[1];
let v_encodedOptions_56=caps[2];
let v_value_93=Cell::new(U);
store(&v_value_93,arg(args,0));
{
let v_bytes_94=c.slot(U);
let v_same_95=Cell::new(U);
let v_named_96=Cell::new(U);
c.assign(v_bytes_94,c.method(c.method(c.global("Array"),S("from"),&[v_value_93.get()])?,S("slice"),&[D(0.0),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_BUTTON_LENGTH")?])?);
store(&v_same_95,c.func(v_callback_97,false,Some(this),&[v_bytes_94]));
let _={let old=c.val(v_encodedOptions_56);let new={let left=old;if left.nil(){c.method(c.val(v_options_53),S("map"),&[c.func(v_callback_102,false,Some(this),&[v_encode_55])])?}else{left}};c.assign(v_encodedOptions_56,new);new};
store(&v_named_96,c.get(c.val(v_options_53),c.method(c.val(v_encodedOptions_56),S("findIndex"),&[v_same_95.get()])?)?);
if c.truth(v_named_96.get()){return Ok(v_named_96.get());}
if c.truth({let left=B(c.eq(c.get(c.val(v_bytes_94),D(0.0))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_KEY_ACTION")?));if c.truth(left){B(c.eq({let left=c.get(c.val(v_bytes_94),D(3.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))}else{left}}){{
let v_combination_104=Cell::new(U);
store(&v_combination_104,c.call(c.load("m_redragon_keys",super::m_redragon_keys::init,"keyName")?,U,&[{let left=c.get(c.val(v_bytes_94),D(1.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(c.val(v_bytes_94),D(2.0))?;if left.nil(){D(0.0)}else{left}}])?);
if c.truth(v_combination_104.get()){return Ok(c.concat(&[S("Keys "),v_combination_104.get(),S("")]));}
}}
if c.truth({let left={let left=B(c.eq(c.get(c.val(v_bytes_94),D(0.0))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_SINGLE_KEY_ACTION")?));if c.truth(left){B(c.eq({let left=c.get(c.val(v_bytes_94),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))}else{left}};if c.truth(left){B(c.eq({let left=c.get(c.val(v_bytes_94),D(3.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))}else{left}}){{
let v_key_105=Cell::new(U);
store(&v_key_105,c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"KEY_USAGES")?,S("find"),&[c.func(v_callback_106,false,Some(this),&[v_bytes_94])])?);
if c.truth(v_key_105.get()){return Ok(c.concat(&[S("Key "),c.get(v_key_105.get(),D(0.0))?,S("")]));}
}}
return Ok(c.concat(&[S("Vendor action ("),c.method(c.method(c.val(v_bytes_94),S("map"),&[c.func(v_callback_109,false,Some(this),&[])])?,S("join"),&[S(" ")])?,S(")")]));
}
Ok(U)
}
// redragonButtonCodec @ 199
fn v_redragonButtonCodec_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_model_47=c.slot(U);
let v_actions_48=c.slot(U);
let v_keyPrefix_49=c.slot(U);
c.assign(v_model_47,arg(args,0));
c.assign(v_actions_48,arg(args,1));
let v_v_50=arg(args,2);c.assign(v_keyPrefix_49,if v_v_50.undef(){c.list(&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_KEY_ACTION")?,D(0.0)])}else{v_v_50});
{
let v_usage_51=c.slot(U);
let v_shortcutName_52=c.slot(U);
let v_options_53=c.slot(U);
let v_pad_54=c.slot(U);
let v_encode_55=c.slot(U);
let v_encodedOptions_56=c.slot(U);
let v_decode_57=Cell::new(U);
c.assign(v_usage_51,c.func(v_callback_58,false,Some(this),&[]));
c.assign(v_shortcutName_52,c.func(v_callback_63,false,Some(this),&[v_usage_51]));
c.assign(v_options_53,c.list(&{let mut v_v_68=Vec::new();v_v_68.extend(c.items(c.method(c.val(v_actions_48),S("map"),&[c.func(v_callback_69,false,Some(this),&[])])?)?);v_v_68.extend(c.items(c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"SHORTCUTS")?,S("map"),&[c.val(v_shortcutName_52)])?)?);v_v_68.extend(c.items(c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"KEY_USAGES")?,S("map"),&[c.func(v_callback_72,false,Some(this),&[])])?)?);v_v_68}));
c.assign(v_pad_54,c.func(v_callback_75,false,Some(this),&[]));
c.assign(v_encode_55,c.func(v_callback_78,false,Some(this),&[v_actions_48,v_pad_54,v_shortcutName_52,v_usage_51,v_keyPrefix_49,v_model_47]));
c.assign(v_encodedOptions_56,U);
store(&v_decode_57,c.func(v_callback_92,false,Some(this),&[v_encode_55,v_options_53,v_encodedOptions_56]));
return Ok(c.obj(&[(S("options"),c.val(v_options_53)),
(S("encode"),c.val(v_encode_55)),
(S("decode"),v_decode_57.get())]));
}
Ok(U)
}
