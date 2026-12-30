// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/keychron/nape-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_keychron_nape_hid","QUERY_TIMEOUT_MS",D(1200.0));
c.define("m_drivers_keychron_nape_hid","DPI_STAGE_COUNT",D(5.0));
c.define("m_drivers_keychron_nape_hid","NAPE_DISPLAY_NAME",S("Nape Pro"));
c.define("m_drivers_keychron_nape_hid","PRODUCT_IDS",c.new_(c.global("Set"),&[c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_PRODUCTS")?,S("keys"),&[])?])?);
c.define("m_drivers_keychron_nape_hid","KeychronNapeHidClient",{let class=c.class("KeychronNapeHidClient",U,c.func(v_KeychronNapeHidClient_fields_236,false,None,&[]),c.func(v_KeychronNapeHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_KeychronNapeHidClient_isSupported_3,false,None,&[])),
(false,false,"open",c.func(v_KeychronNapeHidClient_open_7,true,None,&[])),
(false,false,"openDevice",c.func(v_KeychronNapeHidClient_openDevice_8,true,None,&[])),
(false,false,"close",c.func(v_KeychronNapeHidClient_close_9,true,None,&[])),
(false,false,"isReceiver",c.func(v_KeychronNapeHidClient_isReceiver_11,false,None,&[])),
(false,false,"ensureNapeCompatible",c.func(v_KeychronNapeHidClient_ensureNapeCompatible_13,true,None,&[])),
(false,false,"incompatibleReceiverMessage",c.func(v_KeychronNapeHidClient_incompatibleReceiverMessage_20,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_KeychronNapeHidClient_getDpiOptions_23,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_KeychronNapeHidClient_getSleepOptions_27,false,None,&[])),
(false,false,"readStatus",c.func(v_KeychronNapeHidClient_readStatus_29,true,None,&[])),
(false,false,"setDpi",c.func(v_KeychronNapeHidClient_setDpi_63,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_KeychronNapeHidClient_setActiveDpiStage_66,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_KeychronNapeHidClient_setDpiStageValue_69,true,None,&[])),
(false,false,"setPollingRate",c.func(v_KeychronNapeHidClient_setPollingRate_72,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_KeychronNapeHidClient_setLiftOffDistance_76,true,None,&[])),
(false,false,"setMotionSync",c.func(v_KeychronNapeHidClient_setMotionSync_78,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_KeychronNapeHidClient_setAngleSnapping_80,true,None,&[])),
(false,false,"setRippleControl",c.func(v_KeychronNapeHidClient_setRippleControl_82,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_KeychronNapeHidClient_setDebounceTime_84,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_KeychronNapeHidClient_setSleepTimeout_86,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_KeychronNapeHidClient_setPerformanceMode_92,true,None,&[])),
(false,false,"setLayer",c.func(v_KeychronNapeHidClient_setLayer_94,true,None,&[])),
(false,false,"readLayerKeymap",c.func(v_KeychronNapeHidClient_readLayerKeymap_100,true,None,&[])),
(false,false,"setLayerOrientation",c.func(v_KeychronNapeHidClient_setLayerOrientation_115,true,None,&[])),
(false,false,"setKeycode",c.func(v_KeychronNapeHidClient_setKeycode_126,true,None,&[])),
(false,false,"setEncoder",c.func(v_KeychronNapeHidClient_setEncoder_137,true,None,&[])),
(false,false,"getDpiStage",c.func(v_KeychronNapeHidClient_getDpiStage_148,true,None,&[])),
(false,false,"getDpiValue",c.func(v_KeychronNapeHidClient_getDpiValue_152,true,None,&[])),
(false,false,"getAllDpiValues",c.func(v_KeychronNapeHidClient_getAllDpiValues_157,true,None,&[])),
(false,false,"writeDpiStageValue",c.func(v_KeychronNapeHidClient_writeDpiStageValue_161,true,None,&[])),
(false,false,"getBattery",c.func(v_KeychronNapeHidClient_getBattery_167,true,None,&[])),
(false,false,"getOrientationIndex",c.func(v_KeychronNapeHidClient_getOrientationIndex_171,true,None,&[])),
(false,false,"getLayerOrientationIndex",c.func(v_KeychronNapeHidClient_getLayerOrientationIndex_175,true,None,&[])),
(false,false,"getOrientation",c.func(v_KeychronNapeHidClient_getOrientation_180,true,None,&[])),
(false,false,"getCustomDpi",c.func(v_KeychronNapeHidClient_getCustomDpi_182,true,None,&[])),
(false,false,"getPolling",c.func(v_KeychronNapeHidClient_getPolling_186,true,None,&[])),
(false,false,"getSleepTimeout",c.func(v_KeychronNapeHidClient_getSleepTimeout_190,true,None,&[])),
(false,false,"getFirmwareVersion",c.func(v_KeychronNapeHidClient_getFirmwareVersion_194,true,None,&[])),
(false,false,"readLayers",c.func(v_KeychronNapeHidClient_readLayers_198,true,None,&[])),
(false,false,"usableLayerCount",c.func(v_KeychronNapeHidClient_usableLayerCount_201,true,None,&[])),
(false,false,"getLayerCount",c.func(v_KeychronNapeHidClient_getLayerCount_203,true,None,&[])),
(false,false,"getCurrentLayer",c.func(v_KeychronNapeHidClient_getCurrentLayer_207,true,None,&[])),
(false,false,"write",c.func(v_KeychronNapeHidClient_write_211,true,None,&[])),
(false,false,"query",c.func(v_KeychronNapeHidClient_query_216,true,None,&[]))]);class});
Ok(U)
}
// KeychronNapeHidClient_constructor @ 18
fn v_KeychronNapeHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 24
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_6=Cell::new(U);
store(&v_collection_6,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_6.get(),S("usagePage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_RAW_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_6.get(),S("usage"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_RAW_USAGE")?))}else{left}})
}
// KeychronNapeHidClient_isSupported @ 21
fn v_KeychronNapeHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"PRODUCT_IDS")?,S("has"),&[c.get(v_device_4.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// KeychronNapeHidClient_open @ 27
fn v_KeychronNapeHidClient_open_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("openDevice"),&[])?)?;
let _=c.wait(c.method(this,S("ensureNapeCompatible"),&[])?)?;
}
Ok(U)
}
// KeychronNapeHidClient_openDevice @ 31
fn v_KeychronNapeHidClient_openDevice_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
if c.truth(B(!c.truth(c.get(this,S("openedListener"))?))){{

let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("openedListener");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// KeychronNapeHidClient_close @ 39
fn v_KeychronNapeHidClient_close_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(this,S("openedListener"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onInputReport"))?])?;
let _={let obj=this;let key=S("openedListener");c.set(obj,key,B(false))?};
}}
let _='v_opt_10: {{let recv=c.get(this,S("responseWaiter"))?;if recv.nil(){break 'v_opt_10 U;}c.method(recv,S("reject"),&[c.new_(c.global("Error"),&[S("The Keychron device was closed.")])?])?}};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("napeVerified");c.set(obj,key,Null)?};
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// KeychronNapeHidClient_isReceiver @ 50
fn v_KeychronNapeHidClient_isReceiver_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_12: {c.get({let optional=c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_12 U;}optional},S("receiver"))?},B(true))));
}
Ok(U)
}
// callback @ 77
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// KeychronNapeHidClient_ensureNapeCompatible @ 53
fn v_KeychronNapeHidClient_ensureNapeCompatible_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(this,S("isReceiver"),&[])?))){{

let _={let obj=this;let key=S("napeVerified");c.set(obj,key,B(true))?};
return Ok(U);
}}
if c.truth(B(c.eq(c.get(this,S("napeVerified"))?,B(true)))){return Ok(U);}
if c.truth(B(c.eq(c.get(this,S("napeVerified"))?,B(false)))){{

return Err(c.new_(c.global("Error"),&[c.method(this,S("incompatibleReceiverMessage"),&[])?])?);
}}
{let result=match (||->Result<Flow,V>{{
let v_orientationIndex_14=Cell::new(U);
let v_stage_15=Cell::new(U);
let v_dpi_16=Cell::new(U);
store(&v_orientationIndex_14,c.wait(c.method(this,S("getOrientationIndex"),&[])?)?);
if c.truth({let left=B(c.cmp(v_orientationIndex_14.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_orientationIndex_14.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ORIENTATION_STEPS")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("orientation out of range")])?);
}}
store(&v_stage_15,c.wait(c.method(this,S("getDpiStage"),&[])?)?);
store(&v_dpi_16,c.wait(c.method(this,S("getDpiValue"),&[v_stage_15.get()])?)?);
if c.truth({let left={let left=B(c.cmp(v_dpi_16.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MIN")?)<0.0);if !c.truth(left){B(c.cmp(v_dpi_16.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_16.get())%c.num(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("dpi "),v_dpi_16.get(),S(" outside Nape Pro range")])])?);
}}
let _={let obj=this;let key=S("napeVerified");c.set(obj,key,B(true))?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_17=Cell::new(U);store(&v_error_17,caught);{
let v_detail_18=Cell::new(U);
let _={let obj=this;let key=S("napeVerified");c.set(obj,key,B(false))?};
let _=c.wait(c.method(c.method(this,S("close"),&[])?,S("catch"),&[c.func(v_callback_19,false,Some(this),&[])])?)?;
store(&v_detail_18,{if c.truth(B(c.is_a(v_error_17.get(),c.global("Error")))){c.get(v_error_17.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_17.get()])?}});
return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.method(this,S("incompatibleReceiverMessage"),&[])?,S(" ("),v_detail_18.get(),S(")")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// KeychronNapeHidClient_incompatibleReceiverMessage @ 82
fn v_KeychronNapeHidClient_incompatibleReceiverMessage_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_receiver_21=Cell::new(U);
store(&v_receiver_21,{let left='v_opt_22: {c.get({let optional=c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_22 U;}optional},S("name"))?};if left.nil(){S("Keychron receiver")}else{left}});
return Ok(c.add(c.concat(&[S("This "),v_receiver_21.get(),S(" is not paired to a Nape Pro that OpenMouse can control. ")]),S("Use the wired cable, or pair a Nape Pro to the receiver.")));
}
Ok(U)
}
// KeychronNapeHidClient_getDpiOptions @ 87
fn v_KeychronNapeHidClient_getDpiOptions_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_24=Cell::new(U);
store(&v_options_24,c.list(&[]));
{let v_dpi_26=Cell::new(U);store(&v_dpi_26,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MIN")?);'v_loop_25: while c.truth(B(c.cmp(v_dpi_26.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_25_next: {let _=c.method(v_options_24.get(),S("push"),&[v_dpi_26.get()])?;}let _={let old=v_dpi_26.get();let new=c.add(old,c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_STEP")?);store(&v_dpi_26,new);new};}}
return Ok(v_options_24.get());
}
Ok(U)
}
// KeychronNapeHidClient_getSleepOptions @ 93
fn v_KeychronNapeHidClient_getSleepOptions_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_28=Vec::new();v_v_28.extend(c.items(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_SLEEP_OPTIONS")?)?);v_v_28}));
}
Ok(U)
}
// callback @ 99
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 102
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 103
fn v_callback_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 104
fn v_callback_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 105
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 106
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 107
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_31=caps[0];
let v_entry_52=Cell::new(U);
store(&v_entry_52,arg(args,0));
Ok(B(c.eq(c.get(v_entry_52.get(),S("index"))?,c.val(v_stage_31))))
}
// callback @ 145
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_58=Cell::new(U);
store(&v_entry_58,arg(args,0));
Ok(c.get(v_entry_58.get(),S("value"))?)
}
// KeychronNapeHidClient_readStatus @ 97
fn v_KeychronNapeHidClient_readStatus_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_30=Cell::new(U);
let v_stage_31=c.slot(U);
let v_stages_32=Cell::new(U);
let v_battery_33=Cell::new(U);
let v_polling_34=Cell::new(U);
let v_orientation_35=Cell::new(U);
let v_sleepTimeout_36=Cell::new(U);
let v_layers_37=Cell::new(U);
let v_activeRead_38=Cell::new(U);
let v_active_39=Cell::new(U);
let v_dpi_40=Cell::new(U);
let v_product_41=Cell::new(U);
let v_viaReceiver_42=Cell::new(U);
let v_displayName_43=Cell::new(U);
let v_connectionDetail_44=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_firmware_30,c.wait(c.method(c.method(this,S("getFirmwareVersion"),&[])?,S("catch"),&[c.func(v_callback_45,false,Some(this),&[])])?)?);
c.assign(v_stage_31,c.wait(c.method(this,S("getDpiStage"),&[])?)?);
store(&v_stages_32,c.wait(c.method(this,S("getAllDpiValues"),&[])?)?);
store(&v_battery_33,c.wait(c.method(c.method(this,S("getBattery"),&[])?,S("catch"),&[c.func(v_callback_46,false,Some(this),&[])])?)?);
store(&v_polling_34,c.wait(c.method(c.method(this,S("getPolling"),&[])?,S("catch"),&[c.func(v_callback_47,false,Some(this),&[])])?)?);
store(&v_orientation_35,c.wait(c.method(c.method(this,S("getOrientation"),&[])?,S("catch"),&[c.func(v_callback_48,false,Some(this),&[])])?)?);
store(&v_sleepTimeout_36,c.wait(c.method(c.method(this,S("getSleepTimeout"),&[])?,S("catch"),&[c.func(v_callback_49,false,Some(this),&[])])?)?);
store(&v_layers_37,c.wait(c.method(c.method(this,S("readLayers"),&[])?,S("catch"),&[c.func(v_callback_50,false,Some(this),&[])])?)?);
store(&v_activeRead_38,c.method(v_stages_32.get(),S("find"),&[c.func(v_callback_51,false,Some(this),&[v_stage_31])])?);
store(&v_active_39,{let left=v_activeRead_38.get();if left.nil(){c.get(v_stages_32.get(),D(0.0))?}else{left}});
store(&v_dpi_40,{let left='v_opt_53: {c.get({let optional=v_active_39.get();if optional.nil(){break 'v_opt_53 U;}optional},S("value"))?};if left.nil(){D(800.0)}else{left}});
store(&v_product_41,c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_viaReceiver_42,B(c.eq('v_opt_54: {c.get({let optional=v_product_41.get();if optional.nil(){break 'v_opt_54 U;}optional},S("receiver"))?},B(true))));
store(&v_displayName_43,{if c.truth(v_viaReceiver_42.get()){c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"NAPE_DISPLAY_NAME")?}else{{let left={let left='v_opt_55: {c.get({let optional=v_product_41.get();if optional.nil(){break 'v_opt_55 U;}optional},S("name"))?};if !c.truth(left){c.get(c.get(this,S("device"))?,S("productName"))?}else{left}};if !c.truth(left){c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"NAPE_DISPLAY_NAME")?}else{left}}}});
store(&v_connectionDetail_44,c.method(c.method(c.list(&[{if c.truth(v_viaReceiver_42.get()){c.concat(&[S("2.4 GHz ("),{let left='v_opt_56: {c.get({let optional=v_product_41.get();if optional.nil(){break 'v_opt_56 U;}optional},S("name"))?};if left.nil(){S("receiver")}else{left}},S(")")])}else{S("Wired USB")}},{if c.truth(B(!c.eq(v_orientation_35.get(),Null))){c.concat(&[S(""),v_orientation_35.get(),S("° orientation")])}else{Null}},c.concat(&[S("DPI stage "),c.add(c.val(v_stage_31),D(1.0)),S("/"),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"DPI_STAGE_COUNT")?,S("")]),{if c.truth(v_layers_37.get()){c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronLayerLabel")?,U,&[c.get(v_layers_37.get(),S("current"))?])?}else{Null}}]),S("filter"),&[c.global("Boolean")])?,S("join"),&[S(" · ")])?);
return Ok(c.obj(&[(S("brand"),S("Keychron")),
(S("name"),v_displayName_43.get()),
(S("ui"),c.obj(&[(S("family"),S("keychron-nape")),
(S("defaultDisplayName"),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"NAPE_DISPLAY_NAME")?),
(S("valuesVerified"),{let left=B(!c.eq(v_polling_34.get(),Null));if c.truth(left){B(!c.eq(v_activeRead_38.get(),U))}else{left}}),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("forceShowBattery"),B(true)),
(S("showAdvancedSection"),B(!c.eq(v_sleepTimeout_36.get(),Null))),
(S("pollingNote"),S("Nape Pro exposes polling through Keychron's misc HID commands when the firmware allows it.")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"DPI_STAGE_COUNT")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MIN")?),
(S("maxDpi"),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MAX")?),
(S("stepDpi"),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_STEP")?)]))])),
(S("batteryPercent"),{if c.truth({let left=v_battery_33.get();if c.truth(left){B(c.cmp(c.get(v_battery_33.get(),S("percent"))?,D(100.0))<=0.0)}else{left}}){c.get(v_battery_33.get(),S("percent"))?}else{Null}}),
(S("batteryState"),{if c.truth(v_battery_33.get()){c.get(v_battery_33.get(),S("state"))?}else{S("Unknown")}}),
(S("dpi"),v_dpi_40.get()),
(S("dpiStages"),c.method(v_stages_32.get(),S("map"),&[c.func(v_callback_57,false,Some(this),&[])])?),
(S("activeDpiStage"),c.val(v_stage_31)),
(S("pollingRateHz"),{let left='v_opt_59: {c.get({let optional=v_polling_34.get();if optional.nil(){break 'v_opt_59 U;}optional},S("rateHz"))?};if left.nil(){D(1000.0)}else{left}}),
(S("supportedPollingRates"),{let left='v_opt_60: {c.get({let optional=v_polling_34.get();if optional.nil(){break 'v_opt_60 U;}optional},S("supported"))?};if left.nil(){c.list(&[D(1000.0)])}else{left}}),
(S("activeProfile"),Null),
(S("connectionDetail"),{let left=v_connectionDetail_44.get();if !c.truth(left){S("Keychron Launcher protocol")}else{left}}),
(S("liftOffDistance"),Null),
(S("supportedLiftOffDistances"),c.list(&[])),
(S("sleepTimeout"),v_sleepTimeout_36.get()),
(S("napeLayer"),'v_opt_61: {c.get({let optional=v_layers_37.get();if optional.nil(){break 'v_opt_61 U;}optional},S("current"))?}),
(S("napeLayerCount"),'v_opt_62: {c.get({let optional=v_layers_37.get();if optional.nil(){break 'v_opt_62 U;}optional},S("count"))?}),
(S("firmware"),c.list(&[{let left=v_firmware_30.get();if left.nil(){S("Firmware unavailable")}else{left}}]))]));
}
Ok(U)
}
// KeychronNapeHidClient_setDpi @ 159
fn v_KeychronNapeHidClient_setDpi_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_64=Cell::new(U);
store(&v_dpi_64,arg(args,0));
{
let v_stage_65=Cell::new(U);
if c.truth({let left=B(c.cmp(v_dpi_64.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MIN")?)<0.0);if !c.truth(left){B(c.cmp(v_dpi_64.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Nape Pro DPI must be between "),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MIN")?,S(" and "),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MAX")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_stage_65,c.wait(c.method(this,S("getDpiStage"),&[])?)?);
return Ok(c.wait(c.method(this,S("writeDpiStageValue"),&[v_stage_65.get(),v_dpi_64.get()])?)?);
}
Ok(U)
}
// KeychronNapeHidClient_setActiveDpiStage @ 168
fn v_KeychronNapeHidClient_setActiveDpiStage_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_67=Cell::new(U);
store(&v_stage_67,arg(args,0));
{
let v_confirmed_68=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_67.get()])?));if !c.truth(left){B(c.cmp(v_stage_67.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_67.get(),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"DPI_STAGE_COUNT")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setDpiStage"))?,D((c.int(v_stage_67.get())&c.int(D(255.0)))as f64)])])?)?;
store(&v_confirmed_68,c.wait(c.method(this,S("getDpiStage"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_68.get(),v_stage_67.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept DPI stage "),c.add(v_confirmed_68.get(),D(1.0)),S(".")])])?);}
return Ok(v_confirmed_68.get());
}
Ok(U)
}
// KeychronNapeHidClient_setDpiStageValue @ 180
fn v_KeychronNapeHidClient_setDpiStageValue_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_70=Cell::new(U);
let v_dpi_71=Cell::new(U);
store(&v_stage_70,arg(args,0));
store(&v_dpi_71,arg(args,1));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_70.get()])?));if !c.truth(left){B(c.cmp(v_stage_70.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_70.get(),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"DPI_STAGE_COUNT")?,S(".")])])?);
}}
if c.truth({let left=B(c.cmp(v_dpi_71.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MIN")?)<0.0);if !c.truth(left){B(c.cmp(v_dpi_71.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Nape Pro DPI must be between "),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MIN")?,S(" and "),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_DPI_MAX")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.wait(c.method(this,S("writeDpiStageValue"),&[v_stage_70.get(),v_dpi_71.get()])?)?);
}
Ok(U)
}
// KeychronNapeHidClient_setPollingRate @ 190
fn v_KeychronNapeHidClient_setPollingRate_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_73=Cell::new(U);
store(&v_pollingRateHz_73,arg(args,0));
{
let v_current_74=Cell::new(U);
let v_shift_75=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_current_74,c.wait(c.method(this,S("getPolling"),&[])?)?);
if c.truth(B(!c.truth(c.method(c.get(v_current_74.get(),S("supported"))?,S("includes"),&[v_pollingRateHz_73.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("This Nape Pro connection does not support "),v_pollingRateHz_73.get(),S(" Hz.")])])?);
}}
store(&v_shift_75,c.method(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_POLLING_TABLE")?,S("indexOf"),&[v_pollingRateHz_73.get()])?);
if c.truth(B(c.cmp(v_shift_75.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported polling rate "),v_pollingRateHz_73.get(),S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_MISC_COMMAND")?,S("setPolling"))?,D((c.int(v_shift_75.get())&c.int(D(255.0)))as f64),D((c.int(v_shift_75.get())&c.int(D(255.0)))as f64)])])?)?;
return Ok(c.get(c.wait(c.method(this,S("getPolling"),&[])?)?,S("rateHz"))?);
}
Ok(U)
}
// KeychronNapeHidClient_setLiftOffDistance @ 202
fn v_KeychronNapeHidClient_setLiftOffDistance_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__lod_77=Cell::new(U);
store(&v__lod_77,arg(args,0));
{

return Err(c.new_(c.global("Error"),&[S("Lift-off distance is not exposed by the Nape Pro Launcher protocol.")])?);
}
Ok(U)
}
// KeychronNapeHidClient_setMotionSync @ 205
fn v_KeychronNapeHidClient_setMotionSync_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__enabled_79=Cell::new(U);
store(&v__enabled_79,arg(args,0));
{

return Err(c.new_(c.global("Error"),&[S("Motion Sync is not exposed by the Nape Pro Launcher protocol.")])?);
}
Ok(U)
}
// KeychronNapeHidClient_setAngleSnapping @ 208
fn v_KeychronNapeHidClient_setAngleSnapping_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__enabled_81=Cell::new(U);
store(&v__enabled_81,arg(args,0));
{

return Err(c.new_(c.global("Error"),&[S("Angle snapping is not exposed by the Nape Pro Launcher protocol.")])?);
}
Ok(U)
}
// KeychronNapeHidClient_setRippleControl @ 211
fn v_KeychronNapeHidClient_setRippleControl_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__enabled_83=Cell::new(U);
store(&v__enabled_83,arg(args,0));
{

return Err(c.new_(c.global("Error"),&[S("Ripple control is not exposed by the Nape Pro Launcher protocol.")])?);
}
Ok(U)
}
// KeychronNapeHidClient_setDebounceTime @ 214
fn v_KeychronNapeHidClient_setDebounceTime_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__debounceMs_85=Cell::new(U);
store(&v__debounceMs_85,arg(args,0));
{

return Err(c.new_(c.global("Error"),&[S("Debounce is not exposed by the Nape Pro Launcher protocol.")])?);
}
Ok(U)
}
// callback @ 225
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_91=Cell::new(U);
store(&v_bytes_91,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_91.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_91.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_MISC_COMMAND")?,S("setSleep"))?))}else{left}})
}
// KeychronNapeHidClient_setSleepTimeout @ 217
fn v_KeychronNapeHidClient_setSleepTimeout_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_87=Cell::new(U);
store(&v_seconds_87,arg(args,0));
{
let v_reply_88=Cell::new(U);
let v_confirmed_89=Cell::new(U);
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_seconds_87.get()])?));if !c.truth(left){B(c.cmp(v_seconds_87.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_SLEEP_MIN_SECONDS")?)<0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The sleep time cannot be less than 1 minute.")])?);
}}
if c.truth(B(c.cmp(v_seconds_87.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_SLEEP_MAX_SECONDS")?)>0.0)){{

return Err(c.new_(c.global("Error"),&[S("The sleep time cannot be more than 12:59:59.")])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_reply_88,c.wait(c.method(this,S("query"),&[c.func(v_callback_90,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeSleepTimeout")?,U,&[v_seconds_87.get()])?])?)?);
if c.truth(B(!c.eq({let left=c.get(v_reply_88.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))){{

return Err(c.new_(c.global("Error"),&[S("The Nape Pro rejected the requested sleep timeout.")])?);
}}
store(&v_confirmed_89,c.wait(c.method(this,S("getSleepTimeout"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_89.get(),v_seconds_87.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept a "),v_confirmed_89.get(),S(" second sleep timeout instead of "),v_seconds_87.get(),S(" seconds.")])])?);
}}
return Ok(v_confirmed_89.get());
}
Ok(U)
}
// KeychronNapeHidClient_setPerformanceMode @ 235
fn v_KeychronNapeHidClient_setPerformanceMode_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__enabled_93=Cell::new(U);
store(&v__enabled_93,arg(args,0));
{

return Err(c.new_(c.global("Error"),&[S("Performance mode is not exposed by the Nape Pro Launcher protocol.")])?);
}
Ok(U)
}
// callback @ 245
fn v_callback_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_99=Cell::new(U);
store(&v_bytes_99,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_99.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_99.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setLayer"))?))}else{left}})
}
// KeychronNapeHidClient_setLayer @ 239
fn v_KeychronNapeHidClient_setLayer_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_95=Cell::new(U);
store(&v_layer_95,arg(args,0));
{
let v_count_96=Cell::new(U);
let v_confirmed_97=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_count_96,c.wait(c.method(this,S("usableLayerCount"),&[])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_layer_95.get()])?));if !c.truth(left){B(c.cmp(v_layer_95.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_layer_95.get(),v_count_96.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Layer must be between 1 and "),v_count_96.get(),S(".")])])?);
}}
let _=c.wait(c.method(this,S("query"),&[c.func(v_callback_98,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeSetLayer")?,U,&[v_layer_95.get()])?])?)?;
store(&v_confirmed_97,c.wait(c.method(this,S("getCurrentLayer"),&[])?)?);
if c.truth(B(!c.eq(v_confirmed_97.get(),v_layer_95.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept layer "),v_confirmed_97.get(),S(" instead of layer "),v_layer_95.get(),S(".")])])?);
}}
return Ok(v_confirmed_97.get());
}
Ok(U)
}
// callback @ 255
fn v_callback_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_109=Cell::new(U);
store(&v_bytes_109,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_109.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getBuffer"))?)))
}
// callback @ 257
fn v_callback_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_111=Cell::new(U);
store(&v_bytes_111,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_111.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getEncoder"))?));if c.truth(left){B(c.eq(c.get(v_bytes_111.get(),D(3.0))?,D(0.0)))}else{left}})
}
// callback @ 258
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_113=Cell::new(U);
store(&v_bytes_113,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_113.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getEncoder"))?));if c.truth(left){B(c.eq(c.get(v_bytes_113.get(),D(3.0))?,D(1.0)))}else{left}})
}
// callback @ 259
fn v_callback_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(0.0))
}
// KeychronNapeHidClient_readLayerKeymap @ 252
fn v_KeychronNapeHidClient_readLayerKeymap_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_101=Cell::new(U);
store(&v_layer_101,arg(args,0));
{
let v_viaLayer_102=Cell::new(U);
let v_buffer_103=Cell::new(U);
let v_columns_104=Cell::new(U);
let v_ccw_105=Cell::new(U);
let v_cw_106=Cell::new(U);
let v_orientationIndex_107=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_viaLayer_102,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronUserLayerToVia")?,U,&[v_layer_101.get()])?);
store(&v_buffer_103,c.wait(c.method(this,S("query"),&[c.func(v_callback_108,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeGetBuffer")?,U,&[v_viaLayer_102.get()])?])?)?);
store(&v_columns_104,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeKeymapBuffer")?,U,&[v_buffer_103.get()])?);
store(&v_ccw_105,c.wait(c.method(this,S("query"),&[c.func(v_callback_110,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeGetEncoder")?,U,&[v_viaLayer_102.get(),B(false)])?])?)?);
store(&v_cw_106,c.wait(c.method(this,S("query"),&[c.func(v_callback_112,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeGetEncoder")?,U,&[v_viaLayer_102.get(),B(true)])?])?)?);
store(&v_orientationIndex_107,c.wait(c.method(c.method(this,S("getLayerOrientationIndex"),&[v_layer_101.get()])?,S("catch"),&[c.func(v_callback_114,false,Some(this),&[])])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronLayerKeymapFromCodes")?,U,&[v_layer_101.get(),v_columns_104.get(),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeKeycodeReply")?,U,&[v_ccw_105.get()])?,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeKeycodeReply")?,U,&[v_cw_106.get()])?,{if c.truth({let left=B(c.cmp(v_orientationIndex_107.get(),D(0.0))>=0.0);if c.truth(left){B(c.cmp(v_orientationIndex_107.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ORIENTATION_STEPS")?)<0.0)}else{left}}){v_orientationIndex_107.get()}else{D(0.0)}}])?);
}
Ok(U)
}
// callback @ 269
fn v_callback_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_123=Cell::new(U);
store(&v_bytes_123,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_123.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_123.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setLayerOrientation"))?))}else{left}})
}
// callback @ 276
fn v_callback_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_125=Cell::new(U);
store(&v_bytes_125,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_125.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_125.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setOrientation"))?))}else{left}})
}
// KeychronNapeHidClient_setLayerOrientation @ 262
fn v_KeychronNapeHidClient_setLayerOrientation_115(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_116=Cell::new(U);
let v_index_117=Cell::new(U);
store(&v_layer_116,arg(args,0));
store(&v_index_117,arg(args,1));
{
let v_count_118=Cell::new(U);
let v_next_119=Cell::new(U);
let v_confirmed_120=Cell::new(U);
let v_current_121=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_count_118,c.wait(c.method(this,S("usableLayerCount"),&[])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_layer_116.get()])?));if !c.truth(left){B(c.cmp(v_layer_116.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_layer_116.get(),v_count_118.get())>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Layer must be between 1 and "),v_count_118.get(),S(".")])])?);
}}
store(&v_next_119,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronOrientationIndex")?,U,&[v_index_117.get()])?);
let _=c.wait(c.method(this,S("query"),&[c.func(v_callback_122,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeSetLayerOrientation")?,U,&[v_layer_116.get(),v_next_119.get()])?])?)?;
store(&v_confirmed_120,c.wait(c.method(this,S("getLayerOrientationIndex"),&[v_layer_116.get()])?)?);
if c.truth(B(!c.eq(v_confirmed_120.get(),v_next_119.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept orientation index "),v_confirmed_120.get(),S(" on that layer instead of "),v_next_119.get(),S(".")])])?);
}}
store(&v_current_121,c.wait(c.method(this,S("getCurrentLayer"),&[])?)?);
if c.truth(B(c.eq(v_current_121.get(),v_layer_116.get()))){{

let _=c.wait(c.method(this,S("query"),&[c.func(v_callback_124,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeSetOrientation")?,U,&[v_next_119.get()])?])?)?;
}}
return Ok(v_confirmed_120.get());
}
Ok(U)
}
// callback @ 283
fn v_callback_133(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_134=Cell::new(U);
store(&v_bytes_134,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_134.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("setKeycode"))?)))
}
// callback @ 284
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_col_128=caps[0];
let v_bytes_136=Cell::new(U);
store(&v_bytes_136,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_136.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getKeycode"))?));if c.truth(left){B(c.eq(c.get(v_bytes_136.get(),D(3.0))?,D((c.int(c.val(v_col_128))&c.int(D(255.0)))as f64)))}else{left}})
}
// KeychronNapeHidClient_setKeycode @ 280
fn v_KeychronNapeHidClient_setKeycode_126(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_127=Cell::new(U);
let v_col_128=c.slot(U);
let v_keycode_129=Cell::new(U);
store(&v_layer_127,arg(args,0));
c.assign(v_col_128,arg(args,1));
store(&v_keycode_129,arg(args,2));
{
let v_viaLayer_130=Cell::new(U);
let v_confirmed_131=Cell::new(U);
let v_actual_132=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_viaLayer_130,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronUserLayerToVia")?,U,&[v_layer_127.get()])?);
let _=c.wait(c.method(this,S("query"),&[c.func(v_callback_133,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeSetKeycode")?,U,&[v_viaLayer_130.get(),c.val(v_col_128),v_keycode_129.get()])?])?)?;
store(&v_confirmed_131,c.wait(c.method(this,S("query"),&[c.func(v_callback_135,false,Some(this),&[v_col_128]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeGetKeycode")?,U,&[v_viaLayer_130.get(),c.val(v_col_128)])?])?)?);
store(&v_actual_132,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeKeycodeReply")?,U,&[v_confirmed_131.get()])?);
if c.truth(B(!c.eq(v_actual_132.get(),v_keycode_129.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept 0x"),c.method(v_actual_132.get(),S("toString"),&[D(16.0)])?,S(" on that button instead of 0x"),c.method(v_keycode_129.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
return Ok(v_actual_132.get());
}
Ok(U)
}
// callback @ 294
fn v_callback_144(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_145=Cell::new(U);
store(&v_bytes_145,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_145.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("setEncoder"))?)))
}
// callback @ 295
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_clockwise_139=caps[0];
let v_bytes_147=Cell::new(U);
store(&v_bytes_147,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_147.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getEncoder"))?));if c.truth(left){B(c.eq(c.get(v_bytes_147.get(),D(3.0))?,{if c.truth(c.val(v_clockwise_139)){D(1.0)}else{D(0.0)}}))}else{left}})
}
// KeychronNapeHidClient_setEncoder @ 291
fn v_KeychronNapeHidClient_setEncoder_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_138=Cell::new(U);
let v_clockwise_139=c.slot(U);
let v_keycode_140=Cell::new(U);
store(&v_layer_138,arg(args,0));
c.assign(v_clockwise_139,arg(args,1));
store(&v_keycode_140,arg(args,2));
{
let v_viaLayer_141=Cell::new(U);
let v_confirmed_142=Cell::new(U);
let v_actual_143=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_viaLayer_141,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronUserLayerToVia")?,U,&[v_layer_138.get()])?);
let _=c.wait(c.method(this,S("query"),&[c.func(v_callback_144,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeSetEncoder")?,U,&[v_viaLayer_141.get(),c.val(v_clockwise_139),v_keycode_140.get()])?])?)?;
store(&v_confirmed_142,c.wait(c.method(this,S("query"),&[c.func(v_callback_146,false,Some(this),&[v_clockwise_139]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeGetEncoder")?,U,&[v_viaLayer_141.get(),c.val(v_clockwise_139)])?])?)?);
store(&v_actual_143,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeKeycodeReply")?,U,&[v_confirmed_142.get()])?);
if c.truth(B(!c.eq(v_actual_143.get(),v_keycode_140.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept 0x"),c.method(v_actual_143.get(),S("toString"),&[D(16.0)])?,S(" on the scroll wheel instead of 0x"),c.method(v_keycode_140.get(),S("toString"),&[D(16.0)])?,S(".")])])?);
}}
return Ok(v_actual_143.get());
}
Ok(U)
}
// callback @ 303
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_151=Cell::new(U);
store(&v_bytes_151,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_151.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_151.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getDpiStage"))?))}else{left}})
}
// KeychronNapeHidClient_getDpiStage @ 302
fn v_KeychronNapeHidClient_getDpiStage_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_149=Cell::new(U);
store(&v_response_149,c.wait(c.method(this,S("query"),&[c.func(v_callback_150,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getDpiStage"))?])])?)?);
return Ok(c.method(c.global("Math"),S("min"),&[{let left=c.get(v_response_149.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},D(c.num(c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"DPI_STAGE_COUNT")?)-c.num(D(1.0)))])?);
}
Ok(U)
}
// callback @ 307
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_156=Cell::new(U);
store(&v_bytes_156,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_156.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_156.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getDpiValue"))?))}else{left}})
}
// KeychronNapeHidClient_getDpiValue @ 306
fn v_KeychronNapeHidClient_getDpiValue_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_153=Cell::new(U);
store(&v_stage_153,arg(args,0));
{
let v_response_154=Cell::new(U);
store(&v_response_154,c.wait(c.method(this,S("query"),&[c.func(v_callback_155,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getDpiValue"))?,D((c.int(v_stage_153.get())&c.int(D(255.0)))as f64)])])?)?);
return Ok(D((c.int({let left=c.get(v_response_154.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_response_154.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// KeychronNapeHidClient_getAllDpiValues @ 310
fn v_KeychronNapeHidClient_getAllDpiValues_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_158=Cell::new(U);
store(&v_values_158,c.list(&[]));
{let v_index_160=Cell::new(U);store(&v_index_160,D(0.0));'v_loop_159: while c.truth(B(c.cmp(v_index_160.get(),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"DPI_STAGE_COUNT")?)<0.0)){c.step()?;'v_loop_159_next: {{

{let result=match (||->Result<Flow,V>{{

let _=c.method(v_values_158.get(),S("push"),&[c.obj(&[(S("index"),v_index_160.get()),
(S("value"),c.wait(c.method(this,S("getDpiValue"),&[v_index_160.get()])?)?)])])?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Break);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_159;},Flow::Continue=>{break 'v_loop_159_next;}}}
}}let _={let old=v_index_160.get();let new=c.add(old,D(1.0));store(&v_index_160,new);new};}}
return Ok(v_values_158.get());
}
Ok(U)
}
// callback @ 333
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_162=caps[0];


Ok(c.method(this,S("getDpiValue"),&[c.val(v_stage_162)])?)
}
// KeychronNapeHidClient_writeDpiStageValue @ 322
fn v_KeychronNapeHidClient_writeDpiStageValue_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_162=c.slot(U);
let v_dpi_163=Cell::new(U);
c.assign(v_stage_162,arg(args,0));
store(&v_dpi_163,arg(args,1));
{
let v_active_164=Cell::new(U);
let v_confirmed_165=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setDpiValue"))?,D((c.int(c.val(v_stage_162))&c.int(D(255.0)))as f64),D((c.int(v_dpi_163.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_dpi_163.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])])?)?;
store(&v_active_164,c.wait(c.method(this,S("getDpiStage"),&[])?)?);
if c.truth(B(c.eq(v_active_164.get(),c.val(v_stage_162)))){{

let _=c.wait(c.method(this,S("write"),&[c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setDpiStage"))?,D((c.int(c.val(v_stage_162))&c.int(D(255.0)))as f64)])])?)?;
}}
store(&v_confirmed_165,c.wait(c.method(this,S("getDpiValue"),&[c.val(v_stage_162)])?)?);
if c.truth(B(!c.eq(v_confirmed_165.get(),v_dpi_163.get()))){{

if c.truth(B(c.eq(v_active_164.get(),c.val(v_stage_162)))){{

let _=c.wait(c.method(this,S("write"),&[c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("setCustomDpi"))?,D((c.int(v_dpi_163.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_dpi_163.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])])?)?;
return Ok(c.wait(c.method(c.method(this,S("getCustomDpi"),&[])?,S("catch"),&[c.func(v_callback_166,true,Some(this),&[v_stage_162])])?)?);
}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),v_confirmed_165.get(),S(" DPI instead of "),v_dpi_163.get(),S(" DPI.")])])?);
}}
return Ok(v_confirmed_165.get());
}
Ok(U)
}
// callback @ 340
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_170=Cell::new(U);
store(&v_bytes_170,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_170.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_170.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getBattery"))?))}else{left}})
}
// KeychronNapeHidClient_getBattery @ 339
fn v_KeychronNapeHidClient_getBattery_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_168=Cell::new(U);
store(&v_response_168,c.wait(c.method(this,S("query"),&[c.func(v_callback_169,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getBattery"))?])])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeBattery")?,U,&[v_response_168.get()])?);
}
Ok(U)
}
// callback @ 344
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_174=Cell::new(U);
store(&v_bytes_174,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_174.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_174.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getOrientation"))?))}else{left}})
}
// KeychronNapeHidClient_getOrientationIndex @ 343
fn v_KeychronNapeHidClient_getOrientationIndex_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_172=Cell::new(U);
store(&v_response_172,c.wait(c.method(this,S("query"),&[c.func(v_callback_173,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getOrientation"))?])])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeOrientationIndex")?,U,&[v_response_172.get()])?);
}
Ok(U)
}
// callback @ 348
fn v_callback_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_179=Cell::new(U);
store(&v_bytes_179,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_179.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_179.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getLayerOrientation"))?))}else{left}})
}
// KeychronNapeHidClient_getLayerOrientationIndex @ 347
fn v_KeychronNapeHidClient_getLayerOrientationIndex_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_layer_176=Cell::new(U);
store(&v_layer_176,arg(args,0));
{
let v_response_177=Cell::new(U);
store(&v_response_177,c.wait(c.method(this,S("query"),&[c.func(v_callback_178,false,Some(this),&[]),c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronEncodeGetLayerOrientation")?,U,&[v_layer_176.get()])?])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeOrientationIndex")?,U,&[v_response_177.get()])?);
}
Ok(U)
}
// KeychronNapeHidClient_getOrientation @ 351
fn v_KeychronNapeHidClient_getOrientation_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_index_181=Cell::new(U);
store(&v_index_181,c.wait(c.method(this,S("getOrientationIndex"),&[])?)?);
if c.truth({let left=B(c.cmp(v_index_181.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_index_181.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_ORIENTATION_STEPS")?)>=0.0)}else{left}}){return Ok(Null);}
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronOrientationDegrees")?,U,&[v_index_181.get()])?);
}
Ok(U)
}
// callback @ 358
fn v_callback_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_185=Cell::new(U);
store(&v_bytes_185,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_185.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_185.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getCustomDpi"))?))}else{left}})
}
// KeychronNapeHidClient_getCustomDpi @ 357
fn v_KeychronNapeHidClient_getCustomDpi_182(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_183=Cell::new(U);
store(&v_response_183,c.wait(c.method(this,S("query"),&[c.func(v_callback_184,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_COMMAND")?,S("getCustomDpi"))?])])?)?);
return Ok(D((c.int({let left=c.get(v_response_183.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_response_183.get(),D(3.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
}
Ok(U)
}
// callback @ 362
fn v_callback_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_189=Cell::new(U);
store(&v_bytes_189,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_189.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_189.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_MISC_COMMAND")?,S("getPolling"))?))}else{left}})
}
// KeychronNapeHidClient_getPolling @ 361
fn v_KeychronNapeHidClient_getPolling_186(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_187=Cell::new(U);
store(&v_response_187,c.wait(c.method(this,S("query"),&[c.func(v_callback_188,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_MISC_COMMAND")?,S("getPolling"))?])])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodePolling")?,U,&[v_response_187.get()])?);
}
Ok(U)
}
// callback @ 366
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_193=Cell::new(U);
store(&v_bytes_193,arg(args,0));
Ok({let left=B(c.eq(c.get(v_bytes_193.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?));if c.truth(left){B(c.eq(c.get(v_bytes_193.get(),D(1.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_MISC_COMMAND")?,S("getSleep"))?))}else{left}})
}
// KeychronNapeHidClient_getSleepTimeout @ 365
fn v_KeychronNapeHidClient_getSleepTimeout_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_191=Cell::new(U);
store(&v_response_191,c.wait(c.method(this,S("query"),&[c.func(v_callback_192,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("miscGroup"))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_MISC_COMMAND")?,S("getSleep"))?])])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeSleepTimeout")?,U,&[v_response_191.get()])?);
}
Ok(U)
}
// callback @ 370
fn v_callback_196(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_197=Cell::new(U);
store(&v_bytes_197,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_197.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("firmwareVersion"))?)))
}
// KeychronNapeHidClient_getFirmwareVersion @ 369
fn v_KeychronNapeHidClient_getFirmwareVersion_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_195=Cell::new(U);
store(&v_response_195,c.wait(c.method(this,S("query"),&[c.func(v_callback_196,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("firmwareVersion"))?])])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeFirmware")?,U,&[v_response_195.get()])?);
}
Ok(U)
}
// KeychronNapeHidClient_readLayers @ 373
fn v_KeychronNapeHidClient_readLayers_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_count_199=Cell::new(U);
let v_current_200=Cell::new(U);
store(&v_count_199,c.wait(c.method(this,S("usableLayerCount"),&[])?)?);
if c.truth(B(c.cmp(v_count_199.get(),D(1.0))<0.0)){return Ok(Null);}
store(&v_current_200,c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[c.wait(c.method(this,S("getCurrentLayer"),&[])?)?,D(1.0)])?,v_count_199.get()])?);
return Ok(c.obj(&[(S("count"),v_count_199.get()),
(S("current"),v_current_200.get())]));
}
Ok(U)
}
// KeychronNapeHidClient_usableLayerCount @ 380
fn v_KeychronNapeHidClient_usableLayerCount_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reported_202=Cell::new(U);
store(&v_reported_202,c.wait(c.method(this,S("getLayerCount"),&[])?)?);
if c.truth(B(c.cmp(v_reported_202.get(),D(1.0))<0.0)){return Ok(D(0.0));}
return Ok(c.method(c.global("Math"),S("min"),&[v_reported_202.get(),c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_NAPE_LAYER_COUNT")?])?);
}
Ok(U)
}
// callback @ 387
fn v_callback_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_206=Cell::new(U);
store(&v_bytes_206,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_206.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getLayerCount"))?)))
}
// KeychronNapeHidClient_getLayerCount @ 386
fn v_KeychronNapeHidClient_getLayerCount_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_204=Cell::new(U);
store(&v_response_204,c.wait(c.method(this,S("query"),&[c.func(v_callback_205,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_VIA_COMMAND")?,S("getLayerCount"))?])])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeLayerCount")?,U,&[v_response_204.get()])?);
}
Ok(U)
}
// callback @ 391
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_210=Cell::new(U);
store(&v_bytes_210,arg(args,0));
Ok(B(c.eq(c.get(v_bytes_210.get(),D(0.0))?,c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("getCurrentLayer"))?)))
}
// KeychronNapeHidClient_getCurrentLayer @ 390
fn v_KeychronNapeHidClient_getCurrentLayer_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_response_208=Cell::new(U);
store(&v_response_208,c.wait(c.method(this,S("query"),&[c.func(v_callback_209,false,Some(this),&[]),c.list(&[c.get(c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_COMMAND")?,S("getCurrentLayer"))?])])?)?);
return Ok(c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronDecodeCurrentLayer")?,U,&[v_response_208.get()])?);
}
Ok(U)
}
// callback @ 397
fn v_callback_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_215=Cell::new(U);
store(&v_resolve_215,arg(args,0));
Ok(c.method(c.global("window"),S("setTimeout"),&[v_resolve_215.get(),D(40.0)])?)
}
// KeychronNapeHidClient_write @ 394
fn v_KeychronNapeHidClient_write_211(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_212=Cell::new(U);
store(&v_command_212,arg(args,0));
{
let v_packet_213=Cell::new(U);
store(&v_packet_213,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronPacket")?,U,&[v_command_212.get()])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_REPORT_ID")?,v_packet_213.get()])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_214,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 407
fn v_callback_226(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_command_218=caps[0];
let v_reject_225=caps[1];


{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.call(c.val(v_reject_225),U,&[c.new_(c.global("Error"),&[c.concat(&[S("The Keychron device did not answer command 0x"),'v_opt_227: {{let recv=c.get(c.val(v_command_218),D(0.0))?;if recv.nil(){break 'v_opt_227 U;}c.method(recv,S("toString"),&[D(16.0)])?}},S(".")])])?])?;
}
Ok(U)
}
// callback @ 413
fn v_callback_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_220=caps[0];
let v_resolve_224=caps[1];
let v_bytes_229=Cell::new(U);
store(&v_bytes_229,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_220)])?;
let _=c.call(c.val(v_resolve_224),U,&[v_bytes_229.get()])?;
}
Ok(U)
}
// callback @ 417
fn v_callback_230(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_220=caps[0];
let v_reject_225=caps[1];
let v_reason_231=Cell::new(U);
store(&v_reason_231,arg(args,0));
{

let _=c.method(c.global("window"),S("clearTimeout"),&[c.val(v_timeout_220)])?;
let _=c.call(c.val(v_reject_225),U,&[v_reason_231.get()])?;
}
Ok(U)
}
// callback @ 405
fn v_callback_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rejectResponse_221=caps[0];
let v_command_218=caps[1];
let v_timeout_220=caps[2];
let v_match_217=caps[3];
let v_resolve_224=c.slot(U);
let v_reject_225=c.slot(U);
c.assign(v_resolve_224,arg(args,0));
c.assign(v_reject_225,arg(args,1));
{

let _={c.assign(v_rejectResponse_221,c.val(v_reject_225))};
let _={c.assign(v_timeout_220,c.method(c.global("window"),S("setTimeout"),&[c.func(v_callback_226,false,Some(this),&[v_command_218,v_reject_225]),c.load("m_drivers_keychron_nape_hid",super::m_drivers_keychron_nape_hid::init,"QUERY_TIMEOUT_MS")?])?)};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,c.obj(&[(S("match"),c.val(v_match_217)),
(S("resolve"),c.func(v_callback_228,false,Some(this),&[v_timeout_220,v_resolve_224])),
(S("reject"),c.func(v_callback_230,false,Some(this),&[v_timeout_220,v_reject_225]))]))?};
}
Ok(U)
}
// callback @ 423
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// KeychronNapeHidClient_query @ 399
fn v_KeychronNapeHidClient_query_216(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_match_217=c.slot(U);
let v_command_218=c.slot(U);
c.assign(v_match_217,arg(args,0));
c.assign(v_command_218,arg(args,1));
{
let v_packet_219=Cell::new(U);
let v_timeout_220=c.slot(U);
let v_rejectResponse_221=c.slot(U);
let v_response_222=Cell::new(U);
if c.truth(c.get(this,S("responseWaiter"))?){return Err(c.new_(c.global("Error"),&[S("Another Keychron request is already in progress.")])?);}
store(&v_packet_219,c.call(c.load("m_keychron_index",super::m_keychron_index::init,"keychronPacket")?,U,&[c.val(v_command_218)])?);
c.assign(v_timeout_220,D(0.0));
c.assign(v_rejectResponse_221,Null);
store(&v_response_222,c.new_(c.global("Promise"),&[c.func(v_callback_223,false,Some(this),&[v_rejectResponse_221,v_command_218,v_timeout_220,v_match_217])])?);
let _={let _=c.method(v_response_222.get(),S("catch"),&[c.func(v_callback_232,false,Some(this),&[])])?;U};
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_keychron_index",super::m_keychron_index::init,"KEYCHRON_REPORT_ID")?,v_packet_219.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_233=Cell::new(U);store(&v_error_233,caught);{
let v_detail_234=Cell::new(U);
store(&v_detail_234,{if c.truth(B(c.is_a(v_error_233.get(),c.global("Error")))){c.get(v_error_233.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_233.get()])?}});
let _='v_opt_235: {c.call({let optional=c.val(v_rejectResponse_221);if optional.nil(){break 'v_opt_235 U;}optional},U,&[c.new_(c.global("Error"),&[c.concat(&[S("Chrome could not write Keychron HID report. "),v_detail_234.get(),S("")])])?])?};
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Ok(c.wait(v_response_222.get())?);
}
Ok(U)
}
// callback @ 10
fn v_callback_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_238=Cell::new(U);
store(&v_event_238,arg(args,0));
{
let v_bytes_239=Cell::new(U);
let v_waiter_240=Cell::new(U);
store(&v_bytes_239,c.new_(c.global("Uint8Array"),&[c.method(c.get(c.get(v_event_238.get(),S("data"))?,S("buffer"))?,S("slice"),&[c.get(c.get(v_event_238.get(),S("data"))?,S("byteOffset"))?,c.add(c.get(c.get(v_event_238.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_238.get(),S("data"))?,S("byteLength"))?)])?])?);
if c.truth(B(!c.truth('v_opt_241: {{let recv=c.get(this,S("responseWaiter"))?;if recv.nil(){break 'v_opt_241 U;}c.method(recv,S("match"),&[v_bytes_239.get()])?}}))){return Ok(U);}
store(&v_waiter_240,c.get(this,S("responseWaiter"))?);
let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _=c.method(v_waiter_240.get(),S("resolve"),&[v_bytes_239.get()])?;
}
Ok(U)
}
// KeychronNapeHidClient_fields @ 0
fn v_KeychronNapeHidClient_fields_236(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("responseWaiter");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("napeVerified");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("onInputReport");c.set(obj,key,c.func(v_callback_237,false,Some(this),&[]))?};
let _={let obj=this;let key=S("openedListener");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
}
Ok(U)
}
