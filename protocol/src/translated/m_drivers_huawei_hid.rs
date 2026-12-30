// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/huawei/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_huawei_hid","modeFromWire",c.func(v_modeFromWire_1,false,None,&[]));
c.define("m_drivers_huawei_hid","effectFromMode",c.func(v_effectFromMode_4,false,None,&[]));
c.define("m_drivers_huawei_hid","lightingFlags",c.func(v_lightingFlags_7,false,None,&[]));
c.define("m_drivers_huawei_hid","copyDataView",c.func(v_copyDataView_10,false,None,&[]));
c.define("m_drivers_huawei_hid","findCollection",c.func(v_findCollection_12,false,None,&[]));
c.define("m_drivers_huawei_hid","outputDataSize",c.func(v_outputDataSize_19,false,None,&[]));
c.define("m_drivers_huawei_hid","RESPONSE_TIMEOUT_MS",D(1500.0));
c.define("m_drivers_huawei_hid","MOUSE_ZONE",S("Mouse"));
c.define("m_drivers_huawei_hid","OUTLINE_ZONE",S("Outline"));
c.define("m_drivers_huawei_hid","LIGHTING_MODES",c.list(&[S("Off"),S("Static"),S("Breathing dual"),S("Spectrum"),S("Wave"),S("Single color flow"),S("Cycling"),S("Reactive")]));
c.define("m_drivers_huawei_hid","COLOR_MODES",c.list(&[S("Static"),S("Breathing dual"),S("Wave"),S("Single color flow"),S("Reactive")]));
c.define("m_drivers_huawei_hid","DUAL_COLOR_MODES",c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"COLOR_MODES")?);
c.define("m_drivers_huawei_hid","SPEED_MODES",c.list(&[S("Breathing dual"),S("Spectrum"),S("Wave"),S("Single color flow"),S("Cycling"),S("Reactive")]));
c.define("m_drivers_huawei_hid","SPEEDS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_SPEED_MAX")?,D(1.0)))]),c.func(v_callback_33,false,Some(this),&[])])?);
c.define("m_drivers_huawei_hid","BRIGHTNESS_LEVELS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(10.0))]),c.func(v_callback_36,false,Some(this),&[])])?);
c.define("m_drivers_huawei_hid","DEFAULT_BRIGHTNESS",c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BRIGHTNESS_MAX")?);
c.define("m_drivers_huawei_hid","DEFAULT_SPEED",D(3.0));
c.define("m_drivers_huawei_hid","HuaweiHidClient",{let class=c.class("HuaweiHidClient",U,c.func(v_HuaweiHidClient_fields_215,false,None,&[]),c.func(v_HuaweiHidClient_constructor_39,false,None,&[]),&[(true,false,"productIdOf",c.func(v_HuaweiHidClient_productIdOf_41,false,None,&[])),
(true,false,"isSupported",c.func(v_HuaweiHidClient_isSupported_44,false,None,&[])),
(false,true,"productId",c.func(v_HuaweiHidClient_productId_50,false,None,&[])),
(false,true,"definition",c.func(v_HuaweiHidClient_definition_51,false,None,&[])),
(false,true,"reportId",c.func(v_HuaweiHidClient_reportId_52,false,None,&[])),
(false,true,"label",c.func(v_HuaweiHidClient_label_53,false,None,&[])),
(false,true,"bluetooth",c.func(v_HuaweiHidClient_bluetooth_54,false,None,&[])),
(false,false,"open",c.func(v_HuaweiHidClient_open_55,true,None,&[])),
(false,false,"close",c.func(v_HuaweiHidClient_close_56,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_HuaweiHidClient_getDpiOptions_57,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_HuaweiHidClient_getSupportedPollingRates_61,false,None,&[])),
(false,false,"run",c.func(v_HuaweiHidClient_run_66,false,None,&[])),
(false,false,"serialized",c.func(v_HuaweiHidClient_serialized_70,false,None,&[])),
(false,false,"exchange",c.func(v_HuaweiHidClient_exchange_74,false,None,&[])),
(false,false,"write",c.func(v_HuaweiHidClient_write_94,true,None,&[])),
(false,false,"store",c.func(v_HuaweiHidClient_store_96,true,None,&[])),
(false,false,"readDeviceInfo",c.func(v_HuaweiHidClient_readDeviceInfo_98,true,None,&[])),
(false,false,"readBattery",c.func(v_HuaweiHidClient_readBattery_99,true,None,&[])),
(false,false,"readRawLighting",c.func(v_HuaweiHidClient_readRawLighting_100,true,None,&[])),
(false,false,"readButtonAssignments",c.func(v_HuaweiHidClient_readButtonAssignments_102,true,None,&[])),
(false,false,"lightingZones",c.func(v_HuaweiHidClient_lightingZones_106,false,None,&[])),
(false,false,"readLighting",c.func(v_HuaweiHidClient_readLighting_118,true,None,&[])),
(false,false,"setLighting",c.func(v_HuaweiHidClient_setLighting_119,false,None,&[])),
(false,false,"writeLighting",c.func(v_HuaweiHidClient_writeLighting_122,true,None,&[])),
(false,false,"readStatus",c.func(v_HuaweiHidClient_readStatus_140,true,None,&[])),
(false,false,"setDpi",c.func(v_HuaweiHidClient_setDpi_165,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_HuaweiHidClient_setDpiStageValue_170,false,None,&[])),
(false,false,"writeDpiStage",c.func(v_HuaweiHidClient_writeDpiStage_174,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_HuaweiHidClient_setActiveDpiStage_181,false,None,&[])),
(false,false,"setPollingRate",c.func(v_HuaweiHidClient_setPollingRate_185,false,None,&[])),
(false,false,"verifyButtons",c.func(v_HuaweiHidClient_verifyButtons_189,true,None,&[])),
(false,false,"verifyFactoryState",c.func(v_HuaweiHidClient_verifyFactoryState_198,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_HuaweiHidClient_setButtonMapping_204,false,None,&[])),
(false,false,"resetButtonMappings",c.func(v_HuaweiHidClient_resetButtonMappings_208,false,None,&[])),
(false,false,"resetButtonMap",c.func(v_HuaweiHidClient_resetButtonMap_212,false,None,&[])),
(false,false,"resetProfile",c.func(v_HuaweiHidClient_resetProfile_213,false,None,&[]))]);class});
Ok(U)
}
// modeFromWire @ 15
fn v_modeFromWire_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_2=Cell::new(U);
store(&v_lighting_2,arg(args,0));
{

'v_switch_3:{let disc=c.get(v_lighting_2.get(),S("effect"))?;let start=if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?){0}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("STATIC"))?){1}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("BREATHING"))?){2}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("COLORFUL"))?){3}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("WAVE"))?){4}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("COLORFUL_LOOP"))?){5}else if c.eq(disc,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("TRIGGER"))?){6}else {7};if start<=0 {return Ok(S("Off"));}
if start<=1 {return Ok(S("Static"));}
if start<=2 {return Ok(S("Breathing dual"));}
if start<=3 {return Ok(S("Spectrum"));}
if start<=4 {return Ok({if c.truth(c.get(v_lighting_2.get(),S("singleColor"))?){S("Single color flow")}else{S("Wave")}});}
if start<=5 {return Ok(S("Cycling"));}
if start<=6 {return Ok(S("Reactive"));}
if start<=7 {return Ok(Null);}}
}
Ok(U)
}
// effectFromMode @ 27
fn v_effectFromMode_4(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mode_5=Cell::new(U);
store(&v_mode_5,arg(args,0));
{

'v_switch_6:{let disc=v_mode_5.get();let start=if c.eq(disc,S("Off")){0}else if c.eq(disc,S("Static")){1}else if c.eq(disc,S("Breathing dual")){2}else if c.eq(disc,S("Spectrum")){3}else if c.eq(disc,S("Wave")){4}else if c.eq(disc,S("Single color flow")){5}else if c.eq(disc,S("Cycling")){6}else if c.eq(disc,S("Reactive")){7}else {8};if start<=0 {return Ok(c.obj(&[(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?),
(S("singleColor"),B(false))]));}
if start<=1 {return Ok(c.obj(&[(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("STATIC"))?),
(S("singleColor"),B(false))]));}
if start<=2 {return Ok(c.obj(&[(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("BREATHING"))?),
(S("singleColor"),B(false))]));}
if start<=3 {return Ok(c.obj(&[(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("COLORFUL"))?),
(S("singleColor"),B(false))]));}
if start<=4 {return Ok(c.obj(&[(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("WAVE"))?),
(S("singleColor"),B(false))]));}
if start<=5 {return Ok(c.obj(&[(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("WAVE"))?),
(S("singleColor"),B(true))]));}
if start<=6 {return Ok(c.obj(&[(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("COLORFUL_LOOP"))?),
(S("singleColor"),B(false))]));}
if start<=7 {return Ok(c.obj(&[(S("effect"),c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("TRIGGER"))?),
(S("singleColor"),B(false))]));}
if start<=8 {return Err(c.new_(c.global("Error"),&[c.concat(&[S("The HUAWEI Wireless Mouse GT has no "),v_mode_5.get(),S(" effect.")])])?);}}
}
Ok(U)
}
// lightingFlags @ 41
fn v_lightingFlags_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_current_8=Cell::new(U);
let v_outline_9=Cell::new(U);
store(&v_current_8,arg(args,0));
store(&v_outline_9,arg(args,1));
{

return Ok(D((c.int(D((c.int(D((c.int(v_current_8.get())&c.int(D((!c.int(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_OUTLINE_BITS")?))as f64)))as f64))|c.int(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_LIGHTING_ENABLED_BITS")?))as f64))|c.int({if c.truth(v_outline_9.get()){c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_OUTLINE_BITS")?}else{D(0.0)}}))as f64));
}
Ok(U)
}
// copyDataView @ 44
fn v_copyDataView_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_view_11=Cell::new(U);
store(&v_view_11,arg(args,0));
{

return Ok(c.new_(c.global("Uint8Array"),&[c.method(c.get(v_view_11.get(),S("buffer"))?,S("slice"),&[c.get(v_view_11.get(),S("byteOffset"))?,c.add(c.get(v_view_11.get(),S("byteOffset"))?,c.get(v_view_11.get(),S("byteLength"))?)])?])?);
}
Ok(U)
}
// findCollection @ 47
fn v_findCollection_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_13=Cell::new(U);
let v_usagePage_14=Cell::new(U);
let v_usage_15=Cell::new(U);
store(&v_collections_13,arg(args,0));
store(&v_usagePage_14,arg(args,1));
store(&v_usage_15,arg(args,2));
{

{'v_loop_16: for elem in c.items(v_collections_13.get())?{c.step()?;let v_collection_17=Cell::new(U);store(&v_collection_17,elem);'v_loop_16_next: {{
let v_child_18=Cell::new(U);
if c.truth({let left=B(c.eq(c.get(v_collection_17.get(),S("usagePage"))?,v_usagePage_14.get()));if c.truth(left){B(c.eq(c.get(v_collection_17.get(),S("usage"))?,v_usage_15.get()))}else{left}}){return Ok(v_collection_17.get());}
store(&v_child_18,c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"findCollection")?,U,&[{let left=c.get(v_collection_17.get(),S("children"))?;if left.nil(){c.list(&[])}else{left}},v_usagePage_14.get(),v_usage_15.get()])?);
if c.truth(v_child_18.get()){return Ok(v_child_18.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 59
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_21=caps[0];
let v_candidate_27=Cell::new(U);
store(&v_candidate_27,arg(args,0));
Ok(B(c.eq(c.get(v_candidate_27.get(),S("reportId"))?,c.val(v_reportId_21))))
}
// callback @ 60
fn v_callback_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_30=Cell::new(U);
let v_item_31=Cell::new(U);
store(&v_sum_30,arg(args,0));
store(&v_item_31,arg(args,1));
Ok(c.add(v_sum_30.get(),D(c.num({let left=c.get(v_item_31.get(),S("reportSize"))?;if left.nil(){D(0.0)}else{left}})*c.num({let left=c.get(v_item_31.get(),S("reportCount"))?;if left.nil(){D(0.0)}else{left}}))))
}
// outputDataSize @ 58
fn v_outputDataSize_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_20=Cell::new(U);
let v_reportId_21=c.slot(U);
store(&v_collection_20,arg(args,0));
c.assign(v_reportId_21,arg(args,1));
{
let v_report_22=Cell::new(U);
let v_bits_23=Cell::new(U);
let v_bytes_24=Cell::new(U);
store(&v_report_22,{let left='v_opt_25: {{let recv=c.get({let optional=v_collection_20.get();if optional.nil(){break 'v_opt_25 U;}optional},S("outputReports"))?;if recv.nil(){break 'v_opt_25 U;}c.method(recv,S("find"),&[c.func(v_callback_26,false,Some(this),&[v_reportId_21])])?}};if left.nil(){'v_opt_28: {c.get({let optional=c.get({let optional=v_collection_20.get();if optional.nil(){break 'v_opt_28 U;}optional},S("outputReports"))?;if optional.nil(){break 'v_opt_28 U;}optional},D(0.0))?}}else{left}});
store(&v_bits_23,c.method({let left='v_opt_32: {c.get({let optional=v_report_22.get();if optional.nil(){break 'v_opt_32 U;}optional},S("items"))?};if left.nil(){c.list(&[])}else{left}},S("reduce"),&[c.func(v_callback_29,false,Some(this),&[]),D(0.0)])?);
store(&v_bytes_24,c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_23.get())/c.num(D(8.0)))])?);
return Ok({if c.truth(B(c.cmp(v_bytes_24.get(),D(0.0))>0.0)){v_bytes_24.get()}else{c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_REPORT_DATA_SIZE")?}});
}
Ok(U)
}
// callback @ 11
fn v_callback_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___34=Cell::new(U);
let v_index_35=Cell::new(U);
store(&v___34,arg(args,0));
store(&v_index_35,arg(args,1));
Ok(c.add(v_index_35.get(),D(1.0)))
}
// callback @ 12
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___37=Cell::new(U);
let v_index_38=Cell::new(U);
store(&v___37,arg(args,0));
store(&v_index_38,arg(args,1));
Ok(D(c.num(c.add(v_index_38.get(),D(1.0)))*c.num(D(10.0))))
}
// HuaweiHidClient_constructor @ 71
fn v_HuaweiHidClient_constructor_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_40=Cell::new(U);
store(&v_device_40,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_40.get())?};
}
Ok(U)
}
// HuaweiHidClient_productIdOf @ 75
fn v_HuaweiHidClient_productIdOf_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_42=Cell::new(U);
store(&v_device_42,arg(args,0));
{

if c.truth({let left=B(c.eq(c.get(v_device_42.get(),S("vendorId"))?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_PRODUCT_IDS")?,S("has"),&[c.get(v_device_42.get(),S("productId"))?])?}else{left}}){return Ok(c.get(v_device_42.get(),S("productId"))?);}
if c.truth({let left={let left=B(c.eq(c.get(v_device_42.get(),S("vendorId"))?,D(0.0)));if c.truth(left){B(c.eq(c.get(v_device_42.get(),S("productId"))?,D(0.0)))}else{left}};if c.truth(left){B(c.eq('v_opt_43: {{let recv=c.get(v_device_42.get(),S("productName"))?;if recv.nil(){break 'v_opt_43 U;}c.method(recv,S("trim"),&[])?}},c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BLUETOOTH_NAME")?))}else{left}}){{

return Ok(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BLUETOOTH_PRODUCT_ID")?);
}}
return Ok(Null);
}
Ok(U)
}
// HuaweiHidClient_isSupported @ 83
fn v_HuaweiHidClient_isSupported_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_45=Cell::new(U);
store(&v_device_45,arg(args,0));
{
let v_productId_46=Cell::new(U);
let v_definition_47=Cell::new(U);
let v_collection_48=Cell::new(U);
store(&v_productId_46,c.method(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"HuaweiHidClient")?,S("productIdOf"),&[v_device_45.get()])?);
if c.truth(B(c.eq(v_productId_46.get(),Null))){return Ok(B(false));}
store(&v_definition_47,c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEVICES")?,S("get"),&[v_productId_46.get()])?);
store(&v_collection_48,c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"findCollection")?,U,&[{let left=c.get(v_device_45.get(),S("collections"))?;if left.nil(){c.list(&[])}else{left}},c.get(v_definition_47.get(),S("usagePage"))?,c.get(v_definition_47.get(),S("usage"))?])?);
return Ok({let left=B(!c.eq(v_collection_48.get(),Null));if c.truth(left){B(c.cmp({let left='v_opt_49: {c.get({let optional=c.get(v_collection_48.get(),S("outputReports"))?;if optional.nil(){break 'v_opt_49 U;}optional},S("length"))?};if left.nil(){D(0.0)}else{left}},D(0.0))>0.0)}else{left}});
}
Ok(U)
}
// HuaweiHidClient_productId @ 91
fn v_HuaweiHidClient_productId_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"HuaweiHidClient")?,S("productIdOf"),&[c.get(this,S("device"))?])?;if left.nil(){c.get(c.get(this,S("device"))?,S("productId"))?}else{left}});
}
Ok(U)
}
// HuaweiHidClient_definition @ 94
fn v_HuaweiHidClient_definition_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEVICES")?,S("get"),&[c.get(this,S("productId"))?])?);
}
Ok(U)
}
// HuaweiHidClient_reportId @ 97
fn v_HuaweiHidClient_reportId_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.get(c.get(this,S("definition"))?,S("reportId"))?);
}
Ok(U)
}
// HuaweiHidClient_label @ 100
fn v_HuaweiHidClient_label_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.concat(&[S("HUAWEI "),c.get(c.get(this,S("definition"))?,S("name"))?,S("")]));
}
Ok(U)
}
// HuaweiHidClient_bluetooth @ 103
fn v_HuaweiHidClient_bluetooth_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("definition"))?,S("link"))?,S("bluetooth"))));
}
Ok(U)
}
// HuaweiHidClient_open @ 106
fn v_HuaweiHidClient_open_55(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// HuaweiHidClient_close @ 110
fn v_HuaweiHidClient_close_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// HuaweiHidClient_getDpiOptions @ 114
fn v_HuaweiHidClient_getDpiOptions_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_values_58=Cell::new(U);
store(&v_values_58,c.list(&[]));
{let v_dpi_60=Cell::new(U);store(&v_dpi_60,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_MIN")?);'v_loop_59: while c.truth(B(c.cmp(v_dpi_60.get(),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_59_next: {let _=c.method(v_values_58.get(),S("push"),&[v_dpi_60.get()])?;}let _={let old=v_dpi_60.get();let new=c.add(old,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STEP")?);store(&v_dpi_60,new);new};}}
return Ok(v_values_58.get());
}
Ok(U)
}
// callback @ 121
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_63=Cell::new(U);
let v_b_64=Cell::new(U);
store(&v_a_63,arg(args,0));
store(&v_b_64,arg(args,1));
Ok(D(c.num(v_a_63.get())-c.num(v_b_64.get())))
}
// HuaweiHidClient_getSupportedPollingRates @ 120
fn v_HuaweiHidClient_getSupportedPollingRates_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("bluetooth"))?){c.list(&[])}else{c.method(c.list(&{let mut v_v_65=Vec::new();v_v_65.extend(c.items(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_POLLING_RATES")?)?);v_v_65}),S("sort"),&[c.func(v_callback_62,false,Some(this),&[])])?}});
}
Ok(U)
}
// callback @ 125
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// HuaweiHidClient_run @ 123
fn v_HuaweiHidClient_run_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_67=Cell::new(U);
store(&v_task_67,arg(args,0));
{
let v_started_68=Cell::new(U);
store(&v_started_68,c.method(c.get(this,S("queue"))?,S("then"),&[v_task_67.get(),v_task_67.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_started_68.get(),S("catch"),&[c.func(v_callback_69,false,Some(this),&[])])?)?};
return Ok(v_started_68.get());
}
Ok(U)
}
// callback @ 130
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// HuaweiHidClient_serialized @ 128
fn v_HuaweiHidClient_serialized_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_71=Cell::new(U);
store(&v_task_71,arg(args,0));
{
let v_started_72=Cell::new(U);
store(&v_started_72,c.method(c.get(this,S("operations"))?,S("then"),&[v_task_71.get(),v_task_71.get()])?);
let _={let obj=this;let key=S("operations");c.set(obj,key,c.method(v_started_72.get(),S("catch"),&[c.func(v_callback_73,false,Some(this),&[])])?)?};
return Ok(v_started_72.get());
}
Ok(U)
}
// callback @ 141
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_85=caps[0];
let v_listener_84=caps[1];


{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_85)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_84)])?;
}
Ok(U)
}
// callback @ 145
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_75=caps[0];
let v_cleanup_83=caps[1];
let v_resolve_81=caps[2];
let v_event_88=Cell::new(U);
store(&v_event_88,arg(args,0));
{
let v_data_89=Cell::new(U);
let v_reply_90=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_88.get(),S("reportId"))?,c.get(this,S("reportId"))?))){return Ok(U);}
store(&v_data_89,c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"copyDataView")?,U,&[c.get(v_event_88.get(),S("data"))?])?);
store(&v_reply_90,c.new_(c.global("Uint8Array"),&[c.add(c.get(v_data_89.get(),S("length"))?,D(1.0))])?);
let _={let obj=v_reply_90.get();let key=D(0.0);c.set(obj,key,c.get(v_event_88.get(),S("reportId"))?)?};
let _=c.method(v_reply_90.get(),S("set"),&[v_data_89.get(),D(1.0)])?;
if c.truth(B(!c.truth(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiIsReplyTo")?,U,&[c.val(v_request_75),v_reply_90.get()])?))){return Ok(U);}
let _=c.call(c.val(v_cleanup_83),U,&[])?;
let _=c.call(c.val(v_resolve_81),U,&[v_reply_90.get()])?;
}
Ok(U)
}
// callback @ 157
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_84=caps[0];
let v_request_75=caps[1];
let v_reject_82=caps[2];


{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_84)])?;
let _=c.call(c.val(v_reject_82),U,&[c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" did not answer command 0x"),c.method(c.method(c.get(c.val(v_request_75),D(2.0))?,S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(".")])])?])?;
}
Ok(U)
}
// callback @ 162
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_cleanup_83=caps[0];
let v_reject_82=caps[1];
let v_error_93=Cell::new(U);
store(&v_error_93,arg(args,0));
{

let _=c.call(c.val(v_cleanup_83),U,&[])?;
let _=c.call(c.val(v_reject_82),U,&[v_error_93.get()])?;
}
Ok(U)
}
// callback @ 140
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_75=caps[0];
let v_payload_79=caps[1];
let v_resolve_81=c.slot(U);
let v_reject_82=c.slot(U);
c.assign(v_resolve_81,arg(args,0));
c.assign(v_reject_82,arg(args,1));
{
let v_cleanup_83=c.slot(U);
let v_listener_84=c.slot(U);
let v_timer_85=c.slot(U);
c.assign(v_cleanup_83,c.func(v_callback_86,false,Some(this),&[v_timer_85,v_listener_84]));
c.assign(v_listener_84,c.func(v_callback_87,false,Some(this),&[v_request_75,v_cleanup_83,v_resolve_81]));
c.assign(v_timer_85,c.call(c.global("setTimeout"),U,&[c.func(v_callback_91,false,Some(this),&[v_listener_84,v_request_75,v_reject_82]),c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"RESPONSE_TIMEOUT_MS")?])?);
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_84)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.get(this,S("reportId"))?,c.val(v_payload_79)])?,S("catch"),&[c.func(v_callback_92,false,Some(this),&[v_cleanup_83,v_reject_82])])?;
}
Ok(U)
}
// callback @ 134
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_75=caps[0];


{
let v_collection_77=Cell::new(U);
let v_size_78=Cell::new(U);
let v_payload_79=c.slot(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_collection_77,c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"findCollection")?,U,&[{let left=c.get(c.get(this,S("device"))?,S("collections"))?;if left.nil(){c.list(&[])}else{left}},c.get(c.get(this,S("definition"))?,S("usagePage"))?,c.get(c.get(this,S("definition"))?,S("usage"))?])?);
store(&v_size_78,c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"outputDataSize")?,U,&[v_collection_77.get(),c.get(this,S("reportId"))?])?);
c.assign(v_payload_79,c.new_(c.global("Uint8Array"),&[v_size_78.get()])?);
let _=c.method(c.val(v_payload_79),S("set"),&[c.method(c.val(v_request_75),S("subarray"),&[D(1.0),c.add(D(1.0),v_size_78.get())])?])?;
return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_80,false,Some(this),&[v_request_75,v_payload_79])])?);
}
Ok(U)
}
// HuaweiHidClient_exchange @ 133
fn v_HuaweiHidClient_exchange_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_75=c.slot(U);
c.assign(v_request_75,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_76,true,Some(this),&[v_request_75])])?);
}
Ok(U)
}
// HuaweiHidClient_write @ 169
fn v_HuaweiHidClient_write_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_95=Cell::new(U);
store(&v_request_95,arg(args,0));
{

let _=c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiCheckWrite")?,U,&[c.wait(c.method(this,S("exchange"),&[v_request_95.get()])?)?])?;
}
Ok(U)
}
// HuaweiHidClient_store @ 172
fn v_HuaweiHidClient_store_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_groups_97=Cell::new(U);
store(&v_groups_97,arg(args,0));
{

let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiStoreRequest")?,U,&[c.get(this,S("reportId"))?,c.get(this,S("productId"))?,v_groups_97.get()])?])?)?;
}
Ok(U)
}
// HuaweiHidClient_readDeviceInfo @ 175
fn v_HuaweiHidClient_readDeviceInfo_98(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiDecodeDeviceInfo")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiDeviceInfoRequest")?,U,&[c.get(this,S("reportId"))?])?])?)?,c.get(c.get(this,S("definition"))?,S("connectionType"))?])?);
}
Ok(U)
}
// HuaweiHidClient_readBattery @ 178
fn v_HuaweiHidClient_readBattery_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiDecodeBattery")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiBatteryRequest")?,U,&[c.get(this,S("reportId"))?])?])?)?])?);
}
Ok(U)
}
// HuaweiHidClient_readRawLighting @ 181
fn v_HuaweiHidClient_readRawLighting_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_lighting_101=Cell::new(U);
store(&v_lighting_101,c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiDecodeLighting")?,U,&[c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiLightingRequest")?,U,&[c.get(this,S("reportId"))?])?])?)?])?);
if c.truth(B(!c.eq(c.get(v_lighting_101.get(),S("effect"))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?))){let _={let obj=this;let key=S("lastLighting");c.set(obj,key,v_lighting_101.get())?};}
return Ok(v_lighting_101.get());
}
Ok(U)
}
// callback @ 189
fn v_callback_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// HuaweiHidClient_readButtonAssignments @ 187
fn v_HuaweiHidClient_readButtonAssignments_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_buttons_103=Cell::new(U);
let v_parameters_104=Cell::new(U);
store(&v_buttons_103,c.wait(c.method(this,S("exchange"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiButtonsRequest")?,U,&[c.get(this,S("reportId"))?])?])?)?);
store(&v_parameters_104,c.wait(c.method(c.method(this,S("exchange"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiButtonParametersRequest")?,U,&[c.get(this,S("reportId"))?])?])?,S("catch"),&[c.func(v_callback_105,false,Some(this),&[])])?)?);
return Ok(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiDecodeButtons")?,U,&[v_buttons_103.get(),v_parameters_104.get()])?);
}
Ok(U)
}
// callback @ 196
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_113=Cell::new(U);
let v_b_114=Cell::new(U);
store(&v_a_113,arg(args,0));
store(&v_b_114,arg(args,1));
Ok(D(c.num(v_a_113.get())-c.num(v_b_114.get())))
}
// callback @ 213
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_candidate_117=Cell::new(U);
store(&v_candidate_117,arg(args,0));
Ok(B(!c.eq(v_candidate_117.get(),S("Off"))))
}
// HuaweiHidClient_lightingZones @ 192
fn v_HuaweiHidClient_lightingZones_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_raw_107=Cell::new(U);
store(&v_raw_107,arg(args,0));
{
let v_mode_108=Cell::new(U);
let v_brightness_109=Cell::new(U);
let v_brightnessLevels_110=Cell::new(U);
let v_outline_111=Cell::new(U);
store(&v_mode_108,c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"modeFromWire")?,U,&[v_raw_107.get()])?);
store(&v_brightness_109,{if c.truth(B(c.eq(c.get(v_raw_107.get(),S("effect"))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?))){Null}else{c.get(v_raw_107.get(),S("brightness"))?}});
store(&v_brightnessLevels_110,{if c.truth({let left=B(!c.eq(v_brightness_109.get(),Null));if c.truth(left){B(!c.truth(c.method(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"BRIGHTNESS_LEVELS")?,S("includes"),&[v_brightness_109.get()])?))}else{left}}){c.method(c.list(&{let mut v_v_115=Vec::new();v_v_115.extend(c.items(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"BRIGHTNESS_LEVELS")?)?);v_v_115.push(v_brightness_109.get());v_v_115}),S("sort"),&[c.func(v_callback_112,false,Some(this),&[])])?}else{c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"BRIGHTNESS_LEVELS")?}});
store(&v_outline_111,c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiOutlineEnabled")?,U,&[c.get(v_raw_107.get(),S("flags"))?,c.get(c.get(this,S("definition"))?,S("connectionType"))?])?);
return Ok(c.list(&[c.obj(&[(S("zone"),c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"MOUSE_ZONE")?),
(S("modes"),c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"LIGHTING_MODES")?),
(S("mode"),v_mode_108.get()),
(S("color"),c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiRgbToHex")?,U,&[c.get(v_raw_107.get(),S("color1"))?])?),
(S("color2"),c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiRgbToHex")?,U,&[c.get(v_raw_107.get(),S("color2"))?])?),
(S("colorModes"),c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"COLOR_MODES")?),
(S("dualColorModes"),c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"DUAL_COLOR_MODES")?),
(S("reactiveModes"),c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"SPEED_MODES")?),
(S("speeds"),c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"SPEEDS")?),
(S("speed"),{if c.truth(B(c.eq(c.get(v_raw_107.get(),S("effect"))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?))){Null}else{c.add(c.method(c.global("Math"),S("min"),&[c.get(v_raw_107.get(),S("speed"))?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_SPEED_MAX")?])?,D(1.0))}}),
(S("brightness"),v_brightness_109.get()),
(S("brightnessLevels"),v_brightnessLevels_110.get()),
(S("brightnessModes"),c.method(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"LIGHTING_MODES")?,S("filter"),&[c.func(v_callback_116,false,Some(this),&[])])?)]),c.obj(&[(S("zone"),c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"OUTLINE_ZONE")?),
(S("modes"),c.list(&[S("Off"),S("Static")])),
(S("mode"),{if c.truth(v_outline_111.get()){S("Static")}else{S("Off")}}),
(S("color"),Null),
(S("color2"),Null),
(S("colorModes"),c.list(&[])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)])]));
}
Ok(U)
}
// HuaweiHidClient_readLighting @ 229
fn v_HuaweiHidClient_readLighting_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("lightingZones"),&[c.wait(c.method(this,S("readRawLighting"),&[])?)?])?);
}
Ok(U)
}
// callback @ 233
fn v_callback_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_120=caps[0];


Ok(c.method(this,S("writeLighting"),&[c.val(v_lighting_120)])?)
}
// HuaweiHidClient_setLighting @ 232
fn v_HuaweiHidClient_setLighting_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_120=c.slot(U);
c.assign(v_lighting_120,arg(args,0));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_121,false,Some(this),&[v_lighting_120])])?);
}
Ok(U)
}
// callback @ 269
fn v_callback_138(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_lighting_123=caps[0];
let v_zone_139=Cell::new(U);
store(&v_zone_139,arg(args,0));
Ok(B(c.eq(c.get(v_zone_139.get(),S("zone"))?,c.get(c.val(v_lighting_123),S("zone"))?)))
}
// HuaweiHidClient_writeLighting @ 235
fn v_HuaweiHidClient_writeLighting_122(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_123=c.slot(U);
c.assign(v_lighting_123,arg(args,0));
{
let v_current_124=Cell::new(U);
let v_outlineOn_125=Cell::new(U);
let v_next_126=Cell::new(U);
let v_zones_127=Cell::new(U);
if c.truth(B(!c.truth(c.get(c.val(v_lighting_123),S("mode"))?))){return Err(c.new_(c.global("Error"),&[S("Choose a lighting effect first.")])?);}
store(&v_current_124,c.wait(c.method(this,S("readRawLighting"),&[])?)?);
store(&v_outlineOn_125,c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiOutlineEnabled")?,U,&[c.get(v_current_124.get(),S("flags"))?,c.get(c.get(this,S("definition"))?,S("connectionType"))?])?);
store(&v_next_126,U);
if c.truth(B(c.eq(c.get(c.val(v_lighting_123),S("zone"))?,c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"OUTLINE_ZONE")?))){{
let v_enable_128=Cell::new(U);
store(&v_enable_128,B(!c.eq(c.get(c.val(v_lighting_123),S("mode"))?,S("Off"))));
let _={store(&v_next_126,{let v_obj_129=c.obj(&[]);c.copy(v_obj_129,v_current_124.get())?;
c.set(v_obj_129,S("flags"),c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"lightingFlags")?,U,&[c.get(v_current_124.get(),S("flags"))?,v_enable_128.get()])?)?;v_obj_129})};
}}else{if c.truth(B(c.eq(c.get(c.val(v_lighting_123),S("zone"))?,c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"MOUSE_ZONE")?))){{
let v_effect_130=Cell::new(U);
let v_singleColor_131=Cell::new(U);
let v_base_132=Cell::new(U);
let v_color1_133=Cell::new(U);
let v_color2_134=Cell::new(U);
let v_speed_135=Cell::new(U);
let v_brightness_136=Cell::new(U);
let v_v_137=c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"effectFromMode")?,U,&[c.get(c.val(v_lighting_123),S("mode"))?])?;store(&v_effect_130,c.get(v_v_137,S("effect"))?);store(&v_singleColor_131,c.get(v_v_137,S("singleColor"))?);
store(&v_base_132,{if c.truth({let left=B(c.eq(c.get(v_current_124.get(),S("effect"))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?));if c.truth(left){c.get(this,S("lastLighting"))?}else{left}}){c.get(this,S("lastLighting"))?}else{v_current_124.get()}});
store(&v_color1_133,c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiHexToRgb")?,U,&[{let left=c.get(c.val(v_lighting_123),S("color"))?;if left.nil(){c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiRgbToHex")?,U,&[c.get(v_base_132.get(),S("color1"))?])?}else{left}}])?);
store(&v_color2_134,c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiHexToRgb")?,U,&[{let left=c.get(c.val(v_lighting_123),S("color2"))?;if left.nil(){c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiRgbToHex")?,U,&[c.get(v_base_132.get(),S("color2"))?])?}else{left}}])?);
store(&v_speed_135,{let left=c.get(c.val(v_lighting_123),S("speed"))?;if left.nil(){{if c.truth(B(c.eq(c.get(v_base_132.get(),S("effect"))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?))){c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"DEFAULT_SPEED")?}else{c.add(c.get(v_base_132.get(),S("speed"))?,D(1.0))}}}else{left}});
store(&v_brightness_136,{let left=c.get(c.val(v_lighting_123),S("brightness"))?;if left.nil(){{if c.truth(B(c.eq(c.get(v_base_132.get(),S("effect"))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_EFFECTS")?,S("OFF"))?))){c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"DEFAULT_BRIGHTNESS")?}else{c.get(v_base_132.get(),S("brightness"))?}}}else{left}});
let _={store(&v_next_126,c.obj(&[(S("effect"),v_effect_130.get()),
(S("singleColor"),v_singleColor_131.get()),
(S("brightness"),c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BRIGHTNESS_MAX")?,c.method(c.global("Math"),S("round"),&[v_brightness_136.get()])?])?])?),
(S("speed"),c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_SPEED_MAX")?,D(c.num(c.method(c.global("Math"),S("round"),&[v_speed_135.get()])?)-c.num(D(1.0)))])?])?),
(S("color1"),v_color1_133.get()),
(S("color2"),v_color2_134.get()),
(S("color3"),c.get(v_current_124.get(),S("color3"))?),
(S("flags"),c.call(c.load("m_drivers_huawei_hid",super::m_drivers_huawei_hid::init,"lightingFlags")?,U,&[c.get(v_current_124.get(),S("flags"))?,v_outlineOn_125.get()])?)]))};
}}else{{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(this,S("label"))?,S(" lighting zone: "),c.get(c.val(v_lighting_123),S("zone"))?,S("")])])?);
}}}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteLightingRequest")?,U,&[c.get(this,S("reportId"))?,v_next_126.get()])?])?)?;
let _=c.wait(c.method(this,S("store"),&[c.obj(&[(S("lighting"),B(true))])])?)?;
store(&v_zones_127,c.method(this,S("lightingZones"),&[c.wait(c.method(this,S("readRawLighting"),&[])?)?])?);
return Ok({let left=c.method(v_zones_127.get(),S("find"),&[c.func(v_callback_138,false,Some(this),&[v_lighting_123])])?;if left.nil(){c.get(v_zones_127.get(),D(0.0))?}else{left}});
}
Ok(U)
}
// callback @ 274
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 301
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 302
fn v_callback_154(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 303
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 346
fn v_callback_158(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_assignments_147=caps[0];
let v_button_159=Cell::new(U);
let v_index_160=Cell::new(U);
store(&v_button_159,arg(args,0));
store(&v_index_160,arg(args,1));
Ok(c.list(&[v_button_159.get(),c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiAssignmentLabel")?,U,&[v_button_159.get(),c.get(c.val(v_assignments_147),v_index_160.get())?])?]))
}
// callback @ 349
fn v_callback_162(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_assignments_147=caps[0];
let v_button_163=Cell::new(U);
let v_index_164=Cell::new(U);
store(&v_button_163,arg(args,0));
store(&v_index_164,arg(args,1));
Ok(B(!c.truth(B(c.has(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiAssignmentLabel")?,U,&[v_button_163.get(),c.get(c.val(v_assignments_147),v_index_164.get())?])?,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_MOUSE_FUNCTIONS")?)))))
}
// HuaweiHidClient_readStatus @ 271
fn v_HuaweiHidClient_readStatus_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_definition_141=Cell::new(U);
let v_bluetooth_142=Cell::new(U);
let v_info_143=Cell::new(U);
let v_base_144=Cell::new(U);
let v_battery_145=Cell::new(U);
let v_lightingZones_146=Cell::new(U);
let v_assignments_147=c.slot(U);
let v_activeStage_148=Cell::new(U);
let v_pollingRateHz_149=Cell::new(U);
let v_status_150=Cell::new(U);
store(&v_definition_141,c.get(this,S("definition"))?);
store(&v_bluetooth_142,c.get(this,S("bluetooth"))?);
store(&v_info_143,c.wait(c.method(c.method(this,S("readDeviceInfo"),&[])?,S("catch"),&[c.func(v_callback_151,false,Some(this),&[])])?)?);
store(&v_base_144,c.obj(&[(S("brand"),S("HUAWEI")),
(S("name"),c.get(v_definition_141.get(),S("name"))?),
(S("batteryState"),S("Unknown")),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(v_bluetooth_142.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_bluetooth_142.get()){S("Bluetooth")}else{S("USB cable")}}),
(S("liftOffDistance"),Null)]));
if c.truth(B(!c.truth(v_info_143.get()))){{

return Ok({let v_obj_152=c.obj(&[]);c.copy(v_obj_152,v_base_144.get())?;
c.set(v_obj_152,S("ui"),c.obj(&[(S("family"),S("huawei")),
(S("settingsReady"),B(false)),
(S("defaultDisplayName"),c.concat(&[S("HUAWEI "),c.get(v_definition_141.get(),S("name"))?,S("")])),
(S("statusNote"),{if c.truth(v_bluetooth_142.get()){S("The mouse did not answer over Bluetooth. Move it to wake it, then reconnect.")}else{S("The mouse did not answer its settings request.")}})]))?;
c.set(v_obj_152,S("batteryPercent"),Null)?;
c.set(v_obj_152,S("dpi"),D(0.0))?;
c.set(v_obj_152,S("pollingRateHz"),D(0.0))?;
c.set(v_obj_152,S("firmware"),c.list(&[]))?;v_obj_152});
}}
store(&v_battery_145,c.wait(c.method(c.method(this,S("readBattery"),&[])?,S("catch"),&[c.func(v_callback_153,false,Some(this),&[])])?)?);
store(&v_lightingZones_146,c.wait(c.method(c.method(this,S("readLighting"),&[])?,S("catch"),&[c.func(v_callback_154,false,Some(this),&[])])?)?);
c.assign(v_assignments_147,c.wait(c.method(c.method(this,S("readButtonAssignments"),&[])?,S("catch"),&[c.func(v_callback_155,false,Some(this),&[])])?)?);
store(&v_activeStage_148,c.method(c.global("Math"),S("min"),&[c.get(v_info_143.get(),S("activeDpiStage"))?,D(c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?)-c.num(D(1.0)))])?);
store(&v_pollingRateHz_149,{if c.truth(v_bluetooth_142.get()){D(0.0)}else{{let left=c.get(v_info_143.get(),S("pollingRateHz"))?;if left.nil(){D(0.0)}else{left}}}});
store(&v_status_150,{let v_obj_156=c.obj(&[]);c.copy(v_obj_156,v_base_144.get())?;
c.set(v_obj_156,S("ui"),c.obj(&[(S("family"),S("huawei")),
(S("settingsReady"),B(true)),
(S("valuesVerified"),B(true)),
(S("defaultDisplayName"),c.concat(&[S("HUAWEI "),c.get(v_definition_141.get(),S("name"))?,S("")])),
(S("forceShowBattery"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hidePollingCard"),v_bluetooth_142.get()),
(S("hideProcessingCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideSingleDpi"),B(true)),
(S("separateLightingZones"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_MIN")?),
(S("maxDpi"),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_MAX")?),
(S("stepDpi"),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STEP")?)])),
(S("statusNote"),{if c.truth(c.get(v_definition_141.get(),S("verified"))?){U}else{S("HUAWEI support for this connection is built from the vendor app and has not been tested on hardware yet. Every change is read back.")}})]))?;
c.set(v_obj_156,S("batteryPercent"),v_battery_145.get())?;
c.set(v_obj_156,S("dpi"),c.get(c.get(v_info_143.get(),S("dpiStages"))?,v_activeStage_148.get())?)?;
c.set(v_obj_156,S("dpiStages"),c.get(v_info_143.get(),S("dpiStages"))?)?;
c.set(v_obj_156,S("activeDpiStage"),v_activeStage_148.get())?;
c.set(v_obj_156,S("pollingRateHz"),v_pollingRateHz_149.get())?;
c.set(v_obj_156,S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?)?;
c.set(v_obj_156,S("firmware"),c.get(v_info_143.get(),S("firmware"))?)?;v_obj_156});
if c.truth(v_lightingZones_146.get()){{

let _={let obj=v_status_150.get();let key=S("lighting");c.set(obj,key,c.get(v_lightingZones_146.get(),D(0.0))?)?};
let _={let obj=v_status_150.get();let key=S("lightingZones");c.set(obj,key,v_lightingZones_146.get())?};
}}
if c.truth(c.val(v_assignments_147)){{
let v_fixed_157=Cell::new(U);
let _={let obj=v_status_150.get();let key=S("buttonMappings");c.set(obj,key,c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTONS")?,S("map"),&[c.func(v_callback_158,false,Some(this),&[v_assignments_147])])?])?)?};
let _={let obj=v_status_150.get();let key=S("buttonOptions");c.set(obj,key,c.method(c.global("Object"),S("keys"),&[c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_MOUSE_FUNCTIONS")?])?)?};
let _={let obj=v_status_150.get();let key=S("defaultButtonMappings");c.set(obj,key,{let v_obj_161=c.obj(&[]);c.copy(v_obj_161,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEFAULT_FUNCTIONS")?)?;v_obj_161})?};
store(&v_fixed_157,c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTONS")?,S("filter"),&[c.func(v_callback_162,false,Some(this),&[v_assignments_147])])?);
if c.truth(B(c.cmp(c.get(v_fixed_157.get(),S("length"))?,D(0.0))>0.0)){let _={let obj=v_status_150.get();let key=S("fixedButtons");c.set(obj,key,v_fixed_157.get())?};}
}}
return Ok(v_status_150.get());
}
Ok(U)
}
// callback @ 356
fn v_callback_167(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_166=caps[0];


{
let v_activeDpiStage_168=Cell::new(U);
let v_v_169=c.wait(c.method(this,S("readDeviceInfo"),&[])?)?;store(&v_activeDpiStage_168,c.get(v_v_169,S("activeDpiStage"))?);
let _=c.wait(c.method(this,S("writeDpiStage"),&[c.method(c.global("Math"),S("min"),&[v_activeDpiStage_168.get(),D(c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?)-c.num(D(1.0)))])?,c.val(v_dpi_166)])?)?;
return Ok(c.val(v_dpi_166));
}
Ok(U)
}
// HuaweiHidClient_setDpi @ 355
fn v_HuaweiHidClient_setDpi_165(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_166=c.slot(U);
c.assign(v_dpi_166,arg(args,0));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_167,true,Some(this),&[v_dpi_166])])?);
}
Ok(U)
}
// callback @ 363
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_171=caps[0];
let v_dpi_172=caps[1];


Ok(c.method(this,S("writeDpiStage"),&[c.val(v_stage_171),c.val(v_dpi_172)])?)
}
// HuaweiHidClient_setDpiStageValue @ 362
fn v_HuaweiHidClient_setDpiStageValue_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_171=c.slot(U);
let v_dpi_172=c.slot(U);
c.assign(v_stage_171,arg(args,0));
c.assign(v_dpi_172,arg(args,1));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_173,false,Some(this),&[v_stage_171,v_dpi_172])])?);
}
Ok(U)
}
// HuaweiHidClient_writeDpiStage @ 365
fn v_HuaweiHidClient_writeDpiStage_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_175=Cell::new(U);
let v_dpi_176=Cell::new(U);
store(&v_stage_175,arg(args,0));
store(&v_dpi_176,arg(args,1));
{
let v_current_177=Cell::new(U);
let v_stages_178=Cell::new(U);
let v_confirmed_179=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_175.get()])?));if !c.truth(left){B(c.cmp(v_stage_175.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_175.get(),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" has DPI stages 1 to "),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?,S(".")])])?);
}}
store(&v_current_177,c.wait(c.method(this,S("readDeviceInfo"),&[])?)?);
store(&v_stages_178,c.list(&{let mut v_v_180=Vec::new();v_v_180.extend(c.items(c.get(v_current_177.get(),S("dpiStages"))?)?);v_v_180}));
let _={let obj=v_stages_178.get();let key=v_stage_175.get();c.set(obj,key,v_dpi_176.get())?};
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteDpiRequest")?,U,&[c.get(this,S("reportId"))?,c.method(c.global("Math"),S("min"),&[c.get(v_current_177.get(),S("activeDpiStage"))?,D(c.num(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DPI_STAGE_COUNT")?)-c.num(D(1.0)))])?,v_stages_178.get()])?])?)?;
let _=c.wait(c.method(this,S("store"),&[c.obj(&[(S("settings"),B(true))])])?)?;
store(&v_confirmed_179,c.wait(c.method(this,S("readDeviceInfo"),&[])?)?);
if c.truth(B(!c.eq(c.get(c.get(v_confirmed_179.get(),S("dpiStages"))?,v_stage_175.get())?,v_dpi_176.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" kept "),c.get(c.get(v_confirmed_179.get(),S("dpiStages"))?,v_stage_175.get())?,S(" DPI on stage "),c.add(v_stage_175.get(),D(1.0)),S(" instead of "),v_dpi_176.get(),S(" DPI.")])])?);
}}
return Ok(c.get(v_confirmed_179.get(),S("dpiStages"))?);
}
Ok(U)
}
// callback @ 381
fn v_callback_183(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_182=caps[0];


{
let v_confirmed_184=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiSelectDpiStageRequest")?,U,&[c.get(this,S("reportId"))?,c.val(v_stage_182)])?])?)?;
let _=c.wait(c.method(this,S("store"),&[c.obj(&[(S("settings"),B(true))])])?)?;
store(&v_confirmed_184,c.wait(c.method(this,S("readDeviceInfo"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_184.get(),S("activeDpiStage"))?,c.val(v_stage_182)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" stayed on DPI stage "),c.add(c.get(v_confirmed_184.get(),S("activeDpiStage"))?,D(1.0)),S(" instead of "),c.add(c.val(v_stage_182),D(1.0)),S(".")])])?);
}}
return Ok(c.val(v_stage_182));
}
Ok(U)
}
// HuaweiHidClient_setActiveDpiStage @ 380
fn v_HuaweiHidClient_setActiveDpiStage_181(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_182=c.slot(U);
c.assign(v_stage_182,arg(args,0));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_183,true,Some(this),&[v_stage_182])])?);
}
Ok(U)
}
// callback @ 392
fn v_callback_187(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_186=caps[0];


{
let v_confirmed_188=Cell::new(U);
if c.truth(c.get(this,S("bluetooth"))?){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Over Bluetooth the "),c.get(this,S("label"))?,S(" has no polling rate setting. Connect the cable to change it.")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWritePollingRequest")?,U,&[c.get(this,S("reportId"))?,c.val(v_rate_186)])?])?)?;
let _=c.wait(c.method(this,S("store"),&[c.obj(&[(S("settings"),B(true))])])?)?;
store(&v_confirmed_188,c.wait(c.method(this,S("readDeviceInfo"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_188.get(),S("pollingRateHz"))?,c.val(v_rate_186)))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" kept "),{let left=c.get(v_confirmed_188.get(),S("pollingRateHz"))?;if left.nil(){S("an unknown rate")}else{left}},S(" Hz instead of "),c.val(v_rate_186),S(" Hz.")])])?);
}}
return Ok(c.val(v_rate_186));
}
Ok(U)
}
// HuaweiHidClient_setPollingRate @ 391
fn v_HuaweiHidClient_setPollingRate_185(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_186=c.slot(U);
c.assign(v_rate_186,arg(args,0));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_187,true,Some(this),&[v_rate_186])])?);
}
Ok(U)
}
// callback @ 411
fn v_callback_192(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_expected_190=caps[0];
let v_assignments_191=caps[1];
let v_button_193=Cell::new(U);
let v_index_194=Cell::new(U);
store(&v_button_193,arg(args,0));
store(&v_index_194,arg(args,1));
{
let v_want_195=Cell::new(U);
let v_assignment_196=Cell::new(U);
let v_got_197=Cell::new(U);
store(&v_want_195,c.get(c.val(v_expected_190),v_button_193.get())?);
store(&v_assignment_196,c.get(c.val(v_assignments_191),v_index_194.get())?);
if c.truth({let left=B(!c.truth(v_want_195.get()));if !c.truth(left){{let left=B(c.eq(c.get(v_assignment_196.get(),S("action"))?,c.get(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTON_ACTIONS")?,S("MOUSE"))?));if c.truth(left){B(!c.truth(c.get(v_assignment_196.get(),S("parameters"))?))}else{left}}}else{left}}){return Ok(U);}
store(&v_got_197,c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiAssignmentLabel")?,U,&[v_button_193.get(),v_assignment_196.get()])?);
if c.truth(B(!c.eq(v_got_197.get(),v_want_195.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" kept "),v_button_193.get(),S(" on "),v_got_197.get(),S(" instead of "),v_want_195.get(),S(".")])])?);}
}
Ok(U)
}
// HuaweiHidClient_verifyButtons @ 409
fn v_HuaweiHidClient_verifyButtons_189(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_expected_190=c.slot(U);
c.assign(v_expected_190,arg(args,0));
{
let v_assignments_191=c.slot(U);
c.assign(v_assignments_191,c.wait(c.method(this,S("readButtonAssignments"),&[])?)?);
let _=c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTONS")?,S("forEach"),&[c.func(v_callback_192,false,Some(this),&[v_expected_190,v_assignments_191])])?;
}
Ok(U)
}
// HuaweiHidClient_verifyFactoryState @ 421
fn v_HuaweiHidClient_verifyFactoryState_198(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_factory_199=Cell::new(U);
let v_info_200=Cell::new(U);
let v_lighting_201=Cell::new(U);
let v_color_202=Cell::new(U);
let v_kept_203=Cell::new(U);
store(&v_factory_199,c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_FACTORY_STATE")?);
store(&v_info_200,c.wait(c.method(this,S("readDeviceInfo"),&[])?)?);
store(&v_lighting_201,c.wait(c.method(this,S("readRawLighting"),&[])?)?);
store(&v_color_202,c.method(c.get(v_factory_199.get(),S("color"))?,S("join"),&[])?);
store(&v_kept_203,c.method(c.list(&[{let left=B(!c.eq(c.method(c.get(v_info_200.get(),S("dpiStages"))?,S("join"),&[])?,c.method(c.get(v_factory_199.get(),S("dpiStages"))?,S("join"),&[])?));if c.truth(left){S("DPI stages")}else{left}},{let left=B(!c.eq(c.get(v_info_200.get(),S("activeDpiStage"))?,c.get(v_factory_199.get(),S("activeDpiStage"))?));if c.truth(left){S("DPI stage")}else{left}},{let left={let left=B(!c.truth(c.get(this,S("bluetooth"))?));if c.truth(left){B(!c.eq(c.get(v_info_200.get(),S("pollingRateHz"))?,c.get(v_factory_199.get(),S("pollingRateHz"))?))}else{left}};if c.truth(left){S("polling rate")}else{left}},{let left={let left={let left={let left={let left=B(!c.eq(c.get(v_lighting_201.get(),S("effect"))?,c.get(v_factory_199.get(),S("effect"))?));if !c.truth(left){B(!c.eq(c.get(v_lighting_201.get(),S("brightness"))?,c.get(v_factory_199.get(),S("brightness"))?))}else{left}};if !c.truth(left){B(!c.eq(c.get(v_lighting_201.get(),S("speed"))?,c.get(v_factory_199.get(),S("speed"))?))}else{left}};if !c.truth(left){B(!c.eq(c.method(c.get(v_lighting_201.get(),S("color1"))?,S("join"),&[])?,v_color_202.get()))}else{left}};if !c.truth(left){B(!c.eq(c.method(c.get(v_lighting_201.get(),S("color2"))?,S("join"),&[])?,v_color_202.get()))}else{left}};if c.truth(left){S("lighting")}else{left}},{let left=B(!c.eq(c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiOutlineEnabled")?,U,&[c.get(v_lighting_201.get(),S("flags"))?,c.get(c.get(this,S("definition"))?,S("connectionType"))?])?,c.get(v_factory_199.get(),S("outline"))?));if c.truth(left){S("outline")}else{left}}]),S("filter"),&[c.global("Boolean")])?);
if c.truth(c.get(v_kept_203.get(),S("length"))?){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(this,S("label"))?,S(" kept its "),c.method(v_kept_203.get(),S("join"),&[S(", ")])?,S(" after the factory reset.")])])?);}
}
Ok(U)
}
// callback @ 438
fn v_callback_207(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_205=caps[0];
let v_action_206=caps[1];


{

if c.truth(B(!c.truth(c.method(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTONS")?,S("includes"),&[c.val(v_button_205)])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(this,S("label"))?,S(" button: "),c.val(v_button_205),S("")])])?);}
if c.truth(B(!c.truth(B(c.has(c.val(v_action_206),c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_MOUSE_FUNCTIONS")?))))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown "),c.get(this,S("label"))?,S(" button action: "),c.val(v_action_206),S("")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiWriteButtonRequest")?,U,&[c.get(this,S("reportId"))?,c.val(v_button_205),c.val(v_action_206)])?])?)?;
let _=c.wait(c.method(this,S("store"),&[c.obj(&[(S("buttons"),B(true))])])?)?;
let _=c.wait(c.method(this,S("verifyButtons"),&[c.obj(&[(c.val(v_button_205),c.val(v_action_206))])])?)?;
}
Ok(U)
}
// HuaweiHidClient_setButtonMapping @ 437
fn v_HuaweiHidClient_setButtonMapping_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_205=c.slot(U);
let v_action_206=c.slot(U);
c.assign(v_button_205,arg(args,0));
c.assign(v_action_206,arg(args,1));
{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_207,true,Some(this),&[v_button_205,v_action_206])])?);
}
Ok(U)
}
// callback @ 449
fn v_callback_209(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{'v_loop_210: for elem in c.items(c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_BUTTONS")?)?{c.step()?;let v_button_211=Cell::new(U);store(&v_button_211,elem);'v_loop_210_next: {{

let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiResetButtonRequest")?,U,&[c.get(this,S("reportId"))?,v_button_211.get()])?])?)?;
}}}}
let _=c.wait(c.method(this,S("store"),&[c.obj(&[(S("buttons"),B(true))])])?)?;
let _=c.wait(c.method(this,S("verifyButtons"),&[c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEFAULT_FUNCTIONS")?])?)?;
}
Ok(U)
}
// HuaweiHidClient_resetButtonMappings @ 448
fn v_HuaweiHidClient_resetButtonMappings_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_209,true,Some(this),&[])])?);
}
Ok(U)
}
// HuaweiHidClient_resetButtonMap @ 457
fn v_HuaweiHidClient_resetButtonMap_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("resetButtonMappings"),&[])?);
}
Ok(U)
}
// callback @ 462
fn v_callback_214(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_huawei_index",super::m_huawei_index::init,"huaweiFactoryResetRequest")?,U,&[c.get(this,S("reportId"))?])?])?)?;
let _={let obj=this;let key=S("lastLighting");c.set(obj,key,Null)?};
let _=c.wait(c.method(this,S("verifyButtons"),&[c.load("m_huawei_index",super::m_huawei_index::init,"HUAWEI_DEFAULT_FUNCTIONS")?])?)?;
let _=c.wait(c.method(this,S("verifyFactoryState"),&[])?)?;
}
Ok(U)
}
// HuaweiHidClient_resetProfile @ 461
fn v_HuaweiHidClient_resetProfile_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("serialized"),&[c.func(v_callback_214,true,Some(this),&[])])?);
}
Ok(U)
}
// HuaweiHidClient_fields @ 0
fn v_HuaweiHidClient_fields_215(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("operations");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("lastLighting");c.set(obj,key,Null)?};
}
Ok(U)
}
