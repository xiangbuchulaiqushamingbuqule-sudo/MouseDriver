// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/pulsar/pulsar-areson-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_pulsar_pulsar_areson_hid","decodeLightsOffWhileMoving",c.func(v_decodeLightsOffWhileMoving_1,false,None,&[]));
c.define("m_drivers_pulsar_pulsar_areson_hid","decodeStageColor",c.func(v_decodeStageColor_5,false,None,&[]));
c.define("m_drivers_pulsar_pulsar_areson_hid","hexToRgb",c.func(v_hexToRgb_13,false,None,&[]));
c.define("m_drivers_pulsar_pulsar_areson_hid","fallenLighting",c.func(v_fallenLighting_17,false,None,&[]));
c.define("m_drivers_pulsar_pulsar_areson_hid","PULSAR_ARESON_VENDOR_ID",D(9639.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","WIRED_PRODUCT_ID",D(64123.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","RECEIVER_PRODUCT_ID",D(64124.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","COMMAND_REPORT_ID",D(8.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","RESPONSE_REPORT_ID",D(9.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","DPI_MAX",D(20000.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","DPI_STEP",D(50.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","DPI_STAGE_COUNT_ADDRESS",D(2.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","DPI_STAGE_COLORS_ADDRESS",D(44.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","DPI_STAGE_STRIDE",D(4.0));
c.define("m_drivers_pulsar_pulsar_areson_hid","FALLEN_LIGHTING_MODES",c.list(&[c.list(&[S("Static"),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("steady"))?]),c.list(&[S("Breathing single"),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("breathing"))?]),c.list(&[S("Wave"),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("streaming"))?]),c.list(&[S("Neon"),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("neon"))?]),c.list(&[S("Single color flow"),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("singleColorFlow"))?]),c.list(&[S("Breathing random"),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("colorfulBreathing"))?]),c.list(&[S("Off"),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("off"))?])]));
c.define("m_drivers_pulsar_pulsar_areson_hid","FALLEN_COLOR_MODES",c.list(&[S("Static"),S("Breathing single"),S("Single color flow")]));
c.define("m_drivers_pulsar_pulsar_areson_hid","FALLEN_SPEED_MODES",c.list(&[S("Breathing single"),S("Wave"),S("Neon"),S("Single color flow"),S("Breathing random")]));
c.define("m_drivers_pulsar_pulsar_areson_hid","FALLEN_LEVELS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0),D(9.0),D(10.0)]));
c.define("m_drivers_pulsar_pulsar_areson_hid","ARESON_MODELS",c.new_(c.global("Map"),&[c.literal("[[10754,{\"brand\":\"Fallen\",\"name\":\"Fallen Pantera Pro\",\"dpiMin\":100,\"dpiMax\":26000,\"fallenLighting\":true}],[9985,{\"brand\":\"Lamzu\",\"name\":\"Lamzu Atlantis OG\",\"dpiMin\":50,\"dpiMax\":26000,\"maxDpiStages\":5,\"supportsSleepTimeout\":false,\"supportsPerformanceMode\":false,\"supportsMacros\":true}],[2055,{\"brand\":\"ARDOR GAMING\",\"name\":\"ARDOR GAMING Ulta\",\"dpiMin\":50,\"dpiMax\":26000,\"maxDpiStages\":6,\"supportsMacros\":true,\"fallenLighting\":true,\"supportsLightsOffWhileMoving\":true}]]")?])?);
c.define("m_drivers_pulsar_pulsar_areson_hid","PulsarAresonHidClient",{let class=c.class("PulsarAresonHidClient",c.load("m_drivers_pulsar_pulsar_hid",super::m_drivers_pulsar_pulsar_hid::init,"PulsarHidClient")?,c.func(v_PulsarAresonHidClient_fields_264,false,None,&[]),U,&[(true,false,"isSupported",c.func(v_PulsarAresonHidClient_isSupported_32,false,None,&[])),
(false,false,"readDeviceInfo",c.func(v_PulsarAresonHidClient_readDeviceInfo_42,true,None,&[])),
(false,false,"readStatus",c.func(v_PulsarAresonHidClient_readStatus_47,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_PulsarAresonHidClient_setSleepTimeout_73,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_PulsarAresonHidClient_setPerformanceMode_76,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_PulsarAresonHidClient_getDpiOptions_79,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_PulsarAresonHidClient_setDpiStageValue_86,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_PulsarAresonHidClient_setActiveDpiStage_93,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_PulsarAresonHidClient_setDpiStageCount_100,true,None,&[])),
(false,false,"setDpiStageColor",c.func(v_PulsarAresonHidClient_setDpiStageColor_107,true,None,&[])),
(false,false,"setLighting",c.func(v_PulsarAresonHidClient_setLighting_123,true,None,&[])),
(false,false,"setLightsOffWhileMoving",c.func(v_PulsarAresonHidClient_setLightsOffWhileMoving_144,true,None,&[])),
(false,false,"readLightsOffWhileMoving",c.func(v_PulsarAresonHidClient_readLightsOffWhileMoving_150,true,None,&[])),
(false,false,"getMacros",c.func(v_PulsarAresonHidClient_getMacros_154,true,None,&[])),
(false,false,"setMacro",c.func(v_PulsarAresonHidClient_setMacro_171,true,None,&[])),
(false,false,"clearMacro",c.func(v_PulsarAresonHidClient_clearMacro_211,true,None,&[])),
(false,false,"model",c.func(v_PulsarAresonHidClient_model_223,false,None,&[])),
(false,false,"resolvedModel",c.func(v_PulsarAresonHidClient_resolvedModel_225,true,None,&[])),
(false,false,"requireMaxDpiStages",c.func(v_PulsarAresonHidClient_requireMaxDpiStages_227,true,None,&[])),
(false,false,"requireMacrosSupport",c.func(v_PulsarAresonHidClient_requireMacrosSupport_230,true,None,&[])),
(false,false,"labelMacroButtons",c.func(v_PulsarAresonHidClient_labelMacroButtons_232,false,None,&[])),
(false,false,"readOnboardDpiStages",c.func(v_PulsarAresonHidClient_readOnboardDpiStages_244,false,None,&[])),
(false,false,"isVgnReceiver",c.func(v_PulsarAresonHidClient_isVgnReceiver_261,false,None,&[])),
(false,false,"sendPacket",c.func(v_PulsarAresonHidClient_sendPacket_262,true,None,&[]))]);class});
Ok(U)
}
// decodeLightsOffWhileMoving @ 551
fn v_decodeLightsOffWhileMoving_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_2=Cell::new(U);
store(&v_bytes_2,arg(args,0));
{
let v_value_3=Cell::new(U);
let v_checksum_4=Cell::new(U);
store(&v_value_3,{let left=c.get(v_bytes_2.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_checksum_4,{let left=c.get(v_bytes_2.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
return Ok({if c.truth(B(c.eq(D((c.int(c.add(v_value_3.get(),v_checksum_4.get()))&c.int(D(255.0)))as f64),D(85.0)))){B(!c.eq(v_value_3.get(),D(0.0)))}else{B(false)}});
}
Ok(U)
}
// callback @ 565
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_12=Cell::new(U);
store(&v_value_12,arg(args,0));
Ok(c.method(c.method(v_value_12.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// decodeStageColor @ 556
fn v_decodeStageColor_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_record_6=Cell::new(U);
store(&v_record_6,arg(args,0));
{
let v_r_7=Cell::new(U);
let v_g_8=Cell::new(U);
let v_b_9=Cell::new(U);
let v_checksum_10=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_record_6.get(),S("length"))?,c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?)<0.0)){return Ok(Null);}
store(&v_r_7,{let left=c.get(v_record_6.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_g_8,{let left=c.get(v_record_6.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_b_9,{let left=c.get(v_record_6.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}});
store(&v_checksum_10,{let left=c.get(v_record_6.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(!c.eq(D((c.int(c.add(c.add(c.add(v_r_7.get(),v_g_8.get()),v_b_9.get()),v_checksum_10.get()))&c.int(D(255.0)))as f64),D(85.0)))){return Ok(Null);}
return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[v_r_7.get(),v_g_8.get(),v_b_9.get()]),S("map"),&[c.func(v_callback_11,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// hexToRgb @ 567
fn v_hexToRgb_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_14=Cell::new(U);
store(&v_color_14,arg(args,0));
{
let v_match_15=Cell::new(U);
let v_value_16=Cell::new(U);
store(&v_match_15,c.method(c.pattern("^#?([0-9a-f]{6})$","i"),S("exec"),&[c.method(v_color_14.get(),S("trim"),&[])?])?);
if c.truth(B(!c.truth(v_match_15.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Expected a #rrggbb colour, got "),v_color_14.get(),S(".")])])?);}
store(&v_value_16,c.method(c.global("Number"),S("parseInt"),&[c.get(v_match_15.get(),D(1.0))?,D(16.0)])?);
return Ok(c.obj(&[(S("r"),D((c.int(D((c.int(v_value_16.get())>>(c.int(D(16.0))&31))as f64))&c.int(D(255.0)))as f64)),
(S("g"),D((c.int(D((c.int(v_value_16.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)),
(S("b"),D((c.int(v_value_16.get())&c.int(D(255.0)))as f64))]));
}
Ok(U)
}
// callback @ 578
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_22=Cell::new(U);
store(&v_value_22,arg(args,0));
Ok(c.method(c.method(v_value_22.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 581
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_24=Cell::new(U);
let v_v_25=arg(args,0);store(&v_mode_24,c.get(v_v_25,D(0.0))?);
Ok(v_mode_24.get())
}
// callback @ 582
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_record_19=caps[0];
let v_effect_28=Cell::new(U);
let v_v_29=arg(args,0);store(&v_effect_28,c.get(v_v_29,D(1.0))?);
Ok(B(c.eq(v_effect_28.get(),c.get(c.val(v_record_19),S("effect"))?)))
}
// callback @ 591
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_level_31=Cell::new(U);
store(&v_level_31,arg(args,0));
Ok(D(c.num(v_level_31.get())*c.num(D(10.0))))
}
// fallenLighting @ 574
fn v_fallenLighting_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_18=Cell::new(U);
store(&v_raw_18,arg(args,0));
{
let v_record_19=c.slot(U);
let v_hex_20=Cell::new(U);
c.assign(v_record_19,c.call(c.load("m_fallen_index",super::m_fallen_index::init,"fallenDecodeRgb")?,U,&[v_raw_18.get()])?);
if c.truth(B(!c.truth(c.get(c.val(v_record_19),S("checksumValid"))?))){return Ok(Null);}
store(&v_hex_20,c.func(v_callback_21,false,Some(this),&[]));
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.method(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"FALLEN_LIGHTING_MODES")?,S("map"),&[c.func(v_callback_23,false,Some(this),&[])])?),
(S("mode"),{let left='v_opt_26: {c.get({let optional=c.method(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"FALLEN_LIGHTING_MODES")?,S("find"),&[c.func(v_callback_27,false,Some(this),&[v_record_19])])?;if optional.nil(){break 'v_opt_26 U;}optional},D(0.0))?};if left.nil(){Null}else{left}}),
(S("color"),c.concat(&[S("#"),c.call(v_hex_20.get(),U,&[c.get(c.get(c.val(v_record_19),S("color"))?,S("r"))?])?,S(""),c.call(v_hex_20.get(),U,&[c.get(c.get(c.val(v_record_19),S("color"))?,S("g"))?])?,S(""),c.call(v_hex_20.get(),U,&[c.get(c.get(c.val(v_record_19),S("color"))?,S("b"))?])?,S("")])),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"FALLEN_COLOR_MODES")?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"FALLEN_SPEED_MODES")?),
(S("speeds"),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"FALLEN_LEVELS")?),
(S("speed"),c.get(c.val(v_record_19),S("speed"))?),
(S("brightness"),D(c.num(c.get(c.val(v_record_19),S("brightness"))?)*c.num(D(10.0)))),
(S("brightnessLevels"),c.method(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"FALLEN_LEVELS")?,S("map"),&[c.func(v_callback_30,false,Some(this),&[])])?)]));
}
Ok(U)
}
// callback @ 88
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_37=Cell::new(U);
store(&v_report_37,arg(args,0));
Ok(B(c.eq(c.get(v_report_37.get(),S("reportId"))?,c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"COMMAND_REPORT_ID")?)))
}
// callback @ 88
fn v_callback_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_35=Cell::new(U);
store(&v_collection_35,arg(args,0));
Ok(c.method(c.get(v_collection_35.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_36,false,Some(this),&[])])?)
}
// callback @ 89
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_41=Cell::new(U);
store(&v_report_41,arg(args,0));
Ok(B(c.eq(c.get(v_report_41.get(),S("reportId"))?,c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"RESPONSE_REPORT_ID")?)))
}
// callback @ 89
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_39=Cell::new(U);
store(&v_collection_39,arg(args,0));
Ok(c.method(c.get(v_collection_39.get(),S("inputReports"))?,S("some"),&[c.func(v_callback_40,false,Some(this),&[])])?)
}
// PulsarAresonHidClient_isSupported @ 85
fn v_PulsarAresonHidClient_isSupported_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_33=Cell::new(U);
store(&v_device_33,arg(args,0));
{

return Ok({let left={let left={let left={let left=B(c.eq(c.get(v_device_33.get(),S("vendorId"))?,c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"PULSAR_ARESON_VENDOR_ID")?));if c.truth(left){c.method(c.list(&[c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"WIRED_PRODUCT_ID")?,c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"RECEIVER_PRODUCT_ID")?]),S("includes"),&[c.get(v_device_33.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_33.get(),S("collections"))?,S("some"),&[c.func(v_callback_34,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_device_33.get(),S("collections"))?,S("some"),&[c.func(v_callback_38,false,Some(this),&[])])?}else{left}};if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_attackshark_hid",super::m_drivers_attackshark_hid::init,"AttackSharkHidClient")?,S("isSupported"),&[v_device_33.get()])?))}else{left}});
}
Ok(U)
}
// callback @ 105
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.obj(&[(S("cid"),D(0.0)),
(S("mid"),D(0.0))]))
}
// callback @ 104
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.super_get(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"PulsarAresonHidClient")?,this,S("readDeviceInfo"))?,this,&[])?)
}
// PulsarAresonHidClient_readDeviceInfo @ 100
fn v_PulsarAresonHidClient_readDeviceInfo_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wired_43=Cell::new(U);
let v_identity_44=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_wired_43,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"WIRED_PRODUCT_ID")?)));
store(&v_identity_44,c.wait(c.method(c.method(c.call(c.super_get(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"PulsarAresonHidClient")?,this,S("readDeviceInfo"))?,this,&[])?,S("catch"),&[c.func(v_callback_46,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_45,false,Some(this),&[])])?)?);
let _={let obj=this;let key=S("deviceInfo");c.set(obj,key,c.obj(&[(S("cid"),c.get(v_identity_44.get(),S("cid"))?),
(S("mid"),c.get(v_identity_44.get(),S("mid"))?),
(S("type"),{if c.truth(v_wired_43.get()){D(2.0)}else{D(0.0)}}),
(S("dongleType"),D(255.0)),
(S("connection"),{if c.truth(v_wired_43.get()){S("Wired")}else{S("Wireless")}}),
(S("maximumPollingRateHz"),D(1000.0))]))?};
return Ok(c.get(this,S("deviceInfo"))?);
}
Ok(U)
}
// callback @ 116
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readFlash"),&[c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_ADDRESS")?,c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_RECORD_LENGTH")?])?)
}
// PulsarAresonHidClient_readStatus @ 109
fn v_PulsarAresonHidClient_readStatus_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_status_48=Cell::new(U);
let v_model_49=Cell::new(U);
let v_productName_50=Cell::new(U);
let v_wired_51=Cell::new(U);
let v_transport_52=Cell::new(U);
let v_baseLighting_53=Cell::new(U);
let v_lighting_54=Cell::new(U);
let v_onboardStages_55=Cell::new(U);
let v_hideSleep_56=Cell::new(U);
let v_hidePerformance_57=Cell::new(U);
let v_supportsMacros_58=Cell::new(U);
let v_buttonMappings_59=Cell::new(U);
let v_ui_60=Cell::new(U);
store(&v_status_48,c.wait(c.call(c.super_get(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"PulsarAresonHidClient")?,this,S("readStatus"))?,this,&[])?)?);
store(&v_model_49,c.method(this,S("model"),&[])?);
store(&v_productName_50,{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("X2 Wireless")}else{left}});
store(&v_wired_51,B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"WIRED_PRODUCT_ID")?)));
store(&v_transport_52,{if c.truth(v_wired_51.get()){S("USB · Areson report 8")}else{S("2.4 GHz receiver · Areson report 8")}});
store(&v_baseLighting_53,{if c.truth('v_opt_61: {c.get({let optional=v_model_49.get();if optional.nil(){break 'v_opt_61 U;}optional},S("fallenLighting"))?}){c.call(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"fallenLighting")?,U,&[c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_62,false,Some(this),&[])])?)?])?}else{Null}});
store(&v_lighting_54,{if c.truth({let left=v_baseLighting_53.get();if c.truth(left){'v_opt_63: {c.get({let optional=v_model_49.get();if optional.nil(){break 'v_opt_63 U;}optional},S("supportsLightsOffWhileMoving"))?}}else{left}}){{let v_obj_64=c.obj(&[]);c.copy(v_obj_64,v_baseLighting_53.get())?;
c.set(v_obj_64,S("lightsOffWhileMoving"),c.wait(c.method(this,S("readLightsOffWhileMoving"),&[])?)?)?;v_obj_64}}else{v_baseLighting_53.get()}});
store(&v_onboardStages_55,{if c.truth({let left='v_opt_65: {c.get({let optional=v_model_49.get();if optional.nil(){break 'v_opt_65 U;}optional},S("maxDpiStages"))?};if c.truth(left){c.get(this,S("lastFlash"))?}else{left}}){c.method(this,S("readOnboardDpiStages"),&[c.get(this,S("lastFlash"))?,c.get(v_model_49.get(),S("maxDpiStages"))?])?}else{Null}});
store(&v_hideSleep_56,B(c.eq('v_opt_66: {c.get({let optional=v_model_49.get();if optional.nil(){break 'v_opt_66 U;}optional},S("supportsSleepTimeout"))?},B(false))));
store(&v_hidePerformance_57,B(c.eq('v_opt_67: {c.get({let optional=v_model_49.get();if optional.nil(){break 'v_opt_67 U;}optional},S("supportsPerformanceMode"))?},B(false))));
store(&v_supportsMacros_58,B(c.eq('v_opt_68: {c.get({let optional=v_model_49.get();if optional.nil(){break 'v_opt_68 U;}optional},S("supportsMacros"))?},B(true))));
store(&v_buttonMappings_59,{if c.truth({let left={let left=v_supportsMacros_58.get();if c.truth(left){c.get(this,S("lastFlash"))?}else{left}};if c.truth(left){c.get(v_status_48.get(),S("buttonMappings"))?}else{left}}){c.method(this,S("labelMacroButtons"),&[c.get(v_status_48.get(),S("buttonMappings"))?,c.get(this,S("lastFlash"))?])?}else{c.get(v_status_48.get(),S("buttonMappings"))?}});
store(&v_ui_60,{let v_obj_69=c.obj(&[]);c.copy(v_obj_69,c.get(v_status_48.get(),S("ui"))?)?;
c.copy(v_obj_69,{if c.truth(v_hideSleep_56.get()){c.obj(&[(S("hideSleepCard"),B(true))])}else{c.obj(&[])}})?;
c.copy(v_obj_69,{if c.truth(v_supportsMacros_58.get()){c.obj(&[(S("aresonMacros"),B(true))])}else{c.obj(&[])}})?;
c.copy(v_obj_69,{if c.truth(v_onboardStages_55.get()){c.obj(&[(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(v_model_49.get(),S("maxDpiStages"))?),
(S("countEditable"),B(true)),
(S("minDpi"),c.get(v_model_49.get(),S("dpiMin"))?),
(S("maxDpi"),c.get(v_model_49.get(),S("dpiMax"))?),
(S("stepDpi"),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STEP")?)]))])}else{c.obj(&[])}})?;v_obj_69});
return Ok({let v_obj_70=c.obj(&[]);c.copy(v_obj_70,v_status_48.get())?;
c.copy(v_obj_70,{if c.truth(v_model_49.get()){c.obj(&[(S("brand"),c.get(v_model_49.get(),S("brand"))?)])}else{c.obj(&[])}})?;
c.copy(v_obj_70,{if c.truth(v_lighting_54.get()){c.obj(&[(S("lighting"),v_lighting_54.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_70,{if c.truth(v_hideSleep_56.get()){c.obj(&[(S("sleepTimeout"),U)])}else{c.obj(&[])}})?;
c.copy(v_obj_70,{if c.truth(v_hidePerformance_57.get()){c.obj(&[(S("performanceMode"),U)])}else{c.obj(&[])}})?;
c.copy(v_obj_70,{if c.truth(v_buttonMappings_59.get()){c.obj(&[(S("buttonMappings"),v_buttonMappings_59.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_70,{if c.truth(v_onboardStages_55.get()){{let v_obj_71=c.obj(&[]);c.set(v_obj_71,S("dpi"),{let left=c.get(c.get(v_onboardStages_55.get(),S("dpiStages"))?,c.get(v_onboardStages_55.get(),S("activeDpiStage"))?)?;if left.nil(){c.get(v_status_48.get(),S("dpi"))?}else{left}})?;
c.set(v_obj_71,S("dpiStages"),c.get(v_onboardStages_55.get(),S("dpiStages"))?)?;
c.set(v_obj_71,S("activeDpiStage"),c.get(v_onboardStages_55.get(),S("activeDpiStage"))?)?;
c.copy(v_obj_71,{if c.truth(c.get(v_onboardStages_55.get(),S("dpiStageColors"))?){c.obj(&[(S("dpiStageColors"),c.get(v_onboardStages_55.get(),S("dpiStageColors"))?)])}else{c.obj(&[])}})?;v_obj_71}}else{c.obj(&[])}})?;
c.set(v_obj_70,S("ui"),v_ui_60.get())?;
c.set(v_obj_70,S("name"),{let left='v_opt_72: {c.get({let optional=v_model_49.get();if optional.nil(){break 'v_opt_72 U;}optional},S("name"))?};if left.nil(){{if c.truth(c.method(c.pattern("pulsar","i"),S("test"),&[v_productName_50.get()])?){v_productName_50.get()}else{c.concat(&[S("Pulsar "),v_productName_50.get(),S("")])}}}else{left}})?;
c.set(v_obj_70,S("connectionType"),{if c.truth(v_wired_51.get()){S("Wired")}else{S("Wireless")}})?;
c.set(v_obj_70,S("connectionDetail"),{if c.truth(v_model_49.get()){c.concat(&[S(""),v_transport_52.get(),S(" · "),c.get(v_status_48.get(),S("connectionDetail"))?,S("")])}else{v_transport_52.get()}})?;
c.set(v_obj_70,S("supportedLiftOffDistances"),c.list(&[S("Medium"),S("High")]))?;v_obj_70});
}
Ok(U)
}
// PulsarAresonHidClient_setSleepTimeout @ 165
fn v_PulsarAresonHidClient_setSleepTimeout_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_timeout_74=Cell::new(U);
store(&v_timeout_74,arg(args,0));
{

if c.truth(B(c.eq('v_opt_75: {c.get({let optional=c.wait(c.method(this,S("resolvedModel"),&[])?)?;if optional.nil(){break 'v_opt_75 U;}optional},S("supportsSleepTimeout"))?},B(false)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a configurable sleep timeout.")])?);
}}
return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"PulsarAresonHidClient")?,this,S("setSleepTimeout"))?,this,&[v_timeout_74.get()])?)?);
}
Ok(U)
}
// PulsarAresonHidClient_setPerformanceMode @ 171
fn v_PulsarAresonHidClient_setPerformanceMode_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_77=Cell::new(U);
store(&v_enabled_77,arg(args,0));
{

if c.truth(B(c.eq('v_opt_78: {c.get({let optional=c.wait(c.method(this,S("resolvedModel"),&[])?)?;if optional.nil(){break 'v_opt_78 U;}optional},S("supportsPerformanceMode"))?},B(false)))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not expose a configurable performance mode.")])?);
}}
return Ok(c.wait(c.call(c.super_get(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"PulsarAresonHidClient")?,this,S("setPerformanceMode"))?,this,&[v_enabled_77.get()])?)?);
}
Ok(U)
}
// callback @ 180
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_min_81=caps[0];
let v_max_82=caps[1];
let v_dpi_85=Cell::new(U);
store(&v_dpi_85,arg(args,0));
Ok({let left=B(c.cmp(v_dpi_85.get(),c.val(v_min_81))>=0.0);if c.truth(left){B(c.cmp(v_dpi_85.get(),c.val(v_max_82))<=0.0)}else{left}})
}
// PulsarAresonHidClient_getDpiOptions @ 177
fn v_PulsarAresonHidClient_getDpiOptions_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_model_80=Cell::new(U);
let v_min_81=c.slot(U);
let v_max_82=c.slot(U);
store(&v_model_80,c.method(this,S("model"),&[])?);
let v_v_83={if c.truth(v_model_80.get()){c.list(&[c.get(v_model_80.get(),S("dpiMin"))?,c.get(v_model_80.get(),S("dpiMax"))?])}else{c.list(&[D(0.0),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_MAX")?])}};c.assign(v_min_81,c.get(v_v_83,D(0.0))?);c.assign(v_max_82,c.get(v_v_83,D(1.0))?);
return Ok(c.method(c.call(c.load("m_pulsar_index",super::m_pulsar_index::init,"pulsarVgnDpiOptions")?,U,&[])?,S("filter"),&[c.func(v_callback_84,false,Some(this),&[v_min_81,v_max_82])])?);
}
Ok(U)
}
// callback @ 191
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_90=caps[0];
let v_dpi_88=caps[1];


{
let v_confirmed_92=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.val(v_address_90),c.method(this,S("encodeDpi"),&[c.val(v_dpi_88)])?])?)?;
store(&v_confirmed_92,c.method(this,S("decodeDpi"),&[c.wait(c.method(this,S("readFlash"),&[c.val(v_address_90),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?])?)?])?);
if c.truth(B(!c.eq(v_confirmed_92.get(),c.val(v_dpi_88)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_92.get();if left.nil(){S("an unknown DPI")}else{left}},S(" instead of "),c.val(v_dpi_88),S(" DPI.")])])?);}
return Ok(v_confirmed_92.get());
}
Ok(U)
}
// PulsarAresonHidClient_setDpiStageValue @ 182
fn v_PulsarAresonHidClient_setDpiStageValue_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_87=Cell::new(U);
let v_dpi_88=c.slot(U);
store(&v_stage_87,arg(args,0));
c.assign(v_dpi_88,arg(args,1));
{
let v_maxStages_89=Cell::new(U);
let v_address_90=c.slot(U);
store(&v_maxStages_89,c.wait(c.method(this,S("requireMaxDpiStages"),&[])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_87.get()])?));if !c.truth(left){B(c.cmp(v_stage_87.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_87.get(),v_maxStages_89.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(v_stage_87.get(),D(1.0)),S(".")])])?);
}}
if c.truth(B(!c.truth(c.method(c.method(this,S("getDpiOptions"),&[])?,S("includes"),&[c.val(v_dpi_88)])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_dpi_88),S(" DPI is not supported by this sensor.")])])?);
}}
c.assign(v_address_90,c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("dpiValues"))?,D(c.num(v_stage_87.get())*c.num(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?))));
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_91,true,Some(this),&[v_address_90,v_dpi_88])])?)?);
}
Ok(U)
}
// callback @ 201
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_maxStages_95=caps[0];
let v_stage_94=caps[1];


{
let v_countField_97=Cell::new(U);
let v_count_98=Cell::new(U);
let v_confirmed_99=Cell::new(U);
store(&v_countField_97,c.wait(c.method(this,S("readFlash"),&[c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_COUNT_ADDRESS")?,D(2.0)])?)?);
store(&v_count_98,{if c.truth(B(c.eq(D((c.int(c.add({let left=c.get(v_countField_97.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_countField_97.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))&c.int(D(255.0)))as f64),D(85.0)))){c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[{let left=c.get(v_countField_97.get(),D(0.0))?;if left.nil(){D(1.0)}else{left}},D(1.0)])?,c.val(v_maxStages_95)])?}else{c.val(v_maxStages_95)}});
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_94)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_94),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_94),v_count_98.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(c.val(v_stage_94),D(1.0)),S(".")])])?);
}}
let _=c.wait(c.method(this,S("writeFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("currentDpi"))?,c.new_(c.global("Uint8Array"),&[c.list(&[c.val(v_stage_94),D((c.int(D(c.num(D(85.0))-c.num(c.val(v_stage_94))))&c.int(D(255.0)))as f64)])])?])?)?;
store(&v_confirmed_99,c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("currentDpi"))?,D(2.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_99.get(),c.val(v_stage_94)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on DPI stage "),c.add({let left=v_confirmed_99.get();if left.nil(){D(0.0)}else{left}},D(1.0)),S(" instead of "),c.add(c.val(v_stage_94),D(1.0)),S(".")])])?);
}}
return Ok(v_confirmed_99.get());
}
Ok(U)
}
// PulsarAresonHidClient_setActiveDpiStage @ 199
fn v_PulsarAresonHidClient_setActiveDpiStage_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_94=c.slot(U);
c.assign(v_stage_94,arg(args,0));
{
let v_maxStages_95=c.slot(U);
c.assign(v_maxStages_95,c.wait(c.method(this,S("requireMaxDpiStages"),&[])?)?);
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_96,true,Some(this),&[v_maxStages_95,v_stage_94])])?)?);
}
Ok(U)
}
// callback @ 222
fn v_callback_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_101=caps[0];


{
let v_confirmed_104=Cell::new(U);
let v_active_105=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_COUNT_ADDRESS")?,c.new_(c.global("Uint8Array"),&[c.list(&[c.val(v_count_101),D((c.int(D(c.num(D(85.0))-c.num(c.val(v_count_101))))&c.int(D(255.0)))as f64)])])?])?)?;
store(&v_confirmed_104,c.get(c.wait(c.method(this,S("readFlash"),&[c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_COUNT_ADDRESS")?,D(2.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_104.get(),c.val(v_count_101)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_104.get(),S(" DPI stages instead of "),c.val(v_count_101),S(".")])])?);}
store(&v_active_105,{let left=c.get(c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("currentDpi"))?,D(2.0)])?)?,D(0.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth(B(c.cmp(v_active_105.get(),v_confirmed_104.get())>=0.0)){{
let v_clamped_106=Cell::new(U);
store(&v_clamped_106,D(c.num(v_confirmed_104.get())-c.num(D(1.0))));
let _=c.wait(c.method(this,S("writeFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("currentDpi"))?,c.new_(c.global("Uint8Array"),&[c.list(&[v_clamped_106.get(),D((c.int(D(c.num(D(85.0))-c.num(v_clamped_106.get())))&c.int(D(255.0)))as f64)])])?])?)?;
}}
return Ok(v_confirmed_104.get());
}
Ok(U)
}
// PulsarAresonHidClient_setDpiStageCount @ 217
fn v_PulsarAresonHidClient_setDpiStageCount_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_101=c.slot(U);
c.assign(v_count_101,arg(args,0));
{
let v_maxStages_102=Cell::new(U);
store(&v_maxStages_102,c.wait(c.method(this,S("requireMaxDpiStages"),&[])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_101)])?));if !c.truth(left){B(c.cmp(c.val(v_count_101),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_101),v_maxStages_102.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse supports between 1 and "),v_maxStages_102.get(),S(" DPI stages.")])])?);
}}
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_103,true,Some(this),&[v_count_101])])?)?);
}
Ok(U)
}
// callback @ 241
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_119=Cell::new(U);
store(&v_value_119,arg(args,0));
Ok(c.method(c.method(v_value_119.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 244
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_115=caps[0];
let v_record_116=caps[1];
let v_wanted_114=caps[2];


{
let v_stored_121=Cell::new(U);
let v_confirmed_122=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.val(v_address_115),c.val(v_record_116)])?)?;
store(&v_stored_121,c.wait(c.method(this,S("readFlash"),&[c.val(v_address_115),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?])?)?);
store(&v_confirmed_122,c.call(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"decodeStageColor")?,U,&[v_stored_121.get()])?);
if c.truth(B(!c.eq(v_confirmed_122.get(),c.val(v_wanted_114)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),{let left=v_confirmed_122.get();if left.nil(){S("an unknown colour")}else{left}},S(" instead of "),c.val(v_wanted_114),S(".")])])?);}
return Ok(v_confirmed_122.get());
}
Ok(U)
}
// PulsarAresonHidClient_setDpiStageColor @ 235
fn v_PulsarAresonHidClient_setDpiStageColor_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_108=Cell::new(U);
let v_color_109=Cell::new(U);
store(&v_stage_108,arg(args,0));
store(&v_color_109,arg(args,1));
{
let v_maxStages_110=Cell::new(U);
let v_r_111=Cell::new(U);
let v_g_112=Cell::new(U);
let v_b_113=Cell::new(U);
let v_wanted_114=c.slot(U);
let v_address_115=c.slot(U);
let v_record_116=c.slot(U);
store(&v_maxStages_110,c.wait(c.method(this,S("requireMaxDpiStages"),&[])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_108.get()])?));if !c.truth(left){B(c.cmp(v_stage_108.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_108.get(),v_maxStages_110.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no DPI stage "),c.add(v_stage_108.get(),D(1.0)),S(".")])])?);
}}
let v_v_117=c.call(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"hexToRgb")?,U,&[v_color_109.get()])?;store(&v_r_111,c.get(v_v_117,S("r"))?);store(&v_g_112,c.get(v_v_117,S("g"))?);store(&v_b_113,c.get(v_v_117,S("b"))?);
c.assign(v_wanted_114,c.concat(&[S("#"),c.method(c.method(c.list(&[v_r_111.get(),v_g_112.get(),v_b_113.get()]),S("map"),&[c.func(v_callback_118,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
c.assign(v_address_115,c.add(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_COLORS_ADDRESS")?,D(c.num(v_stage_108.get())*c.num(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?))));
c.assign(v_record_116,c.new_(c.global("Uint8Array"),&[c.list(&[v_r_111.get(),v_g_112.get(),v_b_113.get(),D((c.int(D(c.num(D(c.num(D(c.num(D(85.0))-c.num(v_r_111.get())))-c.num(v_g_112.get())))-c.num(v_b_113.get())))&c.int(D(255.0)))as f64)])])?);
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_120,true,Some(this),&[v_address_115,v_record_116,v_wanted_114])])?)?);
}
Ok(U)
}
// callback @ 258
fn v_callback_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_124=caps[0];
let v_mode_131=Cell::new(U);
let v_v_132=arg(args,0);store(&v_mode_131,c.get(v_v_132,D(0.0))?);
Ok(B(c.eq(v_mode_131.get(),c.get(c.val(v_lighting_124),S("mode"))?)))
}
// callback @ 280
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_confirmed_137=caps[0];
let v_byte_141=Cell::new(U);
let v_index_142=Cell::new(U);
store(&v_byte_141,arg(args,0));
store(&v_index_142,arg(args,1));
Ok(B(c.eq(c.get(c.val(v_confirmed_137),v_index_142.get())?,v_byte_141.get())))
}
// callback @ 261
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_124=caps[0];
let v_effect_126=caps[1];
let v_model_125=caps[2];


{
let v_current_134=Cell::new(U);
let v_complete_135=Cell::new(U);
let v_encoded_136=Cell::new(U);
let v_confirmed_137=c.slot(U);
let v_lightingState_138=Cell::new(U);
let v_flagBytes_139=Cell::new(U);
store(&v_current_134,c.call(c.load("m_fallen_index",super::m_fallen_index::init,"fallenDecodeRgb")?,U,&[c.wait(c.method(this,S("readFlash"),&[c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_ADDRESS")?,c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_RECORD_LENGTH")?])?)?])?);
store(&v_complete_135,{let left={let left=B(!c.loose(c.get(c.val(v_lighting_124),S("color"))?,Null));if c.truth(left){B(!c.loose(c.get(c.val(v_lighting_124),S("brightness"))?,Null))}else{left}};if c.truth(left){{let left=B(!c.loose(c.get(c.val(v_lighting_124),S("speed"))?,Null));if !c.truth(left){B(c.eq(c.val(v_effect_126),c.get(c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_EFFECT")?,S("steady"))?))}else{left}}}else{left}});
if c.truth({let left=B(!c.truth(c.get(v_current_134.get(),S("checksumValid"))?));if c.truth(left){B(!c.truth(v_complete_135.get()))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The stored lighting record is corrupt; set colour, speed and brightness together to rewrite it.")])?);
}}
store(&v_encoded_136,c.call(c.load("m_fallen_index",super::m_fallen_index::init,"fallenEncodeRgb")?,U,&[c.obj(&[(S("effect"),c.val(v_effect_126)),
(S("color"),{if c.truth(c.get(c.val(v_lighting_124),S("color"))?){c.call(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"hexToRgb")?,U,&[c.get(c.val(v_lighting_124),S("color"))?])?}else{c.get(v_current_134.get(),S("color"))?}}),
(S("speed"),{let left=c.get(c.val(v_lighting_124),S("speed"))?;if left.nil(){c.get(v_current_134.get(),S("speed"))?}else{left}}),
(S("brightness"),{if c.truth(B(!c.loose(c.get(c.val(v_lighting_124),S("brightness"))?,Null))){D(c.num(c.get(c.val(v_lighting_124),S("brightness"))?)/c.num(D(10.0)))}else{c.get(v_current_134.get(),S("brightness"))?}})])])?);
let _=c.wait(c.method(this,S("writeFlash"),&[c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_ADDRESS")?,v_encoded_136.get()])?)?;
c.assign(v_confirmed_137,c.wait(c.method(this,S("readFlash"),&[c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_ADDRESS")?,c.load("m_fallen_index",super::m_fallen_index::init,"FALLEN_RGB_RECORD_LENGTH")?])?)?);
if c.truth(B(!c.truth(c.method(v_encoded_136.get(),S("every"),&[c.func(v_callback_140,false,Some(this),&[v_confirmed_137])])?))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the requested lighting.")])?);
}}
store(&v_lightingState_138,c.call(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"fallenLighting")?,U,&[c.val(v_confirmed_137)])?);
if c.truth(B(!c.truth(c.get(c.val(v_model_125),S("supportsLightsOffWhileMoving"))?))){return Ok(v_lightingState_138.get());}
store(&v_flagBytes_139,c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?,D(2.0)])?)?);
if c.truth({let left=c.get(this,S("lastFlash"))?;if c.truth(left){B(c.cmp(c.get(c.get(this,S("lastFlash"))?,S("length"))?,c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?,D(1.0)))>0.0)}else{left}}){{

let _=c.method(c.get(this,S("lastFlash"))?,S("set"),&[v_flagBytes_139.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?])?;
}}
return Ok({let v_obj_143=c.obj(&[]);c.copy(v_obj_143,v_lightingState_138.get())?;
c.set(v_obj_143,S("lightsOffWhileMoving"),c.call(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"decodeLightsOffWhileMoving")?,U,&[v_flagBytes_139.get()])?)?;v_obj_143});
}
Ok(U)
}
// PulsarAresonHidClient_setLighting @ 254
fn v_PulsarAresonHidClient_setLighting_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_124=c.slot(U);
c.assign(v_lighting_124,arg(args,0));
{
let v_model_125=c.slot(U);
let v_effect_126=c.slot(U);
let v_updated_127=Cell::new(U);
c.assign(v_model_125,c.method(this,S("model"),&[])?);
if c.truth(B(!c.truth('v_opt_128: {c.get({let optional=c.val(v_model_125);if optional.nil(){break 'v_opt_128 U;}optional},S("fallenLighting"))?}))){return Err(c.new_(c.global("Error"),&[S("This mouse does not support changing the lighting yet.")])?);}
c.assign(v_effect_126,'v_opt_129: {c.get({let optional=c.method(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"FALLEN_LIGHTING_MODES")?,S("find"),&[c.func(v_callback_130,false,Some(this),&[v_lighting_124])])?;if optional.nil(){break 'v_opt_129 U;}optional},D(1.0))?});
if c.truth(B(c.eq(c.val(v_effect_126),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Fallen lighting mode: "),c.call(c.global("String"),U,&[c.get(c.val(v_lighting_124),S("mode"))?])?,S(".")])])?);}
store(&v_updated_127,c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_133,true,Some(this),&[v_lighting_124,v_effect_126,v_model_125])])?)?);
return Ok(v_updated_127.get());
}
Ok(U)
}
// callback @ 303
fn v_callback_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_146=caps[0];
let v_enabled_145=caps[1];


{
let v_confirmed_149=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?,c.new_(c.global("Uint8Array"),&[c.list(&[c.val(v_value_146),D((c.int(D(c.num(D(85.0))-c.num(c.val(v_value_146))))&c.int(D(255.0)))as f64)])])?])?)?;
store(&v_confirmed_149,c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?,D(2.0)])?)?);
if c.truth({let left=B(!c.eq(D((c.int(c.add({let left=c.get(v_confirmed_149.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}},{let left=c.get(v_confirmed_149.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}}))&c.int(D(255.0)))as f64),D(85.0)));if !c.truth(left){B(!c.eq(B(!c.eq(c.get(v_confirmed_149.get(),D(0.0))?,D(0.0))),c.val(v_enabled_145)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the lighting-off-while-moving setting.")])?);
}}
if c.truth({let left=c.get(this,S("lastFlash"))?;if c.truth(left){B(c.cmp(c.get(c.get(this,S("lastFlash"))?,S("length"))?,c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?,D(1.0)))>0.0)}else{left}}){{

let _={let obj=c.get(this,S("lastFlash"))?;let key=c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?;c.set(obj,key,c.val(v_value_146))?};
let _={let obj=c.get(this,S("lastFlash"))?;let key=c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?,D(1.0));c.set(obj,key,D((c.int(D(c.num(D(85.0))-c.num(c.val(v_value_146))))&c.int(D(255.0)))as f64))?};
}}
return Ok(c.val(v_enabled_145));
}
Ok(U)
}
// PulsarAresonHidClient_setLightsOffWhileMoving @ 298
fn v_PulsarAresonHidClient_setLightsOffWhileMoving_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_145=c.slot(U);
c.assign(v_enabled_145,arg(args,0));
{
let v_value_146=c.slot(U);
if c.truth(B(!c.truth('v_opt_147: {c.get({let optional=c.wait(c.method(this,S("resolvedModel"),&[])?)?;if optional.nil(){break 'v_opt_147 U;}optional},S("supportsLightsOffWhileMoving"))?}))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support turning off lighting while moving.")])?);
}}
c.assign(v_value_146,{if c.truth(c.val(v_enabled_145)){D(1.0)}else{D(0.0)}});
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_148,true,Some(this),&[v_value_146,v_enabled_145])])?)?);
}
Ok(U)
}
// callback @ 320
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_addr_151=caps[0];


Ok(c.method(this,S("readFlash"),&[c.val(v_addr_151),D(2.0)])?)
}
// PulsarAresonHidClient_readLightsOffWhileMoving @ 316
fn v_PulsarAresonHidClient_readLightsOffWhileMoving_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_addr_151=c.slot(U);
let v_bytes_152=Cell::new(U);
c.assign(v_addr_151,c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("lightsOffWhileMoving"))?);
store(&v_bytes_152,{if c.truth({let left=c.get(this,S("lastFlash"))?;if c.truth(left){B(c.cmp(c.get(c.get(this,S("lastFlash"))?,S("length"))?,c.add(c.val(v_addr_151),D(1.0)))>0.0)}else{left}}){c.method(c.get(this,S("lastFlash"))?,S("subarray"),&[c.val(v_addr_151),c.add(c.val(v_addr_151),D(2.0))])?}else{c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_153,false,Some(this),&[v_addr_151])])?)?}});
return Ok(c.call(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"decodeLightsOffWhileMoving")?,U,&[v_bytes_152.get()])?);
}
Ok(U)
}
// callback @ 331
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buttonTable_156=Cell::new(U);
let v_macros_157=Cell::new(U);
store(&v_buttonTable_156,c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("keyFunction"))?,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_TABLE_LENGTH")?])?)?);
store(&v_macros_157,c.list(&[]));
{'v_loop_158: for elem in c.items(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?)?{c.step()?;let v_index_159=Cell::new(U);let v_v_160=elem;store(&v_index_159,c.get(v_v_160,S("index"))?);'v_loop_158_next: {{
let v_offset_161=Cell::new(U);
let v_record_162=Cell::new(U);
let v_binding_163=Cell::new(U);
let v_base_164=Cell::new(U);
let v_header_165=Cell::new(U);
let v_count_166=Cell::new(U);
let v_tailLength_167=Cell::new(U);
let v_region_168=Cell::new(U);
let v_macro_169=Cell::new(U);
store(&v_offset_161,D(c.num(v_index_159.get())*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)));
store(&v_record_162,c.method(v_buttonTable_156.get(),S("slice"),&[v_offset_161.get(),c.add(v_offset_161.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)])?);
store(&v_binding_163,{if c.truth(c.get(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeKeyFunction")?,U,&[v_record_162.get()])?,S("checksumValid"))?){c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913DecodeMacroAction")?,U,&[v_record_162.get()])?}else{Null}});
if c.truth({let left=B(!c.truth(v_binding_163.get()));if !c.truth(left){B(!c.eq(c.get(v_binding_163.get(),S("slot"))?,v_index_159.get()))}else{left}}){{

let _=c.method(v_macros_157.get(),S("push"),&[Null])?;
break 'v_loop_158_next;
}}
store(&v_base_164,c.add(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_BASE")?,D(c.num(v_index_159.get())*c.num(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_STRIDE")?))));
store(&v_header_165,c.wait(c.method(this,S("readFlash"),&[v_base_164.get(),D(32.0)])?)?);
store(&v_count_166,{let left=c.get(v_header_165.get(),D(31.0))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(c.eq(v_count_166.get(),D(0.0)));if !c.truth(left){B(c.cmp(v_count_166.get(),c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_MAX_EVENTS")?)>0.0)}else{left}}){{

let _=c.method(v_macros_157.get(),S("push"),&[Null])?;
break 'v_loop_158_next;
}}
store(&v_tailLength_167,D(c.num(c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913MacroWrittenLength")?,U,&[v_count_166.get()])?)-c.num(D(32.0))));
store(&v_region_168,c.new_(c.global("Uint8Array"),&[c.add(D(32.0),v_tailLength_167.get())])?);
let _=c.method(v_region_168.get(),S("set"),&[v_header_165.get(),D(0.0)])?;
let _=c.method(v_region_168.get(),S("set"),&[c.wait(c.method(this,S("readFlash"),&[c.add(v_base_164.get(),D(32.0)),v_tailLength_167.get()])?)?,D(32.0)])?;
store(&v_macro_169,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913DecodeMacro")?,U,&[v_region_168.get()])?);
let _=c.method(v_macros_157.get(),S("push"),&[{if c.truth(v_macro_169.get()){{let v_obj_170=c.obj(&[]);c.copy(v_obj_170,v_macro_169.get())?;
c.set(v_obj_170,S("repeat"),c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913MacroRepeatFromCode")?,U,&[c.get(v_binding_163.get(),S("repeat"))?])?)?;v_obj_170}}else{Null}}])?;
}}}}
return Ok(v_macros_157.get());
}
Ok(U)
}
// PulsarAresonHidClient_getMacros @ 329
fn v_PulsarAresonHidClient_getMacros_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("requireMacrosSupport"),&[])?)?;
return Ok(c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_155,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 389
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_bindingAddress_179=caps[0];
let v_previousBinding_183=caps[1];
let v_base_178=caps[2];
let v_previousRegion_184=caps[3];
let v_originalError_187=Cell::new(U);
let v_restoreBinding_188=Cell::new(U);
store(&v_originalError_187,arg(args,0));
store(&v_restoreBinding_188,arg(args,1));
{
let v_details_189=Cell::new(U);
let v_originalDetail_190=Cell::new(U);
store(&v_details_189,c.list(&[]));
if c.truth(v_restoreBinding_188.get()){{

{let result=match (||->Result<Flow,V>{{
let v_restoredBinding_191=Cell::new(U);
let v_bindingMismatch_192=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.val(v_bindingAddress_179),c.val(v_previousBinding_183)])?)?;
store(&v_restoredBinding_191,c.wait(c.method(this,S("readFlash"),&[c.val(v_bindingAddress_179),c.get(c.val(v_previousBinding_183),S("length"))?])?)?);
store(&v_bindingMismatch_192,B(!c.eq(c.get(v_restoredBinding_191.get(),S("length"))?,c.get(c.val(v_previousBinding_183),S("length"))?)));
{let v_i_194=Cell::new(U);store(&v_i_194,D(0.0));'v_loop_193: while c.truth({let left=B(!c.truth(v_bindingMismatch_192.get()));if c.truth(left){B(c.cmp(v_i_194.get(),c.get(c.val(v_previousBinding_183),S("length"))?)<0.0)}else{left}}){c.step()?;'v_loop_193_next: {{

if c.truth(B(!c.eq(c.get(v_restoredBinding_191.get(),v_i_194.get())?,c.get(c.val(v_previousBinding_183),v_i_194.get())?))){let _={store(&v_bindingMismatch_192,B(true))};}
}}let _={let old=v_i_194.get();let new=c.add(old,D(1.0));store(&v_i_194,new);new};}}
if c.truth(v_bindingMismatch_192.get()){let _=c.method(v_details_189.get(),S("push"),&[S("Original button binding restoration readback did not match.")])?;}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_restoreError_195=Cell::new(U);store(&v_restoreError_195,caught);{
let v_detail_196=Cell::new(U);
store(&v_detail_196,{if c.truth(B(c.is_a(v_restoreError_195.get(),c.global("Error")))){c.get(v_restoreError_195.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_restoreError_195.get()])?}});
let _=c.method(v_details_189.get(),S("push"),&[c.concat(&[S("Original button binding restoration failed: "),v_detail_196.get(),S("")])])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
{let result=match (||->Result<Flow,V>{{
let v_restored_197=Cell::new(U);
let v_mismatch_198=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.val(v_base_178),c.val(v_previousRegion_184)])?)?;
store(&v_restored_197,c.wait(c.method(this,S("readFlash"),&[c.val(v_base_178),c.get(c.val(v_previousRegion_184),S("length"))?])?)?);
store(&v_mismatch_198,B(!c.eq(c.get(v_restored_197.get(),S("length"))?,c.get(c.val(v_previousRegion_184),S("length"))?)));
{let v_i_200=Cell::new(U);store(&v_i_200,D(0.0));'v_loop_199: while c.truth({let left=B(!c.truth(v_mismatch_198.get()));if c.truth(left){B(c.cmp(v_i_200.get(),c.get(c.val(v_previousRegion_184),S("length"))?)<0.0)}else{left}}){c.step()?;'v_loop_199_next: {{

if c.truth(B(!c.eq(c.get(v_restored_197.get(),v_i_200.get())?,c.get(c.val(v_previousRegion_184),v_i_200.get())?))){let _={store(&v_mismatch_198,B(true))};}
}}let _={let old=v_i_200.get();let new=c.add(old,D(1.0));store(&v_i_200,new);new};}}
if c.truth(v_mismatch_198.get()){let _=c.method(v_details_189.get(),S("push"),&[S("Original macro restoration readback did not match.")])?;}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_restoreError_201=Cell::new(U);store(&v_restoreError_201,caught);{
let v_detail_202=Cell::new(U);
store(&v_detail_202,{if c.truth(B(c.is_a(v_restoreError_201.get(),c.global("Error")))){c.get(v_restoreError_201.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_restoreError_201.get()])?}});
let _=c.method(v_details_189.get(),S("push"),&[c.concat(&[S("Original macro restoration failed: "),v_detail_202.get(),S("")])])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_originalDetail_190,{if c.truth(B(c.is_a(v_originalError_187.get(),c.global("Error")))){c.get(v_originalError_187.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_originalError_187.get()])?}});
if c.truth(B(c.cmp(c.get(v_details_189.get(),S("length"))?,D(0.0))>0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),v_originalDetail_190.get(),S(" "),c.method(v_details_189.get(),S("join"),&[S(" ")])?,S("")])])?);}
return Err(v_originalError_187.get());
}
Ok(U)
}
// callback @ 380
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_177=caps[0];
let v_entry_174=caps[1];
let v_base_178=caps[2];
let v_bindingAddress_179=caps[3];
let v_written_176=caps[4];
let v_region_175=caps[5];
let v_button_172=caps[6];


{
let v_buttonTable_181=Cell::new(U);
let v_nextTable_182=Cell::new(U);
let v_previousBinding_183=c.slot(U);
let v_previousRegion_184=c.slot(U);
let v_restorePrevious_185=Cell::new(U);
store(&v_buttonTable_181,c.wait(c.method(this,S("readFlash"),&[c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("keyFunction"))?,c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_TABLE_LENGTH")?])?)?);
store(&v_nextTable_182,c.new_(c.global("Uint8Array"),&[v_buttonTable_181.get()])?);
let _=c.method(v_nextTable_182.get(),S("set"),&[c.val(v_action_177),D(c.num(c.get(c.val(v_entry_174),S("index"))?)*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))])?;
if c.truth(B(!c.truth(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionKeyTableHasLeftClick")?,U,&[v_nextTable_182.get(),c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?,S("length"))?])?))){{

return Err(c.new_(c.global("Error"),&[S("Keep Left Click on at least one button before assigning a macro to this one.")])?);
}}
c.assign(v_previousBinding_183,c.method(c.global("Uint8Array"),S("from"),&[c.method(v_buttonTable_181.get(),S("subarray"),&[D(c.num(c.get(c.val(v_entry_174),S("index"))?)*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)),D(c.num(c.add(c.get(c.val(v_entry_174),S("index"))?,D(1.0)))*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))])?])?);
c.assign(v_previousRegion_184,c.method(c.global("Uint8Array"),S("from"),&[c.wait(c.method(this,S("readFlash"),&[c.val(v_base_178),c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_STRIDE")?])?)?])?);
store(&v_restorePrevious_185,c.func(v_callback_186,true,Some(this),&[v_bindingAddress_179,v_previousBinding_183,v_base_178,v_previousRegion_184]));
{let result=match (||->Result<Flow,V>{{
let v_confirmedRegion_203=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.val(v_base_178),c.method(c.val(v_region_175),S("subarray"),&[D(0.0),c.val(v_written_176)])?])?)?;
store(&v_confirmedRegion_203,c.wait(c.method(this,S("readFlash"),&[c.val(v_base_178),c.val(v_written_176)])?)?);
{let v_i_205=Cell::new(U);store(&v_i_205,D(0.0));'v_loop_204: while c.truth(B(c.cmp(v_i_205.get(),c.val(v_written_176))<0.0)){c.step()?;'v_loop_204_next: {{

if c.truth(B(!c.eq(c.get(v_confirmedRegion_203.get(),v_i_205.get())?,c.get(c.val(v_region_175),v_i_205.get())?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),c.val(v_button_172),S(" macro contents.")])])?);
}}
}}let _={let old=v_i_205.get();let new=c.add(old,D(1.0));store(&v_i_205,new);new};}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_206=Cell::new(U);store(&v_error_206,caught);{

let _=c.wait(c.call(v_restorePrevious_185.get(),U,&[v_error_206.get(),B(false)])?)?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
{let result=match (||->Result<Flow,V>{{
let v_confirmedAction_207=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.val(v_bindingAddress_179),c.val(v_action_177)])?)?;
store(&v_confirmedAction_207,c.wait(c.method(this,S("readFlash"),&[c.val(v_bindingAddress_179),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?])?)?);
{let v_i_209=Cell::new(U);store(&v_i_209,D(0.0));'v_loop_208: while c.truth(B(c.cmp(v_i_209.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)<0.0)){c.step()?;'v_loop_208_next: {{

if c.truth(B(!c.eq(c.get(v_confirmedAction_207.get(),v_i_209.get())?,c.get(c.val(v_action_177),v_i_209.get())?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),c.val(v_button_172),S(" macro binding.")])])?);
}}
}}let _={let old=v_i_209.get();let new=c.add(old,D(1.0));store(&v_i_209,new);new};}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_210=Cell::new(U);store(&v_error_210,caught);{

let _=c.wait(c.call(v_restorePrevious_185.get(),U,&[v_error_210.get(),B(true)])?)?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// PulsarAresonHidClient_setMacro @ 366
fn v_PulsarAresonHidClient_setMacro_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_172=c.slot(U);
let v_macro_173=Cell::new(U);
c.assign(v_button_172,arg(args,0));
store(&v_macro_173,arg(args,1));
{
let v_entry_174=c.slot(U);
let v_region_175=c.slot(U);
let v_written_176=c.slot(U);
let v_action_177=c.slot(U);
let v_base_178=c.slot(U);
let v_bindingAddress_179=c.slot(U);
let _=c.wait(c.method(this,S("requireMacrosSupport"),&[])?)?;
c.assign(v_entry_174,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionFindButton")?,U,&[c.val(v_button_172)])?);
if c.truth(B(!c.truth(c.val(v_entry_174)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button: "),c.val(v_button_172),S(".")])])?);}
if c.truth(B(c.eq(c.get(c.get(v_macro_173.get(),S("events"))?,S("length"))?,D(0.0)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Cannot write empty "),c.val(v_button_172),S(" macro; use clearMacro() instead.")])])?);
}}
c.assign(v_region_175,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913EncodeMacro")?,U,&[v_macro_173.get(),c.obj(&[(S("minDelayMs"),D(0.0))])])?);
c.assign(v_written_176,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913MacroWrittenLength")?,U,&[c.get(c.get(v_macro_173.get(),S("events"))?,S("length"))?])?);
c.assign(v_action_177,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913EncodeMacroAction")?,U,&[c.get(c.val(v_entry_174),S("index"))?,c.get(v_macro_173.get(),S("repeat"))?])?);
c.assign(v_base_178,c.add(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_BASE")?,D(c.num(c.get(c.val(v_entry_174),S("index"))?)*c.num(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_STRIDE")?))));
c.assign(v_bindingAddress_179,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionKeyFunctionAddress")?,U,&[c.get(c.val(v_entry_174),S("index"))?])?);
let _=c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_180,true,Some(this),&[v_action_177,v_entry_174,v_base_178,v_bindingAddress_179,v_written_176,v_region_175,v_button_172])])?)?;
}
Ok(U)
}
// callback @ 473
fn v_callback_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_217=caps[0];
let v_byte_221=Cell::new(U);
let v_index_222=Cell::new(U);
store(&v_byte_221,arg(args,0));
store(&v_index_222,arg(args,1));
Ok(B(!c.eq(v_byte_221.get(),c.get(c.val(v_payload_217),v_index_222.get())?)))
}
// callback @ 470
fn v_callback_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_base_214=caps[0];
let v_payload_217=caps[1];
let v_written_216=caps[2];
let v_button_212=caps[3];


{
let v_confirmed_219=Cell::new(U);
let _=c.wait(c.method(this,S("writeFlash"),&[c.val(v_base_214),c.val(v_payload_217)])?)?;
store(&v_confirmed_219,c.wait(c.method(this,S("readFlash"),&[c.val(v_base_214),c.val(v_written_216)])?)?);
if c.truth({let left=B(!c.eq(c.get(v_confirmed_219.get(),S("length"))?,c.get(c.val(v_payload_217),S("length"))?));if !c.truth(left){c.method(v_confirmed_219.get(),S("some"),&[c.func(v_callback_220,false,Some(this),&[v_payload_217])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not clear the "),c.val(v_button_212),S(" macro.")])])?);
}}
}
Ok(U)
}
// PulsarAresonHidClient_clearMacro @ 459
fn v_PulsarAresonHidClient_clearMacro_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_212=c.slot(U);
c.assign(v_button_212,arg(args,0));
{
let v_entry_213=Cell::new(U);
let v_base_214=c.slot(U);
let v_empty_215=Cell::new(U);
let v_written_216=c.slot(U);
let v_payload_217=c.slot(U);
let _=c.wait(c.method(this,S("requireMacrosSupport"),&[])?)?;
store(&v_entry_213,c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionFindButton")?,U,&[c.val(v_button_212)])?);
if c.truth(B(!c.truth(v_entry_213.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button: "),c.val(v_button_212),S(".")])])?);}
c.assign(v_base_214,c.add(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_BASE")?,D(c.num(c.get(v_entry_213.get(),S("index"))?)*c.num(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"REDRAGON_M913_MACRO_STRIDE")?))));
store(&v_empty_215,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913EncodeMacro")?,U,&[c.obj(&[(S("name"),S("")),
(S("repeat"),D(1.0)),
(S("events"),c.list(&[]))]),c.obj(&[(S("minDelayMs"),D(0.0))])])?);
c.assign(v_written_216,c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913MacroWrittenLength")?,U,&[D(0.0)])?);
c.assign(v_payload_217,c.method(v_empty_215.get(),S("subarray"),&[D(0.0),c.val(v_written_216)])?);
let _=c.wait(c.method(this,S("withDeviceControl"),&[c.func(v_callback_218,true,Some(this),&[v_base_214,v_payload_217,v_written_216,v_button_212])])?)?;
}
Ok(U)
}
// PulsarAresonHidClient_model @ 478
fn v_PulsarAresonHidClient_model_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_224=Cell::new(U);
store(&v_info_224,c.get(this,S("deviceInfo"))?);
return Ok({if c.truth(v_info_224.get()){c.method(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"ARESON_MODELS")?,S("get"),&[D((c.int(D((c.int(c.get(v_info_224.get(),S("cid"))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_info_224.get(),S("mid"))?))as f64)])?}else{U}});
}
Ok(U)
}
// PulsarAresonHidClient_resolvedModel @ 482
fn v_PulsarAresonHidClient_resolvedModel_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_info_226=Cell::new(U);
store(&v_info_226,{let left=c.get(this,S("deviceInfo"))?;if left.nil(){c.wait(c.method(this,S("readDeviceInfo"),&[])?)?}else{left}});
return Ok(c.method(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"ARESON_MODELS")?,S("get"),&[D((c.int(D((c.int(c.get(v_info_226.get(),S("cid"))?)<<(c.int(D(8.0))&31))as f64))|c.int(c.get(v_info_226.get(),S("mid"))?))as f64)])?);
}
Ok(U)
}
// PulsarAresonHidClient_requireMaxDpiStages @ 486
fn v_PulsarAresonHidClient_requireMaxDpiStages_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_maxStages_228=Cell::new(U);
store(&v_maxStages_228,'v_opt_229: {c.get({let optional=c.wait(c.method(this,S("resolvedModel"),&[])?)?;if optional.nil(){break 'v_opt_229 U;}optional},S("maxDpiStages"))?});
if c.truth(B(!c.truth(v_maxStages_228.get()))){return Err(c.new_(c.global("Error"),&[S("This mouse does not support editing DPI stages yet.")])?);}
return Ok(v_maxStages_228.get());
}
Ok(U)
}
// PulsarAresonHidClient_requireMacrosSupport @ 492
fn v_PulsarAresonHidClient_requireMacrosSupport_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth('v_opt_231: {c.get({let optional=c.wait(c.method(this,S("resolvedModel"),&[])?)?;if optional.nil(){break 'v_opt_231 U;}optional},S("supportsMacros"))?}))){{

return Err(c.new_(c.global("Error"),&[S("This mouse does not support onboard macros yet.")])?);
}}
}
Ok(U)
}
// PulsarAresonHidClient_labelMacroButtons @ 497
fn v_PulsarAresonHidClient_labelMacroButtons_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mappings_233=Cell::new(U);
let v_flash_234=Cell::new(U);
store(&v_mappings_233,arg(args,0));
store(&v_flash_234,arg(args,1));
{
let v_updated_235=Cell::new(U);
store(&v_updated_235,{let v_obj_236=c.obj(&[]);c.copy(v_obj_236,v_mappings_233.get())?;v_obj_236});
{'v_loop_237: for elem in c.items(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_BUTTONS")?)?{c.step()?;let v_name_238=Cell::new(U);
let v_index_239=Cell::new(U);let v_v_240=elem;store(&v_name_238,c.get(v_v_240,S("name"))?);store(&v_index_239,c.get(v_v_240,S("index"))?);'v_loop_237_next: {{
let v_offset_241=Cell::new(U);
let v_record_242=Cell::new(U);
let v_binding_243=Cell::new(U);
store(&v_offset_241,c.add(c.get(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_FLASH")?,S("keyFunction"))?,D(c.num(v_index_239.get())*c.num(c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))));
if c.truth(B(c.cmp(c.get(v_flash_234.get(),S("length"))?,c.add(v_offset_241.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?))<0.0)){break 'v_loop_237_next;}
store(&v_record_242,c.method(v_flash_234.get(),S("slice"),&[v_offset_241.get(),c.add(v_offset_241.get(),c.load("m_teevolution_index",super::m_teevolution_index::init,"TEEVOLUTION_KEY_RECORD_LENGTH")?)])?);
store(&v_binding_243,{if c.truth(c.get(c.call(c.load("m_teevolution_index",super::m_teevolution_index::init,"teevolutionDecodeKeyFunction")?,U,&[v_record_242.get()])?,S("checksumValid"))?){c.call(c.load("m_redragon_m913_macros",super::m_redragon_m913_macros::init,"redragonM913DecodeMacroAction")?,U,&[v_record_242.get()])?}else{Null}});
if c.truth({let left=B(!c.eq(v_binding_243.get(),Null));if c.truth(left){B(c.eq(c.get(v_binding_243.get(),S("slot"))?,v_index_239.get()))}else{left}}){{

let _={let obj=v_updated_235.get();let key=v_name_238.get();c.set(obj,key,S("Macro"))?};
}}
}}}}
return Ok(v_updated_235.get());
}
Ok(U)
}
// PulsarAresonHidClient_readOnboardDpiStages @ 513
fn v_PulsarAresonHidClient_readOnboardDpiStages_244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_flash_245=Cell::new(U);
let v_maxStages_246=Cell::new(U);
store(&v_flash_245,arg(args,0));
store(&v_maxStages_246,arg(args,1));
{
let v_rawCount_247=Cell::new(U);
let v_countChecksum_248=Cell::new(U);
let v_count_249=Cell::new(U);
let v_dpiStages_250=Cell::new(U);
let v_colors_251=Cell::new(U);
let v_colorsValid_252=Cell::new(U);
let v_activeDpiStage_253=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_flash_245.get(),S("length"))?,c.add(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_COLORS_ADDRESS")?,D(c.num(v_maxStages_246.get())*c.num(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?))))<0.0)){return Ok(Null);}
store(&v_rawCount_247,{let left=c.get(v_flash_245.get(),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_COUNT_ADDRESS")?)?;if left.nil(){D(0.0)}else{left}});
store(&v_countChecksum_248,{let left=c.get(v_flash_245.get(),c.add(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_COUNT_ADDRESS")?,D(1.0)))?;if left.nil(){D(0.0)}else{left}});
if c.truth({let left=B(!c.eq(D((c.int(c.add(v_rawCount_247.get(),v_countChecksum_248.get()))&c.int(D(255.0)))as f64),D(85.0)));if !c.truth(left){B(c.cmp(v_rawCount_247.get(),D(1.0))<0.0)}else{left}}){return Ok(Null);}
store(&v_count_249,c.method(c.global("Math"),S("min"),&[v_rawCount_247.get(),v_maxStages_246.get()])?);
store(&v_dpiStages_250,c.list(&[]));
store(&v_colors_251,c.list(&[]));
store(&v_colorsValid_252,B(true));
{let v_stage_255=Cell::new(U);store(&v_stage_255,D(0.0));'v_loop_254: while c.truth(B(c.cmp(v_stage_255.get(),v_count_249.get())<0.0)){c.step()?;'v_loop_254_next: {{
let v_valueOffset_256=Cell::new(U);
let v_dpi_257=Cell::new(U);
let v_colorOffset_258=Cell::new(U);
let v_color_259=Cell::new(U);
store(&v_valueOffset_256,c.add(c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("dpiValues"))?,D(c.num(v_stage_255.get())*c.num(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?))));
store(&v_dpi_257,c.method(this,S("decodeDpi"),&[c.method(v_flash_245.get(),S("slice"),&[v_valueOffset_256.get(),c.add(v_valueOffset_256.get(),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?)])?])?);
if c.truth(B(c.eq(v_dpi_257.get(),Null))){return Ok(Null);}
let _=c.method(v_dpiStages_250.get(),S("push"),&[v_dpi_257.get()])?;
store(&v_colorOffset_258,c.add(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_COLORS_ADDRESS")?,D(c.num(v_stage_255.get())*c.num(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?))));
store(&v_color_259,c.call(c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"decodeStageColor")?,U,&[c.method(v_flash_245.get(),S("slice"),&[v_colorOffset_258.get(),c.add(v_colorOffset_258.get(),c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"DPI_STAGE_STRIDE")?)])?])?);
if c.truth(B(c.eq(v_color_259.get(),Null))){let _={store(&v_colorsValid_252,B(false))};}else{let _=c.method(v_colors_251.get(),S("push"),&[v_color_259.get()])?;}
}}let _={let old=v_stage_255.get();let new=c.add(old,D(1.0));store(&v_stage_255,new);new};}}
store(&v_activeDpiStage_253,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_flash_245.get(),c.get(c.load("m_pulsar_index",super::m_pulsar_index::init,"PULSAR_FLASH")?,S("currentDpi"))?)?;if left.nil(){D(0.0)}else{left}},D(c.num(v_count_249.get())-c.num(D(1.0)))])?);
return Ok({let v_obj_260=c.obj(&[]);c.set(v_obj_260,S("dpiStages"),v_dpiStages_250.get())?;
c.set(v_obj_260,S("activeDpiStage"),v_activeDpiStage_253.get())?;
c.copy(v_obj_260,{if c.truth(v_colorsValid_252.get()){c.obj(&[(S("dpiStageColors"),v_colors_251.get())])}else{c.obj(&[])}})?;v_obj_260});
}
Ok(U)
}
// PulsarAresonHidClient_isVgnReceiver @ 544
fn v_PulsarAresonHidClient_isVgnReceiver_261(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(true));
}
Ok(U)
}
// PulsarAresonHidClient_sendPacket @ 547
fn v_PulsarAresonHidClient_sendPacket_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_packet_263=Cell::new(U);
store(&v_packet_263,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"COMMAND_REPORT_ID")?,v_packet_263.get()])?)?;
}
Ok(U)
}
// PulsarAresonHidClient_fields @ 0
fn v_PulsarAresonHidClient_fields_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("responseReportId");c.set(obj,key,c.load("m_drivers_pulsar_pulsar_areson_hid",super::m_drivers_pulsar_pulsar_areson_hid::init,"RESPONSE_REPORT_ID")?)?};
}
Ok(U)
}
