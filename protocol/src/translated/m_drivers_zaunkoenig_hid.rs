// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/zaunkoenig/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_zaunkoenig_hid","lodName",c.func(v_lodName_1,false,None,&[]));
c.define("m_drivers_zaunkoenig_hid","pollingCode",c.func(v_pollingCode_3,false,None,&[]));
c.define("m_drivers_zaunkoenig_hid","pollingRate",c.func(v_pollingRate_5,false,None,&[]));
c.define("m_drivers_zaunkoenig_hid","hasControlCollection",c.func(v_hasControlCollection_7,false,None,&[]));
c.define("m_drivers_zaunkoenig_hid","buffer",c.func(v_buffer_15,false,None,&[]));
c.define("m_drivers_zaunkoenig_hid","PRODUCT_IDS",c.new_(c.global("Set"),&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_PRODUCT_IDS")?])?);
c.define("m_drivers_zaunkoenig_hid","POLLING_RATES",c.list(&[D(1000.0),D(2000.0),D(4000.0),D(8000.0)]));
c.define("m_drivers_zaunkoenig_hid","ZaunkoenigHidClient",{let class=c.class("ZaunkoenigHidClient",U,c.func(v_ZaunkoenigHidClient_fields_93,false,None,&[]),c.func(v_ZaunkoenigHidClient_constructor_17,false,None,&[]),&[(true,false,"isSupported",c.func(v_ZaunkoenigHidClient_isSupported_19,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_ZaunkoenigHidClient_pollIntervalMs_21,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_ZaunkoenigHidClient_getDpiOptions_22,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_ZaunkoenigHidClient_getSupportedPollingRates_29,false,None,&[])),
(false,false,"open",c.func(v_ZaunkoenigHidClient_open_31,true,None,&[])),
(false,false,"close",c.func(v_ZaunkoenigHidClient_close_32,true,None,&[])),
(false,false,"startNotifications",c.func(v_ZaunkoenigHidClient_startNotifications_33,true,None,&[])),
(false,false,"readStatus",c.func(v_ZaunkoenigHidClient_readStatus_35,true,None,&[])),
(false,false,"setDpi",c.func(v_ZaunkoenigHidClient_setDpi_37,true,None,&[])),
(false,false,"setPollingRate",c.func(v_ZaunkoenigHidClient_setPollingRate_43,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_ZaunkoenigHidClient_setLiftOffDistance_49,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_ZaunkoenigHidClient_setAngleSnapping_56,true,None,&[])),
(false,false,"setUsbSpeed",c.func(v_ZaunkoenigHidClient_setUsbSpeed_61,true,None,&[])),
(false,false,"setPrimaryButton",c.func(v_ZaunkoenigHidClient_setPrimaryButton_67,true,None,&[])),
(false,false,"factoryReset",c.func(v_ZaunkoenigHidClient_factoryReset_72,true,None,&[])),
(false,false,"update",c.func(v_ZaunkoenigHidClient_update_74,true,None,&[])),
(false,false,"readStatusDirect",c.func(v_ZaunkoenigHidClient_readStatusDirect_81,true,None,&[])),
(false,false,"readConfig",c.func(v_ZaunkoenigHidClient_readConfig_87,true,None,&[])),
(false,false,"run",c.func(v_ZaunkoenigHidClient_run_88,true,None,&[]))]);class});
Ok(U)
}
// lodName @ 144
fn v_lodName_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_millimetres_2=Cell::new(U);
store(&v_millimetres_2,arg(args,0));
{

return Ok({if c.truth(B(c.eq(v_millimetres_2.get(),D(1.0)))){S("Low")}else{{if c.truth(B(c.eq(v_millimetres_2.get(),D(2.0)))){S("Medium")}else{S("High")}}}});
}
Ok(U)
}
// pollingCode @ 147
fn v_pollingCode_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_4=Cell::new(U);
store(&v_rate_4,arg(args,0));
{

return Ok({let left=c.get(c.obj(&[(S("8000"),D(0.0)),
(S("4000"),D(1.0)),
(S("2000"),D(2.0)),
(S("1000"),D(3.0))]),v_rate_4.get())?;if left.nil(){D(3.0)}else{left}});
}
Ok(U)
}
// pollingRate @ 150
fn v_pollingRate_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_6=Cell::new(U);
store(&v_code_6,arg(args,0));
{

return Ok(c.get(c.list(&[D(8000.0),D(4000.0),D(2000.0),D(1000.0)]),v_code_6.get())?);
}
Ok(U)
}
// callback @ 155
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_12=Cell::new(U);
store(&v_report_12,arg(args,0));
Ok(B(c.eq(c.get(v_report_12.get(),S("reportId"))?,c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_VERSION_REPORT_ID")?)))
}
// callback @ 156
fn v_callback_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_14=Cell::new(U);
store(&v_report_14,arg(args,0));
Ok(B(c.eq(c.get(v_report_14.get(),S("reportId"))?,c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_CONFIG_REPORT_ID")?)))
}
// callback @ 154
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_10=Cell::new(U);
store(&v_collection_10,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_10.get(),S("usagePage"))?,c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_USAGE_PAGE")?));if c.truth(left){c.method(c.get(v_collection_10.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_11,false,Some(this),&[])])?}else{left}};if c.truth(left){c.method(c.get(v_collection_10.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_13,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"hasControlCollection")?,U,&[c.get(v_collection_10.get(),S("children"))?])?}else{left}})
}
// hasControlCollection @ 153
fn v_hasControlCollection_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_items_8=Cell::new(U);
store(&v_items_8,arg(args,0));
{

return Ok(c.method(v_items_8.get(),S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?);
}
Ok(U)
}
// buffer @ 159
fn v_buffer_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_16=Cell::new(U);
store(&v_payload_16,arg(args,0));
{

return Ok(c.get(c.new_(c.global("Uint8Array"),&[v_payload_16.get()])?,S("buffer"))?);
}
Ok(U)
}
// ZaunkoenigHidClient_constructor @ 9
fn v_ZaunkoenigHidClient_constructor_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_18=Cell::new(U);
store(&v_device_18,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_18.get())?};
}
Ok(U)
}
// ZaunkoenigHidClient_isSupported @ 12
fn v_ZaunkoenigHidClient_isSupported_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_20=Cell::new(U);
store(&v_device_20,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(v_device_20.get(),S("vendorId"))?,c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_VENDOR_ID")?));if !c.truth(left){B(!c.truth(c.method(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"PRODUCT_IDS")?,S("has"),&[c.get(v_device_20.get(),S("productId"))?])?))}else{left}}){return Ok(B(false));}
return Ok(c.call(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"hasControlCollection")?,U,&[c.get(v_device_20.get(),S("collections"))?])?);
}
Ok(U)
}
// ZaunkoenigHidClient_pollIntervalMs @ 17
fn v_ZaunkoenigHidClient_pollIntervalMs_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// callback @ 20
fn v_callback_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiStep_23=caps[0];
let v___27=Cell::new(U);
let v_index_28=Cell::new(U);
store(&v___27,arg(args,0));
store(&v_index_28,arg(args,1));
Ok(D(c.num(c.add(v_index_28.get(),D(1.0)))*c.num(c.val(v_dpiStep_23))))
}
// ZaunkoenigHidClient_getDpiOptions @ 18
fn v_ZaunkoenigHidClient_getDpiOptions_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_dpiStep_23=c.slot(U);
let v_dpiMax_24=Cell::new(U);
let v_v_25=c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?;c.assign(v_dpiStep_23,c.get(v_v_25,S("dpiStep"))?);store(&v_dpiMax_24,c.get(v_v_25,S("dpiMax"))?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(c.num(v_dpiMax_24.get())/c.num(c.val(v_dpiStep_23))))]),c.func(v_callback_26,false,Some(this),&[v_dpiStep_23])])?);
}
Ok(U)
}
// ZaunkoenigHidClient_getSupportedPollingRates @ 22
fn v_ZaunkoenigHidClient_getSupportedPollingRates_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_30=Vec::new();v_v_30.extend(c.items(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"POLLING_RATES")?)?);v_v_30}));
}
Ok(U)
}
// ZaunkoenigHidClient_open @ 23
fn v_ZaunkoenigHidClient_open_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// ZaunkoenigHidClient_close @ 27
fn v_ZaunkoenigHidClient_close_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// ZaunkoenigHidClient_startNotifications @ 31
fn v_ZaunkoenigHidClient_startNotifications_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_34=Cell::new(U);
store(&v__onChange_34,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// callback @ 33
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.wait(c.method(this,S("readStatusDirect"),&[])?)?);
}
Ok(U)
}
// ZaunkoenigHidClient_readStatus @ 32
fn v_ZaunkoenigHidClient_readStatus_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_36,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 39
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_38=caps[0];
let v_config_41=Cell::new(U);
store(&v_config_41,arg(args,0));
Ok({let v_obj_42=c.obj(&[]);c.copy(v_obj_42,v_config_41.get())?;
c.set(v_obj_42,S("dpi"),c.val(v_dpi_38))?;v_obj_42})
}
// ZaunkoenigHidClient_setDpi @ 38
fn v_ZaunkoenigHidClient_setDpi_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_38=c.slot(U);
c.assign(v_dpi_38,arg(args,0));
{
let v_confirmed_39=Cell::new(U);
store(&v_confirmed_39,c.wait(c.method(this,S("update"),&[c.func(v_callback_40,false,Some(this),&[v_dpi_38])])?)?);
return Ok(c.get(v_confirmed_39.get(),S("dpi"))?);
}
Ok(U)
}
// callback @ 46
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_44=caps[0];
let v_config_47=Cell::new(U);
store(&v_config_47,arg(args,0));
Ok({let v_obj_48=c.obj(&[]);c.copy(v_obj_48,v_config_47.get())?;
c.set(v_obj_48,S("pollingRateHz"),c.val(v_pollingRateHz_44))?;
c.set(v_obj_48,S("pollingRateCode"),c.call(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"pollingCode")?,U,&[c.val(v_pollingRateHz_44)])?)?;
c.set(v_obj_48,S("usbSpeed"),{if c.truth(B(c.cmp(c.val(v_pollingRateHz_44),D(1000.0))>0.0)){S("High")}else{c.get(v_config_47.get(),S("usbSpeed"))?}})?;v_obj_48})
}
// ZaunkoenigHidClient_setPollingRate @ 42
fn v_ZaunkoenigHidClient_setPollingRate_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_44=c.slot(U);
c.assign(v_pollingRateHz_44,arg(args,0));
{
let v_confirmed_45=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"POLLING_RATES")?,S("includes"),&[c.val(v_pollingRateHz_44)])?))){{

return Err(c.new_(c.global("Error"),&[S("Zaunkoenig polling rate must be 1000, 2000, 4000, or 8000 Hz.")])?);
}}
store(&v_confirmed_45,c.wait(c.method(this,S("update"),&[c.func(v_callback_46,false,Some(this),&[v_pollingRateHz_44])])?)?);
return Ok(c.get(v_confirmed_45.get(),S("pollingRateHz"))?);
}
Ok(U)
}
// callback @ 56
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_millimetres_51=caps[0];
let v_config_54=Cell::new(U);
store(&v_config_54,arg(args,0));
Ok({let v_obj_55=c.obj(&[]);c.copy(v_obj_55,v_config_54.get())?;
c.set(v_obj_55,S("liftOffDistanceMm"),c.val(v_millimetres_51))?;v_obj_55})
}
// ZaunkoenigHidClient_setLiftOffDistance @ 54
fn v_ZaunkoenigHidClient_setLiftOffDistance_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_50=Cell::new(U);
store(&v_value_50,arg(args,0));
{
let v_millimetres_51=c.slot(U);
let v_confirmed_52=Cell::new(U);
c.assign(v_millimetres_51,{if c.truth(B(c.eq(v_value_50.get(),S("Low")))){D(1.0)}else{{if c.truth(B(c.eq(v_value_50.get(),S("Medium")))){D(2.0)}else{D(3.0)}}}});
store(&v_confirmed_52,c.wait(c.method(this,S("update"),&[c.func(v_callback_53,false,Some(this),&[v_millimetres_51])])?)?);
return Ok(c.call(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"lodName")?,U,&[c.get(v_confirmed_52.get(),S("liftOffDistanceMm"))?])?);
}
Ok(U)
}
// callback @ 60
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_57=caps[0];
let v_config_59=Cell::new(U);
store(&v_config_59,arg(args,0));
Ok({let v_obj_60=c.obj(&[]);c.copy(v_obj_60,v_config_59.get())?;
c.set(v_obj_60,S("angleSnapping"),c.val(v_enabled_57))?;v_obj_60})
}
// ZaunkoenigHidClient_setAngleSnapping @ 59
fn v_ZaunkoenigHidClient_setAngleSnapping_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_57=c.slot(U);
c.assign(v_enabled_57,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("update"),&[c.func(v_callback_58,false,Some(this),&[v_enabled_57])])?)?,S("angleSnapping"))?);
}
Ok(U)
}
// callback @ 63
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usbSpeed_62=caps[0];
let v_config_65=Cell::new(U);
store(&v_config_65,arg(args,0));
Ok({let v_obj_66=c.obj(&[]);c.copy(v_obj_66,v_config_65.get())?;
c.set(v_obj_66,S("usbSpeed"),c.val(v_usbSpeed_62))?;
c.set(v_obj_66,S("pollingRateHz"),{if c.truth(B(c.eq(c.val(v_usbSpeed_62),S("Full")))){D(1000.0)}else{c.call(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"pollingRate")?,U,&[c.get(v_config_65.get(),S("pollingRateCode"))?])?}})?;v_obj_66})
}
// ZaunkoenigHidClient_setUsbSpeed @ 62
fn v_ZaunkoenigHidClient_setUsbSpeed_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_usbSpeed_62=c.slot(U);
c.assign(v_usbSpeed_62,arg(args,0));
{
let v_confirmed_63=Cell::new(U);
store(&v_confirmed_63,c.wait(c.method(this,S("update"),&[c.func(v_callback_64,false,Some(this),&[v_usbSpeed_62])])?)?);
return Ok(c.get(v_confirmed_63.get(),S("usbSpeed"))?);
}
Ok(U)
}
// callback @ 71
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_primaryButton_68=caps[0];
let v_config_70=Cell::new(U);
store(&v_config_70,arg(args,0));
Ok({let v_obj_71=c.obj(&[]);c.copy(v_obj_71,v_config_70.get())?;
c.set(v_obj_71,S("primaryButton"),c.val(v_primaryButton_68))?;v_obj_71})
}
// ZaunkoenigHidClient_setPrimaryButton @ 70
fn v_ZaunkoenigHidClient_setPrimaryButton_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_primaryButton_68=c.slot(U);
c.assign(v_primaryButton_68,arg(args,0));
{

return Ok(c.get(c.wait(c.method(this,S("update"),&[c.func(v_callback_69,false,Some(this),&[v_primaryButton_68])])?)?,S("primaryButton"))?);
}
Ok(U)
}
// callback @ 74
fn v_callback_73(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_CONFIG_REPORT_ID")?,c.call(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"buffer")?,U,&[c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigBuildFactoryResetPayload")?,U,&[])?])?])?)?;
return Ok(c.wait(c.method(this,S("readStatusDirect"),&[])?)?);
}
Ok(U)
}
// ZaunkoenigHidClient_factoryReset @ 73
fn v_ZaunkoenigHidClient_factoryReset_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_73,true,Some(this),&[])])?)?);
}
Ok(U)
}
// callback @ 81
fn v_callback_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_change_75=caps[0];


{
let v_current_77=Cell::new(U);
let v_wanted_78=Cell::new(U);
let v_wantedWord_79=Cell::new(U);
let v_confirmed_80=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_current_77,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_wanted_78,c.call(c.val(v_change_75),U,&[v_current_77.get()])?);
store(&v_wantedWord_79,c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigEncodeConfigWord")?,U,&[v_wanted_78.get(),c.get(c.get(this,S("device"))?,S("productId"))?])?);
if c.truth(B(!c.eq(v_wantedWord_79.get(),c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigEncodeConfigWord")?,U,&[v_current_77.get(),c.get(c.get(this,S("device"))?,S("productId"))?])?))){{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_CONFIG_REPORT_ID")?,c.call(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"buffer")?,U,&[c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigBuildConfigPayload")?,U,&[v_wanted_78.get(),c.get(c.get(this,S("device"))?,S("productId"))?])?])?])?)?;
}}
store(&v_confirmed_80,c.wait(c.method(this,S("readConfig"),&[])?)?);
if c.truth(B(!c.eq(c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigEncodeConfigWord")?,U,&[v_confirmed_80.get(),c.get(c.get(this,S("device"))?,S("productId"))?])?,v_wantedWord_79.get()))){{

return Err(c.new_(c.global("Error"),&[S("The Zaunkoenig mouse did not retain the requested configuration.")])?);
}}
return Ok(v_confirmed_80.get());
}
Ok(U)
}
// ZaunkoenigHidClient_update @ 80
fn v_ZaunkoenigHidClient_update_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_change_75=c.slot(U);
c.assign(v_change_75,arg(args,0));
{

return Ok(c.wait(c.method(this,S("run"),&[c.func(v_callback_76,true,Some(this),&[v_change_75])])?)?);
}
Ok(U)
}
// ZaunkoenigHidClient_readStatusDirect @ 96
fn v_ZaunkoenigHidClient_readStatusDirect_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_82=Cell::new(U);
let v_config_83=Cell::new(U);
let v_definition_84=Cell::new(U);
store(&v_firmware_82,c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigDecodeVersionReport")?,U,&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_VERSION_REPORT_ID")?])?)?])?);
if c.truth(B(!c.truth(c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigFirmwareIsSupported")?,U,&[v_firmware_82.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Zaunkoenig firmware: "),{let left=v_firmware_82.get();if !c.truth(left){S("unknown")}else{left}},S(". parawizard new v0.8 is required.")])])?);
}}
store(&v_config_83,c.wait(c.method(this,S("readConfig"),&[])?)?);
store(&v_definition_84,c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigDevice")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
return Ok(c.obj(&[(S("brand"),S("Zaunkoenig")),
(S("name"),{let left='v_opt_85: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_85 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){c.concat(&[S("Zaunkoenig "),c.get(v_definition_84.get(),S("model"))?,S("")])}else{left}}),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),c.get(v_config_83.get(),S("dpi"))?),
(S("pollingRateHz"),c.get(v_config_83.get(),S("pollingRateHz"))?),
(S("supportedPollingRates"),c.list(&{let mut v_v_86=Vec::new();v_v_86.extend(c.items(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"POLLING_RATES")?)?);v_v_86})),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),c.concat(&[S("USB "),c.get(v_config_83.get(),S("usbSpeed"))?,S("-speed")])),
(S("liftOffDistance"),c.call(c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"lodName")?,U,&[c.get(v_config_83.get(),S("liftOffDistanceMm"))?])?),
(S("supportedLiftOffDistances"),c.method(c.get(v_definition_84.get(),S("liftOffDistancesMm"))?,S("map"),&[c.load("m_drivers_zaunkoenig_hid",super::m_drivers_zaunkoenig_hid::init,"lodName")?])?),
(S("angleSnapping"),c.get(v_config_83.get(),S("angleSnapping"))?),
(S("motionSync"),Null),
(S("rippleControl"),Null),
(S("usbSpeed"),c.get(v_config_83.get(),S("usbSpeed"))?),
(S("primaryButton"),c.get(v_config_83.get(),S("primaryButton"))?),
(S("firmware"),{if c.truth(v_firmware_82.get()){c.list(&[v_firmware_82.get()])}else{c.list(&[])}}),
(S("ui"),c.obj(&[(S("family"),S("zaunkoenig")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideMotionSync"),B(true)),
(S("hideRippleControl"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("pollingNote"),S("Full-speed is limited to 1,000 Hz; High-speed supports 1,000–8,000 Hz.")),
(S("defaultDisplayName"),c.concat(&[S("Zaunkoenig "),c.get(v_definition_84.get(),S("model"))?,S("")]))]))]));
}
Ok(U)
}
// ZaunkoenigHidClient_readConfig @ 135
fn v_ZaunkoenigHidClient_readConfig_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"zaunkoenigDecodeConfigReport")?,U,&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_zaunkoenig_index",super::m_zaunkoenig_index::init,"ZAUNKOENIG_CONFIG_REPORT_ID")?])?)?,c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// callback @ 140
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 140
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// ZaunkoenigHidClient_run @ 138
fn v_ZaunkoenigHidClient_run_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_89=Cell::new(U);
store(&v_operation_89,arg(args,0));
{
let v_result_90=Cell::new(U);
store(&v_result_90,c.method(c.get(this,S("queue"))?,S("then"),&[v_operation_89.get(),v_operation_89.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_90.get(),S("then"),&[c.func(v_callback_91,false,Some(this),&[]),c.func(v_callback_92,false,Some(this),&[])])?)?};
return Ok(c.wait(v_result_90.get())?);
}
Ok(U)
}
// ZaunkoenigHidClient_fields @ 0
fn v_ZaunkoenigHidClient_fields_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
