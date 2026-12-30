// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// leobog/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_leobog_index","leobogGm3BuildRequest",c.func(v_leobogGm3BuildRequest_1,false,None,&[]));
c.define("m_leobog_index","leobogGm3BuildPowerRequest",c.func(v_leobogGm3BuildPowerRequest_10,false,None,&[]));
c.define("m_leobog_index","leobogGm3BuildLinkRequest",c.func(v_leobogGm3BuildLinkRequest_11,false,None,&[]));
c.define("m_leobog_index","leobogGm3BuildConfigReadRequest",c.func(v_leobogGm3BuildConfigReadRequest_12,false,None,&[]));
c.define("m_leobog_index","leobogGm3BuildConfigWriteRequest",c.func(v_leobogGm3BuildConfigWriteRequest_13,false,None,&[]));
c.define("m_leobog_index","leobogGm3BuildButtonRequest",c.func(v_leobogGm3BuildButtonRequest_15,false,None,&[]));
c.define("m_leobog_index","leobogGm3BuildMacroRequest",c.func(v_leobogGm3BuildMacroRequest_17,false,None,&[]));
c.define("m_leobog_index","leobogGm3ParseConfig",c.func(v_leobogGm3ParseConfig_19,false,None,&[]));
c.define("m_leobog_index","prependReportId",c.func(v_prependReportId_24,false,None,&[]));
c.define("m_leobog_index","leobogGm3NormaliseResponse",c.func(v_leobogGm3NormaliseResponse_27,false,None,&[]));
c.define("m_leobog_index","leobogGm3ParsePower",c.func(v_leobogGm3ParsePower_29,false,None,&[]));
c.define("m_leobog_index","leobogGm3ParseLink",c.func(v_leobogGm3ParseLink_33,false,None,&[]));
c.define("m_leobog_index","LEOBOG_GM3_VENDOR_ID",D(9610.0));
c.define("m_leobog_index","LEOBOG_GM3_WIRED_PRODUCT_ID",D(310.0));
c.define("m_leobog_index","LEOBOG_GM3_RECEIVER_PRODUCT_ID",D(312.0));
c.define("m_leobog_index","LEOBOG_GM3_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_WIRED_PRODUCT_ID")?,c.obj(&[(S("name"),S("GM3")),
(S("connection"),S("Wired")),
(S("verified"),B(true))])]),c.list(&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_RECEIVER_PRODUCT_ID")?,c.obj(&[(S("name"),S("GM3")),
(S("connection"),S("Wireless")),
(S("verified"),B(true))])])])])?);
c.define("m_leobog_index","LEOBOG_GM3_PRODUCT_IDS",c.list(&{let mut v_v_39=Vec::new();v_v_39.extend(c.items(c.method(c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_PRODUCTS")?,S("keys"),&[])?)?);v_v_39}));
c.define("m_leobog_index","LEOBOG_GM3_USAGE_PAGE",D(65282.0));
c.define("m_leobog_index","LEOBOG_GM3_USAGE",D(2.0));
c.define("m_leobog_index","LEOBOG_GM3_POWER_REPORT_ID",D(9.0));
c.define("m_leobog_index","LEOBOG_GM3_POWER_COMMAND",D(9.0));
c.define("m_leobog_index","LEOBOG_GM3_POWER_PACKET_LENGTH",D(520.0));
c.define("m_leobog_index","LEOBOG_GM3_POWER_LEVEL_OFFSET",D(8.0));
c.define("m_leobog_index","LEOBOG_GM3_LINK_REPORT_ID",D(9.0));
c.define("m_leobog_index","LEOBOG_GM3_LINK_COMMAND",D(7.0));
c.define("m_leobog_index","LEOBOG_GM3_LINK_SUBCOMMAND",D(0.0));
c.define("m_leobog_index","LEOBOG_GM3_LINK_STATE_OFFSET",D(8.0));
c.define("m_leobog_index","LEOBOG_GM3_CONFIG_READ_COMMAND",D(68.0));
c.define("m_leobog_index","LEOBOG_GM3_CONFIG_WRITE_COMMAND",D(4.0));
c.define("m_leobog_index","LEOBOG_GM3_CONFIG_SUBCOMMAND",D(0.0));
Ok(U)
}
// callback @ 80
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_8=Cell::new(U);
let v_byte_9=Cell::new(U);
store(&v_sum_8,arg(args,0));
store(&v_byte_9,arg(args,1));
Ok(c.add(v_sum_8.get(),v_byte_9.get()))
}
// leobogGm3BuildRequest @ 71
fn v_leobogGm3BuildRequest_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
let v_subCommand_3=Cell::new(U);
let v_payload_4=Cell::new(U);
store(&v_command_2,arg(args,0));
store(&v_subCommand_3,arg(args,1));
let v_v_5=arg(args,2);store(&v_payload_4,if v_v_5.undef(){c.new_(c.global("Uint8Array"),&[D(0.0)])?}else{v_v_5});
{
let v_frame_6=Cell::new(U);
store(&v_frame_6,c.new_(c.global("Uint8Array"),&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_PACKET_LENGTH")?])?);
let _={let obj=v_frame_6.get();let key=D(0.0);c.set(obj,key,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?)?};
let _={let obj=v_frame_6.get();let key=D(2.0);c.set(obj,key,v_command_2.get())?};
let _={let obj=v_frame_6.get();let key=D(3.0);c.set(obj,key,v_subCommand_3.get())?};
let _={let obj=v_frame_6.get();let key=D(4.0);c.set(obj,key,D(1.0))?};
let _={let obj=v_frame_6.get();let key=D(6.0);c.set(obj,key,D((c.int(c.get(v_payload_4.get(),S("length"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=v_frame_6.get();let key=D(7.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_payload_4.get(),S("length"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _=c.method(v_frame_6.get(),S("set"),&[v_payload_4.get(),D(8.0)])?;
let _={let obj=v_frame_6.get();let key=D(1.0);c.set(obj,key,D((c.int(c.method(c.method(v_frame_6.get(),S("subarray"),&[D(2.0)])?,S("reduce"),&[c.func(v_callback_7,false,Some(this),&[]),D(0.0)])?)&c.int(D(255.0)))as f64))?};
return Ok(v_frame_6.get());
}
Ok(U)
}
// leobogGm3BuildPowerRequest @ 88
fn v_leobogGm3BuildPowerRequest_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildRequest")?,U,&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_COMMAND")?,D(1.0),c.new_(c.global("Uint8Array"),&[D(1.0)])?])?);
}
Ok(U)
}
// leobogGm3BuildLinkRequest @ 92
fn v_leobogGm3BuildLinkRequest_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildRequest")?,U,&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_LINK_COMMAND")?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_LINK_SUBCOMMAND")?,c.new_(c.global("Uint8Array"),&[D(1.0)])?])?);
}
Ok(U)
}
// leobogGm3BuildConfigReadRequest @ 100
fn v_leobogGm3BuildConfigReadRequest_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildRequest")?,U,&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_CONFIG_READ_COMMAND")?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_CONFIG_SUBCOMMAND")?,c.new_(c.global("Uint8Array"),&[c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?])?])?);
}
Ok(U)
}
// leobogGm3BuildConfigWriteRequest @ 103
fn v_leobogGm3BuildConfigWriteRequest_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_14=Cell::new(U);
store(&v_payload_14,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_payload_14.get(),S("length"))?,c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The onboard block must be "),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?,S(" bytes, got "),c.get(v_payload_14.get(),S("length"))?,S(".")])])?);
}}
return Ok(c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildRequest")?,U,&[c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_CONFIG_WRITE_COMMAND")?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_CONFIG_SUBCOMMAND")?,v_payload_14.get()])?);
}
Ok(U)
}
// leobogGm3BuildButtonRequest @ 115
fn v_leobogGm3BuildButtonRequest_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_16=Cell::new(U);
store(&v_payload_16,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_payload_16.get(),S("length"))?,c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_TABLE_LENGTH")?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The button table must be "),c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_TABLE_LENGTH")?,S(" bytes, got "),c.get(v_payload_16.get(),S("length"))?,S(".")])])?);
}}
return Ok(c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildRequest")?,U,&[c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_COMMAND")?,c.load("m_leobog_buttons",super::m_leobog_buttons::init,"LEOBOG_GM3_BUTTON_SUBCOMMAND")?,v_payload_16.get()])?);
}
Ok(U)
}
// leobogGm3BuildMacroRequest @ 126
fn v_leobogGm3BuildMacroRequest_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_18=Cell::new(U);
store(&v_payload_18,arg(args,0));
{

if c.truth({let left=B(c.eq(c.get(v_payload_18.get(),S("length"))?,D(0.0)));if !c.truth(left){B(c.cmp(c.get(v_payload_18.get(),S("length"))?,D(512.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("A macro record must be 1-512 bytes, got "),c.get(v_payload_18.get(),S("length"))?,S(".")])])?);
}}
return Ok(c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3BuildRequest")?,U,&[c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_COMMAND")?,c.load("m_leobog_macros",super::m_leobog_macros::init,"LEOBOG_GM3_MACRO_SUBCOMMAND")?,v_payload_18.get()])?);
}
Ok(U)
}
// leobogGm3ParseConfig @ 133
fn v_leobogGm3ParseConfig_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_20=Cell::new(U);
store(&v_response_20,arg(args,0));
{
let v_candidates_21=Cell::new(U);
store(&v_candidates_21,{if c.truth(B(c.eq(c.get(v_response_20.get(),D(0.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?))){c.list(&[v_response_20.get(),c.call(c.load("m_leobog_index",super::m_leobog_index::init,"prependReportId")?,U,&[v_response_20.get()])?])}else{c.list(&[c.call(c.load("m_leobog_index",super::m_leobog_index::init,"prependReportId")?,U,&[v_response_20.get()])?])}});
{'v_loop_22: for elem in c.items(v_candidates_21.get())?{c.step()?;let v_frame_23=Cell::new(U);store(&v_frame_23,elem);'v_loop_22_next: {{

if c.truth({let left={let left=B(c.cmp(c.get(v_frame_23.get(),S("length"))?,c.add(D(8.0),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?))>=0.0);if c.truth(left){B(c.eq(c.get(v_frame_23.get(),D(0.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?))}else{left}};if c.truth(left){B(c.eq(c.get(v_frame_23.get(),D(2.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_CONFIG_READ_COMMAND")?))}else{left}}){{

return Ok(c.method(v_frame_23.get(),S("slice"),&[D(8.0),c.add(D(8.0),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?)])?);
}}
}}}}
return Ok(Null);
}
Ok(U)
}
// prependReportId @ 150
fn v_prependReportId_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_25=Cell::new(U);
store(&v_response_25,arg(args,0));
{
let v_frame_26=Cell::new(U);
store(&v_frame_26,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_response_25.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_frame_26.get();let key=D(0.0);c.set(obj,key,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?)?};
let _=c.method(v_frame_26.get(),S("set"),&[v_response_25.get(),D(1.0)])?;
return Ok(v_frame_26.get());
}
Ok(U)
}
// leobogGm3NormaliseResponse @ 157
fn v_leobogGm3NormaliseResponse_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_28=Cell::new(U);
store(&v_response_28,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_response_28.get(),D(0.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?))){return Ok(v_response_28.get());}
return Ok(c.call(c.load("m_leobog_index",super::m_leobog_index::init,"prependReportId")?,U,&[v_response_28.get()])?);
}
Ok(U)
}
// leobogGm3ParsePower @ 163
fn v_leobogGm3ParsePower_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_30=Cell::new(U);
store(&v_response_30,arg(args,0));
{
let v_frame_31=Cell::new(U);
let v_percent_32=Cell::new(U);
store(&v_frame_31,c.call(c.load("m_leobog_index",super::m_leobog_index::init,"leobogGm3NormaliseResponse")?,U,&[v_response_30.get()])?);
if c.truth({let left={let left=B(c.cmp(c.get(v_frame_31.get(),S("length"))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_LEVEL_OFFSET")?)<=0.0);if !c.truth(left){B(!c.eq(c.get(v_frame_31.get(),D(0.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_frame_31.get(),D(2.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_COMMAND")?))}else{left}}){{

return Ok(Null);
}}
store(&v_percent_32,c.get(v_frame_31.get(),c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_POWER_LEVEL_OFFSET")?)?);
return Ok({if c.truth(B(c.cmp(v_percent_32.get(),D(100.0))<=0.0)){v_percent_32.get()}else{Null}});
}
Ok(U)
}
// leobogGm3ParseLink @ 182
fn v_leobogGm3ParseLink_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_34=Cell::new(U);
store(&v_response_34,arg(args,0));
{
let v_alignments_35=Cell::new(U);
store(&v_alignments_35,{if c.truth(B(c.eq(c.get(v_response_34.get(),D(0.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_LINK_REPORT_ID")?))){c.list(&[v_response_34.get(),c.call(c.load("m_leobog_index",super::m_leobog_index::init,"prependReportId")?,U,&[v_response_34.get()])?])}else{c.list(&[c.call(c.load("m_leobog_index",super::m_leobog_index::init,"prependReportId")?,U,&[v_response_34.get()])?])}});
{'v_loop_36: for elem in c.items(v_alignments_35.get())?{c.step()?;let v_frame_37=Cell::new(U);store(&v_frame_37,elem);'v_loop_36_next: {{
let v_state_38=Cell::new(U);
if c.truth({let left={let left=B(c.cmp(c.get(v_frame_37.get(),S("length"))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_LINK_STATE_OFFSET")?)<=0.0);if !c.truth(left){B(!c.eq(c.get(v_frame_37.get(),D(0.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_LINK_REPORT_ID")?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_frame_37.get(),D(2.0))?,c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_LINK_COMMAND")?))}else{left}}){{

break 'v_loop_36_next;
}}
store(&v_state_38,c.get(v_frame_37.get(),c.load("m_leobog_index",super::m_leobog_index::init,"LEOBOG_GM3_LINK_STATE_OFFSET")?)?);
if c.truth(B(c.eq(v_state_38.get(),D(0.0)))){return Ok(B(false));}
if c.truth(B(c.eq(v_state_38.get(),D(1.0)))){return Ok(B(true));}
}}}}
return Ok(Null);
}
Ok(U)
}
