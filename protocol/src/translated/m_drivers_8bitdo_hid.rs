// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/8bitdo/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_8bitdo_hid","REPLY_TIMEOUT_MS",D(1000.0));
c.define("m_drivers_8bitdo_hid","READ_ATTEMPTS",D(3.0));
c.define("m_drivers_8bitdo_hid","READ_RETRY_DELAY_MS",D(100.0));
c.define("m_drivers_8bitdo_hid","EightBitDoHidClient",{let class=c.class("EightBitDoHidClient",U,c.func(v_EightBitDoHidClient_fields_149,false,None,&[]),c.func(v_EightBitDoHidClient_constructor_1,false,None,&[]),&[(true,false,"isSupported",c.func(v_EightBitDoHidClient_isSupported_3,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_EightBitDoHidClient_getDpiOptions_8,false,None,&[])),
(false,false,"open",c.func(v_EightBitDoHidClient_open_12,true,None,&[])),
(false,false,"close",c.func(v_EightBitDoHidClient_close_13,true,None,&[])),
(false,false,"readStatus",c.func(v_EightBitDoHidClient_readStatus_14,true,None,&[])),
(false,false,"setPollingRate",c.func(v_EightBitDoHidClient_setPollingRate_48,false,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_EightBitDoHidClient_setLiftOffDistance_54,false,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_EightBitDoHidClient_setActiveDpiStage_60,false,None,&[])),
(false,false,"setDpiStageValue",c.func(v_EightBitDoHidClient_setDpiStageValue_66,false,None,&[])),
(false,false,"setDpi",c.func(v_EightBitDoHidClient_setDpi_70,false,None,&[])),
(false,false,"exclusive",c.func(v_EightBitDoHidClient_exclusive_76,false,None,&[])),
(false,false,"writeStageValue",c.func(v_EightBitDoHidClient_writeStageValue_80,true,None,&[])),
(false,false,"enabledSlots",c.func(v_EightBitDoHidClient_enabledSlots_93,false,None,&[])),
(false,false,"slotOf",c.func(v_EightBitDoHidClient_slotOf_100,false,None,&[])),
(false,false,"readMouseRetrying",c.func(v_EightBitDoHidClient_readMouseRetrying_105,true,None,&[])),
(false,false,"readTable",c.func(v_EightBitDoHidClient_readTable_114,true,None,&[])),
(false,false,"readActive",c.func(v_EightBitDoHidClient_readActive_118,true,None,&[])),
(false,false,"readPolling",c.func(v_EightBitDoHidClient_readPolling_121,true,None,&[])),
(false,false,"write",c.func(v_EightBitDoHidClient_write_124,true,None,&[])),
(false,false,"readMouse",c.func(v_EightBitDoHidClient_readMouse_127,false,None,&[])),
(false,false,"request",c.func(v_EightBitDoHidClient_request_131,false,None,&[]))]);class});
Ok(U)
}
// EightBitDoHidClient_constructor @ 24
fn v_EightBitDoHidClient_constructor_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_2=Cell::new(U);
store(&v_device_2,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_2.get())?};
}
Ok(U)
}
// callback @ 32
fn v_callback_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_5=caps[0];
let v_collection_7=Cell::new(U);
store(&v_collection_7,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_7.get(),S("usagePage"))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_7.get(),S("usage"))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_USAGE")?))}else{left}};if !c.truth(left){c.method(c.get(v_collection_7.get(),S("children"))?,S("some"),&[c.val(v_search_5)])?}else{left}})
}
// EightBitDoHidClient_isSupported @ 27
fn v_EightBitDoHidClient_isSupported_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_4=Cell::new(U);
store(&v_device_4,arg(args,0));
{
let v_search_5=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_4.get(),S("vendorId"))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_4.get(),S("productId"))?])?))){return Ok(B(false));}
c.assign(v_search_5,c.func(v_callback_6,false,Some(this),&[v_search_5]));
return Ok(c.method(c.get(v_device_4.get(),S("collections"))?,S("some"),&[c.val(v_search_5)])?);
}
Ok(U)
}
// EightBitDoHidClient_getDpiOptions @ 36
fn v_EightBitDoHidClient_getDpiOptions_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_9=Cell::new(U);
store(&v_options_9,c.list(&[]));
{let v_dpi_11=Cell::new(U);store(&v_dpi_11,c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("min"))?);'v_loop_10: while c.truth(B(c.cmp(v_dpi_11.get(),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("max"))?)<=0.0)){c.step()?;'v_loop_10_next: {let _=c.method(v_options_9.get(),S("push"),&[v_dpi_11.get()])?;}let _={let old=v_dpi_11.get();let new=c.add(old,c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("step"))?);store(&v_dpi_11,new);new};}}
return Ok(v_options_9.get());
}
Ok(U)
}
// EightBitDoHidClient_open @ 42
fn v_EightBitDoHidClient_open_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// EightBitDoHidClient_close @ 46
fn v_EightBitDoHidClient_close_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 120
fn v_callback_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpiTable_29=caps[0];
let v_i_39=Cell::new(U);
store(&v_i_39,arg(args,0));
Ok({let left=B(c.cmp(c.get(c.get(c.val(v_dpiTable_29),S("stages"))?,v_i_39.get())?,D(0.0))>0.0);if c.truth(left){B(!c.eq(D((c.int(c.get(c.val(v_dpiTable_29),S("enabledMask"))?)&c.int(D((c.int(D(1.0))<<(c.int(v_i_39.get())&31))as f64)))as f64),D(0.0)))}else{left}})
}
// callback @ 120
fn v_callback_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___41=Cell::new(U);
let v_i_42=Cell::new(U);
store(&v___41,arg(args,0));
store(&v_i_42,arg(args,1));
Ok(v_i_42.get())
}
// EightBitDoHidClient_readStatus @ 50
fn v_EightBitDoHidClient_readStatus_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_name_15=Cell::new(U);
let v_link_16=Cell::new(U);
let v_linked_17=Cell::new(U);
let v_receiverOnly_18=Cell::new(U);
let v_receiverVersion_19=Cell::new(U);
let v_receiverFirmware_20=Cell::new(U);
let v_base_21=Cell::new(U);
let v_active_22=Cell::new(U);
let v_table_23=Cell::new(U);
let v_polling_24=Cell::new(U);
let v_liftOff_25=Cell::new(U);
let v_edition_26=Cell::new(U);
let v_mouseVersion_27=Cell::new(U);
let v_activeDpi_28=Cell::new(U);
let v_dpiTable_29=c.slot(U);
let v_pollingRate_30=Cell::new(U);
let v_liftOffLevel_31=Cell::new(U);
let v_editionName_32=Cell::new(U);
let v_mouseFirmware_33=Cell::new(U);
let v_stages_34=Cell::new(U);
let v_enabledSlots_35=Cell::new(U);
let v_activeDpiStage_36=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_name_15,{let left=c.method(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){S("8BitDo mouse")}else{left}});
store(&v_link_16,c.wait(c.method(this,S("request"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodeReceiverRead")?,U,&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_RECEIVER_QUERY")?,S("link"))?])?])?)?);
store(&v_linked_17,{let left=B(!c.eq(v_link_16.get(),Null));if c.truth(left){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseLink")?,U,&[v_link_16.get()])?}else{left}});
store(&v_receiverOnly_18,{let left=B(!c.eq(v_link_16.get(),Null));if c.truth(left){B(!c.truth(v_linked_17.get()))}else{left}});
store(&v_receiverVersion_19,c.wait(c.method(this,S("request"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodeReceiverRead")?,U,&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_RECEIVER_QUERY")?,S("version"))?])?])?)?);
store(&v_receiverFirmware_20,{if c.truth(v_receiverVersion_19.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseFirmwareVersion")?,U,&[v_receiverVersion_19.get()])?}else{Null}});
store(&v_base_21,c.obj(&[(S("brand"),S("8BitDo")),
(S("name"),v_name_15.get()),
(S("ui"),{let v_obj_37=c.obj(&[]);c.set(v_obj_37,S("family"),S("8bitdo"))?;
c.set(v_obj_37,S("settingsReady"),v_linked_17.get())?;
c.set(v_obj_37,S("valuesVerified"),B(false))?;
c.copy(v_obj_37,{if c.truth(v_receiverOnly_18.get()){c.obj(&[(S("receiverOnly"),B(true))])}else{c.obj(&[])}})?;
c.set(v_obj_37,S("hideUnsupportedPollingRates"),B(true))?;
c.set(v_obj_37,S("hideProcessingCard"),B(true))?;
c.set(v_obj_37,S("hideSignalCard"),B(true))?;
c.set(v_obj_37,S("hideSleepCard"),B(true))?;
c.set(v_obj_37,S("defaultDisplayName"),v_name_15.get())?;
c.set(v_obj_37,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_DPI_STAGE_COUNT")?),
(S("countEditable"),B(false)),
(S("minDpi"),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("min"))?),
(S("maxDpi"),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("max"))?),
(S("stepDpi"),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("step"))?)]))?;
c.set(v_obj_37,S("hideSingleDpi"),B(true))?;
c.set(v_obj_37,S("statusNote"),{if c.truth(v_linked_17.get()){S("The receiver does not report the battery; over Bluetooth the system shows it.")}else{{if c.truth(B(c.eq(v_link_16.get(),Null))){S("The receiver did not answer. Unplug it and plug it back in.")}else{S("The receiver is connected but the mouse is asleep, switched off or on Bluetooth. Move it to wake it.")}}}})?;v_obj_37}),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("liftOffDistance"),Null),
(S("connectionType"),S("Wireless")),
(S("connectionDetail"),S("2.4 GHz receiver")),
(S("firmware"),{if c.truth(v_receiverFirmware_20.get()){c.list(&[c.concat(&[S("Receiver "),v_receiverFirmware_20.get(),S("")])])}else{c.list(&[])}})]));
if c.truth(B(!c.truth(v_linked_17.get()))){return Ok(v_base_21.get());}
store(&v_active_22,c.wait(c.method(this,S("readMouseRetrying"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("activeDpi"))?])?)?);
store(&v_table_23,c.wait(c.method(this,S("readMouseRetrying"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("dpiTable"))?,c.list(&[D(0.0)])])?)?);
store(&v_polling_24,c.wait(c.method(this,S("readMouseRetrying"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("pollingRate"))?])?)?);
store(&v_liftOff_25,c.wait(c.method(this,S("readMouseRetrying"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("liftOff"))?])?)?);
store(&v_edition_26,c.wait(c.method(this,S("readMouse"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("edition"))?])?)?);
store(&v_mouseVersion_27,c.wait(c.method(this,S("request"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodeMouseVersionRead")?,U,&[])?])?)?);
store(&v_activeDpi_28,{if c.truth(v_active_22.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseActiveDpi")?,U,&[v_active_22.get()])?}else{Null}});
c.assign(v_dpiTable_29,{if c.truth(v_table_23.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseDpiTable")?,U,&[v_table_23.get()])?}else{Null}});
store(&v_pollingRate_30,{if c.truth(v_polling_24.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParsePolling")?,U,&[v_polling_24.get()])?}else{Null}});
store(&v_liftOffLevel_31,{if c.truth(v_liftOff_25.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseLiftOff")?,U,&[v_liftOff_25.get()])?}else{Null}});
store(&v_editionName_32,{if c.truth(v_edition_26.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseEdition")?,U,&[v_edition_26.get()])?}else{Null}});
store(&v_mouseFirmware_33,{if c.truth(v_mouseVersion_27.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseFirmwareVersion")?,U,&[v_mouseVersion_27.get()])?}else{Null}});
store(&v_stages_34,{if c.truth(c.val(v_dpiTable_29)){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEnabledStages")?,U,&[c.val(v_dpiTable_29)])?}else{c.list(&[])}});
store(&v_enabledSlots_35,{if c.truth(c.val(v_dpiTable_29)){c.method(c.method(c.get(c.val(v_dpiTable_29),S("stages"))?,S("map"),&[c.func(v_callback_40,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_38,false,Some(this),&[v_dpiTable_29])])?}else{c.list(&[])}});
store(&v_activeDpiStage_36,{if c.truth(v_activeDpi_28.get()){c.method(v_enabledSlots_35.get(),S("indexOf"),&[c.get(v_activeDpi_28.get(),S("activeStage"))?])?}else{D(-c.num(D(1.0)))}});
return Ok({let v_obj_43=c.obj(&[]);c.copy(v_obj_43,v_base_21.get())?;
c.set(v_obj_43,S("name"),{if c.truth(v_editionName_32.get()){c.concat(&[S(""),v_name_15.get(),S(" ("),v_editionName_32.get(),S(")")])}else{v_name_15.get()}})?;
c.set(v_obj_43,S("ui"),{let v_obj_44=c.obj(&[]);c.copy(v_obj_44,c.get(v_base_21.get(),S("ui"))?)?;
c.set(v_obj_44,S("valuesVerified"),{let left=B(!c.eq(v_activeDpi_28.get(),Null));if c.truth(left){B(!c.eq(v_pollingRate_30.get(),Null))}else{left}})?;
c.set(v_obj_44,S("settingsReady"),{let left={let left=B(!c.eq(v_activeDpi_28.get(),Null));if c.truth(left){B(!c.eq(c.val(v_dpiTable_29),Null))}else{left}};if c.truth(left){B(!c.eq(v_pollingRate_30.get(),Null))}else{left}})?;v_obj_44})?;
c.set(v_obj_43,S("dpi"),{let left='v_opt_45: {c.get({let optional=v_activeDpi_28.get();if optional.nil(){break 'v_opt_45 U;}optional},S("dpi"))?};if left.nil(){D(0.0)}else{left}})?;
c.copy(v_obj_43,{if c.truth(B(c.cmp(c.get(v_stages_34.get(),S("length"))?,D(0.0))>0.0)){c.obj(&[(S("dpiStages"),v_stages_34.get())])}else{c.obj(&[])}})?;
c.copy(v_obj_43,{if c.truth(B(c.cmp(v_activeDpiStage_36.get(),D(0.0))>=0.0)){c.obj(&[(S("activeDpiStage"),v_activeDpiStage_36.get())])}else{c.obj(&[])}})?;
c.set(v_obj_43,S("pollingRateHz"),{let left='v_opt_46: {c.get({let optional=v_pollingRate_30.get();if optional.nil(){break 'v_opt_46 U;}optional},S("rateHz"))?};if left.nil(){D(0.0)}else{left}})?;
c.copy(v_obj_43,{if c.truth(v_pollingRate_30.get()){c.obj(&[(S("supportedPollingRates"),c.get(v_pollingRate_30.get(),S("rates"))?)])}else{c.obj(&[])}})?;
c.set(v_obj_43,S("liftOffDistance"),{if c.truth(B(c.eq(v_liftOffLevel_31.get(),D(1.0)))){S("Low")}else{{if c.truth(B(c.eq(v_liftOffLevel_31.get(),D(2.0)))){S("High")}else{Null}}}})?;
c.set(v_obj_43,S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")]))?;
c.set(v_obj_43,S("firmware"),c.list(&{let mut v_v_47=Vec::new();v_v_47.extend(c.items({if c.truth(v_mouseFirmware_33.get()){c.list(&[c.concat(&[S("Mouse "),v_mouseFirmware_33.get(),S("")])])}else{c.list(&[])}})?);v_v_47.extend(c.items(c.get(v_base_21.get(),S("firmware"))?)?);v_v_47}))?;v_obj_43});
}
Ok(U)
}
// callback @ 143
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_pollingRateHz_49=caps[0];


{
let v_polling_51=Cell::new(U);
let v_index_52=Cell::new(U);
let v_confirmed_53=Cell::new(U);
store(&v_polling_51,c.wait(c.method(this,S("readPolling"),&[])?)?);
store(&v_index_52,c.method(c.get(v_polling_51.get(),S("rates"))?,S("indexOf"),&[c.val(v_pollingRateHz_49)])?);
if c.truth(B(c.cmp(v_index_52.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_pollingRateHz_49),S(" Hz is not supported; the mouse offers "),c.method(c.get(v_polling_51.get(),S("rates"))?,S("join"),&[S(", ")])?,S(" Hz.")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodePollingWrite")?,U,&[v_polling_51.get(),v_index_52.get()])?,S("polling rate")])?)?;
store(&v_confirmed_53,c.wait(c.method(this,S("readPolling"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_confirmed_53.get(),S("rateHz"))?,c.val(v_pollingRateHz_49)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(v_confirmed_53.get(),S("rateHz"))?,S(" Hz instead of "),c.val(v_pollingRateHz_49),S(" Hz.")])])?);}
return Ok(c.get(v_confirmed_53.get(),S("rateHz"))?);
}
Ok(U)
}
// EightBitDoHidClient_setPollingRate @ 142
fn v_EightBitDoHidClient_setPollingRate_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_49=c.slot(U);
c.assign(v_pollingRateHz_49,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_50,true,Some(this),&[v_pollingRateHz_49])])?);
}
Ok(U)
}
// callback @ 156
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_liftOffDistance_55=caps[0];


{
let v_level_57=Cell::new(U);
let v_payload_58=Cell::new(U);
let v_confirmed_59=Cell::new(U);
store(&v_level_57,{if c.truth(B(c.eq(c.val(v_liftOffDistance_55),S("Low")))){D(1.0)}else{{if c.truth(B(c.eq(c.val(v_liftOffDistance_55),S("High")))){D(2.0)}else{Null}}}});
if c.truth(B(c.eq(v_level_57.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.val(v_liftOffDistance_55),S(" lift-off is not available; the R8 offers Low and High.")])])?);}
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodeLiftOffWrite")?,U,&[v_level_57.get()])?,S("lift-off")])?)?;
store(&v_payload_58,c.wait(c.method(this,S("readMouseRetrying"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("liftOff"))?])?)?);
store(&v_confirmed_59,{if c.truth(v_payload_58.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseLiftOff")?,U,&[v_payload_58.get()])?}else{Null}});
if c.truth(B(!c.eq(v_confirmed_59.get(),v_level_57.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the new lift-off distance.")])?);}
return Ok(c.val(v_liftOffDistance_55));
}
Ok(U)
}
// EightBitDoHidClient_setLiftOffDistance @ 155
fn v_EightBitDoHidClient_setLiftOffDistance_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffDistance_55=c.slot(U);
c.assign(v_liftOffDistance_55,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_56,true,Some(this),&[v_liftOffDistance_55])])?);
}
Ok(U)
}
// callback @ 170
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_61=caps[0];


{
let v_table_63=Cell::new(U);
let v_slot_64=Cell::new(U);
let v_active_65=Cell::new(U);
store(&v_table_63,c.wait(c.method(this,S("readTable"),&[D(0.0)])?)?);
store(&v_slot_64,c.method(this,S("slotOf"),&[v_table_63.get(),c.val(v_stage_61)])?);
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodeActiveDpiWrite")?,U,&[v_slot_64.get(),c.get(c.get(v_table_63.get(),S("stages"))?,v_slot_64.get())?])?,S("active DPI stage")])?)?;
store(&v_active_65,c.wait(c.method(this,S("readActive"),&[])?)?);
if c.truth(B(!c.eq(c.get(v_active_65.get(),S("activeStage"))?,v_slot_64.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not switch to the new DPI stage.")])?);}
return Ok(c.val(v_stage_61));
}
Ok(U)
}
// EightBitDoHidClient_setActiveDpiStage @ 169
fn v_EightBitDoHidClient_setActiveDpiStage_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_61=c.slot(U);
c.assign(v_stage_61,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_62,true,Some(this),&[v_stage_61])])?);
}
Ok(U)
}
// callback @ 182
fn v_callback_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_67=caps[0];
let v_dpi_68=caps[1];


Ok(c.method(this,S("writeStageValue"),&[c.val(v_stage_67),c.val(v_dpi_68)])?)
}
// EightBitDoHidClient_setDpiStageValue @ 181
fn v_EightBitDoHidClient_setDpiStageValue_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_67=c.slot(U);
let v_dpi_68=c.slot(U);
c.assign(v_stage_67,arg(args,0));
c.assign(v_dpi_68,arg(args,1));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_69,false,Some(this),&[v_stage_67,v_dpi_68])])?);
}
Ok(U)
}
// callback @ 186
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_71=caps[0];


{
let v_table_73=Cell::new(U);
let v_active_74=Cell::new(U);
let v_stage_75=Cell::new(U);
store(&v_table_73,c.wait(c.method(this,S("readTable"),&[D(0.0)])?)?);
store(&v_active_74,c.wait(c.method(this,S("readActive"),&[])?)?);
store(&v_stage_75,c.method(c.method(this,S("enabledSlots"),&[v_table_73.get()])?,S("indexOf"),&[c.get(v_active_74.get(),S("activeStage"))?])?);
if c.truth(B(c.cmp(v_stage_75.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[S("The active DPI stage is not one of the enabled stages.")])?);}
return Ok(c.wait(c.method(this,S("writeStageValue"),&[v_stage_75.get(),c.val(v_dpi_71)])?)?);
}
Ok(U)
}
// EightBitDoHidClient_setDpi @ 185
fn v_EightBitDoHidClient_setDpi_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_71=c.slot(U);
c.assign(v_dpi_71,arg(args,0));
{

return Ok(c.method(this,S("exclusive"),&[c.func(v_callback_72,true,Some(this),&[v_dpi_71])])?);
}
Ok(U)
}
// callback @ 202
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// EightBitDoHidClient_exclusive @ 200
fn v_EightBitDoHidClient_exclusive_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_operation_77=Cell::new(U);
store(&v_operation_77,arg(args,0));
{
let v_run_78=Cell::new(U);
store(&v_run_78,c.method(c.get(this,S("settingsQueue"))?,S("then"),&[v_operation_77.get()])?);
let _={let obj=this;let key=S("settingsQueue");c.set(obj,key,c.method(v_run_78.get(),S("catch"),&[c.func(v_callback_79,false,Some(this),&[])])?)?};
return Ok(v_run_78.get());
}
Ok(U)
}
// EightBitDoHidClient_writeStageValue @ 205
fn v_EightBitDoHidClient_writeStageValue_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_81=Cell::new(U);
let v_dpi_82=Cell::new(U);
store(&v_stage_81,arg(args,0));
store(&v_dpi_82,arg(args,1));
{
let v_tableX_83=Cell::new(U);
let v_tableY_84=Cell::new(U);
let v_slot_85=Cell::new(U);
let v_active_86=Cell::new(U);
let v_confirmed_87=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoIsValidDpi")?,U,&[v_dpi_82.get()])?))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI must be "),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("min"))?,S("-"),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("max"))?,S(" in steps of "),c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_R8_DPI")?,S("step"))?,S(".")])])?);
}}
store(&v_tableX_83,c.wait(c.method(this,S("readTable"),&[D(0.0)])?)?);
store(&v_tableY_84,c.wait(c.method(this,S("readTable"),&[D(1.0)])?)?);
store(&v_slot_85,c.method(this,S("slotOf"),&[v_tableX_83.get(),v_stage_81.get()])?);
{'v_loop_88: for elem in c.items(c.list(&[v_tableX_83.get(),v_tableY_84.get()]))?{c.step()?;let v_table_89=Cell::new(U);store(&v_table_89,elem);'v_loop_88_next: {{
let v_stages_90=Cell::new(U);
store(&v_stages_90,c.list(&{let mut v_v_91=Vec::new();v_v_91.extend(c.items(c.get(v_table_89.get(),S("stages"))?)?);v_v_91}));
let _={let obj=v_stages_90.get();let key=v_slot_85.get();c.set(obj,key,v_dpi_82.get())?};
let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodeDpiTableWrite")?,U,&[{let v_obj_92=c.obj(&[]);c.copy(v_obj_92,v_table_89.get())?;
c.set(v_obj_92,S("stages"),v_stages_90.get())?;v_obj_92}])?,S("DPI stage")])?)?;
}}}}
store(&v_active_86,c.wait(c.method(this,S("readActive"),&[])?)?);
if c.truth(B(c.eq(c.get(v_active_86.get(),S("activeStage"))?,v_slot_85.get()))){let _=c.wait(c.method(this,S("write"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodeActiveDpiWrite")?,U,&[v_slot_85.get(),v_dpi_82.get()])?,S("active DPI")])?)?;}
store(&v_confirmed_87,c.wait(c.method(this,S("readTable"),&[D(0.0)])?)?);
if c.truth(B(!c.eq(c.get(c.get(v_confirmed_87.get(),S("stages"))?,v_slot_85.get())?,v_dpi_82.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse kept "),c.get(c.get(v_confirmed_87.get(),S("stages"))?,v_slot_85.get())?,S(" DPI instead of "),v_dpi_82.get(),S(".")])])?);}
return Ok(v_dpi_82.get());
}
Ok(U)
}
// callback @ 226
fn v_callback_95(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_table_94=caps[0];
let v_i_96=Cell::new(U);
store(&v_i_96,arg(args,0));
Ok({let left=B(c.cmp(c.get(c.get(c.val(v_table_94),S("stages"))?,v_i_96.get())?,D(0.0))>0.0);if c.truth(left){B(!c.eq(D((c.int(c.get(c.val(v_table_94),S("enabledMask"))?)&c.int(D((c.int(D(1.0))<<(c.int(v_i_96.get())&31))as f64)))as f64),D(0.0)))}else{left}})
}
// callback @ 226
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___98=Cell::new(U);
let v_i_99=Cell::new(U);
store(&v___98,arg(args,0));
store(&v_i_99,arg(args,1));
Ok(v_i_99.get())
}
// EightBitDoHidClient_enabledSlots @ 225
fn v_EightBitDoHidClient_enabledSlots_93(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_94=c.slot(U);
c.assign(v_table_94,arg(args,0));
{

return Ok(c.method(c.method(c.get(c.val(v_table_94),S("stages"))?,S("map"),&[c.func(v_callback_97,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_95,false,Some(this),&[v_table_94])])?);
}
Ok(U)
}
// EightBitDoHidClient_slotOf @ 228
fn v_EightBitDoHidClient_slotOf_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_table_101=Cell::new(U);
let v_stage_102=Cell::new(U);
store(&v_table_101,arg(args,0));
store(&v_stage_102,arg(args,1));
{
let v_slots_103=Cell::new(U);
let v_slot_104=Cell::new(U);
store(&v_slots_103,c.method(this,S("enabledSlots"),&[v_table_101.get()])?);
store(&v_slot_104,{if c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_102.get()])?){c.get(v_slots_103.get(),v_stage_102.get())?}else{U}});
if c.truth(B(c.eq(v_slot_104.get(),U))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be between 1 and "),c.get(v_slots_103.get(),S("length"))?,S(".")])])?);}
return Ok(v_slot_104.get());
}
Ok(U)
}
// callback @ 242
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_resolve_113=Cell::new(U);
store(&v_resolve_113,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_113.get(),c.load("m_drivers_8bitdo_hid",super::m_drivers_8bitdo_hid::init,"READ_RETRY_DELAY_MS")?])?)
}
// EightBitDoHidClient_readMouseRetrying @ 236
fn v_EightBitDoHidClient_readMouseRetrying_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_106=Cell::new(U);
let v_args_107=Cell::new(U);
store(&v_command_106,arg(args,0));
let v_v_108=arg(args,1);store(&v_args_107,if v_v_108.undef(){c.list(&[])}else{v_v_108});
{

{let v_attempt_110=Cell::new(U);store(&v_attempt_110,D(1.0));'v_loop_109: while c.truth(B(c.cmp(v_attempt_110.get(),c.load("m_drivers_8bitdo_hid",super::m_drivers_8bitdo_hid::init,"READ_ATTEMPTS")?)<=0.0)){c.step()?;'v_loop_109_next: {{
let v_payload_111=Cell::new(U);
store(&v_payload_111,c.wait(c.method(this,S("readMouse"),&[v_command_106.get(),v_args_107.get()])?)?);
if c.truth(v_payload_111.get()){return Ok(v_payload_111.get());}
if c.truth(B(c.cmp(v_attempt_110.get(),c.load("m_drivers_8bitdo_hid",super::m_drivers_8bitdo_hid::init,"READ_ATTEMPTS")?)<0.0)){let _=c.wait(c.new_(c.global("Promise"),&[c.func(v_callback_112,false,Some(this),&[])])?)?;}
}}let _={let old=v_attempt_110.get();let new=c.add(old,D(1.0));store(&v_attempt_110,new);new};}}
return Ok(Null);
}
Ok(U)
}
// EightBitDoHidClient_readTable @ 246
fn v_EightBitDoHidClient_readTable_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_axis_115=Cell::new(U);
store(&v_axis_115,arg(args,0));
{
let v_payload_116=Cell::new(U);
let v_table_117=Cell::new(U);
store(&v_payload_116,c.wait(c.method(this,S("readMouseRetrying"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("dpiTable"))?,c.list(&[v_axis_115.get()])])?)?);
store(&v_table_117,{if c.truth(v_payload_116.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseDpiTable")?,U,&[v_payload_116.get()])?}else{Null}});
if c.truth({let left=B(!c.truth(v_table_117.get()));if !c.truth(left){B(!c.eq(c.get(v_table_117.get(),S("axis"))?,v_axis_115.get()))}else{left}}){return Err(c.new_(c.global("Error"),&[S("The mouse did not report its DPI stages. Move it to wake it and try again.")])?);}
return Ok(v_table_117.get());
}
Ok(U)
}
// EightBitDoHidClient_readActive @ 253
fn v_EightBitDoHidClient_readActive_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_119=Cell::new(U);
let v_active_120=Cell::new(U);
store(&v_payload_119,c.wait(c.method(this,S("readMouseRetrying"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("activeDpi"))?])?)?);
store(&v_active_120,{if c.truth(v_payload_119.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParseActiveDpi")?,U,&[v_payload_119.get()])?}else{Null}});
if c.truth(B(!c.truth(v_active_120.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report its active DPI. Move it to wake it and try again.")])?);}
return Ok(v_active_120.get());
}
Ok(U)
}
// EightBitDoHidClient_readPolling @ 260
fn v_EightBitDoHidClient_readPolling_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_122=Cell::new(U);
let v_polling_123=Cell::new(U);
store(&v_payload_122,c.wait(c.method(this,S("readMouseRetrying"),&[c.get(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_CMD")?,S("pollingRate"))?])?)?);
store(&v_polling_123,{if c.truth(v_payload_122.get()){c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoParsePolling")?,U,&[v_payload_122.get()])?}else{Null}});
if c.truth(B(!c.truth(v_polling_123.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report its polling rate. Move it to wake it and try again.")])?);}
return Ok(v_polling_123.get());
}
Ok(U)
}
// EightBitDoHidClient_write @ 268
fn v_EightBitDoHidClient_write_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_125=Cell::new(U);
let v_what_126=Cell::new(U);
store(&v_report_125,arg(args,0));
store(&v_what_126,arg(args,1));
{

if c.truth(B(c.eq(c.wait(c.method(this,S("request"),&[v_report_125.get()])?)?,Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse did not confirm the "),v_what_126.get(),S(" change.")])])?);}
}
Ok(U)
}
// EightBitDoHidClient_readMouse @ 272
fn v_EightBitDoHidClient_readMouse_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_command_128=Cell::new(U);
let v_args_129=Cell::new(U);
store(&v_command_128,arg(args,0));
let v_v_130=arg(args,1);store(&v_args_129,if v_v_130.undef(){c.list(&[])}else{v_v_130});
{

return Ok(c.method(this,S("request"),&[c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoEncodeMouseRead")?,U,&[v_command_128.get(),v_args_129.get()])?])?);
}
Ok(U)
}
// callback @ 285
fn v_callback_140(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_timer_137=caps[0];
let v_onReport_139=caps[1];
let v_resolve_136=caps[2];
let v_value_141=Cell::new(U);
store(&v_value_141,arg(args,0));
{

if c.truth(B(!c.eq(c.val(v_timer_137),U))){let _=c.call(c.global("clearTimeout"),U,&[c.val(v_timer_137)])?;}
let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.val(v_onReport_139)])?;
let _=c.call(c.val(v_resolve_136),U,&[v_value_141.get()])?;
}
Ok(U)
}
// callback @ 291
fn v_callback_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_132=caps[0];
let v_finish_138=caps[1];
let v_event_143=Cell::new(U);
store(&v_event_143,arg(args,0));
{
let v_bytes_144=Cell::new(U);
let v_payload_145=Cell::new(U);
if c.truth(B(!c.eq(c.get(v_event_143.get(),S("reportId"))?,c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_REPORT_ID")?))){return Ok(U);}
store(&v_bytes_144,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_143.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_143.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_143.get(),S("data"))?,S("byteLength"))?])?);
store(&v_payload_145,c.call(c.load("m_8bitdo_index",super::m_8bitdo_index::init,"eightBitDoDecodeReply")?,U,&[v_bytes_144.get(),c.val(v_report_132)])?);
if c.truth(v_payload_145.get()){let _=c.call(c.val(v_finish_138),U,&[c.new_(c.global("Uint8Array"),&[v_payload_145.get()])?])?;}
}
Ok(U)
}
// callback @ 300
fn v_callback_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_138=caps[0];


Ok(c.call(c.val(v_finish_138),U,&[Null])?)
}
// callback @ 301
fn v_callback_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_finish_138=caps[0];


Ok(c.call(c.val(v_finish_138),U,&[Null])?)
}
// callback @ 283
fn v_callback_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_132=caps[0];
let v_resolve_136=c.slot(U);
c.assign(v_resolve_136,arg(args,0));
{
let v_timer_137=c.slot(U);
let v_finish_138=c.slot(U);
let v_onReport_139=c.slot(U);
c.assign(v_timer_137,U);
c.assign(v_finish_138,c.func(v_callback_140,false,Some(this),&[v_timer_137,v_onReport_139,v_resolve_136]));
c.assign(v_onReport_139,c.func(v_callback_142,false,Some(this),&[v_report_132,v_finish_138]));
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.val(v_onReport_139)])?;
let _={c.assign(v_timer_137,c.call(c.global("setTimeout"),U,&[c.func(v_callback_146,false,Some(this),&[v_finish_138]),c.load("m_drivers_8bitdo_hid",super::m_drivers_8bitdo_hid::init,"REPLY_TIMEOUT_MS")?])?)};
let _=c.method(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_8bitdo_index",super::m_8bitdo_index::init,"EIGHTBITDO_REPORT_ID")?,c.val(v_report_132)])?,S("catch"),&[c.func(v_callback_147,false,Some(this),&[v_finish_138])])?;
}
Ok(U)
}
// callback @ 283
fn v_callback_134(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_report_132=caps[0];


Ok(c.new_(c.global("Promise"),&[c.func(v_callback_135,false,Some(this),&[v_report_132])])?)
}
// callback @ 303
fn v_callback_148(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// EightBitDoHidClient_request @ 282
fn v_EightBitDoHidClient_request_131(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_132=c.slot(U);
c.assign(v_report_132,arg(args,0));
{
let v_run_133=Cell::new(U);
store(&v_run_133,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_134,false,Some(this),&[v_report_132])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_run_133.get(),S("catch"),&[c.func(v_callback_148,false,Some(this),&[])])?)?};
return Ok(v_run_133.get());
}
Ok(U)
}
// EightBitDoHidClient_fields @ 0
fn v_EightBitDoHidClient_fields_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("settingsQueue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
