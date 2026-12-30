// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/roccat/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_roccat_hid","hex",c.func(v_hex_1,false,None,&[]));
c.define("m_drivers_roccat_hid","enabledSlots",c.func(v_enabledSlots_3,false,None,&[]));
c.define("m_drivers_roccat_hid","enabledSlotAt",c.func(v_enabledSlotAt_8,false,None,&[]));
c.define("m_drivers_roccat_hid","sameBytes",c.func(v_sameBytes_12,false,None,&[]));
c.define("m_drivers_roccat_hid","REPLY_POLL_MS",D(5.0));
c.define("m_drivers_roccat_hid","REPLY_POLLS",D(100.0));
c.define("m_drivers_roccat_hid","REQUEST_RETRIES",D(2.0));
c.define("m_drivers_roccat_hid","WRITE_SETTLE_MS",D(40.0));
c.define("m_drivers_roccat_hid","MODE_FOR_EFFECT",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?,S("off"))?,S("Off")]),c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?,S("static"))?,S("Static")]),c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?,S("breathing"))?,S("Breathing single")]),c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?,S("wave"))?,S("Wave")]),c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?,S("blinking"))?,S("Single Flash")]),c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_EFFECT")?,S("battery"))?,S("Battery")])])])?);
c.define("m_drivers_roccat_hid","EFFECT_FOR_MODE",c.new_(c.global("Map"),&[c.method(c.list(&{let mut v_v_22=Vec::new();v_v_22.extend(c.items(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"MODE_FOR_EFFECT")?)?);v_v_22}),S("map"),&[c.func(v_callback_18,false,Some(this),&[])])?])?);
c.define("m_drivers_roccat_hid","LIGHTING_MODES",c.list(&{let mut v_v_23=Vec::new();v_v_23.extend(c.items(c.method(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"MODE_FOR_EFFECT")?,S("values"),&[])?)?);v_v_23}));
c.define("m_drivers_roccat_hid","COLOR_MODES",c.list(&[S("Static"),S("Breathing single"),S("Single Flash")]));
c.define("m_drivers_roccat_hid","SPEED_MODES",c.list(&[S("Breathing single"),S("Wave"),S("Single Flash")]));
c.define("m_drivers_roccat_hid","BRIGHTNESS_MODES",c.list(&[S("Static"),S("Breathing single"),S("Wave"),S("Single Flash")]));
c.define("m_drivers_roccat_hid","LIGHTING_SPEEDS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(D(c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SPEED_MAX")?)-c.num(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SPEED_MIN")?)),D(1.0)))]),c.func(v_callback_24,false,Some(this),&[])])?);
c.define("m_drivers_roccat_hid","LIGHTING_BRIGHTNESS",c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),D(10.0))]),c.func(v_callback_27,false,Some(this),&[])])?);
c.define("m_drivers_roccat_hid","ZONES",c.list(&[S("Left"),S("Right")]));
c.define("m_drivers_roccat_hid","LIFT_OFF_FOR_CODE",c.new_(c.global("Map"),&[c.list(&[c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LOD")?,S("low"))?,S("Low")]),c.list(&[c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LOD")?,S("high"))?,S("High")])])])?);
c.define("m_drivers_roccat_hid","RoccatRefusedError",{let class=c.class("RoccatRefusedError",c.global("Error"),U,U,&[]);class});
c.define("m_drivers_roccat_hid","RoccatAsleepError",{let class=c.class("RoccatAsleepError",c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatRefusedError")?,U,c.func(v_RoccatAsleepError_constructor_30,false,None,&[]),&[]);class});
c.define("m_drivers_roccat_hid","RoccatHidClient",{let class=c.class("RoccatHidClient",U,c.func(v_RoccatHidClient_fields_324,false,None,&[]),c.func(v_RoccatHidClient_constructor_31,false,None,&[]),&[(true,false,"isSupported",c.func(v_RoccatHidClient_isSupported_33,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RoccatHidClient_getDpiOptions_39,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_RoccatHidClient_getSupportedPollingRates_43,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_RoccatHidClient_getDebounceOptions_45,false,None,&[])),
(false,false,"displayName",c.func(v_RoccatHidClient_displayName_49,false,None,&[])),
(false,false,"deviceBrand",c.func(v_RoccatHidClient_deviceBrand_50,false,None,&[])),
(false,false,"connectionType",c.func(v_RoccatHidClient_connectionType_51,false,None,&[])),
(false,false,"open",c.func(v_RoccatHidClient_open_52,true,None,&[])),
(false,false,"close",c.func(v_RoccatHidClient_close_54,true,None,&[])),
(false,false,"openFor",c.func(v_RoccatHidClient_openFor_58,true,None,&[])),
(false,false,"send",c.func(v_RoccatHidClient_send_66,true,None,&[])),
(false,false,"run",c.func(v_RoccatHidClient_run_69,false,None,&[])),
(false,false,"assertCurrent",c.func(v_RoccatHidClient_assertCurrent_76,false,None,&[])),
(false,false,"delay",c.func(v_RoccatHidClient_delay_78,false,None,&[])),
(false,false,"awaitReply",c.func(v_RoccatHidClient_awaitReply_82,true,None,&[])),
(false,false,"exchange",c.func(v_RoccatHidClient_exchange_85,true,None,&[])),
(false,false,"refused",c.func(v_RoccatHidClient_refused_97,false,None,&[])),
(false,false,"command",c.func(v_RoccatHidClient_command_100,true,None,&[])),
(false,false,"read",c.func(v_RoccatHidClient_read_107,true,None,&[])),
(false,false,"readTable",c.func(v_RoccatHidClient_readTable_119,false,None,&[])),
(false,false,"readInfo",c.func(v_RoccatHidClient_readInfo_121,false,None,&[])),
(false,false,"readLighting",c.func(v_RoccatHidClient_readLighting_123,false,None,&[])),
(false,false,"readBattery",c.func(v_RoccatHidClient_readBattery_125,false,None,&[])),
(false,false,"readSensor",c.func(v_RoccatHidClient_readSensor_127,true,None,&[])),
(false,false,"profileEntry",c.func(v_RoccatHidClient_profileEntry_132,true,None,&[])),
(false,false,"withProfile",c.func(v_RoccatHidClient_withProfile_136,true,None,&[])),
(false,false,"writeBlocks",c.func(v_RoccatHidClient_writeBlocks_146,true,None,&[])),
(false,false,"writeProfile",c.func(v_RoccatHidClient_writeProfile_160,true,None,&[])),
(false,false,"readBack",c.func(v_RoccatHidClient_readBack_180,true,None,&[])),
(false,false,"mismatch",c.func(v_RoccatHidClient_mismatch_184,false,None,&[])),
(false,false,"writeSensor",c.func(v_RoccatHidClient_writeSensor_188,false,None,&[])),
(false,false,"setPollingRate",c.func(v_RoccatHidClient_setPollingRate_197,true,None,&[])),
(false,false,"setDpi",c.func(v_RoccatHidClient_setDpi_201,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_RoccatHidClient_setDpiStageValue_208,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RoccatHidClient_setActiveDpiStage_217,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_RoccatHidClient_setDpiStageCount_222,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_RoccatHidClient_setLiftOffDistance_240,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_RoccatHidClient_setAngleSnapping_245,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_RoccatHidClient_setDebounceTime_249,true,None,&[])),
(false,false,"setLighting",c.func(v_RoccatHidClient_setLighting_262,true,None,&[])),
(false,false,"setProfile",c.func(v_RoccatHidClient_setProfile_275,true,None,&[])),
(false,false,"lightingZones",c.func(v_RoccatHidClient_lightingZones_280,false,None,&[])),
(false,false,"batteryState",c.func(v_RoccatHidClient_batteryState_285,false,None,&[])),
(false,false,"readStatus",c.func(v_RoccatHidClient_readStatus_287,true,None,&[]))]);class});
Ok(U)
}
// hex @ 47
fn v_hex_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_2=Cell::new(U);
store(&v_byte_2,arg(args,0));
{

return Ok(c.concat(&[S("0x"),c.method(c.method(v_byte_2.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S("")]));
}
Ok(U)
}
// callback @ 52
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_6=Cell::new(U);
let v_slot_7=Cell::new(U);
store(&v_dpi_6,arg(args,0));
store(&v_slot_7,arg(args,1));
Ok({if c.truth(B(c.eq(v_dpi_6.get(),Null))){c.list(&[])}else{c.list(&[v_slot_7.get()])}})
}
// enabledSlots @ 51
fn v_enabledSlots_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stages_4=Cell::new(U);
store(&v_stages_4,arg(args,0));
{

return Ok(c.method(v_stages_4.get(),S("flatMap"),&[c.func(v_callback_5,false,Some(this),&[])])?);
}
Ok(U)
}
// enabledSlotAt @ 54
fn v_enabledSlotAt_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_9=Cell::new(U);
let v_position_10=Cell::new(U);
store(&v_sensor_9,arg(args,0));
store(&v_position_10,arg(args,1));
{
let v_slot_11=Cell::new(U);
store(&v_slot_11,c.get(c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlots")?,U,&[c.get(v_sensor_9.get(),S("stages"))?])?,v_position_10.get())?);
if c.truth(B(c.eq(v_slot_11.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: there is no enabled DPI stage "),c.add(v_position_10.get(),D(1.0)),S("")])])?);}
return Ok(v_slot_11.get());
}
Ok(U)
}
// callback @ 61
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_other_14=caps[0];
let v_byte_16=Cell::new(U);
let v_index_17=Cell::new(U);
store(&v_byte_16,arg(args,0));
store(&v_index_17,arg(args,1));
Ok(B(c.eq(v_byte_16.get(),c.get(c.val(v_other_14),v_index_17.get())?)))
}
// sameBytes @ 60
fn v_sameBytes_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_one_13=Cell::new(U);
let v_other_14=c.slot(U);
store(&v_one_13,arg(args,0));
c.assign(v_other_14,arg(args,1));
{

return Ok({let left=B(c.eq(c.get(v_one_13.get(),S("length"))?,c.get(c.val(v_other_14),S("length"))?));if c.truth(left){c.method(v_one_13.get(),S("every"),&[c.func(v_callback_15,false,Some(this),&[v_other_14])])?}else{left}});
}
Ok(U)
}
// callback @ 23
fn v_callback_18(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_effect_19=Cell::new(U);
let v_mode_20=Cell::new(U);
let v_v_21=arg(args,0);store(&v_effect_19,c.get(v_v_21,D(0.0))?);store(&v_mode_20,c.get(v_v_21,D(1.0))?);
Ok(c.list(&[v_mode_20.get(),v_effect_19.get()]))
}
// callback @ 30
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___25=Cell::new(U);
let v_index_26=Cell::new(U);
store(&v___25,arg(args,0));
store(&v_index_26,arg(args,1));
Ok(c.add(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_SPEED_MIN")?,v_index_26.get()))
}
// callback @ 31
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___28=Cell::new(U);
let v_index_29=Cell::new(U);
store(&v___28,arg(args,0));
store(&v_index_29,arg(args,1));
Ok(D(c.num(c.add(v_index_29.get(),D(1.0)))*c.num(D(10.0))))
}
// RoccatAsleepError_constructor @ 43
fn v_RoccatAsleepError_constructor_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.base(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatAsleepError")?,this,&[S("ROCCAT: the mouse does not answer (asleep, switched off or out of range); move it and try again")])?;
}
Ok(U)
}
// RoccatHidClient_constructor @ 88
fn v_RoccatHidClient_constructor_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_32=Cell::new(U);
store(&v_device_32,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_32.get())?};
}
Ok(U)
}
// callback @ 98
fn v_callback_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_usagePage_35=caps[0];
let v_search_36=caps[1];
let v_collection_38=Cell::new(U);
store(&v_collection_38,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_38.get(),S("usagePage"))?,c.val(v_usagePage_35)));if c.truth(left){B(c.eq(c.get(v_collection_38.get(),S("usage"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_CONFIG_USAGE")?))}else{left}};if !c.truth(left){c.method(c.get(v_collection_38.get(),S("children"))?,S("some"),&[c.val(v_search_36)])?}else{left}})
}
// RoccatHidClient_isSupported @ 92
fn v_RoccatHidClient_isSupported_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_34=Cell::new(U);
store(&v_device_34,arg(args,0));
{
let v_usagePage_35=c.slot(U);
let v_search_36=c.slot(U);
if c.truth(B(!c.eq(c.get(v_device_34.get(),S("vendorId"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_VENDOR_ID")?))){return Ok(B(false));}
if c.truth(B(!c.truth(c.method(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_34.get(),S("productId"))?])?))){return Ok(B(false));}
c.assign(v_usagePage_35,c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatConfigUsagePage")?,U,&[c.get(v_device_34.get(),S("productId"))?])?);
c.assign(v_search_36,c.func(v_callback_37,false,Some(this),&[v_usagePage_35,v_search_36]));
return Ok(c.method(c.get(v_device_34.get(),S("collections"))?,S("some"),&[c.val(v_search_36)])?);
}
Ok(U)
}
// RoccatHidClient_getDpiOptions @ 103
fn v_RoccatHidClient_getDpiOptions_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_40=Cell::new(U);
store(&v_options_40,c.list(&[]));
{let v_dpi_42=Cell::new(U);store(&v_dpi_42,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_MIN")?);'v_loop_41: while c.truth(B(c.cmp(v_dpi_42.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_41_next: {let _=c.method(v_options_40.get(),S("push"),&[v_dpi_42.get()])?;}let _={let old=v_dpi_42.get();let new=c.add(old,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STEP")?);store(&v_dpi_42,new);new};}}
return Ok(v_options_40.get());
}
Ok(U)
}
// RoccatHidClient_getSupportedPollingRates @ 109
fn v_RoccatHidClient_getSupportedPollingRates_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_44=Vec::new();v_v_44.extend(c.items(c.method(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_HZ_TO_POLLING_CODE")?,S("keys"),&[])?)?);v_v_44}));
}
Ok(U)
}
// callback @ 113
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___47=Cell::new(U);
let v_ms_48=Cell::new(U);
store(&v___47,arg(args,0));
store(&v_ms_48,arg(args,1));
Ok(v_ms_48.get())
}
// RoccatHidClient_getDebounceOptions @ 112
fn v_RoccatHidClient_getDebounceOptions_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DEBOUNCE_MAX_MS")?,D(1.0)))]),c.func(v_callback_46,false,Some(this),&[])])?);
}
Ok(U)
}
// RoccatHidClient_displayName @ 116
fn v_RoccatHidClient_displayName_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){S("ROCCAT mouse")}else{left}});
}
Ok(U)
}
// RoccatHidClient_deviceBrand @ 120
fn v_RoccatHidClient_deviceBrand_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("ROCCAT"));
}
Ok(U)
}
// RoccatHidClient_connectionType @ 124
fn v_RoccatHidClient_connectionType_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_KONE_PRO_AIR_WIRELESS_PID")?))){S("Wireless")}else{S("Wired")}});
}
Ok(U)
}
// callback @ 129
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RoccatHidClient_open @ 128
fn v_RoccatHidClient_open_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_53,true,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 138
fn v_callback_56(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("synced");c.set(obj,key,B(false))?};
if c.truth(c.get(this,S("onReport"))?){{

let _=c.method(c.get(this,S("device"))?,S("removeEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
let _={let obj=this;let key=S("onReport");c.set(obj,key,Null)?};
}}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// callback @ 147
fn v_callback_57(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RoccatHidClient_close @ 136
fn v_RoccatHidClient_close_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_closing_55=Cell::new(U);
let _={let obj=this;let key=S("generation");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
store(&v_closing_55,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_56,true,Some(this),&[])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_closing_55.get(),S("catch"),&[c.func(v_callback_57,false,Some(this),&[])])?)?};
let _=c.wait(v_closing_55.get())?;
}
Ok(U)
}
// callback @ 158
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_event_61=Cell::new(U);
store(&v_event_61,arg(args,0));
{
let v_report_62=Cell::new(U);
if c.truth({let left=B(!c.truth(c.get(this,S("waitingFor"))?));if !c.truth(left){c.get(this,S("reply"))?}else{left}}){return Ok(U);}
store(&v_report_62,c.new_(c.global("Uint8Array"),&[c.get(c.get(v_event_61.get(),S("data"))?,S("buffer"))?,c.get(c.get(v_event_61.get(),S("data"))?,S("byteOffset"))?,c.get(c.get(v_event_61.get(),S("data"))?,S("byteLength"))?])?);
if c.truth(c.method(this,S("waitingFor"),&[v_report_62.get()])?){let _={let obj=this;let key=S("reply");c.set(obj,key,v_report_62.get())?};}
}
Ok(U)
}
// callback @ 171
fn v_callback_64(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sync_63=caps[0];
let v_reply_65=Cell::new(U);
store(&v_reply_65,arg(args,0));
Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatIsReplyTo")?,U,&[c.val(v_sync_63),v_reply_65.get()])?)
}
// RoccatHidClient_openFor @ 150
fn v_RoccatHidClient_openFor_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_59=Cell::new(U);
store(&v_generation_59,arg(args,0));
{

let _=c.method(this,S("assertCurrent"),&[v_generation_59.get()])?;
if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
let _=c.method(this,S("assertCurrent"),&[v_generation_59.get()])?;
if c.truth(B(!c.truth(c.get(this,S("onReport"))?))){{

let _={let obj=this;let key=S("onReport");c.set(obj,key,c.func(v_callback_60,false,Some(this),&[]))?};
let _=c.method(c.get(this,S("device"))?,S("addEventListener"),&[S("inputreport"),c.get(this,S("onReport"))?])?;
}}
if c.truth(B(!c.truth(c.get(this,S("synced"))?))){{
let v_sync_63=c.slot(U);
c.assign(v_sync_63,c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeSync")?,U,&[])?);
let _=c.wait(c.method(this,S("send"),&[c.val(v_sync_63),c.func(v_callback_64,false,Some(this),&[v_sync_63])])?)?;
let _={let obj=this;let key=S("synced");c.set(obj,key,B(true))?};
}}
}
Ok(U)
}
// RoccatHidClient_send @ 176
fn v_RoccatHidClient_send_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_67=Cell::new(U);
let v_matches_68=Cell::new(U);
store(&v_request_67,arg(args,0));
store(&v_matches_68,arg(args,1));
{

let _={let obj=this;let key=S("reply");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("waitingFor");c.set(obj,key,v_matches_68.get())?};
{let result=(||->Result<Flow,V>{{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendReport"),&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_REPORT_ID")?,v_request_67.get()])?)?;
return Ok(Flow::Return(c.wait(c.method(this,S("awaitReply"),&[])?)?));
}Ok(Flow::Next)})();{

let _={let obj=this;let key=S("waitingFor");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("reply");c.set(obj,key,Null)?};
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// callback @ 191
fn v_callback_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_71=caps[0];
let v_task_70=caps[1];


{

let _=c.wait(c.method(this,S("openFor"),&[c.val(v_generation_71)])?)?;
return Ok(c.call(c.val(v_task_70),U,&[c.val(v_generation_71)])?);
}
Ok(U)
}
// callback @ 196
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RoccatHidClient_run @ 189
fn v_RoccatHidClient_run_69(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_70=c.slot(U);
c.assign(v_task_70,arg(args,0));
{
let v_generation_71=c.slot(U);
let v_guarded_72=Cell::new(U);
let v_next_73=Cell::new(U);
c.assign(v_generation_71,c.get(this,S("generation"))?);
store(&v_guarded_72,c.func(v_callback_74,true,Some(this),&[v_generation_71,v_task_70]));
store(&v_next_73,c.method(c.get(this,S("queue"))?,S("then"),&[v_guarded_72.get(),v_guarded_72.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_73.get(),S("catch"),&[c.func(v_callback_75,false,Some(this),&[])])?)?};
return Ok(v_next_73.get());
}
Ok(U)
}
// RoccatHidClient_assertCurrent @ 199
fn v_RoccatHidClient_assertCurrent_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_77=Cell::new(U);
store(&v_generation_77,arg(args,0));
{

if c.truth(B(!c.eq(v_generation_77.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("ROCCAT: the device was closed before the request finished")])?);}
}
Ok(U)
}
// callback @ 204
fn v_callback_80(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_79=caps[0];
let v_resolve_81=Cell::new(U);
store(&v_resolve_81,arg(args,0));
{

let _=c.call(c.global("setTimeout"),U,&[v_resolve_81.get(),c.val(v_ms_79)])?;
}
Ok(U)
}
// RoccatHidClient_delay @ 203
fn v_RoccatHidClient_delay_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_79=c.slot(U);
c.assign(v_ms_79,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_80,false,Some(this),&[v_ms_79])])?);
}
Ok(U)
}
// RoccatHidClient_awaitReply @ 206
fn v_RoccatHidClient_awaitReply_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let v_poll_84=Cell::new(U);store(&v_poll_84,D(0.0));'v_loop_83: while c.truth(B(c.cmp(v_poll_84.get(),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"REPLY_POLLS")?)<0.0)){c.step()?;'v_loop_83_next: {{

if c.truth(c.get(this,S("reply"))?){return Ok(c.get(this,S("reply"))?);}
let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"REPLY_POLL_MS")?])?)?;
}}let _={let old=v_poll_84.get();let new=c.add(old,D(1.0));store(&v_poll_84,new);new};}}
return Ok(Null);
}
Ok(U)
}
// callback @ 219
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_86=caps[0];
let v_reply_93=Cell::new(U);
store(&v_reply_93,arg(args,0));
Ok(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatIsReplyTo")?,U,&[c.val(v_request_86),v_reply_93.get()])?)
}
// RoccatHidClient_exchange @ 218
fn v_RoccatHidClient_exchange_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_86=c.slot(U);
let v_generation_87=Cell::new(U);
let v_what_88=Cell::new(U);
let v_options_89=Cell::new(U);
c.assign(v_request_86,arg(args,0));
store(&v_generation_87,arg(args,1));
store(&v_what_88,arg(args,2));
let v_v_90=arg(args,3);store(&v_options_89,if v_v_90.undef(){c.obj(&[])}else{v_v_90});
{
let v_matches_91=Cell::new(U);
store(&v_matches_91,{let left=c.get(v_options_89.get(),S("matches"))?;if left.nil(){c.func(v_callback_92,false,Some(this),&[v_request_86])}else{left}});
{let v_attempt_95=Cell::new(U);store(&v_attempt_95,D(0.0));'v_loop_94: while c.truth(B(c.cmp(v_attempt_95.get(),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"REQUEST_RETRIES")?)<=0.0)){c.step()?;'v_loop_94_next: {{
let v_reply_96=Cell::new(U);
let _=c.method(this,S("assertCurrent"),&[v_generation_87.get()])?;
store(&v_reply_96,c.wait(c.method(this,S("send"),&[c.val(v_request_86),v_matches_91.get()])?)?);
if c.truth(c.get(v_options_89.get(),S("write"))?){let _=c.wait(c.method(this,S("delay"),&[c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"WRITE_SETTLE_MS")?])?)?;}
if c.truth(v_reply_96.get()){{

if c.truth({let left=c.get(v_options_89.get(),S("write"))?;if c.truth(left){B(c.cmp(v_attempt_95.get(),D(0.0))>0.0)}else{left}}){let _=c.wait(c.method(this,S("delay"),&[D(c.num(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"REPLY_POLL_MS")?)*c.num(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"REPLY_POLLS")?))])?)?;}
let _=c.method(this,S("assertCurrent"),&[v_generation_87.get()])?;
return Ok(v_reply_96.get());
}}
}}let _={let old=v_attempt_95.get();let new=c.add(old,D(1.0));store(&v_attempt_95,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("ROCCAT: the mouse did not answer the "),v_what_88.get(),S("")])])?);
}
Ok(U)
}
// RoccatHidClient_refused @ 237
fn v_RoccatHidClient_refused_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_what_98=Cell::new(U);
let v_status_99=Cell::new(U);
store(&v_what_98,arg(args,0));
store(&v_status_99,arg(args,1));
{

if c.truth({let left={let left=v_status_99.get();if c.truth(left){B(!c.truth(c.get(v_status_99.get(),S("accepted"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_status_99.get(),S("code"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_ERROR")?,S("asleep"))?))}else{left}}){return Ok(c.new_(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatAsleepError")?,&[])?);}
if c.truth({let left=v_status_99.get();if c.truth(left){B(!c.truth(c.get(v_status_99.get(),S("accepted"))?))}else{left}}){return Ok(c.new_(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatRefusedError")?,&[c.concat(&[S("ROCCAT: the mouse refused the "),v_what_98.get(),S(" (error "),c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"hex")?,U,&[c.get(v_status_99.get(),S("code"))?])?,S(")")])])?);}
return Ok(c.new_(c.global("Error"),&[c.concat(&[S("ROCCAT: unexpected answer to the "),v_what_98.get(),S("")])])?);
}
Ok(U)
}
// RoccatHidClient_command @ 245
fn v_RoccatHidClient_command_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_101=Cell::new(U);
let v_generation_102=Cell::new(U);
let v_what_103=Cell::new(U);
store(&v_request_101,arg(args,0));
store(&v_generation_102,arg(args,1));
store(&v_what_103,arg(args,2));
{
let v_reply_104=Cell::new(U);
let v_status_105=Cell::new(U);
store(&v_reply_104,c.wait(c.method(this,S("exchange"),&[v_request_101.get(),v_generation_102.get(),v_what_103.get(),c.obj(&[(S("write"),B(true))])])?)?);
store(&v_status_105,c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeStatus")?,U,&[v_reply_104.get()])?);
if c.truth(B(!c.truth('v_opt_106: {c.get({let optional=v_status_105.get();if optional.nil(){break 'v_opt_106 U;}optional},S("accepted"))?}))){return Err(c.method(this,S("refused"),&[v_what_103.get(),v_status_105.get()])?);}
}
Ok(U)
}
// callback @ 254
fn v_callback_116(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_request_108=caps[0];
let v_isInfo_112=caps[1];
let v_reply_117=Cell::new(U);
store(&v_reply_117,arg(args,0));
{
let v_status_118=Cell::new(U);
if c.truth(B(!c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatIsReplyTo")?,U,&[c.val(v_request_108),v_reply_117.get()])?))){return Ok(B(false));}
store(&v_status_118,c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeStatus")?,U,&[v_reply_117.get()])?);
return Ok(B(!c.truth({let left={let left={let left=c.val(v_isInfo_112);if c.truth(left){v_status_118.get()}else{left}};if c.truth(left){B(!c.truth(c.get(v_status_118.get(),S("accepted"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_status_118.get(),S("code"))?,c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_ERROR")?,S("sync"))?))}else{left}})));
}
Ok(U)
}
// RoccatHidClient_read @ 251
fn v_RoccatHidClient_read_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_request_108=c.slot(U);
let v_decode_109=Cell::new(U);
let v_generation_110=Cell::new(U);
let v_what_111=Cell::new(U);
c.assign(v_request_108,arg(args,0));
store(&v_decode_109,arg(args,1));
store(&v_generation_110,arg(args,2));
store(&v_what_111,arg(args,3));
{
let v_isInfo_112=c.slot(U);
let v_matches_113=Cell::new(U);
let v_reply_114=Cell::new(U);
let v_value_115=Cell::new(U);
c.assign(v_isInfo_112,B(c.eq(c.get(c.val(v_request_108),D(1.0))?,c.get(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeInfoQuery")?,U,&[])?,D(1.0))?)));
store(&v_matches_113,c.func(v_callback_116,false,Some(this),&[v_request_108,v_isInfo_112]));
store(&v_reply_114,c.wait(c.method(this,S("exchange"),&[c.val(v_request_108),v_generation_110.get(),v_what_111.get(),c.obj(&[(S("matches"),v_matches_113.get())])])?)?);
store(&v_value_115,c.call(v_decode_109.get(),U,&[v_reply_114.get()])?);
if c.truth(B(!c.eq(v_value_115.get(),Null))){return Ok(v_value_115.get());}
if c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatIsAsleepInfo")?,U,&[v_reply_114.get()])?){return Err(c.new_(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatAsleepError")?,&[])?);}
return Err(c.method(this,S("refused"),&[v_what_111.get(),c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeStatus")?,U,&[v_reply_114.get()])?])?);
}
Ok(U)
}
// RoccatHidClient_readTable @ 268
fn v_RoccatHidClient_readTable_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_120=Cell::new(U);
store(&v_generation_120,arg(args,0));
{

return Ok(c.method(this,S("read"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeProfileTableQuery")?,U,&[])?,c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeProfileTable")?,v_generation_120.get(),S("profile table read")])?);
}
Ok(U)
}
// RoccatHidClient_readInfo @ 271
fn v_RoccatHidClient_readInfo_121(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_122=Cell::new(U);
store(&v_generation_122,arg(args,0));
{

return Ok(c.method(this,S("read"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeInfoQuery")?,U,&[])?,c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeInfo")?,v_generation_122.get(),S("settings read")])?);
}
Ok(U)
}
// RoccatHidClient_readLighting @ 274
fn v_RoccatHidClient_readLighting_123(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_124=Cell::new(U);
store(&v_generation_124,arg(args,0));
{

return Ok(c.method(this,S("read"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeLightingQuery")?,U,&[])?,c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeLighting")?,v_generation_124.get(),S("lighting read")])?);
}
Ok(U)
}
// RoccatHidClient_readBattery @ 277
fn v_RoccatHidClient_readBattery_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_126=Cell::new(U);
store(&v_generation_126,arg(args,0));
{

return Ok(c.method(this,S("read"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeStatus")?,U,&[])?,c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeBattery")?,v_generation_126.get(),S("battery read")])?);
}
Ok(U)
}
// RoccatHidClient_readSensor @ 281
fn v_RoccatHidClient_readSensor_127(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_128=Cell::new(U);
let v_generation_129=Cell::new(U);
store(&v_profile_128,arg(args,0));
store(&v_generation_129,arg(args,1));
{
let v_sensor_130=Cell::new(U);
let v_v_131=c.wait(c.method(this,S("readInfo"),&[v_generation_129.get()])?)?;store(&v_sensor_130,c.get(v_v_131,S("sensor"))?);
if c.truth(B(!c.eq(c.get(v_sensor_130.get(),S("profile"))?,v_profile_128.get()))){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("ROCCAT: profile "),v_profile_128.get(),S(" was selected, but the mouse answered for profile "),c.get(v_sensor_130.get(),S("profile"))?,S("")])])?);
}}
return Ok(v_sensor_130.get());
}
Ok(U)
}
// RoccatHidClient_profileEntry @ 289
fn v_RoccatHidClient_profileEntry_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_133=Cell::new(U);
let v_generation_134=Cell::new(U);
store(&v_profile_133,arg(args,0));
store(&v_generation_134,arg(args,1));
{
let v_entry_135=Cell::new(U);
store(&v_entry_135,c.get(c.wait(c.method(this,S("readTable"),&[v_generation_134.get()])?)?,D(c.num(v_profile_133.get())-c.num(D(1.0))))?);
if c.truth({let left=B(!c.truth(v_entry_135.get()));if !c.truth(left){B(!c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatProfileInUse")?,U,&[v_entry_135.get()])?))}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: profile "),v_profile_133.get(),S(" is not in use")])])?);}
return Ok(v_entry_135.get());
}
Ok(U)
}
// callback @ 306
fn v_callback_143(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_active_140=caps[0];


Ok(c.method(this,S("command"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeSelectProfile")?,U,&[c.val(v_active_140)])?,c.get(this,S("generation"))?,S("profile selection")])?)
}
// RoccatHidClient_withProfile @ 301
fn v_RoccatHidClient_withProfile_136(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_137=Cell::new(U);
let v_generation_138=Cell::new(U);
let v_work_139=Cell::new(U);
store(&v_profile_137,arg(args,0));
store(&v_generation_138,arg(args,1));
store(&v_work_139,arg(args,2));
{
let v_active_140=c.slot(U);
let v_selectActive_141=Cell::new(U);
let v_result_142=Cell::new(U);
c.assign(v_active_140,c.get(c.get(c.wait(c.method(this,S("readInfo"),&[v_generation_138.get()])?)?,S("sensor"))?,S("profile"))?);
if c.truth(B(c.eq(v_profile_137.get(),c.val(v_active_140)))){return Ok(c.call(v_work_139.get(),U,&[])?);}
store(&v_selectActive_141,c.func(v_callback_143,false,Some(this),&[v_active_140]));
store(&v_result_142,U);
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("command"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeSelectProfile")?,U,&[v_profile_137.get()])?,v_generation_138.get(),S("profile selection")])?)?;
let _={store(&v_result_142,c.wait(c.call(v_work_139.get(),U,&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_144=Cell::new(U);store(&v_error_144,caught);{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.call(v_selectActive_141.get(),U,&[])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_selectError_145=Cell::new(U);store(&v_selectError_145,caught);{

return Err(c.new_(c.global("Error"),&[c.concat(&[S(""),c.get(v_error_144.get(),S("message"))?,S("; selecting profile "),c.val(v_active_140),S(" again failed too ("),c.get(v_selectError_145.get(),S("message"))?,S("), read the device again")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(Flow::Return(v));},Flow::Break=>{return Ok(Flow::Break);},Flow::Continue=>{return Ok(Flow::Continue);}}}
return Err(v_error_144.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.wait(c.call(v_selectActive_141.get(),U,&[])?)?;
return Ok(v_result_142.get());
}
Ok(U)
}
// callback @ 333
fn v_callback_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_152=caps[0];
let v_altered_153=caps[1];
let v_profile_147=caps[2];
let v_request_156=Cell::new(U);
let v_what_157=Cell::new(U);
let v_alters_158=Cell::new(U);
store(&v_request_156,arg(args,0));
store(&v_what_157,arg(args,1));
store(&v_alters_158,arg(args,2));
{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("command"),&[v_request_156.get(),c.val(v_generation_152),v_what_157.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_159=Cell::new(U);store(&v_error_159,caught);{

if c.truth({let left=B(!c.truth(c.val(v_altered_153)));if c.truth(left){{let left=B(!c.truth(v_alters_158.get()));if !c.truth(left){B(c.is_a(v_error_159.get(),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatRefusedError")?))}else{left}}}else{left}}){return Err(v_error_159.get());}
return Err(c.new_(c.global("Error"),&[c.add(c.concat(&[S("ROCCAT: the settings of profile "),c.val(v_profile_147),S(" may have been sent but were not confirmed ("),c.get(v_error_159.get(),S("message"))?,S("); ")]),S("the settings stored on the mouse are unknown, read the device again"))])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _={let old=c.val(v_altered_153);let new={let left=old;if !c.truth(left){v_alters_158.get()}else{left}};c.assign(v_altered_153,new);new};
}
Ok(U)
}
// RoccatHidClient_writeBlocks @ 331
fn v_RoccatHidClient_writeBlocks_146(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_147=c.slot(U);
let v_entry_148=Cell::new(U);
let v_sensor_149=Cell::new(U);
let v_sensorChanged_150=Cell::new(U);
let v_lighting_151=Cell::new(U);
let v_generation_152=c.slot(U);
c.assign(v_profile_147,arg(args,0));
store(&v_entry_148,arg(args,1));
store(&v_sensor_149,arg(args,2));
store(&v_sensorChanged_150,arg(args,3));
store(&v_lighting_151,arg(args,4));
c.assign(v_generation_152,arg(args,5));
{
let v_altered_153=c.slot(U);
let v_step_154=Cell::new(U);
c.assign(v_altered_153,B(false));
store(&v_step_154,c.func(v_callback_155,true,Some(this),&[v_generation_152,v_altered_153,v_profile_147]));
let _=c.wait(c.call(v_step_154.get(),U,&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeProfileEntryWrite")?,U,&[c.val(v_profile_147),v_entry_148.get()])?,S("profile table write"),B(false)])?)?;
let _=c.wait(c.call(v_step_154.get(),U,&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeSensorWrite")?,U,&[v_sensor_149.get()])?,S("sensor settings write"),v_sensorChanged_150.get()])?)?;
if c.truth(v_lighting_151.get()){let _=c.wait(c.call(v_step_154.get(),U,&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeLightingWrite")?,U,&[v_lighting_151.get()])?,S("lighting write"),B(true)])?)?;}
}
Ok(U)
}
// callback @ 357
fn v_callback_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_161=caps[0];
let v_generation_162=caps[1];
let v_withLighting_163=caps[2];
let v_build_164=caps[3];
let v_entry_165=caps[4];


{
let v_before_167=Cell::new(U);
let v_patched_168=Cell::new(U);
let v_sensor_169=Cell::new(U);
let v_lighting_170=Cell::new(U);
let v_sensorChanged_171=Cell::new(U);
let v_after_172=Cell::new(U);
let v_mismatch_173=Cell::new(U);
let v_previousLighting_174=Cell::new(U);
let v_restored_175=Cell::new(U);
store(&v_before_167,c.obj(&[(S("sensor"),c.wait(c.method(this,S("readSensor"),&[c.val(v_profile_161),c.val(v_generation_162)])?)?),
(S("lighting"),{if c.truth(c.val(v_withLighting_163)){c.wait(c.method(this,S("readLighting"),&[c.val(v_generation_162)])?)?}else{Null}})]));
store(&v_patched_168,c.call(c.val(v_build_164),U,&[c.get(v_before_167.get(),S("sensor"))?,c.get(v_before_167.get(),S("lighting"))?])?);
store(&v_sensor_169,{let left='v_opt_176: {c.get({let optional=v_patched_168.get();if optional.nil(){break 'v_opt_176 U;}optional},S("sensor"))?};if left.nil(){c.get(c.get(v_before_167.get(),S("sensor"))?,S("raw"))?}else{left}});
store(&v_lighting_170,{if c.truth({let left={let left='v_opt_177: {c.get({let optional=v_patched_168.get();if optional.nil(){break 'v_opt_177 U;}optional},S("lighting"))?};if c.truth(left){c.get(v_before_167.get(),S("lighting"))?}else{left}};if c.truth(left){B(!c.truth(c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"sameBytes")?,U,&[c.get(v_patched_168.get(),S("lighting"))?,c.get(c.get(v_before_167.get(),S("lighting"))?,S("raw"))?])?))}else{left}}){c.get(v_patched_168.get(),S("lighting"))?}else{Null}});
store(&v_sensorChanged_171,B(!c.truth(c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"sameBytes")?,U,&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatSensorWriteBytes")?,U,&[v_sensor_169.get()])?,c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatSensorWriteBytes")?,U,&[c.get(c.get(v_before_167.get(),S("sensor"))?,S("raw"))?])?])?)));
if c.truth({let left=B(!c.truth(v_sensorChanged_171.get()));if c.truth(left){B(!c.truth(v_lighting_170.get()))}else{left}}){return Ok(v_before_167.get());}
let _=c.wait(c.method(this,S("writeBlocks"),&[c.val(v_profile_161),c.val(v_entry_165),v_sensor_169.get(),v_sensorChanged_171.get(),v_lighting_170.get(),c.val(v_generation_162)])?)?;
store(&v_after_172,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_after_172,c.wait(c.method(this,S("readBack"),&[c.val(v_profile_161),c.val(v_generation_162),B(!c.eq(v_lighting_170.get(),Null))])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_178=Cell::new(U);store(&v_error_178,caught);{

return Err(c.new_(c.global("Error"),&[c.add(c.concat(&[S("ROCCAT: the settings of profile "),c.val(v_profile_161),S(" were accepted but could not be read back ("),c.get(v_error_178.get(),S("message"))?,S("); ")]),S("read the device again to see what is stored"))])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_mismatch_173,c.method(this,S("mismatch"),&[v_sensor_169.get(),v_lighting_170.get(),v_after_172.get()])?);
if c.truth(B(!c.truth(v_mismatch_173.get()))){return Ok(c.obj(&[(S("sensor"),c.get(v_after_172.get(),S("sensor"))?),
(S("lighting"),{let left=c.get(v_after_172.get(),S("lighting"))?;if left.nil(){c.get(v_before_167.get(),S("lighting"))?}else{left}})]));}
store(&v_previousLighting_174,{if c.truth(v_lighting_170.get()){c.get(c.get(v_before_167.get(),S("lighting"))?,S("raw"))?}else{Null}});
store(&v_restored_175,B(false));
{let result=match (||->Result<Flow,V>{{
let v_check_179=Cell::new(U);
let _=c.wait(c.method(this,S("writeBlocks"),&[c.val(v_profile_161),c.val(v_entry_165),c.get(c.get(v_before_167.get(),S("sensor"))?,S("raw"))?,B(true),v_previousLighting_174.get(),c.val(v_generation_162)])?)?;
store(&v_check_179,c.wait(c.method(this,S("readBack"),&[c.val(v_profile_161),c.val(v_generation_162),B(!c.eq(v_lighting_170.get(),Null))])?)?);
let _={store(&v_restored_175,B(c.eq(c.method(this,S("mismatch"),&[c.get(c.get(v_before_167.get(),S("sensor"))?,S("raw"))?,v_previousLighting_174.get(),v_check_179.get()])?,Null)))};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_restored_175,B(false))};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
return Err(c.new_(c.global("Error"),&[c.add(c.concat(&[S("ROCCAT: the "),v_mismatch_173.get(),S(" of profile "),c.val(v_profile_161),S(" read back different from what was written; ")]),{if c.truth(v_restored_175.get()){S("the previous settings were written back and read back as written")}else{S("writing the previous settings back was not confirmed, read the device again")}})])?);
}
Ok(U)
}
// RoccatHidClient_writeProfile @ 355
fn v_RoccatHidClient_writeProfile_160(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_161=c.slot(U);
let v_generation_162=c.slot(U);
let v_withLighting_163=c.slot(U);
let v_build_164=c.slot(U);
c.assign(v_profile_161,arg(args,0));
c.assign(v_generation_162,arg(args,1));
c.assign(v_withLighting_163,arg(args,2));
c.assign(v_build_164,arg(args,3));
{
let v_entry_165=c.slot(U);
c.assign(v_entry_165,c.wait(c.method(this,S("profileEntry"),&[c.val(v_profile_161),c.val(v_generation_162)])?)?);
return Ok(c.method(this,S("withProfile"),&[c.val(v_profile_161),c.val(v_generation_162),c.func(v_callback_166,true,Some(this),&[v_profile_161,v_generation_162,v_withLighting_163,v_build_164,v_entry_165])])?);
}
Ok(U)
}
// RoccatHidClient_readBack @ 401
fn v_RoccatHidClient_readBack_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_181=Cell::new(U);
let v_generation_182=Cell::new(U);
let v_withLighting_183=Cell::new(U);
store(&v_profile_181,arg(args,0));
store(&v_generation_182,arg(args,1));
store(&v_withLighting_183,arg(args,2));
{

return Ok(c.obj(&[(S("sensor"),c.wait(c.method(this,S("readSensor"),&[v_profile_181.get(),v_generation_182.get()])?)?),
(S("lighting"),{if c.truth(v_withLighting_183.get()){c.wait(c.method(this,S("readLighting"),&[v_generation_182.get()])?)?}else{Null}})]));
}
Ok(U)
}
// RoccatHidClient_mismatch @ 408
fn v_RoccatHidClient_mismatch_184(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sensor_185=Cell::new(U);
let v_lighting_186=Cell::new(U);
let v_after_187=Cell::new(U);
store(&v_sensor_185,arg(args,0));
store(&v_lighting_186,arg(args,1));
store(&v_after_187,arg(args,2));
{

if c.truth(B(!c.truth(c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"sameBytes")?,U,&[c.get(c.get(v_after_187.get(),S("sensor"))?,S("raw"))?,c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatSensorWriteBytes")?,U,&[v_sensor_185.get()])?])?))){return Ok(S("sensor settings"));}
if c.truth({let left={let left=v_lighting_186.get();if c.truth(left){c.get(v_after_187.get(),S("lighting"))?}else{left}};if c.truth(left){B(!c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatLightingMatchesStored")?,U,&[v_lighting_186.get(),c.get(c.get(v_after_187.get(),S("lighting"))?,S("raw"))?])?))}else{left}}){return Ok(S("lighting"));}
return Ok(Null);
}
Ok(U)
}
// callback @ 419
fn v_callback_194(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_build_189=caps[0];
let v_sensor_195=Cell::new(U);
store(&v_sensor_195,arg(args,0));
{
let v_patch_196=Cell::new(U);
store(&v_patch_196,c.call(c.val(v_build_189),U,&[v_sensor_195.get()])?);
return Ok({if c.truth(v_patch_196.get()){c.obj(&[(S("sensor"),c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatPatchSensor")?,U,&[v_sensor_195.get(),v_patch_196.get()])?)])}else{Null}});
}
Ok(U)
}
// callback @ 417
fn v_callback_190(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_build_189=caps[0];
let v_generation_191=Cell::new(U);
store(&v_generation_191,arg(args,0));
{
let v_profile_192=Cell::new(U);
let v_written_193=Cell::new(U);
store(&v_profile_192,c.get(c.get(c.wait(c.method(this,S("readInfo"),&[v_generation_191.get()])?)?,S("sensor"))?,S("profile"))?);
store(&v_written_193,c.wait(c.method(this,S("writeProfile"),&[v_profile_192.get(),v_generation_191.get(),B(false),c.func(v_callback_194,false,Some(this),&[v_build_189])])?)?);
return Ok(c.get(v_written_193.get(),S("sensor"))?);
}
Ok(U)
}
// RoccatHidClient_writeSensor @ 416
fn v_RoccatHidClient_writeSensor_188(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_build_189=c.slot(U);
c.assign(v_build_189,arg(args,0));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_190,true,Some(this),&[v_build_189])])?);
}
Ok(U)
}
// callback @ 429
fn v_callback_200(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_198=caps[0];


Ok(c.obj(&[(S("pollingRateHz"),c.val(v_hz_198))]))
}
// RoccatHidClient_setPollingRate @ 426
fn v_RoccatHidClient_setPollingRate_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_198=c.slot(U);
c.assign(v_hz_198,arg(args,0));
{
let v_sensor_199=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_HZ_TO_POLLING_CODE")?,S("has"),&[c.val(v_hz_198)])?))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: "),c.val(v_hz_198),S(" Hz is not a polling rate of this mouse")])])?);}
store(&v_sensor_199,c.wait(c.method(this,S("writeSensor"),&[c.func(v_callback_200,false,Some(this),&[v_hz_198])])?)?);
return Ok({let left=c.get(v_sensor_199.get(),S("pollingRateHz"))?;if left.nil(){c.val(v_hz_198)}else{left}});
}
Ok(U)
}
// callback @ 435
fn v_callback_204(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_202=caps[0];
let v_current_205=Cell::new(U);
store(&v_current_205,arg(args,0));
{
let v_stages_206=Cell::new(U);
store(&v_stages_206,c.list(&{let mut v_v_207=Vec::new();v_v_207.extend(c.items(c.get(v_current_205.get(),S("stages"))?)?);v_v_207}));
let _={let obj=v_stages_206.get();let key=c.get(v_current_205.get(),S("activeStage"))?;c.set(obj,key,c.val(v_dpi_202))?};
return Ok(c.obj(&[(S("stages"),v_stages_206.get())]));
}
Ok(U)
}
// RoccatHidClient_setDpi @ 433
fn v_RoccatHidClient_setDpi_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_202=c.slot(U);
c.assign(v_dpi_202,arg(args,0));
{
let v_sensor_203=Cell::new(U);
let _=c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatValidateDpi")?,U,&[c.val(v_dpi_202)])?;
store(&v_sensor_203,c.wait(c.method(this,S("writeSensor"),&[c.func(v_callback_204,false,Some(this),&[v_dpi_202])])?)?);
return Ok({let left=c.get(c.get(v_sensor_203.get(),S("stages"))?,c.get(v_sensor_203.get(),S("activeStage"))?)?;if left.nil(){c.val(v_dpi_202)}else{left}});
}
Ok(U)
}
// callback @ 445
fn v_callback_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_position_209=caps[0];
let v_dpi_210=caps[1];
let v_current_213=Cell::new(U);
store(&v_current_213,arg(args,0));
{
let v_slot_214=Cell::new(U);
let v_stages_215=Cell::new(U);
store(&v_slot_214,c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlotAt")?,U,&[v_current_213.get(),c.val(v_position_209)])?);
store(&v_stages_215,c.list(&{let mut v_v_216=Vec::new();v_v_216.extend(c.items(c.get(v_current_213.get(),S("stages"))?)?);v_v_216}));
let _={let obj=v_stages_215.get();let key=v_slot_214.get();c.set(obj,key,c.val(v_dpi_210))?};
return Ok(c.obj(&[(S("stages"),v_stages_215.get())]));
}
Ok(U)
}
// RoccatHidClient_setDpiStageValue @ 443
fn v_RoccatHidClient_setDpiStageValue_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_position_209=c.slot(U);
let v_dpi_210=c.slot(U);
c.assign(v_position_209,arg(args,0));
c.assign(v_dpi_210,arg(args,1));
{
let v_sensor_211=Cell::new(U);
let _=c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatValidateDpi")?,U,&[c.val(v_dpi_210)])?;
store(&v_sensor_211,c.wait(c.method(this,S("writeSensor"),&[c.func(v_callback_212,false,Some(this),&[v_position_209,v_dpi_210])])?)?);
return Ok({let left=c.get(c.get(v_sensor_211.get(),S("stages"))?,{let left=c.get(c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlots")?,U,&[c.get(v_sensor_211.get(),S("stages"))?])?,c.val(v_position_209))?;if left.nil(){D(-c.num(D(1.0)))}else{left}})?;if left.nil(){c.val(v_dpi_210)}else{left}});
}
Ok(U)
}
// callback @ 457
fn v_callback_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_position_218=caps[0];
let v_current_221=Cell::new(U);
store(&v_current_221,arg(args,0));
Ok(c.obj(&[(S("activeStage"),c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlotAt")?,U,&[v_current_221.get(),c.val(v_position_218)])?)]))
}
// RoccatHidClient_setActiveDpiStage @ 454
fn v_RoccatHidClient_setActiveDpiStage_217(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_position_218=c.slot(U);
c.assign(v_position_218,arg(args,0));
{
let v_sensor_219=Cell::new(U);
if c.truth({let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_position_218)])?));if !c.truth(left){B(c.cmp(c.val(v_position_218),D(0.0))<0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: there is no enabled DPI stage "),c.add(c.val(v_position_218),D(1.0)),S("")])])?);}
store(&v_sensor_219,c.wait(c.method(this,S("writeSensor"),&[c.func(v_callback_220,false,Some(this),&[v_position_218])])?)?);
return Ok(c.method(c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlots")?,U,&[c.get(v_sensor_219.get(),S("stages"))?])?,S("indexOf"),&[c.get(v_sensor_219.get(),S("activeStage"))?])?);
}
Ok(U)
}
// callback @ 475
fn v_callback_232(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_233=Cell::new(U);
store(&v_dpi_233,arg(args,0));
Ok(B(!c.eq(v_dpi_233.get(),Null)))
}
// callback @ 479
fn v_callback_237(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_current_226=caps[0];
let v_candidate_238=Cell::new(U);
store(&v_candidate_238,arg(args,0));
Ok(B(!c.eq(v_candidate_238.get(),c.get(c.val(v_current_226),S("activeStage"))?)))
}
// callback @ 469
fn v_callback_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_223=caps[0];
let v_current_226=c.slot(U);
c.assign(v_current_226,arg(args,0));
{
let v_stages_227=Cell::new(U);
let v_enabled_228=Cell::new(U);
store(&v_stages_227,c.list(&{let mut v_v_229=Vec::new();v_v_229.extend(c.items(c.get(c.val(v_current_226),S("stages"))?)?);v_v_229}));
store(&v_enabled_228,c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlots")?,U,&[v_stages_227.get()])?);
{let v_slot_231=Cell::new(U);store(&v_slot_231,D(0.0));'v_loop_230: while c.truth({let left=B(c.cmp(v_slot_231.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?)<0.0);if c.truth(left){B(c.cmp(c.get(v_enabled_228.get(),S("length"))?,c.val(v_count_223))<0.0)}else{left}}){c.step()?;'v_loop_230_next: {{

if c.truth(B(!c.eq(c.get(v_stages_227.get(),v_slot_231.get())?,Null))){break 'v_loop_230_next;}
let _={let obj=v_stages_227.get();let key=v_slot_231.get();c.set(obj,key,{let left=c.method(c.method(c.list(&{let mut v_v_234=Vec::new();v_v_234.extend(c.items(c.method(v_stages_227.get(),S("slice"),&[D(0.0),v_slot_231.get()])?)?);v_v_234}),S("reverse"),&[])?,S("find"),&[c.func(v_callback_232,false,Some(this),&[])])?;if left.nil(){D(800.0)}else{left}})?};
let _={store(&v_enabled_228,c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlots")?,U,&[v_stages_227.get()])?)};
}}let _={let old=v_slot_231.get();let new=c.add(old,D(1.0));store(&v_slot_231,new);new};}}
{'v_loop_235: while c.truth(B(c.cmp(c.get(v_enabled_228.get(),S("length"))?,c.val(v_count_223))>0.0)){c.step()?;'v_loop_235_next: {{
let v_slot_236=Cell::new(U);
store(&v_slot_236,c.method(c.method(c.list(&{let mut v_v_239=Vec::new();v_v_239.extend(c.items(v_enabled_228.get())?);v_v_239}),S("reverse"),&[])?,S("find"),&[c.func(v_callback_237,false,Some(this),&[v_current_226])])?);
let _={let obj=v_stages_227.get();let key=v_slot_236.get();c.set(obj,key,Null)?};
let _={store(&v_enabled_228,c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlots")?,U,&[v_stages_227.get()])?)};
}}}}
return Ok(c.obj(&[(S("stages"),v_stages_227.get())]));
}
Ok(U)
}
// RoccatHidClient_setDpiStageCount @ 465
fn v_RoccatHidClient_setDpiStageCount_222(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_223=c.slot(U);
c.assign(v_count_223,arg(args,0));
{
let v_sensor_224=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_223)])?));if !c.truth(left){B(c.cmp(c.val(v_count_223),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_223),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: "),c.val(v_count_223),S(" is not 1-"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?,S(" DPI stages")])])?);
}}
store(&v_sensor_224,c.wait(c.method(this,S("writeSensor"),&[c.func(v_callback_225,false,Some(this),&[v_count_223])])?)?);
return Ok(c.get(c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlots")?,U,&[c.get(v_sensor_224.get(),S("stages"))?])?,S("length"))?);
}
Ok(U)
}
// callback @ 491
fn v_callback_244(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_242=caps[0];


Ok(c.obj(&[(S("liftOff"),c.val(v_code_242))]))
}
// RoccatHidClient_setLiftOffDistance @ 487
fn v_RoccatHidClient_setLiftOffDistance_240(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_distance_241=Cell::new(U);
store(&v_distance_241,arg(args,0));
{
let v_code_242=c.slot(U);
let v_sensor_243=Cell::new(U);
if c.truth(B(c.eq(v_distance_241.get(),S("Medium")))){return Err(c.new_(c.global("RangeError"),&[S("ROCCAT: the lift-off distance is Low or High")])?);}
c.assign(v_code_242,{if c.truth(B(c.eq(v_distance_241.get(),S("Low")))){c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LOD")?,S("low"))?}else{c.get(c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LOD")?,S("high"))?}});
store(&v_sensor_243,c.wait(c.method(this,S("writeSensor"),&[c.func(v_callback_244,false,Some(this),&[v_code_242])])?)?);
return Ok({let left=c.method(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"LIFT_OFF_FOR_CODE")?,S("get"),&[c.get(v_sensor_243.get(),S("liftOff"))?])?;if left.nil(){v_distance_241.get()}else{left}});
}
Ok(U)
}
// callback @ 495
fn v_callback_248(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_246=caps[0];


Ok(c.obj(&[(S("angleSnapping"),c.val(v_enabled_246))]))
}
// RoccatHidClient_setAngleSnapping @ 494
fn v_RoccatHidClient_setAngleSnapping_245(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_246=c.slot(U);
c.assign(v_enabled_246,arg(args,0));
{
let v_sensor_247=Cell::new(U);
store(&v_sensor_247,c.wait(c.method(this,S("writeSensor"),&[c.func(v_callback_248,false,Some(this),&[v_enabled_246])])?)?);
return Ok(c.get(v_sensor_247.get(),S("angleSnapping"))?);
}
Ok(U)
}
// callback @ 514
fn v_callback_259(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_250=caps[0];
let v_sensor_260=Cell::new(U);
store(&v_sensor_260,arg(args,0));
Ok(c.obj(&[(S("sensor"),c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatPatchSensor")?,U,&[v_sensor_260.get(),c.obj(&[(S("debounceMs"),c.val(v_milliseconds_250))])])?)]))
}
// callback @ 506
fn v_callback_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_milliseconds_250=caps[0];
let v_generation_252=Cell::new(U);
store(&v_generation_252,arg(args,0));
{
let v_table_253=Cell::new(U);
let v_stored_254=Cell::new(U);
let v_done_255=Cell::new(U);
store(&v_table_253,c.wait(c.method(this,S("readTable"),&[v_generation_252.get()])?)?);
store(&v_stored_254,c.val(v_milliseconds_250));
store(&v_done_255,c.list(&[]));
{let v_profile_257=Cell::new(U);store(&v_profile_257,D(1.0));'v_loop_256: while c.truth(B(c.cmp(v_profile_257.get(),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_COUNT")?)<=0.0)){c.step()?;'v_loop_256_next: {{

if c.truth(B(!c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatProfileInUse")?,U,&[c.get(v_table_253.get(),D(c.num(v_profile_257.get())-c.num(D(1.0))))?])?))){break 'v_loop_256_next;}
{let result=match (||->Result<Flow,V>{{
let v_written_258=Cell::new(U);
store(&v_written_258,c.wait(c.method(this,S("writeProfile"),&[v_profile_257.get(),v_generation_252.get(),B(false),c.func(v_callback_259,false,Some(this),&[v_milliseconds_250])])?)?);
let _={store(&v_stored_254,c.get(c.get(v_written_258.get(),S("sensor"))?,S("debounceMs"))?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_261=Cell::new(U);store(&v_error_261,caught);{

if c.truth(B(c.eq(c.get(v_done_255.get(),S("length"))?,D(0.0)))){return Err(v_error_261.get());}
return Err(c.new_(c.global("Error"),&[c.add(c.concat(&[S(""),c.get(v_error_261.get(),S("message"))?,S(" (profile "),c.method(v_done_255.get(),S("join"),&[S(", ")])?,S(" already "),{if c.truth(B(c.eq(c.get(v_done_255.get(),S("length"))?,D(1.0)))){S("has")}else{S("have")}},S(" ")]),c.concat(&[S(""),c.val(v_milliseconds_250),S(" ms; the profiles after profile "),v_profile_257.get(),S(" were not changed)")]))])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_256;},Flow::Continue=>{break 'v_loop_256_next;}}}
let _=c.method(v_done_255.get(),S("push"),&[v_profile_257.get()])?;
}}let _={let old=v_profile_257.get();let new=c.add(old,D(1.0));store(&v_profile_257,new);new};}}
return Ok(v_stored_254.get());
}
Ok(U)
}
// RoccatHidClient_setDebounceTime @ 502
fn v_RoccatHidClient_setDebounceTime_249(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_250=c.slot(U);
c.assign(v_milliseconds_250,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_milliseconds_250)])?));if !c.truth(left){B(c.cmp(c.val(v_milliseconds_250),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_milliseconds_250),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: a debounce time of "),c.val(v_milliseconds_250),S(" ms is not 0-"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DEBOUNCE_MAX_MS")?,S("")])])?);
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_251,true,Some(this),&[v_milliseconds_250])])?);
}
Ok(U)
}
// callback @ 557
fn v_callback_272(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_patch_265=caps[0];
let v__sensor_273=Cell::new(U);
let v_current_274=Cell::new(U);
store(&v__sensor_273,arg(args,0));
store(&v_current_274,arg(args,1));
Ok({if c.truth(v_current_274.get()){c.obj(&[(S("lighting"),c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatPatchLighting")?,U,&[v_current_274.get(),c.val(v_patch_265)])?)])}else{Null}})
}
// callback @ 555
fn v_callback_268(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_patch_265=caps[0];
let v_generation_269=Cell::new(U);
store(&v_generation_269,arg(args,0));
{
let v_profile_270=Cell::new(U);
let v_written_271=Cell::new(U);
store(&v_profile_270,c.get(c.get(c.wait(c.method(this,S("readInfo"),&[v_generation_269.get()])?)?,S("sensor"))?,S("profile"))?);
store(&v_written_271,c.wait(c.method(this,S("writeProfile"),&[v_profile_270.get(),v_generation_269.get(),B(true),c.func(v_callback_272,false,Some(this),&[v_patch_265])])?)?);
return Ok(c.get(v_written_271.get(),S("lighting"))?);
}
Ok(U)
}
// RoccatHidClient_setLighting @ 536
fn v_RoccatHidClient_setLighting_262(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_263=Cell::new(U);
store(&v_lighting_263,arg(args,0));
{
let v_zone_264=Cell::new(U);
let v_patch_265=c.slot(U);
let v_stored_266=Cell::new(U);
store(&v_zone_264,c.method(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"ZONES")?,S("indexOf"),&[c.get(v_lighting_263.get(),S("zone"))?])?);
if c.truth(B(c.cmp(v_zone_264.get(),D(0.0))<0.0)){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: there is no lighting zone \""),c.get(v_lighting_263.get(),S("zone"))?,S("\"")])])?);}
c.assign(v_patch_265,c.obj(&[]));
if c.truth(B(!c.eq(c.get(v_lighting_263.get(),S("mode"))?,Null))){{
let v_effect_267=Cell::new(U);
store(&v_effect_267,c.method(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"EFFECT_FOR_MODE")?,S("get"),&[c.get(v_lighting_263.get(),S("mode"))?])?);
if c.truth(B(c.eq(v_effect_267.get(),U))){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: the mouse has no \""),c.get(v_lighting_263.get(),S("mode"))?,S("\" effect")])])?);}
let _={let obj=c.val(v_patch_265);let key=S("effect");c.set(obj,key,v_effect_267.get())?};
}}
if c.truth(B(!c.loose(c.get(v_lighting_263.get(),S("brightness"))?,Null))){let _={let obj=c.val(v_patch_265);let key=S("brightness");c.set(obj,key,c.get(v_lighting_263.get(),S("brightness"))?)?};}
if c.truth(B(!c.loose(c.get(v_lighting_263.get(),S("speed"))?,Null))){let _={let obj=c.val(v_patch_265);let key=S("speed");c.set(obj,key,c.get(v_lighting_263.get(),S("speed"))?)?};}
if c.truth(B(!c.eq(c.get(v_lighting_263.get(),S("color"))?,Null))){let _={let obj=c.val(v_patch_265);let key={if c.truth(B(c.eq(v_zone_264.get(),D(0.0)))){S("left")}else{S("right")}};c.set(obj,key,c.get(v_lighting_263.get(),S("color"))?)?};}
let _=c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatPatchLighting")?,U,&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatDecodeLightingBlock")?,U,&[c.new_(c.global("Uint8Array"),&[c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_LIGHTING_LENGTH")?])?])?,c.val(v_patch_265)])?;
store(&v_stored_266,c.wait(c.method(this,S("run"),&[c.func(v_callback_268,true,Some(this),&[v_patch_265])])?)?);
return Ok(c.get(c.method(this,S("lightingZones"),&[v_stored_266.get()])?,v_zone_264.get())?);
}
Ok(U)
}
// callback @ 567
fn v_callback_277(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_276=caps[0];
let v_generation_278=Cell::new(U);
store(&v_generation_278,arg(args,0));
{
let v_active_279=Cell::new(U);
let _=c.wait(c.method(this,S("profileEntry"),&[c.val(v_profile_276),v_generation_278.get()])?)?;
let _=c.wait(c.method(this,S("command"),&[c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatEncodeActivateProfile")?,U,&[c.val(v_profile_276)])?,v_generation_278.get(),S("profile switch")])?)?;
store(&v_active_279,c.get(c.get(c.wait(c.method(this,S("readInfo"),&[v_generation_278.get()])?)?,S("sensor"))?,S("profile"))?);
if c.truth(B(!c.eq(v_active_279.get(),c.val(v_profile_276)))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("ROCCAT: the mouse still uses profile "),v_active_279.get(),S(" after switching to profile "),c.val(v_profile_276),S("")])])?);}
return Ok(v_active_279.get());
}
Ok(U)
}
// RoccatHidClient_setProfile @ 563
fn v_RoccatHidClient_setProfile_275(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_276=c.slot(U);
c.assign(v_profile_276,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_profile_276)])?));if !c.truth(left){B(c.cmp(c.val(v_profile_276),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_profile_276),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("ROCCAT: profile "),c.val(v_profile_276),S(" is not 1-"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_PROFILE_COUNT")?,S("")])])?);
}}
return Ok(c.method(this,S("run"),&[c.func(v_callback_277,true,Some(this),&[v_profile_276])])?);
}
Ok(U)
}
// callback @ 578
fn v_callback_283(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_mode_282=caps[0];
let v_lighting_281=caps[1];
let v_zone_284=Cell::new(U);
store(&v_zone_284,arg(args,0));
Ok(c.obj(&[(S("zone"),v_zone_284.get()),
(S("modes"),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"LIGHTING_MODES")?),
(S("mode"),c.val(v_mode_282)),
(S("color"),{if c.truth(B(c.eq(v_zone_284.get(),S("Left")))){c.get(c.val(v_lighting_281),S("left"))?}else{c.get(c.val(v_lighting_281),S("right"))?}}),
(S("color2"),Null),
(S("colorModes"),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"COLOR_MODES")?),
(S("dualColorModes"),c.list(&[])),
(S("reactiveModes"),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"SPEED_MODES")?),
(S("speeds"),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"LIGHTING_SPEEDS")?),
(S("speed"),c.get(c.val(v_lighting_281),S("speed"))?),
(S("brightness"),c.get(c.val(v_lighting_281),S("brightness"))?),
(S("brightnessLevels"),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"LIGHTING_BRIGHTNESS")?),
(S("brightnessModes"),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"BRIGHTNESS_MODES")?)]))
}
// RoccatHidClient_lightingZones @ 576
fn v_RoccatHidClient_lightingZones_280(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_lighting_281=c.slot(U);
c.assign(v_lighting_281,arg(args,0));
{
let v_mode_282=c.slot(U);
c.assign(v_mode_282,{let left=c.method(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"MODE_FOR_EFFECT")?,S("get"),&[c.get(c.val(v_lighting_281),S("effect"))?])?;if left.nil(){Null}else{left}});
return Ok(c.method(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"ZONES")?,S("map"),&[c.func(v_callback_283,false,Some(this),&[v_mode_282,v_lighting_281])])?);
}
Ok(U)
}
// RoccatHidClient_batteryState @ 594
fn v_RoccatHidClient_batteryState_285(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_battery_286=Cell::new(U);
store(&v_battery_286,arg(args,0));
{

if c.truth({let left=B(!c.truth(v_battery_286.get()));if !c.truth(left){B(c.eq(c.get(v_battery_286.get(),S("percent"))?,Null))}else{left}}){return Ok(S("Unknown"));}
if c.truth(c.get(v_battery_286.get(),S("charging"))?){return Ok(S("Charging"));}
if c.truth(c.get(v_battery_286.get(),S("cablePower"))?){return Ok(S("Full"));}
return Ok(S("Discharging"));
}
Ok(U)
}
// callback @ 643
fn v_callback_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_301=Cell::new(U);
store(&v_error_301,arg(args,0));
Ok(v_error_301.get())
}
// callback @ 637
fn v_callback_308(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_303=caps[0];
let v_error_309=Cell::new(U);
store(&v_error_309,arg(args,0));
{

if c.truth(B(!c.eq(c.val(v_generation_303),c.get(this,S("generation"))?))){return Err(v_error_309.get());}
return Ok(Null);
}
Ok(U)
}
// callback @ 632
fn v_callback_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_303=c.slot(U);
c.assign(v_generation_303,arg(args,0));
{
let v_info_304=Cell::new(U);
let v_table_305=Cell::new(U);
let v_lighting_306=Cell::new(U);
let v_battery_307=Cell::new(U);
store(&v_info_304,c.wait(c.method(this,S("readInfo"),&[c.val(v_generation_303)])?)?);
store(&v_table_305,c.wait(c.method(this,S("readTable"),&[c.val(v_generation_303)])?)?);
store(&v_lighting_306,c.wait(c.method(this,S("readLighting"),&[c.val(v_generation_303)])?)?);
store(&v_battery_307,c.wait(c.method(c.method(this,S("readBattery"),&[c.val(v_generation_303)])?,S("catch"),&[c.func(v_callback_308,false,Some(this),&[v_generation_303])])?)?);
return Ok(c.obj(&[(S("info"),v_info_304.get()),
(S("table"),v_table_305.get()),
(S("lighting"),v_lighting_306.get()),
(S("battery"),v_battery_307.get())]));
}
Ok(U)
}
// callback @ 663
fn v_callback_314(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_last_315=Cell::new(U);
let v_entry_316=Cell::new(U);
let v_index_317=Cell::new(U);
store(&v_last_315,arg(args,0));
store(&v_entry_316,arg(args,1));
store(&v_index_317,arg(args,2));
Ok({if c.truth(c.call(c.load("m_roccat_index",super::m_roccat_index::init,"roccatProfileInUse")?,U,&[v_entry_316.get()])?){c.add(v_index_317.get(),D(1.0))}else{v_last_315.get()}})
}
// callback @ 678
fn v_callback_320(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_sensor_295=caps[0];
let v_slot_321=Cell::new(U);
store(&v_slot_321,arg(args,0));
Ok(c.get(c.get(c.val(v_sensor_295),S("stages"))?,v_slot_321.get())?)
}
// RoccatHidClient_readStatus @ 604
fn v_RoccatHidClient_readStatus_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_connection_288=Cell::new(U);
let v_base_289=Cell::new(U);
let v_read_290=Cell::new(U);
let v_info_291=Cell::new(U);
let v_table_292=Cell::new(U);
let v_lighting_293=Cell::new(U);
let v_battery_294=Cell::new(U);
let v_sensor_295=c.slot(U);
let v_slots_296=Cell::new(U);
let v_activeDpiStage_297=Cell::new(U);
let v_profileCount_298=Cell::new(U);
let v_zones_299=Cell::new(U);
store(&v_connection_288,c.method(this,S("connectionType"),&[])?);
store(&v_base_289,c.obj(&[(S("brand"),S("ROCCAT")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("supportsSeparateDpiAxes"),B(false)),
(S("pollingRateHz"),D(0.0)),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),Null),
(S("debounceMs"),Null),
(S("sleepTimeout"),Null),
(S("angleSnapping"),Null),
(S("liftOffDistance"),Null),
(S("connectionType"),v_connection_288.get()),
(S("connectionDetail"),{if c.truth(B(c.eq(v_connection_288.get(),S("Wireless")))){S("2.4 GHz (Stellar Wireless)")}else{S("Wired USB")}}),
(S("motionSync"),Null),
(S("rippleControl"),Null),
(S("firmware"),c.list(&[])),
(S("ui"),c.obj(&[(S("family"),S("roccat")),
(S("hideSleepCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSingleDpi"),B(true))]))]));
store(&v_read_290,c.wait(c.method(c.method(this,S("run"),&[c.func(v_callback_302,true,Some(this),&[])])?,S("catch"),&[c.func(v_callback_300,false,Some(this),&[])])?)?);
if c.truth(B(c.is_a(v_read_290.get(),c.global("Error")))){{

return Ok({let v_obj_310=c.obj(&[]);c.copy(v_obj_310,v_base_289.get())?;
c.set(v_obj_310,S("ui"),{let v_obj_311=c.obj(&[]);c.copy(v_obj_311,c.get(v_base_289.get(),S("ui"))?)?;
c.set(v_obj_311,S("settingsReady"),B(false))?;
c.set(v_obj_311,S("valuesVerified"),B(false))?;
c.set(v_obj_311,S("statusNote"),{if c.truth(B(c.is_a(v_read_290.get(),c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"RoccatAsleepError")?))){S("The mouse does not answer: move it, or switch it on.")}else{c.concat(&[S("The settings could not be read ("),c.get(v_read_290.get(),S("message"))?,S(").")])}})?;v_obj_311})?;v_obj_310});
}}
let v_v_312=v_read_290.get();store(&v_info_291,c.get(v_v_312,S("info"))?);store(&v_table_292,c.get(v_v_312,S("table"))?);store(&v_lighting_293,c.get(v_v_312,S("lighting"))?);store(&v_battery_294,c.get(v_v_312,S("battery"))?);
let v_v_313=v_info_291.get();c.assign(v_sensor_295,c.get(v_v_313,S("sensor"))?);
store(&v_slots_296,c.call(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"enabledSlots")?,U,&[c.get(c.val(v_sensor_295),S("stages"))?])?);
store(&v_activeDpiStage_297,c.method(v_slots_296.get(),S("indexOf"),&[c.get(c.val(v_sensor_295),S("activeStage"))?])?);
store(&v_profileCount_298,c.method(v_table_292.get(),S("reduce"),&[c.func(v_callback_314,false,Some(this),&[]),D(0.0)])?);
store(&v_zones_299,c.method(this,S("lightingZones"),&[v_lighting_293.get()])?);
return Ok({let v_obj_318=c.obj(&[]);c.copy(v_obj_318,v_base_289.get())?;
c.set(v_obj_318,S("batteryPercent"),{let left='v_opt_319: {c.get({let optional=v_battery_294.get();if optional.nil(){break 'v_opt_319 U;}optional},S("percent"))?};if left.nil(){Null}else{left}})?;
c.set(v_obj_318,S("batteryState"),c.method(this,S("batteryState"),&[v_battery_294.get()])?)?;
c.set(v_obj_318,S("dpi"),{let left=c.get(c.get(c.val(v_sensor_295),S("stages"))?,c.get(c.val(v_sensor_295),S("activeStage"))?)?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_318,S("pollingRateHz"),{let left=c.get(c.val(v_sensor_295),S("pollingRateHz"))?;if left.nil(){D(0.0)}else{left}})?;
c.set(v_obj_318,S("activeProfile"),c.get(c.val(v_sensor_295),S("profile"))?)?;
c.set(v_obj_318,S("profileCount"),v_profileCount_298.get())?;
c.set(v_obj_318,S("debounceMs"),c.get(c.val(v_sensor_295),S("debounceMs"))?)?;
c.set(v_obj_318,S("angleSnapping"),c.get(c.val(v_sensor_295),S("angleSnapping"))?)?;
c.set(v_obj_318,S("liftOffDistance"),{let left=c.method(c.load("m_drivers_roccat_hid",super::m_drivers_roccat_hid::init,"LIFT_OFF_FOR_CODE")?,S("get"),&[c.get(c.val(v_sensor_295),S("liftOff"))?])?;if left.nil(){Null}else{left}})?;
c.set(v_obj_318,S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")]))?;
c.set(v_obj_318,S("connectionDetail"),c.concat(&[S(""),c.get(v_base_289.get(),S("connectionDetail"))?,S(" · onboard profile "),c.get(c.val(v_sensor_295),S("profile"))?,S(" of "),v_profileCount_298.get(),S("")]))?;
c.set(v_obj_318,S("dpiStages"),c.method(v_slots_296.get(),S("map"),&[c.func(v_callback_320,false,Some(this),&[v_sensor_295])])?)?;
c.set(v_obj_318,S("activeDpiStage"),{if c.truth(B(c.cmp(v_activeDpiStage_297.get(),D(0.0))>=0.0)){v_activeDpiStage_297.get()}else{U}})?;
c.set(v_obj_318,S("lighting"),c.get(v_zones_299.get(),D(0.0))?)?;
c.set(v_obj_318,S("lightingZones"),v_zones_299.get())?;
c.set(v_obj_318,S("firmware"),c.list(&{let mut v_v_322=Vec::new();v_v_322.push(c.concat(&[S("Mouse "),c.get(v_info_291.get(),S("mouseFirmware"))?,S("")]));v_v_322.extend(c.items({if c.truth(c.get(v_info_291.get(),S("dongleFirmware"))?){c.list(&[c.concat(&[S("Dongle "),c.get(v_info_291.get(),S("dongleFirmware"))?,S("")])])}else{c.list(&[])}})?);v_v_322}))?;
c.set(v_obj_318,S("ui"),{let v_obj_323=c.obj(&[]);c.copy(v_obj_323,c.get(v_base_289.get(),S("ui"))?)?;
c.set(v_obj_323,S("settingsReady"),B(true))?;
c.set(v_obj_323,S("valuesVerified"),B(true))?;
c.set(v_obj_323,S("separateLightingZones"),B(true))?;
c.set(v_obj_323,S("pollingNote"),S("Stored in the active onboard profile."))?;
c.set(v_obj_323,S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STAGE_COUNT")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_MIN")?),
(S("maxDpi"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_MAX")?),
(S("stepDpi"),c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_DPI_STEP")?)]))?;v_obj_323})?;v_obj_318});
}
Ok(U)
}
// RoccatHidClient_fields @ 0
fn v_RoccatHidClient_fields_324(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("generation");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("waitingFor");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("reply");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("onReport");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("synced");c.set(obj,key,B(false))?};
}
Ok(U)
}
