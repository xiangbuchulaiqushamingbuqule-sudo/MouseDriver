// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// pwnage/index.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_pwnage_index","pwnageFrame",c.func(v_pwnageFrame_1,false,None,&[]));
c.define("m_pwnage_index","pwnageNormalizeReply",c.func(v_pwnageNormalizeReply_9,false,None,&[]));
c.define("m_pwnage_index","pwnageGetFirmwareRequest",c.func(v_pwnageGetFirmwareRequest_11,false,None,&[]));
c.define("m_pwnage_index","pwnageGetBatteryRequest",c.func(v_pwnageGetBatteryRequest_12,false,None,&[]));
c.define("m_pwnage_index","pwnageGetPollingRequest",c.func(v_pwnageGetPollingRequest_13,false,None,&[]));
c.define("m_pwnage_index","pwnageSetPollingRequest",c.func(v_pwnageSetPollingRequest_16,false,None,&[]));
c.define("m_pwnage_index","pwnageGetDpiStagesRequest",c.func(v_pwnageGetDpiStagesRequest_21,false,None,&[]));
c.define("m_pwnage_index","pwnageSetDpiStagesRequest",c.func(v_pwnageSetDpiStagesRequest_24,false,None,&[]));
c.define("m_pwnage_index","pwnageGetActiveDpiRequest",c.func(v_pwnageGetActiveDpiRequest_34,false,None,&[]));
c.define("m_pwnage_index","pwnageSetActiveDpiRequest",c.func(v_pwnageSetActiveDpiRequest_37,false,None,&[]));
c.define("m_pwnage_index","pwnageGetLodRequest",c.func(v_pwnageGetLodRequest_41,false,None,&[]));
c.define("m_pwnage_index","pwnageSetLodRequest",c.func(v_pwnageSetLodRequest_44,false,None,&[]));
c.define("m_pwnage_index","pwnageGetSleepRequest",c.func(v_pwnageGetSleepRequest_49,false,None,&[]));
c.define("m_pwnage_index","pwnageSetSleepRequest",c.func(v_pwnageSetSleepRequest_52,false,None,&[]));
c.define("m_pwnage_index","pwnageGetDebounceRequest",c.func(v_pwnageGetDebounceRequest_56,false,None,&[]));
c.define("m_pwnage_index","pwnageSetDebounceRequest",c.func(v_pwnageSetDebounceRequest_59,false,None,&[]));
c.define("m_pwnage_index","pwnageGetFlagRequest",c.func(v_pwnageGetFlagRequest_63,false,None,&[]));
c.define("m_pwnage_index","pwnageSetFlagRequest",c.func(v_pwnageSetFlagRequest_67,false,None,&[]));
c.define("m_pwnage_index","pwnageDecodeBattery",c.func(v_pwnageDecodeBattery_72,false,None,&[]));
c.define("m_pwnage_index","pwnageDecodePollingRate",c.func(v_pwnageDecodePollingRate_76,false,None,&[]));
c.define("m_pwnage_index","pwnageDecodeLod",c.func(v_pwnageDecodeLod_84,false,None,&[]));
c.define("m_pwnage_index","pwnageDecodeSleep",c.func(v_pwnageDecodeSleep_87,false,None,&[]));
c.define("m_pwnage_index","pwnageDecodeDpiStages",c.func(v_pwnageDecodeDpiStages_90,false,None,&[]));
c.define("m_pwnage_index","PWNAGE_VENDOR_ID",D(13922.0));
c.define("m_pwnage_index","PWNAGE_REPORT_ID",D(0.0));
c.define("m_pwnage_index","PWNAGE_NOTIFICATION_REPORT_ID",D(4.0));
c.define("m_pwnage_index","PWNAGE_PACKET_LENGTH",D(64.0));
c.define("m_pwnage_index","PWNAGE_STATUS_OK",D(161.0));
c.define("m_pwnage_index","PWNAGE_STATUS_ASLEEP",D(2.0));
c.define("m_pwnage_index","PWNAGE_PROFILE",D(1.0));
c.define("m_pwnage_index","PWNAGE_MAX_STAGES",D(6.0));
c.define("m_pwnage_index","PWNAGE_DPI_MIN",D(50.0));
c.define("m_pwnage_index","PWNAGE_DPI_MAX",D(30000.0));
c.define("m_pwnage_index","PWNAGE_DPI_STEP",D(50.0));
c.define("m_pwnage_index","PWNAGE_DEBOUNCE_MAX_MS",D(30.0));
c.define("m_pwnage_index","PWNAGE_SLEEP_MIN_S",D(30.0));
c.define("m_pwnage_index","PWNAGE_SLEEP_MAX_S",D(600.0));
c.define("m_pwnage_index","PWNAGE_PRODUCTS",c.new_(c.global("Map"),&[c.literal("[[8193,{\"model\":\"StormBreaker V2\",\"wireless\":false,\"verified\":false}],[8194,{\"model\":\"StormBreaker V2\",\"wireless\":true,\"verified\":false}],[8195,{\"model\":\"StormBreaker Max CF\",\"wireless\":false,\"verified\":false}],[8196,{\"model\":\"StormBreaker Max CF\",\"wireless\":true,\"verified\":false}],[8197,{\"model\":\"Trinity CF\",\"wireless\":false,\"verified\":false}],[8198,{\"model\":\"Trinity CF\",\"wireless\":true,\"verified\":false}]]")?])?);
c.define("m_pwnage_index","PWNAGE_PRODUCT_IDS",c.list(&{let mut v_v_99=Vec::new();v_v_99.extend(c.items(c.method(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PRODUCTS")?,S("keys"),&[])?)?);v_v_99}));
c.define("m_pwnage_index","PWNAGE_POLLING_CODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)]),c.list(&[D(2000.0),D(32.0)]),c.list(&[D(4000.0),D(64.0)]),c.list(&[D(8000.0),D(128.0)])])])?);
c.define("m_pwnage_index","PWNAGE_POLLING_RATES",c.list(&{let mut v_v_100=Vec::new();v_v_100.extend(c.items(c.method(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_POLLING_CODES")?,S("keys"),&[])?)?);v_v_100}));
c.define("m_pwnage_index","PWNAGE_LOD_LEVELS",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_pwnage_index","PWNAGE_SLEEP_OPTIONS",c.list(&[D(30.0),D(60.0),D(120.0),D(180.0),D(300.0),D(600.0)]));
c.define("m_pwnage_index","PwnageCommand",c.literal("{\"getFirmware\":1,\"setSleep\":7,\"setDebounce\":8,\"getBattery\":131,\"getSleep\":135,\"getDebounce\":136,\"setPolling\":0,\"setDpiStages\":1,\"setActiveDpi\":2,\"setAngleSnap\":4,\"setLod\":8,\"setMotionSync\":9,\"setRippleControl\":10,\"getPolling\":128,\"getDpiStages\":129,\"getActiveDpi\":130,\"getAngleSnap\":132,\"getLod\":136,\"getMotionSync\":137,\"getRippleControl\":138}")?);
Ok(U)
}
// pwnageFrame @ 67
fn v_pwnageFrame_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_2=Cell::new(U);
let v_commandClass_3=Cell::new(U);
let v_command_4=Cell::new(U);
let v_payload_5=Cell::new(U);
store(&v_length_2,arg(args,0));
store(&v_commandClass_3,arg(args,1));
store(&v_command_4,arg(args,2));
let v_v_6=arg(args,3);store(&v_payload_5,if v_v_6.undef(){c.list(&[])}else{v_v_6});
{
let v_packet_7=Cell::new(U);
store(&v_packet_7,c.new_(c.global("Uint8Array"),&[c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PACKET_LENGTH")?])?);
let _=c.method(v_packet_7.get(),S("set"),&[c.list(&{let mut v_v_8=Vec::new();v_v_8.push(D(2.0));v_v_8.push(v_length_2.get());v_v_8.push(v_commandClass_3.get());v_v_8.push(v_command_4.get());v_v_8.extend(c.items(v_payload_5.get())?);v_v_8}),D(2.0)])?;
return Ok(v_packet_7.get());
}
Ok(U)
}
// pwnageNormalizeReply @ 73
fn v_pwnageNormalizeReply_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_10=Cell::new(U);
store(&v_reply_10,arg(args,0));
{

return Ok({if c.truth({let left=B(c.cmp(c.get(v_reply_10.get(),S("length"))?,c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PACKET_LENGTH")?)>0.0);if !c.truth(left){B(c.eq(c.get(v_reply_10.get(),D(0.0))?,c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_REPORT_ID")?))}else{left}}){c.method(v_reply_10.get(),S("subarray"),&[D(1.0)])?}else{v_reply_10.get()}});
}
Ok(U)
}
// pwnageGetFirmwareRequest @ 78
fn v_pwnageGetFirmwareRequest_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(6.0),D(0.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getFirmware"))?])?);
}
Ok(U)
}
// pwnageGetBatteryRequest @ 81
fn v_pwnageGetBatteryRequest_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(0.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getBattery"))?])?);
}
Ok(U)
}
// pwnageGetPollingRequest @ 84
fn v_pwnageGetPollingRequest_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_14=Cell::new(U);
let v_v_15=arg(args,0);store(&v_profile_14,if v_v_15.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_15});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getPolling"))?,c.list(&[v_profile_14.get()])])?);
}
Ok(U)
}
// pwnageSetPollingRequest @ 87
fn v_pwnageSetPollingRequest_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rateHz_17=Cell::new(U);
let v_profile_18=Cell::new(U);
store(&v_rateHz_17,arg(args,0));
let v_v_19=arg(args,1);store(&v_profile_18,if v_v_19.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_19});
{
let v_code_20=Cell::new(U);
store(&v_code_20,c.method(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_POLLING_CODES")?,S("get"),&[v_rateHz_17.get()])?);
if c.truth(B(c.eq(v_code_20.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Pwnage polling rate: "),v_rateHz_17.get(),S(" Hz.")])])?);}
return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setPolling"))?,c.list(&[v_profile_18.get(),v_code_20.get()])])?);
}
Ok(U)
}
// pwnageGetDpiStagesRequest @ 93
fn v_pwnageGetDpiStagesRequest_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_22=Cell::new(U);
let v_v_23=arg(args,0);store(&v_profile_22,if v_v_23.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_23});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getDpiStages"))?,c.list(&[v_profile_22.get()])])?);
}
Ok(U)
}
// callback @ 97
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_x_30=Cell::new(U);
let v_y_31=Cell::new(U);
let v_v_32=arg(args,0);store(&v_x_30,c.get(v_v_32,D(0.0))?);store(&v_y_31,c.get(v_v_32,D(1.0))?);
Ok(c.list(&[D((c.int(D((c.int(v_x_30.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_x_30.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_y_31.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_y_31.get())&c.int(D(255.0)))as f64)]))
}
// pwnageSetDpiStagesRequest @ 96
fn v_pwnageSetDpiStagesRequest_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_25=Cell::new(U);
let v_profile_26=Cell::new(U);
store(&v_stages_25,arg(args,0));
let v_v_27=arg(args,1);store(&v_profile_26,if v_v_27.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_27});
{
let v_bytes_28=Cell::new(U);
store(&v_bytes_28,c.method(v_stages_25.get(),S("flatMap"),&[c.func(v_callback_29,false,Some(this),&[])])?);
return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[c.add(D(2.0),D(c.num(c.get(v_stages_25.get(),S("length"))?)*c.num(D(4.0)))),D(1.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setDpiStages"))?,c.list(&{let mut v_v_33=Vec::new();v_v_33.push(v_profile_26.get());v_v_33.push(c.get(v_stages_25.get(),S("length"))?);v_v_33.extend(c.items(v_bytes_28.get())?);v_v_33})])?);
}
Ok(U)
}
// pwnageGetActiveDpiRequest @ 100
fn v_pwnageGetActiveDpiRequest_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_35=Cell::new(U);
let v_v_36=arg(args,0);store(&v_profile_35,if v_v_36.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_36});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getActiveDpi"))?,c.list(&[v_profile_35.get()])])?);
}
Ok(U)
}
// pwnageSetActiveDpiRequest @ 103
fn v_pwnageSetActiveDpiRequest_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stageZeroBased_38=Cell::new(U);
let v_profile_39=Cell::new(U);
store(&v_stageZeroBased_38,arg(args,0));
let v_v_40=arg(args,1);store(&v_profile_39,if v_v_40.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_40});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setActiveDpi"))?,c.list(&[v_profile_39.get(),c.add(v_stageZeroBased_38.get(),D(1.0))])])?);
}
Ok(U)
}
// pwnageGetLodRequest @ 106
fn v_pwnageGetLodRequest_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_42=Cell::new(U);
let v_v_43=arg(args,0);store(&v_profile_42,if v_v_43.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_43});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getLod"))?,c.list(&[v_profile_42.get()])])?);
}
Ok(U)
}
// pwnageSetLodRequest @ 109
fn v_pwnageSetLodRequest_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_45=Cell::new(U);
let v_profile_46=Cell::new(U);
store(&v_level_45,arg(args,0));
let v_v_47=arg(args,1);store(&v_profile_46,if v_v_47.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_47});
{
let v_code_48=Cell::new(U);
store(&v_code_48,c.method(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_LOD_LEVELS")?,S("indexOf"),&[v_level_45.get()])?);
if c.truth(B(c.cmp(v_code_48.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Pwnage LOD level: "),v_level_45.get(),S(".")])])?);}
return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setLod"))?,c.list(&[v_profile_46.get(),v_code_48.get()])])?);
}
Ok(U)
}
// pwnageGetSleepRequest @ 115
fn v_pwnageGetSleepRequest_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_50=Cell::new(U);
let v_v_51=arg(args,0);store(&v_profile_50,if v_v_51.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_51});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(3.0),D(0.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getSleep"))?,c.list(&[v_profile_50.get()])])?);
}
Ok(U)
}
// pwnageSetSleepRequest @ 118
fn v_pwnageSetSleepRequest_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_53=Cell::new(U);
let v_profile_54=Cell::new(U);
store(&v_seconds_53,arg(args,0));
let v_v_55=arg(args,1);store(&v_profile_54,if v_v_55.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_55});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(3.0),D(0.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setSleep"))?,c.list(&[v_profile_54.get(),D((c.int(D((c.int(v_seconds_53.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_seconds_53.get())&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// pwnageGetDebounceRequest @ 121
fn v_pwnageGetDebounceRequest_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_57=Cell::new(U);
let v_v_58=arg(args,0);store(&v_profile_57,if v_v_58.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_58});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(0.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("getDebounce"))?,c.list(&[v_profile_57.get()])])?);
}
Ok(U)
}
// pwnageSetDebounceRequest @ 124
fn v_pwnageSetDebounceRequest_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_60=Cell::new(U);
let v_profile_61=Cell::new(U);
store(&v_ms_60,arg(args,0));
let v_v_62=arg(args,1);store(&v_profile_61,if v_v_62.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_62});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(3.0),D(0.0),c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PwnageCommand")?,S("setDebounce"))?,c.list(&[v_profile_61.get(),D((c.int(v_ms_60.get())&c.int(D(255.0)))as f64)])])?);
}
Ok(U)
}
// pwnageGetFlagRequest @ 127
fn v_pwnageGetFlagRequest_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_64=Cell::new(U);
let v_profile_65=Cell::new(U);
store(&v_command_64,arg(args,0));
let v_v_66=arg(args,1);store(&v_profile_65,if v_v_66.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_66});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),v_command_64.get(),c.list(&[v_profile_65.get()])])?);
}
Ok(U)
}
// pwnageSetFlagRequest @ 130
fn v_pwnageSetFlagRequest_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_68=Cell::new(U);
let v_enabled_69=Cell::new(U);
let v_profile_70=Cell::new(U);
store(&v_command_68,arg(args,0));
store(&v_enabled_69,arg(args,1));
let v_v_71=arg(args,2);store(&v_profile_70,if v_v_71.undef(){c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_PROFILE")?}else{v_v_71});
{

return Ok(c.call(c.load("m_pwnage_index",super::m_pwnage_index::init,"pwnageFrame")?,U,&[D(2.0),D(1.0),v_command_68.get(),c.list(&[v_profile_70.get(),{if c.truth(v_enabled_69.get()){D(1.0)}else{D(0.0)}}])])?);
}
Ok(U)
}
// pwnageDecodeBattery @ 133
fn v_pwnageDecodeBattery_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_73=Cell::new(U);
store(&v_reply_73,arg(args,0));
{
let v_charging_74=Cell::new(U);
let v_raw_75=Cell::new(U);
store(&v_charging_74,B(c.eq(c.get(v_reply_73.get(),D(6.0))?,D(1.0))));
store(&v_raw_75,{let left=c.get(v_reply_73.get(),D(7.0))?;if left.nil(){D(255.0)}else{left}});
return Ok(c.obj(&[(S("charging"),v_charging_74.get()),
(S("percent"),{if c.truth(B(c.cmp(v_raw_75.get(),D(100.0))<=0.0)){v_raw_75.get()}else{Null}})]));
}
Ok(U)
}
// callback @ 142
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_78=caps[0];
let v_value_81=Cell::new(U);
let v_v_82=arg(args,0);store(&v_value_81,c.get(v_v_82,D(1.0))?);
Ok(B(c.eq(v_value_81.get(),c.val(v_code_78))))
}
// pwnageDecodePollingRate @ 138
fn v_pwnageDecodePollingRate_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_77=Cell::new(U);
store(&v_reply_77,arg(args,0));
{
let v_code_78=c.slot(U);
c.assign(v_code_78,{let left=c.get(v_reply_77.get(),D(7.0))?;if left.nil(){D(1.0)}else{left}});
if c.truth(B(c.eq(c.val(v_code_78),D(16.0)))){let _={c.assign(v_code_78,D(1.0))};}
return Ok({let left='v_opt_79: {c.get({let optional=c.method(c.list(&{let mut v_v_83=Vec::new();v_v_83.extend(c.items(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_POLLING_CODES")?)?);v_v_83}),S("find"),&[c.func(v_callback_80,false,Some(this),&[v_code_78])])?;if optional.nil(){break 'v_opt_79 U;}optional},D(0.0))?};if left.nil(){D(1000.0)}else{left}});
}
Ok(U)
}
// pwnageDecodeLod @ 144
fn v_pwnageDecodeLod_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_85=Cell::new(U);
store(&v_reply_85,arg(args,0));
{
let v_code_86=Cell::new(U);
store(&v_code_86,c.get(v_reply_85.get(),D(7.0))?);
if c.truth({let left={let left=B(c.eq(v_code_86.get(),D(0.0)));if !c.truth(left){B(c.eq(v_code_86.get(),D(1.0)))}else{left}};if !c.truth(left){B(c.eq(v_code_86.get(),D(2.0)))}else{left}}){return Ok(c.get(c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_LOD_LEVELS")?,v_code_86.get())?);}
return Ok(Null);
}
Ok(U)
}
// pwnageDecodeSleep @ 150
fn v_pwnageDecodeSleep_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_88=Cell::new(U);
store(&v_reply_88,arg(args,0));
{
let v_seconds_89=Cell::new(U);
store(&v_seconds_89,D((c.int(D((c.int({let left=c.get(v_reply_88.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_reply_88.get(),D(8.0))?;if left.nil(){D(0.0)}else{left}}))as f64));
if c.truth({let left={let left=B(c.eq(v_seconds_89.get(),D(0.0)));if !c.truth(left){B(c.eq(v_seconds_89.get(),D(65280.0)))}else{left}};if !c.truth(left){B(c.eq(v_seconds_89.get(),D(65535.0)))}else{left}}){return Ok(Null);}
return Ok(v_seconds_89.get());
}
Ok(U)
}
// callback @ 158
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reply_91=caps[0];
let v_idx_95=Cell::new(U);
store(&v_idx_95,arg(args,0));
Ok(D((c.int(D((c.int({let left=c.get(c.val(v_reply_91),v_idx_95.get())?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(c.val(v_reply_91),c.add(v_idx_95.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}}))as f64))
}
// callback @ 159
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_word_93=caps[0];
let v___97=Cell::new(U);
let v_i_98=Cell::new(U);
store(&v___97,arg(args,0));
store(&v_i_98,arg(args,1));
Ok(c.list(&[c.call(c.val(v_word_93),U,&[c.add(D(8.0),D(c.num(v_i_98.get())*c.num(D(4.0))))])?,c.call(c.val(v_word_93),U,&[c.add(D(10.0),D(c.num(v_i_98.get())*c.num(D(4.0))))])?]))
}
// pwnageDecodeDpiStages @ 156
fn v_pwnageDecodeDpiStages_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_91=c.slot(U);
c.assign(v_reply_91,arg(args,0));
{
let v_count_92=Cell::new(U);
let v_word_93=c.slot(U);
store(&v_count_92,c.method(c.global("Math"),S("min"),&[{let left=c.get(c.val(v_reply_91),D(7.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_pwnage_index",super::m_pwnage_index::init,"PWNAGE_MAX_STAGES")?])?);
c.assign(v_word_93,c.func(v_callback_94,false,Some(this),&[v_reply_91]));
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),v_count_92.get())]),c.func(v_callback_96,false,Some(this),&[v_word_93])])?);
}
Ok(U)
}
