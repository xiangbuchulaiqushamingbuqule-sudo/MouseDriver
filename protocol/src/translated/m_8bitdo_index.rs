// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// 8bitdo/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_8bitdo_index","eightBitDoEncodeMouseRead",c.func(v_eightBitDoEncodeMouseRead_1,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoEncodeMouseVersionRead",c.func(v_eightBitDoEncodeMouseVersionRead_10,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoEncodeReceiverRead",c.func(v_eightBitDoEncodeReceiverRead_12,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoDecodeReply",c.func(v_eightBitDoDecodeReply_20,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoIsForwarded",c.func(v_eightBitDoIsForwarded_24,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoParseLink",c.func(v_eightBitDoParseLink_27,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoParseActiveDpi",c.func(v_eightBitDoParseActiveDpi_29,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoParseDpiTable",c.func(v_eightBitDoParseDpiTable_34,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoEnabledStages",c.func(v_eightBitDoEnabledStages_41,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoParsePolling",c.func(v_eightBitDoParsePolling_46,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoParseLiftOff",c.func(v_eightBitDoParseLiftOff_58,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoParseFirmwareVersion",c.func(v_eightBitDoParseFirmwareVersion_61,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoParseEdition",c.func(v_eightBitDoParseEdition_65,false,None,&[]));
c.define("m_8bitdo_index","encodeMouseWrite",c.func(v_encodeMouseWrite_67,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoIsValidDpi",c.func(v_eightBitDoIsValidDpi_75,false,None,&[]));
c.define("m_8bitdo_index","assertSlot",c.func(v_assertSlot_77,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoEncodeLiftOffWrite",c.func(v_eightBitDoEncodeLiftOffWrite_79,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoEncodeActiveDpiWrite",c.func(v_eightBitDoEncodeActiveDpiWrite_81,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoEncodeDpiTableWrite",c.func(v_eightBitDoEncodeDpiTableWrite_85,false,None,&[]));
c.define("m_8bitdo_index","eightBitDoEncodePollingWrite",c.func(v_eightBitDoEncodePollingWrite_92,false,None,&[]));
c.define("m_8bitdo_index","EIGHTBITDO_VENDOR_ID",D(11720.0));
c.define("m_8bitdo_index","EIGHTBITDO_R8_RECEIVER_PRODUCT_ID",D(20998.0));
c.define("m_8bitdo_index","EIGHTBITDO_R8_BLUETOOTH_PRODUCT_ID",D(20997.0));
c.define("m_8bitdo_index","EIGHTBITDO_PRODUCT_NAMES",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_RECEIVER_PRODUCT_ID")?,S("8BitDo Retro R8 Mouse")])])])?);
c.define("m_8bitdo_index","EIGHTBITDO_PRODUCT_IDS",c.list(&{let mut v_v_96=Vec::new();v_v_96.extend(c.items(c.method(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_PRODUCT_NAMES")?,S("keys"),&[])?)?);v_v_96}));
c.define("m_8bitdo_index","EIGHTBITDO_USAGE_PAGE",D(65280.0));
c.define("m_8bitdo_index","EIGHTBITDO_USAGE",D(1.0));
c.define("m_8bitdo_index","EIGHTBITDO_REPORT_ID",D(0.0));
c.define("m_8bitdo_index","EIGHTBITDO_REPORT_SIZE",D(64.0));
c.define("m_8bitdo_index","MOUSE_PREFIX",c.list(&[D(1.0),D(6.0)]));
c.define("m_8bitdo_index","RECEIVER_PREFIX",D(6.0));
c.define("m_8bitdo_index","RECEIVER_REPLY_PREFIX",D(38.0));
c.define("m_8bitdo_index","OP_READ",D(1.0));
c.define("m_8bitdo_index","OP_WRITE",D(4.0));
c.define("m_8bitdo_index","FORWARDED",D(33.0));
c.define("m_8bitdo_index","EIGHTBITDO_CMD",c.obj(&[(S("pollingRate"),D(13.0)),
(S("activeDpi"),D(18.0)),
(S("wheelDirection"),D(35.0)),
(S("wheelSpeed"),D(36.0)),
(S("edition"),D(37.0)),
(S("liftOff"),D(38.0)),
(S("leftHanded"),D(39.0)),
(S("dpiTable"),D(40.0))]));
c.define("m_8bitdo_index","EIGHTBITDO_RECEIVER_QUERY",c.obj(&[(S("link"),c.list(&[D(3.0),D(10.0)])),
(S("version"),c.list(&[D(2.0),D(3.0)]))]));
c.define("m_8bitdo_index","READABLE_COMMANDS",c.new_(c.global("Set"),&[c.method(c.global("Object"),S("values"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?])?])?);
c.define("m_8bitdo_index","u16",c.func(v_callback_97,false,Some(this),&[]));
c.define("m_8bitdo_index","EIGHTBITDO_R8_EDITIONS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(0.0),S("Xbox Edition")]),c.list(&[D(1.0),S("N Edition")]),c.list(&[D(3.0),S("C64 Edition")]),c.list(&[D(7.0),S("Forest Edition")]),c.list(&[D(8.0),S("GoW Edition")])])])?);
c.define("m_8bitdo_index","EIGHTBITDO_R8_DPI",c.obj(&[(S("min"),D(50.0)),
(S("max"),D(26000.0)),
(S("step"),D(50.0))]));
c.define("m_8bitdo_index","EIGHTBITDO_DPI_STAGE_COUNT",D(6.0));
c.define("m_8bitdo_index","WRITABLE_COMMANDS",c.new_(c.global("Set"),&[c.list(&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("liftOff"))?,c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("activeDpi"))?,c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("dpiTable"))?,c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("pollingRate"))?])])?);
c.define("m_8bitdo_index","le16",c.func(v_callback_100,false,Some(this),&[]));
Ok(U)
}
// callback @ 85
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_5=caps[0];
let v_value_8=Cell::new(U);
let v_i_9=Cell::new(U);
store(&v_value_8,arg(args,0));
store(&v_i_9,arg(args,1));
{

let _={let obj=c.val(v_report_5);let key=c.add(D(4.0),v_i_9.get());c.set(obj,key,D((c.int(v_value_8.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// eightBitDoEncodeMouseRead @ 78
fn v_eightBitDoEncodeMouseRead_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_2=Cell::new(U);
let v_args_3=Cell::new(U);
store(&v_command_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_args_3,if v_v_4.undef(){c.list(&[])}else{v_v_4});
{
let v_report_5=c.slot(U);
if c.truth(B(!c.truth(c.method(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"READABLE_COMMANDS")?,S("has"),&[v_command_2.get()])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("0x"),c.method(v_command_2.get(),S("toString"),&[D(16.0)])?,S(" is not a known 8BitDo read.")])])?);}
if c.truth(B(c.cmp(c.get(v_args_3.get(),S("length"))?,D(c.num(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_REPORT_SIZE")?)-c.num(D(4.0))))>0.0)){return Err(c.new_(c.global("RangeError"),&[S("8BitDo reads carry at most 60 argument bytes.")])?);}
c.assign(v_report_5,c.new_(c.global("Uint8Array"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_REPORT_SIZE")?])?);
let _=c.method(c.val(v_report_5),S("set"),&[c.list(&{let mut v_v_6=Vec::new();v_v_6.extend(c.items(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"MOUSE_PREFIX")?)?);v_v_6.push(v_command_2.get());v_v_6.push(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"OP_READ")?);v_v_6})])?;
let _=c.method(v_args_3.get(),S("forEach"),&[c.func(v_callback_7,false,Some(this),&[v_report_5])])?;
return Ok(c.val(v_report_5));
}
Ok(U)
}
// eightBitDoEncodeMouseVersionRead @ 92
fn v_eightBitDoEncodeMouseVersionRead_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_report_11=Cell::new(U);
store(&v_report_11,c.new_(c.global("Uint8Array"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_REPORT_SIZE")?])?);
let _=c.method(v_report_11.get(),S("set"),&[c.list(&[D(1.0),D(4.0),D(4.0),c.load("m_8bitdo_index",super::m_8bitdo_index::init,"OP_READ")?])])?;
return Ok(v_report_11.get());
}
Ok(U)
}
// callback @ 100
fn v_callback_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_query_13=caps[0];
let v_c_17=Cell::new(U);
let v_k_18=Cell::new(U);
let v_v_19=arg(args,0);store(&v_c_17,c.get(v_v_19,D(0.0))?);store(&v_k_18,c.get(v_v_19,D(1.0))?);
Ok({let left=B(c.eq(v_c_17.get(),c.get(c.val(v_query_13),D(0.0))?));if c.truth(left){B(c.eq(v_k_18.get(),c.get(c.val(v_query_13),D(1.0))?))}else{left}})
}
// eightBitDoEncodeReceiverRead @ 98
fn v_eightBitDoEncodeReceiverRead_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_query_13=c.slot(U);
c.assign(v_query_13,arg(args,0));
{
let v_known_14=Cell::new(U);
let v_report_15=Cell::new(U);
store(&v_known_14,c.method(c.method(c.global("Object"),S("values"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_RECEIVER_QUERY")?])?,S("some"),&[c.func(v_callback_16,false,Some(this),&[v_query_13])])?);
if c.truth({let left=B(!c.eq(c.get(c.val(v_query_13),S("length"))?,D(2.0)));if !c.truth(left){B(!c.truth(v_known_14.get()))}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),c.method(c.val(v_query_13),S("join"),&[S(",")])?,S(" is not a known 8BitDo receiver read.")])])?);}
store(&v_report_15,c.new_(c.global("Uint8Array"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_REPORT_SIZE")?])?);
let _=c.method(v_report_15.get(),S("set"),&[c.list(&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"RECEIVER_PREFIX")?,c.get(c.val(v_query_13),D(0.0))?,c.get(c.val(v_query_13),D(1.0))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"OP_READ")?])])?;
return Ok(v_report_15.get());
}
Ok(U)
}
// eightBitDoDecodeReply @ 111
fn v_eightBitDoDecodeReply_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_21=Cell::new(U);
let v_request_22=Cell::new(U);
store(&v_reply_21,arg(args,0));
store(&v_request_22,arg(args,1));
{
let v_expected_23=Cell::new(U);
if c.truth({let left=B(c.cmp(c.get(v_reply_21.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(c.cmp(c.get(v_request_22.get(),S("length"))?,D(4.0))<0.0)}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(c.get(v_reply_21.get(),D(0.0))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"FORWARDED")?))){return Ok(Null);}
store(&v_expected_23,{if c.truth(B(c.eq(c.get(v_request_22.get(),D(0.0))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"RECEIVER_PREFIX")?))){c.load("m_8bitdo_index",super::m_8bitdo_index::init,"RECEIVER_REPLY_PREFIX")?}else{c.get(v_request_22.get(),D(0.0))?}});
if c.truth({let left={let left=B(!c.eq(c.get(v_reply_21.get(),D(0.0))?,v_expected_23.get()));if !c.truth(left){B(!c.eq(c.get(v_reply_21.get(),D(1.0))?,c.get(v_request_22.get(),D(1.0))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_reply_21.get(),D(2.0))?,c.get(v_request_22.get(),D(2.0))?))}else{left}}){return Ok(Null);}
if c.truth(B(c.eq(D((c.int({let left=c.get(v_reply_21.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})&c.int(c.get(v_request_22.get(),D(3.0))?))as f64),D(0.0)))){return Ok(Null);}
return Ok(c.method(v_reply_21.get(),S("subarray"),&[D(4.0)])?);
}
Ok(U)
}
// eightBitDoIsForwarded @ 129
fn v_eightBitDoIsForwarded_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_25=Cell::new(U);
let v_request_26=Cell::new(U);
store(&v_reply_25,arg(args,0));
store(&v_request_26,arg(args,1));
{

return Ok({let left={let left=B(c.eq(c.get(v_reply_25.get(),D(0.0))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"FORWARDED")?));if c.truth(left){B(c.eq(c.get(v_reply_25.get(),D(1.0))?,c.get(v_request_26.get(),D(1.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_25.get(),D(2.0))?,c.get(v_request_26.get(),D(2.0))?))}else{left}});
}
Ok(U)
}
// eightBitDoParseLink @ 132
fn v_eightBitDoParseLink_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_28=Cell::new(U);
store(&v_payload_28,arg(args,0));
{

return Ok(B(c.eq(c.get(v_payload_28.get(),D(0.0))?,D(1.0))));
}
Ok(U)
}
// eightBitDoParseActiveDpi @ 137
fn v_eightBitDoParseActiveDpi_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_30=Cell::new(U);
store(&v_payload_30,arg(args,0));
{
let v_stageCount_31=Cell::new(U);
let v_activeStage_32=Cell::new(U);
let v_dpi_33=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_30.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_stageCount_31,c.get(v_payload_30.get(),D(0.0))?);
store(&v_activeStage_32,c.get(v_payload_30.get(),D(1.0))?);
store(&v_dpi_33,c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"u16")?,U,&[v_payload_30.get(),D(2.0)])?);
if c.truth({let left={let left=B(c.eq(v_stageCount_31.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_activeStage_32.get(),v_stageCount_31.get())>=0.0)}else{left}};if !c.truth(left){B(c.eq(v_dpi_33.get(),D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("stageCount"),v_stageCount_31.get()),
(S("activeStage"),v_activeStage_32.get()),
(S("dpi"),v_dpi_33.get())]));
}
Ok(U)
}
// callback @ 154
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_35=caps[0];
let v___39=Cell::new(U);
let v_i_40=Cell::new(U);
store(&v___39,arg(args,0));
store(&v_i_40,arg(args,1));
Ok(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"u16")?,U,&[c.val(v_payload_35),c.add(D(2.0),D(c.num(v_i_40.get())*c.num(D(2.0))))])?)
}
// eightBitDoParseDpiTable @ 148
fn v_eightBitDoParseDpiTable_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_35=c.slot(U);
c.assign(v_payload_35,arg(args,0));
{
let v_axis_36=Cell::new(U);
let v_stages_37=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_35),S("length"))?,D(14.0))<0.0)){return Ok(Null);}
store(&v_axis_36,c.get(c.val(v_payload_35),D(0.0))?);
if c.truth({let left=B(!c.eq(v_axis_36.get(),D(0.0)));if c.truth(left){B(!c.eq(v_axis_36.get(),D(1.0)))}else{left}}){return Ok(Null);}
store(&v_stages_37,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(6.0))]),c.func(v_callback_38,false,Some(this),&[v_payload_35])])?);
return Ok(c.obj(&[(S("axis"),v_axis_36.get()),
(S("enabledMask"),c.get(c.val(v_payload_35),D(1.0))?),
(S("stages"),v_stages_37.get())]));
}
Ok(U)
}
// callback @ 159
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_42=caps[0];
let v_dpi_44=Cell::new(U);
let v_i_45=Cell::new(U);
store(&v_dpi_44,arg(args,0));
store(&v_i_45,arg(args,1));
Ok({let left=B(c.cmp(v_dpi_44.get(),D(0.0))>0.0);if c.truth(left){B(!c.eq(D((c.int(c.get(c.val(v_table_42),S("enabledMask"))?)&c.int(D((c.int(D(1.0))<<(c.int(v_i_45.get())&31))as f64)))as f64),D(0.0)))}else{left}})
}
// eightBitDoEnabledStages @ 158
fn v_eightBitDoEnabledStages_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_42=c.slot(U);
c.assign(v_table_42,arg(args,0));
{

return Ok(c.method(c.get(c.val(v_table_42),S("stages"))?,S("filter"),&[c.func(v_callback_43,false,Some(this),&[v_table_42])])?);
}
Ok(U)
}
// callback @ 167
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_47=caps[0];
let v___54=Cell::new(U);
let v_i_55=Cell::new(U);
store(&v___54,arg(args,0));
store(&v_i_55,arg(args,1));
Ok(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"u16")?,U,&[c.val(v_payload_47),c.add(D(4.0),D(c.num(v_i_55.get())*c.num(D(2.0))))])?)
}
// callback @ 168
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_57=Cell::new(U);
store(&v_hz_57,arg(args,0));
Ok(B(c.cmp(v_hz_57.get(),D(0.0))>0.0))
}
// eightBitDoParsePolling @ 162
fn v_eightBitDoParsePolling_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_47=c.slot(U);
c.assign(v_payload_47,arg(args,0));
{
let v_count_48=Cell::new(U);
let v_activeIndex_49=Cell::new(U);
let v_slots_50=Cell::new(U);
let v_rates_51=Cell::new(U);
let v_rateHz_52=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_47),S("length"))?,D(6.0))<0.0)){return Ok(Null);}
store(&v_count_48,c.get(c.val(v_payload_47),D(0.0))?);
store(&v_activeIndex_49,c.get(c.val(v_payload_47),D(1.0))?);
store(&v_slots_50,c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(6.0))]),c.func(v_callback_53,false,Some(this),&[v_payload_47])])?);
store(&v_rates_51,c.method(c.method(v_slots_50.get(),S("slice"),&[D(0.0),v_count_48.get()])?,S("filter"),&[c.func(v_callback_56,false,Some(this),&[])])?);
store(&v_rateHz_52,c.get(v_rates_51.get(),v_activeIndex_49.get())?);
if c.truth(B(c.eq(v_rateHz_52.get(),U))){return Ok(Null);}
return Ok(c.obj(&[(S("rates"),v_rates_51.get()),
(S("slots"),v_slots_50.get()),
(S("count"),v_count_48.get()),
(S("activeIndex"),v_activeIndex_49.get()),
(S("rateHz"),v_rateHz_52.get())]));
}
Ok(U)
}
// eightBitDoParseLiftOff @ 175
fn v_eightBitDoParseLiftOff_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_59=Cell::new(U);
store(&v_payload_59,arg(args,0));
{
let v_value_60=Cell::new(U);
store(&v_value_60,c.get(v_payload_59.get(),D(0.0))?);
return Ok({if c.truth({let left=B(c.eq(v_value_60.get(),D(1.0)));if !c.truth(left){B(c.eq(v_value_60.get(),D(2.0)))}else{left}}){v_value_60.get()}else{Null}});
}
Ok(U)
}
// eightBitDoParseFirmwareVersion @ 193
fn v_eightBitDoParseFirmwareVersion_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_62=Cell::new(U);
store(&v_payload_62,arg(args,0));
{
let v_major_63=Cell::new(U);
let v_minor_64=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_62.get(),S("length"))?,D(15.0))<0.0)){return Ok(Null);}
store(&v_major_63,c.get(v_payload_62.get(),D(8.0))?);
store(&v_minor_64,c.get(v_payload_62.get(),D(14.0))?);
if c.truth({let left=B(c.eq(v_major_63.get(),D(0.0)));if c.truth(left){B(c.eq(v_minor_64.get(),D(0.0)))}else{left}}){return Ok(Null);}
return Ok(c.concat(&[S(""),v_major_63.get(),S("."),c.method(c.call(c.global("String"),U,&[v_minor_64.get()])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// eightBitDoParseEdition @ 203
fn v_eightBitDoParseEdition_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_66=Cell::new(U);
store(&v_payload_66,arg(args,0));
{

return Ok({let left=c.method(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_EDITIONS")?,S("get"),&[{let left=c.get(v_payload_66.get(),D(3.0))?;if left.nil(){D(-c.num(D(1.0)))}else{left}}])?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// callback @ 221
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_70=caps[0];
let v_value_73=Cell::new(U);
let v_i_74=Cell::new(U);
store(&v_value_73,arg(args,0));
store(&v_i_74,arg(args,1));
{

let _={let obj=c.val(v_report_70);let key=c.add(D(4.0),v_i_74.get());c.set(obj,key,D((c.int(v_value_73.get())&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// encodeMouseWrite @ 216
fn v_encodeMouseWrite_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_68=Cell::new(U);
let v_payload_69=Cell::new(U);
store(&v_command_68,arg(args,0));
store(&v_payload_69,arg(args,1));
{
let v_report_70=c.slot(U);
if c.truth(B(!c.truth(c.method(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"WRITABLE_COMMANDS")?,S("has"),&[v_command_68.get()])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("0x"),c.method(v_command_68.get(),S("toString"),&[D(16.0)])?,S(" is not a known 8BitDo write.")])])?);}
c.assign(v_report_70,c.new_(c.global("Uint8Array"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_REPORT_SIZE")?])?);
let _=c.method(c.val(v_report_70),S("set"),&[c.list(&{let mut v_v_71=Vec::new();v_v_71.extend(c.items(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"MOUSE_PREFIX")?)?);v_v_71.push(v_command_68.get());v_v_71.push(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"OP_WRITE")?);v_v_71})])?;
let _=c.method(v_payload_69.get(),S("forEach"),&[c.func(v_callback_72,false,Some(this),&[v_report_70])])?;
return Ok(c.val(v_report_70));
}
Ok(U)
}
// eightBitDoIsValidDpi @ 225
fn v_eightBitDoIsValidDpi_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_76=Cell::new(U);
store(&v_dpi_76,arg(args,0));
{

return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_76.get()])?;if c.truth(left){B(c.cmp(v_dpi_76.get(),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("min"))?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_76.get(),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("max"))?)<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(v_dpi_76.get())%c.num(c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("step"))?)),D(0.0)))}else{left}});
}
Ok(U)
}
// assertSlot @ 229
fn v_assertSlot_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_78=Cell::new(U);
store(&v_slot_78,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_78.get()])?));if !c.truth(left){B(c.cmp(v_slot_78.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_78.get(),c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage slot must be 0-"),D(c.num(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_DPI_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
}
Ok(U)
}
// eightBitDoEncodeLiftOffWrite @ 235
fn v_eightBitDoEncodeLiftOffWrite_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_80=Cell::new(U);
store(&v_level_80,arg(args,0));
{

if c.truth({let left=B(!c.eq(v_level_80.get(),D(1.0)));if c.truth(left){B(!c.eq(v_level_80.get(),D(2.0)))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("8BitDo lift-off level must be 1 or 2.")])?);}
return Ok(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"encodeMouseWrite")?,U,&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("liftOff"))?,c.list(&[v_level_80.get()])])?);
}
Ok(U)
}
// eightBitDoEncodeActiveDpiWrite @ 245
fn v_eightBitDoEncodeActiveDpiWrite_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_82=Cell::new(U);
let v_dpi_83=Cell::new(U);
store(&v_slot_82,arg(args,0));
store(&v_dpi_83,arg(args,1));
{

let _=c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"assertSlot")?,U,&[v_slot_82.get()])?;
if c.truth(B(!c.truth(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoIsValidDpi")?,U,&[v_dpi_83.get()])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),v_dpi_83.get(),S(" DPI is outside 50-26000 in steps of 50.")])])?);}
return Ok(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"encodeMouseWrite")?,U,&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("activeDpi"))?,c.list(&{let mut v_v_84=Vec::new();v_v_84.push(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_DPI_STAGE_COUNT")?);v_v_84.push(v_slot_82.get());v_v_84.extend(c.items(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"le16")?,U,&[v_dpi_83.get()])?)?);v_v_84})])?);
}
Ok(U)
}
// callback @ 255
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_86=caps[0];
let v_dpi_88=Cell::new(U);
let v_i_89=Cell::new(U);
store(&v_dpi_88,arg(args,0));
store(&v_i_89,arg(args,1));
{
let v_enabled_90=Cell::new(U);
store(&v_enabled_90,B(!c.eq(D((c.int(c.get(c.val(v_table_86),S("enabledMask"))?)&c.int(D((c.int(D(1.0))<<(c.int(v_i_89.get())&31))as f64)))as f64),D(0.0))));
if c.truth(B(!c.truth({let left=c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoIsValidDpi")?,U,&[v_dpi_88.get()])?;if !c.truth(left){{let left=B(!c.truth(v_enabled_90.get()));if c.truth(left){B(c.eq(v_dpi_88.get(),D(0.0)))}else{left}}}else{left}}))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),v_dpi_88.get(),S(" DPI is outside 50-26000 in steps of 50.")])])?);
}}
}
Ok(U)
}
// eightBitDoEncodeDpiTableWrite @ 252
fn v_eightBitDoEncodeDpiTableWrite_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_86=c.slot(U);
c.assign(v_table_86,arg(args,0));
{

if c.truth(B(!c.eq(c.get(c.get(c.val(v_table_86),S("stages"))?,S("length"))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_DPI_STAGE_COUNT")?))){return Err(c.new_(c.global("RangeError"),&[S("8BitDo DPI tables have six stages.")])?);}
let _=c.method(c.get(c.val(v_table_86),S("stages"))?,S("forEach"),&[c.func(v_callback_87,false,Some(this),&[v_table_86])])?;
return Ok(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"encodeMouseWrite")?,U,&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("dpiTable"))?,c.list(&{let mut v_v_91=Vec::new();v_v_91.push(c.get(c.val(v_table_86),S("axis"))?);v_v_91.push(D((c.int(c.get(c.val(v_table_86),S("enabledMask"))?)&c.int(D(63.0)))as f64));v_v_91.extend(c.items(c.method(c.get(c.val(v_table_86),S("stages"))?,S("flatMap"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"le16")?])?)?);v_v_91})])?);
}
Ok(U)
}
// eightBitDoEncodePollingWrite @ 271
fn v_eightBitDoEncodePollingWrite_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_polling_93=Cell::new(U);
let v_activeIndex_94=Cell::new(U);
store(&v_polling_93,arg(args,0));
store(&v_activeIndex_94,arg(args,1));
{

if c.truth(B(!c.eq(c.get(c.get(v_polling_93.get(),S("slots"))?,S("length"))?,D(6.0)))){return Err(c.new_(c.global("RangeError"),&[S("8BitDo polling carries six rate slots.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_activeIndex_94.get()])?));if !c.truth(left){B(c.cmp(v_activeIndex_94.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_activeIndex_94.get(),c.get(c.get(v_polling_93.get(),S("rates"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("Polling rate index is out of range.")])?);
}}
return Ok(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"encodeMouseWrite")?,U,&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("pollingRate"))?,c.list(&{let mut v_v_95=Vec::new();v_v_95.push(c.get(v_polling_93.get(),S("count"))?);v_v_95.push(v_activeIndex_94.get());v_v_95.push(D(0.0));v_v_95.push(D(0.0));v_v_95.push(D(0.0));v_v_95.push(D(0.0));v_v_95.extend(c.items(c.method(c.get(v_polling_93.get(),S("slots"))?,S("flatMap"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"le16")?])?)?);v_v_95})])?);
}
Ok(U)
}
// callback @ 135
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_98=Cell::new(U);
let v_offset_99=Cell::new(U);
store(&v_bytes_98,arg(args,0));
store(&v_offset_99,arg(args,1));
Ok(D((c.int({let left=c.get(v_bytes_98.get(),v_offset_99.get())?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_bytes_98.get(),c.add(v_offset_99.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64))
}
// callback @ 224
fn v_callback_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_101=Cell::new(U);
store(&v_value_101,arg(args,0));
Ok(c.list(&[D((c.int(v_value_101.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_101.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)]))
}
