// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// corsair/bragi.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_corsair_bragi","corsairBragiPacketOfSize",c.func(v_corsairBragiPacketOfSize_1,false,None,&[]));
c.define("m_corsair_bragi","corsairBragiPacket",c.func(v_corsairBragiPacket_9,false,None,&[]));
c.define("m_corsair_bragi","pollingValue",c.func(v_pollingValue_15,false,None,&[]));
c.define("m_corsair_bragi","corsairBragiHandlePacket",c.func(v_corsairBragiHandlePacket_21,false,None,&[]));
c.define("m_corsair_bragi","corsairBragiIsReplyTo",c.func(v_corsairBragiIsReplyTo_28,false,None,&[]));
c.define("m_corsair_bragi","corsairBragiStatusText",c.func(v_corsairBragiStatusText_31,false,None,&[]));
c.define("m_corsair_bragi","rgb24Hex",c.func(v_rgb24Hex_34,false,None,&[]));
c.define("m_corsair_bragi","parseRgbHex",c.func(v_parseRgbHex_36,false,None,&[]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_USAGE_PAGE",D(65346.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_PACKET_SIZE",D(64.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_MAGIC",D(8.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_MAX_SLOT",D(7.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_COMMAND",c.obj(&[(S("set"),D(1.0)),
(S("get"),D(2.0)),
(S("closeHandle"),D(5.0)),
(S("writeData"),D(6.0)),
(S("continueWrite"),D(7.0)),
(S("readData"),D(8.0)),
(S("probeHandle"),D(9.0)),
(S("openHandle"),D(13.0))]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_LIGHTING_HANDLE",D(0.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_GENERIC_HANDLE",D(1.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_RESOURCE",c.obj(&[(S("directLighting"),D(1.0)),
(S("profileList"),D(15.0))]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_SETTINGS_MAGIC",D(54333.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_PROFILE_INDICATOR_COLOR_SETTING",D(73.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_LIGHTING_LIST_MAGIC",D(27753.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_LIGHTING_STATIC_MAGIC",D(8318.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_LIGHTING_SPECTRUM_MAGIC",D(41986.0));
c.define("m_corsair_bragi","CORSAIR_BRAGI_LIGHTING_SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0)]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_SCIMITAR_ZONES",c.list(&[c.obj(&[(S("id"),D(0.0)),
(S("name"),S("Logo"))]),c.obj(&[(S("id"),D(1.0)),
(S("name"),S("Scroll wheel"))]),c.obj(&[(S("id"),D(2.0)),
(S("name"),S("Front"))]),c.obj(&[(S("id"),D(3.0)),
(S("name"),S("Side"))])]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_PROPERTY",c.literal("{\"pollingRate\":1,\"brightness\":2,\"mode\":3,\"liftOffDistance\":6,\"angleSnapping\":7,\"batteryLevel\":15,\"batteryStatus\":16,\"vendorId\":17,\"productId\":18,\"firmware\":19,\"dpiMask\":31,\"dpiX\":33,\"dpiY\":34,\"dpiStage\":79,\"slots\":54}")?);
c.define("m_corsair_bragi","CORSAIR_BRAGI_STATUS",c.obj(&[(S("ok"),D(0.0)),
(S("invalidValue"),D(1.0)),
(S("failed"),D(3.0)),
(S("unsupported"),D(5.0))]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_MODE",c.obj(&[(S("hardware"),D(1.0)),
(S("software"),D(2.0))]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_POLLING_RATES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(1.0),D(125.0)]),c.list(&[D(2.0),D(250.0)]),c.list(&[D(3.0),D(500.0)]),c.list(&[D(4.0),D(1000.0)]),c.list(&[D(5.0),D(2000.0)]),c.list(&[D(6.0),D(4000.0)]),c.list(&[D(7.0),D(8000.0)])])])?);
c.define("m_corsair_bragi","CORSAIR_BRAGI_BRIGHTNESS_LEVELS",c.list(&[D(0.0),D(33.0),D(66.0),D(100.0)]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_LIFT_OFF_LEVELS",c.obj(&[(S("Low"),D(2.0)),
(S("Medium"),D(3.0)),
(S("High"),D(4.0))]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_DEFAULT_PROFILE_LAYOUT",c.obj(&[(S("stageXBase"),D(35.0)),
(S("stageYBase"),D(36.0)),
(S("stageStride"),D(2.0)),
(S("sniperX"),D(45.0)),
(S("sniperY"),D(46.0))]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_SCIMITAR_SE_PROFILE_LAYOUT",c.obj(&[(S("stageXBase"),D(24.0)),
(S("stageYBase"),Null),
(S("stageStride"),D(1.0)),
(S("sniperX"),D(29.0)),
(S("sniperY"),Null)]));
c.define("m_corsair_bragi","CORSAIR_BRAGI_MICE",c.new_(c.global("Map"),&[c.list(&[c.literal("[6988,{\"name\":\"IRONCLAW RGB WIRELESS\",\"dpiMin\":100,\"dpiMax\":18000,\"extraProperties\":[\"brightness\",\"dpiStage\"],\"verifiedWrites\":[\"brightness\",\"dpiStage\",\"dpiStageValue\"],\"onboardProfileFs\":true,\"profileHeaderId\":7,\"resourceAccess\":{\"handle\":0,\"softwareMode\":true},\"writesNeedSoftwareMode\":true,\"writesCableOnly\":true}]")?,c.list(&[D(7139.0),c.obj(&[(S("name"),S("SCIMITAR RGB ELITE")),
(S("dpiMin"),D(100.0)),
(S("dpiMax"),D(18000.0)),
(S("packetSize"),D(128.0)),
(S("commandUsage"),D(1.0)),
(S("extraProperties"),c.list(&[S("brightness"),S("angleSnapping"),S("dpiStage"),S("liftOffDistance")])),
(S("verifiedWrites"),c.list(&[S("dpi"),S("brightness"),S("angleSnapping"),S("liftOffDistance"),S("dpiStage"),S("lighting")])),
(S("onboardProfileFs"),B(true)),
(S("lightingZones"),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_SCIMITAR_ZONES")?)])]),c.list(&[D(11042.0),c.obj(&[(S("name"),S("SCIMITAR ELITE WIRELESS SE")),
(S("dpiMin"),D(100.0)),
(S("dpiMax"),D(33000.0)),
(S("commandUsage"),D(1.0)),
(S("extraProperties"),c.list(&[S("brightness"),S("angleSnapping"),S("dpiStage"),S("liftOffDistance")])),
(S("onboardProfileFs"),B(true)),
(S("profileLayout"),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_SCIMITAR_SE_PROFILE_LAYOUT")?),
(S("resourceAccess"),c.obj(&[(S("handle"),D(0.0)),
(S("softwareMode"),B(true))]))])])])])?);
c.define("m_corsair_bragi","CORSAIR_BRAGI_RECEIVERS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(7014.0),S("IRONCLAW RGB WIRELESS receiver")]),c.list(&[D(7132.0),S("SLIPSTREAM WIRELESS USB Receiver")]),c.list(&[D(11008.0),S("SLIPSTREAM WIRELESS USB Receiver")])])])?);
c.define("m_corsair_bragi","CORSAIR_BRAGI_PRODUCT_IDS",c.list(&{let mut v_v_40=Vec::new();v_v_40.extend(c.items(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MICE")?,S("keys"),&[])?)?);v_v_40.extend(c.items(c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_RECEIVERS")?,S("keys"),&[])?)?);v_v_40}));
c.define("m_corsair_bragi","corsairBragiEncode",c.obj(&[(S("get"),c.func(v_callback_41,false,Some(this),&[])),
(S("setDpi"),c.func(v_callback_46,false,Some(this),&[])),
(S("setPollingRate"),c.func(v_callback_53,false,Some(this),&[])),
(S("setBrightness"),c.func(v_callback_59,false,Some(this),&[])),
(S("setAngleSnapping"),c.func(v_callback_65,false,Some(this),&[])),
(S("setLiftOffDistance"),c.func(v_callback_70,false,Some(this),&[])),
(S("setDpiStage"),c.func(v_callback_76,false,Some(this),&[])),
(S("setMode"),c.func(v_callback_81,false,Some(this),&[])),
(S("openHandle"),c.func(v_callback_86,false,Some(this),&[])),
(S("probeHandle"),c.func(v_callback_92,false,Some(this),&[])),
(S("readHandle"),c.func(v_callback_97,false,Some(this),&[])),
(S("writeHandle"),c.func(v_callback_102,false,Some(this),&[])),
(S("profileSettingValues"),c.func(v_callback_117,false,Some(this),&[])),
(S("nextProfileRevision"),c.func(v_callback_129,false,Some(this),&[])),
(S("closeHandle"),c.func(v_callback_133,false,Some(this),&[])),
(S("lightingLayer"),c.func(v_callback_138,false,Some(this),&[])),
(S("directRgbFrame"),c.func(v_callback_153,false,Some(this),&[])),
(S("upsertProfileSetting"),c.func(v_callback_163,false,Some(this),&[])),
(S("rgb24Value"),c.func(v_callback_178,false,Some(this),&[])),
(S("removeProfileSetting"),c.func(v_callback_184,false,Some(this),&[]))]));
c.define("m_corsair_bragi","corsairBragiDecode",c.obj(&[(S("reply"),c.func(v_callback_199,false,Some(this),&[])),
(S("firmware"),c.func(v_callback_201,false,Some(this),&[])),
(S("pollingRateHz"),c.func(v_callback_203,false,Some(this),&[])),
(S("batteryPercent"),c.func(v_callback_205,false,Some(this),&[])),
(S("brightnessPercent"),c.func(v_callback_207,false,Some(this),&[])),
(S("angleSnapping"),c.func(v_callback_209,false,Some(this),&[])),
(S("liftOffDistance"),c.func(v_callback_211,false,Some(this),&[])),
(S("handleSize"),c.func(v_callback_213,false,Some(this),&[])),
(S("profileList"),c.func(v_callback_215,false,Some(this),&[])),
(S("profileHeader"),c.func(v_callback_221,false,Some(this),&[])),
(S("lightingList"),c.func(v_callback_233,false,Some(this),&[])),
(S("lightingLayer"),c.func(v_callback_241,false,Some(this),&[])),
(S("profileSettings"),c.func(v_callback_256,false,Some(this),&[])),
(S("batteryState"),c.func(v_callback_280,false,Some(this),&[])),
(S("slots"),c.func(v_callback_282,false,Some(this),&[]))]));
Ok(U)
}
// corsairBragiPacketOfSize @ 222
fn v_corsairBragiPacketOfSize_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_size_2=Cell::new(U);
let v_slot_3=Cell::new(U);
let v_command_4=Cell::new(U);
let v_property_5=Cell::new(U);
let v_value_6=Cell::new(U);
store(&v_size_2,arg(args,0));
store(&v_slot_3,arg(args,1));
store(&v_command_4,arg(args,2));
store(&v_property_5,arg(args,3));
store(&v_value_6,c.list(args.get(4..).unwrap_or_default()));
{
let v_packet_7=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_3.get()])?));if !c.truth(left){B(c.cmp(v_slot_3.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_3.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAX_SLOT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair Bragi slot must be 0–"),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAX_SLOT")?,S(".")])])?);
}}
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_size_2.get()])?));if !c.truth(left){B(c.cmp(v_size_2.get(),c.add(D(4.0),c.get(v_value_6.get(),S("length"))?))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi packet size is too small for the request.")])?);}
store(&v_packet_7,c.new_(c.global("Uint8Array"),&[v_size_2.get()])?);
let _=c.method(v_packet_7.get(),S("set"),&[c.list(&{let mut v_v_8=Vec::new();v_v_8.push(D((c.int(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAGIC")?)|c.int(v_slot_3.get()))as f64));v_v_8.push(v_command_4.get());v_v_8.push(v_property_5.get());v_v_8.push(D(0.0));v_v_8.extend(c.items(v_value_6.get())?);v_v_8})])?;
return Ok(v_packet_7.get());
}
Ok(U)
}
// corsairBragiPacket @ 233
fn v_corsairBragiPacket_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_10=Cell::new(U);
let v_command_11=Cell::new(U);
let v_property_12=Cell::new(U);
let v_value_13=Cell::new(U);
store(&v_slot_10,arg(args,0));
store(&v_command_11,arg(args,1));
store(&v_property_12,arg(args,2));
store(&v_value_13,c.list(args.get(3..).unwrap_or_default()));
{

return Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&{let mut v_v_14=Vec::new();v_v_14.push(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?);v_v_14.push(v_slot_10.get());v_v_14.push(v_command_11.get());v_v_14.push(v_property_12.get());v_v_14.extend(c.items(v_value_13.get())?);v_v_14})?);
}
Ok(U)
}
// pollingValue @ 237
fn v_pollingValue_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_16=Cell::new(U);
store(&v_hz_16,arg(args,0));
{

{'v_loop_17: for elem in c.items(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_POLLING_RATES")?)?{c.step()?;let v_value_18=Cell::new(U);
let v_rate_19=Cell::new(U);let v_v_20=elem;store(&v_value_18,c.get(v_v_20,D(0.0))?);store(&v_rate_19,c.get(v_v_20,D(1.0))?);'v_loop_17_next: {if c.truth(B(c.eq(v_rate_19.get(),v_hz_16.get()))){return Ok(v_value_18.get());}}}}
return Ok(Null);
}
Ok(U)
}
// corsairBragiHandlePacket @ 506
fn v_corsairBragiHandlePacket_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_size_22=Cell::new(U);
let v_slot_23=Cell::new(U);
let v_command_24=Cell::new(U);
let v_args_25=Cell::new(U);
store(&v_size_22,arg(args,0));
store(&v_slot_23,arg(args,1));
store(&v_command_24,arg(args,2));
store(&v_args_25,c.list(args.get(3..).unwrap_or_default()));
{
let v_packet_26=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_23.get()])?));if !c.truth(left){B(c.cmp(v_slot_23.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_23.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAX_SLOT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair Bragi slot must be 0–"),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAX_SLOT")?,S(".")])])?);
}}
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_size_22.get()])?));if !c.truth(left){B(c.cmp(v_size_22.get(),c.add(D(2.0),c.get(v_args_25.get(),S("length"))?))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi packet size is too small for the request.")])?);}
store(&v_packet_26,c.new_(c.global("Uint8Array"),&[v_size_22.get()])?);
let _=c.method(v_packet_26.get(),S("set"),&[c.list(&{let mut v_v_27=Vec::new();v_v_27.push(D((c.int(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAGIC")?)|c.int(v_slot_23.get()))as f64));v_v_27.push(v_command_24.get());v_v_27.extend(c.items(v_args_25.get())?);v_v_27})])?;
return Ok(v_packet_26.get());
}
Ok(U)
}
// corsairBragiIsReplyTo @ 517
fn v_corsairBragiIsReplyTo_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_29=Cell::new(U);
let v_reply_30=Cell::new(U);
store(&v_request_29,arg(args,0));
store(&v_reply_30,arg(args,1));
{

return Ok({let left={let left=B(c.cmp(c.get(v_reply_30.get(),S("length"))?,D(3.0))>=0.0);if c.truth(left){B(c.eq(D((c.int(c.get(v_reply_30.get(),D(0.0))?)&c.int(D(7.0)))as f64),D((c.int(c.get(v_request_29.get(),D(0.0))?)&c.int(D(7.0)))as f64)))}else{left}};if c.truth(left){B(c.eq(c.get(v_reply_30.get(),D(1.0))?,c.get(v_request_29.get(),D(1.0))?))}else{left}});
}
Ok(U)
}
// corsairBragiStatusText @ 520
fn v_corsairBragiStatusText_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_status_32=Cell::new(U);
store(&v_status_32,arg(args,0));
{

'v_switch_33:{let disc=v_status_32.get();let start=if c.eq(disc,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_STATUS")?,S("invalidValue"))?){0}else if c.eq(disc,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_STATUS")?,S("failed"))?){1}else if c.eq(disc,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_STATUS")?,S("unsupported"))?){2}else {3};if start<=0 {return Ok(S("invalid value"));}
if start<=1 {return Ok(S("failed"));}
if start<=2 {return Ok(S("not supported"));}
if start<=3 {return Ok(c.concat(&[S("error 0x"),c.method(c.method(v_status_32.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));}}
}
Ok(U)
}
// rgb24Hex @ 681
fn v_rgb24Hex_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_35=Cell::new(U);
store(&v_value_35,arg(args,0));
{

return Ok(c.concat(&[S("#"),c.method(c.method(D((c.int(v_value_35.get())&c.int(D(16777215.0)))as f64),S("toString"),&[D(16.0)])?,S("padStart"),&[D(6.0),S("0")])?,S("")]));
}
Ok(U)
}
// parseRgbHex @ 684
fn v_parseRgbHex_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_37=Cell::new(U);
store(&v_color_37,arg(args,0));
{
let v_match_38=Cell::new(U);
let v_value_39=Cell::new(U);
store(&v_match_38,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_color_37.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_38.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair Bragi colour must be #rrggbb, got \""),v_color_37.get(),S("\".")])])?);}
store(&v_value_39,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_38.get(),D(1.0))?,D(16.0)])?);
return Ok(c.list(&[D((c.int(D((c.int(v_value_39.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_value_39.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_39.get())&c.int(D(255.0)))as f64)]));
}
Ok(U)
}
// callback @ 249
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_42=Cell::new(U);
let v_property_43=Cell::new(U);
let v_size_44=Cell::new(U);
store(&v_slot_42,arg(args,0));
store(&v_property_43,arg(args,1));
let v_v_45=arg(args,2);store(&v_size_44,if v_v_45.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_45});
Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&[v_size_44.get(),v_slot_42.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("get"))?,v_property_43.get()])?)
}
// callback @ 256
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_47=Cell::new(U);
let v_axis_48=Cell::new(U);
let v_dpi_49=Cell::new(U);
let v_size_50=Cell::new(U);
store(&v_slot_47,arg(args,0));
store(&v_axis_48,arg(args,1));
store(&v_dpi_49,arg(args,2));
let v_v_51=arg(args,3);store(&v_size_50,if v_v_51.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_51});
{
let v_property_52=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_49.get()])?));if !c.truth(left){B(c.cmp(v_dpi_49.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_49.get(),D(65535.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi DPI must be an integer from 1 to 65535.")])?);}
store(&v_property_52,{if c.truth(B(c.eq(v_axis_48.get(),S("x")))){c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiX"))?}else{c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiY"))?}});
return Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&[v_size_50.get(),v_slot_47.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("set"))?,v_property_52.get(),D((c.int(v_dpi_49.get())&c.int(D(255.0)))as f64),D((c.int(v_dpi_49.get())>>(c.int(D(8.0))&31))as f64)])?);
}
Ok(U)
}
// callback @ 266
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_54=Cell::new(U);
let v_hz_55=Cell::new(U);
let v_size_56=Cell::new(U);
store(&v_slot_54,arg(args,0));
store(&v_hz_55,arg(args,1));
let v_v_57=arg(args,2);store(&v_size_56,if v_v_57.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_57});
{
let v_value_58=Cell::new(U);
store(&v_value_58,c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"pollingValue")?,U,&[v_hz_55.get()])?);
if c.truth(B(c.eq(v_value_58.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair Bragi has no polling value for "),v_hz_55.get(),S(" Hz.")])])?);}
return Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&[v_size_56.get(),v_slot_54.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("pollingRate"))?,v_value_58.get(),D(0.0)])?);
}
Ok(U)
}
// callback @ 273
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_60=Cell::new(U);
let v_percent_61=Cell::new(U);
let v_size_62=Cell::new(U);
store(&v_slot_60,arg(args,0));
store(&v_percent_61,arg(args,1));
let v_v_63=arg(args,2);store(&v_size_62,if v_v_63.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_63});
{
let v_value_64=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_percent_61.get()])?));if !c.truth(left){B(c.cmp(v_percent_61.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_percent_61.get(),D(100.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi brightness must be 0–100 %.")])?);}
store(&v_value_64,c.method(c.global("Math"),S("round"),&[D(c.num(v_percent_61.get())*c.num(D(10.0)))])?);
return Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&[v_size_62.get(),v_slot_60.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("brightness"))?,D((c.int(v_value_64.get())&c.int(D(255.0)))as f64),D((c.int(v_value_64.get())>>(c.int(D(8.0))&31))as f64)])?);
}
Ok(U)
}
// callback @ 280
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_66=Cell::new(U);
let v_enabled_67=Cell::new(U);
let v_size_68=Cell::new(U);
store(&v_slot_66,arg(args,0));
store(&v_enabled_67,arg(args,1));
let v_v_69=arg(args,2);store(&v_size_68,if v_v_69.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_69});
Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&[v_size_68.get(),v_slot_66.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("angleSnapping"))?,{if c.truth(v_enabled_67.get()){D(1.0)}else{D(0.0)}},D(0.0)])?)
}
// callback @ 282
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_71=Cell::new(U);
let v_level_72=Cell::new(U);
let v_size_73=Cell::new(U);
store(&v_slot_71,arg(args,0));
store(&v_level_72,arg(args,1));
let v_v_74=arg(args,2);store(&v_size_73,if v_v_74.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_74});
{
let v_raw_75=Cell::new(U);
store(&v_raw_75,{if c.truth(c.method(c.global("Object"),S("hasOwn"),&[c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIFT_OFF_LEVELS")?,v_level_72.get()])?){c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIFT_OFF_LEVELS")?,v_level_72.get())?}else{U}});
if c.truth({let left={let left=B(!c.eq(v_raw_75.get(),D(2.0)));if c.truth(left){B(!c.eq(v_raw_75.get(),D(3.0)))}else{left}};if c.truth(left){B(!c.eq(v_raw_75.get(),D(4.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair Bragi lift-off distance must be Low, Medium, or High.")])])?);}
return Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&[v_size_73.get(),v_slot_71.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("liftOffDistance"))?,v_raw_75.get(),D(0.0)])?);
}
Ok(U)
}
// callback @ 289
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_77=Cell::new(U);
let v_stage_78=Cell::new(U);
let v_size_79=Cell::new(U);
store(&v_slot_77,arg(args,0));
store(&v_stage_78,arg(args,1));
let v_v_80=arg(args,2);store(&v_size_79,if v_v_80.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_80});
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_78.get()])?));if !c.truth(left){B(c.cmp(v_stage_78.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_78.get(),D(255.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi DPI stage must be 0–255.")])?);}
return Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&[v_size_79.get(),v_slot_77.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiStage"))?,v_stage_78.get(),D(0.0)])?);
}
Ok(U)
}
// callback @ 295
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_82=Cell::new(U);
let v_mode_83=Cell::new(U);
let v_size_84=Cell::new(U);
store(&v_slot_82,arg(args,0));
store(&v_mode_83,arg(args,1));
let v_v_85=arg(args,2);store(&v_size_84,if v_v_85.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_85});
Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiPacketOfSize")?,U,&[v_size_84.get(),v_slot_82.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("set"))?,c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("mode"))?,v_mode_83.get(),D(0.0)])?)
}
// callback @ 297
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_87=Cell::new(U);
let v_handle_88=Cell::new(U);
let v_resourceId_89=Cell::new(U);
let v_size_90=Cell::new(U);
store(&v_slot_87,arg(args,0));
store(&v_handle_88,arg(args,1));
store(&v_resourceId_89,arg(args,2));
let v_v_91=arg(args,3);store(&v_size_90,if v_v_91.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_91});
Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiHandlePacket")?,U,&[v_size_90.get(),v_slot_87.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("openHandle"))?,v_handle_88.get(),D((c.int(v_resourceId_89.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_resourceId_89.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])?)
}
// callback @ 299
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_93=Cell::new(U);
let v_handle_94=Cell::new(U);
let v_size_95=Cell::new(U);
store(&v_slot_93,arg(args,0));
store(&v_handle_94,arg(args,1));
let v_v_96=arg(args,2);store(&v_size_95,if v_v_96.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_96});
Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiHandlePacket")?,U,&[v_size_95.get(),v_slot_93.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("probeHandle"))?,v_handle_94.get()])?)
}
// callback @ 301
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_98=Cell::new(U);
let v_handle_99=Cell::new(U);
let v_size_100=Cell::new(U);
store(&v_slot_98,arg(args,0));
store(&v_handle_99,arg(args,1));
let v_v_101=arg(args,2);store(&v_size_100,if v_v_101.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_101});
Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiHandlePacket")?,U,&[v_size_100.get(),v_slot_98.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("readData"))?,v_handle_99.get()])?)
}
// callback @ 307
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_103=Cell::new(U);
let v_handle_104=Cell::new(U);
let v_data_105=Cell::new(U);
let v_size_106=Cell::new(U);
store(&v_slot_103,arg(args,0));
store(&v_handle_104,arg(args,1));
store(&v_data_105,arg(args,2));
let v_v_107=arg(args,3);store(&v_size_106,if v_v_107.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_107});
{
let v_firstCap_108=Cell::new(U);
let v_contCap_109=Cell::new(U);
let v_packets_110=Cell::new(U);
let v_first_111=Cell::new(U);
let v_len_112=Cell::new(U);
let v_firstChunk_113=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_slot_103.get()])?));if !c.truth(left){B(c.cmp(v_slot_103.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_slot_103.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAX_SLOT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair Bragi slot must be 0–"),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAX_SLOT")?,S(".")])])?);
}}
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_size_106.get()])?));if !c.truth(left){B(c.cmp(v_size_106.get(),D(8.0))<0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi packet size must be at least 8 bytes.")])?);}
store(&v_firstCap_108,D(c.num(v_size_106.get())-c.num(D(7.0))));
store(&v_contCap_109,D(c.num(v_size_106.get())-c.num(D(3.0))));
store(&v_packets_110,c.list(&[]));
store(&v_first_111,c.new_(c.global("Uint8Array"),&[v_size_106.get()])?);
store(&v_len_112,c.get(v_data_105.get(),S("length"))?);
let _=c.method(v_first_111.get(),S("set"),&[c.list(&[D((c.int(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAGIC")?)|c.int(v_slot_103.get()))as f64),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("writeData"))?,v_handle_104.get(),D((c.int(v_len_112.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_len_112.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_len_112.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(D(((c.int(v_len_112.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64)])])?;
store(&v_firstChunk_113,c.method(v_data_105.get(),S("subarray"),&[D(0.0),v_firstCap_108.get()])?);
let _=c.method(v_first_111.get(),S("set"),&[v_firstChunk_113.get(),D(7.0)])?;
let _=c.method(v_packets_110.get(),S("push"),&[v_first_111.get()])?;
{let v_offset_115=Cell::new(U);store(&v_offset_115,c.get(v_firstChunk_113.get(),S("length"))?);'v_loop_114: while c.truth(B(c.cmp(v_offset_115.get(),c.get(v_data_105.get(),S("length"))?)<0.0)){c.step()?;'v_loop_114_next: {{
let v_next_116=Cell::new(U);
store(&v_next_116,c.new_(c.global("Uint8Array"),&[v_size_106.get()])?);
let _=c.method(v_next_116.get(),S("set"),&[c.list(&[D((c.int(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAGIC")?)|c.int(v_slot_103.get()))as f64),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("continueWrite"))?,v_handle_104.get()])])?;
let _=c.method(v_next_116.get(),S("set"),&[c.method(v_data_105.get(),S("subarray"),&[v_offset_115.get(),c.add(v_offset_115.get(),v_contCap_109.get())])?,D(3.0)])?;
let _=c.method(v_packets_110.get(),S("push"),&[v_next_116.get()])?;
}}let _={let old=v_offset_115.get();let new=c.add(old,v_contCap_109.get());store(&v_offset_115,new);new};}}
return Ok(v_packets_110.get());
}
Ok(U)
}
// callback @ 339
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_118=Cell::new(U);
let v_ids_119=Cell::new(U);
let v_value_120=Cell::new(U);
store(&v_data_118,arg(args,0));
store(&v_ids_119,arg(args,1));
store(&v_value_120,arg(args,2));
{
let v_next_121=Cell::new(U);
let v_view_122=Cell::new(U);
let v_count_123=Cell::new(U);
store(&v_next_121,c.new_(c.global("Uint8Array"),&[v_data_118.get()])?);
store(&v_view_122,c.new_(c.global("DataView"),&[c.get(v_next_121.get(),S("buffer"))?])?);
if c.truth({let left=B(c.cmp(c.get(v_data_118.get(),S("length"))?,D(4.0))<0.0);if !c.truth(left){B(!c.eq(c.method(v_view_122.get(),S("getUint16"),&[D(0.0),B(true)])?,c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_SETTINGS_MAGIC")?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Not a Corsair Bragi settings table.")])?);
}}
store(&v_count_123,c.method(v_view_122.get(),S("getUint16"),&[D(2.0),B(true)])?);
{'v_loop_124: for elem in c.items(v_ids_119.get())?{c.step()?;let v_id_125=Cell::new(U);store(&v_id_125,elem);'v_loop_124_next: {{
let v_found_126=Cell::new(U);
store(&v_found_126,B(false));
{let v_i_128=Cell::new(U);store(&v_i_128,D(0.0));'v_loop_127: while c.truth({let left=B(c.cmp(v_i_128.get(),v_count_123.get())<0.0);if c.truth(left){B(c.cmp(c.add(D(4.0),D(c.num(c.add(v_i_128.get(),D(1.0)))*c.num(D(6.0)))),c.get(v_data_118.get(),S("length"))?)<=0.0)}else{left}}){c.step()?;'v_loop_127_next: {{

if c.truth(B(!c.eq(c.method(v_view_122.get(),S("getUint16"),&[c.add(D(4.0),D(c.num(v_i_128.get())*c.num(D(6.0)))),B(true)])?,v_id_125.get()))){break 'v_loop_127_next;}
let _=c.method(v_view_122.get(),S("setUint32"),&[c.add(c.add(D(4.0),D(c.num(v_i_128.get())*c.num(D(6.0)))),D(2.0)),v_value_120.get(),B(true)])?;
let _={store(&v_found_126,B(true))};
}}let _={let old=v_i_128.get();let new=c.add(old,D(1.0));store(&v_i_128,new);new};}}
if c.truth(B(!c.truth(v_found_126.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Corsair Bragi settings table has no setting 0x"),c.method(v_id_125.get(),S("toString"),&[D(16.0)])?,S(".")])])?);}
}}}}
return Ok(v_next_121.get());
}
Ok(U)
}
// callback @ 360
fn v_callback_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_header_130=Cell::new(U);
store(&v_header_130,arg(args,0));
{
let v_next_131=Cell::new(U);
let v_view_132=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_header_130.get(),S("length"))?,D(4.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi profile header is too short.")])?);}
store(&v_next_131,c.new_(c.global("Uint8Array"),&[v_header_130.get()])?);
store(&v_view_132,c.new_(c.global("DataView"),&[c.get(v_next_131.get(),S("buffer"))?])?);
let _=c.method(v_view_132.get(),S("setUint16"),&[D(2.0),c.add(D(c.num(c.method(v_view_132.get(),S("getUint16"),&[D(2.0),B(true)])?)%c.num(D(65535.0))),D(1.0)),B(true)])?;
return Ok(v_next_131.get());
}
Ok(U)
}
// callback @ 369
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_slot_134=Cell::new(U);
let v_handle_135=Cell::new(U);
let v_size_136=Cell::new(U);
store(&v_slot_134,arg(args,0));
store(&v_handle_135,arg(args,1));
let v_v_137=arg(args,2);store(&v_size_136,if v_v_137.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PACKET_SIZE")?}else{v_v_137});
Ok(c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"corsairBragiHandlePacket")?,U,&[v_size_136.get(),v_slot_134.get(),c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_COMMAND")?,S("closeHandle"))?,D(1.0),v_handle_135.get()])?)
}
// callback @ 376
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_id_143=Cell::new(U);
let v_idx_144=Cell::new(U);
let v_arr_145=Cell::new(U);
store(&v_id_143,arg(args,0));
store(&v_idx_144,arg(args,1));
store(&v_arr_145,arg(args,2));
Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_id_143.get()])?;if c.truth(left){B(c.cmp(v_id_143.get(),D(0.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_id_143.get(),D(255.0))<=0.0)}else{left}};if c.truth(left){B(c.eq(c.method(v_arr_145.get(),S("indexOf"),&[v_id_143.get()])?,v_idx_144.get()))}else{left}})
}
// callback @ 375
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_139=Cell::new(U);
store(&v_layer_139,arg(args,0));
{
let v_zones_140=Cell::new(U);
let v_direction_141=Cell::new(U);
store(&v_zones_140,c.method(c.get(v_layer_139.get(),S("zones"))?,S("filter"),&[c.func(v_callback_142,false,Some(this),&[])])?);
if c.truth(B(c.cmp(c.get(v_zones_140.get(),S("length"))?,D(255.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi lighting layer supports at most 255 zones.")])?);}
if c.truth(B(c.eq(c.get(v_layer_139.get(),S("kind"))?,S("static")))){{
let v_r_146=Cell::new(U);
let v_g_147=Cell::new(U);
let v_b_148=Cell::new(U);
let v_opacity_149=Cell::new(U);
let v_v_150=c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"parseRgbHex")?,U,&[c.get(v_layer_139.get(),S("color"))?])?;store(&v_r_146,c.get(v_v_150,D(0.0))?);store(&v_g_147,c.get(v_v_150,D(1.0))?);store(&v_b_148,c.get(v_v_150,D(2.0))?);
store(&v_opacity_149,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(100.0),c.method(c.global("Math"),S("round"),&[c.get(v_layer_139.get(),S("opacity"))?])?])?])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_151=Vec::new();v_v_151.push(D((c.int(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_STATIC_MAGIC")?)&c.int(D(255.0)))as f64));v_v_151.push(D((c.int(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_STATIC_MAGIC")?)>>(c.int(D(8.0))&31))as f64));v_v_151.push(D(1.0));v_v_151.push(D(0.0));v_v_151.push(D(0.0));v_v_151.push(D(0.0));v_v_151.push(D(1.0));v_v_151.push(v_opacity_149.get());v_v_151.push(v_b_148.get());v_v_151.push(v_g_147.get());v_v_151.push(v_r_146.get());v_v_151.push(c.get(v_zones_140.get(),S("length"))?);v_v_151.extend(c.items(v_zones_140.get())?);v_v_151})])?);
}}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.get(v_layer_139.get(),S("speed"))?])?));if !c.truth(left){B(c.cmp(c.get(v_layer_139.get(),S("speed"))?,D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.get(v_layer_139.get(),S("speed"))?,D(3.0))>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Corsair Bragi spectrum speed must be 1, 2, or 3.")])?);
}}
store(&v_direction_141,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(255.0),c.method(c.global("Math"),S("round"),&[c.get(v_layer_139.get(),S("direction"))?])?])?])?);
return Ok(c.new_(c.global("Uint8Array"),&[c.list(&{let mut v_v_152=Vec::new();v_v_152.push(D((c.int(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_SPECTRUM_MAGIC")?)&c.int(D(255.0)))as f64));v_v_152.push(D((c.int(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_SPECTRUM_MAGIC")?)>>(c.int(D(8.0))&31))as f64));v_v_152.push(c.get(v_layer_139.get(),S("speed"))?);v_v_152.push(v_direction_141.get());v_v_152.push(D(0.0));v_v_152.push(D(0.0));v_v_152.push(D(0.0));v_v_152.push(c.get(v_zones_140.get(),S("length"))?);v_v_152.extend(c.items(v_zones_140.get())?);v_v_152})])?);
}
Ok(U)
}
// callback @ 412
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_colors_154=Cell::new(U);
store(&v_colors_154,arg(args,0));
{
let v_count_155=Cell::new(U);
let v_frame_156=Cell::new(U);
store(&v_count_155,c.get(v_colors_154.get(),S("length"))?);
store(&v_frame_156,c.new_(c.global("Uint8Array"),&[D(c.num(v_count_155.get())*c.num(D(3.0)))])?);
{let v_i_158=Cell::new(U);store(&v_i_158,D(0.0));'v_loop_157: while c.truth(B(c.cmp(v_i_158.get(),v_count_155.get())<0.0)){c.step()?;'v_loop_157_next: {{
let v_r_159=Cell::new(U);
let v_g_160=Cell::new(U);
let v_b_161=Cell::new(U);
let v_v_162=c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"parseRgbHex")?,U,&[c.get(v_colors_154.get(),v_i_158.get())?])?;store(&v_r_159,c.get(v_v_162,D(0.0))?);store(&v_g_160,c.get(v_v_162,D(1.0))?);store(&v_b_161,c.get(v_v_162,D(2.0))?);
let _={let obj=v_frame_156.get();let key=v_i_158.get();c.set(obj,key,v_r_159.get())?};
let _={let obj=v_frame_156.get();let key=c.add(v_count_155.get(),v_i_158.get());c.set(obj,key,v_g_160.get())?};
let _={let obj=v_frame_156.get();let key=c.add(D(c.num(v_count_155.get())*c.num(D(2.0))),v_i_158.get());c.set(obj,key,v_b_161.get())?};
}}let _={let old=v_i_158.get();let new=c.add(old,D(1.0));store(&v_i_158,new);new};}}
return Ok(v_frame_156.get());
}
Ok(U)
}
// callback @ 427
fn v_callback_163(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_164=Cell::new(U);
let v_settingId_165=Cell::new(U);
let v_value_166=Cell::new(U);
store(&v_data_164,arg(args,0));
store(&v_settingId_165,arg(args,1));
store(&v_value_166,arg(args,2));
{
let v_magic_167=Cell::new(U);
let v_count_168=Cell::new(U);
let v_u32_169=Cell::new(U);
let v_out_170=Cell::new(U);
let v_appended_171=Cell::new(U);
let v_nextCount_172=Cell::new(U);
let v_tail_173=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_164.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_magic_167,D((c.int(c.get(v_data_164.get(),D(0.0))?)|c.int(D((c.int(c.get(v_data_164.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(!c.eq(v_magic_167.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_SETTINGS_MAGIC")?))){return Ok(Null);}
store(&v_count_168,D((c.int(c.get(v_data_164.get(),D(2.0))?)|c.int(D((c.int(c.get(v_data_164.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.cmp(c.add(D(4.0),D(c.num(v_count_168.get())*c.num(D(6.0)))),c.get(v_data_164.get(),S("length"))?)>0.0)){return Ok(Null);}
store(&v_u32_169,D(((c.int(v_value_166.get())as u32)>>(c.int(D(0.0))&31))as f64));
store(&v_out_170,c.new_(c.global("Uint8Array"),&[v_data_164.get()])?);
{let v_i_175=Cell::new(U);store(&v_i_175,D(0.0));'v_loop_174: while c.truth(B(c.cmp(v_i_175.get(),v_count_168.get())<0.0)){c.step()?;'v_loop_174_next: {{
let v_off_176=Cell::new(U);
let v_id_177=Cell::new(U);
store(&v_off_176,c.add(D(4.0),D(c.num(v_i_175.get())*c.num(D(6.0)))));
store(&v_id_177,D((c.int(c.get(v_out_170.get(),v_off_176.get())?)|c.int(D((c.int(c.get(v_out_170.get(),c.add(v_off_176.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.eq(v_id_177.get(),v_settingId_165.get()))){{

let _={let obj=v_out_170.get();let key=c.add(v_off_176.get(),D(2.0));c.set(obj,key,D((c.int(v_u32_169.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_170.get();let key=c.add(v_off_176.get(),D(3.0));c.set(obj,key,D((c.int(D((c.int(v_u32_169.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_170.get();let key=c.add(v_off_176.get(),D(4.0));c.set(obj,key,D((c.int(D((c.int(v_u32_169.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_out_170.get();let key=c.add(v_off_176.get(),D(5.0));c.set(obj,key,D((c.int(D(((c.int(v_u32_169.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64))?};
return Ok(v_out_170.get());
}}
}}let _={let old=v_i_175.get();let new=c.add(old,D(1.0));store(&v_i_175,new);new};}}
if c.truth(B(c.cmp(v_count_168.get(),D(65535.0))>=0.0)){return Ok(Null);}
store(&v_appended_171,c.new_(c.global("Uint8Array"),&[c.add(D(4.0),D(c.num(c.add(v_count_168.get(),D(1.0)))*c.num(D(6.0))))])?);
let _=c.method(v_appended_171.get(),S("set"),&[c.method(v_data_164.get(),S("subarray"),&[D(0.0),c.add(D(4.0),D(c.num(v_count_168.get())*c.num(D(6.0))))])?,D(0.0)])?;
store(&v_nextCount_172,c.add(v_count_168.get(),D(1.0)));
let _={let obj=v_appended_171.get();let key=D(2.0);c.set(obj,key,D((c.int(v_nextCount_172.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_appended_171.get();let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(v_nextCount_172.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
store(&v_tail_173,c.add(D(4.0),D(c.num(v_count_168.get())*c.num(D(6.0)))));
let _={let obj=v_appended_171.get();let key=v_tail_173.get();c.set(obj,key,D((c.int(v_settingId_165.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_appended_171.get();let key=c.add(v_tail_173.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_settingId_165.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_appended_171.get();let key=c.add(v_tail_173.get(),D(2.0));c.set(obj,key,D((c.int(v_u32_169.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_appended_171.get();let key=c.add(v_tail_173.get(),D(3.0));c.set(obj,key,D((c.int(D((c.int(v_u32_169.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_appended_171.get();let key=c.add(v_tail_173.get(),D(4.0));c.set(obj,key,D((c.int(D((c.int(v_u32_169.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _={let obj=v_appended_171.get();let key=c.add(v_tail_173.get(),D(5.0));c.set(obj,key,D((c.int(D(((c.int(v_u32_169.get())as u32)>>(c.int(D(24.0))&31))as f64))&c.int(D(255.0)))as f64))?};
return Ok(v_appended_171.get());
}
Ok(U)
}
// callback @ 466
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_179=Cell::new(U);
store(&v_color_179,arg(args,0));
{
let v_r_180=Cell::new(U);
let v_g_181=Cell::new(U);
let v_b_182=Cell::new(U);
let v_v_183=c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"parseRgbHex")?,U,&[v_color_179.get()])?;store(&v_r_180,c.get(v_v_183,D(0.0))?);store(&v_g_181,c.get(v_v_183,D(1.0))?);store(&v_b_182,c.get(v_v_183,D(2.0))?);
return Ok(D(((c.int(D((c.int(D((c.int(D((c.int(v_r_180.get())<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(v_g_181.get())<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(v_b_182.get()))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
}
Ok(U)
}
// callback @ 502
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_out_191=caps[0];
let v_entry_197=Cell::new(U);
let v_index_198=Cell::new(U);
store(&v_entry_197,arg(args,0));
store(&v_index_198,arg(args,1));
Ok(c.method(c.val(v_out_191),S("set"),&[v_entry_197.get(),c.add(D(4.0),D(c.num(v_index_198.get())*c.num(D(6.0))))])?)
}
// callback @ 475
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_185=Cell::new(U);
let v_settingId_186=Cell::new(U);
store(&v_data_185,arg(args,0));
store(&v_settingId_186,arg(args,1));
{
let v_magic_187=Cell::new(U);
let v_count_188=Cell::new(U);
let v_kept_189=Cell::new(U);
let v_removed_190=Cell::new(U);
let v_out_191=c.slot(U);
if c.truth(B(c.cmp(c.get(v_data_185.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_magic_187,D((c.int(c.get(v_data_185.get(),D(0.0))?)|c.int(D((c.int(c.get(v_data_185.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(!c.eq(v_magic_187.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_SETTINGS_MAGIC")?))){return Ok(Null);}
store(&v_count_188,D((c.int(c.get(v_data_185.get(),D(2.0))?)|c.int(D((c.int(c.get(v_data_185.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.cmp(c.add(D(4.0),D(c.num(v_count_188.get())*c.num(D(6.0)))),c.get(v_data_185.get(),S("length"))?)>0.0)){return Ok(Null);}
store(&v_kept_189,c.list(&[]));
store(&v_removed_190,B(false));
{let v_i_193=Cell::new(U);store(&v_i_193,D(0.0));'v_loop_192: while c.truth(B(c.cmp(v_i_193.get(),v_count_188.get())<0.0)){c.step()?;'v_loop_192_next: {{
let v_off_194=Cell::new(U);
let v_id_195=Cell::new(U);
store(&v_off_194,c.add(D(4.0),D(c.num(v_i_193.get())*c.num(D(6.0)))));
store(&v_id_195,D((c.int(c.get(v_data_185.get(),v_off_194.get())?)|c.int(D((c.int(c.get(v_data_185.get(),c.add(v_off_194.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.eq(v_id_195.get(),v_settingId_186.get()))){{

let _={store(&v_removed_190,B(true))};
break 'v_loop_192_next;
}}
let _=c.method(v_kept_189.get(),S("push"),&[c.method(v_data_185.get(),S("subarray"),&[v_off_194.get(),c.add(v_off_194.get(),D(6.0))])?])?;
}}let _={let old=v_i_193.get();let new=c.add(old,D(1.0));store(&v_i_193,new);new};}}
if c.truth(B(!c.truth(v_removed_190.get()))){return Ok(Null);}
c.assign(v_out_191,c.new_(c.global("Uint8Array"),&[c.add(D(4.0),D(c.num(c.get(v_kept_189.get(),S("length"))?)*c.num(D(6.0))))])?);
let _={let obj=c.val(v_out_191);let key=D(0.0);c.set(obj,key,c.get(v_data_185.get(),D(0.0))?)?};
let _={let obj=c.val(v_out_191);let key=D(1.0);c.set(obj,key,c.get(v_data_185.get(),D(1.0))?)?};
let _={let obj=c.val(v_out_191);let key=D(2.0);c.set(obj,key,D((c.int(c.get(v_kept_189.get(),S("length"))?)&c.int(D(255.0)))as f64))?};
let _={let obj=c.val(v_out_191);let key=D(3.0);c.set(obj,key,D((c.int(D((c.int(c.get(v_kept_189.get(),S("length"))?)>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
let _=c.method(v_kept_189.get(),S("forEach"),&[c.func(v_callback_196,false,Some(this),&[v_out_191])])?;
return Ok(c.val(v_out_191));
}
Ok(U)
}
// callback @ 529
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_200=Cell::new(U);
store(&v_reply_200,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_reply_200.get(),S("length"))?,D(7.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi reply is shorter than 7 bytes.")])?);}
return Ok(c.obj(&[(S("slot"),D((c.int(c.get(v_reply_200.get(),D(0.0))?)&c.int(D(7.0)))as f64)),
(S("command"),c.get(v_reply_200.get(),D(1.0))?),
(S("status"),c.get(v_reply_200.get(),D(2.0))?),
(S("value"),D(((c.int(D((c.int(D((c.int(D((c.int(c.get(v_reply_200.get(),D(3.0))?)|c.int(D((c.int(c.get(v_reply_200.get(),D(4.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_reply_200.get(),D(5.0))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_reply_200.get(),D(6.0))?)<<(c.int(D(24.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64))]));
}
Ok(U)
}
// callback @ 540
fn v_callback_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_202=Cell::new(U);
store(&v_reply_202,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_reply_202.get(),S("length"))?,D(7.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi firmware reply is shorter than 7 bytes.")])?);}
return Ok(c.concat(&[S(""),c.get(v_reply_202.get(),D(3.0))?,S("."),c.get(v_reply_202.get(),D(4.0))?,S("."),D((c.int(c.get(v_reply_202.get(),D(5.0))?)|c.int(D((c.int(c.get(v_reply_202.get(),D(6.0))?)<<(c.int(D(8.0))&31))as f64)))as f64),S("")]));
}
Ok(U)
}
// callback @ 545
fn v_callback_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_204=Cell::new(U);
store(&v_value_204,arg(args,0));
Ok({let left=c.method(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_POLLING_RATES")?,S("get"),&[v_value_204.get()])?;if left.nil(){Null}else{left}})
}
// callback @ 547
fn v_callback_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_206=Cell::new(U);
store(&v_value_206,arg(args,0));
Ok({if c.truth(B(c.cmp(v_value_206.get(),D(1000.0))<=0.0)){c.method(c.global("Math"),S("round"),&[D(c.num(v_value_206.get())/c.num(D(10.0)))])?}else{Null}})
}
// callback @ 549
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_208=Cell::new(U);
store(&v_value_208,arg(args,0));
Ok({if c.truth(B(c.cmp(v_value_208.get(),D(1000.0))<=0.0)){c.method(c.global("Math"),S("round"),&[D(c.num(v_value_208.get())/c.num(D(10.0)))])?}else{Null}})
}
// callback @ 551
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_210=Cell::new(U);
store(&v_value_210,arg(args,0));
Ok({if c.truth(B(c.eq(v_value_210.get(),D(1.0)))){B(true)}else{{if c.truth(B(c.eq(v_value_210.get(),D(0.0)))){B(false)}else{Null}}}})
}
// callback @ 553
fn v_callback_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_212=Cell::new(U);
store(&v_value_212,arg(args,0));
Ok({if c.truth(B(c.eq(v_value_212.get(),D(2.0)))){S("Low")}else{{if c.truth(B(c.eq(v_value_212.get(),D(3.0)))){S("Medium")}else{{if c.truth(B(c.eq(v_value_212.get(),D(4.0)))){S("High")}else{Null}}}}}})
}
// callback @ 555
fn v_callback_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reply_214=Cell::new(U);
store(&v_reply_214,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_reply_214.get(),S("length"))?,D(9.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("Corsair Bragi probeHandle reply is shorter than 9 bytes.")])?);}
return Ok(D(((c.int(D((c.int(D((c.int(D((c.int(c.get(v_reply_214.get(),D(5.0))?)|c.int(D((c.int(c.get(v_reply_214.get(),D(6.0))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_reply_214.get(),D(7.0))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_reply_214.get(),D(8.0))?)<<(c.int(D(24.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
}
Ok(U)
}
// callback @ 561
fn v_callback_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_216=Cell::new(U);
store(&v_data_216,arg(args,0));
{
let v_count_217=Cell::new(U);
let v_ids_218=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_216.get(),S("length"))?,D(4.0))<0.0)){return Ok(c.list(&[]));}
store(&v_count_217,D((c.int(c.get(v_data_216.get(),D(2.0))?)|c.int(D((c.int(c.get(v_data_216.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_ids_218,c.list(&[]));
{let v_i_220=Cell::new(U);store(&v_i_220,D(0.0));'v_loop_219: while c.truth({let left=B(c.cmp(v_i_220.get(),v_count_217.get())<0.0);if c.truth(left){B(c.cmp(c.add(D(4.0),D(c.num(c.add(v_i_220.get(),D(1.0)))*c.num(D(2.0)))),c.get(v_data_216.get(),S("length"))?)<=0.0)}else{left}}){c.step()?;'v_loop_219_next: {{

let _=c.method(v_ids_218.get(),S("push"),&[D((c.int(c.get(v_data_216.get(),c.add(D(4.0),D(c.num(v_i_220.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(v_data_216.get(),c.add(D(5.0),D(c.num(v_i_220.get())*c.num(D(2.0)))))?)<<(c.int(D(8.0))&31))as f64)))as f64)])?;
}}let _={let old=v_i_220.get();let new=c.add(old,D(1.0));store(&v_i_220,new);new};}}
return Ok(v_ids_218.get());
}
Ok(U)
}
// callback @ 572
fn v_callback_221(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_222=Cell::new(U);
store(&v_data_222,arg(args,0));
{
let v_activeFlag_223=Cell::new(U);
let v_bindingsId_224=Cell::new(U);
let v_settingsId_225=Cell::new(U);
let v_lightingListId_226=Cell::new(U);
let v_nameLen_227=Cell::new(U);
let v_end_228=Cell::new(U);
let v_name_229=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_222.get(),S("length"))?,D(32.0))<0.0)){return Ok(Null);}
store(&v_activeFlag_223,D((c.int(c.get(v_data_222.get(),D(2.0))?)|c.int(D((c.int(c.get(v_data_222.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_bindingsId_224,D((c.int(c.get(v_data_222.get(),D(6.0))?)|c.int(D((c.int(c.get(v_data_222.get(),D(7.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_settingsId_225,D((c.int(c.get(v_data_222.get(),D(8.0))?)|c.int(D((c.int(c.get(v_data_222.get(),D(9.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_lightingListId_226,D((c.int(c.get(v_data_222.get(),D(12.0))?)|c.int(D((c.int(c.get(v_data_222.get(),D(13.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_nameLen_227,D((c.int(c.get(v_data_222.get(),D(30.0))?)|c.int(D((c.int(c.get(v_data_222.get(),D(31.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_end_228,c.method(c.global("Math"),S("min"),&[c.get(v_data_222.get(),S("length"))?,c.add(D(32.0),v_nameLen_227.get())])?);
store(&v_name_229,S(""));
{let v_i_231=Cell::new(U);store(&v_i_231,D(32.0));'v_loop_230: while c.truth(B(c.cmp(v_i_231.get(),v_end_228.get())<0.0)){c.step()?;'v_loop_230_next: {{
let v_code_232=Cell::new(U);
store(&v_code_232,c.get(v_data_222.get(),v_i_231.get())?);
if c.truth(B(c.eq(v_code_232.get(),D(0.0)))){break 'v_loop_230;}
let _={let old=v_name_229.get();let new=c.add(old,c.method(c.global("String"),S("fromCharCode"),&[v_code_232.get()])?);store(&v_name_229,new);new};
}}let _={let old=v_i_231.get();let new=c.add(old,D(1.0));store(&v_i_231,new);new};}}
return Ok(c.obj(&[(S("activeFlag"),v_activeFlag_223.get()),
(S("bindingsId"),v_bindingsId_224.get()),
(S("settingsId"),v_settingsId_225.get()),
(S("lightingListId"),v_lightingListId_226.get()),
(S("name"),c.method(v_name_229.get(),S("trim"),&[])?)]));
}
Ok(U)
}
// callback @ 591
fn v_callback_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_234=Cell::new(U);
store(&v_data_234,arg(args,0));
{
let v_magic_235=Cell::new(U);
let v_count_236=Cell::new(U);
let v_entries_237=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_234.get(),S("length"))?,D(4.0))<0.0)){return Ok(c.list(&[]));}
store(&v_magic_235,D((c.int(c.get(v_data_234.get(),D(0.0))?)|c.int(D((c.int(c.get(v_data_234.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(!c.eq(v_magic_235.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_LIST_MAGIC")?))){return Ok(c.list(&[]));}
store(&v_count_236,D((c.int(c.get(v_data_234.get(),D(2.0))?)|c.int(D((c.int(c.get(v_data_234.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_entries_237,c.list(&[]));
{let v_i_239=Cell::new(U);store(&v_i_239,D(0.0));'v_loop_238: while c.truth({let left=B(c.cmp(v_i_239.get(),v_count_236.get())<0.0);if c.truth(left){B(c.cmp(c.add(D(4.0),D(c.num(c.add(v_i_239.get(),D(1.0)))*c.num(D(4.0)))),c.get(v_data_234.get(),S("length"))?)<=0.0)}else{left}}){c.step()?;'v_loop_238_next: {{
let v_off_240=Cell::new(U);
store(&v_off_240,c.add(D(4.0),D(c.num(v_i_239.get())*c.num(D(4.0)))));
let _=c.method(v_entries_237.get(),S("push"),&[c.obj(&[(S("flags"),D((c.int(c.get(v_data_234.get(),v_off_240.get())?)|c.int(D((c.int(c.get(v_data_234.get(),c.add(v_off_240.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64)),
(S("resourceId"),D((c.int(c.get(v_data_234.get(),c.add(v_off_240.get(),D(2.0)))?)|c.int(D((c.int(c.get(v_data_234.get(),c.add(v_off_240.get(),D(3.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))])])?;
}}let _={let old=v_i_239.get();let new=c.add(old,D(1.0));store(&v_i_239,new);new};}}
return Ok(v_entries_237.get());
}
Ok(U)
}
// callback @ 609
fn v_callback_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_242=Cell::new(U);
store(&v_data_242,arg(args,0));
{
let v_magic_243=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_242.get(),S("length"))?,D(8.0))<0.0)){return Ok(Null);}
store(&v_magic_243,D((c.int(c.get(v_data_242.get(),D(0.0))?)|c.int(D((c.int(c.get(v_data_242.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(c.eq(v_magic_243.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_STATIC_MAGIC")?))){{
let v_opacity_244=Cell::new(U);
let v_b_245=Cell::new(U);
let v_g_246=Cell::new(U);
let v_r_247=Cell::new(U);
let v_zoneCount_248=Cell::new(U);
let v_zones_249=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_242.get(),S("length"))?,D(12.0))<0.0)){return Ok(Null);}
store(&v_opacity_244,c.get(v_data_242.get(),D(7.0))?);
store(&v_b_245,c.get(v_data_242.get(),D(8.0))?);
store(&v_g_246,c.get(v_data_242.get(),D(9.0))?);
store(&v_r_247,c.get(v_data_242.get(),D(10.0))?);
store(&v_zoneCount_248,c.get(v_data_242.get(),D(11.0))?);
store(&v_zones_249,c.list(&{let mut v_v_250=Vec::new();v_v_250.extend(c.items(c.method(v_data_242.get(),S("subarray"),&[D(12.0),c.method(c.global("Math"),S("min"),&[c.get(v_data_242.get(),S("length"))?,c.add(D(12.0),v_zoneCount_248.get())])?])?)?);v_v_250}));
return Ok(c.obj(&[(S("kind"),S("static")),
(S("color"),c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"rgb24Hex")?,U,&[D((c.int(D((c.int(D((c.int(v_r_247.get())<<(c.int(D(16.0))&31))as f64))|c.int(D((c.int(v_g_246.get())<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(v_b_245.get()))as f64)])?),
(S("opacity"),v_opacity_244.get()),
(S("zones"),v_zones_249.get())]));
}}
if c.truth(B(c.eq(v_magic_243.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_LIGHTING_SPECTRUM_MAGIC")?))){{
let v_speed_251=Cell::new(U);
let v_direction_252=Cell::new(U);
let v_zoneCount_253=Cell::new(U);
let v_zones_254=Cell::new(U);
store(&v_speed_251,c.get(v_data_242.get(),D(2.0))?);
store(&v_direction_252,c.get(v_data_242.get(),D(3.0))?);
store(&v_zoneCount_253,c.get(v_data_242.get(),D(7.0))?);
store(&v_zones_254,c.list(&{let mut v_v_255=Vec::new();v_v_255.extend(c.items(c.method(v_data_242.get(),S("subarray"),&[D(8.0),c.method(c.global("Math"),S("min"),&[c.get(v_data_242.get(),S("length"))?,c.add(D(8.0),v_zoneCount_253.get())])?])?)?);v_v_255}));
return Ok(c.obj(&[(S("kind"),S("spectrum")),
(S("speed"),v_speed_251.get()),
(S("direction"),v_direction_252.get()),
(S("zones"),v_zones_254.get())]));
}}
return Ok(Null);
}
Ok(U)
}
// callback @ 634
fn v_callback_256(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_data_257=Cell::new(U);
let v_layout_258=Cell::new(U);
store(&v_data_257,arg(args,0));
let v_v_259=arg(args,1);store(&v_layout_258,if v_v_259.undef(){c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_DEFAULT_PROFILE_LAYOUT")?}else{v_v_259});
{
let v_magic_260=Cell::new(U);
let v_count_261=Cell::new(U);
let v_props_262=Cell::new(U);
let v_dpiMask_263=Cell::new(U);
let v_stages_264=Cell::new(U);
let v_sniperX_265=Cell::new(U);
let v_sniperY_266=Cell::new(U);
let v_sniper_267=Cell::new(U);
let v_indicatorVal_268=Cell::new(U);
let v_profileIndicatorColor_269=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_data_257.get(),S("length"))?,D(4.0))<0.0)){return Ok(Null);}
store(&v_magic_260,D((c.int(c.get(v_data_257.get(),D(0.0))?)|c.int(D((c.int(c.get(v_data_257.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(!c.eq(v_magic_260.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_SETTINGS_MAGIC")?))){return Ok(Null);}
store(&v_count_261,D((c.int(c.get(v_data_257.get(),D(2.0))?)|c.int(D((c.int(c.get(v_data_257.get(),D(3.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_props_262,c.new_(c.global("Map"),&[])?);
{let v_i_271=Cell::new(U);store(&v_i_271,D(0.0));'v_loop_270: while c.truth({let left=B(c.cmp(v_i_271.get(),v_count_261.get())<0.0);if c.truth(left){B(c.cmp(c.add(D(4.0),D(c.num(c.add(v_i_271.get(),D(1.0)))*c.num(D(6.0)))),c.get(v_data_257.get(),S("length"))?)<=0.0)}else{left}}){c.step()?;'v_loop_270_next: {{
let v_off_272=Cell::new(U);
let v_id_273=Cell::new(U);
let v_val_274=Cell::new(U);
store(&v_off_272,c.add(D(4.0),D(c.num(v_i_271.get())*c.num(D(6.0)))));
store(&v_id_273,D((c.int(c.get(v_data_257.get(),v_off_272.get())?)|c.int(D((c.int(c.get(v_data_257.get(),c.add(v_off_272.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_val_274,D(((c.int(D((c.int(D((c.int(D((c.int(c.get(v_data_257.get(),c.add(v_off_272.get(),D(2.0)))?)|c.int(D((c.int(c.get(v_data_257.get(),c.add(v_off_272.get(),D(3.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_data_257.get(),c.add(v_off_272.get(),D(4.0)))?)<<(c.int(D(16.0))&31))as f64)))as f64))|c.int(D((c.int(c.get(v_data_257.get(),c.add(v_off_272.get(),D(5.0)))?)<<(c.int(D(24.0))&31))as f64)))as f64))as u32)>>(c.int(D(0.0))&31))as f64));
let _=c.method(v_props_262.get(),S("set"),&[v_id_273.get(),v_val_274.get()])?;
}}let _={let old=v_i_271.get();let new=c.add(old,D(1.0));store(&v_i_271,new);new};}}
store(&v_dpiMask_263,{let left=c.method(v_props_262.get(),S("get"),&[c.get(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROPERTY")?,S("dpiMask"))?])?;if left.nil(){D(31.0)}else{left}});
store(&v_stages_264,c.list(&[]));
{let v_slot_276=Cell::new(U);store(&v_slot_276,D(0.0));'v_loop_275: while c.truth(B(c.cmp(v_slot_276.get(),D(5.0))<0.0)){c.step()?;'v_loop_275_next: {{
let v_x_277=Cell::new(U);
let v_y_278=Cell::new(U);
let v_colorVal_279=Cell::new(U);
if c.truth(B(!c.truth(D((c.int(v_dpiMask_263.get())&c.int(D((c.int(D(1.0))<<(c.int(v_slot_276.get())&31))as f64)))as f64)))){break 'v_loop_275_next;}
store(&v_x_277,c.method(v_props_262.get(),S("get"),&[c.add(c.get(v_layout_258.get(),S("stageXBase"))?,D(c.num(v_slot_276.get())*c.num(c.get(v_layout_258.get(),S("stageStride"))?)))])?);
store(&v_y_278,{if c.truth(B(c.eq(c.get(v_layout_258.get(),S("stageYBase"))?,Null))){U}else{c.method(v_props_262.get(),S("get"),&[c.add(c.get(v_layout_258.get(),S("stageYBase"))?,D(c.num(v_slot_276.get())*c.num(c.get(v_layout_258.get(),S("stageStride"))?)))])?}});
if c.truth({let left=B(c.eq(v_x_277.get(),U));if !c.truth(left){B(c.eq(v_x_277.get(),D(0.0)))}else{left}}){break 'v_loop_275_next;}
store(&v_colorVal_279,{let left=c.method(v_props_262.get(),S("get"),&[c.add(D(47.0),v_slot_276.get())])?;if left.nil(){D(16777215.0)}else{left}});
let _=c.method(v_stages_264.get(),S("push"),&[c.obj(&[(S("slot"),v_slot_276.get()),
(S("x"),v_x_277.get()),
(S("y"),{if c.truth({let left=v_y_278.get();if c.truth(left){B(c.cmp(v_y_278.get(),D(0.0))>0.0)}else{left}}){v_y_278.get()}else{v_x_277.get()}}),
(S("color"),c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"rgb24Hex")?,U,&[v_colorVal_279.get()])?)])])?;
}}let _={let old=v_slot_276.get();let new=c.add(old,D(1.0));store(&v_slot_276,new);new};}}
store(&v_sniperX_265,c.method(v_props_262.get(),S("get"),&[c.get(v_layout_258.get(),S("sniperX"))?])?);
store(&v_sniperY_266,{if c.truth(B(c.eq(c.get(v_layout_258.get(),S("sniperY"))?,Null))){U}else{c.method(v_props_262.get(),S("get"),&[c.get(v_layout_258.get(),S("sniperY"))?])?}});
store(&v_sniper_267,{if c.truth({let left=v_sniperX_265.get();if c.truth(left){B(c.cmp(v_sniperX_265.get(),D(0.0))>0.0)}else{left}}){c.obj(&[(S("slot"),D(5.0)),
(S("x"),v_sniperX_265.get()),
(S("y"),{if c.truth({let left=v_sniperY_266.get();if c.truth(left){B(c.cmp(v_sniperY_266.get(),D(0.0))>0.0)}else{left}}){v_sniperY_266.get()}else{v_sniperX_265.get()}}),
(S("color"),c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"rgb24Hex")?,U,&[{let left=c.method(v_props_262.get(),S("get"),&[D(52.0)])?;if left.nil(){D(16776960.0)}else{left}}])?)])}else{Null}});
store(&v_indicatorVal_268,c.method(v_props_262.get(),S("get"),&[c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_PROFILE_INDICATOR_COLOR_SETTING")?])?);
store(&v_profileIndicatorColor_269,{if c.truth(B(c.eq(v_indicatorVal_268.get(),U))){Null}else{c.call(c.load("m_corsair_bragi",super::m_corsair_bragi::init,"rgb24Hex")?,U,&[v_indicatorVal_268.get()])?}});
return Ok(c.obj(&[(S("dpiMask"),v_dpiMask_263.get()),
(S("stages"),v_stages_264.get()),
(S("sniper"),v_sniper_267.get()),
(S("profileIndicatorColor"),v_profileIndicatorColor_269.get())]));
}
Ok(U)
}
// callback @ 670
fn v_callback_280(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_281=Cell::new(U);
store(&v_value_281,arg(args,0));
Ok({if c.truth(B(c.eq(v_value_281.get(),D(1.0)))){S("Charging")}else{{if c.truth(B(c.eq(v_value_281.get(),D(2.0)))){S("Discharging")}else{{if c.truth(B(c.eq(v_value_281.get(),D(3.0)))){S("Full")}else{S("Unknown")}}}}}})
}
// callback @ 672
fn v_callback_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_283=Cell::new(U);
store(&v_value_283,arg(args,0));
{
let v_slots_284=Cell::new(U);
store(&v_slots_284,c.list(&[]));
{let v_slot_286=Cell::new(U);store(&v_slot_286,D(1.0));'v_loop_285: while c.truth(B(c.cmp(v_slot_286.get(),c.load("m_corsair_bragi",super::m_corsair_bragi::init,"CORSAIR_BRAGI_MAX_SLOT")?)<=0.0)){c.step()?;'v_loop_285_next: {{

if c.truth(D((c.int(v_value_283.get())&c.int(D((c.int(D(1.0))<<(c.int(v_slot_286.get())&31))as f64)))as f64)){let _=c.method(v_slots_284.get(),S("push"),&[v_slot_286.get()])?;}
}}let _={let old=v_slot_286.get();let new=c.add(old,D(1.0));store(&v_slot_286,new);new};}}
return Ok(v_slots_284.get());
}
Ok(U)
}
