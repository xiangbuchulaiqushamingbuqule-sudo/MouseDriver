// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/glorious/sinowealth-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_glorious_sinowealth_hid","collectReports",c.func(v_collectReports_1,false,None,&[]));
c.define("m_drivers_glorious_sinowealth_hid","toHexColor",c.func(v_toHexColor_13,false,None,&[]));
c.define("m_drivers_glorious_sinowealth_hid","parseColor",c.func(v_parseColor_20,false,None,&[]));
c.define("m_drivers_glorious_sinowealth_hid","COMMAND_DELAY_MS",D(60.0));
c.define("m_drivers_glorious_sinowealth_hid","READ_ATTEMPTS",D(3.0));
c.define("m_drivers_glorious_sinowealth_hid","READ_RETRY_DELAY_MS",D(150.0));
c.define("m_drivers_glorious_sinowealth_hid","WRITE_SETTLE_MS",D(300.0));
c.define("m_drivers_glorious_sinowealth_hid","SETTINGS_START",D(9.0));
c.define("m_drivers_glorious_sinowealth_hid","MODE_OFF",S("Off"));
c.define("m_drivers_glorious_sinowealth_hid","MODE_STATIC",S("Static"));
c.define("m_drivers_glorious_sinowealth_hid","MODE_CYCLING",S("Cycling"));
c.define("m_drivers_glorious_sinowealth_hid","MODE_BREATHING_RANDOM",S("Breathing random"));
c.define("m_drivers_glorious_sinowealth_hid","MODE_WAVE",S("Wave"));
c.define("m_drivers_glorious_sinowealth_hid","MODE_BREATHING_SINGLE",S("Breathing single"));
c.define("m_drivers_glorious_sinowealth_hid","EFFECT_FOR_MODE",c.list(&[c.list(&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_OFF")?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_OFF")?]),c.list(&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_STATIC")?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_STATIC")?]),c.list(&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_CYCLING")?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_GLORIOUS")?]),c.list(&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_BREATHING_RANDOM")?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_BREATHING")?]),c.list(&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_WAVE")?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_WAVE")?]),c.list(&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_BREATHING_SINGLE")?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_BREATHING_SINGLE")?])]));
c.define("m_drivers_glorious_sinowealth_hid","BRIGHTNESS_PERCENT",c.list(&[D(25.0),D(50.0),D(75.0),D(100.0)]));
c.define("m_drivers_glorious_sinowealth_hid","SPEEDS",c.list(&[D(1.0),D(2.0),D(3.0)]));
c.define("m_drivers_glorious_sinowealth_hid","DEFAULT_BRIGHTNESS",D(50.0));
c.define("m_drivers_glorious_sinowealth_hid","DEFAULT_SPEED",D(2.0));
c.define("m_drivers_glorious_sinowealth_hid","OTHER_PROFILES",c.list(&[c.list(&[D(2.0),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CMD_GET_CONFIG2")?]),c.list(&[D(3.0),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CMD_GET_CONFIG3")?])]));
c.define("m_drivers_glorious_sinowealth_hid","sleep",c.func(v_callback_23,false,Some(this),&[]));
c.define("m_drivers_glorious_sinowealth_hid","GloriousSinowealthHidClient",{let class=c.class("GloriousSinowealthHidClient",U,c.func(v_GloriousSinowealthHidClient_fields_188,false,None,&[]),c.func(v_GloriousSinowealthHidClient_constructor_27,false,None,&[]),&[(true,false,"isSupported",c.func(v_GloriousSinowealthHidClient_isSupported_30,false,None,&[])),
(false,true,"supportedPollingRates",c.func(v_GloriousSinowealthHidClient_supportedPollingRates_33,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_GloriousSinowealthHidClient_getSupportedPollingRates_35,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GloriousSinowealthHidClient_getDpiOptions_36,false,None,&[])),
(false,false,"open",c.func(v_GloriousSinowealthHidClient_open_38,true,None,&[])),
(false,false,"close",c.func(v_GloriousSinowealthHidClient_close_39,true,None,&[])),
(false,false,"readStatus",c.func(v_GloriousSinowealthHidClient_readStatus_40,true,None,&[])),
(false,false,"readFullStatus",c.func(v_GloriousSinowealthHidClient_readFullStatus_43,true,None,&[])),
(false,false,"getOtherProfiles",c.func(v_GloriousSinowealthHidClient_getOtherProfiles_56,false,None,&[])),
(false,false,"experimentalNote",c.func(v_GloriousSinowealthHidClient_experimentalNote_57,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_GloriousSinowealthHidClient_setDpiStageValue_69,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_GloriousSinowealthHidClient_setActiveDpiStage_75,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GloriousSinowealthHidClient_setPollingRate_79,true,None,&[])),
(false,false,"setLighting",c.func(v_GloriousSinowealthHidClient_setLighting_83,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_GloriousSinowealthHidClient_setDebounceTime_98,true,None,&[])),
(false,false,"getDebounceOptions",c.func(v_GloriousSinowealthHidClient_getDebounceOptions_103,false,None,&[])),
(false,false,"storedParams",c.func(v_GloriousSinowealthHidClient_storedParams_105,false,None,&[])),
(false,false,"lighting",c.func(v_GloriousSinowealthHidClient_lighting_108,false,None,&[])),
(false,false,"product",c.func(v_GloriousSinowealthHidClient_product_129,false,None,&[])),
(false,false,"unavailableStatus",c.func(v_GloriousSinowealthHidClient_unavailableStatus_130,false,None,&[])),
(false,false,"writeConfig",c.func(v_GloriousSinowealthHidClient_writeConfig_133,true,None,&[])),
(false,false,"readConfig",c.func(v_GloriousSinowealthHidClient_readConfig_146,true,None,&[])),
(false,false,"probeOtherProfiles",c.func(v_GloriousSinowealthHidClient_probeOtherProfiles_153,true,None,&[])),
(false,false,"requestConfig",c.func(v_GloriousSinowealthHidClient_requestConfig_173,true,None,&[])),
(false,false,"readDebounce",c.func(v_GloriousSinowealthHidClient_readDebounce_175,true,None,&[])),
(false,false,"receive",c.func(v_GloriousSinowealthHidClient_receive_178,true,None,&[])),
(false,false,"run",c.func(v_GloriousSinowealthHidClient_run_183,true,None,&[]))]);class});
Ok(U)
}
// callback @ 40
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_11=Cell::new(U);
let v_item_12=Cell::new(U);
store(&v_sum_11,arg(args,0));
store(&v_item_12,arg(args,1));
Ok(c.add(v_sum_11.get(),D(c.num({let left=c.get(v_item_12.get(),S("reportSize"))?;if left.nil(){D(0.0)}else{left}})*c.num({let left=c.get(v_item_12.get(),S("reportCount"))?;if left.nil(){D(0.0)}else{left}}))))
}
// collectReports @ 36
fn v_collectReports_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
let v_found_3=Cell::new(U);
store(&v_collections_2,arg(args,0));
let v_v_4=arg(args,1);store(&v_found_3,if v_v_4.undef(){c.new_(c.global("Map"),&[])?}else{v_v_4});
{

{'v_loop_5: for elem in c.items(v_collections_2.get())?{c.step()?;let v_collection_6=Cell::new(U);store(&v_collection_6,elem);'v_loop_5_next: {{

if c.truth(B(c.eq(c.get(v_collection_6.get(),S("usagePage"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_USAGE_PAGE")?))){{

{'v_loop_7: for elem in c.items({let left=c.get(v_collection_6.get(),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}})?{c.step()?;let v_report_8=Cell::new(U);store(&v_report_8,elem);'v_loop_7_next: {{
let v_bits_9=Cell::new(U);
store(&v_bits_9,c.method({let left=c.get(v_report_8.get(),S("items"))?;if left.nil(){c.list(&[])}else{left}},S("reduce"),&[c.func(v_callback_10,false,Some(this),&[]),D(0.0)])?);
let _=c.method(v_found_3.get(),S("set"),&[c.get(v_report_8.get(),S("reportId"))?,{if c.truth(B(c.cmp(v_bits_9.get(),D(0.0))>0.0)){c.add(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_9.get())/c.num(D(8.0)))])?,D(1.0))}else{Null}}])?;
}}}}
}}
let _=c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"collectReports")?,U,&[{let left=c.get(v_collection_6.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},v_found_3.get()])?;
}}}}
return Ok(v_found_3.get());
}
Ok(U)
}
// callback @ 49
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_19=Cell::new(U);
store(&v_byte_19,arg(args,0));
Ok(c.method(c.method(v_byte_19.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?)
}
// toHexColor @ 48
fn v_toHexColor_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_14=Cell::new(U);
let v_g_15=Cell::new(U);
let v_b_16=Cell::new(U);
let v_v_17=arg(args,0);store(&v_r_14,c.get(v_v_17,S("r"))?);store(&v_g_15,c.get(v_v_17,S("g"))?);store(&v_b_16,c.get(v_v_17,S("b"))?);
{

return Ok(c.concat(&[S("#"),c.method(c.method(c.list(&[v_r_14.get(),v_g_15.get(),v_b_16.get()]),S("map"),&[c.func(v_callback_18,false,Some(this),&[])])?,S("join"),&[S("")])?,S("")]));
}
Ok(U)
}
// parseColor @ 51
fn v_parseColor_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_color_21=Cell::new(U);
store(&v_color_21,arg(args,0));
{
let v_match_22=Cell::new(U);
store(&v_match_22,c.method(c.pattern("^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$","i"),S("exec"),&[v_color_21.get()])?);
if c.truth(B(!c.truth(v_match_22.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious colour \""),v_color_21.get(),S("\" is not #rrggbb.")])])?);}
return Ok(c.obj(&[(S("r"),c.call(c.global("parseInt"),U,&[c.get(v_match_22.get(),D(1.0))?,D(16.0)])?),
(S("g"),c.call(c.global("parseInt"),U,&[c.get(v_match_22.get(),D(2.0))?,D(16.0)])?),
(S("b"),c.call(c.global("parseInt"),U,&[c.get(v_match_22.get(),D(3.0))?,D(16.0)])?)]));
}
Ok(U)
}
// callback @ 57
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_24=caps[0];
let v_resolve_26=Cell::new(U);
store(&v_resolve_26,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_26.get(),c.val(v_ms_24)])?)
}
// callback @ 57
fn v_callback_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_24=c.slot(U);
c.assign(v_ms_24,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_25,false,Some(this),&[v_ms_24])])?)
}
// GloriousSinowealthHidClient_constructor @ 89
fn v_GloriousSinowealthHidClient_constructor_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_28=Cell::new(U);
store(&v_device_28,arg(args,0));
{
let v_reports_29=Cell::new(U);
let _={let obj=this;let key=S("device");c.set(obj,key,v_device_28.get())?};
store(&v_reports_29,c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"collectReports")?,U,&[c.get(v_device_28.get(),S("collections"))?])?);
let _={let obj=this;let key=S("configReportId");c.set(obj,key,{if c.truth(c.method(v_reports_29.get(),S("has"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_REPORT_ID")?])?){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_REPORT_ID")?}else{c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_LONG_REPORT_ID")?}})?};
let _={let obj=this;let key=S("declaredLength");c.set(obj,key,{let left=c.method(v_reports_29.get(),S("get"),&[c.get(this,S("configReportId"))?])?;if left.nil(){Null}else{left}})?};
}
Ok(U)
}
// GloriousSinowealthHidClient_isSupported @ 97
fn v_GloriousSinowealthHidClient_isSupported_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_31=Cell::new(U);
store(&v_device_31,arg(args,0));
{
let v_reports_32=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthProduct")?,U,&[c.get(v_device_31.get(),S("vendorId"))?,c.get(v_device_31.get(),S("productId"))?])?))){return Ok(B(false));}
store(&v_reports_32,c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"collectReports")?,U,&[c.get(v_device_31.get(),S("collections"))?])?);
return Ok({let left=c.method(v_reports_32.get(),S("has"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_COMMAND_REPORT_ID")?])?;if c.truth(left){{let left=c.method(v_reports_32.get(),S("has"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_REPORT_ID")?])?;if !c.truth(left){c.method(v_reports_32.get(),S("has"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CONFIG_LONG_REPORT_ID")?])?}else{left}}}else{left}});
}
Ok(U)
}
// GloriousSinowealthHidClient_supportedPollingRates @ 104
fn v_GloriousSinowealthHidClient_supportedPollingRates_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_34=Vec::new();v_v_34.extend(c.items(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_POLLING_RATES")?)?);v_v_34}));
}
Ok(U)
}
// GloriousSinowealthHidClient_getSupportedPollingRates @ 107
fn v_GloriousSinowealthHidClient_getSupportedPollingRates_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(this,S("supportedPollingRates"))?);
}
Ok(U)
}
// GloriousSinowealthHidClient_getDpiOptions @ 111
fn v_GloriousSinowealthHidClient_getDpiOptions_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_37=Vec::new();v_v_37.extend(c.items(c.get(this,S("dpiOptions"))?)?);v_v_37}));
}
Ok(U)
}
// GloriousSinowealthHidClient_open @ 114
fn v_GloriousSinowealthHidClient_open_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// GloriousSinowealthHidClient_close @ 118
fn v_GloriousSinowealthHidClient_close_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 128
fn v_callback_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.method(this,S("readFullStatus"),&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_42=Cell::new(U);store(&v_error_42,caught);{

return Ok(Flow::Return(c.method(this,S("unavailableStatus"),&[v_error_42.get()])?));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousSinowealthHidClient_readStatus @ 127
fn v_GloriousSinowealthHidClient_readStatus_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_41,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 145
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_53=Cell::new(U);
store(&v_stage_53,arg(args,0));
Ok({let left=c.get(v_stage_53.get(),S("dpi"))?;if left.nil(){D(0.0)}else{left}})
}
// GloriousSinowealthHidClient_readFullStatus @ 138
fn v_GloriousSinowealthHidClient_readFullStatus_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_block_44=Cell::new(U);
let v_config_45=Cell::new(U);
let v_debounceMs_46=Cell::new(U);
let v_otherProfiles_47=Cell::new(U);
let v_product_48=Cell::new(U);
let v_name_49=Cell::new(U);
let v_stages_50=Cell::new(U);
let v_options_51=Cell::new(U);
store(&v_block_44,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_config_45,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthDecodeConfig")?,U,&[v_block_44.get()])?);
store(&v_debounceMs_46,c.wait(c.method(this,S("readDebounce"),&[])?)?);
store(&v_otherProfiles_47,c.wait(c.method(this,S("probeOtherProfiles"),&[v_block_44.get()])?)?);
store(&v_product_48,c.method(this,S("product"),&[])?);
store(&v_name_49,c.concat(&[S("Glorious "),c.get(v_product_48.get(),S("name"))?,S("")]));
store(&v_stages_50,c.method(c.get(v_config_45.get(),S("stages"))?,S("map"),&[c.func(v_callback_52,false,Some(this),&[])])?);
store(&v_options_51,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthDpiOptions")?,U,&[v_block_44.get()])?);
let _={let obj=this;let key=S("dpiOptions");c.set(obj,key,v_options_51.get())?};
return Ok({let v_obj_54=c.obj(&[]);c.set(v_obj_54,S("brand"),S("Glorious"))?;
c.set(v_obj_54,S("name"),v_name_49.get())?;
c.set(v_obj_54,S("ui"),{let v_obj_55=c.obj(&[]);c.set(v_obj_55,S("family"),S("glorious-sinowealth"))?;
c.set(v_obj_55,S("settingsReady"),B(!c.eq(c.get(v_config_45.get(),S("sensorName"))?,Null)))?;
c.set(v_obj_55,S("valuesVerified"),B(true))?;
c.set(v_obj_55,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_55,S("hideProcessingCard"),B(true))?;
c.set(v_obj_55,S("hideSleepCard"),B(true))?;
c.set(v_obj_55,S("hideSignalCard"),B(true))?;
c.copy(v_obj_55,{if c.truth(B(!c.eq(v_debounceMs_46.get(),Null))){c.obj(&[(S("showAdvancedSection"),B(true))])}else{c.obj(&[])}})?;
c.set(v_obj_55,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.get(v_stages_50.get(),S("length"))?),
(S("countEditable"),B(false)),
(S("minDpi"),{let left=c.get(v_options_51.get(),D(0.0))?;if left.nil(){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_MIN")?}else{left}}),
(S("maxDpi"),{let left=c.get(v_options_51.get(),D(c.num(c.get(v_options_51.get(),S("length"))?)-c.num(D(1.0))))?;if left.nil(){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_MIN")?}else{left}}),
(S("stepDpi"),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_STEP")?)]))?;
c.set(v_obj_55,S("defaultDisplayName"),v_name_49.get())?;
c.set(v_obj_55,S("statusNote"),{if c.truth(B(c.eq(c.get(v_config_45.get(),S("sensorName"))?,Null))){c.concat(&[S("This mouse reports an unknown sensor (0x"),c.method(c.get(v_config_45.get(),S("sensor"))?,S("toString"),&[D(16.0)])?,S("), so DPI is left alone.")])}else{c.method(this,S("experimentalNote"),&[v_otherProfiles_47.get()])?}})?;v_obj_55})?;
c.set(v_obj_54,S("batteryPercent"),Null)?;
c.set(v_obj_54,S("batteryState"),S("Unknown"))?;
c.set(v_obj_54,S("dpi"),{let left={let left=c.get(v_stages_50.get(),c.get(v_config_45.get(),S("activeStage"))?)?;if left.nil(){c.get(v_stages_50.get(),D(0.0))?}else{left}};if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_54,S("dpiStages"),v_stages_50.get())?;
c.set(v_obj_54,S("activeDpiStage"),c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.get(v_config_45.get(),S("activeStage"))?,D(c.num(c.get(v_stages_50.get(),S("length"))?)-c.num(D(1.0)))])?])?)?;
c.set(v_obj_54,S("pollingRateHz"),{let left=c.get(v_config_45.get(),S("pollingHz"))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_54,S("supportedPollingRates"),c.get(this,S("supportedPollingRates"))?)?;
c.set(v_obj_54,S("activeProfile"),Null)?;
c.set(v_obj_54,S("lighting"),c.method(this,S("lighting"),&[v_block_44.get(),v_config_45.get()])?)?;
c.copy(v_obj_54,{if c.truth(B(!c.eq(v_debounceMs_46.get(),Null))){c.obj(&[(S("debounceMs"),v_debounceMs_46.get())])}else{c.obj(&[])}})?;
c.set(v_obj_54,S("connectionType"),S("Wired"))?;
c.set(v_obj_54,S("connectionDetail"),S("USB cable"))?;
c.set(v_obj_54,S("liftOffDistance"),Null)?;
c.set(v_obj_54,S("firmware"),c.list(&[]))?;v_obj_54});
}
Ok(U)
}
// GloriousSinowealthHidClient_getOtherProfiles @ 189
fn v_GloriousSinowealthHidClient_getOtherProfiles_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(this,S("otherProfiles"))?);
}
Ok(U)
}
// callback @ 194
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_63=Cell::new(U);
let v_v_64=arg(args,0);store(&v_profile_63,c.get(v_v_64,D(0.0))?);
Ok(v_profile_63.get())
}
// callback @ 194
fn v_callback_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_probe_66=Cell::new(U);
let v_v_67=arg(args,0);store(&v_probe_66,c.get(v_v_67,D(1.0))?);
Ok(B(c.eq(v_probe_66.get(),S("differs"))))
}
// GloriousSinowealthHidClient_experimentalNote @ 192
fn v_GloriousSinowealthHidClient_experimentalNote_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_otherProfiles_58=Cell::new(U);
store(&v_otherProfiles_58,arg(args,0));
{
let v_base_59=Cell::new(U);
let v_differing_60=Cell::new(U);
let v_which_61=Cell::new(U);
store(&v_base_59,S("Experimental: this mouse's protocol is documented by libratbag and OpenRGB but has not been confirmed on hardware here yet."));
store(&v_differing_60,c.method(c.method(c.list(&{let mut v_v_68=Vec::new();v_v_68.extend(c.items(v_otherProfiles_58.get())?);v_v_68}),S("filter"),&[c.func(v_callback_65,false,Some(this),&[])])?,S("map"),&[c.func(v_callback_62,false,Some(this),&[])])?);
if c.truth(B(c.eq(c.get(v_differing_60.get(),S("length"))?,D(0.0)))){return Ok(c.concat(&[S(""),v_base_59.get(),S(" Please report whether changes stick.")]));}
store(&v_which_61,{if c.truth(B(c.eq(c.get(v_differing_60.get(),S("length"))?,D(1.0)))){c.concat(&[S("profile "),c.get(v_differing_60.get(),D(0.0))?,S(" holds")])}else{c.concat(&[S("profiles "),c.method(v_differing_60.get(),S("join"),&[S(" and ")])?,S(" hold")])}});
return Ok(c.concat(&[S(""),v_base_59.get(),S(" OpenMouse edits profile 1, and this mouse's "),v_which_61.get(),S(" different settings. If a change does not show on the mouse, it may be running another profile: please report that, with what the mouse shows.")]));
}
Ok(U)
}
// callback @ 203
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_70=caps[0];
let v_rounded_72=caps[1];
let v_block_74=Cell::new(U);
store(&v_block_74,arg(args,0));
Ok(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthWithStageDpi")?,U,&[v_block_74.get(),c.val(v_stage_70),c.val(v_rounded_72)])?)
}
// GloriousSinowealthHidClient_setDpiStageValue @ 201
fn v_GloriousSinowealthHidClient_setDpiStageValue_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_70=c.slot(U);
let v_dpi_71=Cell::new(U);
c.assign(v_stage_70,arg(args,0));
store(&v_dpi_71,arg(args,1));
{
let v_rounded_72=c.slot(U);
c.assign(v_rounded_72,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(v_dpi_71.get())/c.num(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_STEP")?))])?)*c.num(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DPI_STEP")?)));
let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_73,false,Some(this),&[v_stage_70,v_rounded_72])])?)?;
return Ok(c.val(v_rounded_72));
}
Ok(U)
}
// callback @ 208
fn v_callback_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_76=caps[0];
let v_block_78=Cell::new(U);
store(&v_block_78,arg(args,0));
Ok(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthWithActiveStage")?,U,&[v_block_78.get(),c.val(v_stage_76)])?)
}
// GloriousSinowealthHidClient_setActiveDpiStage @ 207
fn v_GloriousSinowealthHidClient_setActiveDpiStage_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_76=c.slot(U);
c.assign(v_stage_76,arg(args,0));
{

let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_77,false,Some(this),&[v_stage_76])])?)?;
return Ok(c.val(v_stage_76));
}
Ok(U)
}
// callback @ 212
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_80=caps[0];
let v_block_82=Cell::new(U);
store(&v_block_82,arg(args,0));
Ok(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthWithPollingRate")?,U,&[v_block_82.get(),c.val(v_hz_80)])?)
}
// GloriousSinowealthHidClient_setPollingRate @ 211
fn v_GloriousSinowealthHidClient_setPollingRate_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_80=c.slot(U);
c.assign(v_hz_80,arg(args,0));
{

let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_81,false,Some(this),&[v_hz_80])])?)?;
return Ok(c.val(v_hz_80));
}
Ok(U)
}
// callback @ 222
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_84=caps[0];
let v_mode_89=Cell::new(U);
let v_v_90=arg(args,0);store(&v_mode_89,c.get(v_v_90,D(0.0))?);
Ok(B(c.eq(v_mode_89.get(),c.get(c.val(v_lighting_84),S("mode"))?)))
}
// callback @ 232
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_effect_85=caps[0];
let v_lighting_84=caps[1];
let v_color_86=caps[2];
let v_block_92=Cell::new(U);
store(&v_block_92,arg(args,0));
{
let v_config_93=Cell::new(U);
let v_change_94=Cell::new(U);
store(&v_config_93,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthDecodeConfig")?,U,&[v_block_92.get()])?);
store(&v_change_94,c.obj(&[(S("effect"),c.val(v_effect_85))]));
if c.truth(B(!c.eq(c.val(v_effect_85),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_OFF")?))){{
let v_stored_95=Cell::new(U);
store(&v_stored_95,c.method(this,S("storedParams"),&[v_config_93.get(),c.val(v_effect_85)])?);
if c.truth(B(!c.loose(c.get(c.val(v_lighting_84),S("brightness"))?,Null))){{

let _={let obj=v_change_94.get();let key=S("brightness");c.set(obj,key,c.add(c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"BRIGHTNESS_PERCENT")?,S("indexOf"),&[c.get(c.val(v_lighting_84),S("brightness"))?])?,D(1.0)))?};
}}else{if c.truth(B(c.eq({let left='v_opt_96: {c.get({let optional=v_stored_95.get();if optional.nil(){break 'v_opt_96 U;}optional},S("brightness"))?};if left.nil(){D(0.0)}else{left}},D(0.0)))){{

let _={let obj=v_change_94.get();let key=S("brightness");c.set(obj,key,c.add(c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"BRIGHTNESS_PERCENT")?,S("indexOf"),&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"DEFAULT_BRIGHTNESS")?])?,D(1.0)))?};
}}}
if c.truth(B(!c.eq(c.val(v_effect_85),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_STATIC")?))){{

if c.truth(B(!c.loose(c.get(c.val(v_lighting_84),S("speed"))?,Null))){let _={let obj=v_change_94.get();let key=S("speed");c.set(obj,key,c.get(c.val(v_lighting_84),S("speed"))?)?};}else{if c.truth(B(c.eq({let left='v_opt_97: {c.get({let optional=v_stored_95.get();if optional.nil(){break 'v_opt_97 U;}optional},S("speed"))?};if left.nil(){D(0.0)}else{left}},D(0.0)))){let _={let obj=v_change_94.get();let key=S("speed");c.set(obj,key,c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"DEFAULT_SPEED")?)?};}}
}}
if c.truth({let left=c.val(v_color_86);if c.truth(left){{let left=B(c.eq(c.val(v_effect_85),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_STATIC")?));if !c.truth(left){B(c.eq(c.val(v_effect_85),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_BREATHING_SINGLE")?))}else{left}}}else{left}}){{

let _={let obj=v_change_94.get();let key=S("color");c.set(obj,key,c.val(v_color_86))?};
}}
}}
return Ok(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthWithLighting")?,U,&[v_block_92.get(),v_change_94.get()])?);
}
Ok(U)
}
// GloriousSinowealthHidClient_setLighting @ 221
fn v_GloriousSinowealthHidClient_setLighting_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_84=c.slot(U);
c.assign(v_lighting_84,arg(args,0));
{
let v_effect_85=c.slot(U);
let v_color_86=c.slot(U);
c.assign(v_effect_85,'v_opt_87: {c.get({let optional=c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"EFFECT_FOR_MODE")?,S("find"),&[c.func(v_callback_88,false,Some(this),&[v_lighting_84])])?;if optional.nil(){break 'v_opt_87 U;}optional},D(1.0))?});
if c.truth(B(c.eq(c.val(v_effect_85),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Glorious "),c.get(c.method(this,S("product"),&[])?,S("name"))?,S(" has no \""),c.get(c.val(v_lighting_84),S("mode"))?,S("\" lighting effect.")])])?);}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_84),S("speed"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"SPEEDS")?,S("includes"),&[c.get(c.val(v_lighting_84),S("speed"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious lighting speed "),c.get(c.val(v_lighting_84),S("speed"))?,S(" is outside 1-"),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_MAX_SPEED")?,S(".")])])?);
}}
if c.truth({let left=B(!c.loose(c.get(c.val(v_lighting_84),S("brightness"))?,Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"BRIGHTNESS_PERCENT")?,S("includes"),&[c.get(c.val(v_lighting_84),S("brightness"))?])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Glorious brightness "),c.get(c.val(v_lighting_84),S("brightness"))?,S("% is not one of "),c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"BRIGHTNESS_PERCENT")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
c.assign(v_color_86,{if c.truth(B(c.loose(c.get(c.val(v_lighting_84),S("color"))?,Null))){Null}else{c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"parseColor")?,U,&[c.get(c.val(v_lighting_84),S("color"))?])?}});
let _=c.wait(c.method(this,S("writeConfig"),&[c.func(v_callback_91,false,Some(this),&[v_effect_85,v_lighting_84,v_color_86])])?)?;
}
Ok(U)
}
// callback @ 259
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_frame_100=caps[0];
let v_milliseconds_99=caps[1];


{
let v_back_102=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
if c.truth(B(c.eq(c.wait(c.method(this,S("readDebounce"),&[])?)?,Null))){{

return Err(c.new_(c.global("Error"),&[S("This mouse's debounce cannot be read from here, so it is left alone.")])?);
}}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_COMMAND_REPORT_ID")?,c.get(c.method(c.val(v_frame_100),S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"COMMAND_DELAY_MS")?])?)?;
store(&v_back_102,c.wait(c.method(this,S("readDebounce"),&[])?)?);
if c.truth(B(!c.eq(v_back_102.get(),c.val(v_milliseconds_99)))){return Err(c.new_(c.global("Error"),&[S("The Glorious mouse did not keep the new debounce time (read-back differs).")])?);}
}
Ok(U)
}
// GloriousSinowealthHidClient_setDebounceTime @ 257
fn v_GloriousSinowealthHidClient_setDebounceTime_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_99=c.slot(U);
c.assign(v_milliseconds_99,arg(args,0));
{
let v_frame_100=c.slot(U);
c.assign(v_frame_100,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthEncodeDebounce")?,U,&[c.val(v_milliseconds_99)])?);
let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_101,true,Some(this),&[v_frame_100,v_milliseconds_99])])?)?;
return Ok(c.val(v_milliseconds_99));
}
Ok(U)
}
// GloriousSinowealthHidClient_getDebounceOptions @ 272
fn v_GloriousSinowealthHidClient_getDebounceOptions_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_104=Vec::new();v_v_104.extend(c.items(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_DEBOUNCE_MS")?)?);v_v_104}));
}
Ok(U)
}
// GloriousSinowealthHidClient_storedParams @ 275
fn v_GloriousSinowealthHidClient_storedParams_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_106=Cell::new(U);
let v_effect_107=Cell::new(U);
store(&v_config_106,arg(args,0));
store(&v_effect_107,arg(args,1));
{

return Ok({if c.truth(B(c.eq(v_effect_107.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_GLORIOUS")?))){c.get(v_config_106.get(),S("glorious"))?}else{{if c.truth(B(c.eq(v_effect_107.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_STATIC")?))){c.get(v_config_106.get(),S("static"))?}else{{if c.truth(B(c.eq(v_effect_107.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_BREATHING")?))){c.get(v_config_106.get(),S("breathing"))?}else{{if c.truth(B(c.eq(v_effect_107.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_WAVE")?))){c.get(v_config_106.get(),S("wave"))?}else{c.get(v_config_106.get(),S("breathingSingle"))?}}}}}}}});
}
Ok(U)
}
// callback @ 286
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_112=caps[0];
let v_effect_118=Cell::new(U);
let v_v_119=arg(args,0);store(&v_effect_118,c.get(v_v_119,D(1.0))?);
Ok(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthSupportsEffect")?,U,&[c.val(v_settings_112),v_effect_118.get()])?)
}
// callback @ 290
fn v_callback_120(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_config_110=caps[0];
let v_effect_121=Cell::new(U);
let v_v_122=arg(args,0);store(&v_effect_121,c.get(v_v_122,D(1.0))?);
Ok(B(c.eq(v_effect_121.get(),c.get(c.val(v_config_110),S("effect"))?)))
}
// callback @ 295
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_124=Cell::new(U);
let v_v_125=arg(args,0);store(&v_mode_124,c.get(v_v_125,D(0.0))?);
Ok(v_mode_124.get())
}
// GloriousSinowealthHidClient_lighting @ 282
fn v_GloriousSinowealthHidClient_lighting_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_109=Cell::new(U);
let v_config_110=c.slot(U);
store(&v_block_109,arg(args,0));
c.assign(v_config_110,arg(args,1));
{
let v_size_111=Cell::new(U);
let v_settings_112=c.slot(U);
let v_available_113=Cell::new(U);
let v_current_114=Cell::new(U);
let v_stored_115=Cell::new(U);
let v_color_116=Cell::new(U);
store(&v_size_111,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthConfigSize")?,U,&[c.get(v_block_109.get(),S("length"))?,c.get(this,S("declaredLength"))?])?);
c.assign(v_settings_112,{if c.truth(B(c.eq(v_size_111.get(),Null))){v_block_109.get()}else{c.method(v_block_109.get(),S("subarray"),&[D(0.0),v_size_111.get()])?}});
store(&v_available_113,c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"EFFECT_FOR_MODE")?,S("filter"),&[c.func(v_callback_117,false,Some(this),&[v_settings_112])])?);
if c.truth(B(c.cmp(c.get(v_available_113.get(),S("length"))?,D(1.0))<=0.0)){return Ok(U);}
store(&v_current_114,c.method(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"EFFECT_FOR_MODE")?,S("find"),&[c.func(v_callback_120,false,Some(this),&[v_config_110])])?);
store(&v_stored_115,{if c.truth({let left=v_current_114.get();if c.truth(left){B(!c.eq(c.get(v_current_114.get(),D(1.0))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_OFF")?))}else{left}}){c.method(this,S("storedParams"),&[c.val(v_config_110),c.get(v_current_114.get(),D(1.0))?])?}else{Null}});
store(&v_color_116,{if c.truth(B(c.eq(c.get(c.val(v_config_110),S("effect"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_EFFECT_BREATHING_SINGLE")?))){c.get(c.val(v_config_110),S("breathingSingleColor"))?}else{c.get(c.val(v_config_110),S("staticColor"))?}});
return Ok(c.obj(&[(S("zone"),S("Mouse")),
(S("modes"),c.method(v_available_113.get(),S("map"),&[c.func(v_callback_123,false,Some(this),&[])])?),
(S("mode"),{let left='v_opt_126: {c.get({let optional=v_current_114.get();if optional.nil(){break 'v_opt_126 U;}optional},D(0.0))?};if left.nil(){Null}else{left}}),
(S("color"),{if c.truth(v_color_116.get()){c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"toHexColor")?,U,&[v_color_116.get()])?}else{Null}}),
(S("color2"),Null),
(S("colorModes"),c.list(&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_STATIC")?,c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_BREATHING_SINGLE")?])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_CYCLING")?,c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_BREATHING_RANDOM")?,c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_WAVE")?,c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"MODE_BREATHING_SINGLE")?])),
(S("speeds"),c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"SPEEDS")?),
(S("speed"),{if c.truth({let left={let left=v_stored_115.get();if c.truth(left){B(c.cmp(c.get(v_stored_115.get(),S("speed"))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_stored_115.get(),S("speed"))?,c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_MAX_SPEED")?)<=0.0)}else{left}}){c.get(v_stored_115.get(),S("speed"))?}else{c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"DEFAULT_SPEED")?}}),
(S("brightness"),{let left=c.get(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"BRIGHTNESS_PERCENT")?,D(c.num({let left='v_opt_127: {c.get({let optional=v_stored_115.get();if optional.nil(){break 'v_opt_127 U;}optional},S("brightness"))?};if left.nil(){D(0.0)}else{left}})-c.num(D(1.0))))?;if left.nil(){c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"DEFAULT_BRIGHTNESS")?}else{left}}),
(S("brightnessLevels"),c.list(&{let mut v_v_128=Vec::new();v_v_128.extend(c.items(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"BRIGHTNESS_PERCENT")?)?);v_v_128}))]));
}
Ok(U)
}
// GloriousSinowealthHidClient_product @ 308
fn v_GloriousSinowealthHidClient_product_129(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthProduct")?,U,&[c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// GloriousSinowealthHidClient_unavailableStatus @ 311
fn v_GloriousSinowealthHidClient_unavailableStatus_130(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_131=Cell::new(U);
store(&v_error_131,arg(args,0));
{
let v_name_132=Cell::new(U);
store(&v_name_132,c.concat(&[S("Glorious "),c.get(c.method(this,S("product"),&[])?,S("name"))?,S("")]));
return Ok(c.obj(&[(S("brand"),S("Glorious")),
(S("name"),v_name_132.get()),
(S("ui"),c.obj(&[(S("family"),S("glorious-sinowealth")),
(S("settingsReady"),B(false)),
(S("valuesVerified"),B(false)),
(S("hideProcessingCard"),B(true)),
(S("defaultDisplayName"),v_name_132.get()),
(S("statusNote"),c.concat(&[S("The "),v_name_132.get(),S("'s settings could not be read ("),{if c.truth(B(c.is_a(v_error_131.get(),c.global("Error")))){c.get(v_error_131.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_131.get()])?}},S("); OpenMouse keeps trying.")]))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("liftOffDistance"),Null),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// callback @ 354
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sent_142=caps[0];
let v_byte_144=Cell::new(U);
let v_index_145=Cell::new(U);
store(&v_byte_144,arg(args,0));
store(&v_index_145,arg(args,1));
Ok(B(!c.eq(v_byte_144.get(),c.get(c.val(v_sent_142),v_index_145.get())?)))
}
// callback @ 340
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_134=caps[0];


{
let v_block_136=Cell::new(U);
let v_size_137=Cell::new(U);
let v_next_138=Cell::new(U);
let v_frameLength_139=Cell::new(U);
let v_frame_140=Cell::new(U);
let v_back_141=Cell::new(U);
let v_sent_142=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_block_136,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_size_137,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthConfigSize")?,U,&[c.get(v_block_136.get(),S("length"))?,c.get(this,S("declaredLength"))?])?);
if c.truth(B(c.eq(v_size_137.get(),Null))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Glorious mouse's settings block size is unclear ("),c.get(v_block_136.get(),S("length"))?,S(" bytes read); not writing.")])])?);
}}
store(&v_next_138,c.call(c.val(v_change_134),U,&[c.method(v_block_136.get(),S("subarray"),&[D(0.0),v_size_137.get()])?])?);
store(&v_frameLength_139,c.method(c.global("Math"),S("max"),&[v_size_137.get(),{let left=c.get(this,S("declaredLength"))?;if left.nil(){c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_REPORT_LENGTH")?}else{left}}])?);
store(&v_frame_140,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthEncodeConfigWrite")?,U,&[v_next_138.get(),v_size_137.get(),v_frameLength_139.get()])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(this,S("configReportId"))?,c.get(c.method(v_frame_140.get(),S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"WRITE_SETTLE_MS")?])?)?;
store(&v_back_141,c.method(c.wait(c.method(this,S("readConfig"),&[])?)?,S("subarray"),&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"SETTINGS_START")?,v_size_137.get()])?);
c.assign(v_sent_142,c.method(v_next_138.get(),S("subarray"),&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"SETTINGS_START")?,v_size_137.get()])?);
if c.truth({let left=B(!c.eq(c.get(v_back_141.get(),S("length"))?,c.get(c.val(v_sent_142),S("length"))?));if !c.truth(left){c.method(v_back_141.get(),S("some"),&[c.func(v_callback_143,false,Some(this),&[v_sent_142])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The Glorious mouse did not keep the new settings (read-back differs).")])?);
}}
}
Ok(U)
}
// GloriousSinowealthHidClient_writeConfig @ 339
fn v_GloriousSinowealthHidClient_writeConfig_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_134=c.slot(U);
c.assign(v_change_134,arg(args,0));
{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_135,true,Some(this),&[v_change_134])])?)?;
}
Ok(U)
}
// GloriousSinowealthHidClient_readConfig @ 359
fn v_GloriousSinowealthHidClient_readConfig_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_failure_147=Cell::new(U);
let v_reason_148=Cell::new(U);
store(&v_failure_147,Null);
{let v_attempt_150=Cell::new(U);store(&v_attempt_150,D(0.0));'v_loop_149: while c.truth(B(c.cmp(v_attempt_150.get(),c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"READ_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_149_next: {{

if c.truth(B(c.cmp(v_attempt_150.get(),D(0.0))>0.0)){let _=c.wait(c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"READ_RETRY_DELAY_MS")?])?)?;}
{let result=match (||->Result<Flow,V>{{
let v_block_151=Cell::new(U);
store(&v_block_151,c.wait(c.method(this,S("requestConfig"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CMD_GET_CONFIG")?])?)?);
let _=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthCheckConfig")?,U,&[v_block_151.get()])?;
return Ok(Flow::Return(v_block_151.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_152=Cell::new(U);store(&v_error_152,caught);{

let _={store(&v_failure_147,v_error_152.get())};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_149;},Flow::Continue=>{break 'v_loop_149_next;}}}
}}let _={let old=v_attempt_150.get();let new=c.add(old,D(1.0));store(&v_attempt_150,new);old};}}
store(&v_reason_148,{if c.truth(B(c.is_a(v_failure_147.get(),c.global("Error")))){c.get(v_failure_147.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_failure_147.get()])?}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Glorious mouse did not answer its settings request ("),v_reason_148.get(),S(").")])])?);
}
Ok(U)
}
// callback @ 407
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ours_156=caps[0];
let v_byte_171=Cell::new(U);
let v_index_172=Cell::new(U);
store(&v_byte_171,arg(args,0));
store(&v_index_172,arg(args,1));
Ok(B(c.eq(v_byte_171.get(),c.get(c.val(v_ours_156),v_index_172.get())?)))
}
// GloriousSinowealthHidClient_probeOtherProfiles @ 383
fn v_GloriousSinowealthHidClient_probeOtherProfiles_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile1_154=Cell::new(U);
store(&v_profile1_154,arg(args,0));
{
let v_size_155=Cell::new(U);
let v_ours_156=c.slot(U);
let v_found_157=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("otherBlocks"))?))){{
let v_blocks_158=Cell::new(U);
store(&v_blocks_158,c.new_(c.global("Map"),&[])?);
{'v_loop_159: for elem in c.items(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"OTHER_PROFILES")?)?{c.step()?;let v_profile_160=Cell::new(U);
let v_command_161=Cell::new(U);let v_v_162=elem;store(&v_profile_160,c.get(v_v_162,D(0.0))?);store(&v_command_161,c.get(v_v_162,D(1.0))?);'v_loop_159_next: {{

{let result=match (||->Result<Flow,V>{{
let v_block_163=Cell::new(U);
store(&v_block_163,c.wait(c.method(this,S("requestConfig"),&[v_command_161.get()])?)?);
let _=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthCheckConfig")?,U,&[v_block_163.get(),v_command_161.get()])?;
let _=c.method(v_blocks_158.get(),S("set"),&[v_profile_160.get(),v_block_163.get()])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _=c.method(v_blocks_158.get(),S("set"),&[v_profile_160.get(),Null])?;
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_159;},Flow::Continue=>{break 'v_loop_159_next;}}}
}}}}
let _={let obj=this;let key=S("otherBlocks");c.set(obj,key,v_blocks_158.get())?};
}}
store(&v_size_155,{let left=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthConfigSize")?,U,&[c.get(v_profile1_154.get(),S("length"))?,c.get(this,S("declaredLength"))?])?;if left.nil(){c.get(v_profile1_154.get(),S("length"))?}else{left}});
c.assign(v_ours_156,c.method(v_profile1_154.get(),S("subarray"),&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"SETTINGS_START")?,v_size_155.get()])?);
store(&v_found_157,c.new_(c.global("Map"),&[])?);
{'v_loop_164: for elem in c.items(c.get(this,S("otherBlocks"))?)?{c.step()?;let v_profile_165=Cell::new(U);
let v_block_166=Cell::new(U);let v_v_167=elem;store(&v_profile_165,c.get(v_v_167,D(0.0))?);store(&v_block_166,c.get(v_v_167,D(1.0))?);'v_loop_164_next: {{
let v_theirs_168=Cell::new(U);
let v_same_169=Cell::new(U);
if c.truth(B(!c.truth(v_block_166.get()))){{

let _=c.method(v_found_157.get(),S("set"),&[v_profile_165.get(),S("absent")])?;
break 'v_loop_164_next;
}}
store(&v_theirs_168,c.method(v_block_166.get(),S("subarray"),&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"SETTINGS_START")?,v_size_155.get()])?);
store(&v_same_169,{let left=B(c.eq(c.get(v_theirs_168.get(),S("length"))?,c.get(c.val(v_ours_156),S("length"))?));if c.truth(left){c.method(v_theirs_168.get(),S("every"),&[c.func(v_callback_170,false,Some(this),&[v_ours_156])])?}else{left}});
let _=c.method(v_found_157.get(),S("set"),&[v_profile_165.get(),{if c.truth(v_same_169.get()){S("same")}else{S("differs")}}])?;
}}}}
let _={let obj=this;let key=S("otherProfiles");c.set(obj,key,v_found_157.get())?};
return Ok(v_found_157.get());
}
Ok(U)
}
// GloriousSinowealthHidClient_requestConfig @ 413
fn v_GloriousSinowealthHidClient_requestConfig_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_174=Cell::new(U);
store(&v_command_174,arg(args,0));
{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_COMMAND_REPORT_ID")?,c.get(c.method(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthEncodeCommand")?,U,&[v_command_174.get()])?,S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"COMMAND_DELAY_MS")?])?)?;
return Ok(c.wait(c.method(this,S("receive"),&[c.get(this,S("configReportId"))?])?)?);
}
Ok(U)
}
// GloriousSinowealthHidClient_readDebounce @ 419
fn v_GloriousSinowealthHidClient_readDebounce_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(c.eq(c.get(this,S("shortAnswers"))?,B(false)))){return Ok(Null);}
{let result=match (||->Result<Flow,V>{{
let v_reply_176=Cell::new(U);
let v_milliseconds_177=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_COMMAND_REPORT_ID")?,c.get(c.method(c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthEncodeCommand")?,U,&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CMD_DEBOUNCE")?])?,S("slice"),&[D(1.0)])?,S("buffer"))?])?)?;
let _=c.wait(c.call(c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"sleep")?,U,&[c.load("m_drivers_glorious_sinowealth_hid",super::m_drivers_glorious_sinowealth_hid::init,"COMMAND_DELAY_MS")?])?)?;
store(&v_reply_176,c.wait(c.method(this,S("receive"),&[c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_COMMAND_REPORT_ID")?])?)?);
let _=c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthCheckCommandReply")?,U,&[v_reply_176.get(),c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"GLORIOUS_SINOWEALTH_CMD_DEBOUNCE")?])?;
store(&v_milliseconds_177,c.call(c.load("m_glorious_sinowealth_index",super::m_glorious_sinowealth_index::init,"gloriousSinowealthDecodeDebounce")?,U,&[v_reply_176.get()])?);
let _={let obj=this;let key=S("shortAnswers");c.set(obj,key,B(true))?};
return Ok(Flow::Return(v_milliseconds_177.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

if c.truth(B(c.eq(c.get(this,S("shortAnswers"))?,Null))){let _={let obj=this;let key=S("shortAnswers");c.set(obj,key,B(false))?};}
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousSinowealthHidClient_receive @ 438
fn v_GloriousSinowealthHidClient_receive_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_179=Cell::new(U);
store(&v_reportId_179,arg(args,0));
{
let v_view_180=Cell::new(U);
let v_bytes_181=Cell::new(U);
let v_out_182=Cell::new(U);
store(&v_view_180,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[v_reportId_179.get()])?)?);
store(&v_bytes_181,c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_180.get(),S("buffer"))?,S("slice"),&[c.get(v_view_180.get(),S("byteOffset"))?,c.add(c.get(v_view_180.get(),S("byteOffset"))?,c.get(v_view_180.get(),S("byteLength"))?)])?])?);
if c.truth(B(c.eq(c.get(v_bytes_181.get(),D(0.0))?,v_reportId_179.get()))){return Ok(v_bytes_181.get());}
store(&v_out_182,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_bytes_181.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_out_182.get();let key=D(0.0);c.set(obj,key,v_reportId_179.get())?};
let _=c.method(v_out_182.get(),S("set"),&[v_bytes_181.get(),D(1.0)])?;
return Ok(v_out_182.get());
}
Ok(U)
}
// callback @ 450
fn v_callback_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 450
fn v_callback_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// GloriousSinowealthHidClient_run @ 448
fn v_GloriousSinowealthHidClient_run_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_184=Cell::new(U);
store(&v_operation_184,arg(args,0));
{
let v_result_185=Cell::new(U);
store(&v_result_185,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_184.get(),v_operation_184.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_185.get(),S("then"),&[c.func(v_callback_186,false,Some(this),&[]),c.func(v_callback_187,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_185.get())?);
}
Ok(U)
}
// GloriousSinowealthHidClient_fields @ 0
fn v_GloriousSinowealthHidClient_fields_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("pollIntervalMs");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("shortAnswers");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("dpiOptions");c.set(obj,key,c.list(&[]))?};
let _={let obj=this;let key=S("otherBlocks");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("otherProfiles");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("configReportId");c.set(obj,key,U)?};
let _={let obj=this;let key=S("declaredLength");c.set(obj,key,U)?};
}
Ok(U)
}
