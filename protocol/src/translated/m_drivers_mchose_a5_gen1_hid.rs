// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/mchose/a5-gen1-hid.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_mchose_a5_gen1_hid","flatten",c.func(v_flatten_1,false,None,&[]));
c.define("m_drivers_mchose_a5_gen1_hid","featureReportIds",c.func(v_featureReportIds_6,false,None,&[]));
c.define("m_drivers_mchose_a5_gen1_hid","POLLING_CODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(8.0)]),c.list(&[D(250.0),D(4.0)]),c.list(&[D(500.0),D(2.0)]),c.list(&[D(1000.0),D(1.0)])])])?);
c.define("m_drivers_mchose_a5_gen1_hid","POLLING_VALUES",c.new_(c.global("Map"),&[c.method(c.list(&{let mut v_v_18=Vec::new();v_v_18.extend(c.items(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"POLLING_CODES")?)?);v_v_18}),S("map"),&[c.func(v_callback_14,false,Some(this),&[])])?])?);
c.define("m_drivers_mchose_a5_gen1_hid","delay",c.func(v_callback_19,false,Some(this),&[]));
c.define("m_drivers_mchose_a5_gen1_hid","MchoseA5ProMaxHidClient",{let class=c.class("MchoseA5ProMaxHidClient",U,c.func(v_MchoseA5ProMaxHidClient_fields_153,false,None,&[]),c.func(v_MchoseA5ProMaxHidClient_constructor_23,false,None,&[]),&[(true,false,"isSupported",c.func(v_MchoseA5ProMaxHidClient_isSupported_25,false,None,&[])),
(false,false,"open",c.func(v_MchoseA5ProMaxHidClient_open_29,true,None,&[])),
(false,false,"close",c.func(v_MchoseA5ProMaxHidClient_close_30,true,None,&[])),
(false,false,"startNotifications",c.func(v_MchoseA5ProMaxHidClient_startNotifications_31,true,None,&[])),
(false,false,"displayName",c.func(v_MchoseA5ProMaxHidClient_displayName_32,false,None,&[])),
(false,false,"isWireless",c.func(v_MchoseA5ProMaxHidClient_isWireless_34,false,None,&[])),
(false,false,"getDpiOptions",c.func(v_MchoseA5ProMaxHidClient_getDpiOptions_35,false,None,&[])),
(false,false,"getSleepOptions",c.func(v_MchoseA5ProMaxHidClient_getSleepOptions_36,false,None,&[])),
(false,false,"getDebounceMaxMs",c.func(v_MchoseA5ProMaxHidClient_getDebounceMaxMs_37,false,None,&[])),
(false,false,"isWired",c.func(v_MchoseA5ProMaxHidClient_isWired_38,false,None,&[])),
(false,false,"rates",c.func(v_MchoseA5ProMaxHidClient_rates_40,false,None,&[])),
(false,false,"request",c.func(v_MchoseA5ProMaxHidClient_request_41,false,None,&[])),
(false,false,"optional",c.func(v_MchoseA5ProMaxHidClient_optional_59,true,None,&[])),
(false,false,"readDpi",c.func(v_MchoseA5ProMaxHidClient_readDpi_61,true,None,&[])),
(false,false,"readStatus",c.func(v_MchoseA5ProMaxHidClient_readStatus_65,true,None,&[])),
(false,false,"setPollingRate",c.func(v_MchoseA5ProMaxHidClient_setPollingRate_101,true,None,&[])),
(false,false,"setProfile",c.func(v_MchoseA5ProMaxHidClient_setProfile_105,true,None,&[])),
(false,false,"setDpiStageValue",c.func(v_MchoseA5ProMaxHidClient_setDpiStageValue_107,true,None,&[])),
(false,false,"setActiveDpiStage",c.func(v_MchoseA5ProMaxHidClient_setActiveDpiStage_114,true,None,&[])),
(false,false,"setDpiStageCount",c.func(v_MchoseA5ProMaxHidClient_setDpiStageCount_118,true,None,&[])),
(false,false,"writeDpi",c.func(v_MchoseA5ProMaxHidClient_writeDpi_125,true,None,&[])),
(false,false,"setDpi",c.func(v_MchoseA5ProMaxHidClient_setDpi_135,true,None,&[])),
(false,false,"setSleepTimeout",c.func(v_MchoseA5ProMaxHidClient_setSleepTimeout_139,true,None,&[])),
(false,false,"setDebounceTime",c.func(v_MchoseA5ProMaxHidClient_setDebounceTime_142,true,None,&[])),
(false,false,"setLiftOffDistance",c.func(v_MchoseA5ProMaxHidClient_setLiftOffDistance_145,true,None,&[])),
(false,false,"setMotionSync",c.func(v_MchoseA5ProMaxHidClient_setMotionSync_147,true,None,&[])),
(false,false,"setAngleSnapping",c.func(v_MchoseA5ProMaxHidClient_setAngleSnapping_149,true,None,&[])),
(false,false,"setRippleControl",c.func(v_MchoseA5ProMaxHidClient_setRippleControl_151,true,None,&[]))]);class});
Ok(U)
}
// callback @ 6
fn v_callback_3(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_4=Cell::new(U);
store(&v_collection_4,arg(args,0));
Ok(c.list(&{let mut v_v_5=Vec::new();v_v_5.push(v_collection_4.get());v_v_5.extend(c.items(c.call(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"flatten")?,U,&[c.get(v_collection_4.get(),S("children"))?])?)?);v_v_5}))
}
// flatten @ 5
fn v_flatten_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collections_2=Cell::new(U);
store(&v_collections_2,arg(args,0));
{

return Ok(c.method(v_collections_2.get(),S("flatMap"),&[c.func(v_callback_3,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 11
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_11=Cell::new(U);
store(&v_report_11,arg(args,0));
Ok(c.get(v_report_11.get(),S("reportId"))?)
}
// callback @ 11
fn v_callback_8(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_9=Cell::new(U);
store(&v_collection_9,arg(args,0));
Ok(c.method(c.get(v_collection_9.get(),S("featureReports"))?,S("map"),&[c.func(v_callback_10,false,Some(this),&[])])?)
}
// callback @ 10
fn v_callback_12(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_13=Cell::new(U);
store(&v_collection_13,arg(args,0));
Ok(B(c.cmp(c.get(v_collection_13.get(),S("usagePage"))?,D(65280.0))>=0.0))
}
// featureReportIds @ 8
fn v_featureReportIds_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_7=Cell::new(U);
store(&v_device_7,arg(args,0));
{

return Ok(c.method(c.method(c.call(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"flatten")?,U,&[c.get(v_device_7.get(),S("collections"))?])?,S("filter"),&[c.func(v_callback_12,false,Some(this),&[])])?,S("flatMap"),&[c.func(v_callback_8,false,Some(this),&[])])?);
}
Ok(U)
}
// callback @ 3
fn v_callback_14(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_rate_15=Cell::new(U);
let v_code_16=Cell::new(U);
let v_v_17=arg(args,0);store(&v_rate_15,c.get(v_v_17,D(0.0))?);store(&v_code_16,c.get(v_v_17,D(1.0))?);
Ok(c.list(&[v_code_16.get(),v_rate_15.get()]))
}
// callback @ 4
fn v_callback_21(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_ms_20=caps[0];
let v_resolve_22=Cell::new(U);
store(&v_resolve_22,arg(args,0));
{

let _=c.call(c.global("setTimeout"),U,&[v_resolve_22.get(),c.val(v_ms_20)])?;
}
Ok(U)
}
// callback @ 4
fn v_callback_19(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_ms_20=c.slot(U);
c.assign(v_ms_20,arg(args,0));
Ok(c.new_(c.global("Promise"),&[c.func(v_callback_21,false,Some(this),&[v_ms_20])])?)
}
// MchoseA5ProMaxHidClient_constructor @ 17
fn v_MchoseA5ProMaxHidClient_constructor_23(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_24=Cell::new(U);
store(&v_device_24,arg(args,0));
{

let _={let obj=this;let key=S("device");c.set(obj,key,v_device_24.get())?};
let _={let obj=this;let key=S("reportId");c.set(obj,key,{let left=c.get(c.call(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"featureReportIds")?,U,&[v_device_24.get()])?,D(0.0))?;if left.nil(){D(0.0)}else{left}})?};
}
Ok(U)
}
// callback @ 24
fn v_callback_27(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_collection_28=Cell::new(U);
store(&v_collection_28,arg(args,0));
Ok({let left=B(c.eq(c.get(v_collection_28.get(),S("usagePage"))?,c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_USAGE_PAGE")?));if c.truth(left){B(c.cmp(c.get(c.get(v_collection_28.get(),S("featureReports"))?,S("length"))?,D(0.0))>0.0)}else{left}})
}
// MchoseA5ProMaxHidClient_isSupported @ 21
fn v_MchoseA5ProMaxHidClient_isSupported_25(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_device_26=Cell::new(U);
store(&v_device_26,arg(args,0));
{

return Ok({let left={let left=B(c.eq(c.get(v_device_26.get(),S("vendorId"))?,c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_VENDOR_ID")?));if c.truth(left){c.method(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_PRODUCTS")?,S("has"),&[c.get(v_device_26.get(),S("productId"))?])?}else{left}};if c.truth(left){c.method(c.call(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"flatten")?,U,&[c.get(v_device_26.get(),S("collections"))?])?,S("some"),&[c.func(v_callback_27,false,Some(this),&[])])?}else{left}});
}
Ok(U)
}
// MchoseA5ProMaxHidClient_open @ 26
fn v_MchoseA5ProMaxHidClient_open_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(B(!c.truth(c.get(c.get(this,S("device"))?,S("opened"))?))){let _=c.wait(c.method(c.get(this,S("device"))?,S("open"),&[])?)?;}
}
Ok(U)
}
// MchoseA5ProMaxHidClient_close @ 30
fn v_MchoseA5ProMaxHidClient_close_30(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

if c.truth(c.get(c.get(this,S("device"))?,S("opened"))?){let _=c.wait(c.method(c.get(this,S("device"))?,S("close"),&[])?)?;}
}
Ok(U)
}
// MchoseA5ProMaxHidClient_startNotifications @ 34
fn v_MchoseA5ProMaxHidClient_startNotifications_31(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(false));
}
Ok(U)
}
// MchoseA5ProMaxHidClient_displayName @ 35
fn v_MchoseA5ProMaxHidClient_displayName_32(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({let left='v_opt_33: {c.get({let optional=c.method(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_33 U;}optional},S("name"))?};if left.nil(){S("MCHOSE A5")}else{left}});
}
Ok(U)
}
// MchoseA5ProMaxHidClient_isWireless @ 36
fn v_MchoseA5ProMaxHidClient_isWireless_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(!c.truth(c.method(this,S("isWired"),&[])?)));
}
Ok(U)
}
// MchoseA5ProMaxHidClient_getDpiOptions @ 37
fn v_MchoseA5ProMaxHidClient_getDpiOptions_35(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[]));
}
Ok(U)
}
// MchoseA5ProMaxHidClient_getSleepOptions @ 38
fn v_MchoseA5ProMaxHidClient_getSleepOptions_36(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(c.list(&[D(0.0),D(60.0),D(120.0),D(300.0),D(600.0),D(900.0),D(1800.0)]));
}
Ok(U)
}
// MchoseA5ProMaxHidClient_getDebounceMaxMs @ 39
fn v_MchoseA5ProMaxHidClient_getDebounceMaxMs_37(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(D(15.0));
}
Ok(U)
}
// MchoseA5ProMaxHidClient_isWired @ 40
fn v_MchoseA5ProMaxHidClient_isWired_38(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok(B(c.eq('v_opt_39: {c.get({let optional=c.method(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?;if optional.nil(){break 'v_opt_39 U;}optional},S("connection"))?},S("Wired"))));
}
Ok(U)
}
// MchoseA5ProMaxHidClient_rates @ 43
fn v_MchoseA5ProMaxHidClient_rates_40(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

return Ok({if c.truth(c.method(this,S("isWired"),&[])?){c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_WIRED_RATES")?}else{c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_RECEIVER_RATES")?}});
}
Ok(U)
}
// callback @ 47
fn v_callback_51(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_length_42=caps[0];
let v_page_43=caps[1];
let v_command_44=caps[2];
let v_data_45=caps[3];
let v_route_46=caps[4];


{
let v_payload_52=Cell::new(U);
let _=c.wait(c.method(this,S("open"),&[])?)?;
store(&v_payload_52,c.call(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"mchoseA5Gen1EncodeRequest")?,U,&[c.obj(&[(S("length"),c.val(v_length_42)),
(S("page"),c.val(v_page_43)),
(S("command"),c.val(v_command_44)),
(S("data"),c.val(v_data_45)),
(S("route"),c.val(v_route_46))])])?);
let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(this,S("reportId"))?,v_payload_52.get()])?)?;
let _=c.wait(c.call(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"delay")?,U,&[D(34.0)])?)?;
{let v_attempt_54=Cell::new(U);store(&v_attempt_54,D(0.0));'v_loop_53: while c.truth(B(c.cmp(v_attempt_54.get(),D(8.0))<0.0)){c.step()?;'v_loop_53_next: {{
let v_view_55=Cell::new(U);
let v_raw_56=Cell::new(U);
let v_reply_57=Cell::new(U);
store(&v_view_55,c.wait(c.method(c.get(this,S("device"))?,S("receiveFeatureReport"),&[c.get(this,S("reportId"))?])?)?);
store(&v_raw_56,c.new_(c.global("Uint8Array"),&[c.get(v_view_55.get(),S("buffer"))?,c.get(v_view_55.get(),S("byteOffset"))?,c.get(v_view_55.get(),S("byteLength"))?])?);
store(&v_reply_57,c.call(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"mchoseA5Gen1DecodeReply")?,U,&[v_raw_56.get(),c.get(this,S("reportId"))?])?);
if c.truth(c.call(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"mchoseA5Gen1ReplyMatches")?,U,&[v_reply_57.get(),c.val(v_page_43),c.val(v_command_44)])?){return Ok(v_reply_57.get());}
if c.truth(B(c.eq(v_attempt_54.get(),D(3.0)))){let _=c.wait(c.method(c.get(this,S("device"))?,S("sendFeatureReport"),&[c.get(this,S("reportId"))?,v_payload_52.get()])?)?;}
let _=c.wait(c.call(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"delay")?,U,&[D(30.0)])?)?;
}}let _={let old=v_attempt_54.get();let new=c.add(old,D(1.0));store(&v_attempt_54,new);new};}}
return Err(c.new_(c.global("Error"),&[c.concat(&[S("The MCHOSE A5 did not acknowledge page 0x"),c.method(c.val(v_page_43),S("toString"),&[D(16.0)])?,S(" command 0x"),c.method(c.val(v_command_44),S("toString"),&[D(16.0)])?,S(".")])])?);
}
Ok(U)
}
// callback @ 65
fn v_callback_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(U)
}
// MchoseA5ProMaxHidClient_request @ 46
fn v_MchoseA5ProMaxHidClient_request_41(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_length_42=c.slot(U);
let v_page_43=c.slot(U);
let v_command_44=c.slot(U);
let v_data_45=c.slot(U);
let v_route_46=c.slot(U);
c.assign(v_length_42,arg(args,0));
c.assign(v_page_43,arg(args,1));
c.assign(v_command_44,arg(args,2));
let v_v_47=arg(args,3);c.assign(v_data_45,if v_v_47.undef(){c.list(&[])}else{v_v_47});
let v_v_48=arg(args,4);c.assign(v_route_46,if v_v_48.undef(){D(2.0)}else{v_v_48});
{
let v_run_49=Cell::new(U);
let v_next_50=Cell::new(U);
store(&v_run_49,c.func(v_callback_51,true,Some(this),&[v_length_42,v_page_43,v_command_44,v_data_45,v_route_46]));
store(&v_next_50,c.method(c.get(this,S("queue"))?,S("then"),&[v_run_49.get(),v_run_49.get()])?);
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(v_next_50.get(),S("catch"),&[c.func(v_callback_58,false,Some(this),&[])])?)?};
return Ok(v_next_50.get());
}
Ok(U)
}
// MchoseA5ProMaxHidClient_optional @ 68
fn v_MchoseA5ProMaxHidClient_optional_59(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_read_60=Cell::new(U);
store(&v_read_60,arg(args,0));
{

{let result=match (||->Result<Flow,V>{{

return Ok(Flow::Return(c.wait(c.call(v_read_60.get(),U,&[])?)?));
}Ok(Flow::Next)})(){Err(caught)=>(||->Result<Flow,V>{{

return Ok(Flow::Return(Null));
}Ok(Flow::Next)})(),other=>other};match result? {Flow::Next=>{},Flow::Return(v)=>{return Ok(v);},Flow::Break=>{unreachable!();},Flow::Continue=>{unreachable!();}}}
}
Ok(U)
}
// MchoseA5ProMaxHidClient_readDpi @ 76
fn v_MchoseA5ProMaxHidClient_readDpi_61(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_62=Cell::new(U);
store(&v_profile_62,arg(args,0));
{
let v_table_63=Cell::new(U);
let v_activeReply_64=Cell::new(U);
store(&v_table_63,c.call(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"mchoseA5Gen1DecodeDpi")?,U,&[c.wait(c.method(this,S("request"),&[D(10.0),D(1.0),D(129.0),c.list(&[v_profile_62.get(),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STAGES")?])])?)?])?);
store(&v_activeReply_64,c.wait(c.method(this,S("request"),&[D(2.0),D(1.0),D(130.0),c.list(&[v_profile_62.get()])])?)?);
return Ok(c.obj(&[(S("active"),c.method(c.global("Math"),S("max"),&[D(1.0),c.method(c.global("Math"),S("min"),&[c.get(v_table_63.get(),S("count"))?,{let left=c.get(v_activeReply_64.get(),D(7.0))?;if !c.truth(left){D(1.0)}else{left}}])?])?),
(S("stages"),c.get(v_table_63.get(),S("stages"))?)]));
}
Ok(U)
}
// callback @ 82
fn v_callback_81(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.call(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"mchoseA5Gen1DecodeFirmware")?,U,&[c.wait(c.method(this,S("request"),&[D(16.0),D(0.0),D(129.0)])?)?])?)
}
// callback @ 83
fn v_callback_82(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[D(2.0),D(0.0),D(131.0)])?)
}
// callback @ 84
fn v_callback_83(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[D(1.0),D(0.0),D(133.0)])?)
}
// callback @ 86
fn v_callback_85(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[D(1.0),D(1.0),D(128.0)])?)
}
// callback @ 87
fn v_callback_86(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_69=caps[0];


Ok(c.method(this,S("readDpi"),&[c.val(v_profile_69)])?)
}
// callback @ 88
fn v_callback_87(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[D(2.0),D(0.0),D(135.0)])?)
}
// callback @ 89
fn v_callback_88(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_profile_69=caps[0];


Ok(c.method(this,S("request"),&[D(2.0),D(0.0),D(136.0),c.list(&[c.val(v_profile_69)])])?)
}
// callback @ 90
fn v_callback_89(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[D(1.0),D(1.0),D(136.0)])?)
}
// callback @ 91
fn v_callback_90(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[D(1.0),D(1.0),D(137.0)])?)
}
// callback @ 92
fn v_callback_91(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[D(1.0),D(1.0),D(132.0)])?)
}
// callback @ 93
fn v_callback_92(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



Ok(c.method(this,S("request"),&[D(1.0),D(1.0),D(138.0)])?)
}
// MchoseA5ProMaxHidClient_readStatus @ 81
fn v_MchoseA5ProMaxHidClient_readStatus_65(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{
let v_firmware_66=Cell::new(U);
let v_batteryReply_67=Cell::new(U);
let v_profileReply_68=Cell::new(U);
let v_profile_69=c.slot(U);
let v_pollingReply_70=Cell::new(U);
let v_dpi_71=Cell::new(U);
let v_sleepReply_72=Cell::new(U);
let v_debounceReply_73=Cell::new(U);
let v_lodReply_74=Cell::new(U);
let v_motionReply_75=Cell::new(U);
let v_angleReply_76=Cell::new(U);
let v_rippleReply_77=Cell::new(U);
let v_activeIndex_78=Cell::new(U);
let v_rates_79=Cell::new(U);
let v_product_80=Cell::new(U);
store(&v_firmware_66,c.wait(c.method(this,S("optional"),&[c.func(v_callback_81,true,Some(this),&[])])?)?);
store(&v_batteryReply_67,c.wait(c.method(this,S("optional"),&[c.func(v_callback_82,false,Some(this),&[])])?)?);
store(&v_profileReply_68,c.wait(c.method(this,S("optional"),&[c.func(v_callback_83,false,Some(this),&[])])?)?);
c.assign(v_profile_69,{let left='v_opt_84: {c.get({let optional=v_profileReply_68.get();if optional.nil(){break 'v_opt_84 U;}optional},D(6.0))?};if !c.truth(left){D(1.0)}else{left}});
store(&v_pollingReply_70,c.wait(c.method(this,S("optional"),&[c.func(v_callback_85,false,Some(this),&[])])?)?);
store(&v_dpi_71,c.wait(c.method(this,S("optional"),&[c.func(v_callback_86,false,Some(this),&[v_profile_69])])?)?);
store(&v_sleepReply_72,c.wait(c.method(this,S("optional"),&[c.func(v_callback_87,false,Some(this),&[])])?)?);
store(&v_debounceReply_73,c.wait(c.method(this,S("optional"),&[c.func(v_callback_88,false,Some(this),&[v_profile_69])])?)?);
store(&v_lodReply_74,c.wait(c.method(this,S("optional"),&[c.func(v_callback_89,false,Some(this),&[])])?)?);
store(&v_motionReply_75,c.wait(c.method(this,S("optional"),&[c.func(v_callback_90,false,Some(this),&[])])?)?);
store(&v_angleReply_76,c.wait(c.method(this,S("optional"),&[c.func(v_callback_91,false,Some(this),&[])])?)?);
store(&v_rippleReply_77,c.wait(c.method(this,S("optional"),&[c.func(v_callback_92,false,Some(this),&[])])?)?);
store(&v_activeIndex_78,c.method(c.global("Math"),S("max"),&[D(0.0),D(c.num({let left='v_opt_93: {c.get({let optional=v_dpi_71.get();if optional.nil(){break 'v_opt_93 U;}optional},S("active"))?};if left.nil(){D(1.0)}else{left}})-c.num(D(1.0)))])?);
store(&v_rates_79,c.method(this,S("rates"),&[])?);
store(&v_product_80,c.method(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_PRODUCTS")?,S("get"),&[c.get(c.get(this,S("device"))?,S("productId"))?])?);
return Ok(c.obj(&[(S("brand"),S("MCHOSE")),
(S("name"),{let left='v_opt_94: {c.get({let optional=v_product_80.get();if optional.nil(){break 'v_opt_94 U;}optional},S("name"))?};if left.nil(){c.method(this,S("displayName"),&[])?}else{left}}),
(S("batteryPercent"),{if c.truth(v_batteryReply_67.get()){c.method(c.global("Math"),S("min"),&[D(100.0),{let left=c.get(v_batteryReply_67.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}}])?}else{Null}}),
(S("batteryState"),{if c.truth('v_opt_95: {c.get({let optional=v_batteryReply_67.get();if optional.nil(){break 'v_opt_95 U;}optional},D(6.0))?}){S("Charging")}else{{if c.truth(v_batteryReply_67.get()){S("Discharging")}else{S("Unknown")}}}}),
(S("dpi"),{let left='v_opt_96: {c.get(c.get({let optional=v_dpi_71.get();if optional.nil(){break 'v_opt_96 U;}optional},S("stages"))?,v_activeIndex_78.get())?};if left.nil(){D(0.0)}else{left}}),
(S("dpiStages"),'v_opt_97: {c.get({let optional=v_dpi_71.get();if optional.nil(){break 'v_opt_97 U;}optional},S("stages"))?}),
(S("activeDpiStage"),{if c.truth(v_dpi_71.get()){v_activeIndex_78.get()}else{U}}),
(S("pollingRateHz"),{if c.truth(v_pollingReply_70.get()){{let left=c.method(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"POLLING_VALUES")?,S("get"),&[{let left=c.get(v_pollingReply_70.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}}])?;if left.nil(){D(0.0)}else{left}}}else{D(0.0)}}),
(S("supportedPollingRates"),c.list(&{let mut v_v_98=Vec::new();v_v_98.extend(c.items(v_rates_79.get())?);v_v_98})),
(S("activeProfile"),{if c.truth(v_profileReply_68.get()){c.val(v_profile_69)}else{Null}}),
(S("profileCount"),{if c.truth(v_profileReply_68.get()){c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_PROFILE_COUNT")?}else{U}}),
(S("debounceMs"),{let left='v_opt_99: {c.get({let optional=v_debounceReply_73.get();if optional.nil(){break 'v_opt_99 U;}optional},D(7.0))?};if left.nil(){Null}else{left}}),
(S("sleepTimeout"),{if c.truth(v_sleepReply_72.get()){D((c.int(D((c.int({let left=c.get(v_sleepReply_72.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_sleepReply_72.get(),D(7.0))?;if left.nil(){D(0.0)}else{left}}))as f64)}else{Null}}),
(S("liftOffDistance"),{if c.truth(v_lodReply_74.get()){{if c.truth(B(c.eq({let left=c.get(v_lodReply_74.get(),D(6.0))?;if left.nil(){D(1.0)}else{left}},D(2.0)))){S("High")}else{S("Low")}}}else{Null}}),
(S("supportedLiftOffDistances"),c.list(&[S("Low"),S("High")])),
(S("motionSync"),{if c.truth(v_motionReply_75.get()){B(c.cmp({let left=c.get(v_motionReply_75.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))>0.0)}else{Null}}),
(S("angleSnapping"),{if c.truth(v_angleReply_76.get()){B(c.cmp({let left=c.get(v_angleReply_76.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))>0.0)}else{Null}}),
(S("rippleControl"),{if c.truth(v_rippleReply_77.get()){B(c.cmp({let left=c.get(v_rippleReply_77.get(),D(6.0))?;if left.nil(){D(0.0)}else{left}},D(0.0))>0.0)}else{Null}}),
(S("connectionType"),'v_opt_100: {c.get({let optional=v_product_80.get();if optional.nil(){break 'v_opt_100 U;}optional},S("connection"))?}),
(S("connectionDetail"),{if c.truth(c.method(this,S("isWired"),&[])?){S("Wired USB")}else{S("2.4 GHz receiver")}}),
(S("firmware"),{if c.truth(v_firmware_66.get()){c.list(&[c.concat(&[S("Mouse "),v_firmware_66.get(),S("")])])}else{c.list(&[])}}),
(S("ui"),c.obj(&[(S("family"),S("mchose-a5-gen1")),
(S("settingsReady"),c.call(c.global("Boolean"),U,&[{let left=v_dpi_71.get();if c.truth(left){v_pollingReply_70.get()}else{left}}])?),
(S("valuesVerified"),c.call(c.global("Boolean"),U,&[{let left=v_dpi_71.get();if c.truth(left){v_pollingReply_70.get()}else{left}}])?),
(S("defaultDisplayName"),S("MCHOSE A5 Pro Max")),
(S("forceShowBattery"),B(true)),
(S("hideSignalCard"),B(true)),
(S("hideUnsupportedPollingRates"),B(true)),
(S("showAdvancedSection"),B(true)),
(S("pollingNote"),{if c.truth(c.method(this,S("isWired"),&[])?){S("The first-generation wired firmware supports 125, 500 and 1000 Hz.")}else{S("Applies to the connected 2.4 GHz receiver.")}}),
(S("dpiStageEditor"),c.obj(&[(S("maxStages"),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STAGES")?),
(S("countEditable"),B(true)),
(S("minDpi"),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_MIN")?),
(S("maxDpi"),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_MAX")?),
(S("stepDpi"),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STEP")?)]))]))]));
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setPollingRate @ 141
fn v_MchoseA5ProMaxHidClient_setPollingRate_101(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_hertz_102=Cell::new(U);
store(&v_hertz_102,arg(args,0));
{
let v_code_103=Cell::new(U);
let v_confirmed_104=Cell::new(U);
if c.truth(B(!c.truth(c.method(c.method(this,S("rates"),&[])?,S("includes"),&[v_hertz_102.get()])?))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("This connection does not support "),v_hertz_102.get(),S(" Hz.")])])?);}
store(&v_code_103,c.method(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"POLLING_CODES")?,S("get"),&[v_hertz_102.get()])?);
if c.truth(B(!c.truth(v_code_103.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("Unsupported polling rate "),v_hertz_102.get(),S(".")])])?);}
let _=c.wait(c.method(this,S("request"),&[D(1.0),D(1.0),D(0.0),c.list(&[v_code_103.get()])])?)?;
store(&v_confirmed_104,c.method(c.load("m_drivers_mchose_a5_gen1_hid",super::m_drivers_mchose_a5_gen1_hid::init,"POLLING_VALUES")?,S("get"),&[{let left=c.get(c.wait(c.method(this,S("request"),&[D(1.0),D(1.0),D(128.0)])?)?,D(6.0))?;if left.nil(){D(0.0)}else{left}}])?);
if c.truth(B(!c.eq(v_confirmed_104.get(),v_hertz_102.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the polling-rate change.")])?);}
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setProfile @ 152
fn v_MchoseA5ProMaxHidClient_setProfile_105(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_106=Cell::new(U);
store(&v_profile_106,arg(args,0));
{

if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_profile_106.get()])?));if !c.truth(left){B(c.cmp(v_profile_106.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_profile_106.get(),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_PROFILE_COUNT")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Profile must be 1-3.")])?);}
let _=c.wait(c.method(this,S("request"),&[D(1.0),D(0.0),D(5.0),c.list(&[v_profile_106.get()])])?)?;
if c.truth(B(!c.eq({let left=c.get(c.wait(c.method(this,S("request"),&[D(1.0),D(0.0),D(133.0)])?)?,D(6.0))?;if !c.truth(left){D(1.0)}else{left}},v_profile_106.get()))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the profile change.")])?);}
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setDpiStageValue @ 159
fn v_MchoseA5ProMaxHidClient_setDpiStageValue_107(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_108=Cell::new(U);
let v_value_109=Cell::new(U);
store(&v_stage_108,arg(args,0));
store(&v_value_109,arg(args,1));
{
let v_profile_110=Cell::new(U);
let v_current_111=Cell::new(U);
let v_stages_112=Cell::new(U);
store(&v_profile_110,{let left=c.get(c.wait(c.method(this,S("request"),&[D(1.0),D(0.0),D(133.0)])?)?,D(6.0))?;if !c.truth(left){D(1.0)}else{left}});
store(&v_current_111,c.wait(c.method(this,S("readDpi"),&[v_profile_110.get()])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_108.get()])?));if !c.truth(left){B(c.cmp(v_stage_108.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_108.get(),c.get(c.get(v_current_111.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be 0-"),D(c.num(c.get(c.get(v_current_111.get(),S("stages"))?,S("length"))?)-c.num(D(1.0))),S(".")])])?);}
store(&v_stages_112,c.list(&{let mut v_v_113=Vec::new();v_v_113.extend(c.items(c.get(v_current_111.get(),S("stages"))?)?);v_v_113}));
let _={let obj=v_stages_112.get();let key=v_stage_108.get();c.set(obj,key,v_value_109.get())?};
let _=c.wait(c.method(this,S("writeDpi"),&[v_profile_110.get(),v_stages_112.get(),c.get(v_current_111.get(),S("active"))?])?)?;
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setActiveDpiStage @ 168
fn v_MchoseA5ProMaxHidClient_setActiveDpiStage_114(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_stage_115=Cell::new(U);
store(&v_stage_115,arg(args,0));
{
let v_profile_116=Cell::new(U);
let v_current_117=Cell::new(U);
store(&v_profile_116,{let left=c.get(c.wait(c.method(this,S("request"),&[D(1.0),D(0.0),D(133.0)])?)?,D(6.0))?;if !c.truth(left){D(1.0)}else{left}});
store(&v_current_117,c.wait(c.method(this,S("readDpi"),&[v_profile_116.get()])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_115.get()])?));if !c.truth(left){B(c.cmp(v_stage_115.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_115.get(),c.get(c.get(v_current_117.get(),S("stages"))?,S("length"))?)>=0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[c.concat(&[S("DPI stage must be 0-"),D(c.num(c.get(c.get(v_current_117.get(),S("stages"))?,S("length"))?)-c.num(D(1.0))),S(".")])])?);}
let _=c.wait(c.method(this,S("request"),&[D(2.0),D(1.0),D(2.0),c.list(&[v_profile_116.get(),c.add(v_stage_115.get(),D(1.0))])])?)?;
if c.truth(B(!c.eq(c.get(c.wait(c.method(this,S("readDpi"),&[v_profile_116.get()])?)?,S("active"))?,c.add(v_stage_115.get(),D(1.0))))){return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the active DPI stage.")])?);}
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setDpiStageCount @ 177
fn v_MchoseA5ProMaxHidClient_setDpiStageCount_118(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_count_119=Cell::new(U);
store(&v_count_119,arg(args,0));
{
let v_profile_120=Cell::new(U);
let v_current_121=Cell::new(U);
let v_stages_122=Cell::new(U);
store(&v_profile_120,{let left=c.get(c.wait(c.method(this,S("request"),&[D(1.0),D(0.0),D(133.0)])?)?,D(6.0))?;if !c.truth(left){D(1.0)}else{left}});
store(&v_current_121,c.wait(c.method(this,S("readDpi"),&[v_profile_120.get()])?)?);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_119.get()])?));if !c.truth(left){B(c.cmp(v_count_119.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_119.get(),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STAGES")?)>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("DPI stage count must be 1-6.")])?);}
store(&v_stages_122,c.list(&{let mut v_v_123=Vec::new();v_v_123.extend(c.items(c.get(v_current_121.get(),S("stages"))?)?);v_v_123}));
{'v_loop_124: while c.truth(B(c.cmp(c.get(v_stages_122.get(),S("length"))?,v_count_119.get())<0.0)){c.step()?;'v_loop_124_next: {let _=c.method(v_stages_122.get(),S("push"),&[{let left=c.method(v_stages_122.get(),S("at"),&[D(-c.num(D(1.0)))])?;if left.nil(){D(800.0)}else{left}}])?;}}}
let _=c.wait(c.method(this,S("writeDpi"),&[v_profile_120.get(),c.method(v_stages_122.get(),S("slice"),&[D(0.0),v_count_119.get()])?,c.method(c.global("Math"),S("min"),&[c.get(v_current_121.get(),S("active"))?,v_count_119.get()])?])?)?;
}
Ok(U)
}
// callback @ 193
fn v_callback_132(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_expected_131=caps[0];
let v_value_133=Cell::new(U);
let v_index_134=Cell::new(U);
store(&v_value_133,arg(args,0));
store(&v_index_134,arg(args,1));
Ok(B(!c.eq(v_value_133.get(),c.get(c.val(v_expected_131),v_index_134.get())?)))
}
// MchoseA5ProMaxHidClient_writeDpi @ 187
fn v_MchoseA5ProMaxHidClient_writeDpi_125(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_profile_126=Cell::new(U);
let v_stages_127=Cell::new(U);
let v_active_128=Cell::new(U);
store(&v_profile_126,arg(args,0));
store(&v_stages_127,arg(args,1));
store(&v_active_128,arg(args,2));
{
let v_data_129=Cell::new(U);
let v_confirmed_130=Cell::new(U);
let v_expected_131=c.slot(U);
store(&v_data_129,c.call(c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"mchoseA5Gen1EncodeDpi")?,U,&[v_profile_126.get(),v_stages_127.get()])?);
let _=c.wait(c.method(this,S("request"),&[c.get(v_data_129.get(),S("length"))?,D(1.0),D(1.0),v_data_129.get()])?)?;
let _=c.wait(c.method(this,S("request"),&[D(2.0),D(1.0),D(2.0),c.list(&[v_profile_126.get(),v_active_128.get()])])?)?;
store(&v_confirmed_130,c.wait(c.method(this,S("readDpi"),&[v_profile_126.get()])?)?);
c.assign(v_expected_131,c.method(c.method(v_stages_127.get(),S("slice"),&[D(0.0),c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"MCHOSE_A5_GEN1_DPI_STAGES")?])?,S("map"),&[c.load("m_mchose_a5_gen1",super::m_mchose_a5_gen1::init,"mchoseA5Gen1NormalizeDpi")?])?);
if c.truth({let left=B(!c.eq(c.get(c.get(v_confirmed_130.get(),S("stages"))?,S("length"))?,c.get(c.val(v_expected_131),S("length"))?));if !c.truth(left){c.method(c.get(v_confirmed_130.get(),S("stages"))?,S("some"),&[c.func(v_callback_132,false,Some(this),&[v_expected_131])])?}else{left}}){{

return Err(c.new_(c.global("Error"),&[S("The mouse did not confirm the DPI change.")])?);
}}
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setDpi @ 197
fn v_MchoseA5ProMaxHidClient_setDpi_135(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_136=Cell::new(U);
store(&v_value_136,arg(args,0));
{
let v_profile_137=Cell::new(U);
let v_current_138=Cell::new(U);
store(&v_profile_137,{let left=c.get(c.wait(c.method(this,S("request"),&[D(1.0),D(0.0),D(133.0)])?)?,D(6.0))?;if !c.truth(left){D(1.0)}else{left}});
store(&v_current_138,c.wait(c.method(this,S("readDpi"),&[v_profile_137.get()])?)?);
let _=c.wait(c.method(this,S("setDpiStageValue"),&[D(c.num(c.get(v_current_138.get(),S("active"))?)-c.num(D(1.0))),v_value_136.get()])?)?;
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setSleepTimeout @ 202
fn v_MchoseA5ProMaxHidClient_setSleepTimeout_139(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_seconds_140=Cell::new(U);
store(&v_seconds_140,arg(args,0));
{
let v_value_141=Cell::new(U);
store(&v_value_141,c.method(c.global("Math"),S("max"),&[D(0.0),c.method(c.global("Math"),S("min"),&[D(65535.0),c.method(c.global("Math"),S("round"),&[v_seconds_140.get()])?])?])?);
let _=c.wait(c.method(this,S("request"),&[D(2.0),D(0.0),D(7.0),c.list(&[D((c.int(D((c.int(v_value_141.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64),D((c.int(v_value_141.get())&c.int(D(255.0)))as f64)])])?)?;
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setDebounceTime @ 206
fn v_MchoseA5ProMaxHidClient_setDebounceTime_142(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_milliseconds_143=Cell::new(U);
store(&v_milliseconds_143,arg(args,0));
{
let v_profile_144=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_milliseconds_143.get()])?));if !c.truth(left){B(c.cmp(v_milliseconds_143.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_milliseconds_143.get(),D(15.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Debounce must be 0-15 ms.")])?);}
store(&v_profile_144,{let left=c.get(c.wait(c.method(this,S("request"),&[D(1.0),D(0.0),D(133.0)])?)?,D(6.0))?;if !c.truth(left){D(1.0)}else{left}});
let _=c.wait(c.method(this,S("request"),&[D(2.0),D(0.0),D(8.0),c.list(&[v_profile_144.get(),v_milliseconds_143.get()])])?)?;
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setLiftOffDistance @ 212
fn v_MchoseA5ProMaxHidClient_setLiftOffDistance_145(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_value_146=Cell::new(U);
store(&v_value_146,arg(args,0));
{

let _=c.wait(c.method(this,S("request"),&[D(1.0),D(1.0),D(8.0),c.list(&[{if c.truth(B(c.eq(v_value_146.get(),S("High")))){D(2.0)}else{D(1.0)}}])])?)?;
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setMotionSync @ 215
fn v_MchoseA5ProMaxHidClient_setMotionSync_147(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_148=Cell::new(U);
store(&v_enabled_148,arg(args,0));
{

let _=c.wait(c.method(this,S("request"),&[D(1.0),D(1.0),D(9.0),c.list(&[{if c.truth(v_enabled_148.get()){D(1.0)}else{D(0.0)}}])])?)?;
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setAngleSnapping @ 216
fn v_MchoseA5ProMaxHidClient_setAngleSnapping_149(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_150=Cell::new(U);
store(&v_enabled_150,arg(args,0));
{

let _=c.wait(c.method(this,S("request"),&[D(1.0),D(1.0),D(4.0),c.list(&[{if c.truth(v_enabled_150.get()){D(1.0)}else{D(0.0)}}])])?)?;
}
Ok(U)
}
// MchoseA5ProMaxHidClient_setRippleControl @ 217
fn v_MchoseA5ProMaxHidClient_setRippleControl_151(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_enabled_152=Cell::new(U);
store(&v_enabled_152,arg(args,0));
{

let _=c.wait(c.method(this,S("request"),&[D(1.0),D(1.0),D(10.0),c.list(&[{if c.truth(v_enabled_152.get()){D(1.0)}else{D(0.0)}}])])?)?;
}
Ok(U)
}
// MchoseA5ProMaxHidClient_fields @ 0
fn v_MchoseA5ProMaxHidClient_fields_153(c:&Ctx, this:V, args:&[V], caps:&[V])->R{



{

let _={let obj=this;let key=S("device");c.set(obj,key,U)?};
let _={let obj=this;let key=S("reportId");c.set(obj,key,U)?};
let _={let obj=this;let key=S("queue");c.set(obj,key,c.method(c.global("Promise"),S("resolve"),&[])?)?};
}
Ok(U)
}
