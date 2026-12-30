// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// hitscan/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_hitscan_index","integer",c.func(v_integer_1,false,None,&[]));
c.define("m_hitscan_index","checkedBytes",c.func(v_checkedBytes_6,false,None,&[]));
c.define("m_hitscan_index","range",c.func(v_range_10,false,None,&[]));
c.define("m_hitscan_index","hitscanChecksum",c.func(v_hitscanChecksum_13,false,None,&[]));
c.define("m_hitscan_index","hitscanChecksumIsValid",c.func(v_hitscanChecksumIsValid_18,false,None,&[]));
c.define("m_hitscan_index","finalize",c.func(v_finalize_23,false,None,&[]));
c.define("m_hitscan_index","hitscanBuildCommand",c.func(v_hitscanBuildCommand_26,false,None,&[]));
c.define("m_hitscan_index","hitscanBuildReadPayload",c.func(v_hitscanBuildReadPayload_33,false,None,&[]));
c.define("m_hitscan_index","hitscanBuildWritePayload",c.func(v_hitscanBuildWritePayload_37,false,None,&[]));
c.define("m_hitscan_index","hitscanBuildReadChunks",c.func(v_hitscanBuildReadChunks_41,false,None,&[]));
c.define("m_hitscan_index","hitscanBuildWriteChunks",c.func(v_hitscanBuildWriteChunks_47,false,None,&[]));
c.define("m_hitscan_index","hitscanMatchesResponse",c.func(v_hitscanMatchesResponse_54,false,None,&[]));
c.define("m_hitscan_index","hitscanParseReadResponse",c.func(v_hitscanParseReadResponse_60,false,None,&[]));
c.define("m_hitscan_index","hitscanEncodeRecord",c.func(v_hitscanEncodeRecord_64,false,None,&[]));
c.define("m_hitscan_index","hitscanDecodeRecord",c.func(v_hitscanDecodeRecord_68,false,None,&[]));
c.define("m_hitscan_index","hitscanEncodeScalar",c.func(v_hitscanEncodeScalar_72,false,None,&[]));
c.define("m_hitscan_index","hitscanDecodeScalar",c.func(v_hitscanDecodeScalar_74,false,None,&[]));
c.define("m_hitscan_index","hitscanEncodeTriplet",c.func(v_hitscanEncodeTriplet_77,false,None,&[]));
c.define("m_hitscan_index","hitscanDecodeTriplet",c.func(v_hitscanDecodeTriplet_79,false,None,&[]));
c.define("m_hitscan_index","packedEvent",c.func(v_packedEvent_81,false,None,&[]));
c.define("m_hitscan_index","unpackedEvent",c.func(v_unpackedEvent_83,false,None,&[]));
c.define("m_hitscan_index","hitscanEncodeShortcut",c.func(v_hitscanEncodeShortcut_87,false,None,&[]));
c.define("m_hitscan_index","hitscanDecodeShortcut",c.func(v_hitscanDecodeShortcut_90,false,None,&[]));
c.define("m_hitscan_index","hitscanEncodeMacro",c.func(v_hitscanEncodeMacro_98,false,None,&[]));
c.define("m_hitscan_index","hitscanDecodeMacro",c.func(v_hitscanDecodeMacro_105,false,None,&[]));
c.define("m_hitscan_index","hitscanDecodeBattery",c.func(v_hitscanDecodeBattery_116,false,None,&[]));
c.define("m_hitscan_index","hitscanDecodeVersion",c.func(v_hitscanDecodeVersion_120,false,None,&[]));
c.define("m_hitscan_index","hitscanFormatVersion",c.func(v_hitscanFormatVersion_124,false,None,&[]));
c.define("m_hitscan_index","HITSCAN_REPORT_ID",D(8.0));
c.define("m_hitscan_index","HITSCAN_PAYLOAD_LENGTH",D(16.0));
c.define("m_hitscan_index","HITSCAN_MAX_CHUNK",D(10.0));
c.define("m_hitscan_index","HITSCAN_CONFIG_LENGTH",D(192.0));
c.define("m_hitscan_index","HITSCAN_FLASH_LENGTH",D(6912.0));
c.define("m_hitscan_index","HITSCAN_NOTIFICATION",D(10.0));
c.define("m_hitscan_index","HITSCAN_VENDOR_ID",D(14192.0));
c.define("m_hitscan_index","HITSCAN_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(256.0),c.obj(&[(S("transport"),S("wired")),
(S("verified"),B(true))])]),c.list(&[D(512.0),c.obj(&[(S("transport"),S("receiver")),
(S("verified"),B(true))])]),c.list(&[D(768.0),c.obj(&[(S("transport"),S("8k-receiver")),
(S("verified"),B(false))])])])])?);
c.define("m_hitscan_index","HITSCAN_MODELS",c.new_(c.global("Map"),&[c.method(c.list(&[D(1.0),D(2.0)]),S("map"),&[c.func(v_callback_126,false,Some(this),&[])])?])?);
c.define("m_hitscan_index","HITSCAN_COMMAND",c.literal("{\"deviceInfo\":1,\"driverStatus\":2,\"online\":3,\"battery\":4,\"pair\":5,\"pairStatus\":6,\"write\":7,\"read\":8,\"reset\":9,\"setVidPid\":11,\"descriptor\":12,\"updateMode\":13,\"profile\":14,\"setProfile\":15,\"mtkMode\":17,\"firmware\":18,\"setDongleRgb\":20,\"dongleRgb\":21,\"setLongRange\":22,\"longRange\":23,\"setDongleRgbBar\":24,\"dongleRgbBar\":25,\"setDongleId\":26,\"slaveFirmware\":179,\"writeCidMid\":240,\"cidMid\":241}")?);
c.define("m_hitscan_index","HITSCAN_ADDRESS",c.obj(&[(S("pollingRate"),D(0.0)),
(S("dpiStageCount"),D(2.0)),
(S("activeDpiStage"),D(4.0)),
(S("dpiStages"),D(12.0)),
(S("dpiColors"),D(44.0)),
(S("dpiLed"),D(76.0)),
(S("buttons"),D(96.0)),
(S("ledBar"),D(160.0)),
(S("shortcuts"),D(256.0)),
(S("macros"),D(768.0))]));
c.define("m_hitscan_index","HITSCAN_SCALAR_ADDRESSES",c.list(&[D(0.0),D(2.0),D(4.0),D(6.0),D(8.0),D(10.0),D(167.0),D(169.0),D(171.0),D(173.0),D(175.0),D(177.0),D(179.0),D(181.0),D(183.0),D(185.0)]));
c.define("m_hitscan_index","HitscanConfig",{let class=c.class("HitscanConfig",U,c.func(v_HitscanConfig_fields_149,false,None,&[]),c.func(v_HitscanConfig_constructor_128,false,None,&[]),&[(false,true,"bytes",c.func(v_HitscanConfig_bytes_130,false,None,&[])),
(false,false,"record",c.func(v_HitscanConfig_record_131,false,None,&[])),
(false,false,"scalar",c.func(v_HitscanConfig_scalar_134,false,None,&[])),
(false,false,"dpiStage",c.func(v_HitscanConfig_dpiStage_137,false,None,&[])),
(false,false,"dpiColor",c.func(v_HitscanConfig_dpiColor_139,false,None,&[])),
(false,false,"button",c.func(v_HitscanConfig_button_141,false,None,&[])),
(false,false,"shortcut",c.func(v_HitscanConfig_shortcut_143,false,None,&[])),
(false,false,"macro",c.func(v_HitscanConfig_macro_146,false,None,&[]))]);class});
Ok(U)
}
// integer @ 47
fn v_integer_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_2=Cell::new(U);
let v_min_3=Cell::new(U);
let v_max_4=Cell::new(U);
let v_label_5=Cell::new(U);
store(&v_value_2,arg(args,0));
store(&v_min_3,arg(args,1));
store(&v_max_4,arg(args,2));
store(&v_label_5,arg(args,3));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_value_2.get()])?));if !c.truth(left){B(c.cmp(v_value_2.get(),v_min_3.get())<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_value_2.get(),v_max_4.get())>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid Hitscan "),v_label_5.get(),S(".")])])?);}
}
Ok(U)
}
// checkedBytes @ 51
fn v_checkedBytes_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_7=Cell::new(U);
store(&v_data_7,arg(args,0));
{

{'v_loop_8: for elem in c.items(v_data_7.get())?{c.step()?;let v_value_9=Cell::new(U);store(&v_value_9,elem);'v_loop_8_next: {let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_value_9.get(),D(0.0),D(255.0),S("byte")])?;}}}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[v_data_7.get()])?);
}
Ok(U)
}
// range @ 56
fn v_range_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_11=Cell::new(U);
let v_length_12=Cell::new(U);
store(&v_address_11,arg(args,0));
store(&v_length_12,arg(args,1));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_address_11.get(),D(0.0),D(c.num(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_FLASH_LENGTH")?)-c.num(D(1.0))),S("flash address")])?;
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_length_12.get(),D(1.0),D(c.num(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_FLASH_LENGTH")?)-c.num(v_address_11.get())),S("flash length")])?;
}
Ok(U)
}
// hitscanChecksum @ 61
fn v_hitscanChecksum_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_14=Cell::new(U);
store(&v_bytes_14,arg(args,0));
{
let v_sum_15=Cell::new(U);
store(&v_sum_15,D(0.0));
{'v_loop_16: for elem in c.items(v_bytes_14.get())?{c.step()?;let v_byte_17=Cell::new(U);store(&v_byte_17,elem);'v_loop_16_next: {{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_byte_17.get(),D(0.0),D(255.0),S("byte")])?;
let _={let old=v_sum_15.get();let new=c.add(old,v_byte_17.get());store(&v_sum_15,new);new};
}}}}
return Ok(D((c.int(D(c.num(D(85.0))-c.num(v_sum_15.get())))&c.int(D(255.0)))as f64));
}
Ok(U)
}
// hitscanChecksumIsValid @ 69
fn v_hitscanChecksumIsValid_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_19=Cell::new(U);
store(&v_payload_19,arg(args,0));
{
let v_sum_20=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_payload_19.get(),S("length"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_PAYLOAD_LENGTH")?))){return Ok(B(false));}
store(&v_sum_20,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_REPORT_ID")?);
{'v_loop_21: for elem in c.items(v_payload_19.get())?{c.step()?;let v_byte_22=Cell::new(U);store(&v_byte_22,elem);'v_loop_21_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_byte_22.get()])?));if !c.truth(left){B(c.cmp(v_byte_22.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_byte_22.get(),D(255.0))>0.0)}else{left}}){return Ok(B(false));}
let _={let old=v_sum_20.get();let new=c.add(old,v_byte_22.get());store(&v_sum_20,new);new};
}}}}
return Ok(B(c.eq(D((c.int(v_sum_20.get())&c.int(D(255.0)))as f64),D(85.0))));
}
Ok(U)
}
// finalize @ 80
fn v_finalize_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_24=Cell::new(U);
store(&v_payload_24,arg(args,0));
{

let _={let obj=v_payload_24.get();let key=D(15.0);c.set(obj,key,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksum")?,U,&[c.list(&{let mut v_v_25=Vec::new();v_v_25.push(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_REPORT_ID")?);v_v_25.extend(c.items(c.method(v_payload_24.get(),S("subarray"),&[D(0.0),D(15.0)])?)?);v_v_25})])?)?};
return Ok(v_payload_24.get());
}
Ok(U)
}
// hitscanBuildCommand @ 85
fn v_hitscanBuildCommand_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_27=Cell::new(U);
let v_data_28=Cell::new(U);
let v_declaredLength_29=Cell::new(U);
store(&v_command_27,arg(args,0));
let v_v_30=arg(args,1);store(&v_data_28,if v_v_30.undef(){c.list(&[])}else{v_v_30});
let v_v_31=arg(args,2);store(&v_declaredLength_29,if v_v_31.undef(){c.get(v_data_28.get(),S("length"))?}else{v_v_31});
{
let v_payload_32=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_command_27.get(),D(0.0),D(255.0),S("command")])?;
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_declaredLength_29.get(),D(0.0),D(255.0),S("declared length")])?;
if c.truth(B(c.cmp(c.get(v_data_28.get(),S("length"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MAX_CHUNK")?)>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Hitscan command data exceeds ten bytes.")])?);}
store(&v_payload_32,c.new_(c.global("Uint8Array"),&[c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_PAYLOAD_LENGTH")?])?);
let _={let obj=v_payload_32.get();let key=D(0.0);c.set(obj,key,v_command_27.get())?};
let _={let obj=v_payload_32.get();let key=D(4.0);c.set(obj,key,v_declaredLength_29.get())?};
let _=c.method(v_payload_32.get(),S("set"),&[c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"checkedBytes")?,U,&[v_data_28.get()])?,D(5.0)])?;
return Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"finalize")?,U,&[v_payload_32.get()])?);
}
Ok(U)
}
// hitscanBuildReadPayload @ 96
fn v_hitscanBuildReadPayload_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_34=Cell::new(U);
let v_length_35=Cell::new(U);
store(&v_address_34,arg(args,0));
store(&v_length_35,arg(args,1));
{
let v_payload_36=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"range")?,U,&[v_address_34.get(),v_length_35.get()])?;
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_length_35.get(),D(1.0),c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MAX_CHUNK")?,S("read chunk length")])?;
store(&v_payload_36,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildCommand")?,U,&[c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("read"))?,c.list(&[]),v_length_35.get()])?);
let _={let obj=v_payload_36.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_34.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_payload_36.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_34.get())&c.int(D(255.0)))as f64))?};
return Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"finalize")?,U,&[v_payload_36.get()])?);
}
Ok(U)
}
// hitscanBuildWritePayload @ 104
fn v_hitscanBuildWritePayload_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_38=Cell::new(U);
let v_data_39=Cell::new(U);
store(&v_address_38,arg(args,0));
store(&v_data_39,arg(args,1));
{
let v_payload_40=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"range")?,U,&[v_address_38.get(),c.get(v_data_39.get(),S("length"))?])?;
if c.truth(B(c.cmp(c.get(v_data_39.get(),S("length"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MAX_CHUNK")?)>0.0)){return Err(c.new_(c.global("RangeError"),&[S("Hitscan write chunk exceeds ten bytes.")])?);}
store(&v_payload_40,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildCommand")?,U,&[c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("write"))?,v_data_39.get()])?);
let _={let obj=v_payload_40.get();let key=D(2.0);c.set(obj,key,D((c.int(v_address_38.get())>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=v_payload_40.get();let key=D(3.0);c.set(obj,key,D((c.int(v_address_38.get())&c.int(D(255.0)))as f64))?};
return Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"finalize")?,U,&[v_payload_40.get()])?);
}
Ok(U)
}
// hitscanBuildReadChunks @ 113
fn v_hitscanBuildReadChunks_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_42=Cell::new(U);
let v_length_43=Cell::new(U);
store(&v_address_42,arg(args,0));
store(&v_length_43,arg(args,1));
{
let v_chunks_44=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"range")?,U,&[v_address_42.get(),v_length_43.get()])?;
store(&v_chunks_44,c.list(&[]));
{let v_offset_46=Cell::new(U);store(&v_offset_46,D(0.0));'v_loop_45: while c.truth(B(c.cmp(v_offset_46.get(),v_length_43.get())<0.0)){c.step()?;'v_loop_45_next: {{

let _=c.method(v_chunks_44.get(),S("push"),&[c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildReadPayload")?,U,&[c.add(v_address_42.get(),v_offset_46.get()),c.method(c.global("Math"),S("min"),&[c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MAX_CHUNK")?,D(c.num(v_length_43.get())-c.num(v_offset_46.get()))])?])?])?;
}}let _={let old=v_offset_46.get();let new=c.add(old,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MAX_CHUNK")?);store(&v_offset_46,new);new};}}
return Ok(v_chunks_44.get());
}
Ok(U)
}
// hitscanBuildWriteChunks @ 121
fn v_hitscanBuildWriteChunks_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_48=Cell::new(U);
let v_data_49=Cell::new(U);
store(&v_address_48,arg(args,0));
store(&v_data_49,arg(args,1));
{
let v_bytes_50=Cell::new(U);
let v_chunks_51=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"range")?,U,&[v_address_48.get(),c.get(v_data_49.get(),S("length"))?])?;
store(&v_bytes_50,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"checkedBytes")?,U,&[v_data_49.get()])?);
store(&v_chunks_51,c.list(&[]));
{let v_offset_53=Cell::new(U);store(&v_offset_53,D(0.0));'v_loop_52: while c.truth(B(c.cmp(v_offset_53.get(),c.get(v_bytes_50.get(),S("length"))?)<0.0)){c.step()?;'v_loop_52_next: {{

let _=c.method(v_chunks_51.get(),S("push"),&[c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanBuildWritePayload")?,U,&[c.add(v_address_48.get(),v_offset_53.get()),c.method(v_bytes_50.get(),S("subarray"),&[v_offset_53.get(),c.add(v_offset_53.get(),c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MAX_CHUNK")?)])?])?])?;
}}let _={let old=v_offset_53.get();let new=c.add(old,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MAX_CHUNK")?);store(&v_offset_53,new);new};}}
return Ok(v_chunks_51.get());
}
Ok(U)
}
// callback @ 135
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_response_56=caps[0];
let v_byte_58=Cell::new(U);
let v_index_59=Cell::new(U);
store(&v_byte_58,arg(args,0));
store(&v_index_59,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_response_56),v_index_59.get())?,v_byte_58.get())))
}
// hitscanMatchesResponse @ 130
fn v_hitscanMatchesResponse_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_55=Cell::new(U);
let v_response_56=c.slot(U);
store(&v_request_55,arg(args,0));
c.assign(v_response_56,arg(args,1));
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksumIsValid")?,U,&[v_request_55.get()])?));if !c.truth(left){B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksumIsValid")?,U,&[c.val(v_response_56)])?))}else{left}}){return Ok(B(false));}
if c.truth({let left=B(c.eq(c.get(c.val(v_response_56),D(0.0))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_NOTIFICATION")?));if !c.truth(left){B(!c.eq(c.get(c.val(v_response_56),D(0.0))?,c.get(v_request_55.get(),D(0.0))?))}else{left}}){return Ok(B(false));}
return Ok({let left=B(!c.eq(c.get(v_request_55.get(),D(0.0))?,c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("write"))?));if !c.truth(left){c.method(v_request_55.get(),S("every"),&[c.func(v_callback_57,false,Some(this),&[v_response_56])])?}else{left}});
}
Ok(U)
}
// hitscanParseReadResponse @ 138
fn v_hitscanParseReadResponse_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_response_61=Cell::new(U);
let v_address_62=Cell::new(U);
let v_length_63=Cell::new(U);
store(&v_response_61,arg(args,0));
store(&v_address_62,arg(args,1));
store(&v_length_63,arg(args,2));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"range")?,U,&[v_address_62.get(),v_length_63.get()])?;
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_length_63.get(),D(1.0),c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_MAX_CHUNK")?,S("read chunk length")])?;
if c.truth({let left={let left={let left={let left={let left=B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksumIsValid")?,U,&[v_response_61.get()])?));if !c.truth(left){B(!c.eq(c.get(v_response_61.get(),D(0.0))?,c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("read"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_61.get(),D(1.0))?,D(0.0)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_61.get(),D(2.0))?,D((c.int(v_address_62.get())>>(c.int(D(8.0))&31))as f64)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_61.get(),D(3.0))?,D((c.int(v_address_62.get())&c.int(D(255.0)))as f64)))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_response_61.get(),D(4.0))?,v_length_63.get()))}else{left}}){return Ok(Null);}
return Ok(c.method(c.global("Uint8Array"),S("from"),&[c.method(v_response_61.get(),S("slice"),&[D(5.0),c.add(D(5.0),v_length_63.get())])?])?);
}
Ok(U)
}
// hitscanEncodeRecord @ 146
fn v_hitscanEncodeRecord_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_65=Cell::new(U);
store(&v_data_65,arg(args,0));
{
let v_bytes_66=Cell::new(U);
let v_record_67=Cell::new(U);
store(&v_bytes_66,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"checkedBytes")?,U,&[v_data_65.get()])?);
store(&v_record_67,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_bytes_66.get(),S("length"))?,D(1.0))])?);
let _=c.method(v_record_67.get(),S("set"),&[v_bytes_66.get()])?;
let _={let obj=v_record_67.get();let key=c.get(v_bytes_66.get(),S("length"))?;c.set(obj,key,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksum")?,U,&[v_bytes_66.get()])?)?};
return Ok(v_record_67.get());
}
Ok(U)
}
// hitscanDecodeRecord @ 152
fn v_hitscanDecodeRecord_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_69=Cell::new(U);
let v_dataLength_70=Cell::new(U);
store(&v_record_69,arg(args,0));
store(&v_dataLength_70,arg(args,1));
{
let v_bytes_71=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_dataLength_70.get(),D(1.0),D(c.num(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_FLASH_LENGTH")?)-c.num(D(1.0))),S("record length")])?;
if c.truth(B(!c.eq(c.get(v_record_69.get(),S("length"))?,c.add(v_dataLength_70.get(),D(1.0))))){return Ok(Null);}
store(&v_bytes_71,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"checkedBytes")?,U,&[v_record_69.get()])?);
return Ok({if c.truth(B(c.eq(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksum")?,U,&[c.method(v_bytes_71.get(),S("subarray"),&[D(0.0),v_dataLength_70.get()])?])?,c.get(v_bytes_71.get(),v_dataLength_70.get())?))){c.method(v_bytes_71.get(),S("slice"),&[D(0.0),v_dataLength_70.get()])?}else{Null}});
}
Ok(U)
}
// hitscanEncodeScalar @ 159
fn v_hitscanEncodeScalar_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_73=Cell::new(U);
store(&v_value_73,arg(args,0));
{

return Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanEncodeRecord")?,U,&[c.list(&[v_value_73.get()])])?);
}
Ok(U)
}
// hitscanDecodeScalar @ 160
fn v_hitscanDecodeScalar_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_75=Cell::new(U);
store(&v_record_75,arg(args,0));
{

return Ok({let left='v_opt_76: {c.get({let optional=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanDecodeRecord")?,U,&[v_record_75.get(),D(1.0)])?;if optional.nil(){break 'v_opt_76 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// hitscanEncodeTriplet @ 161
fn v_hitscanEncodeTriplet_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_78=Cell::new(U);
store(&v_data_78,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_data_78.get(),S("length"))?,D(3.0)))){return Err(c.new_(c.global("RangeError"),&[S("Hitscan DPI/color/button data must contain three bytes.")])?);}
return Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanEncodeRecord")?,U,&[v_data_78.get()])?);
}
Ok(U)
}
// hitscanDecodeTriplet @ 166
fn v_hitscanDecodeTriplet_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_80=Cell::new(U);
store(&v_record_80,arg(args,0));
{

return Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanDecodeRecord")?,U,&[v_record_80.get(),D(3.0)])?);
}
Ok(U)
}
// packedEvent @ 167
fn v_packedEvent_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_82=Cell::new(U);
store(&v_event_82,arg(args,0));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[c.get(v_event_82.get(),S("type"))?,D(0.0),D(2.0),S("event type")])?;
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[c.get(v_event_82.get(),S("modifier"))?,D(0.0),D(15.0),S("event modifier")])?;
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[c.get(v_event_82.get(),S("code"))?,D(0.0),D(255.0),S("event code")])?;
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[c.get(v_event_82.get(),S("value"))?,D(0.0),D(255.0),S("event value")])?;
return Ok(c.list(&[D((c.int({if c.truth(B(c.eq(c.get(v_event_82.get(),S("type"))?,D(0.0)))){D(128.0)}else{{if c.truth(B(c.eq(c.get(v_event_82.get(),S("type"))?,D(1.0)))){D(64.0)}else{D(0.0)}}}})|c.int(c.get(v_event_82.get(),S("modifier"))?))as f64),c.get(v_event_82.get(),S("code"))?,c.get(v_event_82.get(),S("value"))?]));
}
Ok(U)
}
// unpackedEvent @ 174
fn v_unpackedEvent_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_84=Cell::new(U);
let v_offset_85=Cell::new(U);
store(&v_data_84,arg(args,0));
store(&v_offset_85,arg(args,1));
{
let v_head_86=Cell::new(U);
store(&v_head_86,c.get(v_data_84.get(),v_offset_85.get())?);
return Ok(c.obj(&[(S("type"),{if c.truth(B(c.eq(D((c.int(v_head_86.get())&c.int(D(192.0)))as f64),D(128.0)))){D(0.0)}else{{if c.truth(B(c.eq(D((c.int(v_head_86.get())&c.int(D(192.0)))as f64),D(64.0)))){D(1.0)}else{D(2.0)}}}}),
(S("modifier"),D((c.int(v_head_86.get())&c.int(D(15.0)))as f64)),
(S("code"),c.get(v_data_84.get(),c.add(v_offset_85.get(),D(1.0)))?),
(S("value"),c.get(v_data_84.get(),c.add(v_offset_85.get(),D(2.0)))?)]));
}
Ok(U)
}
// hitscanEncodeShortcut @ 179
fn v_hitscanEncodeShortcut_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_events_88=Cell::new(U);
store(&v_events_88,arg(args,0));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[c.get(v_events_88.get(),S("length"))?,D(2.0),D(6.0),S("shortcut event count")])?;
return Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanEncodeRecord")?,U,&[c.list(&{let mut v_v_89=Vec::new();v_v_89.push(c.get(v_events_88.get(),S("length"))?);v_v_89.extend(c.items(c.method(v_events_88.get(),S("flatMap"),&[c.load("m_hitscan_index",super::m_hitscan_index::init,"packedEvent")?])?)?);v_v_89})])?);
}
Ok(U)
}
// callback @ 192
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_92=caps[0];
let v___96=Cell::new(U);
let v_i_97=Cell::new(U);
store(&v___96,arg(args,0));
store(&v_i_97,arg(args,1));
Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"unpackedEvent")?,U,&[c.val(v_bytes_92),c.add(D(1.0),D(c.num(D(3.0))*c.num(v_i_97.get())))])?)
}
// hitscanDecodeShortcut @ 184
fn v_hitscanDecodeShortcut_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_91=Cell::new(U);
store(&v_record_91,arg(args,0));
{
let v_bytes_92=c.slot(U);
let v_count_93=Cell::new(U);
let v_end_94=Cell::new(U);
c.assign(v_bytes_92,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"checkedBytes")?,U,&[v_record_91.get()])?);
store(&v_count_93,{let left=c.get(c.val(v_bytes_92),D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.cmp(v_count_93.get(),D(2.0))<0.0);if !c.truth(left){B(c.cmp(v_count_93.get(),D(6.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_end_94,c.add(D(1.0),D(c.num(v_count_93.get())*c.num(D(3.0)))));
if c.truth({let left={let left=B(c.cmp(c.get(c.val(v_bytes_92),S("length"))?,c.add(v_end_94.get(),D(1.0)))<0.0);if !c.truth(left){{let left=B(!c.eq(c.get(c.val(v_bytes_92),S("length"))?,c.add(v_end_94.get(),D(1.0))));if c.truth(left){B(!c.eq(c.get(c.val(v_bytes_92),S("length"))?,D(32.0)))}else{left}}}else{left}};if !c.truth(left){B(!c.eq(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksum")?,U,&[c.method(c.val(v_bytes_92),S("subarray"),&[D(0.0),v_end_94.get()])?])?,c.get(c.val(v_bytes_92),v_end_94.get())?))}else{left}}){return Ok(Null);}
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_93.get())]),c.func(v_callback_95,false,Some(this),&[v_bytes_92])])?);
}
Ok(U)
}
// callback @ 201
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_record_100=caps[0];
let v_event_102=Cell::new(U);
let v_index_103=Cell::new(U);
store(&v_event_102,arg(args,0));
store(&v_index_103,arg(args,1));
{
let v_offset_104=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[c.get(v_event_102.get(),S("delay"))?,D(0.0),D(65535.0),S("macro delay")])?;
store(&v_offset_104,c.add(D(32.0),D(c.num(v_index_103.get())*c.num(D(5.0)))));
let _=c.method(c.val(v_record_100),S("set"),&[c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"packedEvent")?,U,&[v_event_102.get()])?,v_offset_104.get()])?;
let _={let obj=c.val(v_record_100);let key=c.add(v_offset_104.get(),D(3.0));c.set(obj,key,D((c.int(c.get(v_event_102.get(),S("delay"))?)>>(c.int(D(8.0))&31))as f64))?};
let _={let obj=c.val(v_record_100);let key=c.add(v_offset_104.get(),D(4.0));c.set(obj,key,D((c.int(c.get(v_event_102.get(),S("delay"))?)&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// hitscanEncodeMacro @ 194
fn v_hitscanEncodeMacro_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_macro_99=Cell::new(U);
store(&v_macro_99,arg(args,0));
{
let v_record_100=c.slot(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[c.get(c.get(v_macro_99.get(),S("name"))?,S("length"))?,D(0.0),D(30.0),S("macro name length")])?;
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[c.get(c.get(v_macro_99.get(),S("events"))?,S("length"))?,D(2.0),D(70.0),S("macro event count")])?;
c.assign(v_record_100,c.new_(c.global("Uint8Array"),&[c.add(D(33.0),D(c.num(c.get(c.get(v_macro_99.get(),S("events"))?,S("length"))?)*c.num(D(5.0))))])?);
let _={let obj=c.val(v_record_100);let key=D(0.0);c.set(obj,key,c.get(c.get(v_macro_99.get(),S("name"))?,S("length"))?)?};
let _=c.method(c.val(v_record_100),S("set"),&[c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"checkedBytes")?,U,&[c.get(v_macro_99.get(),S("name"))?])?,D(1.0)])?;
let _={let obj=c.val(v_record_100);let key=D(31.0);c.set(obj,key,c.get(c.get(v_macro_99.get(),S("events"))?,S("length"))?)?};
let _=c.method(c.get(v_macro_99.get(),S("events"))?,S("forEach"),&[c.func(v_callback_101,false,Some(this),&[v_record_100])])?;
let _={let obj=c.val(v_record_100);let key=D(c.num(c.get(c.val(v_record_100),S("length"))?)-c.num(D(1.0)));c.set(obj,key,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksum")?,U,&[c.method(c.val(v_record_100),S("subarray"),&[D(31.0),D(c.num(c.get(c.val(v_record_100),S("length"))?)-c.num(D(1.0)))])?])?)?};
return Ok(c.val(v_record_100));
}
Ok(U)
}
// callback @ 220
fn v_callback_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bytes_107=caps[0];
let v___112=Cell::new(U);
let v_i_113=Cell::new(U);
store(&v___112,arg(args,0));
store(&v_i_113,arg(args,1));
{
let v_offset_114=Cell::new(U);
store(&v_offset_114,c.add(D(32.0),D(c.num(v_i_113.get())*c.num(D(5.0)))));
return Ok({let v_obj_115=c.obj(&[]);c.copy(v_obj_115,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"unpackedEvent")?,U,&[c.val(v_bytes_107),v_offset_114.get()])?)?;
c.set(v_obj_115,S("delay"),D((c.int(D((c.int(c.get(c.val(v_bytes_107),c.add(v_offset_114.get(),D(3.0)))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(c.val(v_bytes_107),c.add(v_offset_114.get(),D(4.0)))?))as f64))?;v_obj_115});
}
Ok(U)
}
// hitscanDecodeMacro @ 212
fn v_hitscanDecodeMacro_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_106=Cell::new(U);
store(&v_record_106,arg(args,0));
{
let v_bytes_107=c.slot(U);
let v_count_108=Cell::new(U);
let v_nameLength_109=Cell::new(U);
let v_end_110=Cell::new(U);
c.assign(v_bytes_107,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"checkedBytes")?,U,&[v_record_106.get()])?);
store(&v_count_108,{let left=c.get(c.val(v_bytes_107),D(31.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_nameLength_109,{let left=c.get(c.val(v_bytes_107),D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left={let left=B(c.cmp(v_count_108.get(),D(2.0))<0.0);if !c.truth(left){B(c.cmp(v_count_108.get(),D(70.0))>0.0)}else{left}};if !c.truth(left){B(c.cmp(v_nameLength_109.get(),D(30.0))>0.0)}else{left}}){return Ok(Null);}
store(&v_end_110,c.add(D(32.0),D(c.num(v_count_108.get())*c.num(D(5.0)))));
if c.truth({let left={let left=B(c.cmp(c.get(c.val(v_bytes_107),S("length"))?,c.add(v_end_110.get(),D(1.0)))<0.0);if !c.truth(left){{let left=B(!c.eq(c.get(c.val(v_bytes_107),S("length"))?,c.add(v_end_110.get(),D(1.0))));if c.truth(left){B(!c.eq(c.get(c.val(v_bytes_107),S("length"))?,D(384.0)))}else{left}}}else{left}};if !c.truth(left){B(!c.eq(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksum")?,U,&[c.method(c.val(v_bytes_107),S("subarray"),&[D(31.0),v_end_110.get()])?])?,c.get(c.val(v_bytes_107),v_end_110.get())?))}else{left}}){return Ok(Null);}
return Ok(c.obj(&[(S("name"),c.method(c.val(v_bytes_107),S("slice"),&[D(1.0),c.add(D(1.0),v_nameLength_109.get())])?),
(S("events"),c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_108.get())]),c.func(v_callback_111,false,Some(this),&[v_bytes_107])])?)]));
}
Ok(U)
}
// hitscanDecodeBattery @ 260
fn v_hitscanDecodeBattery_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_117=Cell::new(U);
store(&v_reply_117,arg(args,0));
{
let v_percent_118=Cell::new(U);
let v_millivolts_119=Cell::new(U);
if c.truth({let left=B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksumIsValid")?,U,&[v_reply_117.get()])?));if !c.truth(left){B(!c.eq(c.get(v_reply_117.get(),D(0.0))?,c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("battery"))?))}else{left}}){return Ok(Null);}
store(&v_percent_118,c.get(v_reply_117.get(),D(5.0))?);
store(&v_millivolts_119,D((c.int(D((c.int(c.get(v_reply_117.get(),D(7.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_117.get(),D(8.0))?))as f64));
return Ok(c.obj(&[(S("percent"),{if c.truth(B(c.cmp(v_percent_118.get(),D(100.0))<=0.0)){v_percent_118.get()}else{Null}}),
(S("charging"),B(c.eq(c.get(v_reply_117.get(),D(6.0))?,D(1.0)))),
(S("millivolts"),{let left=v_millivolts_119.get();if !c.truth(left){Null}else{left}})]));
}
Ok(U)
}
// hitscanDecodeVersion @ 267
fn v_hitscanDecodeVersion_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_121=Cell::new(U);
let v_command_122=Cell::new(U);
store(&v_reply_121,arg(args,0));
let v_v_123=arg(args,1);store(&v_command_122,if v_v_123.undef(){c.get(c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_COMMAND")?,S("firmware"))?}else{v_v_123});
{

if c.truth({let left=B(!c.truth(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanChecksumIsValid")?,U,&[v_reply_121.get()])?));if !c.truth(left){B(!c.eq(c.get(v_reply_121.get(),D(0.0))?,v_command_122.get()))}else{left}}){return Ok(Null);}
return Ok(D((c.int(D((c.int(c.get(v_reply_121.get(),D(5.0))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_reply_121.get(),D(6.0))?))as f64));
}
Ok(U)
}
// hitscanFormatVersion @ 273
fn v_hitscanFormatVersion_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_version_125=Cell::new(U);
store(&v_version_125,arg(args,0));
{

return Ok(c.concat(&[S("v"),D((c.int(v_version_125.get())>>(c.int(D(8.0))&31))as f64),S("."),c.method(c.method(D((c.int(v_version_125.get())&c.int(D(255.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// callback @ 25
fn v_callback_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_127=Cell::new(U);
store(&v_id_127,arg(args,0));
Ok(c.list(&[v_id_127.get(),c.obj(&[(S("sensor"),S("3395")),
(S("minDpi"),D(50.0)),
(S("maxDpi"),D(26000.0)),
(S("dpiStep"),D(50.0)),
(S("maxDpiStages"),D(4.0)),
(S("verified"),B(false))])]))
}
// HitscanConfig_constructor @ 228
fn v_HitscanConfig_constructor_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_129=Cell::new(U);
store(&v_data_129,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_data_129.get(),S("length"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_CONFIG_LENGTH")?));if c.truth(left){B(!c.eq(c.get(v_data_129.get(),S("length"))?,c.load("m_hitscan_index",super::m_hitscan_index::init,"HITSCAN_FLASH_LENGTH")?))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("Hitscan snapshot must be 0xc0 or 0x1b00 bytes.")])?);}
let _={let obj=this;let key=S("data");c.set(obj,key,c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"checkedBytes")?,U,&[v_data_129.get()])?)?};
}
Ok(U)
}
// HitscanConfig_bytes @ 233
fn v_HitscanConfig_bytes_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.get(this,S("data"))?,S("slice"),&[])?);
}
Ok(U)
}
// HitscanConfig_record @ 234
fn v_HitscanConfig_record_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_132=Cell::new(U);
let v_dataLength_133=Cell::new(U);
store(&v_address_132,arg(args,0));
store(&v_dataLength_133,arg(args,1));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"range")?,U,&[v_address_132.get(),c.add(v_dataLength_133.get(),D(1.0))])?;
if c.truth(B(c.cmp(c.add(c.add(v_address_132.get(),v_dataLength_133.get()),D(1.0)),c.get(c.get(this,S("data"))?,S("length"))?)>0.0)){return Ok(Null);}
return Ok(c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanDecodeRecord")?,U,&[c.method(c.get(this,S("data"))?,S("subarray"),&[v_address_132.get(),c.add(c.add(v_address_132.get(),v_dataLength_133.get()),D(1.0))])?,v_dataLength_133.get()])?);
}
Ok(U)
}
// HitscanConfig_scalar @ 240
fn v_HitscanConfig_scalar_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_135=Cell::new(U);
store(&v_address_135,arg(args,0));
{

return Ok({let left='v_opt_136: {c.get({let optional=c.method(this,S("record"),&[v_address_135.get(),D(1.0)])?;if optional.nil(){break 'v_opt_136 U;}optional},D(0.0))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// HitscanConfig_dpiStage @ 241
fn v_HitscanConfig_dpiStage_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_138=Cell::new(U);
store(&v_index_138,arg(args,0));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_index_138.get(),D(0.0),D(7.0),S("DPI stage")])?;
return Ok(c.method(this,S("record"),&[c.add(D(12.0),D(c.num(v_index_138.get())*c.num(D(4.0)))),D(3.0)])?);
}
Ok(U)
}
// HitscanConfig_dpiColor @ 242
fn v_HitscanConfig_dpiColor_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_140=Cell::new(U);
store(&v_index_140,arg(args,0));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_index_140.get(),D(0.0),D(7.0),S("DPI color")])?;
return Ok(c.method(this,S("record"),&[c.add(D(44.0),D(c.num(v_index_140.get())*c.num(D(4.0)))),D(3.0)])?);
}
Ok(U)
}
// HitscanConfig_button @ 243
fn v_HitscanConfig_button_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_142=Cell::new(U);
store(&v_index_142,arg(args,0));
{

let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_index_142.get(),D(0.0),D(15.0),S("button")])?;
return Ok(c.method(this,S("record"),&[c.add(D(96.0),D(c.num(v_index_142.get())*c.num(D(4.0)))),D(3.0)])?);
}
Ok(U)
}
// HitscanConfig_shortcut @ 244
fn v_HitscanConfig_shortcut_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_144=Cell::new(U);
store(&v_index_144,arg(args,0));
{
let v_start_145=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_index_144.get(),D(0.0),D(15.0),S("shortcut slot")])?;
store(&v_start_145,c.add(D(256.0),D(c.num(v_index_144.get())*c.num(D(32.0)))));
return Ok({if c.truth(B(c.cmp(c.add(v_start_145.get(),D(32.0)),c.get(c.get(this,S("data"))?,S("length"))?)<=0.0)){c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanDecodeShortcut")?,U,&[c.method(c.get(this,S("data"))?,S("subarray"),&[v_start_145.get(),c.add(v_start_145.get(),D(32.0))])?])?}else{Null}});
}
Ok(U)
}
// HitscanConfig_macro @ 249
fn v_HitscanConfig_macro_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_index_147=Cell::new(U);
store(&v_index_147,arg(args,0));
{
let v_start_148=Cell::new(U);
let _=c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"integer")?,U,&[v_index_147.get(),D(0.0),D(15.0),S("macro slot")])?;
store(&v_start_148,c.add(D(768.0),D(c.num(v_index_147.get())*c.num(D(384.0)))));
return Ok({if c.truth(B(c.cmp(c.add(v_start_148.get(),D(384.0)),c.get(c.get(this,S("data"))?,S("length"))?)<=0.0)){c.call(c.load("m_hitscan_index",super::m_hitscan_index::init,"hitscanDecodeMacro")?,U,&[c.method(c.get(this,S("data"))?,S("subarray"),&[v_start_148.get(),c.add(v_start_148.get(),D(384.0))])?])?}else{Null}});
}
Ok(U)
}
// HitscanConfig_fields @ 0
fn v_HitscanConfig_fields_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("data");c.set(obj,key,U)?};
}
Ok(U)
}
