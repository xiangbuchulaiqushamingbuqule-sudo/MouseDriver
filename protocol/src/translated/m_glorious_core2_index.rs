// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// glorious-core2/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_glorious_core2_index","gloriousCore2Request",c.func(v_gloriousCore2Request_1,false,None,&[]));
c.define("m_glorious_core2_index","decodeGloriousCore2Reply",c.func(v_decodeGloriousCore2Reply_11,false,None,&[]));
c.define("m_glorious_core2_index","okReplyFor",c.func(v_okReplyFor_13,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2FirmwareRequest",c.func(v_encodeGloriousCore2FirmwareRequest_17,false,None,&[]));
c.define("m_glorious_core2_index","decodeGloriousCore2Firmware",c.func(v_decodeGloriousCore2Firmware_20,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2BatteryRequest",c.func(v_encodeGloriousCore2BatteryRequest_30,false,None,&[]));
c.define("m_glorious_core2_index","decodeGloriousCore2Battery",c.func(v_decodeGloriousCore2Battery_31,false,None,&[]));
c.define("m_glorious_core2_index","assertProfile",c.func(v_assertProfile_35,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2Profile",c.func(v_encodeGloriousCore2Profile_37,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2DpiStages",c.func(v_encodeGloriousCore2DpiStages_39,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2DpiColors",c.func(v_encodeGloriousCore2DpiColors_45,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2ActiveDpiStage",c.func(v_encodeGloriousCore2ActiveDpiStage_54,false,None,&[]));
c.define("m_glorious_core2_index","gloriousCore2PollingCode",c.func(v_gloriousCore2PollingCode_57,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2PollingRate",c.func(v_encodeGloriousCore2PollingRate_63,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2Debounce",c.func(v_encodeGloriousCore2Debounce_69,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2AdvancedDebounce",c.func(v_encodeGloriousCore2AdvancedDebounce_72,false,None,&[]));
c.define("m_glorious_core2_index","encodeGloriousCore2MotionSync",c.func(v_encodeGloriousCore2MotionSync_79,false,None,&[]));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_VENDOR_ID",D(9610.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_USAGE_PAGE",D(65535.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_REPORT_ID",D(0.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_FRAME_LENGTH",D(64.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[8219,{\"name\":\"Model O2 Pro 4K/8K\",\"wireless\":false}],[8245,{\"name\":\"Model O2 Pro 4K/8K Wireless receiver\",\"wireless\":true}],[8220,{\"name\":\"Model D2 Pro 4K/8K\",\"wireless\":false}],[8246,{\"name\":\"Model D2 Pro 4K/8K Wireless receiver\",\"wireless\":true}]]")?])?);
c.define("m_glorious_core2_index","GLORIOUS_CORE2_PROFILE_COUNT",D(3.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_PROFILE_DEFAULT",D(1.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_PROFILE_CAPTURED",D(2.0));
c.define("m_glorious_core2_index","TARGET_MOUSE",D(2.0));
c.define("m_glorious_core2_index","TARGET_RECEIVER",D(0.0));
c.define("m_glorious_core2_index","HEADER_LENGTH",D(6.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_BANK",c.obj(&[(S("system"),D(0.0)),
(S("profile"),D(1.0)),
(S("lighting"),D(2.0))]));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_REGISTER",c.obj(&[(S("profileSelect"),D(5.0)),
(S("debounce"),D(8.0)),
(S("motionSync"),D(9.0)),
(S("pollingRate"),D(10.0)),
(S("liftOff"),D(11.0)),
(S("dpiStages"),D(1.0)),
(S("activeDpiStage"),D(2.0)),
(S("dpiColors"),D(1.0)),
(S("firmware"),D(129.0)),
(S("battery"),D(131.0))]));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_STATUS",c.obj(&[(S("ok"),D(161.0)),
(S("busy"),D(160.0)),
(S("failed"),D(162.0)),
(S("asleep"),D(164.0))]));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_MAX_DPI_STAGES",D(6.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_DPI_MIN",D(100.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_DPI_MAX",D(26000.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_DPI_STEP",D(50.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_POLLING_CODES",c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)]),c.list(&[D(2000.0),D(32.0)]),c.list(&[D(4000.0),D(64.0)]),c.list(&[D(8000.0),D(128.0)])]));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_WIRELESS_MAX_POLLING_HZ",D(4000.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_DEBOUNCE_MIN_MS",D(4.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_DEBOUNCE_MAX_MS",D(16.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_DEBOUNCE_STEP_MS",D(2.0));
c.define("m_glorious_core2_index","GLORIOUS_CORE2_DEBOUNCE_DEFAULT_MS",D(10.0));
Ok(U)
}
// gloriousCore2Request @ 100
fn v_gloriousCore2Request_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bank_2=Cell::new(U);
let v_register_3=Cell::new(U);
let v_data_4=Cell::new(U);
let v_length_5=Cell::new(U);
let v_target_6=Cell::new(U);
store(&v_bank_2,arg(args,0));
store(&v_register_3,arg(args,1));
let v_v_7=arg(args,2);store(&v_data_4,if v_v_7.undef(){c.list(&[])}else{v_v_7});
let v_v_8=arg(args,3);store(&v_length_5,if v_v_8.undef(){c.get(v_data_4.get(),S("length"))?}else{v_v_8});
let v_v_9=arg(args,4);store(&v_target_6,if v_v_9.undef(){c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"TARGET_MOUSE")?}else{v_v_9});
{
let v_body_10=Cell::new(U);
if c.truth(B(c.cmp(c.add(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"HEADER_LENGTH")?,c.get(v_data_4.get(),S("length"))?),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_FRAME_LENGTH")?)>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Glorious core2 data does not fit in one frame.")])?);}
store(&v_body_10,c.new_(c.global("Uint8Array"),&[c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_FRAME_LENGTH")?])?);
let _={let obj=v_body_10.get();let key=D(2.0);c.set(obj,key,v_target_6.get())?};
let _={let obj=v_body_10.get();let key=D(3.0);c.set(obj,key,v_length_5.get())?};
let _={let obj=v_body_10.get();let key=D(4.0);c.set(obj,key,v_bank_2.get())?};
let _={let obj=v_body_10.get();let key=D(5.0);c.set(obj,key,v_register_3.get())?};
let _=c.method(v_body_10.get(),S("set"),&[v_data_4.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"HEADER_LENGTH")?])?;
return Ok(v_body_10.get());
}
Ok(U)
}
// decodeGloriousCore2Reply @ 112
fn v_decodeGloriousCore2Reply_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_12=Cell::new(U);
store(&v_body_12,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_body_12.get(),S("length"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"HEADER_LENGTH")?)<0.0)){return Ok(Null);}
return Ok(c.obj(&[(S("status"),c.get(v_body_12.get(),D(0.0))?),
(S("bank"),c.get(v_body_12.get(),D(4.0))?),
(S("register"),c.get(v_body_12.get(),D(5.0))?),
(S("data"),c.method(v_body_12.get(),S("subarray"),&[c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"HEADER_LENGTH")?,c.method(c.global("Math"),S("min"),&[c.get(v_body_12.get(),S("length"))?,c.add(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"HEADER_LENGTH")?,c.get(v_body_12.get(),D(3.0))?)])?])?)]));
}
Ok(U)
}
// okReplyFor @ 122
fn v_okReplyFor_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_14=Cell::new(U);
let v_register_15=Cell::new(U);
store(&v_body_14,arg(args,0));
store(&v_register_15,arg(args,1));
{
let v_reply_16=Cell::new(U);
store(&v_reply_16,c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"decodeGloriousCore2Reply")?,U,&[v_body_14.get()])?);
return Ok({if c.truth({let left={let left=v_reply_16.get();if c.truth(left){B(c.eq(c.get(v_reply_16.get(),S("status"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_STATUS")?,S("ok"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_16.get(),S("register"))?,v_register_15.get()))}else{left}}){v_reply_16.get()}else{Null}});
}
Ok(U)
}
// encodeGloriousCore2FirmwareRequest @ 132
fn v_encodeGloriousCore2FirmwareRequest_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_target_18=Cell::new(U);
let v_v_19=arg(args,0);store(&v_target_18,if v_v_19.undef(){S("mouse")}else{v_v_19});
{

return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("system"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("firmware"))?,c.list(&[]),D(3.0),{if c.truth(B(c.eq(v_target_18.get(),S("mouse")))){c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"TARGET_MOUSE")?}else{c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"TARGET_RECEIVER")?}}])?);
}
Ok(U)
}
// decodeGloriousCore2Firmware @ 135
fn v_decodeGloriousCore2Firmware_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_21=Cell::new(U);
store(&v_body_21,arg(args,0));
{
let v_reply_22=Cell::new(U);
let v_a_23=Cell::new(U);
let v_b_24=Cell::new(U);
let v_c_25=Cell::new(U);
let v_d_26=Cell::new(U);
let v_high_27=Cell::new(U);
let v_low_28=Cell::new(U);
store(&v_reply_22,c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"okReplyFor")?,U,&[v_body_21.get(),c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("firmware"))?])?);
if c.truth({let left=B(!c.truth(v_reply_22.get()));if !c.truth(left){B(c.cmp(c.get(c.get(v_reply_22.get(),S("data"))?,S("length"))?,D(4.0))<0.0)}else{left}}){return Ok(Null);}
let v_v_29=c.get(v_reply_22.get(),S("data"))?;store(&v_a_23,c.get(v_v_29,D(0.0))?);store(&v_b_24,c.get(v_v_29,D(1.0))?);store(&v_c_25,c.get(v_v_29,D(2.0))?);store(&v_d_26,c.get(v_v_29,D(3.0))?);store(&v_high_27,c.get(v_v_29,D(4.0))?);store(&v_low_28,c.get(v_v_29,D(5.0))?);
return Ok(c.obj(&[(S("version"),c.concat(&[S(""),v_a_23.get(),S("."),v_b_24.get(),S("."),v_c_25.get(),S("."),v_d_26.get(),S("")])),
(S("productId"),{if c.truth(B(c.cmp(c.get(c.get(v_reply_22.get(),S("data"))?,S("length"))?,D(6.0))>=0.0)){D((c.int(D((c.int(v_high_27.get())<<(c.int(D(8.0))&31))as f64))|c.int(v_low_28.get()))as f64)}else{Null}})]));
}
Ok(U)
}
// encodeGloriousCore2BatteryRequest @ 143
fn v_encodeGloriousCore2BatteryRequest_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("system"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("battery"))?,c.list(&[]),D(2.0)])?);
}
Ok(U)
}
// decodeGloriousCore2Battery @ 147
fn v_decodeGloriousCore2Battery_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_body_32=Cell::new(U);
store(&v_body_32,arg(args,0));
{
let v_reply_33=Cell::new(U);
let v_percent_34=Cell::new(U);
store(&v_reply_33,c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"okReplyFor")?,U,&[v_body_32.get(),c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("battery"))?])?);
if c.truth({let left=B(!c.truth(v_reply_33.get()));if !c.truth(left){B(c.cmp(c.get(c.get(v_reply_33.get(),S("data"))?,S("length"))?,D(2.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_percent_34,{if c.truth(B(c.eq(c.get(c.get(v_reply_33.get(),S("data"))?,D(1.0))?,D(0.0)))){D(1.0)}else{c.get(c.get(v_reply_33.get(),S("data"))?,D(1.0))?}});
return Ok({if c.truth(B(c.cmp(v_percent_34.get(),D(100.0))<=0.0)){c.obj(&[(S("percent"),v_percent_34.get()),
(S("charging"),B(c.eq(c.get(c.get(v_reply_33.get(),S("data"))?,D(0.0))?,D(1.0))))])}else{Null}});
}
Ok(U)
}
// assertProfile @ 157
fn v_assertProfile_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_36=Cell::new(U);
store(&v_profile_36,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_36.get()])?));if !c.truth(left){B(c.cmp(v_profile_36.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_36.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Glorious core2 profile must be 1 to "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_PROFILE_COUNT")?,S(".")])])?);
}}
}
Ok(U)
}
// encodeGloriousCore2Profile @ 162
fn v_encodeGloriousCore2Profile_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_38=Cell::new(U);
store(&v_profile_38,arg(args,0));
{

let _=c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"assertProfile")?,U,&[v_profile_38.get()])?;
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("system"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("profileSelect"))?,c.list(&[v_profile_38.get()])])?);
}
Ok(U)
}
// encodeGloriousCore2DpiStages @ 178
fn v_encodeGloriousCore2DpiStages_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_40=Cell::new(U);
let v_profile_41=Cell::new(U);
store(&v_stages_40,arg(args,0));
store(&v_profile_41,arg(args,1));
{
let v_data_42=Cell::new(U);
let _=c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"assertProfile")?,U,&[v_profile_41.get()])?;
if c.truth({let left=B(c.cmp(c.get(v_stages_40.get(),S("length"))?,D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_stages_40.get(),S("length"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?)>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Glorious core2 takes 1 to "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?,S(" DPI stages.")])])?);}
store(&v_data_42,c.list(&[v_profile_41.get(),c.get(v_stages_40.get(),S("length"))?]));
{'v_loop_43: for elem in c.items(v_stages_40.get())?{c.step()?;let v_dpi_44=Cell::new(U);store(&v_dpi_44,elem);'v_loop_43_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_44.get()])?));if !c.truth(left){B(c.cmp(v_dpi_44.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_44.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Glorious core2 DPI must be "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MIN")?,S(" to "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DPI_MAX")?,S(".")])])?);
}}
let _=c.method(v_data_42.get(),S("push"),&[D((c.int(v_dpi_44.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_dpi_44.get())&c.int(D(255.0)))as f64),D((c.int(v_dpi_44.get())>>(c.int(D(8.0))&31))as f64),D((c.int(v_dpi_44.get())&c.int(D(255.0)))as f64)])?;
}}}}
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("profile"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("dpiStages"))?,v_data_42.get()])?);
}
Ok(U)
}
// encodeGloriousCore2DpiColors @ 195
fn v_encodeGloriousCore2DpiColors_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_colors_46=Cell::new(U);
let v_profile_47=Cell::new(U);
store(&v_colors_46,arg(args,0));
store(&v_profile_47,arg(args,1));
{
let v_data_48=Cell::new(U);
let _=c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"assertProfile")?,U,&[v_profile_47.get()])?;
if c.truth(B(c.cmp(c.get(v_colors_46.get(),S("length"))?,c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?)>0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Glorious core2 has "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?,S(" stage colors.")])])?);}
store(&v_data_48,c.list(&[v_profile_47.get()]));
{let v_slot_50=Cell::new(U);store(&v_slot_50,D(0.0));'v_loop_49: while c.truth(B(c.cmp(v_slot_50.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_49_next: {{
let v_color_51=Cell::new(U);
let v_match_52=Cell::new(U);
let v_rgb_53=Cell::new(U);
store(&v_color_51,c.get(v_colors_46.get(),v_slot_50.get())?);
if c.truth(B(c.eq(v_color_51.get(),U))){{

let _=c.method(v_data_48.get(),S("push"),&[D(0.0),D(0.0),D(0.0)])?;
break 'v_loop_49_next;
}}
store(&v_match_52,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_color_51.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_52.get()))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Glorious core2 color must be #rrggbb, got "),v_color_51.get(),S(".")])])?);}
store(&v_rgb_53,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_52.get(),D(1.0))?,D(16.0)])?);
let _=c.method(v_data_48.get(),S("push"),&[D((c.int(v_rgb_53.get())>>(c.int(D(16.0))&31))as f64),D((c.int(D((c.int(v_rgb_53.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_rgb_53.get())&c.int(D(255.0)))as f64)])?;
}}let _={let old=v_slot_50.get();let new=c.add(old,D(1.0));store(&v_slot_50,new);new};}}
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("lighting"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("dpiColors"))?,v_data_48.get()])?);
}
Ok(U)
}
// encodeGloriousCore2ActiveDpiStage @ 215
fn v_encodeGloriousCore2ActiveDpiStage_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stageIndex_55=Cell::new(U);
let v_profile_56=Cell::new(U);
store(&v_stageIndex_55,arg(args,0));
store(&v_profile_56,arg(args,1));
{

let _=c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"assertProfile")?,U,&[v_profile_56.get()])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stageIndex_55.get()])?));if !c.truth(left){B(c.cmp(v_stageIndex_55.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stageIndex_55.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_MAX_DPI_STAGES")?)>=0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Glorious core2 DPI stage index is out of range.")])?);}
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("profile"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("activeDpiStage"))?,c.list(&[v_profile_56.get(),c.add(v_stageIndex_55.get(),D(1.0))])])?);
}
Ok(U)
}
// callback @ 239
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hertz_58=caps[0];
let v_rate_61=Cell::new(U);
let v_v_62=arg(args,0);store(&v_rate_61,c.get(v_v_62,D(0.0))?);
Ok(B(c.eq(v_rate_61.get(),c.val(v_hertz_58))))
}
// gloriousCore2PollingCode @ 238
fn v_gloriousCore2PollingCode_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_58=c.slot(U);
c.assign(v_hertz_58,arg(args,0));
{

return Ok({let left='v_opt_59: {c.get({let optional=c.method(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_POLLING_CODES")?,S("find"),&[c.func(v_callback_60,false,Some(this),&[v_hertz_58])])?;if optional.nil(){break 'v_opt_59 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// encodeGloriousCore2PollingRate @ 247
fn v_encodeGloriousCore2PollingRate_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_wiredHz_64=Cell::new(U);
let v_wirelessHz_65=Cell::new(U);
let v_profile_66=Cell::new(U);
store(&v_wiredHz_64,arg(args,0));
store(&v_wirelessHz_65,arg(args,1));
store(&v_profile_66,arg(args,2));
{
let v_wired_67=Cell::new(U);
let v_wireless_68=Cell::new(U);
let _=c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"assertProfile")?,U,&[v_profile_66.get()])?;
store(&v_wired_67,c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2PollingCode")?,U,&[v_wiredHz_64.get()])?);
store(&v_wireless_68,c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2PollingCode")?,U,&[v_wirelessHz_65.get()])?);
if c.truth({let left=B(c.eq(v_wired_67.get(),Null));if !c.truth(left){B(c.eq(v_wireless_68.get(),Null))}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Glorious core2 has no polling code for "),{if c.truth(B(c.eq(v_wired_67.get(),Null))){v_wiredHz_64.get()}else{v_wirelessHz_65.get()}},S(" Hz.")])])?);}
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("profile"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("pollingRate"))?,c.list(&[v_profile_66.get(),v_wired_67.get(),v_wireless_68.get()])])?);
}
Ok(U)
}
// encodeGloriousCore2Debounce @ 262
fn v_encodeGloriousCore2Debounce_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_70=Cell::new(U);
let v_profile_71=Cell::new(U);
store(&v_milliseconds_70,arg(args,0));
store(&v_profile_71,arg(args,1));
{

let _=c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"assertProfile")?,U,&[v_profile_71.get()])?;
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_70.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_70.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_70.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Glorious core2 debounce must be 0 to "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("system"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("debounce"))?,c.list(&[v_profile_71.get(),v_milliseconds_70.get(),D(0.0),D(0.0),D(0.0),D(0.0),D(0.0)])])?);
}
Ok(U)
}
// callback @ 273
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_77=Cell::new(U);
store(&v_value_77,arg(args,0));
Ok({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_77.get()])?));if !c.truth(left){B(c.cmp(v_value_77.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_77.get(),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_MAX_MS")?)>0.0)}else{left}})
}
// encodeGloriousCore2AdvancedDebounce @ 270
fn v_encodeGloriousCore2AdvancedDebounce_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_times_73=Cell::new(U);
let v_profile_74=Cell::new(U);
store(&v_times_73,arg(args,0));
store(&v_profile_74,arg(args,1));
{
let v_values_75=Cell::new(U);
let _=c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"assertProfile")?,U,&[v_profile_74.get()])?;
store(&v_values_75,c.list(&[c.get(v_times_73.get(),S("beforePress"))?,c.get(v_times_73.get(),S("beforeRelease"))?,c.get(v_times_73.get(),S("afterPress"))?,c.get(v_times_73.get(),S("afterRelease"))?,c.get(v_times_73.get(),S("liftOffPress"))?]));
if c.truth(c.method(v_values_75.get(),S("some"),&[c.func(v_callback_76,false,Some(this),&[])])?){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Glorious core2 debounce must be 0 to "),c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("system"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("debounce"))?,c.list(&{let mut v_v_78=Vec::new();v_v_78.push(v_profile_74.get());v_v_78.extend(c.items(v_values_75.get())?);v_v_78.push(D(0.0));v_v_78})])?);
}
Ok(U)
}
// encodeGloriousCore2MotionSync @ 279
fn v_encodeGloriousCore2MotionSync_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_80=Cell::new(U);
let v_profile_81=Cell::new(U);
store(&v_enabled_80,arg(args,0));
store(&v_profile_81,arg(args,1));
{

let _=c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"assertProfile")?,U,&[v_profile_81.get()])?;
return Ok(c.call(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"gloriousCore2Request")?,U,&[c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_BANK")?,S("profile"))?,c.get(c.load("m_glorious_core2_index",super::m_glorious_core2_index::init,"GLORIOUS_CORE2_REGISTER")?,S("motionSync"))?,c.list(&[v_profile_81.get(),{if c.truth(v_enabled_80.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
