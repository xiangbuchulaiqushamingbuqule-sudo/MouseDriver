// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// utechsmart/venus.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_utechsmart_venus","integer",c.func(v_integer_1,false,None,&[]));
c.define("m_utechsmart_venus","transfer",c.func(v_transfer_6,false,None,&[]));
c.define("m_utechsmart_venus","bytes",c.func(v_bytes_10,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusEncodeRead",c.func(v_utechsmartVenusEncodeRead_15,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusReadReportId",c.func(v_utechsmartVenusReadReportId_19,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusEncodeWrite",c.func(v_utechsmartVenusEncodeWrite_21,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusDecodeRead",c.func(v_utechsmartVenusDecodeRead_24,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusEncodeControl",c.func(v_utechsmartVenusEncodeControl_32,false,None,&[]));
c.define("m_utechsmart_venus","pollingCode",c.func(v_pollingCode_36,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusEncodeSession",c.func(v_utechsmartVenusEncodeSession_40,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusEncodeApply",c.func(v_utechsmartVenusEncodeApply_43,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusProfileAddress",c.func(v_utechsmartVenusProfileAddress_45,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusPollAddress",c.func(v_utechsmartVenusPollAddress_47,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusStageAddress",c.func(v_utechsmartVenusStageAddress_49,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusButtonAddress",c.func(v_utechsmartVenusButtonAddress_53,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusEncodeDpi",c.func(v_utechsmartVenusEncodeDpi_56,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusDecodeDpi",c.func(v_utechsmartVenusDecodeDpi_61,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusDecodeButtonAction",c.func(v_utechsmartVenusDecodeButtonAction_66,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusEncodeButtonAction",c.func(v_utechsmartVenusEncodeButtonAction_73,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusButtonActionName",c.func(v_utechsmartVenusButtonActionName_85,false,None,&[]));
c.define("m_utechsmart_venus","readMemory",c.func(v_readMemory_105,false,None,&[]));
c.define("m_utechsmart_venus","profileHeader",c.func(v_profileHeader_110,false,None,&[]));
c.define("m_utechsmart_venus","buttonCount",c.func(v_buttonCount_114,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusDecodeStatus",c.func(v_utechsmartVenusDecodeStatus_118,false,None,&[]));
c.define("m_utechsmart_venus","utechsmartVenusPlanWrite",c.func(v_utechsmartVenusPlanWrite_135,false,None,&[]));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_VENDOR_ID",D(1241.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_PRODUCT_ID",D(64597.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_INTERFACE",D(2.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_CONFIG_USAGE_PAGE",D(65440.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_CONFIG_USAGE",D(1.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_REPORT_ID",D(2.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_REPORT_SIZE",D(16.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_LONG_REPORT_ID",D(3.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_LONG_REPORT_SIZE",D(64.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_MAX_READ",D(56.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_MAX_WRITE",D(8.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_PROFILE_COUNT",D(5.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_MAX_STAGES",D(10.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_BUTTON_COUNT",D(20.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_ACTIVE_PROFILE_ADDRESS",D(44.0));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_PROFILE_BASES",c.list(&[D(64.0),D(256.0),D(432.0),D(608.0),D(784.0)]));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_BUTTON_BASES",c.list(&[D(128.0),D(320.0),D(496.0),D(672.0),D(848.0)]));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_utechsmart_venus","BASE_DPI_LABELS",c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?,S("filter"),&[c.func(v_callback_148,false,Some(this),&[])])?);
c.define("m_utechsmart_venus","BASE_CODES",c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BASE_DPI_LABELS")?,S("map"),&[c.func(v_callback_150,false,Some(this),&[])])?);
c.define("m_utechsmart_venus","UTECHSMART_VENUS_DPI_LABELS",c.list(&{let mut v_v_152=Vec::new();v_v_152.extend(c.items(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_DPI_LABELS")?)?);v_v_152.extend(c.items(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(13.0))]),c.func(v_callback_153,false,Some(this),&[])])?)?);v_v_152.push(D(16400.0));v_v_152}));
c.define("m_utechsmart_venus","UTECHSMART_VENUS_BUTTON_ACTIONS",c.list(&[c.list(&[S("Left click"),c.list(&[D(129.0)])]),c.list(&[S("Right click"),c.list(&[D(130.0)])]),c.list(&[S("Middle click"),c.list(&[D(131.0)])]),c.list(&[S("Back"),c.list(&[D(132.0)])]),c.list(&[S("Forward"),c.list(&[D(133.0)])]),c.list(&[S("DPI down"),c.list(&[D(137.0)])]),c.list(&[S("DPI up"),c.list(&[D(138.0)])]),c.list(&[S("Profile cycle"),c.list(&[D(141.0)])]),c.list(&[S("Disabled"),c.list(&[D(0.0)])])]));
c.define("m_utechsmart_venus","BUTTON_CODEC",c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonButtonCodec")?,U,&[S("FC55"),c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_BUTTON_ACTIONS")?,c.list(&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_SINGLE_KEY_ACTION")?,D(0.0)])])?);
c.define("m_utechsmart_venus","KEYS",c.list(&{let mut v_v_156=Vec::new();v_v_156.extend(c.items(c.load("m_redragon_keys",super::m_redragon_keys::init,"KEY_USAGES")?)?);v_v_156.extend(c.items(c.load("m_redragon_keys",super::m_redragon_keys::init,"NUMPAD_USAGES")?)?);v_v_156}));
Ok(U)
}
// integer @ 34
fn v_integer_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_min_3=Cell::new(U);
let v_max_4=Cell::new(U);
let v_name_5=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_min_3,arg(args,1));
store(&v_max_4,arg(args,2));
store(&v_name_5,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),v_min_3.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),v_max_4.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("UtechSmart Venus "),v_name_5.get(),S(" "),v_value_2.get(),S(" is outside "),v_min_3.get(),S("-"),v_max_4.get(),S(".")])])?);
}}
}
Ok(U)
}
// transfer @ 39
fn v_transfer_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_7=Cell::new(U);
let v_length_8=Cell::new(U);
let v_max_9=Cell::new(U);
store(&v_address_7,arg(args,0));
store(&v_length_8,arg(args,1));
store(&v_max_9,arg(args,2));
{

let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_address_7.get(),D(0.0),D(65535.0),S("address")])?;
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_length_8.get(),D(1.0),v_max_9.get(),S("length")])?;
if c.truth(B(c.cmp(c.add(v_address_7.get(),v_length_8.get()),D(65536.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("UtechSmart Venus transfer crosses 16-bit address space.")])?);}
}
Ok(U)
}
// callback @ 48
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_14=Cell::new(U);
store(&v_byte_14,arg(args,0));
{

let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_byte_14.get(),D(0.0),D(255.0),S("byte")])?;
return Ok(v_byte_14.get());
}
Ok(U)
}
// bytes @ 45
fn v_bytes_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_11=Cell::new(U);
let v_length_12=Cell::new(U);
store(&v_value_11,arg(args,0));
store(&v_length_12,arg(args,1));
{

if c.truth(B(!c.eq(c.get(v_value_11.get(),S("length"))?,v_length_12.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("UtechSmart Venus expected "),v_length_12.get(),S(" bytes.")])])?);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(c.global("Array"),S("from"),&[v_value_11.get(),c.func(v_callback_13,false,Some(this),&[])])?])?);
}
Ok(U)
}
// utechsmartVenusEncodeRead @ 54
fn v_utechsmartVenusEncodeRead_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_16=Cell::new(U);
let v_length_17=Cell::new(U);
store(&v_address_16,arg(args,0));
store(&v_length_17,arg(args,1));
{
let v_frame_18=Cell::new(U);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"transfer")?,U,&[v_address_16.get(),v_length_17.get(),c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_MAX_READ")?])?;
store(&v_frame_18,c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeRead")?,U,&[v_address_16.get(),c.method(c.global("Math"),S("min"),&[v_length_17.get(),D(8.0)])?])?);
let _={let obj=v_frame_18.get();let key=D(4.0);c.set(obj,key,v_length_17.get())?};
return Ok(v_frame_18.get());
}
Ok(U)
}
// utechsmartVenusReadReportId @ 62
fn v_utechsmartVenusReadReportId_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_20=Cell::new(U);
store(&v_length_20,arg(args,0));
{

let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_length_20.get(),D(1.0),c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_MAX_READ")?,S("read length")])?;
return Ok({if c.truth(B(c.cmp(v_length_20.get(),D(8.0))<=0.0)){D(2.0)}else{D(3.0)}});
}
Ok(U)
}
// utechsmartVenusEncodeWrite @ 71
fn v_utechsmartVenusEncodeWrite_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_22=Cell::new(U);
let v_data_23=Cell::new(U);
store(&v_address_22,arg(args,0));
store(&v_data_23,arg(args,1));
{

let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"transfer")?,U,&[v_address_22.get(),c.get(v_data_23.get(),S("length"))?,c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_MAX_WRITE")?])?;
return Ok(c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeWrite")?,U,&[v_address_22.get(),v_data_23.get()])?);
}
Ok(U)
}
// utechsmartVenusDecodeRead @ 80
fn v_utechsmartVenusDecodeRead_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_answer_25=Cell::new(U);
let v_address_26=Cell::new(U);
let v_length_27=Cell::new(U);
let v_options_28=Cell::new(U);
store(&v_answer_25,arg(args,0));
store(&v_address_26,arg(args,1));
store(&v_length_27,arg(args,2));
let v_v_29=arg(args,3);store(&v_options_28,if v_v_29.undef(){c.obj(&[])}else{v_v_29});
{
let v_reportId_30=Cell::new(U);
let v_body_31=Cell::new(U);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"transfer")?,U,&[v_address_26.get(),v_length_27.get(),c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_MAX_READ")?])?;
store(&v_reportId_30,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusReadReportId")?,U,&[v_length_27.get()])?);
store(&v_body_31,{if c.truth(B(c.eq(c.get(v_answer_25.get(),D(0.0))?,v_reportId_30.get()))){c.method(v_answer_25.get(),S("subarray"),&[D(1.0)])?}else{v_answer_25.get()}});
if c.truth({let left={let left={let left={let left={let left=B(c.cmp(c.get(v_body_31.get(),S("length"))?,c.add(D(7.0),v_length_27.get()))<0.0);if !c.truth(left){B(!c.eq(c.get(v_body_31.get(),D(0.0))?,D(8.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_31.get(),D(3.0))?,v_length_27.get()))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_31.get(),D(5.0))?,D(250.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_body_31.get(),D(6.0))?,D(250.0)))}else{left}};if !c.truth(left){{let left=B(!c.eq(c.get(v_options_28.get(),S("validateStatus"))?,B(false)));if c.truth(left){B(!c.eq(c.get(v_body_31.get(),D(2.0))?,D((c.int(c.add(D(96.0),D((c.int(v_address_26.get())>>(c.int(D(8.0))&31))as f64)))&c.int(D(255.0)))as f64)))}else{left}}}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("UtechSmart Venus unexpected read reply.")])?);
}}
return Ok(c.method(v_body_31.get(),S("slice"),&[D(7.0),c.add(D(7.0),v_length_27.get())])?);
}
Ok(U)
}
// utechsmartVenusEncodeControl @ 92
fn v_utechsmartVenusEncodeControl_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_control_33=Cell::new(U);
store(&v_control_33,arg(args,0));
{
let v_codes_34=Cell::new(U);
let v_frame_35=Cell::new(U);
store(&v_codes_34,c.obj(&[(S("enter"),D(1.0)),
(S("buttons"),D(2.0)),
(S("dpi"),D(4.0)),
(S("led"),D(8.0)),
(S("exit"),D(16.0))]));
if c.truth(B(!c.truth(c.method(c.global("Object"),S("hasOwn"),&[v_codes_34.get(),v_control_33.get()])?))){return Err(c.new_(c.global("Error"),&[S("UtechSmart Venus unknown control.")])?);}
store(&v_frame_35,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _=c.method(v_frame_35.get(),S("set"),&[c.list(&[D(2.0),D(241.0),D(2.0),c.get(v_codes_34.get(),v_control_33.get())?])])?;
return Ok(v_frame_35.get());
}
Ok(U)
}
// callback @ 101
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_37=caps[0];
let v_rate_39=Cell::new(U);
store(&v_rate_39,arg(args,0));
Ok(B(c.eq(v_rate_39.get(),c.val(v_hz_37))))
}
// pollingCode @ 100
fn v_pollingCode_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_37=c.slot(U);
c.assign(v_hz_37,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_POLLING_RATES")?,S("some"),&[c.func(v_callback_38,false,Some(this),&[v_hz_37])])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("UtechSmart Venus unsupported polling rate "),c.val(v_hz_37),S(".")])])?);}
return Ok(D(c.num(D(1000.0))/c.num(c.val(v_hz_37))));
}
Ok(U)
}
// utechsmartVenusEncodeSession @ 108
fn v_utechsmartVenusEncodeSession_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_state_41=Cell::new(U);
store(&v_state_41,arg(args,0));
{
let v_frame_42=Cell::new(U);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_state_41.get(),D(0.0),D(1.0),S("session state")])?;
store(&v_frame_42,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _=c.method(v_frame_42.get(),S("set"),&[c.list(&[D(2.0),D(245.0),v_state_41.get()])])?;
return Ok(v_frame_42.get());
}
Ok(U)
}
// utechsmartVenusEncodeApply @ 118
fn v_utechsmartVenusEncodeApply_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_frame_44=Cell::new(U);
store(&v_frame_44,c.new_(c.global("Uint8Array"),&[D(16.0)])?);
let _=c.method(v_frame_44.get(),S("set"),&[c.list(&[D(2.0),D(241.0),D(2.0),D(8.0)])])?;
return Ok(v_frame_44.get());
}
Ok(U)
}
// utechsmartVenusProfileAddress @ 124
fn v_utechsmartVenusProfileAddress_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_46=Cell::new(U);
store(&v_profile_46,arg(args,0));
{

let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_profile_46.get(),D(0.0),D(4.0),S("profile")])?;
return Ok(c.get(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_PROFILE_BASES")?,v_profile_46.get())?);
}
Ok(U)
}
// utechsmartVenusPollAddress @ 131
fn v_utechsmartVenusPollAddress_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_48=Cell::new(U);
store(&v_profile_48,arg(args,0));
{

let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusProfileAddress")?,U,&[v_profile_48.get()])?;
return Ok(c.add(D(50.0),D(c.num(D(2.0))*c.num(v_profile_48.get()))));
}
Ok(U)
}
// utechsmartVenusStageAddress @ 136
fn v_utechsmartVenusStageAddress_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_50=Cell::new(U);
let v_stage_51=Cell::new(U);
store(&v_profile_50,arg(args,0));
store(&v_stage_51,arg(args,1));
{
let v_base_52=Cell::new(U);
store(&v_base_52,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusProfileAddress")?,U,&[v_profile_50.get()])?);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_stage_51.get(),D(0.0),D(9.0),S("stage")])?;
return Ok(c.add(c.add(v_base_52.get(),D(4.0)),D(c.num(D(6.0))*c.num(v_stage_51.get()))));
}
Ok(U)
}
// utechsmartVenusButtonAddress @ 143
fn v_utechsmartVenusButtonAddress_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_54=Cell::new(U);
let v_slot_55=Cell::new(U);
store(&v_profile_54,arg(args,0));
store(&v_slot_55,arg(args,1));
{

let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusProfileAddress")?,U,&[v_profile_54.get()])?;
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_slot_55.get(),D(0.0),D(19.0),S("button slot")])?;
return Ok(c.add(c.add(c.get(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_BUTTON_BASES")?,v_profile_54.get())?,D(2.0)),D(c.num(D(4.0))*c.num(v_slot_55.get()))));
}
Ok(U)
}
// utechsmartVenusEncodeDpi @ 158
fn v_utechsmartVenusEncodeDpi_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_57=Cell::new(U);
store(&v_dpi_57,arg(args,0));
{
let v_label_58=Cell::new(U);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_dpi_57.get(),D(200.0),D(16400.0),S("DPI")])?;
store(&v_label_58,c.get(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_DPI_LABELS")?,D(0.0))?);
{'v_loop_59: for elem in c.items(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_DPI_LABELS")?)?{c.step()?;let v_candidate_60=Cell::new(U);store(&v_candidate_60,elem);'v_loop_59_next: {{

if c.truth(B(c.cmp(c.method(c.global("Math"),S("abs"),&[D(c.num(v_candidate_60.get())-c.num(v_dpi_57.get()))])?,c.method(c.global("Math"),S("abs"),&[D(c.num(v_label_58.get())-c.num(v_dpi_57.get()))])?)<0.0)){let _={store(&v_label_58,v_candidate_60.get())};}
}}}}
if c.truth(B(c.cmp(v_label_58.get(),D(12400.0))<=0.0)){return Ok(c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724EncodeDpi")?,U,&[v_label_58.get()])?);}
if c.truth(B(c.eq(v_label_58.get(),D(16400.0)))){return Ok(c.obj(&[(S("dpi"),v_label_58.get()),
(S("value"),D(124.0)),
(S("range"),D(4.0))]));}
return Ok(c.obj(&[(S("dpi"),v_label_58.get()),
(S("value"),c.get(c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724EncodeDpi")?,U,&[D(c.num(v_label_58.get())/c.num(D(3.0)))])?,S("value"))?),
(S("range"),D(4.0))]));
}
Ok(U)
}
// utechsmartVenusDecodeDpi @ 176
fn v_utechsmartVenusDecodeDpi_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_62=Cell::new(U);
let v_range_63=Cell::new(U);
store(&v_value_62,arg(args,0));
store(&v_range_63,arg(args,1));
{
let v_scale_64=Cell::new(U);
let v_index_65=Cell::new(U);
if c.truth({let left=B(c.eq(v_value_62.get(),D(124.0)));if c.truth(left){B(c.eq(v_range_63.get(),D(4.0)))}else{left}}){return Ok(D(16400.0));}
store(&v_scale_64,{if c.truth(B(c.eq(v_range_63.get(),D(1.0)))){D(2.0)}else{{if c.truth(B(c.eq(v_range_63.get(),D(4.0)))){D(3.0)}else{D(1.0)}}}});
store(&v_index_65,c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BASE_CODES")?,S("indexOf"),&[v_value_62.get()])?);
return Ok({if c.truth(B(c.cmp(v_index_65.get(),D(0.0))>=0.0)){D(c.num(c.get(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BASE_DPI_LABELS")?,v_index_65.get())?)*c.num(v_scale_64.get()))}else{D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(D(c.num(D(c.num(D(c.num(v_value_62.get())*c.num(v_scale_64.get())))*c.num(D(400.0))))/c.num(D(9.0))))/c.num(D(10.0)))])?)*c.num(D(10.0)))}});
}
Ok(U)
}
// callback @ 195
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_69=caps[0];
let v_action_71=Cell::new(U);
let v_v_72=arg(args,0);store(&v_action_71,c.get(v_v_72,D(0.0))?);
Ok(B(c.eq(v_action_71.get(),c.val(v_name_69))))
}
// utechsmartVenusDecodeButtonAction @ 192
fn v_utechsmartVenusDecodeButtonAction_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_67=Cell::new(U);
store(&v_value_67,arg(args,0));
{
let v_raw_68=Cell::new(U);
let v_name_69=c.slot(U);
store(&v_raw_68,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"bytes")?,U,&[v_value_67.get(),D(4.0)])?);
c.assign(v_name_69,c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BUTTON_CODEC")?,S("decode"),&[v_raw_68.get()])?);
if c.truth(c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_BUTTON_ACTIONS")?,S("some"),&[c.func(v_callback_70,false,Some(this),&[v_name_69])])?){return Ok(c.obj(&[(S("kind"),S("action")),
(S("name"),c.val(v_name_69))]));}
if c.truth({let left={let left=B(c.eq(c.get(v_raw_68.get(),D(0.0))?,D(144.0)));if c.truth(left){B(c.eq(c.get(v_raw_68.get(),D(1.0))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq(c.get(v_raw_68.get(),D(3.0))?,D(0.0)))}else{left}}){return Ok(c.obj(&[(S("kind"),S("key")),
(S("usage"),c.get(v_raw_68.get(),D(2.0))?)]));}
if c.truth({let left=B(c.eq(c.get(v_raw_68.get(),D(0.0))?,D(143.0)));if c.truth(left){B(c.eq(c.get(v_raw_68.get(),D(3.0))?,D(0.0)))}else{left}}){return Ok(c.obj(&[(S("kind"),S("combo")),
(S("modifiers"),c.get(v_raw_68.get(),D(1.0))?),
(S("usage"),c.get(v_raw_68.get(),D(2.0))?)]));}
return Ok(c.obj(&[(S("kind"),S("raw")),
(S("bytes"),v_raw_68.get())]));
}
Ok(U)
}
// callback @ 208
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_74=caps[0];
let v_name_77=Cell::new(U);
let v_v_78=arg(args,0);store(&v_name_77,c.get(v_v_78,D(0.0))?);
Ok(B(c.eq(v_name_77.get(),c.get(c.val(v_action_74),S("name"))?)))
}
// callback @ 214
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_74=caps[0];
let v_usage_81=Cell::new(U);
let v_v_82=arg(args,0);store(&v_usage_81,c.get(v_v_82,D(1.0))?);
Ok(B(c.eq(v_usage_81.get(),c.get(c.val(v_action_74),S("usage"))?)))
}
// utechsmartVenusEncodeButtonAction @ 204
fn v_utechsmartVenusEncodeButtonAction_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_74=c.slot(U);
c.assign(v_action_74,arg(args,0));
{

'v_switch_75:{let disc=c.get(c.val(v_action_74),S("kind"))?;let start=if c.eq(disc,S("raw")){0}else if c.eq(disc,S("action")){1}else if c.eq(disc,S("key")){2}else if c.eq(disc,S("combo")){3}else {4};if start<=0 {return Ok(c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"bytes")?,U,&[c.get(c.val(v_action_74),S("bytes"))?,D(4.0)])?);}
if start<=1 {{

if c.truth(B(!c.truth(c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_BUTTON_ACTIONS")?,S("some"),&[c.func(v_callback_76,false,Some(this),&[v_action_74])])?))){return Err(c.new_(c.global("Error"),&[S("UtechSmart Venus unknown button action.")])?);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BUTTON_CODEC")?,S("encode"),&[c.get(c.val(v_action_74),S("name"))?])?])?);
}}
if start<=2 {{
let v_key_79=Cell::new(U);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[c.get(c.val(v_action_74),S("usage"))?,D(0.0),D(255.0),S("key usage")])?;
store(&v_key_79,c.method(c.load("m_redragon_keys",super::m_redragon_keys::init,"KEY_USAGES")?,S("find"),&[c.func(v_callback_80,false,Some(this),&[v_action_74])])?);
return Ok({if c.truth(v_key_79.get()){c.method(c.global("Uint8Array"),S("from"),&[c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BUTTON_CODEC")?,S("encode"),&[c.concat(&[S("Key "),c.get(v_key_79.get(),D(0.0))?,S("")])])?])?}else{c.method(c.global("Uint8Array"),S("from"),&[c.list(&[D(144.0),D(0.0),c.get(c.val(v_action_74),S("usage"))?,D(0.0)])])?}});
}}
if start<=3 {{
let v_raw_83=Cell::new(U);
let v_name_84=Cell::new(U);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[c.get(c.val(v_action_74),S("usage"))?,D(0.0),D(255.0),S("key usage")])?;
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[c.get(c.val(v_action_74),S("modifiers"))?,D(0.0),D(255.0),S("modifiers")])?;
store(&v_raw_83,c.list(&[D(143.0),c.get(c.val(v_action_74),S("modifiers"))?,c.get(c.val(v_action_74),S("usage"))?,D(0.0)]));
store(&v_name_84,c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BUTTON_CODEC")?,S("decode"),&[v_raw_83.get()])?);
return Ok(c.method(c.global("Uint8Array"),S("from"),&[{if c.truth(c.method(c.get(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BUTTON_CODEC")?,S("options"))?,S("includes"),&[v_name_84.get()])?){c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BUTTON_CODEC")?,S("encode"),&[v_name_84.get()])?}else{v_raw_83.get()}}])?);
}}
if start<=4 {return Err(c.new_(c.global("Error"),&[S("UtechSmart Venus unknown button action kind.")])?);}}
}
Ok(U)
}
// callback @ 234
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_86=caps[0];
let v_usage_92=Cell::new(U);
let v_v_93=arg(args,0);store(&v_usage_92,c.get(v_v_93,D(1.0))?);
Ok(B(c.eq(v_usage_92.get(),c.get(c.val(v_action_86),S("usage"))?)))
}
// callback @ 241
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_86=caps[0];
let v_usage_98=Cell::new(U);
let v_v_99=arg(args,0);store(&v_usage_98,c.get(v_v_99,D(1.0))?);
Ok(B(c.eq(v_usage_98.get(),c.get(c.val(v_action_86),S("usage"))?)))
}
// callback @ 244
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_86=caps[0];
let v___103=Cell::new(U);
let v_bit_104=Cell::new(U);
store(&v___103,arg(args,0));
store(&v_bit_104,arg(args,1));
Ok(D((c.int(c.get(c.val(v_action_86),S("modifiers"))?)&c.int(D((c.int(D(1.0))<<(c.int(v_bit_104.get())&31))as f64)))as f64))
}
// utechsmartVenusButtonActionName @ 230
fn v_utechsmartVenusButtonActionName_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_86=c.slot(U);
c.assign(v_action_86,arg(args,0));
{
let v_raw_87=Cell::new(U);
let v_shared_88=Cell::new(U);
store(&v_raw_87,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusEncodeButtonAction")?,U,&[c.val(v_action_86)])?);
store(&v_shared_88,c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BUTTON_CODEC")?,S("decode"),&[v_raw_87.get()])?);
if c.truth(B(c.eq(c.get(c.val(v_action_86),S("kind"))?,S("key")))){{
let v_key_89=Cell::new(U);
store(&v_key_89,'v_opt_90: {c.get({let optional=c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"KEYS")?,S("find"),&[c.func(v_callback_91,false,Some(this),&[v_action_86])])?;if optional.nil(){break 'v_opt_90 U;}optional},D(0.0))?});
return Ok({if c.truth(v_key_89.get()){c.concat(&[S("Key "),v_key_89.get(),S("")])}else{v_shared_88.get()}});
}}
if c.truth(B(c.eq(c.get(c.val(v_action_86),S("kind"))?,S("combo")))){{
let v_name_94=Cell::new(U);
let v_key_95=Cell::new(U);
store(&v_name_94,c.call(c.load("m_redragon_keys",super::m_redragon_keys::init,"keyName")?,U,&[c.get(c.val(v_action_86),S("modifiers"))?,c.get(c.val(v_action_86),S("usage"))?,c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"KEYS")?])?);
if c.truth(v_name_94.get()){return Ok({if c.truth(c.method(v_shared_88.get(),S("startsWith"),&[S("Vendor action")])?){c.concat(&[S("Keys "),v_name_94.get(),S("")])}else{v_shared_88.get()}});}
store(&v_key_95,'v_opt_96: {c.get({let optional=c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"KEYS")?,S("find"),&[c.func(v_callback_97,false,Some(this),&[v_action_86])])?;if optional.nil(){break 'v_opt_96 U;}optional},D(0.0))?});
if c.truth(v_key_95.get()){{
let v_modifiers_100=Cell::new(U);
store(&v_modifiers_100,c.list(&[S("Ctrl"),S("Shift"),S("Alt"),S("Win"),S("Right Ctrl"),S("Right Shift"),S("Right Alt"),S("Right Win")]));
return Ok(c.concat(&[S("Keys "),c.method(c.list(&{let mut v_v_101=Vec::new();v_v_101.extend(c.items(c.method(v_modifiers_100.get(),S("filter"),&[c.func(v_callback_102,false,Some(this),&[v_action_86])])?)?);v_v_101.push(v_key_95.get());v_v_101}),S("join"),&[S("+")])?,S("")]));
}}
}}
return Ok(v_shared_88.get());
}
Ok(U)
}
// readMemory @ 249
fn v_readMemory_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_memory_106=Cell::new(U);
let v_address_107=Cell::new(U);
let v_length_108=Cell::new(U);
store(&v_memory_106,arg(args,0));
store(&v_address_107,arg(args,1));
store(&v_length_108,arg(args,2));
{
let v_offset_109=Cell::new(U);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[c.get(v_memory_106.get(),S("address"))?,D(0.0),D(65535.0),S("excerpt address")])?;
if c.truth(B(c.cmp(c.add(c.get(v_memory_106.get(),S("address"))?,c.get(c.get(v_memory_106.get(),S("data"))?,S("length"))?),D(65536.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("UtechSmart Venus excerpt exceeds address space.")])?);}
store(&v_offset_109,D(c.num(v_address_107.get())-c.num(c.get(v_memory_106.get(),S("address"))?)));
if c.truth({let left=B(c.cmp(v_offset_109.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(c.add(v_offset_109.get(),v_length_108.get()),c.get(c.get(v_memory_106.get(),S("data"))?,S("length"))?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("UtechSmart Venus excerpt missing bytes at 0x"),c.method(v_address_107.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(c.method(c.get(v_memory_106.get(),S("data"))?,S("slice"),&[v_offset_109.get(),c.add(v_offset_109.get(),v_length_108.get())])?);
}
Ok(U)
}
// profileHeader @ 258
fn v_profileHeader_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_memory_111=Cell::new(U);
let v_profile_112=Cell::new(U);
store(&v_memory_111,arg(args,0));
store(&v_profile_112,arg(args,1));
{
let v_header_113=Cell::new(U);
store(&v_header_113,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[v_memory_111.get(),c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusProfileAddress")?,U,&[v_profile_112.get()])?,D(4.0)])?);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[c.get(v_header_113.get(),D(0.0))?,D(1.0),D(10.0),S("enabled stage count")])?;
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[c.get(v_header_113.get(),D(2.0))?,D(0.0),D(c.num(c.get(v_header_113.get(),D(0.0))?)-c.num(D(1.0))),S("current stage")])?;
return Ok(v_header_113.get());
}
Ok(U)
}
// buttonCount @ 264
fn v_buttonCount_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_memory_115=Cell::new(U);
let v_profile_116=Cell::new(U);
store(&v_memory_115,arg(args,0));
store(&v_profile_116,arg(args,1));
{
let v_count_117=Cell::new(U);
store(&v_count_117,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[v_memory_115.get(),D(c.num(c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusButtonAddress")?,U,&[v_profile_116.get(),D(0.0)])?)-c.num(D(2.0))),D(2.0)])?);
if c.truth(B(!c.eq(D((c.int(c.get(v_count_117.get(),D(0.0))?)|c.int(D((c.int(c.get(v_count_117.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64),D(20.0)))){return Err(c.new_(c.global("Error"),&[S("UtechSmart Venus unexpected button slot count.")])?);}
}
Ok(U)
}
// callback @ 277
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_memory_119=caps[0];
let v_index_124=caps[1];
let v___129=Cell::new(U);
let v_stage_130=Cell::new(U);
store(&v___129,arg(args,0));
store(&v_stage_130,arg(args,1));
{
let v_raw_131=Cell::new(U);
store(&v_raw_131,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[c.val(v_memory_119),c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusStageAddress")?,U,&[c.val(v_index_124),v_stage_130.get()])?,D(6.0)])?);
return Ok(c.obj(&[(S("dpi"),c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusDecodeDpi")?,U,&[c.get(v_raw_131.get(),D(1.0))?,c.get(v_raw_131.get(),D(2.0))?])?),
(S("value"),c.get(v_raw_131.get(),D(1.0))?),
(S("range"),c.get(v_raw_131.get(),D(2.0))?),
(S("raw"),v_raw_131.get()),
(S("exact"),{let left=c.method(c.list(&[D(0.0),D(1.0),D(4.0)]),S("includes"),&[c.get(v_raw_131.get(),D(2.0))?])?;if c.truth(left){{let left=c.method(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"BASE_CODES")?,S("includes"),&[c.get(v_raw_131.get(),D(1.0))?])?;if !c.truth(left){{let left=B(c.eq(c.get(v_raw_131.get(),D(1.0))?,D(124.0)));if c.truth(left){B(c.eq(c.get(v_raw_131.get(),D(2.0))?,D(4.0)))}else{left}}}else{left}}}else{left}})]));
}
Ok(U)
}
// callback @ 288
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_memory_119=caps[0];
let v_index_124=caps[1];
let v___133=Cell::new(U);
let v_slot_134=Cell::new(U);
store(&v___133,arg(args,0));
store(&v_slot_134,arg(args,1));
Ok(c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusDecodeButtonAction")?,U,&[c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[c.val(v_memory_119),c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusButtonAddress")?,U,&[c.val(v_index_124),v_slot_134.get()])?,D(4.0)])?])?)
}
// callback @ 273
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_memory_119=caps[0];
let v___123=Cell::new(U);
let v_index_124=c.slot(U);
store(&v___123,arg(args,0));
c.assign(v_index_124,arg(args,1));
{
let v_header_125=Cell::new(U);
let v_polling_126=Cell::new(U);
let v_stages_127=Cell::new(U);
store(&v_header_125,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"profileHeader")?,U,&[c.val(v_memory_119),c.val(v_index_124)])?);
store(&v_polling_126,c.get(c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[c.val(v_memory_119),c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusPollAddress")?,U,&[c.val(v_index_124)])?,D(2.0)])?,D(0.0))?);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"buttonCount")?,U,&[c.val(v_memory_119),c.val(v_index_124)])?;
store(&v_stages_127,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.get(v_header_125.get(),D(0.0))?)]),c.func(v_callback_128,false,Some(this),&[v_memory_119,v_index_124])])?);
return Ok(c.obj(&[(S("index"),c.val(v_index_124)),
(S("pollingHz"),{if c.truth(c.method(c.list(&[D(1.0),D(2.0),D(4.0),D(8.0)]),S("includes"),&[v_polling_126.get()])?){D(c.num(D(1000.0))/c.num(v_polling_126.get()))}else{Null}}),
(S("pollingCode"),v_polling_126.get()),
(S("currentStage"),c.get(v_header_125.get(),D(2.0))?),
(S("stages"),v_stages_127.get()),
(S("buttons"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(20.0))]),c.func(v_callback_132,false,Some(this),&[v_memory_119,v_index_124])])?)]));
}
Ok(U)
}
// utechsmartVenusDecodeStatus @ 270
fn v_utechsmartVenusDecodeStatus_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_memory_119=c.slot(U);
c.assign(v_memory_119,arg(args,0));
{
let v_activeProfile_120=Cell::new(U);
let v_profiles_121=Cell::new(U);
store(&v_activeProfile_120,c.get(c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[c.val(v_memory_119),c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"UTECHSMART_VENUS_ACTIVE_PROFILE_ADDRESS")?,D(1.0)])?,D(0.0))?);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[v_activeProfile_120.get(),D(0.0),D(4.0),S("active profile")])?;
store(&v_profiles_121,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(5.0))]),c.func(v_callback_122,false,Some(this),&[v_memory_119])])?);
return Ok(c.obj(&[(S("activeProfile"),v_activeProfile_120.get()),
(S("profiles"),v_profiles_121.get())]));
}
Ok(U)
}
// utechsmartVenusPlanWrite @ 304
fn v_utechsmartVenusPlanWrite_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_memory_136=Cell::new(U);
let v_change_137=Cell::new(U);
store(&v_memory_136,arg(args,0));
store(&v_change_137,arg(args,1));
{
let v_address_138=Cell::new(U);
let v_before_139=Cell::new(U);
let v_after_140=Cell::new(U);
let v_first_141=Cell::new(U);
let v_end_142=Cell::new(U);
store(&v_address_138,U);
store(&v_before_139,U);
store(&v_after_140,U);
'v_switch_143:{let disc=c.get(v_change_137.get(),S("kind"))?;let start=if c.eq(disc,S("dpi")){0}else if c.eq(disc,S("currentStage")){1}else if c.eq(disc,S("polling")){2}else if c.eq(disc,S("button")){3}else {4};if start<=0 {}
if start<=1 {{
let v_header_144=Cell::new(U);
store(&v_header_144,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"profileHeader")?,U,&[v_memory_136.get(),c.get(v_change_137.get(),S("profile"))?])?);
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"integer")?,U,&[c.get(v_change_137.get(),S("stage"))?,D(0.0),D(c.num(c.get(v_header_144.get(),D(0.0))?)-c.num(D(1.0))),S("enabled stage")])?;
if c.truth(B(c.eq(c.get(v_change_137.get(),S("kind"))?,S("currentStage")))){{

let _={store(&v_address_138,c.add(c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusProfileAddress")?,U,&[c.get(v_change_137.get(),S("profile"))?])?,D(2.0)))};
let _={store(&v_before_139,c.method(v_header_144.get(),S("slice"),&[D(2.0),D(3.0)])?)};
let _={store(&v_after_140,c.method(c.global("Uint8Array"),S("of"),&[c.get(v_change_137.get(),S("stage"))?])?)};
}}else{{
let v_encoded_145=Cell::new(U);
let _={store(&v_address_138,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusStageAddress")?,U,&[c.get(v_change_137.get(),S("profile"))?,c.get(v_change_137.get(),S("stage"))?])?)};
let _={store(&v_before_139,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[v_memory_136.get(),v_address_138.get(),D(6.0)])?)};
let _={store(&v_after_140,c.method(v_before_139.get(),S("slice"),&[])?)};
store(&v_encoded_145,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusEncodeDpi")?,U,&[c.get(v_change_137.get(),S("dpi"))?])?);
let _={let obj=v_after_140.get();let key=D(1.0);c.set(obj,key,c.get(v_encoded_145.get(),S("value"))?)?};
let _={let obj=v_after_140.get();let key=D(2.0);c.set(obj,key,c.get(v_encoded_145.get(),S("range"))?)?};
}}
break 'v_switch_143;
}}
if start<=2 {{

let _={store(&v_address_138,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusPollAddress")?,U,&[c.get(v_change_137.get(),S("profile"))?])?)};
let _={store(&v_before_139,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[v_memory_136.get(),v_address_138.get(),D(2.0)])?)};
let _={store(&v_after_140,c.method(v_before_139.get(),S("slice"),&[])?)};
let _={let obj=v_after_140.get();let key=D(0.0);c.set(obj,key,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"pollingCode")?,U,&[c.get(v_change_137.get(),S("hz"))?])?)?};
break 'v_switch_143;
}}
if start<=3 {{

let _={store(&v_address_138,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusButtonAddress")?,U,&[c.get(v_change_137.get(),S("profile"))?,c.get(v_change_137.get(),S("slot"))?])?)};
let _=c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"buttonCount")?,U,&[v_memory_136.get(),c.get(v_change_137.get(),S("profile"))?])?;
let _={store(&v_before_139,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"readMemory")?,U,&[v_memory_136.get(),v_address_138.get(),D(4.0)])?)};
let _={store(&v_after_140,c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusEncodeButtonAction")?,U,&[c.get(v_change_137.get(),S("action"))?])?)};
break 'v_switch_143;
}}
if start<=4 {return Err(c.new_(c.global("Error"),&[S("UtechSmart Venus unsupported change.")])?);}}
store(&v_first_141,D(0.0));
{'v_loop_146: while c.truth({let left=B(c.cmp(v_first_141.get(),c.get(v_before_139.get(),S("length"))?)<0.0);if c.truth(left){B(c.eq(c.get(v_before_139.get(),v_first_141.get())?,c.get(v_after_140.get(),v_first_141.get())?))}else{left}}){c.step()?;'v_loop_146_next: {let _={let old=v_first_141.get();let new=c.add(old,D(1.0));store(&v_first_141,new);old};}}}
if c.truth(B(c.eq(v_first_141.get(),c.get(v_before_139.get(),S("length"))?))){return Ok(c.list(&[]));}
if c.truth(B(c.eq(c.get(v_change_137.get(),S("kind"))?,S("polling")))){return Ok(c.list(&[c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusEncodeWrite")?,U,&[v_address_138.get(),v_after_140.get()])?]));}
store(&v_end_142,c.get(v_before_139.get(),S("length"))?);
{'v_loop_147: while c.truth(B(c.eq(c.get(v_before_139.get(),D(c.num(v_end_142.get())-c.num(D(1.0))))?,c.get(v_after_140.get(),D(c.num(v_end_142.get())-c.num(D(1.0))))?))){c.step()?;'v_loop_147_next: {let _={let old=v_end_142.get();let new=D(c.num(old)-c.num(D(1.0)));store(&v_end_142,new);old};}}}
return Ok(c.list(&[c.call(c.load("m_utechsmart_venus",super::m_utechsmart_venus::init,"utechsmartVenusEncodeWrite")?,U,&[c.add(v_address_138.get(),v_first_141.get()),c.method(v_after_140.get(),S("slice"),&[v_first_141.get(),v_end_142.get()])?])?]));
}
Ok(U)
}
// callback @ 150
fn v_callback_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_149=Cell::new(U);
store(&v_dpi_149,arg(args,0));
Ok(B(c.cmp(v_dpi_149.get(),D(6200.0))<=0.0))
}
// callback @ 151
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_151=Cell::new(U);
store(&v_dpi_151,arg(args,0));
Ok(c.get(c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724EncodeDpi")?,U,&[v_dpi_151.get()])?,S("value"))?)
}
// callback @ 155
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___154=Cell::new(U);
let v_i_155=Cell::new(U);
store(&v___154,arg(args,0));
store(&v_i_155,arg(args,1));
Ok(c.add(D(12600.0),D(c.num(v_i_155.get())*c.num(D(300.0)))))
}
