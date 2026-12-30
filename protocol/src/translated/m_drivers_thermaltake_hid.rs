// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/thermaltake/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_thermaltake_hid","hasConfigCollection",c.func(v_hasConfigCollection_1,false,None,&[]));
c.define("m_drivers_thermaltake_hid","hasRebuiltConfigCollection",c.func(v_hasRebuiltConfigCollection_3,false,None,&[]));
c.define("m_drivers_thermaltake_hid","hasShortChannel",c.func(v_hasShortChannel_7,false,None,&[]));
c.define("m_drivers_thermaltake_hid","thermaltakeChannel",c.func(v_thermaltakeChannel_11,false,None,&[]));
c.define("m_drivers_thermaltake_hid","delay",c.func(v_delay_13,false,None,&[]));
c.define("m_drivers_thermaltake_hid","DELAY_MS",c.obj(&[(S("firmware"),D(100.0)),
(S("register"),D(20.0)),
(S("profileRead"),D(150.0)),
(S("beginWrite"),D(100.0)),
(S("flashWrite"),D(400.0)),
(S("endWrite"),D(20.0)),
(S("profileSwitch"),D(300.0))]));
c.define("m_drivers_thermaltake_hid","SHORT_NOTE",c.add(c.add(S("In the browser this mouse can only switch onboard profiles. DPI, polling rate, button "),S("response and angle snapping live in profile blocks that only its settings collection carries, and ")),S("Chrome on Windows hides that collection. Run OpenMouse Bridge to change them.")));
c.define("m_drivers_thermaltake_hid","UNREACHABLE_NOTE",c.add(S("Status only: this is the mouse's keyboard interface. Reconnect and pick the other "),S("Iris Optical RGB entry to switch profiles, or run OpenMouse Bridge to change every setting.")));
c.define("m_drivers_thermaltake_hid","NEEDS_CONFIG",c.add(S("Changing this needs the mouse's settings collection, which Chrome on Windows hides. "),S("Run OpenMouse Bridge to change it.")));
c.define("m_drivers_thermaltake_hid","BRIDGE_REFUSED_NOTE",c.add(S("Status only: this OpenMouse Bridge lists the mouse's settings collection but "),S("cannot read it yet. Update OpenMouse Bridge to change settings.")));
c.define("m_drivers_thermaltake_hid","ThermaltakeHidClient",{let class=c.class("ThermaltakeHidClient",U,c.func(v_ThermaltakeHidClient_fields_119,false,None,&[]),c.func(v_ThermaltakeHidClient_constructor_17,false,None,&[]),&[(true,false,"isSupported",c.func(v_ThermaltakeHidClient_isSupported_19,false,None,&[])),
(false,true,"channel",c.func(v_ThermaltakeHidClient_channel_21,false,None,&[])),
(false,true,"probingRebuiltConfig",c.func(v_ThermaltakeHidClient_probingRebuiltConfig_23,false,None,&[])),
(false,false,"settleRebuiltConfig",c.func(v_ThermaltakeHidClient_settleRebuiltConfig_24,false,None,&[])),
(false,false,"probeRebuiltConfig",c.func(v_ThermaltakeHidClient_probeRebuiltConfig_26,true,None,&[])),
(false,false,"displayName",c.func(v_ThermaltakeHidClient_displayName_29,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_ThermaltakeHidClient_getDpiOptions_31,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_ThermaltakeHidClient_getSupportedPollingRates_35,false,None,&[])),
(false,false,"getDebounceOptions",c.func(v_ThermaltakeHidClient_getDebounceOptions_37,false,None,&[])),
(false,false,"open",c.func(v_ThermaltakeHidClient_open_41,true,None,&[])),
(false,false,"close",c.func(v_ThermaltakeHidClient_close_42,true,None,&[])),
(false,false,"readStatus",c.func(v_ThermaltakeHidClient_readStatus_44,true,None,&[])),
(false,false,"readConfigStatus",c.func(v_ThermaltakeHidClient_readConfigStatus_45,false,None,&[])),
(false,false,"setPollingRate",c.func(v_ThermaltakeHidClient_setPollingRate_49,true,None,&[])),
(false,false,"setDpi",c.func(v_ThermaltakeHidClient_setDpi_51,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_ThermaltakeHidClient_setDpiStageValue_58,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_ThermaltakeHidClient_setActiveDpiStage_66,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_ThermaltakeHidClient_setDpiStageCount_68,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_ThermaltakeHidClient_setAngleSnapping_74,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_ThermaltakeHidClient_setDebounceTime_76,true,None,&[])),
(false,false,"readShortStatus",c.func(v_ThermaltakeHidClient_readShortStatus_78,false,None,&[])),
(false,false,"firmwareLabel",c.func(v_ThermaltakeHidClient_firmwareLabel_81,false,None,&[])),
(false,false,"setProfile",c.func(v_ThermaltakeHidClient_setProfile_82,true,None,&[])),
(false,false,"patchActiveProfile",c.func(v_ThermaltakeHidClient_patchActiveProfile_87,true,None,&[])),
(false,false,"readFirmwareNow",c.func(v_ThermaltakeHidClient_readFirmwareNow_100,true,None,&[])),
(false,false,"readActiveProfileNow",c.func(v_ThermaltakeHidClient_readActiveProfileNow_102,true,None,&[])),
(false,false,"readProfileNow",c.func(v_ThermaltakeHidClient_readProfileNow_104,true,None,&[])),
(false,false,"command",c.func(v_ThermaltakeHidClient_command_107,true,None,&[])),
(false,false,"receiveCommandReply",c.func(v_ThermaltakeHidClient_receiveCommandReply_110,false,None,&[])),
(false,false,"receive",c.func(v_ThermaltakeHidClient_receive_111,true,None,&[])),
(false,false,"run",c.func(v_ThermaltakeHidClient_run_114,false,None,&[]))]);class});
Ok(U)
}
// hasConfigCollection @ 12
fn v_hasConfigCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_2=Cell::new(U);
store(&v_collection_2,arg(args,0));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_collection_2.get(),S("usagePage"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_CONFIG_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_2.get(),S("usage"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_CONFIG_USAGE")?))}else{left}};if c.truth(left){B(c.cmp(c.get(c.get(v_collection_2.get(),S("featureReports"))?,S("length"))?,D(0.0))>0.0)}else{left}};if !c.truth(left){c.method(c.get(v_collection_2.get(),S("children"))?,S("some"),&[c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"hasConfigCollection")?])?}else{left}});
}
Ok(U)
}
// callback @ 26
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_6=Cell::new(U);
store(&v_report_6,arg(args,0));
Ok(B(c.eq(c.get(v_report_6.get(),S("reportId"))?,D(0.0))))
}
// hasRebuiltConfigCollection @ 23
fn v_hasRebuiltConfigCollection_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
{

return Ok({let left={let left={let left={let left={let left=B(c.eq(c.get(v_collection_4.get(),S("usagePage"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_CONFIG_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_4.get(),S("usage"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_CONFIG_USAGE")?))}else{left}};if c.truth(left){B(c.eq(c.get(c.get(v_collection_4.get(),S("featureReports"))?,S("length"))?,D(0.0)))}else{left}};if c.truth(left){c.method(c.get(v_collection_4.get(),S("inputReports"))?,S("every"),&[c.func(v_callback_5,false,Some(this),&[])])?}else{left}};if c.truth(left){B(c.eq(c.get(c.get(v_collection_4.get(),S("outputReports"))?,S("length"))?,D(0.0)))}else{left}};if !c.truth(left){c.method(c.get(v_collection_4.get(),S("children"))?,S("some"),&[c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"hasRebuiltConfigCollection")?])?}else{left}});
}
Ok(U)
}
// callback @ 33
fn v_callback_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_10=Cell::new(U);
store(&v_report_10,arg(args,0));
Ok(B(c.eq(c.get(v_report_10.get(),S("reportId"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_SHORT_REPORT_ID")?)))
}
// hasShortChannel @ 31
fn v_hasShortChannel_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_8=Cell::new(U);
store(&v_collection_8,arg(args,0));
{

return Ok({let left={let left={let left=B(c.eq(c.get(v_collection_8.get(),S("usagePage"))?,D(1.0)));if c.truth(left){B(c.eq(c.get(v_collection_8.get(),S("usage"))?,D(2.0)))}else{left}};if c.truth(left){c.method(c.get(v_collection_8.get(),S("featureReports"))?,S("some"),&[c.func(v_callback_9,false,Some(this),&[])])?}else{left}};if !c.truth(left){c.method(c.get(v_collection_8.get(),S("children"))?,S("some"),&[c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"hasShortChannel")?])?}else{left}});
}
Ok(U)
}
// thermaltakeChannel @ 40
fn v_thermaltakeChannel_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_12=Cell::new(U);
store(&v_device_12,arg(args,0));
{

if c.truth(c.method(c.get(v_device_12.get(),S("collections"))?,S("some"),&[c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"hasConfigCollection")?])?){return Ok(S("config"));}
if c.truth(c.method(c.get(v_device_12.get(),S("collections"))?,S("some"),&[c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"hasShortChannel")?])?){return Ok(S("short"));}
return Ok(Null);
}
Ok(U)
}
// callback @ 399
fn v_callback_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_14=caps[0];
let v_resolve_16=Cell::new(U);
store(&v_resolve_16,arg(args,0));
Ok(c.call(c.global("setTimeout"),U,&[v_resolve_16.get(),c.val(v_ms_14)])?)
}
// delay @ 398
fn v_delay_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_14=c.slot(U);
c.assign(v_ms_14,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_15,false,Some(this),&[v_ms_14])])?);
}
Ok(U)
}
// ThermaltakeHidClient_constructor @ 85
fn v_ThermaltakeHidClient_constructor_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_18=Cell::new(U);
store(&v_device_18,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_18.get())?};
}
Ok(U)
}
// ThermaltakeHidClient_isSupported @ 88
fn v_ThermaltakeHidClient_isSupported_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_20=Cell::new(U);
store(&v_device_20,arg(args,0));
{

return Ok({let left=B(c.eq(c.get(v_device_20.get(),S("vendorId"))?,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_20.get(),S("productId"))?])?}else{left}});
}
Ok(U)
}
// ThermaltakeHidClient_channel @ 91
fn v_ThermaltakeHidClient_channel_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_declared_22=Cell::new(U);
store(&v_declared_22,c.call(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"thermaltakeChannel")?,U,&[c.get(this,S("device"))?])?);
if c.truth({let left=B(c.eq(v_declared_22.get(),S("config")));if !c.truth(left){B(!c.truth(c.get(this,S("probingRebuiltConfig"))?))}else{left}}){return Ok(v_declared_22.get());}
return Ok(S("config"));
}
Ok(U)
}
// ThermaltakeHidClient_probingRebuiltConfig @ 98
fn v_ThermaltakeHidClient_probingRebuiltConfig_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=B(!c.eq(c.get(this,S("rebuiltConfig"))?,S("refused")));if c.truth(left){B(!c.eq(c.call(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"thermaltakeChannel")?,U,&[c.get(this,S("device"))?])?,S("config")))}else{left}};if c.truth(left){c.method(c.get(c.get(this,S("device"))?,S("collections"))?,S("some"),&[c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"hasRebuiltConfigCollection")?])?}else{left}});
}
Ok(U)
}
// callback @ 112
fn v_callback_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("rebuiltProbe");c.set(obj,key,Null)?};
}
Ok(U)
}
// ThermaltakeHidClient_settleRebuiltConfig @ 108
fn v_ThermaltakeHidClient_settleRebuiltConfig_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth({let left=B(!c.eq(c.get(this,S("rebuiltConfig"))?,S("pending")));if !c.truth(left){B(!c.truth(c.get(this,S("probingRebuiltConfig"))?))}else{left}}){return Ok(c.method(c.global("Promise"),S("resolve"),&[])?);}
let _={let obj=this;let key=S("rebuiltProbe");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.method(this,S("probeRebuiltConfig"),&[])?,S("finally"),&[c.func(v_callback_25,false,Some(this),&[])])?}else{left}};c.set(obj,key,new)?;new};
return Ok(c.get(this,S("rebuiltProbe"))?);
}
Ok(U)
}
// callback @ 117
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readActiveProfileNow"),&[])?)
}
// ThermaltakeHidClient_probeRebuiltConfig @ 115
fn v_ThermaltakeHidClient_probeRebuiltConfig_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("run"),&[c.func(v_callback_27,false,Some(this),&[])])?)?;
let _={let obj=this;let key=S("rebuiltConfig");c.set(obj,key,S("answered"))?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_28=Cell::new(U);store(&v_error_28,caught);{

if c.truth({let left=B(!c.truth(B(c.is_a(v_error_28.get(),c.global("Error")))));if !c.truth(left){B(!c.truth(c.method(c.pattern("not declared","i"),S("test"),&[c.get(v_error_28.get(),S("message"))?])?))}else{left}}){return Err(v_error_28.get());}
let _=c.method(c.global("console"),S("warn"),&[S("OpenMouse Bridge could not read the Thermaltake settings collection."),v_error_28.get()])?;
let _={let obj=this;let key=S("rebuiltConfig");c.set(obj,key,S("refused"))?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// ThermaltakeHidClient_displayName @ 127
fn v_ThermaltakeHidClient_displayName_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PRODUCT_NAMES")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if left.nil(){{let left='v_opt_30: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_30 U;}c.method(recv,S("trim"),&[])?}};if !c.truth(left){S("Tt eSPORTS mouse")}else{left}}}else{left}});
}
Ok(U)
}
// ThermaltakeHidClient_getDpiOptions @ 131
fn v_ThermaltakeHidClient_getDpiOptions_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_32=Cell::new(U);
store(&v_options_32,c.list(&[]));
{let v_dpi_34=Cell::new(U);store(&v_dpi_34,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MIN")?);'v_loop_33: while c.truth(B(c.cmp(v_dpi_34.get(),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX")?)<=0.0)){c.step()?;'v_loop_33_next: {let _=c.method(v_options_32.get(),S("push"),&[v_dpi_34.get()])?;}let _={let old=v_dpi_34.get();let new=c.add(old,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_STEP")?);store(&v_dpi_34,new);new};}}
return Ok(v_options_32.get());
}
Ok(U)
}
// ThermaltakeHidClient_getSupportedPollingRates @ 137
fn v_ThermaltakeHidClient_getSupportedPollingRates_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_36=Vec::new();v_v_36.extend(c.items(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_POLLING_RATES")?)?);v_v_36}));
}
Ok(U)
}
// ThermaltakeHidClient_getDebounceOptions @ 140
fn v_ThermaltakeHidClient_getDebounceOptions_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_options_38=Cell::new(U);
store(&v_options_38,c.list(&[]));
{let v_ms_40=Cell::new(U);store(&v_ms_40,c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DEBOUNCE_MIN_MS")?);'v_loop_39: while c.truth(B(c.cmp(v_ms_40.get(),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DEBOUNCE_MAX_MS")?)<=0.0)){c.step()?;'v_loop_39_next: {let _=c.method(v_options_38.get(),S("push"),&[v_ms_40.get()])?;}let _={let old=v_ms_40.get();let new=c.add(old,D(1.0));store(&v_ms_40,new);new};}}
return Ok(v_options_38.get());
}
Ok(U)
}
// ThermaltakeHidClient_open @ 146
fn v_ThermaltakeHidClient_open_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// callback @ 151
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// ThermaltakeHidClient_close @ 150
fn v_ThermaltakeHidClient_close_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(c.get(this,S("queue"))?,S("catch"),&[c.func(v_callback_43,false,Some(this),&[])])?)?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// ThermaltakeHidClient_readStatus @ 155
fn v_ThermaltakeHidClient_readStatus_44(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _=c.wait(c.method(this,S("settleRebuiltConfig"),&[])?)?;
if c.truth(B(c.eq(c.get(this,S("channel"))?,S("short")))){return Ok(c.method(this,S("readShortStatus"),&[])?);}
if c.truth(B(c.eq(c.get(this,S("channel"))?,Null))){{

return Ok(c.method(c.global("Promise"),S("resolve"),&[c.obj(&[(S("brand"),S("Thermaltake")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.obj(&[(S("family"),S("thermaltake")),
(S("settingsReady"),B(false)),
(S("statusNote"),{if c.truth(B(c.eq(c.get(this,S("rebuiltConfig"))?,S("refused")))){c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"BRIDGE_REFUSED_NOTE")?}else{c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"UNREACHABLE_NOTE")?}})])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),Null),
(S("liftOffDistance"),Null),
(S("connectionType"),S("Wired")),
(S("firmware"),c.list(&[]))])])?);
}}
return Ok(c.method(this,S("readConfigStatus"),&[])?);
}
Ok(U)
}
// callback @ 181
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_47=Cell::new(U);
let v_settings_48=Cell::new(U);
if c.truth(B(c.eq(c.get(this,S("firmware"))?,Null))){let _={let obj=this;let key=S("firmware");c.set(obj,key,c.wait(c.method(this,S("readFirmwareNow"),&[])?)?)?};}
store(&v_profile_47,c.wait(c.method(this,S("readActiveProfileNow"),&[])?)?);
store(&v_settings_48,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeDecodeSettings")?,U,&[c.wait(c.method(this,S("readProfileNow"),&[v_profile_47.get()])?)?])?);
return Ok(c.obj(&[(S("brand"),S("Thermaltake")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.obj(&[(S("family"),S("thermaltake")),
(S("hideUnsupportedPollingRates"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideMotionSync"),B(true)),
(S("hideRippleControl"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MIN")?),
(S("maxDpi"),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX")?),
(S("stepDpi"),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_STEP")?)]))])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),c.get(c.get(v_settings_48.get(),S("dpiStages"))?,c.get(v_settings_48.get(),S("activeDpiStage"))?)?),
(S("dpiStages"),c.get(v_settings_48.get(),S("dpiStages"))?),
(S("activeDpiStage"),c.get(v_settings_48.get(),S("activeDpiStage"))?),
(S("pollingRateHz"),{let left=c.get(v_settings_48.get(),S("pollingRateHz"))?;if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),c.add(v_profile_47.get(),D(1.0))),
(S("profileCount"),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_COUNT")?),
(S("angleSnapping"),c.get(v_settings_48.get(),S("angleSnapping"))?),
(S("debounceMs"),c.get(v_settings_48.get(),S("debounceMs"))?),
(S("liftOffDistance"),Null),
(S("connectionType"),S("Wired")),
(S("deviceMode"),S("Onboard")),
(S("firmware"),c.method(this,S("firmwareLabel"),&[])?)]));
}
Ok(U)
}
// ThermaltakeHidClient_readConfigStatus @ 180
fn v_ThermaltakeHidClient_readConfigStatus_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_46,true,Some(this),&[])])?);
}
Ok(U)
}
// ThermaltakeHidClient_setPollingRate @ 223
fn v_ThermaltakeHidClient_setPollingRate_49(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_pollingRateHz_50=Cell::new(U);
store(&v_pollingRateHz_50,arg(args,0));
{

let _=c.wait(c.method(this,S("patchActiveProfile"),&[c.obj(&[(S("pollingRateHz"),v_pollingRateHz_50.get())])])?)?;
return Ok(v_pollingRateHz_50.get());
}
Ok(U)
}
// callback @ 230
fn v_callback_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_53=caps[0];
let v_current_55=Cell::new(U);
store(&v_current_55,arg(args,0));
{
let v_stages_56=Cell::new(U);
store(&v_stages_56,c.list(&{let mut v_v_57=Vec::new();v_v_57.extend(c.items(c.get(v_current_55.get(),S("dpiStages"))?)?);v_v_57}));
let _={let obj=v_stages_56.get();let key=c.get(v_current_55.get(),S("activeDpiStage"))?;c.set(obj,key,c.val(v_value_53))?};
return Ok(c.obj(&[(S("dpiStages"),v_stages_56.get())]));
}
Ok(U)
}
// ThermaltakeHidClient_setDpi @ 228
fn v_ThermaltakeHidClient_setDpi_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_52=Cell::new(U);
store(&v_dpi_52,arg(args,0));
{
let v_value_53=c.slot(U);
c.assign(v_value_53,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeNearestDpi")?,U,&[v_dpi_52.get()])?);
let _=c.wait(c.method(this,S("patchActiveProfile"),&[c.func(v_callback_54,false,Some(this),&[v_value_53])])?)?;
return Ok(c.val(v_value_53));
}
Ok(U)
}
// callback @ 239
fn v_callback_62(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_59=caps[0];
let v_value_61=caps[1];
let v_current_63=Cell::new(U);
store(&v_current_63,arg(args,0));
{
let v_stages_64=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_59)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_59),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_59),c.get(c.get(v_current_63.get(),S("dpiStages"))?,S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Invalid DPI stage "),c.add(c.val(v_stage_59),D(1.0)),S(".")])])?);
}}
store(&v_stages_64,c.list(&{let mut v_v_65=Vec::new();v_v_65.extend(c.items(c.get(v_current_63.get(),S("dpiStages"))?)?);v_v_65}));
let _={let obj=v_stages_64.get();let key=c.val(v_stage_59);c.set(obj,key,c.val(v_value_61))?};
return Ok(c.obj(&[(S("dpiStages"),v_stages_64.get())]));
}
Ok(U)
}
// ThermaltakeHidClient_setDpiStageValue @ 237
fn v_ThermaltakeHidClient_setDpiStageValue_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_59=c.slot(U);
let v_dpi_60=Cell::new(U);
c.assign(v_stage_59,arg(args,0));
store(&v_dpi_60,arg(args,1));
{
let v_value_61=c.slot(U);
c.assign(v_value_61,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeNearestDpi")?,U,&[v_dpi_60.get()])?);
let _=c.wait(c.method(this,S("patchActiveProfile"),&[c.func(v_callback_62,false,Some(this),&[v_stage_59,v_value_61])])?)?;
return Ok(c.val(v_value_61));
}
Ok(U)
}
// ThermaltakeHidClient_setActiveDpiStage @ 249
fn v_ThermaltakeHidClient_setActiveDpiStage_66(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_67=Cell::new(U);
store(&v_stage_67,arg(args,0));
{

let _=c.wait(c.method(this,S("patchActiveProfile"),&[c.obj(&[(S("activeDpiStage"),v_stage_67.get())])])?)?;
return Ok(v_stage_67.get());
}
Ok(U)
}
// callback @ 259
fn v_callback_72(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_73=Cell::new(U);
store(&v_dpi_73,arg(args,0));
Ok({if c.truth(B(c.cmp(v_dpi_73.get(),D(0.0))>0.0)){v_dpi_73.get()}else{c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MIN")?}})
}
// callback @ 258
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_69=caps[0];
let v_current_71=Cell::new(U);
store(&v_current_71,arg(args,0));
Ok(c.obj(&[(S("dpiStages"),c.method(c.method(c.get(v_current_71.get(),S("dpiTable"))?,S("slice"),&[D(0.0),c.val(v_count_69)])?,S("map"),&[c.func(v_callback_72,false,Some(this),&[])])?),
(S("activeDpiStage"),c.method(c.global("Math"),S("min"),&[c.get(v_current_71.get(),S("activeDpiStage"))?,D(c.num(c.val(v_count_69))-c.num(D(1.0)))])?)]))
}
// ThermaltakeHidClient_setDpiStageCount @ 254
fn v_ThermaltakeHidClient_setDpiStageCount_68(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_69=c.slot(U);
c.assign(v_count_69,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_69)])?));if !c.truth(left){B(c.cmp(c.val(v_count_69),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_69),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse supports between 1 and "),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_DPI_MAX_STAGES")?,S(" DPI stages.")])])?);
}}
let _=c.wait(c.method(this,S("patchActiveProfile"),&[c.func(v_callback_70,false,Some(this),&[v_count_69])])?)?;
return Ok(c.val(v_count_69));
}
Ok(U)
}
// ThermaltakeHidClient_setAngleSnapping @ 264
fn v_ThermaltakeHidClient_setAngleSnapping_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_75=Cell::new(U);
store(&v_enabled_75,arg(args,0));
{

let _=c.wait(c.method(this,S("patchActiveProfile"),&[c.obj(&[(S("angleSnapping"),v_enabled_75.get())])])?)?;
return Ok(v_enabled_75.get());
}
Ok(U)
}
// ThermaltakeHidClient_setDebounceTime @ 268
fn v_ThermaltakeHidClient_setDebounceTime_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_77=Cell::new(U);
store(&v_milliseconds_77,arg(args,0));
{

let _=c.wait(c.method(this,S("patchActiveProfile"),&[c.obj(&[(S("debounceMs"),v_milliseconds_77.get())])])?)?;
return Ok(v_milliseconds_77.get());
}
Ok(U)
}
// callback @ 273
fn v_callback_79(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_80=Cell::new(U);
if c.truth(B(c.eq(c.get(this,S("firmware"))?,Null))){let _={let obj=this;let key=S("firmware");c.set(obj,key,c.wait(c.method(this,S("readFirmwareNow"),&[])?)?)?};}
store(&v_profile_80,c.wait(c.method(this,S("readActiveProfileNow"),&[])?)?);
return Ok(c.obj(&[(S("brand"),S("Thermaltake")),
(S("name"),c.method(this,S("displayName"),&[])?),
(S("ui"),c.obj(&[(S("family"),S("thermaltake")),
(S("settingsReady"),B(false)),
(S("hideSignalCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideProcessingCard"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("statusNote"),c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"SHORT_NOTE")?)])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),D(0.0)),
(S("pollingRateHz"),D(0.0)),
(S("activeProfile"),c.add(v_profile_80.get(),D(1.0))),
(S("profileCount"),c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_PROFILE_COUNT")?),
(S("liftOffDistance"),Null),
(S("connectionType"),S("Wired")),
(S("deviceMode"),S("Onboard")),
(S("firmware"),c.method(this,S("firmwareLabel"),&[])?)]));
}
Ok(U)
}
// ThermaltakeHidClient_readShortStatus @ 272
fn v_ThermaltakeHidClient_readShortStatus_78(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("run"),&[c.func(v_callback_79,true,Some(this),&[])])?);
}
Ok(U)
}
// ThermaltakeHidClient_firmwareLabel @ 302
fn v_ThermaltakeHidClient_firmwareLabel_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(B(c.eq(c.get(this,S("firmware"))?,Null))){c.list(&[])}else{c.list(&[c.concat(&[S("Firmware V1."),c.method(c.call(c.global("String"),U,&[c.get(this,S("firmware"))?])?,S("padStart"),&[D(3.0),S("0")])?,S("")])])}});
}
Ok(U)
}
// callback @ 308
fn v_callback_84(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_83=caps[0];


{
let v_index_85=Cell::new(U);
let v_now_86=Cell::new(U);
store(&v_index_85,D(c.num(c.val(v_profile_83))-c.num(D(1.0))));
let _=c.wait(c.method(this,S("command"),&[c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeCommands")?,S("writeActiveProfile"),&[v_index_85.get()])?,c.get(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"DELAY_MS")?,S("profileSwitch"))?])?)?;
let _=c.wait(c.method(this,S("command"),&[c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeCommands")?,S("endWrite"),&[])?,c.get(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"DELAY_MS")?,S("endWrite"))?])?)?;
store(&v_now_86,c.wait(c.method(this,S("readActiveProfileNow"),&[])?)?);
if c.truth(B(!c.eq(v_now_86.get(),v_index_85.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse stayed on profile "),c.add(v_now_86.get(),D(1.0)),S(".")])])?);}
return Ok(c.val(v_profile_83));
}
Ok(U)
}
// ThermaltakeHidClient_setProfile @ 306
fn v_ThermaltakeHidClient_setProfile_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_83=c.slot(U);
c.assign(v_profile_83,arg(args,0));
{

let _=c.wait(c.method(this,S("settleRebuiltConfig"),&[])?)?;
return Ok(c.method(this,S("run"),&[c.func(v_callback_84,true,Some(this),&[v_profile_83])])?);
}
Ok(U)
}
// callback @ 331
fn v_callback_94(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_data_91=caps[0];
let v_byte_95=Cell::new(U);
let v_i_96=Cell::new(U);
store(&v_byte_95,arg(args,0));
store(&v_i_96,arg(args,1));
Ok(B(c.eq(v_byte_95.get(),c.get(c.val(v_data_91),v_i_96.get())?)))
}
// callback @ 344
fn v_callback_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_next_92=caps[0];
let v_byte_98=Cell::new(U);
let v_i_99=Cell::new(U);
store(&v_byte_98,arg(args,0));
store(&v_i_99,arg(args,1));
Ok(B(c.eq(v_byte_98.get(),c.get(c.val(v_next_92),v_i_99.get())?)))
}
// callback @ 325
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_patch_88=caps[0];


{
let v_profile_90=Cell::new(U);
let v_data_91=c.slot(U);
let v_next_92=c.slot(U);
let v_stored_93=Cell::new(U);
if c.truth(B(!c.eq(c.get(this,S("channel"))?,S("config")))){return Err(c.new_(c.global("Error"),&[c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"NEEDS_CONFIG")?])?);}
store(&v_profile_90,c.wait(c.method(this,S("readActiveProfileNow"),&[])?)?);
c.assign(v_data_91,c.wait(c.method(this,S("readProfileNow"),&[v_profile_90.get()])?)?);
c.assign(v_next_92,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeApplySettings")?,U,&[c.val(v_data_91),{if c.truth(B(c.eq(S(c.typeof_(c.val(v_patch_88))),S("function")))){c.call(c.val(v_patch_88),U,&[c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeDecodeSettings")?,U,&[c.val(v_data_91)])?])?}else{c.val(v_patch_88)}}])?);
if c.truth(c.method(c.val(v_next_92),S("every"),&[c.func(v_callback_94,false,Some(this),&[v_data_91])])?){return Ok(U);}
{let result=(||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("command"),&[c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeCommands")?,S("beginWrite"),&[])?,c.get(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"DELAY_MS")?,S("beginWrite"))?])?)?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_ID")?,S("profile"))?,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeEncodeProfileWrite")?,U,&[v_profile_90.get(),c.val(v_next_92)])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"delay")?,U,&[c.get(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"DELAY_MS")?,S("flashWrite"))?])?)?;
}Ok(Flow::Next)})();{

let _=c.wait(c.method(this,S("command"),&[c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeCommands")?,S("endWrite"),&[])?,c.get(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"DELAY_MS")?,S("endWrite"))?])?)?;
}match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_stored_93,c.wait(c.method(this,S("readProfileNow"),&[v_profile_90.get()])?)?);
if c.truth(B(!c.truth(c.method(v_stored_93.get(),S("every"),&[c.func(v_callback_97,false,Some(this),&[v_next_92])])?))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not keep the new settings.")])?);
}}
}
Ok(U)
}
// ThermaltakeHidClient_patchActiveProfile @ 323
fn v_ThermaltakeHidClient_patchActiveProfile_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_patch_88=c.slot(U);
c.assign(v_patch_88,arg(args,0));
{

let _=c.wait(c.method(this,S("settleRebuiltConfig"),&[])?)?;
return Ok(c.method(this,S("run"),&[c.func(v_callback_89,true,Some(this),&[v_patch_88])])?);
}
Ok(U)
}
// ThermaltakeHidClient_readFirmwareNow @ 349
fn v_ThermaltakeHidClient_readFirmwareNow_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("command"),&[c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeCommands")?,S("readFirmware"),&[])?,c.get(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"DELAY_MS")?,S("firmware"))?])?)?;
return Ok(Flow::Return(c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeDecodeFirmware")?,U,&[c.wait(c.method(this,S("receiveCommandReply"),&[])?)?,{let left=c.get(this,S("channel"))?;if left.nil(){S("config")}else{left}}])?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_101=Cell::new(U);store(&v_error_101,caught);{

let _=c.method(c.global("console"),S("warn"),&[S("Could not read Thermaltake firmware."),v_error_101.get()])?;
return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// ThermaltakeHidClient_readActiveProfileNow @ 359
fn v_ThermaltakeHidClient_readActiveProfileNow_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_103=Cell::new(U);
let _=c.wait(c.method(this,S("command"),&[c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeCommands")?,S("readActiveProfile"),&[])?,c.get(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"DELAY_MS")?,S("register"))?])?)?;
store(&v_profile_103,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeDecodeActiveProfile")?,U,&[c.wait(c.method(this,S("receiveCommandReply"),&[])?)?,{let left=c.get(this,S("channel"))?;if left.nil(){S("config")}else{left}}])?);
if c.truth(B(c.eq(v_profile_103.get(),Null))){return Err(c.new_(c.global("Error"),&[S("The mouse did not report its active profile.")])?);}
return Ok(v_profile_103.get());
}
Ok(U)
}
// ThermaltakeHidClient_readProfileNow @ 366
fn v_ThermaltakeHidClient_readProfileNow_104(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_105=Cell::new(U);
store(&v_profile_105,arg(args,0));
{
let v_data_106=Cell::new(U);
let _=c.wait(c.method(this,S("command"),&[c.method(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeCommands")?,S("readProfile"),&[v_profile_105.get()])?,c.get(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"DELAY_MS")?,S("profileRead"))?])?)?;
store(&v_data_106,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeDecodeProfile")?,U,&[c.wait(c.method(this,S("receive"),&[c.get(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_ID")?,S("profile"))?])?)?,v_profile_105.get()])?);
if c.truth(B(!c.truth(v_data_106.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The mouse returned a damaged copy of profile "),c.add(v_profile_105.get(),D(1.0)),S(".")])])?);}
return Ok(v_data_106.get());
}
Ok(U)
}
// ThermaltakeHidClient_command @ 373
fn v_ThermaltakeHidClient_command_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_108=Cell::new(U);
let v_waitMs_109=Cell::new(U);
store(&v_payload_108,arg(args,0));
store(&v_waitMs_109,arg(args,1));
{

if c.truth(B(c.eq(c.get(this,S("channel"))?,S("config")))){let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_ID")?,S("command"))?,v_payload_108.get()])?)?;}else{let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_SHORT_REPORT_ID")?,c.call(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"thermaltakeShortCommand")?,U,&[v_payload_108.get()])?])?)?;}
let _=c.wait(c.call(c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"delay")?,U,&[v_waitMs_109.get()])?)?;
}
Ok(U)
}
// ThermaltakeHidClient_receiveCommandReply @ 380
fn v_ThermaltakeHidClient_receiveCommandReply_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("receive"),&[{if c.truth(B(c.eq(c.get(this,S("channel"))?,S("config")))){c.get(c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_REPORT_ID")?,S("command"))?}else{c.load("m_thermaltake_index",super::m_thermaltake_index::init,"THERMALTAKE_SHORT_REPORT_ID")?}}])?);
}
Ok(U)
}
// ThermaltakeHidClient_receive @ 383
fn v_ThermaltakeHidClient_receive_111(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_112=Cell::new(U);
store(&v_reportId_112,arg(args,0));
{
let v_view_113=Cell::new(U);
store(&v_view_113,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[v_reportId_112.get()])?)?);
return Ok(c.new_(c.global("Uint8Array"),&[c.get(v_view_113.get(),S("buffer"))?,c.get(v_view_113.get(),S("byteOffset"))?,c.get(v_view_113.get(),S("byteLength"))?])?);
}
Ok(U)
}
// callback @ 388
fn v_callback_117(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_action_115=caps[0];


{

if c.truth(B(c.eq(c.get(this,S("channel"))?,Null))){return Err(c.new_(c.global("Error"),&[{if c.truth(B(c.eq(c.get(this,S("rebuiltConfig"))?,S("refused")))){c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"BRIDGE_REFUSED_NOTE")?}else{c.load("m_drivers_thermaltake_hid",super::m_drivers_thermaltake_hid::init,"UNREACHABLE_NOTE")?}}])?);}
let _=c.wait(c.method(this,S("open"),&[])?)?;
return Ok(c.call(c.val(v_action_115),U,&[])?);
}
Ok(U)
}
// callback @ 394
fn v_callback_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// ThermaltakeHidClient_run @ 387
fn v_ThermaltakeHidClient_run_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_action_115=c.slot(U);
c.assign(v_action_115,arg(args,0));
{
let v_result_116=Cell::new(U);
store(&v_result_116,c.method(c.get(this,S("queue"))?,S("then"),&[c.func(v_callback_117,true,Some(this),&[v_action_115])])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_result_116.get(),S("catch"),&[c.func(v_callback_118,false,Some(this),&[])])?)?};
return Ok(v_result_116.get());
}
Ok(U)
}
// ThermaltakeHidClient_fields @ 0
fn v_ThermaltakeHidClient_fields_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("firmware");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("rebuiltConfig");c.set(obj,key,S("pending"))?};
let _={let obj=this;let key=S("rebuiltProbe");c.set(obj,key,Null)?};
}
Ok(U)
}
