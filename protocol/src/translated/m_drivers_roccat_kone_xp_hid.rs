// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/roccat/kone-xp-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_roccat_kone_xp_hid","hasConfigCollection",c.func(v_hasConfigCollection_1,false,None,&[]));
c.define("m_drivers_roccat_kone_xp_hid","enabledSlots",c.func(v_enabledSlots_9,false,None,&[]));
c.define("m_drivers_roccat_kone_xp_hid","sameBytes",c.func(v_sameBytes_14,false,None,&[]));
c.define("m_drivers_roccat_kone_xp_hid","differingOffsets",c.func(v_differingOffsets_20,false,None,&[]));
c.define("m_drivers_roccat_kone_xp_hid","errorMessage",c.func(v_errorMessage_26,false,None,&[]));
c.define("m_drivers_roccat_kone_xp_hid","enabledSlotAt",c.func(v_enabledSlotAt_28,false,None,&[]));
c.define("m_drivers_roccat_kone_xp_hid","ACK_POLLS",D(20.0));
c.define("m_drivers_roccat_kone_xp_hid","REQUIRED_FEATURE_IDS",c.list(&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("select"))?,c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("activeProfile"))?,c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?,c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("buttons"))?]));
c.define("m_drivers_roccat_kone_xp_hid","RoccatKoneXpHidClient",{let class=c.class("RoccatKoneXpHidClient",U,c.func(v_RoccatKoneXpHidClient_fields_227,false,None,&[]),c.func(v_RoccatKoneXpHidClient_constructor_32,false,None,&[]),&[(true,false,"isSupported",c.func(v_RoccatKoneXpHidClient_isSupported_34,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_RoccatKoneXpHidClient_getDpiOptions_36,false,None,&[])),
(false,false,"getSupportedPollingRates",c.func(v_RoccatKoneXpHidClient_getSupportedPollingRates_37,false,None,&[])),
(false,false,"displayName",c.func(v_RoccatKoneXpHidClient_displayName_39,false,None,&[])),
(false,false,"deviceBrand",c.func(v_RoccatKoneXpHidClient_deviceBrand_40,false,None,&[])),
(false,false,"open",c.func(v_RoccatKoneXpHidClient_open_41,false,None,&[])),
(false,false,"openFor",c.func(v_RoccatKoneXpHidClient_openFor_42,true,None,&[])),
(false,false,"close",c.func(v_RoccatKoneXpHidClient_close_47,true,None,&[])),
(false,false,"run",c.func(v_RoccatKoneXpHidClient_run_54,false,None,&[])),
(false,false,"delay",c.func(v_RoccatKoneXpHidClient_delay_61,false,None,&[])),
(false,false,"assertCurrent",c.func(v_RoccatKoneXpHidClient_assertCurrent_65,false,None,&[])),
(false,false,"receive",c.func(v_RoccatKoneXpHidClient_receive_67,true,None,&[])),
(false,false,"selectRecord",c.func(v_RoccatKoneXpHidClient_selectRecord_70,true,None,&[])),
(false,false,"readActiveProfile",c.func(v_RoccatKoneXpHidClient_readActiveProfile_74,true,None,&[])),
(false,false,"readRecord",c.func(v_RoccatKoneXpHidClient_readRecord_76,true,None,&[])),
(false,false,"readBlock",c.func(v_RoccatKoneXpHidClient_readBlock_81,true,None,&[])),
(false,false,"readButtonsBlock",c.func(v_RoccatKoneXpHidClient_readButtonsBlock_85,true,None,&[])),
(false,false,"cachedSettings",c.func(v_RoccatKoneXpHidClient_cachedSettings_89,false,None,&[])),
(false,false,"cachedButtonMappings",c.func(v_RoccatKoneXpHidClient_cachedButtonMappings_91,false,None,&[])),
(false,false,"read",c.func(v_RoccatKoneXpHidClient_read_92,true,None,&[])),
(false,false,"readStatus",c.func(v_RoccatKoneXpHidClient_readStatus_100,true,None,&[])),
(false,false,"waitAck",c.func(v_RoccatKoneXpHidClient_waitAck_103,true,None,&[])),
(false,false,"sendRecord",c.func(v_RoccatKoneXpHidClient_sendRecord_109,true,None,&[])),
(false,false,"writeRecord",c.func(v_RoccatKoneXpHidClient_writeRecord_113,false,None,&[])),
(false,false,"unknownRecord",c.func(v_RoccatKoneXpHidClient_unknownRecord_135,false,None,&[])),
(false,false,"dropCache",c.func(v_RoccatKoneXpHidClient_dropCache_142,false,None,&[])),
(false,false,"dropOtherProfiles",c.func(v_RoccatKoneXpHidClient_dropOtherProfiles_145,false,None,&[])),
(false,false,"writeSettings",c.func(v_RoccatKoneXpHidClient_writeSettings_147,true,None,&[])),
(false,false,"writeStages",c.func(v_RoccatKoneXpHidClient_writeStages_155,false,None,&[])),
(false,false,"setPollingRate",c.func(v_RoccatKoneXpHidClient_setPollingRate_161,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_RoccatKoneXpHidClient_setDpiStageValue_166,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_RoccatKoneXpHidClient_setActiveDpiStage_174,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_RoccatKoneXpHidClient_setDpiStageCount_178,true,None,&[])),
(false,false,"setButtonMapping",c.func(v_RoccatKoneXpHidClient_setButtonMapping_202,true,None,&[])),
(false,false,"toStatus",c.func(v_RoccatKoneXpHidClient_toStatus_212,false,None,&[]))]);class});
Ok(U)
}
// callback @ 14
fn v_callback_7(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_id_6=caps[0];
let v_report_8=Cell::new(U);
store(&v_report_8,arg(args,0));
Ok(B(c.eq(c.get(v_report_8.get(),S("reportId"))?,c.val(v_id_6))))
}
// callback @ 14
fn v_callback_5(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_collection_4=caps[0];
let v_id_6=c.slot(U);
c.assign(v_id_6,arg(args,0));
Ok(c.method({let left=c.get(c.val(v_collection_4),S("featureReports"))?;if left.nil(){c.list(&[])}else{left}},S("some"),&[c.func(v_callback_7,false,Some(this),&[v_id_6])])?)
}
// callback @ 12
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=c.slot(U);
c.assign(v_collection_4,arg(args,0));
Ok({let left={let left={let left=B(c.eq(c.get(c.val(v_collection_4),S("usagePage"))?,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_USAGE_PAGE")?));if c.truth(left){B(c.eq(c.get(c.val(v_collection_4),S("usage"))?,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_USAGE")?))}else{left}};if c.truth(left){c.method(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"REQUIRED_FEATURE_IDS")?,S("every"),&[c.func(v_callback_5,false,Some(this),&[v_collection_4])])?}else{left}};if !c.truth(left){c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"hasConfigCollection")?,U,&[{let left=c.get(c.val(v_collection_4),S("children"))?;if left.nil(){c.list(&[])}else{left}}])?}else{left}})
}
// hasConfigCollection @ 11
fn v_hasConfigCollection_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("some"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 19
fn v_callback_11(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_on_12=Cell::new(U);
let v_slot_13=Cell::new(U);
store(&v_on_12,arg(args,0));
store(&v_slot_13,arg(args,1));
Ok({if c.truth(v_on_12.get()){c.list(&[v_slot_13.get()])}else{c.list(&[])}})
}
// enabledSlots @ 18
fn v_enabledSlots_9(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_10=Cell::new(U);
store(&v_settings_10,arg(args,0));
{

return Ok(c.method(c.get(v_settings_10.get(),S("stageEnabled"))?,S("flatMap"),&[c.func(v_callback_11,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 22
fn v_callback_17(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_b_16=caps[0];
let v_value_18=Cell::new(U);
let v_index_19=Cell::new(U);
store(&v_value_18,arg(args,0));
store(&v_index_19,arg(args,1));
Ok(B(c.eq(v_value_18.get(),c.get(c.val(v_b_16),v_index_19.get())?)))
}
// sameBytes @ 21
fn v_sameBytes_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_15=Cell::new(U);
let v_b_16=c.slot(U);
store(&v_a_15,arg(args,0));
c.assign(v_b_16,arg(args,1));
{

return Ok({let left=B(c.eq(c.get(v_a_15.get(),S("length"))?,c.get(c.val(v_b_16),S("length"))?));if c.truth(left){c.method(v_a_15.get(),S("every"),&[c.func(v_callback_17,false,Some(this),&[v_b_16])])?}else{left}});
}
Ok(U)
}
// differingOffsets @ 25
fn v_differingOffsets_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_a_21=Cell::new(U);
let v_b_22=Cell::new(U);
store(&v_a_21,arg(args,0));
store(&v_b_22,arg(args,1));
{
let v_offsets_23=Cell::new(U);
store(&v_offsets_23,c.list(&[]));
{let v_index_25=Cell::new(U);store(&v_index_25,D(0.0));'v_loop_24: while c.truth(B(c.cmp(v_index_25.get(),c.method(c.global("Math"),S("max"),&[c.get(v_a_21.get(),S("length"))?,c.get(v_b_22.get(),S("length"))?])?)<0.0)){c.step()?;'v_loop_24_next: {{

if c.truth(B(!c.eq(c.get(v_a_21.get(),v_index_25.get())?,c.get(v_b_22.get(),v_index_25.get())?))){let _=c.method(v_offsets_23.get(),S("push"),&[c.concat(&[S("0x"),c.method(v_index_25.get(),S("toString"),&[D(16.0)])?,S("")])])?;}
}}let _={let old=v_index_25.get();let new=c.add(old,D(1.0));store(&v_index_25,new);new};}}
return Ok(c.method(v_offsets_23.get(),S("join"),&[S(", ")])?);
}
Ok(U)
}
// errorMessage @ 33
fn v_errorMessage_26(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_27=Cell::new(U);
store(&v_error_27,arg(args,0));
{

return Ok({if c.truth(B(c.is_a(v_error_27.get(),c.global("Error")))){c.get(v_error_27.get(),S("message"))?}else{c.call(c.global("String"),U,&[v_error_27.get()])?}});
}
Ok(U)
}
// enabledSlotAt @ 37
fn v_enabledSlotAt_28(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_settings_29=Cell::new(U);
let v_position_30=Cell::new(U);
store(&v_settings_29,arg(args,0));
store(&v_position_30,arg(args,1));
{
let v_slots_31=Cell::new(U);
store(&v_slots_31,c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"enabledSlots")?,U,&[v_settings_29.get()])?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_position_30.get()])?));if !c.truth(left){B(c.cmp(v_position_30.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_position_30.get(),c.get(v_slots_31.get(),S("length"))?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: DPI stage "),c.add(v_position_30.get(),D(1.0)),S(" is not enabled ("),c.get(v_slots_31.get(),S("length"))?,S(" enabled)")])])?);
}}
return Ok(c.get(v_slots_31.get(),v_position_30.get())?);
}
Ok(U)
}
// RoccatKoneXpHidClient_constructor @ 88
fn v_RoccatKoneXpHidClient_constructor_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_33=Cell::new(U);
store(&v_device_33,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_33.get())?};
}
Ok(U)
}
// RoccatKoneXpHidClient_isSupported @ 92
fn v_RoccatKoneXpHidClient_isSupported_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_35=Cell::new(U);
store(&v_device_35,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_35.get(),S("vendorId"))?,c.load("m_roccat_index",super::m_roccat_index::init,"ROCCAT_VENDOR_ID")?));if c.truth(left){B(c.eq(c.get(v_device_35.get(),S("productId"))?,c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_PID")?))}else{left}};if c.truth(left){c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"hasConfigCollection")?,U,&[c.get(v_device_35.get(),S("collections"))?])?}else{left}});
}
Ok(U)
}
// RoccatKoneXpHidClient_getDpiOptions @ 103
fn v_RoccatKoneXpHidClient_getDpiOptions_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpDpiOptions")?,U,&[])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_getSupportedPollingRates @ 107
fn v_RoccatKoneXpHidClient_getSupportedPollingRates_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&{let mut v_v_38=Vec::new();v_v_38.extend(c.items(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_POLLING_RATES")?)?);v_v_38}));
}
Ok(U)
}
// RoccatKoneXpHidClient_displayName @ 111
fn v_RoccatKoneXpHidClient_displayName_39(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_NAME")?);
}
Ok(U)
}
// RoccatKoneXpHidClient_deviceBrand @ 115
fn v_RoccatKoneXpHidClient_deviceBrand_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(S("ROCCAT"));
}
Ok(U)
}
// RoccatKoneXpHidClient_open @ 119
fn v_RoccatKoneXpHidClient_open_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.method(this,S("openFor"),&[c.get(this,S("generation"))?])?);
}
Ok(U)
}
// callback @ 130
fn v_callback_45(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 134
fn v_callback_46(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
}
Ok(U)
}
// RoccatKoneXpHidClient_openFor @ 127
fn v_RoccatKoneXpHidClient_openFor_42(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_43=Cell::new(U);
store(&v_generation_43,arg(args,0));
{

{'v_loop_44: while c.truth(c.get(this,S("closing"))?){c.step()?;'v_loop_44_next: {let _=c.wait(c.method(c.get(this,S("closing"))?,S("catch"),&[c.func(v_callback_45,false,Some(this),&[])])?)?;}}}
let _=c.method(this,S("assertCurrent"),&[v_generation_43.get()])?;
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){return Ok(U);}
let _={let obj=this;let key=S("opening");let old=c.get(obj,key)?;let new={let left=old;if left.nil(){c.method(c.method(c.get(this,S("device"))?,S("open"),&[])?,S("finally"),&[c.func(v_callback_46,false,Some(this),&[])])?}else{left}};c.set(obj,key,new)?;new};
let _=c.wait(c.get(this,S("opening"))?)?;
}
Ok(U)
}
// callback @ 156
fn v_callback_50(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_closing_49=caps[0];


{

if c.truth(B(c.eq(c.get(this,S("closing"))?,c.val(v_closing_49)))){let _={let obj=this;let key=S("closing");c.set(obj,key,Null)?};}
}
Ok(U)
}
// callback @ 150
fn v_callback_52(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 153
fn v_callback_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// callback @ 148
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_previous_48=caps[0];


{

if c.truth(c.val(v_previous_48)){let _=c.wait(c.method(c.val(v_previous_48),S("catch"),&[c.func(v_callback_52,false,Some(this),&[])])?)?;}
if c.truth(c.get(this,S("opening"))?){let _=c.wait(c.method(c.get(this,S("opening"))?,S("catch"),&[c.func(v_callback_53,false,Some(this),&[])])?)?;}
if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// RoccatKoneXpHidClient_close @ 142
fn v_RoccatKoneXpHidClient_close_47(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_previous_48=c.slot(U);
let v_closing_49=c.slot(U);
let _={let obj=this;let key=S("generation");let old=c.get(obj,key)?;let new=c.add(old,D(1.0));c.set(obj,key,new)?;new};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("cached");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,Null)?};
c.assign(v_previous_48,c.get(this,S("closing"))?);
c.assign(v_closing_49,c.method(c.call(c.func(v_callback_51,true,Some(this),&[v_previous_48]),U,&[])?,S("finally"),&[c.func(v_callback_50,false,Some(this),&[v_closing_49])])?);
let _={let obj=this;let key=S("closing");c.set(obj,key,c.val(v_closing_49))?};
let _=c.wait(c.val(v_closing_49))?;
}
Ok(U)
}
// callback @ 169
fn v_callback_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_generation_56=caps[0];
let v_task_55=caps[1];


{

let _=c.method(this,S("assertCurrent"),&[c.val(v_generation_56)])?;
return Ok(c.call(c.val(v_task_55),U,&[])?);
}
Ok(U)
}
// callback @ 174
fn v_callback_60(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// RoccatKoneXpHidClient_run @ 167
fn v_RoccatKoneXpHidClient_run_54(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_task_55=c.slot(U);
c.assign(v_task_55,arg(args,0));
{
let v_generation_56=c.slot(U);
let v_guarded_57=Cell::new(U);
let v_next_58=Cell::new(U);
c.assign(v_generation_56,c.get(this,S("generation"))?);
store(&v_guarded_57,c.func(v_callback_59,false,Some(this),&[v_generation_56,v_task_55]));
store(&v_next_58,c.method(c.get(this,S("queue"))?,S("then"),&[v_guarded_57.get(),v_guarded_57.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_58.get(),S("catch"),&[c.func(v_callback_60,false,Some(this),&[])])?)?};
return Ok(v_next_58.get());
}
Ok(U)
}
// callback @ 178
fn v_callback_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_62=caps[0];
let v_resolve_64=Cell::new(U);
store(&v_resolve_64,arg(args,0));
{

let _=c.call(c.global("setTimeout"),U,&[v_resolve_64.get(),c.val(v_ms_62)])?;
}
Ok(U)
}
// RoccatKoneXpHidClient_delay @ 177
fn v_RoccatKoneXpHidClient_delay_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_62=c.slot(U);
c.assign(v_ms_62,arg(args,0));
{

return Ok(c.new_(c.global("Promise"),&[c.func(v_callback_63,false,Some(this),&[v_ms_62])])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_assertCurrent @ 181
fn v_RoccatKoneXpHidClient_assertCurrent_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_generation_66=Cell::new(U);
store(&v_generation_66,arg(args,0));
{

if c.truth(B(!c.eq(v_generation_66.get(),c.get(this,S("generation"))?))){return Err(c.new_(c.global("Error"),&[S("Kone XP: the device was closed before the request finished")])?);}
}
Ok(U)
}
// RoccatKoneXpHidClient_receive @ 186
fn v_RoccatKoneXpHidClient_receive_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reportId_68=Cell::new(U);
store(&v_reportId_68,arg(args,0));
{
let v_view_69=Cell::new(U);
store(&v_view_69,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[v_reportId_68.get()])?)?);
return Ok(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpNormaliseFeature")?,U,&[v_reportId_68.get(),c.new_(c.global("Uint8Array"),&[c.get(v_view_69.get(),S("buffer"))?,c.get(v_view_69.get(),S("byteOffset"))?,c.get(v_view_69.get(),S("byteLength"))?])?])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_selectRecord @ 195
fn v_RoccatKoneXpHidClient_selectRecord_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_71=Cell::new(U);
let v_request_72=Cell::new(U);
let v_generation_73=Cell::new(U);
store(&v_profile_71,arg(args,0));
store(&v_request_72,arg(args,1));
store(&v_generation_73,arg(args,2));
{

let _=c.method(this,S("assertCurrent"),&[v_generation_73.get()])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("select"))?,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpEncodeSelect")?,U,&[v_profile_71.get(),v_request_72.get()])?])?)?;
let _=c.wait(c.method(this,S("waitAck"),&[c.concat(&[S("the select of profile "),c.add(v_profile_71.get(),D(1.0)),S("")]),v_generation_73.get()])?)?;
}
Ok(U)
}
// RoccatKoneXpHidClient_readActiveProfile @ 201
fn v_RoccatKoneXpHidClient_readActiveProfile_74(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_profile_75=Cell::new(U);
store(&v_profile_75,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpDecodeActiveProfile")?,U,&[c.wait(c.method(this,S("receive"),&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("activeProfile"))?])?)?])?);
if c.truth(B(c.eq(v_profile_75.get(),Null))){return Err(c.new_(c.global("Error"),&[S("Kone XP: the active-profile report carried no profile")])?);}
return Ok(v_profile_75.get());
}
Ok(U)
}
// RoccatKoneXpHidClient_readRecord @ 208
fn v_RoccatKoneXpHidClient_readRecord_76(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_77=Cell::new(U);
let v_request_78=Cell::new(U);
let v_reportId_79=Cell::new(U);
let v_generation_80=Cell::new(U);
store(&v_profile_77,arg(args,0));
store(&v_request_78,arg(args,1));
store(&v_reportId_79,arg(args,2));
store(&v_generation_80,arg(args,3));
{

let _=c.wait(c.method(this,S("selectRecord"),&[v_profile_77.get(),v_request_78.get(),v_generation_80.get()])?)?;
let _=c.method(this,S("assertCurrent"),&[v_generation_80.get()])?;
return Ok(c.method(this,S("receive"),&[v_reportId_79.get()])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_readBlock @ 214
fn v_RoccatKoneXpHidClient_readBlock_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_82=Cell::new(U);
let v_generation_83=Cell::new(U);
store(&v_profile_82,arg(args,0));
store(&v_generation_83,arg(args,1));
{
let v_raw_84=Cell::new(U);
store(&v_raw_84,c.wait(c.method(this,S("readRecord"),&[v_profile_82.get(),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_SELECT")?,S("settings"))?,c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?,v_generation_83.get()])?)?);
return Ok(c.obj(&[(S("raw"),v_raw_84.get()),
(S("settings"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpDecodeSettings")?,U,&[v_raw_84.get(),v_profile_82.get()])?)]));
}
Ok(U)
}
// RoccatKoneXpHidClient_readButtonsBlock @ 219
fn v_RoccatKoneXpHidClient_readButtonsBlock_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_86=Cell::new(U);
let v_generation_87=Cell::new(U);
store(&v_profile_86,arg(args,0));
store(&v_generation_87,arg(args,1));
{
let v_raw_88=Cell::new(U);
store(&v_raw_88,c.wait(c.method(this,S("readRecord"),&[v_profile_86.get(),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_SELECT")?,S("buttons"))?,c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("buttons"))?,v_generation_87.get()])?)?);
return Ok(c.obj(&[(S("raw"),v_raw_88.get()),
(S("buttons"),c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpDecodeButtons")?,U,&[v_raw_88.get(),v_profile_86.get()])?)]));
}
Ok(U)
}
// RoccatKoneXpHidClient_cachedSettings @ 224
fn v_RoccatKoneXpHidClient_cachedSettings_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_90: {c.get({let optional=c.get(this,S("cached"))?;if optional.nil(){break 'v_opt_90 U;}optional},S("settings"))?};if left.nil(){Null}else{left}});
}
Ok(U)
}
// RoccatKoneXpHidClient_cachedButtonMappings @ 228
fn v_RoccatKoneXpHidClient_cachedButtonMappings_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.get(this,S("cachedButtons"))?){c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpButtonMappings")?,U,&[c.get(c.get(this,S("cachedButtons"))?,S("buttons"))?])?}else{Null}});
}
Ok(U)
}
// RoccatKoneXpHidClient_read @ 232
fn v_RoccatKoneXpHidClient_read_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_generation_93=Cell::new(U);
let v_reading_94=Cell::new(U);
store(&v_generation_93,c.get(this,S("generation"))?);
let _=c.wait(c.method(this,S("openFor"),&[v_generation_93.get()])?)?;
let _=c.method(this,S("assertCurrent"),&[v_generation_93.get()])?;
store(&v_reading_94,c.obj(&[(S("firmware"),Null),
(S("profile"),Null),
(S("settings"),Null),
(S("buttons"),Null),
(S("error"),Null)]));
{let result=match (||->Result<Flow,V>{{

let _={let obj=v_reading_94.get();let key=S("firmware");c.set(obj,key,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpDecodeFirmware")?,U,&[c.wait(c.method(this,S("receive"),&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("firmware"))?])?)?])?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{


}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
{let result=match (||->Result<Flow,V>{{
let v_profile_95=Cell::new(U);
let v_block_96=Cell::new(U);
let _=c.method(this,S("assertCurrent"),&[v_generation_93.get()])?;
store(&v_profile_95,c.wait(c.method(this,S("readActiveProfile"),&[])?)?);
let _={let obj=v_reading_94.get();let key=S("profile");c.set(obj,key,v_profile_95.get())?};
store(&v_block_96,c.wait(c.method(this,S("readBlock"),&[v_profile_95.get(),v_generation_93.get()])?)?);
let _=c.method(this,S("assertCurrent"),&[v_generation_93.get()])?;
let _={let obj=this;let key=S("cached");c.set(obj,key,v_block_96.get())?};
let _={let obj=v_reading_94.get();let key=S("settings");c.set(obj,key,c.get(v_block_96.get(),S("settings"))?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_97=Cell::new(U);store(&v_error_97,caught);{

let _=c.method(this,S("assertCurrent"),&[v_generation_93.get()])?;
let _={let obj=this;let key=S("cached");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,Null)?};
let _={let obj=v_reading_94.get();let key=S("error");c.set(obj,key,c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"errorMessage")?,U,&[v_error_97.get()])?)?};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
if c.truth({let left=B(!c.eq(c.get(v_reading_94.get(),S("settings"))?,Null));if c.truth(left){B(!c.eq(c.get(v_reading_94.get(),S("profile"))?,Null))}else{left}}){{

{let result=match (||->Result<Flow,V>{{
let v_buttons_98=Cell::new(U);
let _=c.method(this,S("assertCurrent"),&[v_generation_93.get()])?;
store(&v_buttons_98,c.wait(c.method(this,S("readButtonsBlock"),&[c.get(v_reading_94.get(),S("profile"))?,v_generation_93.get()])?)?);
let _=c.method(this,S("assertCurrent"),&[v_generation_93.get()])?;
let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,v_buttons_98.get())?};
let _={let obj=v_reading_94.get();let key=S("buttons");c.set(obj,key,c.get(v_buttons_98.get(),S("buttons"))?)?};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_99=Cell::new(U);store(&v_error_99,caught);{

let _=c.method(this,S("assertCurrent"),&[v_generation_93.get()])?;
let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,Null)?};
if c.truth(B(c.eq(c.get(v_reading_94.get(),S("error"))?,Null))){let _={let obj=v_reading_94.get();let key=S("error");c.set(obj,key,c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"errorMessage")?,U,&[v_error_99.get()])?)?};}
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}}
let _=c.method(this,S("assertCurrent"),&[v_generation_93.get()])?;
return Ok(v_reading_94.get());
}
Ok(U)
}
// callback @ 284
fn v_callback_102(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("read"),&[])?)
}
// RoccatKoneXpHidClient_readStatus @ 283
fn v_RoccatKoneXpHidClient_readStatus_100(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_reading_101=Cell::new(U);
store(&v_reading_101,c.wait(c.method(this,S("run"),&[c.func(v_callback_102,false,Some(this),&[])])?)?);
return Ok(c.method(this,S("toStatus"),&[v_reading_101.get()])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_waitAck @ 291
fn v_RoccatKoneXpHidClient_waitAck_103(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_what_104=Cell::new(U);
let v_generation_105=Cell::new(U);
store(&v_what_104,arg(args,0));
store(&v_generation_105,arg(args,1));
{
let v_last_106=Cell::new(U);
store(&v_last_106,D(-c.num(D(1.0))));
{let v_attempt_108=Cell::new(U);store(&v_attempt_108,D(0.0));'v_loop_107: while c.truth(B(c.cmp(v_attempt_108.get(),c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"ACK_POLLS")?)<0.0)){c.step()?;'v_loop_107_next: {{

let _=c.wait(c.method(this,S("delay"),&[c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_ACK_DELAY_MS")?])?)?;
let _=c.method(this,S("assertCurrent"),&[v_generation_105.get()])?;
let _={store(&v_last_106,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpDecodeAck")?,U,&[c.wait(c.method(this,S("receive"),&[c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("select"))?])?)?])?)};
if c.truth(B(c.eq(v_last_106.get(),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_ACK")?,S("ok"))?))){return Ok(U);}
if c.truth(B(c.eq(v_last_106.get(),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_ACK")?,S("error"))?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: the mouse rejected "),v_what_104.get(),S("")])])?);}
}}let _={let old=v_attempt_108.get();let new=c.add(old,D(1.0));store(&v_attempt_108,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: no acknowledgement for "),v_what_104.get(),S(" (last status 0x"),c.method(c.method(v_last_106.get(),S("toString"),&[D(16.0)])?,S("padStart"),&[D(2.0),S("0")])?,S(")")])])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_sendRecord @ 305
fn v_RoccatKoneXpHidClient_sendRecord_109(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_block_110=Cell::new(U);
let v_what_111=Cell::new(U);
let v_generation_112=Cell::new(U);
store(&v_block_110,arg(args,0));
store(&v_what_111,arg(args,1));
store(&v_generation_112,arg(args,2));
{

let _=c.method(this,S("assertCurrent"),&[v_generation_112.get()])?;
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(v_block_110.get(),D(0.0))?,c.method(v_block_110.get(),S("slice"),&[D(1.0)])?])?)?;
let _=c.wait(c.method(this,S("waitAck"),&[c.concat(&[S("the "),v_what_111.get(),S(" write for profile "),c.add(c.get(v_block_110.get(),D(2.0))?,D(1.0)),S("")]),v_generation_112.get()])?)?;
}
Ok(U)
}
// callback @ 323
fn v_callback_119(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_read_116=caps[0];
let v_report_115=caps[1];
let v_keep_118=caps[2];
let v_build_117=caps[3];
let v_what_114=caps[4];


{
let v_generation_120=Cell::new(U);
let v_profile_121=Cell::new(U);
let v_before_122=Cell::new(U);
let v_next_123=Cell::new(U);
let v_after_124=Cell::new(U);
let v_found_125=Cell::new(U);
let v_mismatch_126=Cell::new(U);
let v_check_127=Cell::new(U);
let v_restored_128=Cell::new(U);
store(&v_generation_120,c.get(this,S("generation"))?);
let _=c.wait(c.method(this,S("openFor"),&[v_generation_120.get()])?)?;
let _=c.method(this,S("assertCurrent"),&[v_generation_120.get()])?;
store(&v_profile_121,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_profile_121,c.wait(c.method(this,S("readActiveProfile"),&[])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_129=Cell::new(U);store(&v_error_129,caught);{

let _=c.method(this,S("assertCurrent"),&[v_generation_120.get()])?;
let _={let obj=this;let key=S("cached");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,Null)?};
return Err(v_error_129.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertCurrent"),&[v_generation_120.get()])?;
let _=c.method(this,S("dropOtherProfiles"),&[v_profile_121.get()])?;
store(&v_before_122,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_before_122,c.wait(c.call(c.val(v_read_116),U,&[v_profile_121.get(),v_generation_120.get()])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_130=Cell::new(U);store(&v_error_130,caught);{

let _=c.method(this,S("assertCurrent"),&[v_generation_120.get()])?;
let _=c.method(this,S("dropCache"),&[c.val(v_report_115),v_generation_120.get()])?;
return Err(v_error_130.get());
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertCurrent"),&[v_generation_120.get()])?;
let _=c.call(c.val(v_keep_118),U,&[v_before_122.get()])?;
store(&v_next_123,c.call(c.val(v_build_117),U,&[v_before_122.get()])?);
if c.truth({let left=B(c.eq(v_next_123.get(),Null));if !c.truth(left){c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"sameBytes")?,U,&[v_next_123.get(),c.get(v_before_122.get(),S("raw"))?])?}else{left}}){return Ok(v_before_122.get());}
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendRecord"),&[v_next_123.get(),c.val(v_what_114),v_generation_120.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_131=Cell::new(U);store(&v_error_131,caught);{

if c.truth(B(!c.eq(v_generation_120.get(),c.get(this,S("generation"))?))){return Err(v_error_131.get());}
return Err(c.method(this,S("unknownRecord"),&[c.val(v_what_114),c.get(v_before_122.get(),S("raw"))?,v_generation_120.get(),v_error_131.get()])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_after_124,Null);
store(&v_found_125,S(""));
{let result=match (||->Result<Flow,V>{{

let _={store(&v_after_124,c.wait(c.call(c.val(v_read_116),U,&[v_profile_121.get(),v_generation_120.get()])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_132=Cell::new(U);store(&v_error_132,caught);{

let _={store(&v_found_125,c.concat(&[S("no valid read ("),c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"errorMessage")?,U,&[v_error_132.get()])?,S(")")]))};
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertCurrent"),&[v_generation_120.get()])?;
if c.truth(B(!c.eq(v_after_124.get(),Null))){{

if c.truth(c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"sameBytes")?,U,&[c.get(v_after_124.get(),S("raw"))?,v_next_123.get()])?){{

let _=c.call(c.val(v_keep_118),U,&[v_after_124.get()])?;
return Ok(v_after_124.get());
}}
let _={store(&v_found_125,c.concat(&[S("bytes "),c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"differingOffsets")?,U,&[c.get(v_after_124.get(),S("raw"))?,v_next_123.get()])?,S(" differ")]))};
}}
store(&v_mismatch_126,c.concat(&[S("the "),c.val(v_what_114),S(" read back after the write did not match what was written ("),v_found_125.get(),S(")")]));
{let result=match (||->Result<Flow,V>{{

let _=c.wait(c.method(this,S("sendRecord"),&[c.get(v_before_122.get(),S("raw"))?,c.val(v_what_114),v_generation_120.get()])?)?;
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_133=Cell::new(U);store(&v_error_133,caught);{

if c.truth(B(!c.eq(v_generation_120.get(),c.get(this,S("generation"))?))){return Err(v_error_133.get());}
return Err(c.method(this,S("unknownRecord"),&[c.val(v_what_114),c.get(v_before_122.get(),S("raw"))?,v_generation_120.get(),v_error_133.get(),c.concat(&[S(""),v_mismatch_126.get(),S(", and writing the previous block back was not confirmed")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
store(&v_check_127,U);
{let result=match (||->Result<Flow,V>{{

let _={store(&v_check_127,c.wait(c.call(c.val(v_read_116),U,&[v_profile_121.get(),v_generation_120.get()])?)?)};
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{let v_error_134=Cell::new(U);store(&v_error_134,caught);{

if c.truth(B(!c.eq(v_generation_120.get(),c.get(this,S("generation"))?))){return Err(v_error_134.get());}
return Err(c.method(this,S("unknownRecord"),&[c.val(v_what_114),c.get(v_before_122.get(),S("raw"))?,v_generation_120.get(),v_error_134.get(),c.concat(&[S(""),v_mismatch_126.get(),S("; the previous block was written back but could not be read again")])])?);
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
let _=c.method(this,S("assertCurrent"),&[v_generation_120.get()])?;
store(&v_restored_128,U);
if c.truth(c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"sameBytes")?,U,&[c.get(v_check_127.get(),S("raw"))?,c.get(v_before_122.get(),S("raw"))?])?){{

let _=c.call(c.val(v_keep_118),U,&[v_check_127.get()])?;
let _={store(&v_restored_128,S("the previous block was written back and read back unchanged"))};
}}else{{

let _=c.method(this,S("dropCache"),&[c.val(v_report_115),v_generation_120.get()])?;
let _={store(&v_restored_128,c.concat(&[S("the previous block was written back but reads back different (bytes "),c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"differingOffsets")?,U,&[c.get(v_check_127.get(),S("raw"))?,c.get(v_before_122.get(),S("raw"))?])?,S("); read the device again")]))};
}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: the "),c.val(v_what_114),S(" read back after the write does not match what was written ("),v_found_125.get(),S("); "),v_restored_128.get(),S("")])])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_writeRecord @ 322
fn v_RoccatKoneXpHidClient_writeRecord_113(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_what_114=c.slot(U);
let v_report_115=c.slot(U);
let v_read_116=c.slot(U);
let v_build_117=c.slot(U);
let v_keep_118=c.slot(U);
c.assign(v_what_114,arg(args,0));
c.assign(v_report_115,arg(args,1));
c.assign(v_read_116,arg(args,2));
c.assign(v_build_117,arg(args,3));
c.assign(v_keep_118,arg(args,4));
{

return Ok(c.method(this,S("run"),&[c.func(v_callback_119,true,Some(this),&[v_read_116,v_report_115,v_keep_118,v_build_117,v_what_114])])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_unknownRecord @ 423
fn v_RoccatKoneXpHidClient_unknownRecord_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_what_136=Cell::new(U);
let v_record_137=Cell::new(U);
let v_generation_138=Cell::new(U);
let v_cause_139=Cell::new(U);
let v_context_140=Cell::new(U);
store(&v_what_136,arg(args,0));
store(&v_record_137,arg(args,1));
store(&v_generation_138,arg(args,2));
store(&v_cause_139,arg(args,3));
store(&v_context_140,arg(args,4));
{
let v_lead_141=Cell::new(U);
let _=c.method(this,S("dropCache"),&[c.get(v_record_137.get(),D(0.0))?,v_generation_138.get()])?;
store(&v_lead_141,{let left=v_context_140.get();if left.nil(){c.concat(&[S("the "),v_what_136.get(),S(" write for profile "),c.add(c.get(v_record_137.get(),D(2.0))?,D(1.0)),S(" may have been sent but was not confirmed")])}else{left}});
return Ok(c.new_(c.global("Error"),&[c.concat(&[S("Kone XP: "),v_lead_141.get(),S(" ("),c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"errorMessage")?,U,&[v_cause_139.get()])?,S("); the "),v_what_136.get(),S(" stored on the mouse is unknown, read the device again")])])?);
}
Ok(U)
}
// RoccatKoneXpHidClient_dropCache @ 429
fn v_RoccatKoneXpHidClient_dropCache_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_143=Cell::new(U);
let v_generation_144=Cell::new(U);
store(&v_report_143,arg(args,0));
store(&v_generation_144,arg(args,1));
{

if c.truth(B(!c.eq(v_generation_144.get(),c.get(this,S("generation"))?))){return Ok(U);}
if c.truth(B(c.eq(v_report_143.get(),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?))){let _={let obj=this;let key=S("cached");c.set(obj,key,Null)?};}else{let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,Null)?};}
}
Ok(U)
}
// RoccatKoneXpHidClient_dropOtherProfiles @ 438
fn v_RoccatKoneXpHidClient_dropOtherProfiles_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_146=Cell::new(U);
store(&v_profile_146,arg(args,0));
{

if c.truth({let left=B(!c.eq(c.get(this,S("cached"))?,Null));if c.truth(left){B(!c.eq(c.get(c.get(c.get(this,S("cached"))?,S("raw"))?,D(2.0))?,v_profile_146.get()))}else{left}}){let _={let obj=this;let key=S("cached");c.set(obj,key,Null)?};}
if c.truth({let left=B(!c.eq(c.get(this,S("cachedButtons"))?,Null));if c.truth(left){B(!c.eq(c.get(c.get(c.get(this,S("cachedButtons"))?,S("raw"))?,D(2.0))?,v_profile_146.get()))}else{left}}){let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,Null)?};}
}
Ok(U)
}
// callback @ 446
fn v_callback_150(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_151=Cell::new(U);
let v_generation_152=Cell::new(U);
store(&v_profile_151,arg(args,0));
store(&v_generation_152,arg(args,1));
Ok(c.method(this,S("readBlock"),&[v_profile_151.get(),v_generation_152.get()])?)
}
// callback @ 446
fn v_callback_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_verified_154=Cell::new(U);
store(&v_verified_154,arg(args,0));
{

let _={let obj=this;let key=S("cached");c.set(obj,key,v_verified_154.get())?};
}
Ok(U)
}
// RoccatKoneXpHidClient_writeSettings @ 445
fn v_RoccatKoneXpHidClient_writeSettings_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_build_148=Cell::new(U);
store(&v_build_148,arg(args,0));
{
let v_block_149=Cell::new(U);
store(&v_block_149,c.wait(c.method(this,S("writeRecord"),&[S("settings"),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("settings"))?,c.func(v_callback_150,false,Some(this),&[]),v_build_148.get(),c.func(v_callback_153,false,Some(this),&[])])?)?);
return Ok(c.get(v_block_149.get(),S("settings"))?);
}
Ok(U)
}
// callback @ 453
fn v_callback_157(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_plan_156=caps[0];
let v_before_158=Cell::new(U);
store(&v_before_158,arg(args,0));
{
let v_patch_159=Cell::new(U);
let v_next_160=Cell::new(U);
store(&v_patch_159,c.call(c.val(v_plan_156),U,&[c.get(v_before_158.get(),S("settings"))?])?);
store(&v_next_160,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpPatchSettings")?,U,&[c.get(v_before_158.get(),S("raw"))?,v_patch_159.get()])?);
return Ok({if c.truth(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpStagePatchIsNoop")?,U,&[c.get(v_before_158.get(),S("settings"))?,v_patch_159.get()])?){Null}else{v_next_160.get()}});
}
Ok(U)
}
// RoccatKoneXpHidClient_writeStages @ 452
fn v_RoccatKoneXpHidClient_writeStages_155(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_plan_156=c.slot(U);
c.assign(v_plan_156,arg(args,0));
{

return Ok(c.method(this,S("writeSettings"),&[c.func(v_callback_157,false,Some(this),&[v_plan_156])])?);
}
Ok(U)
}
// callback @ 466
fn v_callback_164(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_hz_162=caps[0];
let v_before_165=Cell::new(U);
store(&v_before_165,arg(args,0));
Ok(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpPatchPolling")?,U,&[c.get(v_before_165.get(),S("raw"))?,c.val(v_hz_162)])?)
}
// RoccatKoneXpHidClient_setPollingRate @ 464
fn v_RoccatKoneXpHidClient_setPollingRate_161(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hz_162=c.slot(U);
c.assign(v_hz_162,arg(args,0));
{
let v_settings_163=Cell::new(U);
let _=c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpPollingCode")?,U,&[c.val(v_hz_162)])?;
store(&v_settings_163,c.wait(c.method(this,S("writeSettings"),&[c.func(v_callback_164,false,Some(this),&[v_hz_162])])?)?);
return Ok({let left=c.get(v_settings_163.get(),S("pollingRateHz"))?;if left.nil(){c.val(v_hz_162)}else{left}});
}
Ok(U)
}
// callback @ 472
fn v_callback_171(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_dpi_168=caps[0];
let v_position_167=caps[1];
let v_current_172=Cell::new(U);
store(&v_current_172,arg(args,0));
{
let v_dpiX_173=Cell::new(U);
store(&v_dpiX_173,c.method(c.get(v_current_172.get(),S("dpiX"))?,S("slice"),&[])?);
let _={let obj=v_dpiX_173.get();let key=c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"enabledSlotAt")?,U,&[v_current_172.get(),c.val(v_position_167)])?;c.set(obj,key,c.val(v_dpi_168))?};
return Ok(c.obj(&[(S("stageMask"),c.get(v_current_172.get(),S("stageMask"))?),
(S("activeStage"),c.get(v_current_172.get(),S("activeStage"))?),
(S("dpiX"),v_dpiX_173.get())]));
}
Ok(U)
}
// RoccatKoneXpHidClient_setDpiStageValue @ 470
fn v_RoccatKoneXpHidClient_setDpiStageValue_166(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_position_167=c.slot(U);
let v_dpi_168=c.slot(U);
c.assign(v_position_167,arg(args,0));
c.assign(v_dpi_168,arg(args,1));
{
let v_settings_169=Cell::new(U);
let v_slot_170=Cell::new(U);
let _=c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpValidateDpi")?,U,&[c.val(v_dpi_168)])?;
store(&v_settings_169,c.wait(c.method(this,S("writeStages"),&[c.func(v_callback_171,false,Some(this),&[v_dpi_168,v_position_167])])?)?);
store(&v_slot_170,c.get(c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"enabledSlots")?,U,&[v_settings_169.get()])?,c.val(v_position_167))?);
return Ok({if c.truth(B(c.eq(v_slot_170.get(),U))){c.val(v_dpi_168)}else{c.get(c.get(v_settings_169.get(),S("dpiX"))?,v_slot_170.get())?}});
}
Ok(U)
}
// callback @ 482
fn v_callback_176(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_position_175=caps[0];
let v_current_177=Cell::new(U);
store(&v_current_177,arg(args,0));
Ok(c.obj(&[(S("stageMask"),c.get(v_current_177.get(),S("stageMask"))?),
(S("activeStage"),c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"enabledSlotAt")?,U,&[v_current_177.get(),c.val(v_position_175)])?),
(S("dpiX"),c.get(v_current_177.get(),S("dpiX"))?)]))
}
// RoccatKoneXpHidClient_setActiveDpiStage @ 481
fn v_RoccatKoneXpHidClient_setActiveDpiStage_174(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_position_175=c.slot(U);
c.assign(v_position_175,arg(args,0));
{

let _=c.wait(c.method(this,S("writeStages"),&[c.func(v_callback_176,false,Some(this),&[v_position_175])])?)?;
return Ok(c.val(v_position_175));
}
Ok(U)
}
// callback @ 510
fn v_callback_191(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_last_187=caps[0];
let v_slot_192=Cell::new(U);
store(&v_slot_192,arg(args,0));
Ok(B(c.cmp(v_slot_192.get(),c.val(v_last_187))>0.0))
}
// callback @ 510
fn v_callback_193(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v___194=Cell::new(U);
let v_slot_195=Cell::new(U);
store(&v___194,arg(args,0));
store(&v_slot_195,arg(args,1));
Ok(v_slot_195.get())
}
// callback @ 521
fn v_callback_199(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_mask_200=Cell::new(U);
let v_slot_201=Cell::new(U);
store(&v_mask_200,arg(args,0));
store(&v_slot_201,arg(args,1));
Ok(D((c.int(v_mask_200.get())|c.int(D((c.int(D(1.0))<<(c.int(v_slot_201.get())&31))as f64)))as f64))
}
// callback @ 497
fn v_callback_180(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_count_179=caps[0];
let v_current_181=Cell::new(U);
store(&v_current_181,arg(args,0));
{
let v_slots_182=Cell::new(U);
let v_dpiX_183=Cell::new(U);
let v_keep_184=Cell::new(U);
let v_stageMask_185=Cell::new(U);
let v_activeStage_186=Cell::new(U);
if c.truth(D((c.int(c.get(v_current_181.get(),S("stageMask"))?)&c.int(D((!c.int(D(c.num(D((c.int(D(1.0))<<(c.int(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)&31))as f64))-c.num(D(1.0)))))as f64)))as f64)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: stage mask 0x"),c.method(c.get(v_current_181.get(),S("stageMask"))?,S("toString"),&[D(16.0)])?,S(" has bits beyond the "),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?,S(" stages; not changing it")])])?);
}}
store(&v_slots_182,c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"enabledSlots")?,U,&[v_current_181.get()])?);
store(&v_dpiX_183,c.method(c.get(v_current_181.get(),S("dpiX"))?,S("slice"),&[])?);
store(&v_keep_184,U);
if c.truth(B(c.cmp(c.val(v_count_179),c.get(v_slots_182.get(),S("length"))?)<=0.0)){{

let _={store(&v_keep_184,c.method(v_slots_182.get(),S("slice"),&[D(0.0),c.val(v_count_179)])?)};
}}else{{
let v_last_187=c.slot(U);
let v_free_188=Cell::new(U);
let v_added_189=Cell::new(U);
let v_fill_190=Cell::new(U);
c.assign(v_last_187,{let left=c.method(v_slots_182.get(),S("at"),&[D(-c.num(D(1.0)))])?;if left.nil(){D(-c.num(D(1.0)))}else{left}});
store(&v_free_188,c.method(c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)]),c.func(v_callback_193,false,Some(this),&[])])?,S("filter"),&[c.func(v_callback_191,false,Some(this),&[v_last_187])])?);
if c.truth(B(c.cmp(c.get(v_free_188.get(),S("length"))?,D(c.num(c.val(v_count_179))-c.num(c.get(v_slots_182.get(),S("length"))?)))<0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: cannot enable "),c.val(v_count_179),S(" stages at the end of the list; the free slots come before an enabled one")])])?);
}}
store(&v_added_189,c.method(v_free_188.get(),S("slice"),&[D(0.0),D(c.num(c.val(v_count_179))-c.num(c.get(v_slots_182.get(),S("length"))?))])?);
store(&v_fill_190,{if c.truth(B(c.cmp(c.get(v_slots_182.get(),S("length"))?,D(0.0))>0.0)){c.get(c.get(v_current_181.get(),S("dpiX"))?,c.method(v_slots_182.get(),S("at"),&[D(-c.num(D(1.0)))])?)?}else{c.get(c.get(v_current_181.get(),S("dpiX"))?,c.get(v_current_181.get(),S("activeStage"))?)?}});
{'v_loop_196: for elem in c.items(v_added_189.get())?{c.step()?;let v_slot_197=Cell::new(U);store(&v_slot_197,elem);'v_loop_196_next: {if c.truth(B(c.eq(c.get(v_dpiX_183.get(),v_slot_197.get())?,D(0.0)))){let _={let obj=v_dpiX_183.get();let key=v_slot_197.get();c.set(obj,key,v_fill_190.get())?};}}}}
let _={store(&v_keep_184,c.list(&{let mut v_v_198=Vec::new();v_v_198.extend(c.items(v_slots_182.get())?);v_v_198.extend(c.items(v_added_189.get())?);v_v_198}))};
}}
store(&v_stageMask_185,c.method(v_keep_184.get(),S("reduce"),&[c.func(v_callback_199,false,Some(this),&[]),D(0.0)])?);
store(&v_activeStage_186,{if c.truth(c.method(v_keep_184.get(),S("includes"),&[c.get(v_current_181.get(),S("activeStage"))?])?){c.get(v_current_181.get(),S("activeStage"))?}else{c.method(v_keep_184.get(),S("at"),&[D(-c.num(D(1.0)))])?}});
return Ok(c.obj(&[(S("stageMask"),v_stageMask_185.get()),
(S("activeStage"),v_activeStage_186.get()),
(S("dpiX"),v_dpiX_183.get())]));
}
Ok(U)
}
// RoccatKoneXpHidClient_setDpiStageCount @ 493
fn v_RoccatKoneXpHidClient_setDpiStageCount_178(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_179=c.slot(U);
c.assign(v_count_179,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[c.val(v_count_179)])?));if !c.truth(left){B(c.cmp(c.val(v_count_179),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(c.val(v_count_179),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Kone XP: stage count "),c.val(v_count_179),S(" out of range 1.."),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?,S("")])])?);
}}
let _=c.wait(c.method(this,S("writeStages"),&[c.func(v_callback_180,false,Some(this),&[v_count_179])])?)?;
return Ok(c.val(v_count_179));
}
Ok(U)
}
// callback @ 536
fn v_callback_205(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_206=Cell::new(U);
let v_generation_207=Cell::new(U);
store(&v_profile_206,arg(args,0));
store(&v_generation_207,arg(args,1));
Ok(c.method(this,S("readButtonsBlock"),&[v_profile_206.get(),v_generation_207.get()])?)
}
// callback @ 536
fn v_callback_208(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_button_203=caps[0];
let v_action_204=caps[1];
let v_before_209=Cell::new(U);
store(&v_before_209,arg(args,0));
Ok(c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpPatchButtons")?,U,&[c.get(v_before_209.get(),S("raw"))?,c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpPlanButtonMapping")?,U,&[c.get(v_before_209.get(),S("buttons"))?,c.val(v_button_203),c.val(v_action_204)])?])?)
}
// callback @ 536
fn v_callback_210(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_verified_211=Cell::new(U);
store(&v_verified_211,arg(args,0));
{

let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,v_verified_211.get())?};
}
Ok(U)
}
// RoccatKoneXpHidClient_setButtonMapping @ 533
fn v_RoccatKoneXpHidClient_setButtonMapping_202(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_button_203=c.slot(U);
let v_action_204=c.slot(U);
c.assign(v_button_203,arg(args,0));
c.assign(v_action_204,arg(args,1));
{

let _=c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpValidateButtonMapping")?,U,&[c.val(v_button_203),c.val(v_action_204)])?;
let _=c.wait(c.method(this,S("writeRecord"),&[S("button map"),c.get(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_REPORT")?,S("buttons"))?,c.func(v_callback_205,false,Some(this),&[]),c.func(v_callback_208,false,Some(this),&[v_button_203,v_action_204]),c.func(v_callback_210,false,Some(this),&[])])?)?;
}
Ok(U)
}
// callback @ 597
fn v_callback_225(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_settings_214=caps[0];
let v_stage_226=Cell::new(U);
store(&v_stage_226,arg(args,0));
Ok(c.get(c.get(c.val(v_settings_214),S("dpiX"))?,v_stage_226.get())?)
}
// RoccatKoneXpHidClient_toStatus @ 546
fn v_RoccatKoneXpHidClient_toStatus_212(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_reading_213=Cell::new(U);
store(&v_reading_213,arg(args,0));
{
let v_settings_214=c.slot(U);
let v_enabled_215=Cell::new(U);
let v_dpi_216=Cell::new(U);
let v_pollingRateHz_217=Cell::new(U);
let v_verified_218=Cell::new(U);
let v_activeIndex_219=Cell::new(U);
let v_profile_220=Cell::new(U);
let v_statusNote_221=Cell::new(U);
let v_buttonMappings_222=Cell::new(U);
let v_buttonOptions_223=Cell::new(U);
c.assign(v_settings_214,c.get(v_reading_213.get(),S("settings"))?);
store(&v_enabled_215,{if c.truth(c.val(v_settings_214)){c.call(c.load("m_drivers_roccat_kone_xp_hid",super::m_drivers_roccat_kone_xp_hid::init,"enabledSlots")?,U,&[c.val(v_settings_214)])?}else{c.list(&[])}});
store(&v_dpi_216,{if c.truth(c.val(v_settings_214)){c.get(c.get(c.val(v_settings_214),S("dpiX"))?,c.get(c.val(v_settings_214),S("activeStage"))?)?}else{D(0.0)}});
store(&v_pollingRateHz_217,{let left='v_opt_224: {c.get({let optional=c.val(v_settings_214);if optional.nil(){break 'v_opt_224 U;}optional},S("pollingRateHz"))?};if left.nil(){D(0.0)}else{left}});
store(&v_verified_218,{let left={let left=B(!c.eq(c.val(v_settings_214),Null));if c.truth(left){B(c.cmp(v_dpi_216.get(),D(0.0))>0.0)}else{left}};if c.truth(left){B(c.cmp(v_pollingRateHz_217.get(),D(0.0))>0.0)}else{left}});
store(&v_activeIndex_219,{if c.truth(c.val(v_settings_214)){c.method(v_enabled_215.get(),S("indexOf"),&[c.get(c.val(v_settings_214),S("activeStage"))?])?}else{D(-c.num(D(1.0)))}});
store(&v_profile_220,{if c.truth(B(c.eq(c.get(v_reading_213.get(),S("profile"))?,Null))){Null}else{c.add(c.get(v_reading_213.get(),S("profile"))?,D(1.0))}});
store(&v_statusNote_221,{if c.truth(c.val(v_settings_214)){S("DPI stages, the active stage, the polling rate and the button map are read from and written to the active onboard profile.")}else{c.concat(&[S("The profile settings could not be read ("),{let left=c.get(v_reading_213.get(),S("error"))?;if left.nil(){S("no reply")}else{left}},S("), so DPI and polling rate are not shown.")])}});
store(&v_buttonMappings_222,{if c.truth(c.get(v_reading_213.get(),S("buttons"))?){c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpButtonMappings")?,U,&[c.get(v_reading_213.get(),S("buttons"))?])?}else{U}});
store(&v_buttonOptions_223,{if c.truth(c.get(v_reading_213.get(),S("buttons"))?){c.call(c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"roccatKoneXpButtonOptions")?,U,&[])?}else{U}});
return Ok(c.obj(&[(S("brand"),S("ROCCAT")),
(S("name"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_NAME")?),
(S("ui"),c.obj(&[(S("family"),S("roccat-kone-xp")),
(S("settingsReady"),v_verified_218.get()),
(S("valuesVerified"),v_verified_218.get()),
(S("hideProcessingCard"),B(true)),
(S("hideSleepCard"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideSingleDpi"),B(true)),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STAGE_COUNT")?),
(S("countEditable"),v_verified_218.get()),
(S("minDpi"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MIN")?),
(S("maxDpi"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_MAX")?),
(S("stepDpi"),c.load("m_roccat_kone_xp",super::m_roccat_kone_xp::init,"ROCCAT_KONE_XP_DPI_STEP")?)])),
(S("pollingNote"),S("Stored in the active onboard profile.")),
(S("statusNote"),v_statusNote_221.get())])),
(S("batteryPercent"),Null),
(S("batteryState"),S("Unknown")),
(S("dpi"),v_dpi_216.get()),
(S("supportsSeparateDpiAxes"),B(false)),
(S("pollingRateHz"),v_pollingRateHz_217.get()),
(S("supportedPollingRates"),c.method(this,S("getSupportedPollingRates"),&[])?),
(S("activeProfile"),v_profile_220.get()),
(S("debounceMs"),Null),
(S("sleepTimeout"),Null),
(S("angleSnapping"),Null),
(S("liftOffDistance"),Null),
(S("supportedLiftOffDistances"),c.list(&[])),
(S("connectionType"),S("Wired")),
(S("connectionDetail"),{if c.truth(B(c.eq(v_profile_220.get(),Null))){S("Wired USB")}else{c.concat(&[S("Wired USB · onboard profile "),v_profile_220.get(),S(" of 5")])}}),
(S("motionSync"),Null),
(S("rippleControl"),Null),
(S("dpiStages"),{if c.truth({let left=v_verified_218.get();if c.truth(left){B(c.cmp(c.get(v_enabled_215.get(),S("length"))?,D(0.0))>0.0)}else{left}}){c.method(v_enabled_215.get(),S("map"),&[c.func(v_callback_225,false,Some(this),&[v_settings_214])])?}else{U}}),
(S("activeDpiStage"),{if c.truth({let left=v_verified_218.get();if c.truth(left){B(c.cmp(v_activeIndex_219.get(),D(0.0))>=0.0)}else{left}}){v_activeIndex_219.get()}else{U}}),
(S("buttonMappings"),v_buttonMappings_222.get()),
(S("buttonOptions"),v_buttonOptions_223.get()),
(S("fixedButtons"),{if c.truth(v_buttonMappings_222.get()){c.list(&[S("Left")])}else{U}}),
(S("firmware"),{if c.truth(c.get(v_reading_213.get(),S("firmware"))?){c.list(&[c.get(v_reading_213.get(),S("firmware"))?])}else{c.list(&[])}})]));
}
Ok(U)
}
// RoccatKoneXpHidClient_fields @ 0
fn v_RoccatKoneXpHidClient_fields_227(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
let _={let obj=this;let key=S("generation");c.set(obj,key,D(0.0))?};
let _={let obj=this;let key=S("opening");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("closing");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("cached");c.set(obj,key,Null)?};
let _={let obj=this;let key=S("cachedButtons");c.set(obj,key,Null)?};
}
Ok(U)
}
