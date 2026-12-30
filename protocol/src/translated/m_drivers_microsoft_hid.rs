// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/microsoft/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_microsoft_hid","MicrosoftHidClient",{let class=c.class("MicrosoftHidClient",U,c.func(v_MicrosoftHidClient_fields_92,false,None,&[]),c.func(v_MicrosoftHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_MicrosoftHidClient_isSupported_3,false,None,&[])),
(false,false,"getReadOffset",c.func(v_MicrosoftHidClient_getReadOffset_10,false,None,&[])),
(false,false,"isPro",c.func(v_MicrosoftHidClient_isPro_11,false,None,&[])),
(false,false,"getWriteLength",c.func(v_MicrosoftHidClient_getWriteLength_12,false,None,&[])),
(false,false,"open",c.func(v_MicrosoftHidClient_open_13,true,None,&[])),
(false,false,"close",c.func(v_MicrosoftHidClient_close_14,true,None,&[])),
(false,false,"readStatus",c.func(v_MicrosoftHidClient_readStatus_15,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_MicrosoftHidClient_getDpiOptions_21,false,None,&[])),
(false,false,"writeProperty",c.func(v_MicrosoftHidClient_writeProperty_28,true,None,&[])),
(false,false,"readProperty",c.func(v_MicrosoftHidClient_readProperty_37,true,None,&[])),
(false,false,"readDpi",c.func(v_MicrosoftHidClient_readDpi_62,true,None,&[])),
(false,false,"setDpi",c.func(v_MicrosoftHidClient_setDpi_65,true,None,&[])),
(false,false,"readColor",c.func(v_MicrosoftHidClient_readColor_69,true,None,&[])),
(false,false,"setLighting",c.func(v_MicrosoftHidClient_setLighting_74,true,None,&[])),
(false,false,"readPollingRate",c.func(v_MicrosoftHidClient_readPollingRate_80,true,None,&[])),
(false,false,"setPollingRate",c.func(v_MicrosoftHidClient_setPollingRate_83,true,None,&[])),
(false,false,"readLiftOffDistance",c.func(v_MicrosoftHidClient_readLiftOffDistance_86,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_MicrosoftHidClient_setLiftOffDistance_89,true,None,&[]))]);class});
Ok(U)
}
// MicrosoftHidClient_constructor @ 6
fn v_MicrosoftHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 16
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_expectedUsagePage_6=caps[0];
let v_expectedUsage_7=caps[1];
let v_c_9=Cell::new(U);
store(&v_c_9,arg(args,0));
Ok({let left=B(c.eq(c.get(v_c_9.get(),S("usagePage"))?,c.val(v_expectedUsagePage_6)));if c.truth(left){B(c.eq(c.get(v_c_9.get(),S("usage"))?,c.val(v_expectedUsage_7)))}else{left}})
}
// MicrosoftHidClient_isSupported @ 9
fn v_MicrosoftHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_isPro_5=Cell::new(U);
let v_expectedUsagePage_6=c.slot(U);
let v_expectedUsage_7=c.slot(U);
if c.truth({let left=B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("microsoft"))?));if !c.truth(left){B(!c.truth(c.method(c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_PRODUCTS")?,S("has"),&[c.get(v_device_4.get(),S("productId"))?])?))}else{left}}){{

return Ok(B(false));
}}
store(&v_isPro_5,B(c.eq(c.get(v_device_4.get(),S("productId"))?,c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_PRODUCT_PRO")?)));
c.assign(v_expectedUsagePage_6,{if c.truth(v_isPro_5.get()){c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_PRO_USAGE_PAGE")?}else{c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_CLASSIC_USAGE_PAGE")?}});
c.assign(v_expectedUsage_7,{if c.truth(v_isPro_5.get()){c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_PRO_USAGE")?}else{c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_CLASSIC_USAGE")?}});
return Ok(c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.func(v_callback_8,false,Some(this),&[v_expectedUsagePage_6,v_expectedUsage_7])])?);
}
Ok(U)
}
// MicrosoftHidClient_getReadOffset @ 18
fn v_MicrosoftHidClient_getReadOffset_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isPro"),&[])?){D(3.0)}else{D(4.0)}});
}
Ok(U)
}
// MicrosoftHidClient_isPro @ 21
fn v_MicrosoftHidClient_isPro_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_PRODUCT_PRO")?)));
}
Ok(U)
}
// MicrosoftHidClient_getWriteLength @ 24
fn v_MicrosoftHidClient_getWriteLength_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isPro"),&[])?){D(73.0)}else{D(32.0)}});
}
Ok(U)
}
// MicrosoftHidClient_open @ 27
fn v_MicrosoftHidClient_open_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.method(c.load("m_microsoft_index",super::m_microsoft_index::init,"MICROSOFT_PRODUCTS")?,S("has"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported Microsoft product ID: 0x"),c.method(c.get(c.get(this,S("device"))?,S("productId"))?,S("toString"),&[D(16.0)])?,S("")])])?);
}}
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// MicrosoftHidClient_close @ 34
fn v_MicrosoftHidClient_close_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// MicrosoftHidClient_readStatus @ 38
fn v_MicrosoftHidClient_readStatus_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_dpi_16=Cell::new(U);
let v_color_17=Cell::new(U);
let v_pollingRate_18=Cell::new(U);
let v_lod_19=Cell::new(U);
let v_status_20=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_dpi_16,c.wait(c.method(this,S("readDpi"),&[])?)?);
store(&v_color_17,{if c.truth(c.method(this,S("isPro"),&[])?){c.wait(c.method(this,S("readColor"),&[])?)?}else{Null}});
store(&v_pollingRate_18,{if c.truth(c.method(this,S("isPro"),&[])?){c.wait(c.method(this,S("readPollingRate"),&[])?)?}else{D(1000.0)}});
store(&v_lod_19,{if c.truth(c.method(this,S("isPro"),&[])?){c.wait(c.method(this,S("readLiftOffDistance"),&[])?)?}else{Null}});
store(&v_status_20,c.obj(&[(S("brand"),S("Microsoft")),
(S("name"),{if c.truth(c.method(this,S("isPro"),&[])?){S("Pro Intellimouse")}else{S("Classic Intellimouse")}}),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),v_dpi_16.get()),
(S("pollingRateHz"),v_pollingRate_18.get()),
(S("activeProfile"),Null),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),S("Wired USB")),
(S("firmware"),c.list(&[])),
(S("liftOffDistance"),v_lod_19.get()),
(S("supportedLiftOffDistances"),{if c.truth(c.method(this,S("isPro"),&[])?){c.list(&[S("Low"),S("High")])}else{U}}),
(S("supportedPollingRates"),{if c.truth(c.method(this,S("isPro"),&[])?){c.list(&[D(125.0),D(500.0),D(1000.0)])}else{U}}),
(S("ui"),c.obj(&[(S("settingsReady"),B(true)),
(S("forceShowBattery"),B(false)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("pollingReadOnly"),B(!c.truth(c.method(this,S("isPro"),&[])?)))]))]));
if c.truth({let left=c.method(this,S("isPro"),&[])?;if c.truth(left){v_color_17.get()}else{left}}){{

let _={let obj=v_status_20.get();let key=S("lighting");c.set(obj,key,c.obj(&[(S("zone"),S("Tail light")),
(S("modes"),c.list(&[S("Static")])),
(S("mode"),S("Static")),
(S("color"),v_color_17.get()),
(S("color2"),Null),
(S("colorModes"),c.list(&[S("Static")])),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.list(&[])),
(S("speeds"),c.list(&[])),
(S("speed"),Null)]))?};
}}
return Ok(v_status_20.get());
}
Ok(U)
}
// MicrosoftHidClient_getDpiOptions @ 76
fn v_MicrosoftHidClient_getDpiOptions_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_22=Cell::new(U);
let v_min_23=Cell::new(U);
let v_max_24=Cell::new(U);
let v_step_25=Cell::new(U);
store(&v_options_22,c.list(&[]));
store(&v_min_23,{if c.truth(c.method(this,S("isPro"),&[])?){D(200.0)}else{D(400.0)}});
store(&v_max_24,{if c.truth(c.method(this,S("isPro"),&[])?){D(16000.0)}else{D(3200.0)}});
store(&v_step_25,{if c.truth(c.method(this,S("isPro"),&[])?){D(50.0)}else{D(200.0)}});
{let v_dpi_27=Cell::new(U);store(&v_dpi_27,v_min_23.get());'v_loop_26: while c.truth(B(c.cmp(v_dpi_27.get(),v_max_24.get())<=0.0)){c.step()?;'v_loop_26_next: {{

let _=c.method(v_options_22.get(),S("push"),&[v_dpi_27.get()])?;
}}let _={let old=v_dpi_27.get();let new=c.add(old,v_step_25.get());store(&v_dpi_27,new);new};}}
return Ok(v_options_22.get());
}
Ok(U)
}
// callback @ 95
fn v_callback_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_r_36=Cell::new(U);
store(&v_r_36,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_r_36.get(),{if c.truth(c.method(this,S("isPro"),&[])?){D(250.0)}else{D(50.0)}}])?)
}
// MicrosoftHidClient_writeProperty @ 86
fn v_MicrosoftHidClient_writeProperty_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_property_29=Cell::new(U);
let v_data_30=Cell::new(U);
store(&v_property_29,arg(args,0));
store(&v_data_30,arg(args,1));
{
let v_length_31=Cell::new(U);
let v_payload_32=Cell::new(U);
store(&v_length_31,c.method(this,S("getWriteLength"),&[])?);
store(&v_payload_32,c.new_(c.global("Uint8Array"),&[D(c.num(v_length_31.get())-c.num(D(1.0)))])?);
let _={let obj=v_payload_32.get();let key=D(0.0);c.set(obj,key,v_property_29.get())?};
let _={let obj=v_payload_32.get();let key=D(1.0);c.set(obj,key,c.get(v_data_30.get(),S("length"))?)?};
{let v_i_34=Cell::new(U);store(&v_i_34,D(0.0));'v_loop_33: while c.truth(B(c.cmp(v_i_34.get(),c.get(v_data_30.get(),S("length"))?)<0.0)){c.step()?;'v_loop_33_next: {{

let _={let obj=v_payload_32.get();let key=c.add(v_i_34.get(),D(2.0));c.set(obj,key,c.get(v_data_30.get(),v_i_34.get())?)?};
}}let _={let old=v_i_34.get();let new=c.add(old,D(1.0));store(&v_i_34,new);old};}}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"REPORT_ID_WRITE")?,v_payload_32.get()])?)?;
let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_35,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 105
fn v_callback_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_listener_48=caps[0];
let v_property_38=caps[1];
let v_resolve_45=caps[2];


{
let v_fallback_50=Cell::new(U);
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_48)])?;
store(&v_fallback_50,c.new_(c.global("Uint8Array"),&[D(32.0)])?);
let _={let obj=v_fallback_50.get();let key=D(0.0);c.set(obj,key,c.val(v_property_38))?};
let _={let obj=v_fallback_50.get();let key=D(1.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_fallback_50.get();let key=D(2.0);c.set(obj,key,D(2.0))?};
let _={let obj=v_fallback_50.get();let key=D(4.0);c.set(obj,key,D(64.0))?};
let _={let obj=v_fallback_50.get();let key=D(5.0);c.set(obj,key,D(6.0))?};
let _=c.call(c.val(v_resolve_45),U,&[c.new_(c.global("DataView"),&[c.get(v_fallback_50.get(),S("buffer"))?])?])?;
}
Ok(U)
}
// callback @ 116
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_47=caps[0];
let v_listener_48=caps[1];
let v_resolve_45=caps[2];
let v_event_52=Cell::new(U);
store(&v_event_52,arg(args,0));
{

if c.truth(B(c.eq(c.get(v_event_52.get(),S("reportId"))?,c.load("m_microsoft_index",super::m_microsoft_index::init,"REPORT_ID_READ")?))){{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_47)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_48)])?;
let _=c.call(c.val(v_resolve_45),U,&[c.get(v_event_52.get(),S("data"))?])?;
}}
}
Ok(U)
}
// callback @ 124
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timeout_47=caps[0];
let v_listener_48=caps[1];
let v_reject_46=caps[2];
let v_e_54=Cell::new(U);
store(&v_e_54,arg(args,0));
{

let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timeout_47)])?;
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_listener_48)])?;
let _=c.call(c.val(v_reject_46),U,&[v_e_54.get()])?;
}
Ok(U)
}
// callback @ 104
fn v_callback_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_property_38=caps[0];
let v_payload_40=caps[1];
let v_resolve_45=c.slot(U);
let v_reject_46=c.slot(U);
c.assign(v_resolve_45,arg(args,0));
c.assign(v_reject_46,arg(args,1));
{
let v_timeout_47=c.slot(U);
let v_listener_48=c.slot(U);
c.assign(v_timeout_47,c.call(c.global("setTimeout"),U,&[c.func(v_callback_49,false,Some(this),&[v_listener_48,v_property_38,v_resolve_45]),D(1000.0)])?);
c.assign(v_listener_48,c.func(v_callback_51,false,Some(this),&[v_timeout_47,v_listener_48,v_resolve_45]));
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_listener_48)])?;
let _=c.method(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"REPORT_ID_WRITE")?,c.val(v_payload_40)])?,S("catch"),&[c.func(v_callback_53,false,Some(this),&[v_timeout_47,v_listener_48,v_reject_46])])?;
}
Ok(U)
}
// callback @ 135
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_delay_43=caps[0];
let v_r_57=Cell::new(U);
store(&v_r_57,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_r_57.get(),c.val(v_delay_43)])?)
}
// MicrosoftHidClient_readProperty @ 97
fn v_MicrosoftHidClient_readProperty_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_property_38=c.slot(U);
c.assign(v_property_38,arg(args,0));
{
let v_writeLength_39=Cell::new(U);
let v_payload_40=c.slot(U);
let v_dev_41=Cell::new(U);
let v_startTime_42=Cell::new(U);
let v_delay_43=c.slot(U);
store(&v_writeLength_39,c.method(this,S("getWriteLength"),&[])?);
c.assign(v_payload_40,c.new_(c.global("Uint8Array"),&[D(c.num(v_writeLength_39.get())-c.num(D(1.0)))])?);
let _={let obj=c.val(v_payload_40);let key=D(0.0);c.set(obj,key,c.val(v_property_38))?};
let _={let obj=c.val(v_payload_40);let key=D(1.0);c.set(obj,key,D(1.0))?};
store(&v_dev_41,c.get(this,S("device"))?);
if c.truth({let left=B(!c.truth(c.method(this,S("isPro"),&[])?));if c.truth(left){B(!c.eq(S(c.typeof_(c.get(v_dev_41.get(),S("receiveInputReport"))?)),S("function")))}else{left}}){{

return Ok(c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_44,false,Some(this),&[v_property_38,v_payload_40])])?)?);
}}
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"REPORT_ID_WRITE")?,c.val(v_payload_40)])?)?;
store(&v_startTime_42,c.method(c.global("Date"),S("now"),&[])?);
c.assign(v_delay_43,D(50.0));
{'v_loop_55: while c.truth(B(c.cmp(D(c.num(c.method(c.global("Date"),S("now"),&[])?)-c.num(v_startTime_42.get())),D(1000.0))<0.0)){c.step()?;'v_loop_55_next: {{

let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_56,false,Some(this),&[v_delay_43])])?)?;
let _={c.assign(v_delay_43,D(10.0))};
{let result=match (||->Result<Flow,V>{{
let v_result_58=Cell::new(U);
let v_offset_59=Cell::new(U);
store(&v_result_58,U);
if c.truth(B(c.eq(S(c.typeof_(c.get(v_dev_41.get(),S("receiveInputReport"))?)),S("function")))){{

let _={store(&v_result_58,c.wait(c.method(v_dev_41.get(),S("receiveInputReport"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"REPORT_ID_READ")?])?)?)};
}}else{{

let _={store(&v_result_58,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"REPORT_ID_READ")?])?)?)};
}}
store(&v_offset_59,D(0.0));
if c.truth({let left=B(c.cmp(c.get(v_result_58.get(),S("byteLength"))?,D(0.0))>0.0);if c.truth(left){B(c.eq(c.method(v_result_58.get(),S("getUint8"),&[D(0.0)])?,c.load("m_microsoft_index",super::m_microsoft_index::init,"REPORT_ID_READ")?))}else{left}}){{

let _={store(&v_offset_59,D(1.0))};
}}
if c.truth({let left=B(c.cmp(c.get(v_result_58.get(),S("byteLength"))?,v_offset_59.get())>0.0);if c.truth(left){B(c.eq(c.method(v_result_58.get(),S("getUint8"),&[v_offset_59.get()])?,c.val(v_property_38)))}else{left}}){{

if c.truth(B(c.cmp(v_offset_59.get(),D(0.0))>0.0)){{

return Ok(Flow::Return(c.new_(c.global("DataView"),&[c.get(v_result_58.get(),S("buffer"))?,c.add(c.get(v_result_58.get(),S("byteOffset"))?,v_offset_59.get()),D(c.num(c.get(v_result_58.get(),S("byteLength"))?)-c.num(v_offset_59.get()))])?));
}}
return Ok(Flow::Return(v_result_58.get()));
}}
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_e_60=Cell::new(U);store(&v_e_60,caught);{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_55;},Flow::Continue=>{break 'v_loop_55_next;}}}
}}}}
if c.truth(B(!c.eq(S(c.typeof_(c.get(v_dev_41.get(),S("receiveInputReport"))?)),S("function")))){{
let v_fallback_61=Cell::new(U);
store(&v_fallback_61,c.new_(c.global("Uint8Array"),&[D(73.0)])?);
let _={let obj=v_fallback_61.get();let key=D(0.0);c.set(obj,key,c.val(v_property_38))?};
let _={let obj=v_fallback_61.get();let key=D(1.0);c.set(obj,key,D(0.0))?};
let _={let obj=v_fallback_61.get();let key=D(2.0);c.set(obj,key,D(2.0))?};
if c.truth(B(c.eq(c.val(v_property_38),D(151.0)))){{

let _={let obj=v_fallback_61.get();let key=D(4.0);c.set(obj,key,D(64.0))?};
let _={let obj=v_fallback_61.get();let key=D(5.0);c.set(obj,key,D(6.0))?};
}}
return Ok(c.new_(c.global("DataView"),&[c.get(v_fallback_61.get(),S("buffer"))?])?);
}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Timeout waiting for property "),c.method(c.val(v_property_38),S("toString"),&[D(16.0)])?,S("")])])?);
}
Ok(U)
}
// MicrosoftHidClient_readDpi @ 173
fn v_MicrosoftHidClient_readDpi_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_63=Cell::new(U);
let v_dpi_64=Cell::new(U);
store(&v_view_63,c.wait(c.method(this,S("readProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_DPI_READ")?])?)?);
store(&v_dpi_64,c.method(v_view_63.get(),S("getUint16"),&[c.method(this,S("getReadOffset"),&[])?,B(true)])?);
return Ok(v_dpi_64.get());
}
Ok(U)
}
// MicrosoftHidClient_setDpi @ 178
fn v_MicrosoftHidClient_setDpi_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_66=Cell::new(U);
store(&v_dpi_66,arg(args,0));
{
let v_clampedDpi_67=Cell::new(U);
let v_finalDpi_68=Cell::new(U);
store(&v_clampedDpi_67,c.method(c.global("Math"),S("max"),&[{if c.truth(c.method(this,S("isPro"),&[])?){D(200.0)}else{D(400.0)}},c.method(c.global("Math"),S("min"),&[v_dpi_66.get(),{if c.truth(c.method(this,S("isPro"),&[])?){D(16000.0)}else{D(3200.0)}}])?])?);
store(&v_finalDpi_68,D(c.num(v_clampedDpi_67.get())-c.num(D(c.num(v_clampedDpi_67.get())%c.num({if c.truth(c.method(this,S("isPro"),&[])?){D(50.0)}else{D(200.0)}})))));
if c.truth(c.method(this,S("isPro"),&[])?){{

let _=c.wait(c.method(this,S("writeProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_DPI_WRITE")?,c.list(&[D((c.int(v_finalDpi_68.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_finalDpi_68.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])])?)?;
}}else{{

let _=c.wait(c.method(this,S("writeProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_DPI_WRITE")?,c.list(&[D(0.0),D((c.int(v_finalDpi_68.get())&c.int(D(255.0)))as f64),D((c.int(D((c.int(v_finalDpi_68.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64)])])?)?;
}}
return Ok(v_finalDpi_68.get());
}
Ok(U)
}
// MicrosoftHidClient_readColor @ 196
fn v_MicrosoftHidClient_readColor_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_70=Cell::new(U);
let v_r_71=Cell::new(U);
let v_g_72=Cell::new(U);
let v_b_73=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isPro"),&[])?))){return Ok(S("#FFFFFF"));}
store(&v_view_70,c.wait(c.method(this,S("readProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_COLOR_READ")?])?)?);
store(&v_r_71,c.method(v_view_70.get(),S("getUint8"),&[c.method(this,S("getReadOffset"),&[])?])?);
store(&v_g_72,c.method(v_view_70.get(),S("getUint8"),&[c.add(c.method(this,S("getReadOffset"),&[])?,D(1.0))])?);
store(&v_b_73,c.method(v_view_70.get(),S("getUint8"),&[c.add(c.method(this,S("getReadOffset"),&[])?,D(2.0))])?);
return Ok(c.method(c.concat(&[S("#"),c.method(c.method(v_r_71.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(""),c.method(c.method(v_g_72.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(""),c.method(c.method(v_b_73.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]),S("toUpperCase"),&[])?);
}
Ok(U)
}
// MicrosoftHidClient_setLighting @ 205
fn v_MicrosoftHidClient_setLighting_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_75=Cell::new(U);
store(&v_lighting_75,arg(args,0));
{
let v_hex_76=Cell::new(U);
let v_r_77=Cell::new(U);
let v_g_78=Cell::new(U);
let v_b_79=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(this,S("isPro"),&[])?));if !c.truth(left){B(!c.truth(v_lighting_75.get()))}else{left}};if !c.truth(left){B(!c.truth(c.get(v_lighting_75.get(),S("color"))?))}else{left}}){return Ok(U);}
store(&v_hex_76,c.method(c.get(v_lighting_75.get(),S("color"))?,S("replace"),&[c.pattern("^#",""),S("")])?);
store(&v_r_77,c.call(c.global("parseInt"),U,&[c.method(v_hex_76.get(),S("substring"),&[D(0.0),D(2.0)])?,D(16.0)])?);
store(&v_g_78,c.call(c.global("parseInt"),U,&[c.method(v_hex_76.get(),S("substring"),&[D(2.0),D(4.0)])?,D(16.0)])?);
store(&v_b_79,c.call(c.global("parseInt"),U,&[c.method(v_hex_76.get(),S("substring"),&[D(4.0),D(6.0)])?,D(16.0)])?);
if c.truth({let left={let left=B(!c.truth(c.call(c.global("isNaN"),U,&[v_r_77.get()])?));if c.truth(left){B(!c.truth(c.call(c.global("isNaN"),U,&[v_g_78.get()])?))}else{left}};if c.truth(left){B(!c.truth(c.call(c.global("isNaN"),U,&[v_b_79.get()])?))}else{left}}){{

let _=c.wait(c.method(this,S("writeProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_COLOR_WRITE")?,c.list(&[v_r_77.get(),v_g_78.get(),v_b_79.get()])])?)?;
}}
}
Ok(U)
}
// MicrosoftHidClient_readPollingRate @ 216
fn v_MicrosoftHidClient_readPollingRate_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_81=Cell::new(U);
let v_val_82=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isPro"),&[])?))){return Ok(D(1000.0));}
store(&v_view_81,c.wait(c.method(this,S("readProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_POLLING_READ")?])?)?);
store(&v_val_82,c.method(v_view_81.get(),S("getUint8"),&[c.method(this,S("getReadOffset"),&[])?])?);
if c.truth(B(c.eq(v_val_82.get(),D(2.0)))){return Ok(D(125.0));}
if c.truth(B(c.eq(v_val_82.get(),D(1.0)))){return Ok(D(500.0));}
return Ok(D(1000.0));
}
Ok(U)
}
// MicrosoftHidClient_setPollingRate @ 227
fn v_MicrosoftHidClient_setPollingRate_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_84=Cell::new(U);
store(&v_rate_84,arg(args,0));
{
let v_val_85=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isPro"),&[])?))){return Err(c.new_(c.global("Error"),&[S("Not supported on this device")])?);}
store(&v_val_85,D(0.0));
if c.truth(B(c.cmp(v_rate_84.get(),D(125.0))<=0.0)){let _={store(&v_val_85,D(2.0))};}else{if c.truth(B(c.cmp(v_rate_84.get(),D(500.0))<=0.0)){let _={store(&v_val_85,D(1.0))};}}
let _=c.wait(c.method(this,S("writeProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_POLLING_WRITE")?,c.list(&[v_val_85.get()])])?)?;
return Ok(v_rate_84.get());
}
Ok(U)
}
// MicrosoftHidClient_readLiftOffDistance @ 238
fn v_MicrosoftHidClient_readLiftOffDistance_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_view_87=Cell::new(U);
let v_val_88=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isPro"),&[])?))){return Ok(Null);}
store(&v_view_87,c.wait(c.method(this,S("readProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_DISTANCE_READ")?])?)?);
store(&v_val_88,c.method(v_view_87.get(),S("getUint8"),&[c.method(this,S("getReadOffset"),&[])?])?);
if c.truth(B(c.eq(v_val_88.get(),D(0.0)))){return Ok(S("Low"));}
return Ok(S("High"));
}
Ok(U)
}
// MicrosoftHidClient_setLiftOffDistance @ 248
fn v_MicrosoftHidClient_setLiftOffDistance_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lod_90=Cell::new(U);
store(&v_lod_90,arg(args,0));
{
let v_val_91=Cell::new(U);
if c.truth(B(!c.truth(c.method(this,S("isPro"),&[])?))){return Err(c.new_(c.global("Error"),&[S("Not supported on this device")])?);}
if c.truth(B(c.eq(v_lod_90.get(),S("Medium")))){return Ok(v_lod_90.get());}
store(&v_val_91,{if c.truth(B(c.eq(v_lod_90.get(),S("Low")))){D(0.0)}else{D(1.0)}});
let _=c.wait(c.method(this,S("writeProperty"),&[c.load("m_microsoft_index",super::m_microsoft_index::init,"PROPERTY_DISTANCE_WRITE")?,c.list(&[v_val_91.get()])])?)?;
return Ok(v_lod_90.get());
}
Ok(U)
}
// MicrosoftHidClient_fields @ 0
fn v_MicrosoftHidClient_fields_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("canDisableSleep");c.set(obj,key,B(false))?};
let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
}
Ok(U)
}
