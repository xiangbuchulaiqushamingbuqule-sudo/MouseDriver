// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// razer/v4.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_razer_v4","razerV4Crc",c.func(v_razerV4Crc_1,false,None,&[]));
c.define("m_razer_v4","buildRazerV4Report",c.func(v_buildRazerV4Report_6,false,None,&[]));
c.define("m_razer_v4","decodeRazerV4DpiState",c.func(v_decodeRazerV4DpiState_13,false,None,&[]));
c.define("m_razer_v4","decodeRazerV4PollingCode",c.func(v_decodeRazerV4PollingCode_20,false,None,&[]));
c.define("m_razer_v4","RAZER_V4_REPORT_ID",D(0.0));
c.define("m_razer_v4","RAZER_V4_REPORT_LENGTH",D(90.0));
c.define("m_razer_v4","RAZER_V4_PRODUCTS",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(229.0),c.obj(&[(S("wireless"),B(false))])]),c.list(&[D(230.0),c.obj(&[(S("wireless"),B(true))])])])])?);
c.define("m_razer_v4","RAZER_V4_MAX_DPI_STAGES",D(5.0));
c.define("m_razer_v4","RAZER_V4_POLLING_CODES",c.new_(c.global("Map"),&[c.list(&[c.list(&[D(125.0),D(64.0)]),c.list(&[D(500.0),D(16.0)]),c.list(&[D(1000.0),D(8.0)]),c.list(&[D(2000.0),D(4.0)]),c.list(&[D(4000.0),D(2.0)]),c.list(&[D(8000.0),D(1.0)])])])?);
Ok(U)
}
// razerV4Crc @ 11
fn v_razerV4Crc_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_report_2=Cell::new(U);
store(&v_report_2,arg(args,0));
{
let v_crc_3=Cell::new(U);
store(&v_crc_3,D(0.0));
{let v_index_5=Cell::new(U);store(&v_index_5,D(2.0));'v_loop_4: while c.truth(B(c.cmp(v_index_5.get(),D(87.0))<=0.0)){c.step()?;'v_loop_4_next: {let _={let old=v_crc_3.get();let new=D((c.int(old)^c.int({let left=c.get(v_report_2.get(),v_index_5.get())?;if left.nil(){D(0.0)}else{left}}))as f64);store(&v_crc_3,new);new};}let _={let old=v_index_5.get();let new=c.add(old,D(1.0));store(&v_index_5,new);new};}}
return Ok(v_crc_3.get());
}
Ok(U)
}
// buildRazerV4Report @ 17
fn v_buildRazerV4Report_6(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_commandClass_7=Cell::new(U);
let v_commandId_8=Cell::new(U);
let v_dataSize_9=Cell::new(U);
let v_args_10=Cell::new(U);
store(&v_commandClass_7,arg(args,0));
store(&v_commandId_8,arg(args,1));
store(&v_dataSize_9,arg(args,2));
let v_v_11=arg(args,3);store(&v_args_10,if v_v_11.undef(){c.new_(c.global("Uint8Array"),&[])?}else{v_v_11});
{
let v_report_12=Cell::new(U);
if c.truth(B(c.cmp(c.get(v_args_10.get(),S("length"))?,D(80.0))>0.0)){return Err(c.new_(c.global("Error"),&[S("Razer command payload is too large.")])?);}
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_dataSize_9.get()])?));if !c.truth(left){B(c.cmp(v_dataSize_9.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_dataSize_9.get(),D(80.0))>0.0)}else{left}}){return Err(c.new_(c.global("Error"),&[S("Razer command data size is invalid.")])?);}
store(&v_report_12,c.new_(c.global("Uint8Array"),&[c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_REPORT_LENGTH")?])?);
let _={let obj=v_report_12.get();let key=D(1.0);c.set(obj,key,D(31.0))?};
let _={let obj=v_report_12.get();let key=D(5.0);c.set(obj,key,v_dataSize_9.get())?};
let _={let obj=v_report_12.get();let key=D(6.0);c.set(obj,key,v_commandClass_7.get())?};
let _={let obj=v_report_12.get();let key=D(7.0);c.set(obj,key,v_commandId_8.get())?};
let _=c.method(v_report_12.get(),S("set"),&[v_args_10.get(),D(8.0)])?;
let _={let obj=v_report_12.get();let key=D(88.0);c.set(obj,key,c.call(c.load("m_razer_v4",super::m_razer_v4::init,"razerV4Crc")?,U,&[v_report_12.get()])?)?};
return Ok(v_report_12.get());
}
Ok(U)
}
// decodeRazerV4DpiState @ 31
fn v_decodeRazerV4DpiState_13(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_args_14=Cell::new(U);
store(&v_args_14,arg(args,0));
{
let v_count_15=Cell::new(U);
let v_stages_16=Cell::new(U);
store(&v_count_15,c.method(c.global("Math"),S("min"),&[{let left=c.get(v_args_14.get(),D(2.0))?;if left.nil(){D(0.0)}else{left}},c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_MAX_DPI_STAGES")?])?);
store(&v_stages_16,c.list(&[]));
{let v_index_18=Cell::new(U);store(&v_index_18,D(0.0));'v_loop_17: while c.truth(B(c.cmp(v_index_18.get(),v_count_15.get())<0.0)){c.step()?;'v_loop_17_next: {{
let v_offset_19=Cell::new(U);
store(&v_offset_19,c.add(D(3.0),D(c.num(v_index_18.get())*c.num(D(7.0)))));
let _=c.method(v_stages_16.get(),S("push"),&[c.obj(&[(S("x"),D((c.int(D((c.int({let left=c.get(v_args_14.get(),c.add(v_offset_19.get(),D(1.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_args_14.get(),c.add(v_offset_19.get(),D(2.0)))?;if left.nil(){D(0.0)}else{left}}))as f64)),
(S("y"),D((c.int(D((c.int({let left=c.get(v_args_14.get(),c.add(v_offset_19.get(),D(3.0)))?;if left.nil(){D(0.0)}else{left}})<<(c.int(D(8.0))&31))as f64))|c.int({let left=c.get(v_args_14.get(),c.add(v_offset_19.get(),D(4.0)))?;if left.nil(){D(0.0)}else{left}}))as f64))])])?;
}}let _={let old=v_index_18.get();let new=c.add(old,D(1.0));store(&v_index_18,new);new};}}
if c.truth(B(!c.truth(c.get(v_stages_16.get(),S("length"))?))){return Err(c.new_(c.global("Error"),&[S("The Viper V4 Pro reported no DPI stages.")])?);}
return Ok(c.obj(&[(S("activeStage"),c.method(c.global("Math"),S("min"),&[c.method(c.global("Math"),S("max"),&[D(c.num({let left=c.get(v_args_14.get(),D(1.0))?;if left.nil(){D(1.0)}else{left}})-c.num(D(1.0))),D(0.0)])?,D(c.num(c.get(v_stages_16.get(),S("length"))?)-c.num(D(1.0)))])?),
(S("stages"),v_stages_16.get())]));
}
Ok(U)
}
// callback @ 46
fn v_callback_24(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_code_21=caps[0];
let v_candidate_25=Cell::new(U);
let v_v_26=arg(args,0);store(&v_candidate_25,c.get(v_v_26,D(1.0))?);
Ok(B(c.eq(v_candidate_25.get(),c.val(v_code_21))))
}
// decodeRazerV4PollingCode @ 45
fn v_decodeRazerV4PollingCode_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_code_21=c.slot(U);
c.assign(v_code_21,arg(args,0));
{
let v_rate_22=Cell::new(U);
store(&v_rate_22,'v_opt_23: {c.get({let optional=c.method(c.list(&{let mut v_v_27=Vec::new();v_v_27.extend(c.items(c.load("m_razer_v4",super::m_razer_v4::init,"RAZER_V4_POLLING_CODES")?)?);v_v_27}),S("find"),&[c.func(v_callback_24,false,Some(this),&[v_code_21])])?;if optional.nil(){break 'v_opt_23 U;}optional},D(0.0))?});
if c.truth(B(!c.truth(v_rate_22.get()))){return Err(c.new_(c.global("Error"),&[c.concat(&[S("The Viper V4 Pro reported unknown polling code 0x"),c.method({let left=c.val(v_code_21);if left.nil(){D(0.0)}else{left}},S("toString"),&[D(16.0)])?,S(".")])])?);}
return Ok(v_rate_22.get());
}
Ok(U)
}
