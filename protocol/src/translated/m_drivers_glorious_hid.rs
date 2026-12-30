// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/glorious/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_glorious_hid","VENDOR_USAGE_PAGE",D(65280.0));
c.define("m_drivers_glorious_hid","LIFT_OFF_DISTANCES",c.list(&[c.list(&[D(1.0),S("Medium")]),c.list(&[D(2.0),S("High")])]));
c.define("m_drivers_glorious_hid","GloriousHidClient",{let class=c.class("GloriousHidClient",U,c.func(v_GloriousHidClient_fields_85,false,None,&[]),c.func(v_GloriousHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_GloriousHidClient_isSupported_3,false,None,&[])),
(true,false,"hasConfigReport",c.func(v_GloriousHidClient_hasConfigReport_8,false,None,&[])),
(false,false,"open",c.func(v_GloriousHidClient_open_14,true,None,&[])),
(false,false,"close",c.func(v_GloriousHidClient_close_15,true,None,&[])),
(false,false,"displayName",c.func(v_GloriousHidClient_displayName_16,false,None,&[])),
(false,false,"isWireless",c.func(v_GloriousHidClient_isWireless_18,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_GloriousHidClient_getDpiOptions_20,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_GloriousHidClient_getSupportedPollingRates_24,false,None,&[])),
(false,false,"readStatus",c.func(v_GloriousHidClient_readStatus_31,true,None,&[])),
(false,false,"setDpi",c.func(v_GloriousHidClient_setDpi_32,true,None,&[])),
(false,false,"setPollingRate",c.func(v_GloriousHidClient_setPollingRate_35,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_GloriousHidClient_setLiftOffDistance_39,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_GloriousHidClient_setDebounceTime_47,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_GloriousHidClient_setSleepTimeout_50,true,None,&[])),
(false,false,"getSettings",c.func(v_GloriousHidClient_getSettings_52,false,None,&[])),
(false,false,"applySettings",c.func(v_GloriousHidClient_applySettings_53,true,None,&[])),
(false,false,"getLighting",c.func(v_GloriousHidClient_getLighting_56,false,None,&[])),
(false,false,"setLighting",c.func(v_GloriousHidClient_setLighting_59,true,None,&[])),
(false,false,"getUiHints",c.func(v_GloriousHidClient_getUiHints_64,false,None,&[])),
(false,false,"pushSettings",c.func(v_GloriousHidClient_pushSettings_65,true,None,&[])),
(false,false,"statusFromState",c.func(v_GloriousHidClient_statusFromState_69,false,None,&[])),
(false,false,"stateKey",c.func(v_GloriousHidClient_stateKey_77,false,None,&[])),
(false,false,"lightingKey",c.func(v_GloriousHidClient_lightingKey_78,false,None,&[])),
(false,false,"loadState",c.func(v_GloriousHidClient_loadState_79,false,None,&[])),
(false,false,"saveState",c.func(v_GloriousHidClient_saveState_83,false,None,&[]))]);class});
Ok(U)
}
// GloriousHidClient_constructor @ 17
fn v_GloriousHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 27
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_7=Cell::new(U);
store(&v_collection_7,arg(args,0));
Ok(c.method(this,S("hasConfigReport"),&[v_collection_7.get()])?)
}
// GloriousHidClient_isSupported @ 20
fn v_GloriousHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_named_5=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("glorious"))?))){return Ok(B(false));}
store(&v_named_5,{let left=c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"GLORIOUS_PRODUCTS")?,S("has"),&[c.get(v_device_4.get(),S("productId"))?])?;if !c.truth(left){c.method(c.pattern("model\\s+[odi]\\s*2","i"),S("test"),&[{let left=c.get(v_device_4.get(),S("productName"))?;if !c.truth(left){S("")}else{left}}])?}else{left}});
if c.truth(B(!c.truth(v_named_5.get()))){return Ok(B(false));}
return Ok(c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.func(v_callback_6,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 31
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_11=Cell::new(U);
store(&v_report_11,arg(args,0));
Ok(B(c.eq(c.get(v_report_11.get(),S("reportId"))?,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_CONFIG_REPORT_ID")?)))
}
// callback @ 32
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_child_13=Cell::new(U);
store(&v_child_13,arg(args,0));
Ok(c.method(this,S("hasConfigReport"),&[v_child_13.get()])?)
}
// GloriousHidClient_hasConfigReport @ 29
fn v_GloriousHidClient_hasConfigReport_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_9=Cell::new(U);
store(&v_collection_9,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_collection_9.get(),S("usagePage"))?,c.load("m_drivers_glorious_hid",super::m_drivers_glorious_hid::init,"VENDOR_USAGE_PAGE")?));if c.truth(left){c.method(c.get(v_collection_9.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_10,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.method(c.get(v_collection_9.get(),S("children"))?,S("some"),&[c.func(v_callback_12,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// GloriousHidClient_open @ 34
fn v_GloriousHidClient_open_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// GloriousHidClient_close @ 38
fn v_GloriousHidClient_close_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// GloriousHidClient_displayName @ 42
fn v_GloriousHidClient_displayName_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_known_17=Cell::new(U);
if c.truth(c.get(c.get(this,S("device"))?,S("productName"))?){return Ok(c.get(c.get(this,S("device"))?,S("productName"))?);}
store(&v_known_17,c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"GLORIOUS_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
return Ok({if c.truth(v_known_17.get()){c.concat(&[S("Glorious "),c.get(v_known_17.get(),S("name"))?,S("")])}else{S("Glorious mouse")}});
}
Ok(U)
}
// GloriousHidClient_isWireless @ 48
fn v_GloriousHidClient_isWireless_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_19: {c.get({let optional=c.method(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"GLORIOUS_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_19 U;}optional},S("wireless"))?};if left.nil(){B(false)}else{left}});
}
Ok(U)
}
// GloriousHidClient_getDpiOptions @ 51
fn v_GloriousHidClient_getDpiOptions_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_21=Cell::new(U);
store(&v_options_21,c.list(&[]));
{let v_dpi_23=Cell::new(U);store(&v_dpi_23,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DPI_MIN")?);'v_loop_22: while c.truth(B(c.cmp(v_dpi_23.get(),c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_22_next: {let _=c.method(v_options_21.get(),S("push"),&[v_dpi_23.get()])?;}let _={let old=v_dpi_23.get();let new=c.add(old,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DPI_UNIT")?);store(&v_dpi_23,new);new};}}
return Ok(v_options_21.get());
}
Ok(U)
}
// callback @ 58
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_left_26=Cell::new(U);
let v_right_27=Cell::new(U);
store(&v_left_26,arg(args,0));
store(&v_right_27,arg(args,1));
Ok(D(c.num(v_left_26.get())-c.num(v_right_27.get())))
}
// callback @ 58
fn v_callback_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_29=Cell::new(U);
let v_v_30=arg(args,0);store(&v_hertz_29,c.get(v_v_30,D(1.0))?);
Ok(v_hertz_29.get())
}
// GloriousHidClient_getSupportedPollingRates @ 57
fn v_GloriousHidClient_getSupportedPollingRates_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.method(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_POLLING_RATES")?,S("map"),&[c.func(v_callback_28,false,Some(this),&[])])?,S("sort"),&[c.func(v_callback_25,false,Some(this),&[])])?);
}
Ok(U)
}
// GloriousHidClient_readStatus @ 60
fn v_GloriousHidClient_readStatus_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.method(this,S("statusFromState"),&[c.method(this,S("loadState"),&[])?])?);
}
Ok(U)
}
// GloriousHidClient_setDpi @ 64
fn v_GloriousHidClient_setDpi_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_33=Cell::new(U);
store(&v_dpi_33,arg(args,0));
{
let v_settings_34=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousIsSupportedDpi")?,U,&[v_dpi_33.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(v_dpi_33.get(),S("toLocaleString"),&[S("en-US")])?,S(" is not a supported DPI value.")])])?);}
store(&v_settings_34,c.method(this,S("loadState"),&[])?);
let _={let obj=c.get(v_settings_34.get(),S("stageDpis"))?;let key=c.get(v_settings_34.get(),S("activeStage"))?;c.set(obj,key,v_dpi_33.get())?};
let _=c.wait(c.method(this,S("pushSettings"),&[v_settings_34.get()])?)?;
return Ok(v_dpi_33.get());
}
Ok(U)
}
// GloriousHidClient_setPollingRate @ 72
fn v_GloriousHidClient_setPollingRate_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_36=Cell::new(U);
store(&v_pollingRateHz_36,arg(args,0));
{
let v_encoded_37=Cell::new(U);
let v_settings_38=Cell::new(U);
store(&v_encoded_37,c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousEncodePolling")?,U,&[v_pollingRateHz_36.get()])?);
if c.truth({let left=B(!c.truth(v_encoded_37.get()));if !c.truth(left){B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[v_pollingRateHz_36.get()])?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_pollingRateHz_36.get(),S(" Hz.")])])?);
}}
store(&v_settings_38,c.method(this,S("loadState"),&[])?);
let _={let obj=v_settings_38.get();let key=S("pollingCode");c.set(obj,key,v_encoded_37.get())?};
let _=c.wait(c.method(this,S("pushSettings"),&[v_settings_38.get()])?)?;
return Ok(v_pollingRateHz_36.get());
}
Ok(U)
}
// callback @ 83
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_40=caps[0];
let v_name_45=Cell::new(U);
let v_v_46=arg(args,0);store(&v_name_45,c.get(v_v_46,D(1.0))?);
Ok(B(c.eq(v_name_45.get(),c.val(v_value_40))))
}
// GloriousHidClient_setLiftOffDistance @ 82
fn v_GloriousHidClient_setLiftOffDistance_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_40=c.slot(U);
c.assign(v_value_40,arg(args,0));
{
let v_millimetres_41=Cell::new(U);
let v_settings_42=Cell::new(U);
store(&v_millimetres_41,'v_opt_43: {c.get({let optional=c.method(c.load("m_drivers_glorious_hid",super::m_drivers_glorious_hid::init,"LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_44,false,Some(this),&[v_value_40])])?;if optional.nil(){break 'v_opt_43 U;}optional},D(0.0))?});
if c.truth(B(!c.truth(v_millimetres_41.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support a "),c.method(c.val(v_value_40),S("toLowerCase"),&[])?,S(" lift-off distance.")])])?);}
store(&v_settings_42,c.method(this,S("loadState"),&[])?);
let _={let obj=v_settings_42.get();let key=S("lodMm");c.set(obj,key,v_millimetres_41.get())?};
let _=c.wait(c.method(this,S("pushSettings"),&[v_settings_42.get()])?)?;
return Ok(c.val(v_value_40));
}
Ok(U)
}
// GloriousHidClient_setDebounceTime @ 91
fn v_GloriousHidClient_setDebounceTime_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_48=Cell::new(U);
store(&v_milliseconds_48,arg(args,0));
{
let v_settings_49=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_48.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be an even number of milliseconds between 0 and "),c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEBOUNCE_MAX_MS")?,S(".")])])?);
}}
store(&v_settings_49,c.method(this,S("loadState"),&[])?);
let _={let obj=v_settings_49.get();let key=S("debounceMs");c.set(obj,key,c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousSanitizeDebounce")?,U,&[v_milliseconds_48.get()])?)?};
let _=c.wait(c.method(this,S("pushSettings"),&[v_settings_49.get()])?)?;
return Ok(c.get(v_settings_49.get(),S("debounceMs"))?);
}
Ok(U)
}
// GloriousHidClient_setSleepTimeout @ 100
fn v_GloriousHidClient_setSleepTimeout_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__seconds_51=Cell::new(U);
store(&v__seconds_51,arg(args,0));
{

return Err(c.new_(c.global("Error"),&[S("Auto sleep is not exposed by this device's protocol.")])?);
}
Ok(U)
}
// GloriousHidClient_getSettings @ 104
fn v_GloriousHidClient_getSettings_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("loadState"),&[])?);
}
Ok(U)
}
// GloriousHidClient_applySettings @ 108
fn v_GloriousHidClient_applySettings_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_54=Cell::new(U);
store(&v_settings_54,arg(args,0));
{
let v_normalized_55=Cell::new(U);
store(&v_normalized_55,c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousNormalizeSettings")?,U,&[v_settings_54.get()])?);
let _=c.wait(c.method(this,S("pushSettings"),&[v_normalized_55.get()])?)?;
return Ok(c.method(this,S("loadState"),&[])?);
}
Ok(U)
}
// GloriousHidClient_getLighting @ 114
fn v_GloriousHidClient_getLighting_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousNormalizeLighting")?,U,&[c.method(c.global("JSON"),S("parse"),&[{let left=c.method(c.global("localStorage"),S("getItem"),&[c.method(this,S("lightingKey"),&[])?])?;if left.nil(){S("{}")}else{left}}])?])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return({let v_obj_57=c.obj(&[]);c.copy(v_obj_57,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_LIGHTING")?)?;
c.set(v_obj_57,S("colors"),c.list(&{let mut v_v_58=Vec::new();v_v_58.extend(c.items(c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_LIGHTING")?,S("colors"))?)?);v_v_58}))?;v_obj_57}));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousHidClient_setLighting @ 122
fn v_GloriousHidClient_setLighting_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_60=Cell::new(U);
store(&v_lighting_60,arg(args,0));
{
let v_normalized_61=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
{'v_loop_62: for elem in c.items(c.call(c.load("m_glorious_index",super::m_glorious_index::init,"buildGloriousLightingPayload")?,U,&[v_lighting_60.get()])?)?{c.step()?;let v_fragment_63=Cell::new(U);store(&v_fragment_63,elem);'v_loop_62_next: {{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_CONFIG_REPORT_ID")?,c.method(v_fragment_63.get(),S("slice"),&[D(1.0)])?])?)?;
}}}}
store(&v_normalized_61,c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousNormalizeLighting")?,U,&[v_lighting_60.get()])?);
{let result=match (||->Result<Flow,V>{{

let _=c.method(c.global("localStorage"),S("setItem"),&[c.method(this,S("lightingKey"),&[])?,c.method(c.global("JSON"),S("stringify"),&[v_normalized_61.get()])?])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(v_normalized_61.get());
}
Ok(U)
}
// GloriousHidClient_getUiHints @ 136
fn v_GloriousHidClient_getUiHints_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.literal("{\"family\":\"glorious\",\"valuesVerified\":false,\"hideLodLow\":true,\"hideUnsupportedPollingRates\":true,\"hideProcessingCard\":true}")?);
}
Ok(U)
}
// GloriousHidClient_pushSettings @ 146
fn v_GloriousHidClient_pushSettings_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_66=Cell::new(U);
store(&v_settings_66,arg(args,0));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
{'v_loop_67: for elem in c.items(c.call(c.load("m_glorious_index",super::m_glorious_index::init,"buildGloriousSettingsPayload")?,U,&[v_settings_66.get()])?)?{c.step()?;let v_fragment_68=Cell::new(U);store(&v_fragment_68,elem);'v_loop_67_next: {{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_CONFIG_REPORT_ID")?,c.method(v_fragment_68.get(),S("slice"),&[D(1.0)])?])?)?;
}}}}
let _=c.method(this,S("saveState"),&[v_settings_66.get()])?;
}
Ok(U)
}
// callback @ 157
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_70=caps[0];
let v_millimetres_75=Cell::new(U);
let v_v_76=arg(args,0);store(&v_millimetres_75,c.get(v_v_76,D(0.0))?);
Ok(B(c.eq(v_millimetres_75.get(),c.get(c.val(v_settings_70),S("lodMm"))?)))
}
// GloriousHidClient_statusFromState @ 155
fn v_GloriousHidClient_statusFromState_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_70=c.slot(U);
c.assign(v_settings_70,arg(args,0));
{
let v_wireless_71=Cell::new(U);
let v_liftOffDistance_72=Cell::new(U);
store(&v_wireless_71,c.method(this,S("isWireless"),&[])?);
store(&v_liftOffDistance_72,{let left='v_opt_73: {c.get({let optional=c.method(c.load("m_drivers_glorious_hid",super::m_drivers_glorious_hid::init,"LIFT_OFF_DISTANCES")?,S("find"),&[c.func(v_callback_74,false,Some(this),&[v_settings_70])])?;if optional.nil(){break 'v_opt_73 U;}optional},D(1.0))?};if left.nil(){S("Medium")}else{left}});
return Ok(c.obj(&[(S("brand"),S("Glorious")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.method(this,S("getUiHints"),&[])?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),{let left=c.get(c.get(c.val(v_settings_70),S("stageDpis"))?,c.get(c.val(v_settings_70),S("activeStage"))?)?;if !c.truth(left){D(800.0)}else{left}}),
(S("pollingRateHz"),{let left=c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousDecodePolling")?,U,&[c.get(c.val(v_settings_70),S("pollingCode"))?])?;if left.nil(){D(1000.0)}else{left}}),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),c.add(c.get(c.val(v_settings_70),S("activeStage"))?,D(1.0))),
(S("connectionType"),{if c.truth(v_wireless_71.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_wireless_71.get()){S("2.4 GHz receiver · write-only config")}else{S("Wired USB · write-only config")}}),
(S("debounceMs"),c.get(c.val(v_settings_70),S("debounceMs"))?),
(S("liftOffDistance"),v_liftOffDistance_72.get()),
(S("firmware"),c.list(&[]))]));
}
Ok(U)
}
// GloriousHidClient_stateKey @ 178
fn v_GloriousHidClient_stateKey_77(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.concat(&[S("openmouse-glorious-state-v1:"),c.method(c.get(c.get(this,S("device"))?,S("vendorId"))?,S("toString"),&[D(16.0)])?,S("-"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S("")]));
}
Ok(U)
}
// GloriousHidClient_lightingKey @ 181
fn v_GloriousHidClient_lightingKey_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.concat(&[S("openmouse-glorious-lighting-v1:"),c.method(c.get(c.get(this,S("device"))?,S("vendorId"))?,S("toString"),&[D(16.0)])?,S("-"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S("")]));
}
Ok(U)
}
// GloriousHidClient_loadState @ 184
fn v_GloriousHidClient_loadState_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.call(c.load("m_glorious_index",super::m_glorious_index::init,"gloriousNormalizeSettings")?,U,&[c.method(c.global("JSON"),S("parse"),&[{let left=c.method(c.global("localStorage"),S("getItem"),&[c.method(this,S("stateKey"),&[])?])?;if left.nil(){S("{}")}else{left}}])?])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return({let v_obj_80=c.obj(&[]);c.copy(v_obj_80,c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_SETTINGS")?)?;
c.set(v_obj_80,S("stageDpis"),c.list(&{let mut v_v_81=Vec::new();v_v_81.extend(c.items(c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_SETTINGS")?,S("stageDpis"))?)?);v_v_81}))?;
c.set(v_obj_80,S("stageColors"),c.list(&{let mut v_v_82=Vec::new();v_v_82.extend(c.items(c.get(c.load("m_glorious_index",super::m_glorious_index::init,"GLORIOUS_DEFAULT_SETTINGS")?,S("stageColors"))?)?);v_v_82}))?;v_obj_80}));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousHidClient_saveState @ 196
fn v_GloriousHidClient_saveState_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_84=Cell::new(U);
store(&v_settings_84,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

let _=c.method(c.global("localStorage"),S("setItem"),&[c.method(this,S("stateKey"),&[])?,c.method(c.global("JSON"),S("stringify"),&[v_settings_84.get()])?])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// GloriousHidClient_fields @ 0
fn v_GloriousHidClient_fields_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("pollIntervalMs");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
