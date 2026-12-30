// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/mchose/hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_mchose_hid","POLL_DELAY_MS",D(90.0));
c.define("m_drivers_mchose_hid","POLL_ATTEMPTS",D(20.0));
c.define("m_drivers_mchose_hid","WRITE_SETTLE_MS",D(400.0));
c.define("m_drivers_mchose_hid","PROFILE_SETTLE_MS",D(600.0));
c.define("m_drivers_mchose_hid","SLEEP_SETTLE_MS",D(1500.0));
c.define("m_drivers_mchose_hid","PERFORMANCE_SETTLE_MS",D(2000.0));
c.define("m_drivers_mchose_hid","PERFORMANCE_ATTEMPTS",D(3.0));
c.define("m_drivers_mchose_hid","BUTTON_SETTLE_MS",D(900.0));
c.define("m_drivers_mchose_hid","CONFIG_MEANINGFUL_BYTES",D(20.0));
c.define("m_drivers_mchose_hid","DPI_MIN",D(50.0));
c.define("m_drivers_mchose_hid","DPI_STEP",D(50.0));
c.define("m_drivers_mchose_hid","delay",c.func(v_callback_1,false,Some(this),&[]));
c.define("m_drivers_mchose_hid","MchoseHidClient",{let class=c.class("MchoseHidClient",U,c.func(v_MchoseHidClient_fields_366,false,None,&[]),c.func(v_MchoseHidClient_constructor_37,false,None,&[]),&[(false,true,"isL7UltraFamily",c.func(v_MchoseHidClient_isL7UltraFamily_5,false,None,&[])),
(false,true,"isSharedRealtekReceiver",c.func(v_MchoseHidClient_isSharedRealtekReceiver_7,false,None,&[])),
(false,true,"isUnidentifiedRealtekReceiver",c.func(v_MchoseHidClient_isUnidentifiedRealtekReceiver_8,false,None,&[])),
(false,false,"commandBody",c.func(v_MchoseHidClient_commandBody_9,false,None,&[])),
(false,false,"enqueue",c.func(v_MchoseHidClient_enqueue_33,false,None,&[])),
(true,false,"isSupported",c.func(v_MchoseHidClient_isSupported_39,false,None,&[])),
(false,false,"open",c.func(v_MchoseHidClient_open_45,true,None,&[])),
(false,false,"close",c.func(v_MchoseHidClient_close_46,true,None,&[])),
(false,false,"startNotifications",c.func(v_MchoseHidClient_startNotifications_47,true,None,&[])),
(false,false,"displayName",c.func(v_MchoseHidClient_displayName_48,false,None,&[])),
(false,false,"isWireless",c.func(v_MchoseHidClient_isWireless_51,false,None,&[])),
(false,false,"isWired",c.func(v_MchoseHidClient_isWired_52,false,None,&[])),
(false,false,"requestNow",c.func(v_MchoseHidClient_requestNow_53,true,None,&[])),
(false,false,"request",c.func(v_MchoseHidClient_request_88,false,None,&[])),
(false,false,"nonZero",c.func(v_MchoseHidClient_nonZero_97,false,None,&[])),
(true,false,"looksLikeConfig",c.func(v_MchoseHidClient_looksLikeConfig_103,false,None,&[])),
(false,false,"readConfigPayload",c.func(v_MchoseHidClient_readConfigPayload_106,false,None,&[])),
(false,false,"readConfigPayloadNow",c.func(v_MchoseHidClient_readConfigPayloadNow_108,false,None,&[])),
(false,false,"updateConfig",c.func(v_MchoseHidClient_updateConfig_110,true,None,&[])),
(false,false,"confirmsDpiWrite",c.func(v_MchoseHidClient_confirmsDpiWrite_124,false,None,&[])),
(false,false,"linkRates",c.func(v_MchoseHidClient_linkRates_135,false,None,&[])),
(false,false,"readStatus",c.func(v_MchoseHidClient_readStatus_137,true,None,&[])),
(false,false,"getDpiOptions",c.func(v_MchoseHidClient_getDpiOptions_201,false,None,&[])),
(false,false,"setPollingRate",c.func(v_MchoseHidClient_setPollingRate_206,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_MchoseHidClient_setActiveDpiStage_213,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_MchoseHidClient_setDpiStageValue_220,false,None,&[])),
(false,true,"setDpiStageAxes",c.func(v_MchoseHidClient_setDpiStageAxes_223,false,None,&[])),
(false,false,"setStageDpi",c.func(v_MchoseHidClient_setStageDpi_228,true,None,&[])),
(false,false,"setProfile",c.func(v_MchoseHidClient_setProfile_243,true,None,&[])),
(false,false,"writePerformance",c.func(v_MchoseHidClient_writePerformance_252,true,None,&[])),
(false,false,"currentLiftOffIndex",c.func(v_MchoseHidClient_currentLiftOffIndex_266,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_MchoseHidClient_setLiftOffDistance_269,true,None,&[])),
(false,false,"setMotionSync",c.func(v_MchoseHidClient_setMotionSync_279,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_MchoseHidClient_setAngleSnapping_284,true,None,&[])),
(false,false,"setRippleControl",c.func(v_MchoseHidClient_setRippleControl_289,true,None,&[])),
(false,false,"getPowerModes",c.func(v_MchoseHidClient_getPowerModes_294,false,None,&[])),
(false,false,"setPowerMode",c.func(v_MchoseHidClient_setPowerMode_296,true,None,&[])),
(false,false,"setAngleTuning",c.func(v_MchoseHidClient_setAngleTuning_302,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_MchoseHidClient_setDpiStageCount_308,true,None,&[])),
(false,false,"readProfileNames",c.func(v_MchoseHidClient_readProfileNames_314,true,None,&[])),
(false,false,"labelMacros",c.func(v_MchoseHidClient_labelMacros_322,true,None,&[])),
(false,false,"getButtonOptions",c.func(v_MchoseHidClient_getButtonOptions_330,false,None,&[])),
(false,false,"setButtonMapping",c.func(v_MchoseHidClient_setButtonMapping_333,true,None,&[])),
(false,false,"getSleepOptions",c.func(v_MchoseHidClient_getSleepOptions_348,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_MchoseHidClient_getDebounceMaxMs_350,false,None,&[])),
(false,false,"setSleepTimeout",c.func(v_MchoseHidClient_setSleepTimeout_351,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_MchoseHidClient_setDebounceTime_361,true,None,&[])),
(false,false,"setDpi",c.func(v_MchoseHidClient_setDpi_364,false,None,&[]))]);class});
Ok(U)
}
// callback @ 34
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_2=caps[0];
let v_resolve_4=Cell::new(U);
store(&v_resolve_4,arg(args,0));
{

let _=c.call(c.global("setTimeout"),U,&[v_resolve_4.get(),c.val(v_ms_2)])?;
}
Ok(U)
}
// callback @ 34
fn v_callback_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_2=c.slot(U);
c.assign(v_ms_2,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_3,false,Some(this),&[v_ms_2])])?)
}
// MchoseHidClient_isL7UltraFamily @ 41
fn v_MchoseHidClient_isL7UltraFamily_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseL7UltraFamilyIsProductId")?,U,&['v_opt_6: {c.get({let optional=c.get(this,S("cachedProduct"))?;if optional.nil(){break 'v_opt_6 U;}optional},S("productId"))?}])?);
}
Ok(U)
}
// MchoseHidClient_isSharedRealtekReceiver @ 44
fn v_MchoseHidClient_isSharedRealtekReceiver_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchoseRealtek"))?));if c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LINK_PRODUCT_IDS")?,S("receiver8k"))?))}else{left}});
}
Ok(U)
}
// MchoseHidClient_isUnidentifiedRealtekReceiver @ 48
fn v_MchoseHidClient_isUnidentifiedRealtekReceiver_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left={let left=c.get(this,S("isSharedRealtekReceiver"))?;if c.truth(left){B(c.eq(c.get(this,S("receiverProductId"))?,Null))}else{left}};if c.truth(left){B(c.eq(c.get(this,S("cachedProduct"))?,Null))}else{left}});
}
Ok(U)
}
// callback @ 58
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_item_22=Cell::new(U);
store(&v_item_22,arg(args,0));
Ok(B(c.eq(c.get(v_item_22.get(),S("reportId"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_REPORT_ID")?)))
}
// callback @ 60
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_sum_25=Cell::new(U);
let v_item_26=Cell::new(U);
store(&v_sum_25,arg(args,0));
store(&v_item_26,arg(args,1));
Ok(c.add(v_sum_25.get(),D(c.num(c.get(v_item_26.get(),S("reportSize"))?)*c.num(c.get(v_item_26.get(),S("reportCount"))?))))
}
// callback @ 57
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportBytes_13=caps[0];
let v_collection_18=Cell::new(U);
store(&v_collection_18,arg(args,0));
{
let v_report_19=Cell::new(U);
store(&v_report_19,'v_opt_20: {{let recv=c.get(v_collection_18.get(),S("featureReports"))?;if recv.nil(){break 'v_opt_20 U;}c.method(recv,S("find"),&[c.func(v_callback_21,false,Some(this),&[])])?}});
if c.truth(v_report_19.get()){{
let v_bits_23=Cell::new(U);
store(&v_bits_23,c.method(c.get(v_report_19.get(),S("items"))?,S("reduce"),&[c.func(v_callback_24,false,Some(this),&[]),D(0.0)])?);
return Ok(c.method(c.global("Math"),S("ceil"),&[D(c.num(v_bits_23.get())/c.num(D(8.0)))])?);
}}
{'v_loop_27: for elem in c.items(c.get(v_collection_18.get(),S("children"))?)?{c.step()?;let v_child_28=Cell::new(U);store(&v_child_28,elem);'v_loop_27_next: {{
let v_size_29=Cell::new(U);
store(&v_size_29,c.call(c.val(v_reportBytes_13),U,&[v_child_28.get()])?);
if c.truth(B(!c.eq(v_size_29.get(),Null))){return Ok(v_size_29.get());}
}}}}
return Ok(Null);
}
Ok(U)
}
// callback @ 70
fn v_callback_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_bytes_31=Cell::new(U);
store(&v_bytes_31,arg(args,0));
Ok(B(!c.eq(v_bytes_31.get(),Null)))
}
// MchoseHidClient_commandBody @ 53
fn v_MchoseHidClient_commandBody_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_tokens_10=Cell::new(U);
let v_tokenCount_11=Cell::new(U);
store(&v_tokens_10,arg(args,0));
store(&v_tokenCount_11,arg(args,1));
{
let v_body_12=Cell::new(U);
let v_reportBytes_13=c.slot(U);
let v_declared_14=Cell::new(U);
let v_product_15=Cell::new(U);
let v_length_16=Cell::new(U);
store(&v_body_12,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodeCommand")?,U,&[v_tokens_10.get(),v_tokenCount_11.get()])?);
if c.truth(B(!c.eq(v_tokenCount_11.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?))){return Ok(v_body_12.get());}
c.assign(v_reportBytes_13,c.func(v_callback_17,false,Some(this),&[v_reportBytes_13]));
store(&v_declared_14,c.method(c.method(c.get(c.get(this,S("device"))?,S("collections"))?,S("map"),&[c.val(v_reportBytes_13)])?,S("find"),&[c.func(v_callback_30,false,Some(this),&[])])?);
store(&v_product_15,{let left=c.get(this,S("cachedProduct"))?;if left.nil(){{if c.truth(B(c.eq(c.get(this,S("receiverProductId"))?,Null))){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseFindProduct")?,U,&[Null,c.get(c.get(this,S("device"))?,S("productName"))?])?}else{Null}}}else{left}});
store(&v_length_16,{if c.truth({let left=B(c.eq(v_declared_14.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?));if !c.truth(left){{let left={let left=B(c.loose(v_declared_14.get(),Null));if !c.truth(left){B(c.eq(v_declared_14.get(),D(0.0)))}else{left}};if c.truth(left){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseL7UltraFamilyIsProductId")?,U,&['v_opt_32: {c.get({let optional=v_product_15.get();if optional.nil(){break 'v_opt_32 U;}optional},S("productId"))?}])?}else{left}}}else{left}}){c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?}else{c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_TOKENS")?}});
return Ok({if c.truth(B(c.eq(v_length_16.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?))){c.method(v_body_12.get(),S("slice"),&[D(0.0),v_length_16.get()])?}else{v_body_12.get()}});
}
Ok(U)
}
// callback @ 79
fn v_callback_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseHidClient_enqueue @ 77
fn v_MchoseHidClient_enqueue_33(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_run_34=Cell::new(U);
store(&v_run_34,arg(args,0));
{
let v_next_35=Cell::new(U);
store(&v_next_35,c.method(c.get(this,S("queue"))?,S("then"),&[v_run_34.get(),v_run_34.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_35.get(),S("catch"),&[c.func(v_callback_36,false,Some(this),&[])])?)?};
return Ok(v_next_35.get());
}
Ok(U)
}
// MchoseHidClient_constructor @ 82
fn v_MchoseHidClient_constructor_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_38=Cell::new(U);
store(&v_device_38,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_38.get())?};
let _={let obj=this;let key=S("cachedProduct");c.set(obj,key,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseFindProduct")?,U,&[c.get(v_device_38.get(),S("productId"))?])?)?};
}
Ok(U)
}
// callback @ 87
fn v_callback_43(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_search_41=caps[0];
let v_collection_44=Cell::new(U);
store(&v_collection_44,arg(args,0));
Ok({let left={let left=B(c.eq(c.get(v_collection_44.get(),S("usagePage"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_CONFIG_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(v_collection_44.get(),S("usage"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_CONFIG_USAGE")?))}else{left}};if !c.truth(left){c.method(c.get(v_collection_44.get(),S("children"))?,S("some"),&[c.val(v_search_41)])?}else{left}})
}
// MchoseHidClient_isSupported @ 86
fn v_MchoseHidClient_isSupported_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_40=Cell::new(U);
store(&v_device_40,arg(args,0));
{
let v_search_41=c.slot(U);
let v_vendorMatches_42=Cell::new(U);
c.assign(v_search_41,c.func(v_callback_43,false,Some(this),&[v_search_41]));
store(&v_vendorMatches_42,{let left=B(c.eq(c.get(v_device_40.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchose"))?));if !c.truth(left){{let left=B(c.eq(c.get(v_device_40.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchoseRealtek"))?));if c.truth(left){c.method(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_REALTEK_PRODUCT_IDS")?,S("includes"),&[c.get(v_device_40.get(),S("productId"))?])?}else{left}}}else{left}});
return Ok({let left={let left={let left=v_vendorMatches_42.get();if c.truth(left){B(!c.eq(c.get(v_device_40.get(),S("productId"))?,c.load("m_mchose_dock",super::m_mchose_dock::init,"MCHOSE_DOCK_PRODUCT_ID")?))}else{left}};if c.truth(left){B(!c.truth(c.call(c.load("m_mchose_v3",super::m_mchose_v3::init,"mchoseV3IsProductId")?,U,&[c.get(v_device_40.get(),S("productId"))?])?))}else{left}};if c.truth(left){c.method(c.get(v_device_40.get(),S("collections"))?,S("some"),&[c.val(v_search_41)])?}else{left}});
}
Ok(U)
}
// MchoseHidClient_open @ 104
fn v_MchoseHidClient_open_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// MchoseHidClient_close @ 108
fn v_MchoseHidClient_close_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// MchoseHidClient_startNotifications @ 113
fn v_MchoseHidClient_startNotifications_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// MchoseHidClient_displayName @ 116
fn v_MchoseHidClient_displayName_48(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_name_49=Cell::new(U);
store(&v_name_49,'v_opt_50: {{let recv=c.get(c.get(this,S("device"))?,S("productName"))?;if recv.nil(){break 'v_opt_50 U;}c.method(recv,S("trim"),&[])?}});
if c.truth(B(!c.truth(v_name_49.get()))){return Ok(S("MCHOSE"));}
return Ok({if c.truth(c.method(c.pattern("^mchose","i"),S("test"),&[v_name_49.get()])?){v_name_49.get()}else{c.concat(&[S("MCHOSE "),v_name_49.get(),S("")])}});
}
Ok(U)
}
// MchoseHidClient_isWireless @ 122
fn v_MchoseHidClient_isWireless_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(!c.truth(c.method(this,S("isWired"),&[])?)));
}
Ok(U)
}
// MchoseHidClient_isWired @ 130
fn v_MchoseHidClient_isWired_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(!c.eq(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseFindProduct")?,U,&[c.get(c.get(this,S("device"))?,S("productId"))?])?,Null)));
}
Ok(U)
}
// callback @ 173
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_82=Cell::new(U);
store(&v_byte_82,arg(args,0));
Ok(B(c.eq(v_byte_82.get(),D(0.0))))
}
// callback @ 186
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_previous_66=caps[0];
let v_byte_86=Cell::new(U);
let v_index_87=Cell::new(U);
store(&v_byte_86,arg(args,0));
store(&v_index_87,arg(args,1));
Ok(B(c.eq(v_byte_86.get(),c.get(c.val(v_previous_66),v_index_87.get())?)))
}
// MchoseHidClient_requestNow @ 142
fn v_MchoseHidClient_requestNow_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_54=Cell::new(U);
let v_command_55=Cell::new(U);
let v_tokenCount_56=Cell::new(U);
let v_accept_57=Cell::new(U);
let v_extraTokens_58=Cell::new(U);
let v_stableLength_59=Cell::new(U);
store(&v_reportId_54,arg(args,0));
store(&v_command_55,arg(args,1));
store(&v_tokenCount_56,arg(args,2));
store(&v_accept_57,arg(args,3));
let v_v_60=arg(args,4);store(&v_extraTokens_58,if v_v_60.undef(){c.list(&[])}else{v_v_60});
store(&v_stableLength_59,arg(args,5));
{
let v_key_61=Cell::new(U);
let v_discovering_62=Cell::new(U);
let v_retryEmpty_63=Cell::new(U);
let v_suppressEmpty_64=Cell::new(U);
let v_body_65=Cell::new(U);
let v_previous_66=c.slot(U);
let v_onlyEmptyEchoes_67=Cell::new(U);
store(&v_key_61,c.method(c.list(&{let mut v_v_68=Vec::new();v_v_68.push(v_reportId_54.get());v_v_68.push(v_command_55.get());v_v_68.extend(c.items(v_extraTokens_58.get())?);v_v_68}),S("join"),&[S(":")])?);
store(&v_discovering_62,c.get(this,S("isUnidentifiedRealtekReceiver"))?);
store(&v_retryEmpty_63,{let left={let left=v_discovering_62.get();if !c.truth(left){c.get(this,S("isL7UltraFamily"))?}else{left}};if c.truth(left){{let left={let left=B(c.eq(v_command_55.get(),c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("battery"))?));if !c.truth(left){B(c.eq(v_command_55.get(),c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("config"))?))}else{left}};if !c.truth(left){{let left=v_discovering_62.get();if c.truth(left){B(c.eq(v_command_55.get(),c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("identity"))?))}else{left}}}else{left}}}else{left}});
store(&v_suppressEmpty_64,{let left=B(c.eq(c.get(c.get(this,S("device"))?,S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchoseRealtek"))?));if c.truth(left){B(!c.truth(v_retryEmpty_63.get()))}else{left}});
if c.truth({let left=v_suppressEmpty_64.get();if c.truth(left){c.method(c.get(this,S("unansweredCommands"))?,S("has"),&[v_key_61.get()])?}else{left}}){return Ok(Null);}
store(&v_body_65,c.method(this,S("commandBody"),&[c.list(&{let mut v_v_69=Vec::new();v_v_69.push(v_command_55.get());v_v_69.extend(c.items(v_extraTokens_58.get())?);v_v_69}),v_tokenCount_56.get()])?);
c.assign(v_previous_66,Null);
store(&v_onlyEmptyEchoes_67,B(true));
{let v_attempt_71=Cell::new(U);store(&v_attempt_71,D(0.0));'v_loop_70: while c.truth(B(c.cmp(v_attempt_71.get(),c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"POLL_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_70_next: {{
let v_raw_72=Cell::new(U);
let v_bytes_73=Cell::new(U);
let v_framed_74=Cell::new(U);
let v_reply_75=Cell::new(U);
let v_empty_76=Cell::new(U);
let v_length_77=Cell::new(U);
let v_meaningful_78=Cell::new(U);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[v_reportId_54.get(),v_body_65.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"POLL_DELAY_MS")?])?)?;
store(&v_raw_72,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_raw_72,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[v_reportId_54.get()])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

let _={store(&v_onlyEmptyEchoes_67,B(false))};
return Ok(Flow::Continue);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{break 'v_loop_70;},Flow::Continue=>{break 'v_loop_70_next;}}}
store(&v_bytes_73,c.new_(c.global("Uint8Array"),&[c.get(v_raw_72.get(),S("buffer"))?,c.get(v_raw_72.get(),S("byteOffset"))?,c.get(v_raw_72.get(),S("byteLength"))?])?);
store(&v_framed_74,{if c.truth(B(c.eq(c.get(v_bytes_73.get(),D(0.0))?,v_reportId_54.get()))){v_bytes_73.get()}else{c.method(c.global("Uint8Array"),S("of"),&{let mut v_v_79=Vec::new();v_v_79.push(v_reportId_54.get());v_v_79.extend(c.items(v_bytes_73.get())?);v_v_79})?}});
store(&v_reply_75,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeReply")?,U,&[v_framed_74.get()])?);
store(&v_empty_76,{let left=B(c.eq('v_opt_80: {c.get({let optional=v_reply_75.get();if optional.nil(){break 'v_opt_80 U;}optional},S("command"))?},v_command_55.get()));if c.truth(left){c.method(c.method(c.get(v_reply_75.get(),S("payload"))?,S("subarray"),&[D(0.0),D(c.num(v_tokenCount_56.get())-c.num(D(1.0)))])?,S("every"),&[c.func(v_callback_81,false,Some(this),&[])])?}else{left}});
if c.truth(B(!c.truth(v_empty_76.get()))){let _={store(&v_onlyEmptyEchoes_67,B(false))};}
if c.truth({let left={let left=B(!c.truth(v_reply_75.get()));if !c.truth(left){B(!c.eq(c.get(v_reply_75.get(),S("command"))?,v_command_55.get()))}else{left}};if !c.truth(left){B(!c.truth(c.call(v_accept_57.get(),U,&[c.get(v_reply_75.get(),S("payload"))?])?))}else{left}}){break 'v_loop_70_next;}
store(&v_length_77,{let left='v_opt_83: {c.call({let optional=v_stableLength_59.get();if optional.nil(){break 'v_opt_83 U;}optional},U,&[c.get(v_reply_75.get(),S("payload"))?])?};if left.nil(){c.get(c.get(v_reply_75.get(),S("payload"))?,S("length"))?}else{left}});
if c.truth({let left=B(c.cmp(v_length_77.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(c.get(c.get(v_reply_75.get(),S("payload"))?,S("length"))?,v_length_77.get())<0.0)}else{left}}){break 'v_loop_70_next;}
store(&v_meaningful_78,c.method(c.get(v_reply_75.get(),S("payload"))?,S("subarray"),&[D(0.0),v_length_77.get()])?);
if c.truth({let left=B(c.eq(v_command_55.get(),c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("battery"))?));if c.truth(left){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseL7UltraFamilyIsProductId")?,U,&['v_opt_84: {c.get({let optional=c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeBattery")?,U,&[c.get(v_reply_75.get(),S("payload"))?])?;if optional.nil(){break 'v_opt_84 U;}optional},S("productId"))?}])?}else{left}}){{

return Ok(c.get(v_reply_75.get(),S("payload"))?);
}}
if c.truth({let left={let left=c.val(v_previous_66);if c.truth(left){B(c.eq(c.get(c.val(v_previous_66),S("length"))?,v_length_77.get()))}else{left}};if c.truth(left){c.method(v_meaningful_78.get(),S("every"),&[c.func(v_callback_85,false,Some(this),&[v_previous_66])])?}else{left}}){{

return Ok(c.get(v_reply_75.get(),S("payload"))?);
}}
let _={c.assign(v_previous_66,c.method(c.global("Uint8Array"),S("from"),&[v_meaningful_78.get()])?)};
}}let _={let old=v_attempt_71.get();let new=c.add(old,D(1.0));store(&v_attempt_71,new);new};}}
if c.truth({let left=v_onlyEmptyEchoes_67.get();if c.truth(left){v_suppressEmpty_64.get()}else{left}}){{

let _=c.method(c.get(this,S("unansweredCommands"))?,S("add"),&[v_key_61.get()])?;
}}
return Ok(Null);
}
Ok(U)
}
// callback @ 197
fn v_callback_96(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_reportId_89=caps[0];
let v_command_90=caps[1];
let v_tokenCount_91=caps[2];
let v_accept_92=caps[3];
let v_extraTokens_93=caps[4];
let v_stableLength_94=caps[5];


Ok(c.method(this,S("requestNow"),&[c.val(v_reportId_89),c.val(v_command_90),c.val(v_tokenCount_91),c.val(v_accept_92),c.val(v_extraTokens_93),c.val(v_stableLength_94)])?)
}
// MchoseHidClient_request @ 196
fn v_MchoseHidClient_request_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_89=c.slot(U);
let v_command_90=c.slot(U);
let v_tokenCount_91=c.slot(U);
let v_accept_92=c.slot(U);
let v_extraTokens_93=c.slot(U);
let v_stableLength_94=c.slot(U);
c.assign(v_reportId_89,arg(args,0));
c.assign(v_command_90,arg(args,1));
c.assign(v_tokenCount_91,arg(args,2));
c.assign(v_accept_92,arg(args,3));
let v_v_95=arg(args,4);c.assign(v_extraTokens_93,if v_v_95.undef(){c.list(&[])}else{v_v_95});
c.assign(v_stableLength_94,arg(args,5));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_96,false,Some(this),&[v_reportId_89,v_command_90,v_tokenCount_91,v_accept_92,v_extraTokens_93,v_stableLength_94])])?);
}
Ok(U)
}
// callback @ 200
fn v_callback_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_byte_102=Cell::new(U);
store(&v_byte_102,arg(args,0));
Ok(B(!c.eq(v_byte_102.get(),D(0.0))))
}
// callback @ 200
fn v_callback_99(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_length_98=caps[0];
let v_payload_100=Cell::new(U);
store(&v_payload_100,arg(args,0));
Ok(c.method(c.method(v_payload_100.get(),S("subarray"),&[D(0.0),c.val(v_length_98)])?,S("some"),&[c.func(v_callback_101,false,Some(this),&[])])?)
}
// MchoseHidClient_nonZero @ 199
fn v_MchoseHidClient_nonZero_97(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_98=c.slot(U);
c.assign(v_length_98,arg(args,0));
{

return Ok(c.func(v_callback_99,false,Some(this),&[v_length_98]));
}
Ok(U)
}
// MchoseHidClient_looksLikeConfig @ 203
fn v_MchoseHidClient_looksLikeConfig_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_104=Cell::new(U);
store(&v_payload_104,arg(args,0));
{
let v_firstStage_105=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_payload_104.get(),S("length"))?,c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"CONFIG_MEANINGFUL_BYTES")?)<0.0)){return Ok(B(false));}
store(&v_firstStage_105,D((c.int({let left=c.get(v_payload_104.get(),D(4.0))?;if left.nil(){D(0.0)}else{left}})|c.int(D((c.int({let left=c.get(v_payload_104.get(),D(5.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64)))as f64));
return Ok({let left=B(c.cmp(v_firstStage_105.get(),c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_MIN")?)>=0.0);if c.truth(left){B(c.cmp(v_firstStage_105.get(),D(42000.0))<=0.0)}else{left}});
}
Ok(U)
}
// callback @ 210
fn v_callback_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("readConfigPayloadNow"),&[])?)
}
// MchoseHidClient_readConfigPayload @ 209
fn v_MchoseHidClient_readConfigPayload_106(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_107,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 213
fn v_callback_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(63.0))
}
// MchoseHidClient_readConfigPayloadNow @ 212
fn v_MchoseHidClient_readConfigPayloadNow_108(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("requestNow"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_REPORT_ID")?,c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("config"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_TOKENS")?,c.get(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"MchoseHidClient")?,S("looksLikeConfig"))?,c.list(&[]),{if c.truth(c.get(this,S("isL7UltraFamily"))?){c.func(v_callback_109,false,Some(this),&[])}else{U}}])?);
}
Ok(U)
}
// callback @ 221
fn v_callback_112(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_changes_111=caps[0];


{
let v_dpiEdit_113=Cell::new(U);
let v_layout_114=Cell::new(U);
let v_before_115=Cell::new(U);
let v_current_116=Cell::new(U);
let v_edit_117=Cell::new(U);
let v_extended_118=Cell::new(U);
let v_tokens_119=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_dpiEdit_113,B(c.eq(S(c.typeof_(c.val(v_changes_111))),S("function"))));
if c.truth({let left={let left=v_dpiEdit_113.get();if c.truth(left){c.get(this,S("isSharedRealtekReceiver"))?}else{left}};if c.truth(left){B(c.eq(c.get(this,S("cachedProduct"))?,Null))}else{left}}){{

if c.truth(B(c.eq(c.get(this,S("receiverProductId"))?,Null))){{

let _={let obj=this;let key=S("cachedProduct");c.set(obj,key,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseFindProduct")?,U,&[Null,c.get(c.get(this,S("device"))?,S("productName"))?])?)?};
}}
if c.truth(B(c.eq(c.get(this,S("cachedProduct"))?,Null))){{

return Err(c.new_(c.global("Error"),&[S("Identify the mouse with readStatus() before changing DPI.")])?);
}}
}}
store(&v_layout_114,{if c.truth(c.get(this,S("isL7UltraFamily"))?){S("l7-ultra")}else{S("legacy")}});
store(&v_before_115,c.wait(c.method(this,S("readConfigPayloadNow"),&[])?)?);
if c.truth(B(!c.truth(v_before_115.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its configuration.")])?);}
store(&v_current_116,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_before_115.get(),v_layout_114.get()])?);
if c.truth(B(!c.truth(v_current_116.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its configuration.")])?);}
store(&v_edit_117,{if c.truth(v_dpiEdit_113.get()){c.call(c.val(v_changes_111),U,&[v_current_116.get()])?}else{c.val(v_changes_111)}});
store(&v_extended_118,{let left=v_dpiEdit_113.get();if c.truth(left){c.get(this,S("isL7UltraFamily"))?}else{left}});
store(&v_tokens_119,{if c.truth(v_extended_118.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodeDpiWrite")?,U,&[v_before_115.get(),v_edit_117.get()])?}else{c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodeConfigWrite")?,U,&[v_before_115.get(),v_edit_117.get()])?}});
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_REPORT_ID")?,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodeCommand")?,U,&[v_tokens_119.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_TOKENS")?])?])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"WRITE_SETTLE_MS")?])?)?;
{let v_attempt_121=Cell::new(U);store(&v_attempt_121,D(0.0));'v_loop_120: while c.truth(B(c.cmp(v_attempt_121.get(),{if c.truth(v_extended_118.get()){D(5.0)}else{D(1.0)}})<0.0)){c.step()?;'v_loop_120_next: {{
let v_after_122=Cell::new(U);
let v_config_123=Cell::new(U);
store(&v_after_122,c.wait(c.method(this,S("readConfigPayloadNow"),&[])?)?);
store(&v_config_123,{let left=v_after_122.get();if c.truth(left){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_after_122.get(),v_layout_114.get()])?}else{left}});
if c.truth({let left=v_config_123.get();if c.truth(left){{let left=B(!c.truth(v_extended_118.get()));if !c.truth(left){c.method(this,S("confirmsDpiWrite"),&[v_config_123.get(),v_tokens_119.get()])?}else{left}}}else{left}}){return Ok(v_config_123.get());}
if c.truth({let left=v_extended_118.get();if c.truth(left){B(c.cmp(v_attempt_121.get(),D(4.0))<0.0)}else{left}}){let _=c.wait(c.call(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"delay")?,U,&[D(c.num(D(80.0))*c.num(c.add(v_attempt_121.get(),D(1.0))))])?)?;}
}}let _={let old=v_attempt_121.get();let new=c.add(old,D(1.0));store(&v_attempt_121,new);new};}}
return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the requested configuration change.")])?);
}
Ok(U)
}
// MchoseHidClient_updateConfig @ 220
fn v_MchoseHidClient_updateConfig_110(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_changes_111=c.slot(U);
c.assign(v_changes_111,arg(args,0));
{

return Ok(c.method(this,S("enqueue"),&[c.func(v_callback_112,true,Some(this),&[v_changes_111])])?);
}
Ok(U)
}
// callback @ 258
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_tokens_126=caps[0];
let v_offset_130=caps[1];
let v_dpi_133=Cell::new(U);
let v_stage_134=Cell::new(U);
store(&v_dpi_133,arg(args,0));
store(&v_stage_134,arg(args,1));
Ok(B(c.eq(v_dpi_133.get(),D((c.int(c.get(c.val(v_tokens_126),c.add(c.val(v_offset_130),D(c.num(v_stage_134.get())*c.num(D(2.0)))))?)|c.int(D((c.int(c.get(c.val(v_tokens_126),c.add(c.add(c.val(v_offset_130),D(c.num(v_stage_134.get())*c.num(D(2.0)))),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))))
}
// callback @ 258
fn v_callback_128(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_tokens_126=caps[0];
let v_table_129=Cell::new(U);
let v_offset_130=c.slot(U);
store(&v_table_129,arg(args,0));
c.assign(v_offset_130,arg(args,1));
Ok('v_opt_131: {{let recv=v_table_129.get();if recv.nil(){break 'v_opt_131 U;}c.method(recv,S("every"),&[c.func(v_callback_132,false,Some(this),&[v_tokens_126,v_offset_130])])?}})
}
// MchoseHidClient_confirmsDpiWrite @ 257
fn v_MchoseHidClient_confirmsDpiWrite_124(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_config_125=Cell::new(U);
let v_tokens_126=c.slot(U);
store(&v_config_125,arg(args,0));
c.assign(v_tokens_126,arg(args,1));
{
let v_matchesTable_127=Cell::new(U);
store(&v_matchesTable_127,c.func(v_callback_128,false,Some(this),&[v_tokens_126]));
return Ok({let left={let left={let left={let left=B(c.eq(c.get(v_config_125.get(),S("wiredDpiIndex"))?,c.get(c.val(v_tokens_126),D(1.0))?));if c.truth(left){B(c.eq(c.get(v_config_125.get(),S("wirelessDpiIndex"))?,c.get(c.val(v_tokens_126),D(2.0))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_config_125.get(),S("stageCount"))?,c.get(c.val(v_tokens_126),D(16.0))?))}else{left}};if c.truth(left){B(c.eq(c.call(v_matchesTable_127.get(),U,&[c.get(v_config_125.get(),S("dpiStages"))?,D(4.0)])?,B(true)))}else{left}};if c.truth(left){B(c.eq(c.call(v_matchesTable_127.get(),U,&[c.get(v_config_125.get(),S("dpiStagesY"))?,D(18.0)])?,B(true)))}else{left}});
}
Ok(U)
}
// MchoseHidClient_linkRates @ 265
fn v_MchoseHidClient_linkRates_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_product_136=Cell::new(U);
store(&v_product_136,arg(args,0));
{

return Ok({if c.truth(v_product_136.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchosePollingRates")?,U,&[v_product_136.get(),c.get(c.get(this,S("device"))?,S("productId"))?])?}else{c.list(&[])}});
}
Ok(U)
}
// callback @ 281
fn v_callback_168(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 281
fn v_callback_169(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(D(7.0))
}
// callback @ 283
fn v_callback_170(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 283
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_172=Cell::new(U);
store(&v_payload_172,arg(args,0));
Ok(B(!c.eq(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeVersion")?,U,&[v_payload_172.get()])?,Null)))
}
// callback @ 283
fn v_callback_173(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_174=Cell::new(U);
store(&v_payload_174,arg(args,0));
Ok(c.add(D(1.0),{let left=c.get(v_payload_174.get(),D(0.0))?;if left.nil(){D(0.0)}else{left}}))
}
// callback @ 289
fn v_callback_175(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(Null)
}
// callback @ 285
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_177=Cell::new(U);
store(&v_payload_177,arg(args,0));
{
let v_battery_178=Cell::new(U);
store(&v_battery_178,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeBattery")?,U,&[v_payload_177.get()])?);
return Ok({let left={let left={let left=B(!c.eq(v_battery_178.get(),Null));if c.truth(left){B(!c.eq(c.get(v_battery_178.get(),S("productId"))?,D(0.0)))}else{left}};if c.truth(left){B(c.cmp(c.get(v_battery_178.get(),S("batteryPercent"))?,D(100.0))<=0.0)}else{left}};if c.truth(left){{let left=B(c.eq(c.get(v_battery_178.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchose"))?));if !c.truth(left){B(c.eq(c.get(v_battery_178.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchoseRealtek"))?))}else{left}}}else{left}});
}
Ok(U)
}
// callback @ 277
fn v_callback_159(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_wired_138=caps[0];


{
let v_identityPayload_160=Cell::new(U);
let v_identity_161=Cell::new(U);
let v_versionPayload_162=Cell::new(U);
let v_version_163=Cell::new(U);
let v_batteryPayload_164=Cell::new(U);
let v_battery_165=Cell::new(U);
let v_product_166=Cell::new(U);
let v_configPayload_167=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.val(v_wired_138)));if c.truth(left){B(c.eq(c.get(this,S("receiverProductId"))?,Null))}else{left}};if c.truth(left){B(c.eq(c.get(this,S("cachedProduct"))?,Null))}else{left}}){{

let _={let obj=this;let key=S("cachedProduct");c.set(obj,key,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseFindProduct")?,U,&[Null,c.get(c.get(this,S("device"))?,S("productName"))?])?)?};
}}
store(&v_identityPayload_160,c.wait(c.method(c.method(this,S("requestNow"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_REPORT_ID")?,c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("identity"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?,c.method(this,S("nonZero"),&[D(7.0)])?,c.list(&[]),c.func(v_callback_169,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_168,false,Some(this),&[])])?)?);
store(&v_identity_161,{if c.truth(v_identityPayload_160.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeIdentity")?,U,&[v_identityPayload_160.get()])?}else{Null}});
store(&v_versionPayload_162,c.wait(c.method(c.method(this,S("requestNow"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_REPORT_ID")?,c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("version"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?,c.func(v_callback_171,false,Some(this),&[]),c.list(&[]),c.func(v_callback_173,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_170,false,Some(this),&[])])?)?);
store(&v_version_163,{if c.truth(v_versionPayload_162.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeVersion")?,U,&[v_versionPayload_162.get()])?}else{Null}});
store(&v_batteryPayload_164,c.wait(c.method(c.method(this,S("requestNow"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_REPORT_ID")?,c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("battery"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?,c.func(v_callback_176,false,Some(this),&[])])?,S("catch"),&[c.func(v_callback_175,false,Some(this),&[])])?)?);
store(&v_battery_165,{if c.truth(v_batteryPayload_164.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeBattery")?,U,&[v_batteryPayload_164.get()])?}else{Null}});
if c.truth(B(!c.truth(c.val(v_wired_138)))){{
let v_linkedL7Ultra_179=Cell::new(U);
let v_newProductId_180=Cell::new(U);
store(&v_linkedL7Ultra_179,{let left={let left={let left={let left=c.get(this,S("isUnidentifiedRealtekReceiver"))?;if c.truth(left){'v_opt_181: {c.get({let optional=v_identity_161.get();if optional.nil(){break 'v_opt_181 U;}optional},S("bonded"))?}}else{left}};if c.truth(left){c.get(v_identity_161.get(),S("connected"))?}else{left}};if c.truth(left){B(c.eq(c.get(v_identity_161.get(),S("vendorId"))?,c.get(c.load("m_drivers_vendors",super::m_drivers_vendors::init,"VENDOR_ID")?,S("mchoseRealtek"))?))}else{left}};if c.truth(left){B(c.eq(c.get(v_identity_161.get(),S("productId"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_L7_ULTRA_PRODUCT_ID")?))}else{left}});
store(&v_newProductId_180,{let left='v_opt_182: {c.get({let optional=v_battery_165.get();if optional.nil(){break 'v_opt_182 U;}optional},S("productId"))?};if left.nil(){{if c.truth(v_linkedL7Ultra_179.get()){c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_L7_ULTRA_PRODUCT_ID")?}else{U}}}else{left}});
if c.truth({let left=B(!c.eq(v_newProductId_180.get(),U));if c.truth(left){B(!c.eq(v_newProductId_180.get(),c.get(this,S("receiverProductId"))?))}else{left}}){{

let _={let obj=this;let key=S("receiverProductId");c.set(obj,key,v_newProductId_180.get())?};
let _={let obj=this;let key=S("cachedProduct");c.set(obj,key,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseFindProduct")?,U,&[v_newProductId_180.get(),c.get(c.get(this,S("device"))?,S("productName"))?])?)?};
}}
}}
store(&v_product_166,c.get(this,S("cachedProduct"))?);
store(&v_configPayload_167,c.wait(c.method(this,S("readConfigPayloadNow"),&[])?)?);
return Ok(c.obj(&[(S("identity"),v_identity_161.get()),
(S("version"),v_version_163.get()),
(S("battery"),v_battery_165.get()),
(S("product"),v_product_166.get()),
(S("configPayload"),v_configPayload_167.get())]));
}
Ok(U)
}
// callback @ 367
fn v_callback_197(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_buttons_155=caps[0];
let v_name_198=Cell::new(U);
let v_index_199=Cell::new(U);
store(&v_name_198,arg(args,0));
store(&v_index_199,arg(args,1));
Ok(c.list(&[v_name_198.get(),c.get(c.get(c.val(v_buttons_155),v_index_199.get())?,S("label"))?]))
}
// MchoseHidClient_readStatus @ 272
fn v_MchoseHidClient_readStatus_137(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_wired_138=c.slot(U);
let v_identity_139=Cell::new(U);
let v_version_140=Cell::new(U);
let v_battery_141=Cell::new(U);
let v_product_142=Cell::new(U);
let v_configPayload_143=Cell::new(U);
let v_config_144=Cell::new(U);
let v_stageIndex_145=Cell::new(U);
let v_rateIndex_146=Cell::new(U);
let v_stages_147=Cell::new(U);
let v_separateAxes_148=Cell::new(U);
let v_countInRange_149=Cell::new(U);
let v_enabledCount_150=Cell::new(U);
let v_yStages_151=Cell::new(U);
let v_rates_152=Cell::new(U);
let v_liftOffSteps_153=Cell::new(U);
let v_liftOffBase_154=Cell::new(U);
let v_buttons_155=c.slot(U);
let v_profileNames_156=Cell::new(U);
let v_firmware_157=Cell::new(U);
let v_visibleBattery_158=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_wired_138,c.method(this,S("isWired"),&[])?);
let v_v_183=c.wait(c.method(this,S("enqueue"),&[c.func(v_callback_159,true,Some(this),&[v_wired_138])])?)?;store(&v_identity_139,c.get(v_v_183,S("identity"))?);store(&v_version_140,c.get(v_v_183,S("version"))?);store(&v_battery_141,c.get(v_v_183,S("battery"))?);store(&v_product_142,c.get(v_v_183,S("product"))?);store(&v_configPayload_143,c.get(v_v_183,S("configPayload"))?);
store(&v_config_144,{if c.truth(v_configPayload_143.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_configPayload_143.get(),{if c.truth(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseL7UltraFamilyIsProductId")?,U,&['v_opt_184: {c.get({let optional=v_product_142.get();if optional.nil(){break 'v_opt_184 U;}optional},S("productId"))?}])?){S("l7-ultra")}else{S("legacy")}}])?}else{Null}});
store(&v_stageIndex_145,{if c.truth(v_config_144.get()){{if c.truth(c.val(v_wired_138)){c.get(v_config_144.get(),S("wiredDpiIndex"))?}else{c.get(v_config_144.get(),S("wirelessDpiIndex"))?}}}else{D(0.0)}});
store(&v_rateIndex_146,{if c.truth(v_config_144.get()){{if c.truth(c.val(v_wired_138)){c.get(v_config_144.get(),S("wiredRateIndex"))?}else{c.get(v_config_144.get(),S("wirelessRateIndex"))?}}}else{D(-c.num(D(1.0)))}});
store(&v_stages_147,{let left='v_opt_185: {c.get({let optional=v_config_144.get();if optional.nil(){break 'v_opt_185 U;}optional},S("dpiStages"))?};if left.nil(){c.list(&[])}else{left}});
store(&v_separateAxes_148,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseL7UltraFamilyIsProductId")?,U,&['v_opt_186: {c.get({let optional=v_product_142.get();if optional.nil(){break 'v_opt_186 U;}optional},S("productId"))?}])?);
store(&v_countInRange_149,{let left={let left=B(!c.eq(v_config_144.get(),Null));if c.truth(left){B(c.cmp(c.get(v_config_144.get(),S("stageCount"))?,D(1.0))>=0.0)}else{left}};if c.truth(left){B(c.cmp(c.get(v_config_144.get(),S("stageCount"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)<=0.0)}else{left}});
store(&v_enabledCount_150,{if c.truth({let left=v_countInRange_149.get();if c.truth(left){{let left=v_separateAxes_148.get();if !c.truth(left){B(c.cmp(v_stageIndex_145.get(),c.get(v_config_144.get(),S("stageCount"))?)<0.0)}else{left}}}else{left}}){c.get(v_config_144.get(),S("stageCount"))?}else{D(0.0)}});
store(&v_yStages_151,{if c.truth(v_separateAxes_148.get()){'v_opt_187: {c.get({let optional=v_config_144.get();if optional.nil(){break 'v_opt_187 U;}optional},S("dpiStagesY"))?}}else{U}});
store(&v_rates_152,c.method(this,S("linkRates"),&[v_product_142.get()])?);
store(&v_liftOffSteps_153,{let left='v_opt_188: {c.get(c.get({let optional=v_product_142.get();if optional.nil(){break 'v_opt_188 U;}optional},S("liftOffDistances"))?,S("length"))?};if left.nil(){D(3.0)}else{left}});
store(&v_liftOffBase_154,{let left='v_opt_189: {c.get({let optional=v_product_142.get();if optional.nil(){break 'v_opt_189 U;}optional},S("liftOffIndexBase"))?};if left.nil(){D(0.0)}else{left}});
c.assign(v_buttons_155,{if c.truth(v_configPayload_143.get()){c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mchoseDecodeButtons")?,U,&[v_configPayload_143.get()])?}else{Null}});
if c.truth(c.val(v_buttons_155)){let _=c.wait(c.method(this,S("labelMacros"),&[c.val(v_buttons_155)])?)?;}
store(&v_profileNames_156,{if c.truth(v_config_144.get()){c.wait(c.method(this,S("readProfileNames"),&[])?)?}else{Null}});
store(&v_firmware_157,c.list(&[]));
if c.truth(v_version_140.get()){{
let v_wiredMouseFirmware_190=Cell::new(U);
store(&v_wiredMouseFirmware_190,{let left=c.val(v_wired_138);if c.truth(left){{let left=v_separateAxes_148.get();if !c.truth(left){B(c.eq(c.get(c.get(this,S("device"))?,S("productId"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_A7_ULTRA_WIRED_PRODUCT_ID")?))}else{left}}}else{left}});
let _=c.method(v_firmware_157.get(),S("push"),&[c.concat(&[S(""),{if c.truth(v_wiredMouseFirmware_190.get()){S("Mouse")}else{S("Receiver")}},S(" "),v_version_140.get(),S("")])])?;
}}
store(&v_visibleBattery_158,{if c.truth({let left=v_battery_141.get();if c.truth(left){{let left={let left=B(!c.truth(v_separateAxes_148.get()));if !c.truth(left){c.val(v_wired_138)}else{left}};if !c.truth(left){c.get(v_battery_141.get(),S("connected"))?}else{left}}}else{left}}){v_battery_141.get()}else{Null}});
return Ok(c.obj(&[(S("brand"),S("MCHOSE")),
(S("name"),{if c.truth(v_product_142.get()){c.concat(&[S("MCHOSE "),c.get(v_product_142.get(),S("name"))?,S("")])}else{c.method(this,S("displayName"),&[])?}}),
(S("batteryPercent"),{let left='v_opt_191: {c.get({let optional=v_visibleBattery_158.get();if optional.nil(){break 'v_opt_191 U;}optional},S("batteryPercent"))?};if left.nil(){Null}else{left}}),
(S("batteryState"),{if c.truth('v_opt_192: {c.get({let optional=v_visibleBattery_158.get();if optional.nil(){break 'v_opt_192 U;}optional},S("charging"))?}){S("Charging")}else{{if c.truth(v_visibleBattery_158.get()){S("Discharging")}else{S("Unknown")}}}}),
(S("dpi"),{let left=c.get(v_stages_147.get(),v_stageIndex_145.get())?;if left.nil(){D(0.0)}else{left}}),
(S("dpiY"),'v_opt_193: {c.get({let optional=v_yStages_151.get();if optional.nil(){break 'v_opt_193 U;}optional},v_stageIndex_145.get())?}),
(S("supportsSeparateDpiAxes"),v_separateAxes_148.get()),
(S("dpiStages"),{if c.truth(v_enabledCount_150.get()){c.method(v_stages_147.get(),S("slice"),&[D(0.0),v_enabledCount_150.get()])?}else{{if c.truth({let left=B(!c.truth(v_separateAxes_148.get()));if c.truth(left){c.get(v_stages_147.get(),S("length"))?}else{left}}){v_stages_147.get()}else{U}}}}),
(S("dpiStagesY"),{if c.truth({let left=v_yStages_151.get();if c.truth(left){v_enabledCount_150.get()}else{left}}){c.method(v_yStages_151.get(),S("slice"),&[D(0.0),v_enabledCount_150.get()])?}else{U}}),
(S("dpiStoredStages"),{if c.truth(c.get(v_stages_147.get(),S("length"))?){v_stages_147.get()}else{U}}),
(S("dpiStoredStagesY"),v_yStages_151.get()),
(S("activeDpiStage"),{if c.truth({let left=B(!c.truth(c.get(v_stages_147.get(),S("length"))?));if !c.truth(left){{if c.truth(v_enabledCount_150.get()){B(c.cmp(v_stageIndex_145.get(),v_enabledCount_150.get())>=0.0)}else{v_separateAxes_148.get()}}}else{left}}){U}else{v_stageIndex_145.get()}}),
(S("pollingRateHz"),{let left=c.get(v_rates_152.get(),v_rateIndex_146.get())?;if left.nil(){D(0.0)}else{left}}),
(S("supportedPollingRates"),{if c.truth(c.get(v_rates_152.get(),S("length"))?){c.list(&{let mut v_v_194=Vec::new();v_v_194.extend(c.items(v_rates_152.get())?);v_v_194})}else{U}}),
(S("activeProfile"),{if c.truth(v_config_144.get()){c.add(c.get(v_config_144.get(),S("profileIndex"))?,D(1.0))}else{Null}}),
(S("profileCount"),{if c.truth(v_config_144.get()){c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PROFILE_COUNT")?}else{U}}),
(S("profileNames"),{let left=v_profileNames_156.get();if left.nil(){U}else{left}}),
(S("debounceMs"),{let left='v_opt_195: {c.get({let optional=v_config_144.get();if optional.nil(){break 'v_opt_195 U;}optional},S("keyDebounce"))?};if left.nil(){Null}else{left}}),
(S("sleepTimeout"),{if c.truth(v_config_144.get()){D(c.num(c.get(v_config_144.get(),S("sleep"))?)*c.num(D(60.0)))}else{Null}}),
(S("connectionType"),{if c.truth(c.val(v_wired_138)){S("Wired")}else{S("Wireless")}}),
(S("connectionDetail"),{if c.truth({let left={let left=B(!c.truth({let left=c.val(v_wired_138);if c.truth(left){v_separateAxes_148.get()}else{left}}));if c.truth(left){v_identity_139.get()}else{left}};if c.truth(left){B(!c.truth(c.get(v_identity_139.get(),S("connected"))?))}else{left}}){S("Receiver connected, mouse not linked")}else{U}}),
(S("liftOffDistance"),{if c.truth(v_config_144.get()){{let left=c.get(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseLiftOffLabels")?,U,&[v_liftOffSteps_153.get()])?,D(c.num(c.get(v_config_144.get(),S("liftOffIndex"))?)-c.num(v_liftOffBase_154.get())))?;if left.nil(){Null}else{left}}}else{Null}}),
(S("motionSync"),{if c.truth(v_config_144.get()){c.get(c.get(v_config_144.get(),S("processing"))?,S("motionSync"))?}else{Null}}),
(S("angleSnapping"),{if c.truth(v_config_144.get()){c.get(c.get(v_config_144.get(),S("processing"))?,S("angleSnapping"))?}else{Null}}),
(S("rippleControl"),{if c.truth(v_config_144.get()){c.get(c.get(v_config_144.get(),S("processing"))?,S("rippleControl"))?}else{Null}}),
(S("powerMode"),{if c.truth(v_config_144.get()){c.get(v_config_144.get(),S("mode"))?}else{U}}),
(S("powerModes"),{if c.truth(v_config_144.get()){c.list(&{let mut v_v_196=Vec::new();v_v_196.extend(c.items(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_MODES")?)?);v_v_196})}else{U}}),
(S("angleTuning"),{if c.truth(v_config_144.get()){c.get(v_config_144.get(),S("angleTuning"))?}else{Null}}),
(S("supportedLiftOffDistances"),{if c.truth(v_config_144.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseLiftOffLabels")?,U,&[v_liftOffSteps_153.get()])?}else{U}}),
(S("buttonMappings"),{if c.truth(c.val(v_buttons_155)){c.method(c.global("Object"),S("fromEntries"),&[c.method(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTONS")?,S("map"),&[c.func(v_callback_197,false,Some(this),&[v_buttons_155])])?])?}else{U}}),
(S("buttonOptions"),{if c.truth(c.val(v_buttons_155)){c.method(this,S("getButtonOptions"),&[])?}else{U}}),
(S("firmware"),v_firmware_157.get()),
(S("ui"),c.obj(&[(S("family"),S("mchose")),
(S("settingsReady"),c.call(c.global("Boolean"),U,&[v_config_144.get()])?),
(S("valuesVerified"),c.call(c.global("Boolean"),U,&[v_config_144.get()])?),
(S("defaultDisplayName"),S("MCHOSE")),
(S("forceShowBattery"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("pollingNote"),{if c.truth(c.val(v_wired_138)){S("Applies to the wired connection.")}else{S("Applies to the 2.4 GHz connection; Bluetooth is capped at 1000 Hz.")}}),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_MIN")?),
(S("maxDpi"),{let left='v_opt_200: {c.get({let optional=v_product_142.get();if optional.nil(){break 'v_opt_200 U;}optional},S("dpiMax"))?};if left.nil(){D(26000.0)}else{left}}),
(S("stepDpi"),c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?)]))]))]));
}
Ok(U)
}
// callback @ 400
fn v_callback_203(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___204=Cell::new(U);
let v_index_205=Cell::new(U);
store(&v___204,arg(args,0));
store(&v_index_205,arg(args,1));
Ok(c.add(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_MIN")?,D(c.num(v_index_205.get())*c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?))))
}
// MchoseHidClient_getDpiOptions @ 395
fn v_MchoseHidClient_getDpiOptions_201(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_max_202=Cell::new(U);
if c.truth(B(!c.truth(c.get(this,S("cachedProduct"))?))){return Ok(c.list(&[]));}
store(&v_max_202,c.get(c.get(this,S("cachedProduct"))?,S("dpiMax"))?);
return Ok(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.add(c.method(c.global("Math"),S("floor"),&[D(c.num(D(c.num(v_max_202.get())-c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_MIN")?)))/c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?))])?,D(1.0)))]),c.func(v_callback_203,false,Some(this),&[])])?);
}
Ok(U)
}
// MchoseHidClient_setPollingRate @ 403
fn v_MchoseHidClient_setPollingRate_206(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_207=Cell::new(U);
store(&v_hertz_207,arg(args,0));
{
let v_rates_208=Cell::new(U);
let v_index_209=Cell::new(U);
let v_key_210=Cell::new(U);
let v_after_211=Cell::new(U);
let v_applied_212=Cell::new(U);
store(&v_rates_208,c.method(this,S("linkRates"),&[c.get(this,S("cachedProduct"))?])?);
store(&v_index_209,c.method(v_rates_208.get(),S("indexOf"),&[v_hertz_207.get()])?);
if c.truth(B(c.cmp(v_index_209.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not support "),v_hertz_207.get(),S(" Hz on this connection.")])])?);}
store(&v_key_210,{if c.truth(c.method(this,S("isWired"),&[])?){S("wiredRateIndex")}else{S("wirelessRateIndex")}});
store(&v_after_211,c.wait(c.method(this,S("updateConfig"),&[c.obj(&[(v_key_210.get(),v_index_209.get())])])?)?);
store(&v_applied_212,{if c.truth(c.method(this,S("isWired"),&[])?){c.get(v_after_211.get(),S("wiredRateIndex"))?}else{c.get(v_after_211.get(),S("wirelessRateIndex"))?}});
if c.truth(B(!c.eq(v_applied_212.get(),v_index_209.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new polling rate.")])?);}
}
Ok(U)
}
// callback @ 419
fn v_callback_218(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_stage_214=caps[0];
let v_key_215=caps[1];
let v_current_219=Cell::new(U);
store(&v_current_219,arg(args,0));
{

if c.truth({let left=c.get(this,S("isL7UltraFamily"))?;if c.truth(left){B(c.cmp(c.val(v_stage_214),c.get(v_current_219.get(),S("stageCount"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("DPI stage is not enabled.")])?);}
return Ok(c.obj(&[(c.val(v_key_215),c.val(v_stage_214))]));
}
Ok(U)
}
// MchoseHidClient_setActiveDpiStage @ 414
fn v_MchoseHidClient_setActiveDpiStage_213(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_214=c.slot(U);
c.assign(v_stage_214,arg(args,0));
{
let v_key_215=c.slot(U);
let v_after_216=Cell::new(U);
let v_applied_217=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_214)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_214),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_214),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be 0-"),D(c.num(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)-c.num(D(1.0))),S(".")])])?);
}}
c.assign(v_key_215,{if c.truth(c.method(this,S("isWired"),&[])?){S("wiredDpiIndex")}else{S("wirelessDpiIndex")}});
store(&v_after_216,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_218,false,Some(this),&[v_stage_214,v_key_215])])?)?);
store(&v_applied_217,{if c.truth(c.method(this,S("isWired"),&[])?){c.get(v_after_216.get(),S("wiredDpiIndex"))?}else{c.get(v_after_216.get(),S("wirelessDpiIndex"))?}});
if c.truth(B(!c.eq(v_applied_217.get(),c.val(v_stage_214)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new DPI stage.")])?);}
}
Ok(U)
}
// MchoseHidClient_setDpiStageValue @ 428
fn v_MchoseHidClient_setDpiStageValue_220(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_221=Cell::new(U);
let v_dpi_222=Cell::new(U);
store(&v_stage_221,arg(args,0));
store(&v_dpi_222,arg(args,1));
{

return Ok(c.method(this,S("setStageDpi"),&[v_stage_221.get(),v_dpi_222.get()])?);
}
Ok(U)
}
// callback @ 433
fn v_callback_224(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_225=Cell::new(U);
let v_x_226=Cell::new(U);
let v_y_227=Cell::new(U);
store(&v_stage_225,arg(args,0));
store(&v_x_226,arg(args,1));
store(&v_y_227,arg(args,2));
Ok(c.method(this,S("setStageDpi"),&[v_stage_225.get(),v_x_226.get(),v_y_227.get()])?)
}
// MchoseHidClient_setDpiStageAxes @ 431
fn v_MchoseHidClient_setDpiStageAxes_223(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("isL7UltraFamily"))?){c.func(v_callback_224,false,Some(this),&[])}else{U}});
}
Ok(U)
}
// callback @ 436
fn v_callback_233(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_y_231=caps[0];
let v_stage_229=caps[1];
let v_x_230=caps[2];
let v_current_234=Cell::new(U);
store(&v_current_234,arg(args,0));
{
let v_max_235=Cell::new(U);
let v_dpiStages_236=Cell::new(U);
let v_dpiStagesY_237=Cell::new(U);
if c.truth({let left=B(!c.eq(c.val(v_y_231),U));if c.truth(left){B(!c.truth(c.get(this,S("isL7UltraFamily"))?))}else{left}}){return Err(c.new_(c.global("Error"),&[S("Separate DPI axes are not verified for this model.")])?);}
let _={let old=c.val(v_stage_229);let new={let left=old;if left.nil(){{if c.truth(c.method(this,S("isWired"),&[])?){c.get(v_current_234.get(),S("wiredDpiIndex"))?}else{c.get(v_current_234.get(),S("wirelessDpiIndex"))?}}}else{left}};c.assign(v_stage_229,new);new};
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_stage_229)])?));if !c.truth(left){B(c.cmp(c.val(v_stage_229),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_stage_229),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage must be 0-"),D(c.num(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)-c.num(D(1.0))),S(".")])])?);
}}
if c.truth({let left=c.get(this,S("isL7UltraFamily"))?;if c.truth(left){B(c.cmp(c.val(v_stage_229),c.get(v_current_234.get(),S("stageCount"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[S("DPI stage is not enabled.")])?);}
store(&v_max_235,{let left='v_opt_238: {c.get({let optional=c.get(this,S("cachedProduct"))?;if optional.nil(){break 'v_opt_238 U;}optional},S("dpiMax"))?};if left.nil(){D(26000.0)}else{left}});
{'v_loop_239: for elem in c.items(c.list(&[c.val(v_x_230),{let left=c.val(v_y_231);if left.nil(){c.val(v_x_230)}else{left}}]))?{c.step()?;let v_dpi_240=Cell::new(U);store(&v_dpi_240,elem);'v_loop_239_next: {{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isFinite"),&[v_dpi_240.get()])?));if !c.truth(left){B(c.cmp(v_dpi_240.get(),c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dpi_240.get(),v_max_235.get())>0.0)}else{left}}){return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI must be between "),c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_MIN")?,S(" and "),v_max_235.get(),S(".")])])?);}
}}}}
store(&v_dpiStages_236,c.list(&{let mut v_v_241=Vec::new();v_v_241.extend(c.items(c.get(v_current_234.get(),S("dpiStages"))?)?);v_v_241}));
let _={let obj=v_dpiStages_236.get();let key=c.val(v_stage_229);c.set(obj,key,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(c.val(v_x_230))/c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?))])?)*c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?)))?};
if c.truth(B(!c.truth(c.get(this,S("isL7UltraFamily"))?))){return Ok(c.obj(&[(S("dpiStages"),v_dpiStages_236.get())]));}
store(&v_dpiStagesY_237,c.list(&{let mut v_v_242=Vec::new();v_v_242.extend(c.items(c.get(v_current_234.get(),S("dpiStagesY"))?)?);v_v_242}));
let _={let obj=v_dpiStagesY_237.get();let key=c.val(v_stage_229);c.set(obj,key,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num({let left=c.val(v_y_231);if left.nil(){c.val(v_x_230)}else{left}})/c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?))])?)*c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?)))?};
return Ok(c.obj(&[(S("dpiStages"),v_dpiStages_236.get()),
(S("dpiStagesY"),v_dpiStagesY_237.get())]));
}
Ok(U)
}
// MchoseHidClient_setStageDpi @ 435
fn v_MchoseHidClient_setStageDpi_228(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_229=c.slot(U);
let v_x_230=c.slot(U);
let v_y_231=c.slot(U);
c.assign(v_stage_229,arg(args,0));
c.assign(v_x_230,arg(args,1));
c.assign(v_y_231,arg(args,2));
{
let v_after_232=Cell::new(U);
store(&v_after_232,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_233,false,Some(this),&[v_y_231,v_stage_229,v_x_230])])?)?);
if c.truth(B(!c.eq(c.get(c.get(v_after_232.get(),S("dpiStages"))?,c.val(v_stage_229))?,D(c.num(c.method(c.global("Math"),S("round"),&[D(c.num(c.val(v_x_230))/c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?))])?)*c.num(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"DPI_STEP")?))))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new DPI value.")])?);
}}
}
Ok(U)
}
// callback @ 477
fn v_callback_250(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_245=caps[0];


{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_REPORT_ID")?,c.val(v_body_245)])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"PROFILE_SETTLE_MS")?])?)?;
}
Ok(U)
}
// callback @ 482
fn v_callback_251(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseHidClient_setProfile @ 471
fn v_MchoseHidClient_setProfile_243(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_244=Cell::new(U);
store(&v_profile_244,arg(args,0));
{
let v_body_245=c.slot(U);
let v_send_246=Cell::new(U);
let v_queued_247=Cell::new(U);
let v_after_248=Cell::new(U);
let v_decoded_249=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_244.get()])?));if !c.truth(left){B(c.cmp(v_profile_244.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_244.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PROFILE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Profile must be 1-"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PROFILE_COUNT")?,S(".")])])?);
}}
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_body_245,c.method(this,S("commandBody"),&[c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodeSetProfile")?,U,&[D(c.num(v_profile_244.get())-c.num(D(1.0)))])?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?])?);
store(&v_send_246,c.func(v_callback_250,true,Some(this),&[v_body_245]));
store(&v_queued_247,c.method(c.get(this,S("queue"))?,S("then"),&[v_send_246.get(),v_send_246.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_queued_247.get(),S("catch"),&[c.func(v_callback_251,false,Some(this),&[])])?)?};
let _=c.wait(v_queued_247.get())?;
store(&v_after_248,c.wait(c.method(this,S("readConfigPayload"),&[])?)?);
store(&v_decoded_249,{if c.truth(v_after_248.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_after_248.get()])?}else{Null}});
if c.truth(B(!c.truth(v_decoded_249.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the profile change.")])?);}
if c.truth(B(!c.eq(c.get(v_decoded_249.get(),S("profileIndex"))?,D(c.num(v_profile_244.get())-c.num(D(1.0)))))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not switch to that profile.")])?);
}}
}
Ok(U)
}
// callback @ 506
fn v_callback_264(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_256=caps[0];


{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_REPORT_ID")?,c.val(v_body_256)])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"PERFORMANCE_SETTLE_MS")?])?)?;
}
Ok(U)
}
// callback @ 511
fn v_callback_265(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseHidClient_writePerformance @ 497
fn v_MchoseHidClient_writePerformance_252(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_liftOffIndex_253=Cell::new(U);
let v_changes_254=Cell::new(U);
let v_applied_255=Cell::new(U);
store(&v_liftOffIndex_253,arg(args,0));
store(&v_changes_254,arg(args,1));
store(&v_applied_255,arg(args,2));
{
let v_body_256=c.slot(U);
let v_last_257=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_body_256,c.method(this,S("commandBody"),&[c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodePerformance")?,U,&[v_liftOffIndex_253.get(),v_changes_254.get()])?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?])?);
store(&v_last_257,Null);
{let v_attempt_259=Cell::new(U);store(&v_attempt_259,D(0.0));'v_loop_258: while c.truth(B(c.cmp(v_attempt_259.get(),c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"PERFORMANCE_ATTEMPTS")?)<0.0)){c.step()?;'v_loop_258_next: {{
let v_send_260=Cell::new(U);
let v_queued_261=Cell::new(U);
let v_after_262=Cell::new(U);
let v_decoded_263=Cell::new(U);
store(&v_send_260,c.func(v_callback_264,true,Some(this),&[v_body_256]));
store(&v_queued_261,c.method(c.get(this,S("queue"))?,S("then"),&[v_send_260.get(),v_send_260.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_queued_261.get(),S("catch"),&[c.func(v_callback_265,false,Some(this),&[])])?)?};
let _=c.wait(v_queued_261.get())?;
store(&v_after_262,c.wait(c.method(this,S("readConfigPayload"),&[])?)?);
store(&v_decoded_263,{if c.truth(v_after_262.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_after_262.get()])?}else{Null}});
if c.truth(v_decoded_263.get()){{

let _={store(&v_last_257,v_decoded_263.get())};
if c.truth(c.call(v_applied_255.get(),U,&[v_decoded_263.get()])?){return Ok(v_decoded_263.get());}
}}
}}let _={let old=v_attempt_259.get();let new=c.add(old,D(1.0));store(&v_attempt_259,new);new};}}
if c.truth(B(!c.truth(v_last_257.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the change.")])?);}
return Ok(v_last_257.get());
}
Ok(U)
}
// MchoseHidClient_currentLiftOffIndex @ 526
fn v_MchoseHidClient_currentLiftOffIndex_266(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_payload_267=Cell::new(U);
let v_config_268=Cell::new(U);
store(&v_payload_267,c.wait(c.method(this,S("readConfigPayload"),&[])?)?);
store(&v_config_268,{if c.truth(v_payload_267.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_payload_267.get()])?}else{Null}});
if c.truth(B(!c.truth(v_config_268.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not return its configuration.")])?);}
return Ok(c.get(v_config_268.get(),S("liftOffIndex"))?);
}
Ok(U)
}
// callback @ 543
fn v_callback_277(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_273=caps[0];
let v_c_278=Cell::new(U);
store(&v_c_278,arg(args,0));
Ok(B(c.eq(c.get(v_c_278.get(),S("liftOffIndex"))?,c.val(v_index_273))))
}
// MchoseHidClient_setLiftOffDistance @ 537
fn v_MchoseHidClient_setLiftOffDistance_269(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_label_270=Cell::new(U);
store(&v_label_270,arg(args,0));
{
let v_steps_271=Cell::new(U);
let v_step_272=Cell::new(U);
let v_index_273=c.slot(U);
let v_after_274=Cell::new(U);
store(&v_steps_271,{let left='v_opt_275: {c.get(c.get({let optional=c.get(this,S("cachedProduct"))?;if optional.nil(){break 'v_opt_275 U;}optional},S("liftOffDistances"))?,S("length"))?};if left.nil(){D(3.0)}else{left}});
store(&v_step_272,c.method(c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseLiftOffLabels")?,U,&[v_steps_271.get()])?,S("indexOf"),&[v_label_270.get()])?);
if c.truth(B(c.cmp(v_step_272.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse does not offer a "),v_label_270.get(),S(" lift-off distance.")])])?);}
c.assign(v_index_273,c.add(v_step_272.get(),{let left='v_opt_276: {c.get({let optional=c.get(this,S("cachedProduct"))?;if optional.nil(){break 'v_opt_276 U;}optional},S("liftOffIndexBase"))?};if left.nil(){D(0.0)}else{left}}));
store(&v_after_274,c.wait(c.method(this,S("writePerformance"),&[c.val(v_index_273),c.obj(&[]),c.func(v_callback_277,false,Some(this),&[v_index_273])])?)?);
if c.truth(B(!c.eq(c.get(v_after_274.get(),S("liftOffIndex"))?,c.val(v_index_273)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept that lift-off distance.")])?);
}}
}
Ok(U)
}
// callback @ 549
fn v_callback_282(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_280=caps[0];
let v_c_283=Cell::new(U);
store(&v_c_283,arg(args,0));
Ok(B(c.eq(c.get(c.get(v_c_283.get(),S("processing"))?,S("motionSync"))?,c.val(v_enabled_280))))
}
// MchoseHidClient_setMotionSync @ 548
fn v_MchoseHidClient_setMotionSync_279(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_280=c.slot(U);
c.assign(v_enabled_280,arg(args,0));
{
let v_after_281=Cell::new(U);
store(&v_after_281,c.wait(c.method(this,S("writePerformance"),&[c.wait(c.method(this,S("currentLiftOffIndex"),&[])?)?,c.obj(&[(S("motionSync"),c.val(v_enabled_280))]),c.func(v_callback_282,false,Some(this),&[v_enabled_280])])?)?);
if c.truth(B(!c.eq(c.get(c.get(v_after_281.get(),S("processing"))?,S("motionSync"))?,c.val(v_enabled_280)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the motion sync change.")])?);
}}
}
Ok(U)
}
// callback @ 555
fn v_callback_287(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_285=caps[0];
let v_c_288=Cell::new(U);
store(&v_c_288,arg(args,0));
Ok(B(c.eq(c.get(c.get(v_c_288.get(),S("processing"))?,S("angleSnapping"))?,c.val(v_enabled_285))))
}
// MchoseHidClient_setAngleSnapping @ 554
fn v_MchoseHidClient_setAngleSnapping_284(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_285=c.slot(U);
c.assign(v_enabled_285,arg(args,0));
{
let v_after_286=Cell::new(U);
store(&v_after_286,c.wait(c.method(this,S("writePerformance"),&[c.wait(c.method(this,S("currentLiftOffIndex"),&[])?)?,c.obj(&[(S("angleSnapping"),c.val(v_enabled_285))]),c.func(v_callback_287,false,Some(this),&[v_enabled_285])])?)?);
if c.truth(B(!c.eq(c.get(c.get(v_after_286.get(),S("processing"))?,S("angleSnapping"))?,c.val(v_enabled_285)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the angle snapping change.")])?);
}}
}
Ok(U)
}
// callback @ 561
fn v_callback_292(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_enabled_290=caps[0];
let v_c_293=Cell::new(U);
store(&v_c_293,arg(args,0));
Ok(B(c.eq(c.get(c.get(v_c_293.get(),S("processing"))?,S("rippleControl"))?,c.val(v_enabled_290))))
}
// MchoseHidClient_setRippleControl @ 560
fn v_MchoseHidClient_setRippleControl_289(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_290=c.slot(U);
c.assign(v_enabled_290,arg(args,0));
{
let v_after_291=Cell::new(U);
store(&v_after_291,c.wait(c.method(this,S("writePerformance"),&[c.wait(c.method(this,S("currentLiftOffIndex"),&[])?)?,c.obj(&[(S("rippleControl"),c.val(v_enabled_290))]),c.func(v_callback_292,false,Some(this),&[v_enabled_290])])?)?);
if c.truth(B(!c.eq(c.get(c.get(v_after_291.get(),S("processing"))?,S("rippleControl"))?,c.val(v_enabled_290)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the ripple control change.")])?);
}}
}
Ok(U)
}
// MchoseHidClient_getPowerModes @ 567
fn v_MchoseHidClient_getPowerModes_294(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_295=Vec::new();v_v_295.extend(c.items(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_MODES")?)?);v_v_295}));
}
Ok(U)
}
// callback @ 579
fn v_callback_300(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_name_297=caps[0];
let v_config_301=Cell::new(U);
store(&v_config_301,arg(args,0));
Ok(B(c.eq(c.get(v_config_301.get(),S("mode"))?,c.val(v_name_297))))
}
// MchoseHidClient_setPowerMode @ 575
fn v_MchoseHidClient_setPowerMode_296(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_name_297=c.slot(U);
c.assign(v_name_297,arg(args,0));
{
let v_mode_298=Cell::new(U);
let v_after_299=Cell::new(U);
store(&v_mode_298,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseModeNumber")?,U,&[c.val(v_name_297)])?);
if c.truth(B(c.eq(v_mode_298.get(),Null))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),c.val(v_name_297),S("\" mode.")])])?);}
store(&v_after_299,c.wait(c.method(this,S("writePerformance"),&[c.wait(c.method(this,S("currentLiftOffIndex"),&[])?)?,c.obj(&[(S("mode"),v_mode_298.get())]),c.func(v_callback_300,false,Some(this),&[v_name_297])])?)?);
if c.truth(B(!c.eq(c.get(v_after_299.get(),S("mode"))?,c.val(v_name_297)))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the mode change.")])?);}
}
Ok(U)
}
// callback @ 589
fn v_callback_306(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_value_304=caps[0];
let v_c_307=Cell::new(U);
store(&v_c_307,arg(args,0));
Ok(B(c.eq(c.get(v_c_307.get(),S("angleTuning"))?,c.val(v_value_304))))
}
// MchoseHidClient_setAngleTuning @ 584
fn v_MchoseHidClient_setAngleTuning_302(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_degrees_303=Cell::new(U);
store(&v_degrees_303,arg(args,0));
{
let v_value_304=c.slot(U);
let v_after_305=Cell::new(U);
c.assign(v_value_304,c.method(c.global("Math"),S("round"),&[v_degrees_303.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_value_304)])?));if !c.truth(left){B(c.cmp(c.val(v_value_304),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_MIN")?)<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_value_304),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_MAX")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Angle tuning must be "),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_MIN")?,S(" to "),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_ANGLE_TUNING_MAX")?,S(" degrees.")])])?);
}}
store(&v_after_305,c.wait(c.method(this,S("writePerformance"),&[c.wait(c.method(this,S("currentLiftOffIndex"),&[])?)?,c.obj(&[(S("angleTuning"),c.val(v_value_304))]),c.func(v_callback_306,false,Some(this),&[v_value_304])])?)?);
if c.truth(B(!c.eq(c.get(v_after_305.get(),S("angleTuning"))?,c.val(v_value_304)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the angle tuning change.")])?);
}}
}
Ok(U)
}
// callback @ 602
fn v_callback_311(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_309=caps[0];
let v_current_312=Cell::new(U);
store(&v_current_312,arg(args,0));
Ok({let v_obj_313=c.obj(&[]);c.set(v_obj_313,S("stageCount"),c.val(v_count_309))?;
c.copy(v_obj_313,{if c.truth({let left=c.get(this,S("isL7UltraFamily"))?;if c.truth(left){B(c.cmp(c.get(v_current_312.get(),S("wiredDpiIndex"))?,c.val(v_count_309))>=0.0)}else{left}}){c.obj(&[(S("wiredDpiIndex"),D(c.num(c.val(v_count_309))-c.num(D(1.0))))])}else{c.obj(&[])}})?;
c.copy(v_obj_313,{if c.truth({let left=c.get(this,S("isL7UltraFamily"))?;if c.truth(left){B(c.cmp(c.get(v_current_312.get(),S("wirelessDpiIndex"))?,c.val(v_count_309))>=0.0)}else{left}}){c.obj(&[(S("wirelessDpiIndex"),D(c.num(c.val(v_count_309))-c.num(D(1.0))))])}else{c.obj(&[])}})?;v_obj_313})
}
// MchoseHidClient_setDpiStageCount @ 598
fn v_MchoseHidClient_setDpiStageCount_308(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_309=c.slot(U);
c.assign(v_count_309,arg(args,0));
{
let v_after_310=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_309)])?));if !c.truth(left){B(c.cmp(c.val(v_count_309),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_309),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage count must be 1-"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DPI_STAGES")?,S(".")])])?);
}}
store(&v_after_310,c.wait(c.method(this,S("updateConfig"),&[c.func(v_callback_311,false,Some(this),&[v_count_309])])?)?);
if c.truth(B(!c.eq(c.get(v_after_310.get(),S("stageCount"))?,c.val(v_count_309)))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new DPI stage count.")])?);
}}
}
Ok(U)
}
// callback @ 619
fn v_callback_320(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_index_317=caps[0];
let v_reply_321=Cell::new(U);
store(&v_reply_321,arg(args,0));
Ok({let left=B(c.eq(c.get(v_reply_321.get(),D(0.0))?,c.val(v_index_317)));if c.truth(left){B(!c.eq({let left=c.get(v_reply_321.get(),D(1.0))?;if left.nil(){D(0.0)}else{left}},D(0.0)))}else{left}})
}
// MchoseHidClient_readProfileNames @ 616
fn v_MchoseHidClient_readProfileNames_314(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_names_315=Cell::new(U);
store(&v_names_315,c.list(&[]));
{let v_index_317=c.slot(U);c.assign(v_index_317,D(0.0));'v_loop_316: while c.truth(B(c.cmp(c.val(v_index_317),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_PROFILE_COUNT")?)<0.0)){c.step()?;'v_loop_316_next: {{
let v_payload_318=Cell::new(U);
let v_name_319=Cell::new(U);
store(&v_payload_318,c.wait(c.method(this,S("request"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_REPORT_ID")?,c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("readProfileName"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_TOKENS")?,c.func(v_callback_320,false,Some(this),&[v_index_317]),c.list(&[c.val(v_index_317)])])?)?);
store(&v_name_319,{if c.truth(v_payload_318.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeProfileName")?,U,&[v_payload_318.get()])?}else{Null}});
if c.truth(B(!c.truth(v_name_319.get()))){return Ok(Null);}
let _=c.method(v_names_315.get(),S("push"),&[v_name_319.get()])?;
}}let _={let old=c.val(v_index_317);let new=c.add(old,D(1.0));c.assign(v_index_317,new);new};}}
return Ok(v_names_315.get());
}
Ok(U)
}
// callback @ 637
fn v_callback_328(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_325=caps[0];
let v_reply_329=Cell::new(U);
store(&v_reply_329,arg(args,0));
Ok(B(c.eq(c.get(v_reply_329.get(),D(0.0))?,c.get(c.val(v_button_325),S("buttonIndex"))?)))
}
// MchoseHidClient_labelMacros @ 633
fn v_MchoseHidClient_labelMacros_322(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_buttons_323=Cell::new(U);
store(&v_buttons_323,arg(args,0));
{

{'v_loop_324: for elem in c.items(v_buttons_323.get())?{c.step()?;let v_button_325=c.slot(U);c.assign(v_button_325,elem);'v_loop_324_next: {{
let v_payload_326=Cell::new(U);
let v_name_327=Cell::new(U);
if c.truth(B(!c.eq(c.get(c.val(v_button_325),S("type"))?,c.get(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_TYPE")?,S("macro"))?))){break 'v_loop_324_next;}
store(&v_payload_326,c.wait(c.method(this,S("request"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_REPORT_ID")?,c.get(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_COMMAND")?,S("readButtonName"))?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_TOKENS")?,c.func(v_callback_328,false,Some(this),&[v_button_325]),c.list(&[c.get(c.val(v_button_325),S("buttonIndex"))?])])?)?);
store(&v_name_327,{if c.truth(v_payload_326.get()){c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mchoseDecodeButtonName")?,U,&[v_payload_326.get(),c.get(c.val(v_button_325),S("buttonIndex"))?])?}else{Null}});
if c.truth(v_name_327.get()){let _={let obj=c.val(v_button_325);let key=S("label");c.set(obj,key,c.concat(&[S("Macro: "),v_name_327.get(),S("")]))?};}
}}}}
}
Ok(U)
}
// callback @ 645
fn v_callback_331(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_entry_332=Cell::new(U);
store(&v_entry_332,arg(args,0));
Ok(c.get(v_entry_332.get(),S("label"))?)
}
// MchoseHidClient_getButtonOptions @ 644
fn v_MchoseHidClient_getButtonOptions_330(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTON_ACTIONS")?,S("map"),&[c.func(v_callback_331,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 665
fn v_callback_345(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_339=caps[0];


{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_REPORT_ID")?,c.val(v_body_339)])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"BUTTON_SETTLE_MS")?])?)?;
}
Ok(U)
}
// callback @ 670
fn v_callback_346(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseHidClient_setButtonMapping @ 655
fn v_MchoseHidClient_setButtonMapping_333(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_334=Cell::new(U);
let v_actionLabel_335=Cell::new(U);
store(&v_button_334,arg(args,0));
store(&v_actionLabel_335,arg(args,1));
{
let v_buttonIndex_336=Cell::new(U);
let v_action_337=Cell::new(U);
let v_tokens_338=Cell::new(U);
let v_body_339=c.slot(U);
let v_send_340=Cell::new(U);
let v_queued_341=Cell::new(U);
let v_after_342=Cell::new(U);
let v_assignments_343=Cell::new(U);
let v_applied_344=Cell::new(U);
store(&v_buttonIndex_336,c.method(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"MCHOSE_BUTTONS")?,S("indexOf"),&[v_button_334.get()])?);
if c.truth(B(c.cmp(v_buttonIndex_336.get(),D(0.0))<0.0)){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This mouse has no \""),v_button_334.get(),S("\" button.")])])?);}
store(&v_action_337,c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mchoseFindButtonAction")?,U,&[v_actionLabel_335.get()])?);
if c.truth(B(!c.truth(v_action_337.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unknown button action \""),v_actionLabel_335.get(),S("\".")])])?);}
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_tokens_338,c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mchoseEncodeButton")?,U,&[v_buttonIndex_336.get(),c.get(v_action_337.get(),S("type"))?,c.get(v_action_337.get(),S("value"))?])?);
c.assign(v_body_339,c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodeCommand")?,U,&[v_tokens_338.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_LONG_TOKENS")?])?);
store(&v_send_340,c.func(v_callback_345,true,Some(this),&[v_body_339]));
store(&v_queued_341,c.method(c.get(this,S("queue"))?,S("then"),&[v_send_340.get(),v_send_340.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_queued_341.get(),S("catch"),&[c.func(v_callback_346,false,Some(this),&[])])?)?};
let _=c.wait(v_queued_341.get())?;
store(&v_after_342,c.wait(c.method(this,S("readConfigPayload"),&[])?)?);
store(&v_assignments_343,{if c.truth(v_after_342.get()){c.call(c.load("m_mchose_buttons",super::m_mchose_buttons::init,"mchoseDecodeButtons")?,U,&[v_after_342.get()])?}else{Null}});
store(&v_applied_344,'v_opt_347: {c.get({let optional=v_assignments_343.get();if optional.nil(){break 'v_opt_347 U;}optional},v_buttonIndex_336.get())?});
if c.truth(B(!c.truth(v_applied_344.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the button change.")])?);}
if c.truth({let left=B(!c.eq(c.get(v_applied_344.get(),S("type"))?,c.get(v_action_337.get(),S("type"))?));if !c.truth(left){B(!c.eq(c.get(v_applied_344.get(),S("value"))?,c.get(v_action_337.get(),S("value"))?))}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept that button assignment.")])?);
}}
}
Ok(U)
}
// MchoseHidClient_getSleepOptions @ 682
fn v_MchoseHidClient_getSleepOptions_348(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_349=Vec::new();v_v_349.extend(c.items(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SLEEP_OPTIONS")?)?);v_v_349}));
}
Ok(U)
}
// MchoseHidClient_getDebounceMaxMs @ 685
fn v_MchoseHidClient_getDebounceMaxMs_350(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DEBOUNCE_MAX_MS")?);
}
Ok(U)
}
// callback @ 693
fn v_callback_359(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_body_354=caps[0];


{

let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_REPORT_ID")?,c.val(v_body_354)])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"delay")?,U,&[c.load("m_drivers_mchose_hid",super::m_drivers_mchose_hid::init,"SLEEP_SETTLE_MS")?])?)?;
}
Ok(U)
}
// callback @ 698
fn v_callback_360(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseHidClient_setSleepTimeout @ 689
fn v_MchoseHidClient_setSleepTimeout_351(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_352=Cell::new(U);
store(&v_seconds_352,arg(args,0));
{
let v_minutes_353=Cell::new(U);
let v_body_354=c.slot(U);
let v_send_355=Cell::new(U);
let v_queued_356=Cell::new(U);
let v_after_357=Cell::new(U);
let v_decoded_358=Cell::new(U);
store(&v_minutes_353,c.method(c.global("Math"),S("round"),&[D(c.num(c.method(c.global("Math"),S("max"),&[D(0.0),v_seconds_352.get()])?)/c.num(D(60.0)))])?);
let _=c.wait(c.method(this,S("open"),&[])?)?;
c.assign(v_body_354,c.method(this,S("commandBody"),&[c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseEncodeSleep")?,U,&[v_minutes_353.get()])?,c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_SHORT_TOKENS")?])?);
store(&v_send_355,c.func(v_callback_359,true,Some(this),&[v_body_354]));
store(&v_queued_356,c.method(c.get(this,S("queue"))?,S("then"),&[v_send_355.get(),v_send_355.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_queued_356.get(),S("catch"),&[c.func(v_callback_360,false,Some(this),&[])])?)?};
let _=c.wait(v_queued_356.get())?;
store(&v_after_357,c.wait(c.method(this,S("readConfigPayload"),&[])?)?);
store(&v_decoded_358,{if c.truth(v_after_357.get()){c.call(c.load("m_mchose_index",super::m_mchose_index::init,"mchoseDecodeConfig")?,U,&[v_after_357.get()])?}else{Null}});
if c.truth(B(!c.truth(v_decoded_358.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the sleep timeout.")])?);}
if c.truth(B(!c.eq(c.get(v_decoded_358.get(),S("sleep"))?,v_minutes_353.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not accept that sleep timeout.")])?);}
}
Ok(U)
}
// MchoseHidClient_setDebounceTime @ 708
fn v_MchoseHidClient_setDebounceTime_361(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_362=Cell::new(U);
store(&v_milliseconds_362,arg(args,0));
{
let v_after_363=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_362.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_362.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_362.get(),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DEBOUNCE_MAX_MS")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("Error"),&[c.concat(&[S("Debounce must be 0-"),c.load("m_mchose_index",super::m_mchose_index::init,"MCHOSE_DEBOUNCE_MAX_MS")?,S(" ms.")])])?);
}}
store(&v_after_363,c.wait(c.method(this,S("updateConfig"),&[c.obj(&[(S("keyDebounce"),v_milliseconds_362.get())])])?)?);
if c.truth(B(!c.eq(c.get(v_after_363.get(),S("keyDebounce"))?,v_milliseconds_362.get()))){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not accept the new debounce time.")])?);
}}
}
Ok(U)
}
// MchoseHidClient_setDpi @ 718
fn v_MchoseHidClient_setDpi_364(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_365=Cell::new(U);
store(&v_dpi_365,arg(args,0));
{

return Ok(c.method(this,S("setStageDpi"),&[Null,v_dpi_365.get()])?);
}
Ok(U)
}
// MchoseHidClient_fields @ 0
fn v_MchoseHidClient_fields_366(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("cachedProduct");c.set(obj,key,U)?};
let _={let obj=this;let key=S("receiverProductId");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("unansweredCommands");c.set(obj,key,c.new_(c.global("Set"),&[])?)?};
}
Ok(U)
}
