// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/redragon/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_redragon_hid","hasConfigCollection",c.func(v_hasConfigCollection_1,false,None,&[]));
c.define("m_drivers_redragon_hid","parseColor",c.func(v_parseColor_7,false,None,&[]));
c.define("m_drivers_redragon_hid","WRITE_DELAY_MS",D(30.0));
c.define("m_drivers_redragon_hid","LIFT_OFF_LEVELS",c.list(&[S("Low"),S("Medium"),S("High")]));
c.define("m_drivers_redragon_hid","BRIGHTNESS",c.list(&[D(33.0),D(67.0),D(100.0)]));
c.define("m_drivers_redragon_hid","SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0),D(4.0),D(5.0),D(6.0),D(7.0),D(8.0)]));
c.define("m_drivers_redragon_hid","M612_MODES",c.list(&[c.list(&[S("static"),S("Static")]),c.list(&[S("breathing"),S("Breathing single")]),c.list(&[S("spectrumBreathing"),S("Breathing random")]),c.list(&[S("wave"),S("Wave")]),c.list(&[S("off"),S("Off")])]));
c.define("m_drivers_redragon_hid","hex",c.func(v_callback_11,false,Some(this),&[]));
c.define("m_drivers_redragon_hid","RedragonHidClient",{let class=c.class("RedragonHidClient",U,c.func(v_RedragonHidClient_fields_252,false,None,&[]),c.func(v_RedragonHidClient_constructor_15,false,None,&[]),&[(true,false,"isSupported",c.func(v_RedragonHidClient_isSupported_18,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_RedragonHidClient_supportedPollingRates_20,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RedragonHidClient_getDpiOptions_22,false,None,&[])),
(false,false,"open",c.func(v_RedragonHidClient_open_24,true,None,&[])),
(false,false,"close",c.func(v_RedragonHidClient_close_25,true,None,&[])),
(false,false,"readStatus",c.func(v_RedragonHidClient_readStatus_26,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_RedragonHidClient_setDpiStageValue_35,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RedragonHidClient_setActiveDpiStage_42,true,None,&[])),
(false,false,"setPollingRate",c.func(v_RedragonHidClient_setPollingRate_45,true,None,&[])),
(false,false,"setProfile",c.func(v_RedragonHidClient_setProfile_52,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_RedragonHidClient_setButtonMapping_59,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_RedragonHidClient_setLiftOffDistance_73,true,None,&[])),
(false,false,"setLighting",c.func(v_RedragonHidClient_setLighting_80,true,None,&[])),
(false,false,"readButtonMappings",c.func(v_RedragonHidClient_readButtonMappings_127,true,None,&[])),
(false,false,"readProfileEffectsLighting",c.func(v_RedragonHidClient_readProfileEffectsLighting_137,true,None,&[])),
(false,false,"readProfileLighting",c.func(v_RedragonHidClient_readProfileLighting_152,true,None,&[])),
(false,false,"readEffectLighting",c.func(v_RedragonHidClient_readEffectLighting_170,true,None,&[])),
(false,false,"readLiftOff",c.func(v_RedragonHidClient_readLiftOff_198,true,None,&[])),
(false,false,"readRange",c.func(v_RedragonHidClient_readRange_201,true,None,&[])),
(false,false,"readSettings",c.func(v_RedragonHidClient_readSettings_207,true,None,&[])),
(false,false,"readActiveProfile",c.func(v_RedragonHidClient_readActiveProfile_220,true,None,&[])),
(false,false,"readBytes",c.func(v_RedragonHidClient_readBytes_223,true,None,&[])),
(false,false,"writeAndConfirm",c.func(v_RedragonHidClient_writeAndConfirm_228,true,None,&[])),
(false,false,"confirm",c.func(v_RedragonHidClient_confirm_234,true,None,&[])),
(false,false,"sendFrame",c.func(v_RedragonHidClient_sendFrame_241,true,None,&[])),
(false,false,"writeSession",c.func(v_RedragonHidClient_writeSession_245,true,None,&[])),
(false,false,"run",c.func(v_RedragonHidClient_run_247,true,None,&[]))]);class});
c.define("m_drivers_redragon_hid","RedragonM612HidClient",{let class=c.class("RedragonM612HidClient",c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"RedragonHidClient")?,U,U,&[]);class});
Ok(U)
}
// callback @ 21
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_6=Cell::new(U);
store(&v_report_6,arg(args,0));
Ok(B(c.eq(c.get(v_report_6.get(),S("reportId"))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_ID")?)))
}
// callback @ 19
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_CONFIG_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_4.get(),S("usage"))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_CONFIG_USAGE")?))}else{left}};if c.truth(left){c.method({let left=c.get(v_collection_4.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"hasConfigCollection")?,U,&[{let left=c.get(v_collection_4.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// hasConfigCollection @ 18
fn v_hasConfigCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// parseColor @ 477
fn v_parseColor_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_8=Cell::new(U);
let v_model_9=Cell::new(U);
store(&v_color_8,arg(args,0));
store(&v_model_9,arg(args,1));
{
let v_match_10=Cell::new(U);
store(&v_match_10,c.method(c.pattern("^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[v_color_8.get()])?);
if c.truth(B(!c.truth(v_match_10.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon "),v_model_9.get(),S(" colour \""),v_color_8.get(),S("\" is not #rrggbb.")])])?);}
return Ok(c.list(&[c.call(c.global("parseInt"),U,&[c.get(v_match_10.get(),D(1.0))?,D(16.0)])?,c.call(c.global("parseInt"),U,&[c.get(v_match_10.get(),D(2.0))?,D(16.0)])?,c.call(c.global("parseInt"),U,&[c.get(v_match_10.get(),D(3.0))?,D(16.0)])?]));
}
Ok(U)
}
// callback @ 24
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_14=Cell::new(U);
store(&v_byte_14,arg(args,0));
Ok(c.method(c.method(v_byte_14.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// callback @ 24
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_12=Cell::new(U);
store(&v_bytes_12,arg(args,0));
Ok(c.method(c.method(c.method(c.global("Array"),S("from"),&[v_bytes_12.get()])?,S("map"),&[c.func(v_callback_13,false,Some(this),&[])])?,S("join"),&[S(" ")])?)
}
// RedragonHidClient_constructor @ 45
fn v_RedragonHidClient_constructor_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_16=Cell::new(U);
store(&v_device_16,arg(args,0));
{
let v_model_17=Cell::new(U);
store(&v_model_17,c.method(c.load("m_redragon_index",super::m_redragon_index::init,"REDRAGON_MODELS")?,S("get"),&[c.get(v_device_16.get(),S("productId"))?])?);
if c.truth(B(!c.truth(v_model_17.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon product 0x"),c.method(c.get(v_device_16.get(),S("productId"))?,S("toString"),&[D(16.0)])?,S(" is not a supported Holtek mouse.")])])?);}
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_16.get())?};
let _={let obj=this;let key=S("model");c.set(obj,key,v_model_17.get())?};
if c.truth({let left=B(c.eq(c.get(this,S("constructor"))?,c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"RedragonHidClient")?));if c.truth(left){B(c.eq(c.get(v_model_17.get(),S("model"))?,S("M612")))}else{left}}){return Ok(c.new_(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"RedragonM612HidClient")?,&[v_device_16.get()])?);}
}
Ok(U)
}
// RedragonHidClient_isSupported @ 57
fn v_RedragonHidClient_isSupported_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_19=Cell::new(U);
store(&v_device_19,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_device_19.get(),S("vendorId"))?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_redragon_index",super::m_redragon_index::init,"REDRAGON_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_19.get(),S("productId"))?])?))){return Ok(B(false));}
return Ok(c.call(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_19.get(),S("collections"))?])?);
}
Ok(U)
}
// RedragonHidClient_supportedPollingRates @ 64
fn v_RedragonHidClient_supportedPollingRates_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_21=Vec::new();v_v_21.extend(c.items(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLLING_RATES")?)?);v_v_21}));
}
Ok(U)
}
// RedragonHidClient_getDpiOptions @ 67
fn v_RedragonHidClient_getDpiOptions_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_23=Vec::new();v_v_23.extend(c.items(c.get(c.get(c.get(this,S("model"))?,S("dpi"))?,S("labels"))?)?);v_v_23}));
}
Ok(U)
}
// RedragonHidClient_open @ 70
fn v_RedragonHidClient_open_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// RedragonHidClient_close @ 74
fn v_RedragonHidClient_close_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 79
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_settings_28=Cell::new(U);
let v_product_29=Cell::new(U);
let v_labels_30=Cell::new(U);
let v_liftOff_31=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_settings_28,c.wait(c.method(this,S("readSettings"),&[])?)?);
store(&v_product_29,c.method(c.load("m_redragon_index",super::m_redragon_index::init,"REDRAGON_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("model"))?,S("productId"))?])?);
store(&v_labels_30,c.get(c.get(c.get(this,S("model"))?,S("dpi"))?,S("labels"))?);
store(&v_liftOff_31,c.wait(c.method(this,S("readLiftOff"),&[])?)?);
return Ok({let v_obj_32=c.obj(&[]);c.set(v_obj_32,S("brand"),S("Redragon"))?;
c.set(v_obj_32,S("name"),c.concat(&[S("Redragon "),c.get(v_product_29.get(),S("name"))?,S("")]))?;
c.set(v_obj_32,S("ui"),c.obj(&[(S("family"),S("redragon")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_STAGE_COUNT")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.get(v_labels_30.get(),D(0.0))?),
(S("maxDpi"),c.get(v_labels_30.get(),D(c.num(c.get(v_labels_30.get(),S("length"))?)-c.num(D(1.0))))?),
(S("stepDpi"),c.get(c.get(c.get(this,S("model"))?,S("dpi"))?,S("step"))?)])),
(S("defaultDisplayName"),c.concat(&[S("Redragon "),c.get(v_product_29.get(),S("name"))?,S("")])),
(S("showAdvancedSection"),B(true))]))?;
c.set(v_obj_32,S("batteryPercent"),Null)?;
c.set(v_obj_32,S("batteryState"),S("Unknown"))?;
c.set(v_obj_32,S("dpi"),c.get(c.get(v_settings_28.get(),S("stages"))?,c.get(v_settings_28.get(),S("activeStage"))?)?)?;
c.set(v_obj_32,S("dpiStages"),c.get(v_settings_28.get(),S("stages"))?)?;
c.set(v_obj_32,S("activeDpiStage"),c.get(v_settings_28.get(),S("activeStage"))?)?;
c.set(v_obj_32,S("pollingRateHz"),c.get(v_settings_28.get(),S("pollingHz"))?)?;
c.set(v_obj_32,S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?)?;
c.set(v_obj_32,S("activeProfile"),c.add(c.get(v_settings_28.get(),S("profile"))?,D(1.0)))?;
c.set(v_obj_32,S("profileCount"),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_COUNT")?)?;
c.copy(v_obj_32,{if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("buttons"))?,U))){c.obj(&[])}else{c.obj(&[(S("buttonMappings"),c.wait(c.method(this,S("readButtonMappings"),&[c.get(v_settings_28.get(),S("profile"))?])?)?),
(S("buttonOptions"),c.list(&{let mut v_v_33=Vec::new();v_v_33.extend(c.items(c.get(c.get(c.get(this,S("model"))?,S("buttons"))?,S("options"))?)?);v_v_33}))])}})?;
c.copy(v_obj_32,{if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("lighting"))?,S("profileEffects")))){c.obj(&[(S("lighting"),c.wait(c.method(this,S("readProfileEffectsLighting"),&[c.get(v_settings_28.get(),S("profile"))?])?)?)])}else{{if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("lighting"))?,S("profile")))){c.obj(&[(S("lighting"),c.wait(c.method(this,S("readProfileLighting"),&[c.get(v_settings_28.get(),S("profile"))?])?)?)])}else{{if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("lighting"))?,S("effect")))){c.obj(&[(S("lighting"),c.wait(c.method(this,S("readEffectLighting"),&[])?)?)])}else{c.obj(&[])}}}}}})?;
c.set(v_obj_32,S("connectionType"),S("Wired"))?;
c.set(v_obj_32,S("liftOffDistance"),v_liftOff_31.get())?;
c.copy(v_obj_32,{if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("liftOffAddress"))?,U))){c.obj(&[])}else{c.obj(&[(S("supportedLiftOffDistances"),c.list(&{let mut v_v_34=Vec::new();v_v_34.extend(c.items(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"LIFT_OFF_LEVELS")?)?);v_v_34}))])}})?;
c.set(v_obj_32,S("firmware"),c.list(&[]))?;v_obj_32});
}
Ok(U)
}
// RedragonHidClient_readStatus @ 78
fn v_RedragonHidClient_readStatus_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_27,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 137
fn v_callback_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_36=caps[0];
let v_code_38=caps[1];


{
let v_address_40=Cell::new(U);
let v_slot_41=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_address_40,c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonSlotAddress")?,U,&[c.wait(c.method(this,S("readActiveProfile"),&[])?)?,c.val(v_stage_36)])?);
store(&v_slot_41,c.wait(c.method(this,S("readBytes"),&[v_address_40.get(),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_SLOT_LENGTH")?])?)?);
let _=c.wait(c.method(this,S("writeAndConfirm"),&[v_address_40.get(),c.list(&[c.get(v_slot_41.get(),D(0.0))?,c.get(c.val(v_code_38),S("value"))?,c.get(c.val(v_code_38),S("range"))?,c.get(c.val(v_code_38),S("value"))?,c.get(c.val(v_code_38),S("range"))?])])?)?;
return Ok(c.get(c.val(v_code_38),S("dpi"))?);
}
Ok(U)
}
// RedragonHidClient_setDpiStageValue @ 133
fn v_RedragonHidClient_setDpiStageValue_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_36=c.slot(U);
let v_dpi_37=Cell::new(U);
c.assign(v_stage_36,arg(args,0));
store(&v_dpi_37,arg(args,1));
{
let v_code_38=c.slot(U);
c.assign(v_code_38,c.method(c.get(c.get(this,S("model"))?,S("dpi"))?,S("encode"),&[v_dpi_37.get()])?);
let _=c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonSlotAddress")?,U,&[D(0.0),c.val(v_stage_36)])?;
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_39,true,Some(this),&[v_stage_36,v_code_38])])?)?);
}
Ok(U)
}
// callback @ 150
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_43=caps[0];


{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("writeAndConfirm"),&[c.get(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_BASES")?,c.wait(c.method(this,S("readActiveProfile"),&[])?)?)?,c.list(&[c.val(v_stage_43)])])?)?;
return Ok(c.val(v_stage_43));
}
Ok(U)
}
// RedragonHidClient_setActiveDpiStage @ 146
fn v_RedragonHidClient_setActiveDpiStage_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_43=c.slot(U);
c.assign(v_stage_43,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_43)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_43),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_43),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon DPI stage "),c.val(v_stage_43),S(" is outside 0-"),D(c.num(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_44,true,Some(this),&[v_stage_43])])?)?);
}
Ok(U)
}
// callback @ 162
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_47=caps[0];
let v_hz_46=caps[1];


{
let v_address_49=Cell::new(U);
let v_next_50=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_address_49,c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonPollAddress")?,U,&[c.wait(c.method(this,S("readActiveProfile"),&[])?)?])?);
let v_v_51=c.wait(c.method(this,S("readBytes"),&[v_address_49.get(),D(2.0)])?)?;store(&v_next_50,c.get(v_v_51,D(1.0))?);
let _=c.wait(c.method(this,S("writeAndConfirm"),&[v_address_49.get(),c.list(&[c.val(v_code_47),v_next_50.get()])])?)?;
return Ok(c.val(v_hz_46));
}
Ok(U)
}
// RedragonHidClient_setPollingRate @ 157
fn v_RedragonHidClient_setPollingRate_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_46=c.slot(U);
c.assign(v_hz_46,arg(args,0));
{
let v_code_47=c.slot(U);
c.assign(v_code_47,c.get(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLLING_CODES")?,c.val(v_hz_46))?);
if c.truth(B(c.eq(c.val(v_code_47),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon polling rate "),c.val(v_hz_46),S(" Hz is not offered; supported: "),c.method(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLLING_RATES")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_48,true,Some(this),&[v_code_47,v_hz_46])])?)?);
}
Ok(U)
}
// callback @ 179
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_53=caps[0];


{
let v_current_55=Cell::new(U);
let v_next_56=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_current_55,c.wait(c.method(this,S("readBytes"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_ACTIVE_PROFILE_ADDRESS")?,D(2.0)])?)?);
store(&v_next_56,c.list(&[D(c.num(c.val(v_profile_53))-c.num(D(1.0))),c.get(v_current_55.get(),D(1.0))?]));
let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeWrite")?,U,&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_ACTIVE_PROFILE_ADDRESS")?,v_next_56.get()])?])?)?;
let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeCommit")?,U,&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_SELECT_CODE")?])?])?)?;
{'v_loop_57: for elem in c.items(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_COMMIT_CODES")?)?{c.step()?;let v_code_58=Cell::new(U);store(&v_code_58,elem);'v_loop_57_next: {let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeCommit")?,U,&[v_code_58.get()])?])?)?;}}}
let _=c.wait(c.method(this,S("confirm"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_ACTIVE_PROFILE_ADDRESS")?,v_next_56.get()])?)?;
}
Ok(U)
}
// RedragonHidClient_setProfile @ 175
fn v_RedragonHidClient_setProfile_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_53=c.slot(U);
c.assign(v_profile_53,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profile_53)])?));if !c.truth(left){B(c.cmp(c.val(v_profile_53),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profile_53),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon profile "),c.val(v_profile_53),S(" is outside 1-"),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_COUNT")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_54,true,Some(this),&[v_profile_53])])?)?;
}
Ok(U)
}
// callback @ 208
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_60=caps[0];
let v_name_70=Cell::new(U);
let v_assigned_71=Cell::new(U);
let v_v_72=arg(args,0);store(&v_name_70,c.get(v_v_72,D(0.0))?);store(&v_assigned_71,c.get(v_v_72,D(1.0))?);
Ok({let left=B(!c.eq(v_name_70.get(),c.val(v_button_60)));if c.truth(left){B(c.eq(v_assigned_71.get(),S("Left click")))}else{left}})
}
// callback @ 203
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_61=caps[0];
let v_button_60=caps[1];
let v_buttons_62=caps[2];
let v_slot_63=caps[3];
let v_value_64=caps[4];


{
let v_profile_66=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_profile_66,c.wait(c.method(this,S("readActiveProfile"),&[])?)?);
if c.truth(B(!c.eq(c.val(v_action_61),S("Left click")))){{
let v_mappings_67=Cell::new(U);
let v_others_68=Cell::new(U);
store(&v_mappings_67,c.wait(c.method(this,S("readButtonMappings"),&[v_profile_66.get()])?)?);
store(&v_others_68,c.method(c.method(c.global("Object"),S("entries"),&[v_mappings_67.get()])?,S("filter"),&[c.func(v_callback_69,false,Some(this),&[v_button_60])])?);
if c.truth({let left=B(c.eq(c.get(v_mappings_67.get(),c.val(v_button_60))?,S("Left click")));if c.truth(left){B(c.eq(c.get(v_others_68.get(),S("length"))?,D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("Keep Left click on at least one button, or the mouse cannot click.")])?);
}}
}}
let _=c.wait(c.method(this,S("writeAndConfirm"),&[c.add(c.get(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_BUTTON_BASES")?,v_profile_66.get())?,c.get(c.get(c.val(v_buttons_62),S("offsets"))?,c.val(v_slot_63))?),c.val(v_value_64)])?)?;
}
Ok(U)
}
// RedragonHidClient_setButtonMapping @ 195
fn v_RedragonHidClient_setButtonMapping_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_60=c.slot(U);
let v_action_61=c.slot(U);
c.assign(v_button_60,arg(args,0));
c.assign(v_action_61,arg(args,1));
{
let v_buttons_62=c.slot(U);
let v_slot_63=c.slot(U);
let v_value_64=c.slot(U);
c.assign(v_buttons_62,c.get(c.get(this,S("model"))?,S("buttons"))?);
if c.truth(B(c.eq(c.val(v_buttons_62),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),c.get(c.get(this,S("model"))?,S("model"))?,S(" has no captured button layout.")])])?);}
c.assign(v_slot_63,c.method(c.get(c.val(v_buttons_62),S("names"))?,S("indexOf"),&[c.val(v_button_60)])?);
if c.truth(B(c.cmp(c.val(v_slot_63),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),c.get(c.get(this,S("model"))?,S("model"))?,S(" has no button named \""),c.val(v_button_60),S("\".")])])?);}
c.assign(v_value_64,c.method(c.val(v_buttons_62),S("encode"),&[c.val(v_action_61)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_65,true,Some(this),&[v_action_61,v_button_60,v_buttons_62,v_slot_63,v_value_64])])?)?;
}
Ok(U)
}
// callback @ 224
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_75=caps[0];
let v_level_76=caps[1];


{
let v_next_78=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
let v_v_79=c.wait(c.method(this,S("readBytes"),&[c.val(v_address_75),D(2.0)])?)?;store(&v_next_78,c.get(v_v_79,D(1.0))?);
let _=c.wait(c.method(this,S("writeAndConfirm"),&[c.val(v_address_75),c.list(&[c.val(v_level_76),v_next_78.get()])])?)?;
}
Ok(U)
}
// RedragonHidClient_setLiftOffDistance @ 217
fn v_RedragonHidClient_setLiftOffDistance_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_74=Cell::new(U);
store(&v_value_74,arg(args,0));
{
let v_address_75=c.slot(U);
let v_level_76=c.slot(U);
c.assign(v_address_75,c.get(c.get(this,S("model"))?,S("liftOffAddress"))?);
if c.truth(B(c.eq(c.val(v_address_75),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),c.get(c.get(this,S("model"))?,S("model"))?,S(" has no lift-off setting.")])])?);}
c.assign(v_level_76,c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"LIFT_OFF_LEVELS")?,S("indexOf"),&[v_value_74.get()])?);
if c.truth(B(c.cmp(c.val(v_level_76),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon lift-off \""),v_value_74.get(),S("\" is not Low, Medium, or High.")])])?);}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_77,true,Some(this),&[v_address_75,v_level_76])])?)?;
return Ok(v_value_74.get());
}
Ok(U)
}
// callback @ 252
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_81=caps[0];
let v_candidate_89=Cell::new(U);
store(&v_candidate_89,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_89.get(),S("name"))?,c.get(c.val(v_lighting_81),S("mode"))?)))
}
// callback @ 255
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_87=caps[0];
let v_table_84=caps[1];
let v_rgb_83=caps[2];


{
let v_address_91=Cell::new(U);
let v_block_92=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_address_91,c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724LightingAddress")?,U,&[c.wait(c.method(this,S("readActiveProfile"),&[])?)?])?);
store(&v_block_92,c.list(&{let mut v_v_93=Vec::new();v_v_93.extend(c.items(c.wait(c.method(this,S("readBytes"),&[v_address_91.get(),c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_LIGHTING_BLOCK_LENGTH")?])?)?)?);v_v_93}));
let _={let obj=v_block_92.get();let key=D(4.0);c.set(obj,key,c.get(c.val(v_info_87),S("mode"))?)?};
let _={let obj=v_block_92.get();let key=D(6.0);c.set(obj,key,c.get(c.val(v_info_87),S("kind"))?)?};
let _={let obj=v_block_92.get();let key=D(5.0);c.set(obj,key,{if c.truth(c.get(c.val(v_info_87),S("animated"))?){{let left=c.get(v_block_92.get(),D(5.0))?;if !c.truth(left){c.get(c.val(v_table_84),S("defaultSpeed"))?}else{left}}}else{D(0.0)}})?};
let _={let obj=v_block_92.get();let key=D(7.0);c.set(obj,key,c.get(c.val(v_table_84),S("fixedByte7"))?)?};
if c.truth({let left=c.get(c.val(v_info_87),S("color"))?;if c.truth(left){c.val(v_rgb_83)}else{left}}){let _=c.method(v_block_92.get(),S("splice"),&{let mut v_v_94=Vec::new();v_v_94.push(D(1.0));v_v_94.push(D(3.0));v_v_94.extend(c.items(c.val(v_rgb_83))?);v_v_94})?;}
let _=c.wait(c.method(this,S("writeAndConfirm"),&[v_address_91.get(),v_block_92.get()])?)?;
}
Ok(U)
}
// callback @ 270
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_81=caps[0];
let v_candidate_97=Cell::new(U);
store(&v_candidate_97,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_97.get(),S("name"))?,c.get(c.val(v_lighting_81),S("mode"))?)))
}
// callback @ 273
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_95=caps[0];
let v_rgb_83=caps[1];
let v_lighting_81=caps[2];


{
let v_address_99=Cell::new(U);
let v_block_100=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_address_99,c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724LightingAddress")?,U,&[c.wait(c.method(this,S("readActiveProfile"),&[])?)?])?);
store(&v_block_100,c.list(&{let mut v_v_101=Vec::new();v_v_101.extend(c.items(c.wait(c.method(this,S("readBytes"),&[v_address_99.get(),c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_LIGHTING_BLOCK_LENGTH")?])?)?)?);v_v_101}));
let _={let obj=v_block_100.get();let key=D(4.0);c.set(obj,key,c.get(c.val(v_info_95),S("mode"))?)?};
let _={let obj=v_block_100.get();let key=D(6.0);c.set(obj,key,c.get(c.val(v_info_95),S("kind"))?)?};
if c.truth({let left=c.get(c.val(v_info_95),S("color"))?;if c.truth(left){c.val(v_rgb_83)}else{left}}){let _=c.method(v_block_100.get(),S("splice"),&{let mut v_v_102=Vec::new();v_v_102.push(D(1.0));v_v_102.push(D(3.0));v_v_102.extend(c.items(c.val(v_rgb_83))?);v_v_102})?;}
if c.truth({let left=c.get(c.val(v_info_95),S("speed"))?;if c.truth(left){B(!c.loose(c.get(c.val(v_lighting_81),S("speed"))?,Null))}else{left}}){let _={let obj=v_block_100.get();let key=D(5.0);c.set(obj,key,D(c.num(c.add(c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?,S("length"))?,D(1.0)))-c.num(c.get(c.val(v_lighting_81),S("speed"))?)))?};}
if c.truth(B(!c.loose(c.get(c.val(v_lighting_81),S("brightness"))?,Null))){let _={let obj=v_block_100.get();let key=D(7.0);c.set(obj,key,c.add(c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"BRIGHTNESS")?,S("indexOf"),&[c.get(c.val(v_lighting_81),S("brightness"))?])?,D(1.0)))?};}
let _=c.wait(c.method(this,S("writeAndConfirm"),&[v_address_99.get(),v_block_100.get()])?)?;
}
Ok(U)
}
// callback @ 289
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_81=caps[0];
let v_mode_105=Cell::new(U);
let v_v_106=arg(args,0);store(&v_mode_105,c.get(v_v_106,D(1.0))?);
Ok(B(c.eq(v_mode_105.get(),c.get(c.val(v_lighting_81),S("mode"))?)))
}
// callback @ 292
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_85=caps[0];
let v_candidate_108=Cell::new(U);
store(&v_candidate_108,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_108.get(),S("effect"))?,c.val(v_effect_85))))
}
// callback @ 311
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_writes_112=caps[0];


{

{'v_loop_117: for elem in c.items(c.val(v_writes_112))?{c.step()?;let v_address_118=Cell::new(U);
let v_data_119=Cell::new(U);let v_v_120=elem;store(&v_address_118,c.get(v_v_120,D(0.0))?);store(&v_data_119,c.get(v_v_120,D(1.0))?);'v_loop_117_next: {let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeWrite")?,U,&[v_address_118.get(),v_data_119.get()])?])?)?;}}}
{'v_loop_121: for elem in c.items(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_COMMIT_CODES")?)?{c.step()?;let v_code_122=Cell::new(U);store(&v_code_122,elem);'v_loop_121_next: {let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeCommit")?,U,&[v_code_122.get()])?])?)?;}}}
}
Ok(U)
}
// callback @ 293
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_86=caps[0];
let v_rgb_83=caps[1];
let v_lighting_81=caps[2];


{
let v_shown_110=Cell::new(U);
let v_selector_111=Cell::new(U);
let v_writes_112=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_shown_110,c.wait(c.method(this,S("readEffectLighting"),&[])?)?);
store(&v_selector_111,c.wait(c.method(this,S("readBytes"),&[c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_LIGHTING_EFFECT_ADDRESS")?,D(2.0)])?)?);
c.assign(v_writes_112,c.list(&[]));
if c.truth(B(!c.eq(c.get(c.val(v_info_86),S("block"))?,Null))){{
let v_block_113=Cell::new(U);
store(&v_block_113,c.list(&{let mut v_v_114=Vec::new();v_v_114.extend(c.items(c.wait(c.method(this,S("readBytes"),&[c.get(c.val(v_info_86),S("block"))?,c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_LIGHTING_BLOCK_LENGTH")?])?)?)?);v_v_114}));
if c.truth({let left={let left=c.get(c.val(v_info_86),S("color"))?;if c.truth(left){c.val(v_rgb_83)}else{left}};if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_81),S("color"))?,c.get(v_shown_110.get(),S("color"))?))}else{left}}){let _=c.method(v_block_113.get(),S("splice"),&{let mut v_v_115=Vec::new();v_v_115.push(D(1.0));v_v_115.push(D(3.0));v_v_115.extend(c.items(c.val(v_rgb_83))?);v_v_115})?;}
if c.truth({let left={let left=c.get(c.val(v_info_86),S("speed"))?;if c.truth(left){B(!c.loose(c.get(c.val(v_lighting_81),S("speed"))?,Null))}else{left}};if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_81),S("speed"))?,c.get(v_shown_110.get(),S("speed"))?))}else{left}}){{

let _={let obj=v_block_113.get();let key=D(5.0);c.set(obj,key,D(c.num(c.add(c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?,S("length"))?,D(1.0)))-c.num(c.get(c.val(v_lighting_81),S("speed"))?)))?};
}}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_81),S("brightness"))?,Null));if c.truth(left){B(!c.eq(c.get(c.val(v_lighting_81),S("brightness"))?,c.get(v_shown_110.get(),S("brightness"))?))}else{left}}){{

let _={let obj=v_block_113.get();let key=D(7.0);c.set(obj,key,c.add(c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"BRIGHTNESS")?,S("indexOf"),&[c.get(c.val(v_lighting_81),S("brightness"))?])?,D(1.0)))?};
}}
let _=c.method(c.val(v_writes_112),S("push"),&[c.list(&[c.get(c.val(v_info_86),S("block"))?,v_block_113.get()])])?;
}}
let _=c.method(c.val(v_writes_112),S("push"),&[c.list(&[c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_LIGHTING_EFFECT_ADDRESS")?,c.list(&[c.get(c.val(v_info_86),S("bit"))?,c.get(v_selector_111.get(),D(1.0))?])])])?;
let _=c.wait(c.method(this,S("writeSession"),&[c.func(v_callback_116,true,Some(this),&[v_writes_112])])?)?;
{'v_loop_123: for elem in c.items(c.val(v_writes_112))?{c.step()?;let v_address_124=Cell::new(U);
let v_data_125=Cell::new(U);let v_v_126=elem;store(&v_address_124,c.get(v_v_126,D(0.0))?);store(&v_data_125,c.get(v_v_126,D(1.0))?);'v_loop_123_next: {let _=c.wait(c.method(this,S("confirm"),&[v_address_124.get(),v_data_125.get()])?)?;}}}
}
Ok(U)
}
// RedragonHidClient_setLighting @ 238
fn v_RedragonHidClient_setLighting_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_81=c.slot(U);
c.assign(v_lighting_81,arg(args,0));
{
let v_model_82=Cell::new(U);
let v_rgb_83=c.slot(U);
let v_table_84=c.slot(U);
let v_effect_85=c.slot(U);
let v_info_86=c.slot(U);
store(&v_model_82,c.get(c.get(this,S("model"))?,S("model"))?);
if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("lighting"))?,U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),v_model_82.get(),S(" has no captured lighting layout.")])])?);
}}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_81),S("speed"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?,S("includes"),&[c.get(c.val(v_lighting_81),S("speed"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon "),v_model_82.get(),S(" lighting speed "),c.get(c.val(v_lighting_81),S("speed"))?,S(" is outside 1-"),c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?,S("length"))?,S(".")])])?);
}}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_81),S("brightness"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"BRIGHTNESS")?,S("includes"),&[c.get(c.val(v_lighting_81),S("brightness"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Redragon "),v_model_82.get(),S(" brightness "),c.get(c.val(v_lighting_81),S("brightness"))?,S("% is not one of "),c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"BRIGHTNESS")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
c.assign(v_rgb_83,{if c.truth(B(c.loose(c.get(c.val(v_lighting_81),S("color"))?,Null))){Null}else{c.call(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"parseColor")?,U,&[c.get(c.val(v_lighting_81),S("color"))?,v_model_82.get()])?}});
c.assign(v_table_84,c.get(c.get(this,S("model"))?,S("profileEffects"))?);
if c.truth({let left=B(c.eq(c.get(c.get(this,S("model"))?,S("lighting"))?,S("profileEffects")));if c.truth(left){c.val(v_table_84)}else{left}}){{
let v_info_87=c.slot(U);
c.assign(v_info_87,c.method(c.get(c.val(v_table_84),S("effects"))?,S("find"),&[c.func(v_callback_88,false,Some(this),&[v_lighting_81])])?);
if c.truth(B(!c.truth(c.val(v_info_87)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),v_model_82.get(),S(" has no \""),c.get(c.val(v_lighting_81),S("mode"))?,S("\" lighting effect.")])])?);}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_90,true,Some(this),&[v_info_87,v_table_84,v_rgb_83])])?)?;
return Ok(U);
}}
if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("lighting"))?,S("profile")))){{
let v_info_95=c.slot(U);
c.assign(v_info_95,c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_EFFECTS")?,S("find"),&[c.func(v_callback_96,false,Some(this),&[v_lighting_81])])?);
if c.truth(B(!c.truth(c.val(v_info_95)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),v_model_82.get(),S(" has no \""),c.get(c.val(v_lighting_81),S("mode"))?,S("\" lighting effect.")])])?);}
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_98,true,Some(this),&[v_info_95,v_rgb_83,v_lighting_81])])?)?;
return Ok(U);
}}
c.assign(v_effect_85,'v_opt_103: {c.get({let optional=c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"M612_MODES")?,S("find"),&[c.func(v_callback_104,false,Some(this),&[v_lighting_81])])?;if optional.nil(){break 'v_opt_103 U;}optional},D(0.0))?});
if c.truth(B(!c.truth(c.val(v_effect_85)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),v_model_82.get(),S(" has no \""),c.get(c.val(v_lighting_81),S("mode"))?,S("\" lighting effect.")])])?);}
c.assign(v_info_86,c.method(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_EFFECTS")?,S("find"),&[c.func(v_callback_107,false,Some(this),&[v_effect_85])])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_109,true,Some(this),&[v_info_86,v_rgb_83,v_lighting_81])])?)?;
}
Ok(U)
}
// callback @ 326
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_offsets_130=caps[0];
let v_bytes_132=caps[1];
let v_decode_131=caps[2];
let v_name_135=Cell::new(U);
let v_slot_136=Cell::new(U);
store(&v_name_135,arg(args,0));
store(&v_slot_136,arg(args,1));
Ok(c.list(&[v_name_135.get(),c.call(c.val(v_decode_131),U,&[c.method(c.val(v_bytes_132),S("subarray"),&[c.get(c.val(v_offsets_130),v_slot_136.get())?,c.add(c.get(c.val(v_offsets_130),v_slot_136.get())?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_BUTTON_LENGTH")?)])?])?]))
}
// RedragonHidClient_readButtonMappings @ 322
fn v_RedragonHidClient_readButtonMappings_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_128=Cell::new(U);
store(&v_profile_128,arg(args,0));
{
let v_names_129=Cell::new(U);
let v_offsets_130=c.slot(U);
let v_decode_131=c.slot(U);
let v_bytes_132=c.slot(U);
let v_v_133=c.get(c.get(this,S("model"))?,S("buttons"))?;store(&v_names_129,c.get(v_v_133,S("names"))?);c.assign(v_offsets_130,c.get(v_v_133,S("offsets"))?);c.assign(v_decode_131,c.get(v_v_133,S("decode"))?);
c.assign(v_bytes_132,c.wait(c.method(this,S("readRange"),&[c.get(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_BUTTON_BASES")?,v_profile_128.get())?,c.add(c.method(c.val(v_offsets_130),S("at"),&[D(-c.num(D(1.0)))])?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_BUTTON_LENGTH")?)])?)?);
return Ok(c.method(c.global("Object"),S("fromEntries"),&[c.method(v_names_129.get(),S("map"),&[c.func(v_callback_134,false,Some(this),&[v_offsets_130,v_bytes_132,v_decode_131])])?])?);
}
Ok(U)
}
// callback @ 332
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_block_140=caps[0];
let v_effect_144=Cell::new(U);
store(&v_effect_144,arg(args,0));
Ok({let left=B(c.eq(c.get(v_effect_144.get(),S("mode"))?,c.get(c.val(v_block_140),D(4.0))?));if c.truth(left){B(c.eq(c.get(v_effect_144.get(),S("kind"))?,c.get(c.val(v_block_140),D(6.0))?))}else{left}})
}
// callback @ 335
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_146=Cell::new(U);
store(&v_effect_146,arg(args,0));
Ok(c.get(v_effect_146.get(),S("name"))?)
}
// callback @ 339
fn v_callback_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_149=Cell::new(U);
store(&v_effect_149,arg(args,0));
Ok(c.get(v_effect_149.get(),S("name"))?)
}
// callback @ 339
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_151=Cell::new(U);
store(&v_effect_151,arg(args,0));
Ok(c.get(v_effect_151.get(),S("color"))?)
}
// RedragonHidClient_readProfileEffectsLighting @ 329
fn v_RedragonHidClient_readProfileEffectsLighting_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_138=Cell::new(U);
store(&v_profile_138,arg(args,0));
{
let v_effects_139=Cell::new(U);
let v_block_140=c.slot(U);
let v_info_141=Cell::new(U);
let v_v_142=c.get(c.get(this,S("model"))?,S("profileEffects"))?;store(&v_effects_139,c.get(v_v_142,S("effects"))?);
c.assign(v_block_140,c.wait(c.method(this,S("readBytes"),&[c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724LightingAddress")?,U,&[v_profile_138.get()])?,c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_LIGHTING_BLOCK_LENGTH")?])?)?);
store(&v_info_141,c.method(v_effects_139.get(),S("find"),&[c.func(v_callback_143,false,Some(this),&[v_block_140])])?);
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.method(v_effects_139.get(),S("map"),&[c.func(v_callback_145,false,Some(this),&[])])?),
(S("mode"),{let left='v_opt_147: {c.get({let optional=v_info_141.get();if optional.nil(){break 'v_opt_147 U;}optional},S("name"))?};if left.nil(){Null}else{left}}),
(S("color"),c.concat(&[S("#"),c.method(c.call(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"hex")?,U,&[c.method(c.val(v_block_140),S("subarray"),&[D(1.0),D(4.0)])?])?,S("replaceAll"),&[S(" "),S("")])?,S("")])),
(S("color2"),Null),
(S("colorModes"),c.method(c.method(v_effects_139.get(),S("filter"),&[c.func(v_callback_150,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_148,false,Some(this),&[])])?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)]));
}
Ok(U)
}
// callback @ 353
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_158=Cell::new(U);
store(&v_effect_158,arg(args,0));
Ok(c.get(v_effect_158.get(),S("name"))?)
}
// callback @ 357
fn v_callback_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_161=Cell::new(U);
store(&v_effect_161,arg(args,0));
Ok(c.get(v_effect_161.get(),S("name"))?)
}
// callback @ 357
fn v_callback_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_163=Cell::new(U);
store(&v_effect_163,arg(args,0));
Ok(c.get(v_effect_163.get(),S("color"))?)
}
// callback @ 359
fn v_callback_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_165=Cell::new(U);
store(&v_effect_165,arg(args,0));
Ok(c.get(v_effect_165.get(),S("name"))?)
}
// callback @ 359
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_167=Cell::new(U);
store(&v_effect_167,arg(args,0));
Ok(c.get(v_effect_167.get(),S("speed"))?)
}
// RedragonHidClient_readProfileLighting @ 347
fn v_RedragonHidClient_readProfileLighting_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_153=Cell::new(U);
store(&v_profile_153,arg(args,0));
{
let v_block_154=Cell::new(U);
let v_info_155=Cell::new(U);
let v_lit_156=Cell::new(U);
store(&v_block_154,c.wait(c.method(this,S("readBytes"),&[c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724LightingAddress")?,U,&[v_profile_153.get()])?,c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_LIGHTING_BLOCK_LENGTH")?])?)?);
store(&v_info_155,c.call(c.load("m_redragon_m724",super::m_redragon_m724::init,"redragonM724EffectForBlock")?,U,&[v_block_154.get()])?);
store(&v_lit_156,{let left=B(!c.eq(v_info_155.get(),U));if c.truth(left){B(!c.eq(c.get(v_info_155.get(),S("name"))?,S("Off")))}else{left}});
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_EFFECTS")?,S("map"),&[c.func(v_callback_157,false,Some(this),&[])])?),
(S("mode"),{let left='v_opt_159: {c.get({let optional=v_info_155.get();if optional.nil(){break 'v_opt_159 U;}optional},S("name"))?};if left.nil(){Null}else{left}}),
(S("color"),c.concat(&[S("#"),c.method(c.call(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"hex")?,U,&[c.method(v_block_154.get(),S("subarray"),&[D(1.0),D(4.0)])?])?,S("replaceAll"),&[S(" "),S("")])?,S("")])),
(S("color2"),Null),
(S("colorModes"),c.method(c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_EFFECTS")?,S("filter"),&[c.func(v_callback_162,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_160,false,Some(this),&[])])?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.method(c.method(c.load("m_redragon_m724",super::m_redragon_m724::init,"REDRAGON_M724_EFFECTS")?,S("filter"),&[c.func(v_callback_166,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_164,false,Some(this),&[])])?),
(S("speeds"),c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?),
(S("speed"),{if c.truth({let left={let left='v_opt_168: {c.get({let optional=v_info_155.get();if optional.nil(){break 'v_opt_168 U;}optional},S("speed"))?};if c.truth(left){B(c.cmp(c.get(v_block_154.get(),D(5.0))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_block_154.get(),D(5.0))?,c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?,S("length"))?)<=0.0)}else{left}}){D(c.num(c.add(c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?,S("length"))?,D(1.0)))-c.num(c.get(v_block_154.get(),D(5.0))?))}else{Null}}),
(S("brightness"),{if c.truth(v_lit_156.get()){{let left=c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"BRIGHTNESS")?,D(c.num(c.get(v_block_154.get(),D(7.0))?)-c.num(D(1.0))))?;if left.nil(){Null}else{left}}}else{Null}}),
(S("brightnessLevels"),{if c.truth(v_lit_156.get()){c.list(&{let mut v_v_169=Vec::new();v_v_169.extend(c.items(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"BRIGHTNESS")?)?);v_v_169})}else{U}})]));
}
Ok(U)
}
// callback @ 371
fn v_callback_179(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_info_172=caps[0];
let v_effect_180=Cell::new(U);
let v_v_181=arg(args,0);store(&v_effect_180,c.get(v_v_181,D(0.0))?);
Ok(B(c.eq(v_effect_180.get(),'v_opt_182: {c.get({let optional=c.val(v_info_172);if optional.nil(){break 'v_opt_182 U;}optional},S("effect"))?})))
}
// callback @ 372
fn v_callback_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_m_186=Cell::new(U);
let v_v_187=arg(args,0);store(&v_m_186,c.get(v_v_187,D(1.0))?);
Ok(v_m_186.get())
}
// callback @ 372
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_189=caps[0];
let v_e_192=Cell::new(U);
store(&v_e_192,arg(args,0));
Ok(B(c.eq(c.get(v_e_192.get(),S("effect"))?,c.val(v_effect_189))))
}
// callback @ 372
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_key_184=caps[0];
let v_effect_189=c.slot(U);
let v_v_190=arg(args,0);c.assign(v_effect_189,c.get(v_v_190,D(0.0))?);
Ok(c.get(c.method(c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_EFFECTS")?,S("find"),&[c.func(v_callback_191,false,Some(this),&[v_effect_189])])?,c.val(v_key_184))?)
}
// callback @ 372
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_key_184=c.slot(U);
c.assign(v_key_184,arg(args,0));
Ok(c.method(c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"M612_MODES")?,S("filter"),&[c.func(v_callback_188,false,Some(this),&[v_key_184])])?,S("map"),&[c.func(v_callback_185,false,Some(this),&[])])?)
}
// callback @ 375
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_m_194=Cell::new(U);
let v_v_195=arg(args,0);store(&v_m_194,c.get(v_v_195,D(1.0))?);
Ok(v_m_194.get())
}
// RedragonHidClient_readEffectLighting @ 367
fn v_RedragonHidClient_readEffectLighting_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_bit_171=Cell::new(U);
let v_info_172=c.slot(U);
let v_block_173=Cell::new(U);
let v_mode_174=Cell::new(U);
let v_modesWhere_175=Cell::new(U);
let v_v_176=c.wait(c.method(this,S("readBytes"),&[c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_LIGHTING_EFFECT_ADDRESS")?,D(1.0)])?)?;store(&v_bit_171,c.get(v_v_176,D(0.0))?);
c.assign(v_info_172,c.call(c.load("m_redragon_m612",super::m_redragon_m612::init,"redragonM612EffectForBit")?,U,&[{let left=v_bit_171.get();if left.nil(){D(-c.num(D(1.0)))}else{left}}])?);
store(&v_block_173,{if c.truth(B(!c.loose('v_opt_177: {c.get({let optional=c.val(v_info_172);if optional.nil(){break 'v_opt_177 U;}optional},S("block"))?},Null))){c.wait(c.method(this,S("readBytes"),&[c.get(c.val(v_info_172),S("block"))?,c.load("m_redragon_m612",super::m_redragon_m612::init,"REDRAGON_M612_LIGHTING_BLOCK_LENGTH")?])?)?}else{Null}});
store(&v_mode_174,{let left='v_opt_178: {c.get({let optional=c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"M612_MODES")?,S("find"),&[c.func(v_callback_179,false,Some(this),&[v_info_172])])?;if optional.nil(){break 'v_opt_178 U;}optional},D(1.0))?};if left.nil(){Null}else{left}});
store(&v_modesWhere_175,c.func(v_callback_183,false,Some(this),&[]));
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.method(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"M612_MODES")?,S("map"),&[c.func(v_callback_193,false,Some(this),&[])])?),
(S("mode"),v_mode_174.get()),
(S("color"),{if c.truth(v_block_173.get()){c.concat(&[S("#"),c.method(c.call(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"hex")?,U,&[c.method(v_block_173.get(),S("subarray"),&[D(1.0),D(4.0)])?])?,S("replaceAll"),&[S(" "),S("")])?,S("")])}else{Null}}),
(S("color2"),Null),
(S("colorModes"),c.call(v_modesWhere_175.get(),U,&[S("color")])?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.call(v_modesWhere_175.get(),U,&[S("speed")])?),
(S("speeds"),c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?),
(S("speed"),{if c.truth({let left={let left={let left=v_block_173.get();if c.truth(left){'v_opt_196: {c.get({let optional=c.val(v_info_172);if optional.nil(){break 'v_opt_196 U;}optional},S("speed"))?}}else{left}};if c.truth(left){B(c.cmp(c.get(v_block_173.get(),D(5.0))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_block_173.get(),D(5.0))?,c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?,S("length"))?)<=0.0)}else{left}}){D(c.num(c.add(c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"SPEEDS")?,S("length"))?,D(1.0)))-c.num(c.get(v_block_173.get(),D(5.0))?))}else{Null}}),
(S("brightness"),{if c.truth(v_block_173.get()){{let left=c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"BRIGHTNESS")?,D(c.num(c.get(v_block_173.get(),D(7.0))?)-c.num(D(1.0))))?;if left.nil(){Null}else{left}}}else{Null}}),
(S("brightnessLevels"),{if c.truth(B(!c.eq(v_block_173.get(),Null))){c.list(&{let mut v_v_197=Vec::new();v_v_197.extend(c.items(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"BRIGHTNESS")?)?);v_v_197})}else{U}})]));
}
Ok(U)
}
// RedragonHidClient_readLiftOff @ 390
fn v_RedragonHidClient_readLiftOff_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_level_199=Cell::new(U);
if c.truth(B(c.eq(c.get(c.get(this,S("model"))?,S("liftOffAddress"))?,U))){return Ok(Null);}
let v_v_200=c.wait(c.method(this,S("readBytes"),&[c.get(c.get(this,S("model"))?,S("liftOffAddress"))?,D(1.0)])?)?;store(&v_level_199,c.get(v_v_200,D(0.0))?);
return Ok({let left=c.get(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"LIFT_OFF_LEVELS")?,v_level_199.get())?;if left.nil(){Null}else{left}});
}
Ok(U)
}
// RedragonHidClient_readRange @ 397
fn v_RedragonHidClient_readRange_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_202=Cell::new(U);
let v_length_203=Cell::new(U);
store(&v_address_202,arg(args,0));
store(&v_length_203,arg(args,1));
{
let v_out_204=Cell::new(U);
store(&v_out_204,c.new_(c.global("Uint8Array"),&[v_length_203.get()])?);
{let v_offset_206=Cell::new(U);store(&v_offset_206,D(0.0));'v_loop_205: while c.truth(B(c.cmp(v_offset_206.get(),v_length_203.get())<0.0)){c.step()?;'v_loop_205_next: {{

let _=c.method(v_out_204.get(),S("set"),&[c.wait(c.method(this,S("readBytes"),&[c.add(v_address_202.get(),v_offset_206.get()),c.method(c.global("Math"),S("min"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_MAX_TRANSFER")?,D(c.num(v_length_203.get())-c.num(v_offset_206.get()))])?])?)?,v_offset_206.get()])?;
}}let _={let old=v_offset_206.get();let new=c.add(old,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_MAX_TRANSFER")?);store(&v_offset_206,new);new};}}
return Ok(v_out_204.get());
}
Ok(U)
}
// callback @ 417
fn v_callback_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollCode_211=caps[0];
let v_hz_219=Cell::new(U);
store(&v_hz_219,arg(args,0));
Ok(B(c.eq(c.get(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLLING_CODES")?,v_hz_219.get())?,c.val(v_pollCode_211))))
}
// RedragonHidClient_readSettings @ 405
fn v_RedragonHidClient_readSettings_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_208=Cell::new(U);
let v_activeStage_209=Cell::new(U);
let v_stages_210=Cell::new(U);
let v_pollCode_211=c.slot(U);
let v_pollingHz_212=Cell::new(U);
store(&v_profile_208,c.wait(c.method(this,S("readActiveProfile"),&[])?)?);
let v_v_213=c.wait(c.method(this,S("readBytes"),&[c.get(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_BASES")?,v_profile_208.get())?,D(1.0)])?)?;store(&v_activeStage_209,c.get(v_v_213,D(0.0))?);
if c.truth({let left=B(c.eq(v_activeStage_209.get(),U));if !c.truth(left){B(c.cmp(v_activeStage_209.get(),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),c.get(c.get(this,S("model"))?,S("model"))?,S(" reported DPI stage "),v_activeStage_209.get(),S("; expected 0-4.")])])?);
}}
store(&v_stages_210,c.list(&[]));
{let v_stage_215=Cell::new(U);store(&v_stage_215,D(0.0));'v_loop_214: while c.truth(B(c.cmp(v_stage_215.get(),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_214_next: {{
let v_slot_216=Cell::new(U);
store(&v_slot_216,c.wait(c.method(this,S("readBytes"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonSlotAddress")?,U,&[v_profile_208.get(),v_stage_215.get()])?,c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_SLOT_LENGTH")?])?)?);
let _=c.method(v_stages_210.get(),S("push"),&[c.method(c.get(c.get(this,S("model"))?,S("dpi"))?,S("decode"),&[c.get(v_slot_216.get(),D(1.0))?,c.get(v_slot_216.get(),D(2.0))?])?])?;
}}let _={let old=v_stage_215.get();let new=c.add(old,D(1.0));store(&v_stage_215,new);old};}}
let v_v_217=c.wait(c.method(this,S("readBytes"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonPollAddress")?,U,&[v_profile_208.get()])?,D(1.0)])?)?;c.assign(v_pollCode_211,c.get(v_v_217,D(0.0))?);
store(&v_pollingHz_212,c.method(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_POLLING_RATES")?,S("find"),&[c.func(v_callback_218,false,Some(this),&[v_pollCode_211])])?);
if c.truth(B(c.eq(v_pollingHz_212.get(),U))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),c.get(c.get(this,S("model"))?,S("model"))?,S(" reported polling code "),c.val(v_pollCode_211),S("; expected 1, 2, 4, or 8.")])])?);
}}
return Ok(c.obj(&[(S("profile"),v_profile_208.get()),
(S("activeStage"),v_activeStage_209.get()),
(S("stages"),v_stages_210.get()),
(S("pollingHz"),v_pollingHz_212.get())]));
}
Ok(U)
}
// RedragonHidClient_readActiveProfile @ 424
fn v_RedragonHidClient_readActiveProfile_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_221=Cell::new(U);
let v_v_222=c.wait(c.method(this,S("readBytes"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_ACTIVE_PROFILE_ADDRESS")?,D(1.0)])?)?;store(&v_profile_221,c.get(v_v_222,D(0.0))?);
if c.truth({let left=B(c.eq(v_profile_221.get(),U));if !c.truth(left){B(c.cmp(v_profile_221.get(),c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_PROFILE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),c.get(c.get(this,S("model"))?,S("model"))?,S(" reported profile "),v_profile_221.get(),S("; expected 0-4.")])])?);
}}
return Ok(v_profile_221.get());
}
Ok(U)
}
// RedragonHidClient_readBytes @ 431
fn v_RedragonHidClient_readBytes_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_224=Cell::new(U);
let v_length_225=Cell::new(U);
store(&v_address_224,arg(args,0));
store(&v_length_225,arg(args,1));
{
let v_view_226=Cell::new(U);
let v_answer_227=Cell::new(U);
let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeRead")?,U,&[v_address_224.get(),v_length_225.get()])?])?)?;
store(&v_view_226,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_ID")?])?)?);
store(&v_answer_227,c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_226.get(),S("buffer"))?,S("slice"),&[c.get(v_view_226.get(),S("byteOffset"))?,c.add(c.get(v_view_226.get(),S("byteOffset"))?,c.get(v_view_226.get(),S("byteLength"))?)])?])?);
return Ok(c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonDecodeRead")?,U,&[v_answer_227.get(),v_address_224.get(),v_length_225.get(),c.get(c.get(this,S("model"))?,S("replyAddressBase"))?])?);
}
Ok(U)
}
// callback @ 439
fn v_callback_231(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_address_229=caps[0];
let v_data_230=caps[1];


{

let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeWrite")?,U,&[c.val(v_address_229),c.val(v_data_230)])?])?)?;
{'v_loop_232: for elem in c.items(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_COMMIT_CODES")?)?{c.step()?;let v_code_233=Cell::new(U);store(&v_code_233,elem);'v_loop_232_next: {let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonEncodeCommit")?,U,&[v_code_233.get()])?])?)?;}}}
}
Ok(U)
}
// RedragonHidClient_writeAndConfirm @ 438
fn v_RedragonHidClient_writeAndConfirm_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_229=c.slot(U);
let v_data_230=c.slot(U);
c.assign(v_address_229,arg(args,0));
c.assign(v_data_230,arg(args,1));
{

let _=c.wait(c.method(this,S("writeSession"),&[c.func(v_callback_231,true,Some(this),&[v_address_229,v_data_230])])?)?;
let _=c.wait(c.method(this,S("confirm"),&[c.val(v_address_229),c.val(v_data_230)])?)?;
}
Ok(U)
}
// callback @ 449
fn v_callback_238(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_236=caps[0];
let v_byte_239=Cell::new(U);
let v_index_240=Cell::new(U);
store(&v_byte_239,arg(args,0));
store(&v_index_240,arg(args,1));
Ok(B(!c.eq(v_byte_239.get(),c.get(c.val(v_data_236),v_index_240.get())?)))
}
// RedragonHidClient_confirm @ 447
fn v_RedragonHidClient_confirm_234(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_address_235=Cell::new(U);
let v_data_236=c.slot(U);
store(&v_address_235,arg(args,0));
c.assign(v_data_236,arg(args,1));
{
let v_confirmed_237=Cell::new(U);
store(&v_confirmed_237,c.wait(c.method(this,S("readBytes"),&[v_address_235.get(),c.get(c.val(v_data_236),S("length"))?])?)?);
if c.truth(c.method(v_confirmed_237.get(),S("some"),&[c.func(v_callback_238,false,Some(this),&[v_data_236])])?){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Redragon "),c.get(c.get(this,S("model"))?,S("model"))?,S(" kept "),c.call(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"hex")?,U,&[v_confirmed_237.get()])?,S(" at 0x"),c.method(v_address_235.get(),S("toString"),&[D(16.0)])?,S(" instead of "),c.call(c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"hex")?,U,&[c.val(v_data_236)])?,S(".")])])?);
}}
}
Ok(U)
}
// callback @ 455
fn v_callback_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_244=Cell::new(U);
store(&v_resolve_244,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_244.get(),c.load("m_drivers_redragon_hid",super::m_drivers_redragon_hid::init,"WRITE_DELAY_MS")?])?)
}
// RedragonHidClient_sendFrame @ 453
fn v_RedragonHidClient_sendFrame_241(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_frame_242=Cell::new(U);
store(&v_frame_242,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_redragon_holtek",super::m_redragon_holtek::init,"REDRAGON_REPORT_ID")?,c.get(c.method(v_frame_242.get(),S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_243,false,Some(this),&[])])?)?;
}
Ok(U)
}
// RedragonHidClient_writeSession @ 458
fn v_RedragonHidClient_writeSession_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_246=Cell::new(U);
store(&v_operation_246,arg(args,0));
{

let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonSession")?,U,&[B(true)])?])?)?;
{let result=(||->Result<Flow,V>{{

let _=c.wait(c.call(v_operation_246.get(),U,&[])?)?;
}Ok(Flow::Next)})();{

let _=c.wait(c.method(this,S("sendFrame"),&[c.call(c.load("m_redragon_holtek",super::m_redragon_holtek::init,"redragonSession")?,U,&[B(false)])?])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 469
fn v_callback_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 469
fn v_callback_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RedragonHidClient_run @ 467
fn v_RedragonHidClient_run_247(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_248=Cell::new(U);
store(&v_operation_248,arg(args,0));
{
let v_result_249=Cell::new(U);
store(&v_result_249,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_248.get(),v_operation_248.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_249.get(),S("then"),&[c.func(v_callback_250,false,Some(this),&[]),c.func(v_callback_251,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_249.get())?);
}
Ok(U)
}
// RedragonHidClient_fields @ 0
fn v_RedragonHidClient_fields_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("model");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
