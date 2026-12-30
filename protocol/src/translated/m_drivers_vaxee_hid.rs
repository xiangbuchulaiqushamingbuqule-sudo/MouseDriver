// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/vaxee/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_vaxee_hid","assertDpi",c.func(v_assertDpi_1,false,None,&[]));
c.define("m_drivers_vaxee_hid","assertStage",c.func(v_assertStage_3,false,None,&[]));
c.define("m_drivers_vaxee_hid","hasControlCollection",c.func(v_hasControlCollection_5,false,None,&[]));
c.define("m_drivers_vaxee_hid","PRODUCT_IDS",c.new_(c.global("Set"),&[c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_PRODUCT_IDS")?])?);
c.define("m_drivers_vaxee_hid","PAUSE_MS",D(100.0));
c.define("m_drivers_vaxee_hid","READ_ATTEMPTS",D(3.0));
c.define("m_drivers_vaxee_hid","RETRY_MS",D(150.0));
c.define("m_drivers_vaxee_hid","DEBOUNCE_MS",c.list(&[D(2.0),D(3.0),D(4.0),D(8.0),D(0.0)]));
c.define("m_drivers_vaxee_hid","TWO_BYTE_TRACKING_IDS",c.new_(c.global("Set"),&[c.list(&[D(8194.0),D(4116.0),D(4117.0)])])?);
c.define("m_drivers_vaxee_hid","VaxeeHidClient",{let class=c.class("VaxeeHidClient",U,c.func(v_VaxeeHidClient_fields_152,false,None,&[]),c.func(v_VaxeeHidClient_constructor_11,false,None,&[]),&[(true,false,"isSupported",c.func(v_VaxeeHidClient_isSupported_13,false,None,&[])),
(false,true,"pollIntervalMs",c.func(v_VaxeeHidClient_pollIntervalMs_15,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_VaxeeHidClient_getDpiOptions_16,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_VaxeeHidClient_getDebounceOptions_20,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_VaxeeHidClient_getSupportedPollingRates_25,false,None,&[])),
(false,false,"open",c.func(v_VaxeeHidClient_open_26,true,None,&[])),
(false,false,"close",c.func(v_VaxeeHidClient_close_27,true,None,&[])),
(false,false,"startNotifications",c.func(v_VaxeeHidClient_startNotifications_28,true,None,&[])),
(false,false,"readStatus",c.func(v_VaxeeHidClient_readStatus_30,true,None,&[])),
(false,false,"setDpi",c.func(v_VaxeeHidClient_setDpi_64,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_VaxeeHidClient_setDpiStageValue_68,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_VaxeeHidClient_setActiveDpiStage_72,true,None,&[])),
(false,false,"setPollingRate",c.func(v_VaxeeHidClient_setPollingRate_76,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_VaxeeHidClient_setDebounceTime_81,true,None,&[])),
(false,false,"setMotionSync",c.func(v_VaxeeHidClient_setMotionSync_86,true,None,&[])),
(false,false,"setPerformanceMode",c.func(v_VaxeeHidClient_setPerformanceMode_91,true,None,&[])),
(false,false,"setTrackingTrajectory",c.func(v_VaxeeHidClient_setTrackingTrajectory_97,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_VaxeeHidClient_setLiftOffDistance_102,true,None,&[])),
(false,false,"usesTwoByteTracking",c.func(v_VaxeeHidClient_usesTwoByteTracking_107,false,None,&[])),
(false,false,"readTracking",c.func(v_VaxeeHidClient_readTracking_108,true,None,&[])),
(false,false,"writeTracking",c.func(v_VaxeeHidClient_writeTracking_113,true,None,&[])),
(false,false,"writeDpiStage",c.func(v_VaxeeHidClient_writeDpiStage_117,true,None,&[])),
(false,false,"exchange",c.func(v_VaxeeHidClient_exchange_125,true,None,&[])),
(false,false,"write",c.func(v_VaxeeHidClient_write_141,true,None,&[])),
(false,false,"run",c.func(v_VaxeeHidClient_run_147,true,None,&[]))]);class});
Ok(U)
}
// assertDpi @ 8
fn v_assertDpi_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_2=Cell::new(U);
store(&v_dpi_2,arg(args,0));
{

if c.truth({let left={let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dpi_2.get()])?));if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_2.get(),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MAX")?)>0.0)}else{left}};if !c.truth(left){B(!c.eq(D(c.num(v_dpi_2.get())%c.num(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STEP")?)),D(0.0)))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("VAXEE DPI must be "),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MIN")?,S("–"),c.method(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MAX")?,S("toLocaleString"),&[S("en-US")])?,S(" in steps of "),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STEP")?,S(".")])])?);
}}
}
Ok(U)
}
// assertStage @ 13
fn v_assertStage_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_4=Cell::new(U);
store(&v_stage_4,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_4.get()])?));if !c.truth(left){B(c.cmp(v_stage_4.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_4.get(),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STAGE_COUNT")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("VAXEE DPI stage must be between 0 and "),D(c.num(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STAGE_COUNT")?)-c.num(D(1.0))),S(".")])])?);
}}
}
Ok(U)
}
// callback @ 20
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_10=Cell::new(U);
store(&v_report_10,arg(args,0));
Ok(B(c.eq(c.get(v_report_10.get(),S("reportId"))?,c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_REPORT_ID")?)))
}
// callback @ 19
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_8=Cell::new(U);
store(&v_collection_8,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(v_collection_8.get(),S("usagePage"))?,c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_8.get(),S("usage"))?,c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_USAGE")?))}else{left}};if c.truth(left){c.method(c.get(v_collection_8.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"hasControlCollection")?,U,&[c.get(v_collection_8.get(),S("children"))?])?}else{left}})
}
// hasControlCollection @ 18
fn v_hasControlCollection_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_6=Cell::new(U);
store(&v_collections_6,arg(args,0));
{

return Ok(c.method(v_collections_6.get(),S("some"),&[c.func(v_callback_7,false,Some(this),&[])])?);
}
Ok(U)
}
// VaxeeHidClient_constructor @ 27
fn v_VaxeeHidClient_constructor_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_12.get())?};
}
Ok(U)
}
// VaxeeHidClient_isSupported @ 28
fn v_VaxeeHidClient_isSupported_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_14=Cell::new(U);
store(&v_device_14,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_14.get(),S("vendorId"))?,c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"PRODUCT_IDS")?,S("has"),&[c.get(v_device_14.get(),S("productId"))?])?}else{left}};if c.truth(left){c.call(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"hasControlCollection")?,U,&[c.get(v_device_14.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// VaxeeHidClient_pollIntervalMs @ 33
fn v_VaxeeHidClient_pollIntervalMs_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(30000.0));
}
Ok(U)
}
// callback @ 37
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___18=Cell::new(U);
let v_index_19=Cell::new(U);
store(&v___18,arg(args,0));
store(&v_index_19,arg(args,1));
Ok(c.add(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MIN")?,D(c.num(v_index_19.get())*c.num(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STEP")?))))
}
// VaxeeHidClient_getDpiOptions @ 34
fn v_VaxeeHidClient_getDpiOptions_16(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(D(c.num(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MAX")?)-c.num(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MIN")?)))/c.num(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STEP")?)),D(1.0)))]),c.func(v_callback_17,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 41
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_22=Cell::new(U);
let v_b_23=Cell::new(U);
store(&v_a_22,arg(args,0));
store(&v_b_23,arg(args,1));
Ok(D(c.num(v_a_22.get())-c.num(v_b_23.get())))
}
// VaxeeHidClient_getDebounceOptions @ 39
fn v_VaxeeHidClient_getDebounceOptions_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.list(&{let mut v_v_24=Vec::new();v_v_24.extend(c.items(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"DEBOUNCE_MS")?)?);v_v_24}),S("sort"),&[c.func(v_callback_21,false,Some(this),&[])])?);
}
Ok(U)
}
// VaxeeHidClient_getSupportedPollingRates @ 43
fn v_VaxeeHidClient_getSupportedPollingRates_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(c.list(&[D(4098.0),D(8193.0),D(8194.0)]),S("includes"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?){c.list(&[D(500.0),D(1000.0),D(2000.0),D(4000.0)])}else{c.list(&[D(500.0),D(1000.0)])}});
}
Ok(U)
}
// VaxeeHidClient_open @ 48
fn v_VaxeeHidClient_open_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"VaxeeHidClient")?,S("isSupported"),&[c.get(this,S("device"))?])?))){return Err(c.new_(c.global("Error"),&[S("VAXEE configuration collection is unavailable.")])?);}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// VaxeeHidClient_close @ 54
fn v_VaxeeHidClient_close_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// VaxeeHidClient_startNotifications @ 56
fn v_VaxeeHidClient_startNotifications_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v__onChange_29=Cell::new(U);
store(&v__onChange_29,arg(args,0));
{

return Ok(B(false));
}
Ok(U)
}
// callback @ 68
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_50=caps[0];
let v_data_53=Cell::new(U);
store(&v_data_53,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_data_53.get(),D(0.0))?,c.val(v_stage_50)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE DPI stage "),c.get(v_data_53.get(),D(0.0))?,S(".")])])?);}
}
Ok(U)
}
// callback @ 82
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 82
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_55=Cell::new(U);
store(&v_read_55,arg(args,0));
Ok(c.method(c.call(v_read_55.get(),U,&[])?,S("catch"),&[c.func(v_callback_56,false,Some(this),&[])])?)
}
// callback @ 83
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_index_58=Cell::new(U);
store(&v_index_58,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("debounce"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth({let left=B(c.cmp(v_index_58.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_index_58.get(),c.get(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"DEBOUNCE_MS")?,S("length"))?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE debounce index "),v_index_58.get(),S(".")])])?);}
return Ok(c.get(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"DEBOUNCE_MS")?,D(c.num(v_index_58.get())-c.num(D(1.0))))?);
}
Ok(U)
}
// callback @ 89
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readTracking"),&[])?)
}
// callback @ 90
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_code_61=Cell::new(U);
store(&v_code_61,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("trajectory"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth(B(c.cmp(v_code_61.get(),D(1.0))>0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE trajectory code "),v_code_61.get(),S(".")])])?);}
return Ok({if c.truth(B(c.eq(v_code_61.get(),D(0.0)))){S("Smooth")}else{S("Stable")}});
}
Ok(U)
}
// callback @ 58
fn v_callback_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_receiver_32=Cell::new(U);
let v_model_33=Cell::new(U);
let v_mousePid_34=Cell::new(U);
let v_activeStage_35=Cell::new(U);
let v_dpiStages_36=Cell::new(U);
let v_activeDpiStage_37=Cell::new(U);
let v_dpi_38=Cell::new(U);
let v_pollingRateHz_39=Cell::new(U);
let v_lodCode_40=Cell::new(U);
let v_batterySteps_41=Cell::new(U);
let v_charging_42=Cell::new(U);
let v_optional_43=Cell::new(U);
let v_debounceMs_44=Cell::new(U);
let v_tracking_45=Cell::new(U);
let v_trackingTrajectory_46=Cell::new(U);
let v_firmware_47=Cell::new(U);
let v_firmwareString_48=Cell::new(U);
store(&v_receiver_32,c.method(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_RECEIVER_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
store(&v_model_33,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("mousePid"))?,D(2.0),c.list(&[]),D(2.0)])?)?);
store(&v_mousePid_34,D((c.int(c.get(v_model_33.get(),D(0.0))?)|c.int(D((c.int(c.get(v_model_33.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
store(&v_activeStage_35,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiStage"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth({let left=B(c.cmp(v_activeStage_35.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_activeStage_35.get(),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE DPI stage "),v_activeStage_35.get(),S(".")])])?);
}}
store(&v_dpiStages_36,c.list(&[]));
{let v_stage_50=c.slot(U);c.assign(v_stage_50,D(1.0));'v_loop_49: while c.truth(B(c.cmp(c.val(v_stage_50),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STAGE_COUNT")?)<=0.0)){c.step()?;'v_loop_49_next: {{
let v_reply_51=Cell::new(U);
store(&v_reply_51,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiValue"))?,D(3.0),c.list(&[c.val(v_stage_50)]),D(3.0),c.func(v_callback_52,false,Some(this),&[v_stage_50])])?)?);
let _=c.method(v_dpiStages_36.get(),S("push"),&[D((c.int(c.get(v_reply_51.get(),D(1.0))?)|c.int(D((c.int(c.get(v_reply_51.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64)])?;
}}let _={let old=c.val(v_stage_50);let new=c.add(old,D(1.0));c.assign(v_stage_50,new);new};}}
store(&v_activeDpiStage_37,D(c.num(v_activeStage_35.get())-c.num(D(1.0))));
store(&v_dpi_38,c.get(v_dpiStages_36.get(),v_activeDpiStage_37.get())?);
store(&v_pollingRateHz_39,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeePollingRate")?,U,&[c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("polling"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?])?);
store(&v_lodCode_40,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("lod"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth({let left=B(!c.eq(v_lodCode_40.get(),D(1.0)));if c.truth(left){B(!c.eq(v_lodCode_40.get(),D(2.0)))}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE LOD code "),v_lodCode_40.get(),S(".")])])?);}
store(&v_batterySteps_41,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("battery"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
store(&v_charging_42,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("charging"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
store(&v_optional_43,c.func(v_callback_54,false,Some(this),&[]));
store(&v_debounceMs_44,c.wait(c.call(v_optional_43.get(),U,&[c.func(v_callback_57,true,Some(this),&[])])?)?);
store(&v_tracking_45,c.wait(c.call(v_optional_43.get(),U,&[c.func(v_callback_59,false,Some(this),&[])])?)?);
store(&v_trackingTrajectory_46,c.wait(c.call(v_optional_43.get(),U,&[c.func(v_callback_60,true,Some(this),&[])])?)?);
store(&v_firmware_47,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("firmware"))?,D(2.0),c.list(&[]),D(2.0)])?)?);
store(&v_firmwareString_48,c.method(D((c.int(c.get(v_firmware_47.get(),D(0.0))?)|c.int(D((c.int(c.get(v_firmware_47.get(),D(1.0))?)<<(c.int(D(8.0))&31))as f64)))as f64),S("toString"),&[D(16.0)])?);
return Ok(c.obj(&[(S("brand"),S("VAXEE")),
(S("name"),{if c.truth(c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_MOUSE_NAMES")?,v_mousePid_34.get())?){c.concat(&[S("VAXEE "),c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_MOUSE_NAMES")?,v_mousePid_34.get())?,S("")])}else{{let left=c.get(c.get(this,S("device"))?,S("productName"))?;if !c.truth(left){S("VAXEE mouse")}else{left}}}}),
(S("batteryPercent"),{if c.truth(B(c.cmp(v_batterySteps_41.get(),D(20.0))<=0.0)){D(c.num(v_batterySteps_41.get())*c.num(D(5.0)))}else{Null}}),
(S("batteryState"),{if c.truth(v_charging_42.get()){S("Charging")}else{S("Discharging")}}),
(S("dpi"),v_dpi_38.get()),
(S("dpiStages"),v_dpiStages_36.get()),
(S("activeDpiStage"),v_activeDpiStage_37.get()),
(S("pollingRateHz"),v_pollingRateHz_39.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("debounceMs"),v_debounceMs_44.get()),
(S("motionSync"),{let left='v_opt_62: {c.get({let optional=v_tracking_45.get();if optional.nil(){break 'v_opt_62 U;}optional},S("motionSync"))?};if left.nil(){Null}else{left}}),
(S("performanceMode"),{let left='v_opt_63: {c.get({let optional=v_tracking_45.get();if optional.nil(){break 'v_opt_63 U;}optional},S("performanceMode"))?};if left.nil(){Null}else{left}}),
(S("trackingTrajectory"),v_trackingTrajectory_46.get()),
(S("activeProfile"),Null),
(S("connectionType"),{if c.truth(v_receiver_32.get()){S("Wireless")}else{S("Wired")}}),
(S("connectionDetail"),{if c.truth(v_receiver_32.get()){S("2.4 GHz receiver")}else{S("USB")}}),
(S("liftOffDistance"),{if c.truth(B(c.eq(v_lodCode_40.get(),D(1.0)))){S("Low")}else{S("High")}}),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("firmware"),c.list(&[v_firmwareString_48.get()])),
(S("ui"),c.obj(&[(S("family"),S("vaxee")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideAngleSnapping"),B(true)),
(S("hideRippleControl"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("defaultDisplayName"),S("VAXEE mouse")),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STAGE_COUNT")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MIN")?),
(S("maxDpi"),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_MAX")?),
(S("stepDpi"),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STEP")?)]))]))]));
}
Ok(U)
}
// VaxeeHidClient_readStatus @ 57
fn v_VaxeeHidClient_readStatus_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_31,true,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 139
fn v_callback_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_65=caps[0];


{
let v_stage_67=Cell::new(U);
store(&v_stage_67,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiStage"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth({let left=B(c.cmp(v_stage_67.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_stage_67.get(),c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_DPI_STAGE_COUNT")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE DPI stage "),v_stage_67.get(),S(".")])])?);}
return Ok(c.method(this,S("writeDpiStage"),&[D(c.num(v_stage_67.get())-c.num(D(1.0))),c.val(v_dpi_65)])?);
}
Ok(U)
}
// VaxeeHidClient_setDpi @ 137
fn v_VaxeeHidClient_setDpi_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_65=c.slot(U);
c.assign(v_dpi_65,arg(args,0));
{

let _=c.call(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"assertDpi")?,U,&[c.val(v_dpi_65)])?;
return Ok(c.method(this,S("run"),&[c.func(v_callback_66,true,Some(this),&[v_dpi_65])])?);
}
Ok(U)
}
// callback @ 149
fn v_callback_71(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_69=caps[0];
let v_dpi_70=caps[1];


Ok(c.method(this,S("writeDpiStage"),&[c.val(v_stage_69),c.val(v_dpi_70)])?)
}
// VaxeeHidClient_setDpiStageValue @ 146
fn v_VaxeeHidClient_setDpiStageValue_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_69=c.slot(U);
let v_dpi_70=c.slot(U);
c.assign(v_stage_69,arg(args,0));
c.assign(v_dpi_70,arg(args,1));
{

let _=c.call(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"assertStage")?,U,&[c.val(v_stage_69)])?;
let _=c.call(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"assertDpi")?,U,&[c.val(v_dpi_70)])?;
return Ok(c.method(this,S("run"),&[c.func(v_callback_71,false,Some(this),&[v_stage_69,v_dpi_70])])?);
}
Ok(U)
}
// callback @ 153
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_73=caps[0];


{
let v_confirmed_75=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiStage"))?,D(1.0),c.list(&[c.add(c.val(v_stage_73),D(1.0))])])?)?;
store(&v_confirmed_75,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiStage"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_75.get(),c.add(c.val(v_stage_73),D(1.0))))){return Err(c.new_(c.global("Error"),&[S("VAXEE DPI stage write did not persist.")])?);}
return Ok(c.val(v_stage_73));
}
Ok(U)
}
// VaxeeHidClient_setActiveDpiStage @ 151
fn v_VaxeeHidClient_setActiveDpiStage_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_73=c.slot(U);
c.assign(v_stage_73,arg(args,0));
{

let _=c.call(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"assertStage")?,U,&[c.val(v_stage_73)])?;
return Ok(c.method(this,S("run"),&[c.func(v_callback_74,true,Some(this),&[v_stage_73])])?);
}
Ok(U)
}
// callback @ 164
fn v_callback_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_rate_77=caps[0];


{
let v_confirmed_79=Cell::new(U);
if c.truth(B(c.cmp(c.val(v_rate_77),D(1000.0))>0.0)){{
let v_tracking_80=Cell::new(U);
store(&v_tracking_80,c.wait(c.method(this,S("readTracking"),&[])?)?);
if c.truth(B(!c.truth(c.get(v_tracking_80.get(),S("performanceMode"))?))){{

return Err(c.new_(c.global("Error"),&[S("VAXEE standard mode is limited to 1,000 Hz.")])?);
}}
}}
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("polling"))?,D(1.0),c.list(&[c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeePollingCode")?,U,&[c.val(v_rate_77)])?])])?)?;
store(&v_confirmed_79,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeePollingRate")?,U,&[c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("polling"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?])?);
if c.truth(B(!c.eq(v_confirmed_79.get(),c.val(v_rate_77)))){return Err(c.new_(c.global("Error"),&[S("VAXEE polling-rate write did not persist.")])?);}
return Ok(v_confirmed_79.get());
}
Ok(U)
}
// VaxeeHidClient_setPollingRate @ 161
fn v_VaxeeHidClient_setPollingRate_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_77=c.slot(U);
c.assign(v_rate_77,arg(args,0));
{

if c.truth(B(!c.truth(c.method(c.method(this,S("getSupportedPollingRates"),&[])?,S("includes"),&[c.val(v_rate_77)])?))){return Err(c.new_(c.global("RangeError"),&[S("Unsupported polling rate for this VAXEE connection.")])?);}
return Ok(c.method(this,S("run"),&[c.func(v_callback_78,true,Some(this),&[v_rate_77])])?);
}
Ok(U)
}
// callback @ 182
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_83=caps[0];
let v_ms_82=caps[1];


{
let v_confirmed_85=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("debounce"))?,D(1.0),c.list(&[c.add(c.val(v_index_83),D(1.0))])])?)?;
store(&v_confirmed_85,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("debounce"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_85.get(),c.add(c.val(v_index_83),D(1.0))))){return Err(c.new_(c.global("Error"),&[S("VAXEE click latency write did not persist.")])?);}
return Ok(c.val(v_ms_82));
}
Ok(U)
}
// VaxeeHidClient_setDebounceTime @ 178
fn v_VaxeeHidClient_setDebounceTime_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_82=c.slot(U);
c.assign(v_ms_82,arg(args,0));
{
let v_index_83=c.slot(U);
c.assign(v_index_83,c.method(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"DEBOUNCE_MS")?,S("indexOf"),&[c.val(v_ms_82)])?);
if c.truth(B(c.cmp(c.val(v_index_83),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[S("VAXEE click latency must be 0, 2, 3, 4, or 8 ms.")])?);}
return Ok(c.method(this,S("run"),&[c.func(v_callback_84,true,Some(this),&[v_index_83,v_ms_82])])?);
}
Ok(U)
}
// callback @ 191
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_87=caps[0];


{
let v_current_89=Cell::new(U);
let v_confirmed_90=Cell::new(U);
store(&v_current_89,c.wait(c.method(this,S("readTracking"),&[])?)?);
let _=c.wait(c.method(this,S("writeTracking"),&[c.get(v_current_89.get(),S("performanceMode"))?,c.val(v_enabled_87)])?)?;
store(&v_confirmed_90,c.wait(c.method(this,S("readTracking"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_90.get(),S("motionSync"))?,c.val(v_enabled_87)))){return Err(c.new_(c.global("Error"),&[S("VAXEE Motion Sync write did not persist.")])?);}
return Ok(c.val(v_enabled_87));
}
Ok(U)
}
// VaxeeHidClient_setMotionSync @ 190
fn v_VaxeeHidClient_setMotionSync_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_87=c.slot(U);
c.assign(v_enabled_87,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_88,true,Some(this),&[v_enabled_87])])?);
}
Ok(U)
}
// callback @ 204
fn v_callback_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_92=caps[0];


{
let v_current_94=Cell::new(U);
let v_confirmed_95=Cell::new(U);
if c.truth(B(!c.truth(c.val(v_enabled_92)))){{
let v_rate_96=Cell::new(U);
store(&v_rate_96,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeePollingRate")?,U,&[c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("polling"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?])?);
if c.truth(B(c.cmp(v_rate_96.get(),D(1000.0))>0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("VAXEE Standard tracking mode is limited to 1,000 Hz. Lower the polling rate first (current: "),c.method(v_rate_96.get(),S("toLocaleString"),&[S("en-US")])?,S(" Hz).")])])?);
}}
}}
store(&v_current_94,c.wait(c.method(this,S("readTracking"),&[])?)?);
let _=c.wait(c.method(this,S("writeTracking"),&[c.val(v_enabled_92),c.get(v_current_94.get(),S("motionSync"))?])?)?;
store(&v_confirmed_95,c.wait(c.method(this,S("readTracking"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_95.get(),S("performanceMode"))?,c.val(v_enabled_92)))){return Err(c.new_(c.global("Error"),&[S("VAXEE tracking mode write did not persist.")])?);}
return Ok(c.val(v_enabled_92));
}
Ok(U)
}
// VaxeeHidClient_setPerformanceMode @ 200
fn v_VaxeeHidClient_setPerformanceMode_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_92=c.slot(U);
c.assign(v_enabled_92,arg(args,0));
{

if c.truth({let left=B(!c.truth(c.val(v_enabled_92)));if c.truth(left){B(!c.truth(c.method(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_RECEIVER_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("VAXEE Standard tracking mode is unavailable over USB.")])?);
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_93,true,Some(this),&[v_enabled_92])])?);
}
Ok(U)
}
// callback @ 223
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_98=caps[0];


{
let v_code_100=Cell::new(U);
let v_confirmed_101=Cell::new(U);
store(&v_code_100,{if c.truth(B(c.eq(c.val(v_value_98),S("Smooth")))){D(0.0)}else{D(1.0)}});
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("trajectory"))?,D(1.0),c.list(&[v_code_100.get()])])?)?;
store(&v_confirmed_101,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("trajectory"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_101.get(),v_code_100.get()))){return Err(c.new_(c.global("Error"),&[S("VAXEE trajectory write did not persist.")])?);}
return Ok(c.val(v_value_98));
}
Ok(U)
}
// VaxeeHidClient_setTrackingTrajectory @ 219
fn v_VaxeeHidClient_setTrackingTrajectory_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_98=c.slot(U);
c.assign(v_value_98,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.val(v_value_98),S("Smooth")));if c.truth(left){B(!c.eq(c.val(v_value_98),S("Stable")))}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[S("VAXEE trajectory must be Smooth or Stable.")])?);
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_99,true,Some(this),&[v_value_98])])?);
}
Ok(U)
}
// callback @ 235
fn v_callback_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_103=caps[0];


{
let v_code_105=Cell::new(U);
let v_confirmed_106=Cell::new(U);
store(&v_code_105,{if c.truth(B(c.eq(c.val(v_value_103),S("Low")))){D(1.0)}else{D(2.0)}});
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("lod"))?,D(1.0),c.list(&[v_code_105.get()])])?)?;
store(&v_confirmed_106,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("lod"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth(B(!c.eq(v_confirmed_106.get(),v_code_105.get()))){return Err(c.new_(c.global("Error"),&[S("VAXEE LOD write did not persist.")])?);}
return Ok(c.val(v_value_103));
}
Ok(U)
}
// VaxeeHidClient_setLiftOffDistance @ 232
fn v_VaxeeHidClient_setLiftOffDistance_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_103=c.slot(U);
c.assign(v_value_103,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.val(v_value_103),S("Low")));if c.truth(left){B(!c.eq(c.val(v_value_103),S("High")))}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("VAXEE supports Low or High LOD.")])?);}
return Ok(c.method(this,S("run"),&[c.func(v_callback_104,true,Some(this),&[v_value_103])])?);
}
Ok(U)
}
// VaxeeHidClient_usesTwoByteTracking @ 244
fn v_VaxeeHidClient_usesTwoByteTracking_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"TWO_BYTE_TRACKING_IDS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
}
Ok(U)
}
// VaxeeHidClient_readTracking @ 247
fn v_VaxeeHidClient_readTracking_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_combined_109=Cell::new(U);
if c.truth(c.method(this,S("usesTwoByteTracking"),&[])?){{
let v_data_110=Cell::new(U);
let v_mode_111=Cell::new(U);
let v_motion_112=Cell::new(U);
store(&v_data_110,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("tracking"))?,D(2.0),c.list(&[]),D(2.0)])?)?);
store(&v_mode_111,c.get(v_data_110.get(),D(0.0))?);
store(&v_motion_112,c.get(v_data_110.get(),D(1.0))?);
if c.truth({let left=B(c.cmp(v_mode_111.get(),D(1.0))>0.0);if !c.truth(left){B(c.cmp(v_motion_112.get(),D(1.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE tracking mode "),v_mode_111.get(),S("/"),v_motion_112.get(),S(".")])])?);}
return Ok(c.obj(&[(S("performanceMode"),B(c.eq(v_mode_111.get(),D(1.0)))),
(S("motionSync"),B(c.eq(v_motion_112.get(),D(1.0))))]));
}}
store(&v_combined_109,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("tracking"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth({let left=B(c.cmp(v_combined_109.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_combined_109.get(),D(4.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE tracking mode "),v_combined_109.get(),S(".")])])?);}
return Ok(c.obj(&[(S("performanceMode"),{let left=B(c.eq(v_combined_109.get(),D(1.0)));if !c.truth(left){B(c.eq(v_combined_109.get(),D(3.0)))}else{left}}),
(S("motionSync"),{let left=B(c.eq(v_combined_109.get(),D(3.0)));if !c.truth(left){B(c.eq(v_combined_109.get(),D(4.0)))}else{left}})]));
}
Ok(U)
}
// VaxeeHidClient_writeTracking @ 264
fn v_VaxeeHidClient_writeTracking_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_performanceMode_114=Cell::new(U);
let v_motionSync_115=Cell::new(U);
store(&v_performanceMode_114,arg(args,0));
store(&v_motionSync_115,arg(args,1));
{
let v_combined_116=Cell::new(U);
if c.truth(c.method(this,S("usesTwoByteTracking"),&[])?){{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("tracking"))?,D(2.0),c.list(&[{if c.truth(v_performanceMode_114.get()){D(1.0)}else{D(0.0)}},{if c.truth(v_motionSync_115.get()){D(1.0)}else{D(0.0)}}])])?)?;
return Ok(U);
}}
store(&v_combined_116,c.add({if c.truth(v_performanceMode_114.get()){D(1.0)}else{D(2.0)}},{if c.truth(v_motionSync_115.get()){D(2.0)}else{D(0.0)}}));
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("tracking"))?,D(1.0),c.list(&[v_combined_116.get()])])?)?;
}
Ok(U)
}
// callback @ 280
fn v_callback_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_118=caps[0];
let v_data_124=Cell::new(U);
store(&v_data_124,arg(args,0));
{

if c.truth(B(!c.eq(c.get(v_data_124.get(),D(0.0))?,c.add(c.val(v_stage_118),D(1.0))))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Invalid VAXEE DPI stage "),c.get(v_data_124.get(),D(0.0))?,S(".")])])?);}
}
Ok(U)
}
// VaxeeHidClient_writeDpiStage @ 272
fn v_VaxeeHidClient_writeDpiStage_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_118=c.slot(U);
let v_dpi_119=Cell::new(U);
c.assign(v_stage_118,arg(args,0));
store(&v_dpi_119,arg(args,1));
{
let v_active_120=Cell::new(U);
let v_reply_121=Cell::new(U);
let v_confirmed_122=Cell::new(U);
let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiValue"))?,D(3.0),c.list(&[c.add(c.val(v_stage_118),D(1.0)),D((c.int(v_dpi_119.get())&c.int(D(255.0)))as f64),D((c.int(v_dpi_119.get())>>(c.int(D(8.0))&31))as f64)])])?)?;
store(&v_active_120,c.get(c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiStage"))?,D(1.0),c.list(&[]),D(1.0)])?)?,D(0.0))?);
if c.truth(B(c.eq(v_active_120.get(),c.add(c.val(v_stage_118),D(1.0))))){{

let _=c.wait(c.method(this,S("write"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiStage"))?,D(1.0),c.list(&[c.add(c.val(v_stage_118),D(1.0))])])?)?;
}}
store(&v_reply_121,c.wait(c.method(this,S("exchange"),&[c.get(c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_COMMAND")?,S("dpiValue"))?,D(3.0),c.list(&[c.add(c.val(v_stage_118),D(1.0))]),D(3.0),c.func(v_callback_123,false,Some(this),&[v_stage_118])])?)?);
store(&v_confirmed_122,D((c.int(c.get(v_reply_121.get(),D(1.0))?)|c.int(D((c.int(c.get(v_reply_121.get(),D(2.0))?)<<(c.int(D(8.0))&31))as f64)))as f64));
if c.truth(B(!c.eq(v_confirmed_122.get(),v_dpi_119.get()))){return Err(c.new_(c.global("Error"),&[S("VAXEE DPI write did not persist.")])?);}
return Ok(v_confirmed_122.get());
}
Ok(U)
}
// callback @ 294
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_135=Cell::new(U);
store(&v_resolve_135,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_135.get(),c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"PAUSE_MS")?])?)
}
// callback @ 303
fn v_callback_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_140=Cell::new(U);
store(&v_resolve_140,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_140.get(),c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"RETRY_MS")?])?)
}
// VaxeeHidClient_exchange @ 289
fn v_VaxeeHidClient_exchange_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_126=Cell::new(U);
let v_length_127=Cell::new(U);
let v_values_128=Cell::new(U);
let v_responseLength_129=Cell::new(U);
let v_validate_130=Cell::new(U);
store(&v_command_126,arg(args,0));
store(&v_length_127,arg(args,1));
store(&v_values_128,arg(args,2));
store(&v_responseLength_129,arg(args,3));
store(&v_validate_130,arg(args,4));
{
let v_lastError_131=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_lastError_131,U);
{let v_attempt_133=Cell::new(U);store(&v_attempt_133,D(0.0));'v_loop_132: while c.truth(B(c.cmp(v_attempt_133.get(),c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"READ_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_132_next: {{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_REPORT_ID")?,c.get(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeeRequest")?,U,&[v_command_126.get(),v_length_127.get(),v_values_128.get()])?])?,S("buffer"))?])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_134,false,Some(this),&[])])?)?;
{let result=match (||->Result<Flow,V>{{
let v_data_136=Cell::new(U);
store(&v_data_136,c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeeReplyData")?,U,&[c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_REPORT_ID")?])?)?,v_command_126.get(),v_responseLength_129.get()])?);
let _='v_opt_137: {c.call({let optional=v_validate_130.get();if optional.nil(){break 'v_opt_137 U;}optional},U,&[v_data_136.get()])?};
return Ok(Flow::Return(v_data_136.get()));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_138=Cell::new(U);store(&v_error_138,caught);{

let _={store(&v_lastError_131,v_error_138.get())};
if c.truth(B(c.cmp(c.add(v_attempt_133.get(),D(1.0)),c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"READ_ATTEMPTS")?)<0.0)){{

let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_139,false,Some(this),&[])])?)?;
}}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_132;},Flow::Continue=>{break 'v_loop_132_next;}}}
}}let _={let old=v_attempt_133.get();let new=c.add(old,D(1.0));store(&v_attempt_133,new);new};}}
return Err(v_lastError_131.get());
}
Ok(U)
}
// callback @ 312
fn v_callback_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_146=Cell::new(U);
store(&v_resolve_146,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_146.get(),c.load("m_drivers_vaxee_hid",super::m_drivers_vaxee_hid::init,"PAUSE_MS")?])?)
}
// VaxeeHidClient_write @ 309
fn v_VaxeeHidClient_write_141(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_142=Cell::new(U);
let v_length_143=Cell::new(U);
let v_values_144=Cell::new(U);
store(&v_command_142,arg(args,0));
store(&v_length_143,arg(args,1));
store(&v_values_144,arg(args,2));
{

let _=c.wait(c.method(this,S("open"),&[])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_REPORT_ID")?,c.get(c.new_(c.global("Uint8Array"),&[c.call(c.load("m_vaxee_index",super::m_vaxee_index::init,"vaxeeRequest")?,U,&[v_command_142.get(),v_length_143.get(),v_values_144.get(),B(true)])?])?,S("buffer"))?])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_145,false,Some(this),&[])])?)?;
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_vaxee_index",super::m_vaxee_index::init,"VAXEE_REPORT_ID")?])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 324
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 324
fn v_callback_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// VaxeeHidClient_run @ 322
fn v_VaxeeHidClient_run_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_148=Cell::new(U);
store(&v_action_148,arg(args,0));
{
let v_result_149=Cell::new(U);
store(&v_result_149,c.method(c.get(this,S("queue"))?,S("then"),&[v_action_148.get(),v_action_148.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_149.get(),S("then"),&[c.func(v_callback_150,false,Some(this),&[]),c.func(v_callback_151,false,Some(this),&[])])?)?};
return Ok(v_result_149.get());
}
Ok(U)
}
// VaxeeHidClient_fields @ 0
fn v_VaxeeHidClient_fields_152(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
