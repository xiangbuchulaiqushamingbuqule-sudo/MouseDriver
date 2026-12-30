// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// leobog/onboard.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_leobog_onboard","leobogGm3DecodeOnboard",c.func(v_leobogGm3DecodeOnboard_1,false,None,&[]));
c.define("m_leobog_onboard","leobogGm3DpiTablesAgree",c.func(v_leobogGm3DpiTablesAgree_15,false,None,&[]));
c.define("m_leobog_onboard","leobogGm3IsDpiValue",c.func(v_leobogGm3IsDpiValue_20,false,None,&[]));
c.define("m_leobog_onboard","leobogGm3WithDpiStage",c.func(v_leobogGm3WithDpiStage_22,false,None,&[]));
c.define("m_leobog_onboard","leobogGm3WithActiveStage",c.func(v_leobogGm3WithActiveStage_29,false,None,&[]));
c.define("m_leobog_onboard","leobogGm3WithStageCount",c.func(v_leobogGm3WithStageCount_34,false,None,&[]));
c.define("m_leobog_onboard","leobogGm3WithPollingRate",c.func(v_leobogGm3WithPollingRate_53,false,None,&[]));
c.define("m_leobog_onboard","leobogGm3WithDebounce",c.func(v_leobogGm3WithDebounce_58,false,None,&[]));
c.define("m_leobog_onboard","leobogGm3WithSleepMinutes",c.func(v_leobogGm3WithSleepMinutes_63,false,None,&[]));
c.define("m_leobog_onboard","LEOBOG_GM3_ONBOARD_LENGTH",D(400.0));
c.define("m_leobog_onboard","LEOBOG_GM3_DPI_MIN",D(100.0));
c.define("m_leobog_onboard","LEOBOG_GM3_DPI_MAX",D(24000.0));
c.define("m_leobog_onboard","LEOBOG_GM3_DPI_STEP",D(100.0));
c.define("m_leobog_onboard","LEOBOG_GM3_MAX_DPI_STAGES",D(6.0));
c.define("m_leobog_onboard","LEOBOG_GM3_POLLING_RATES",c.list(&[D(125.0),D(250.0),D(500.0),D(1000.0)]));
c.define("m_leobog_onboard","LEOBOG_GM3_DEBOUNCE_OPTIONS",c.list(&[D(2.0),D(4.0),D(6.0),D(8.0),D(10.0),D(12.0)]));
c.define("m_leobog_onboard","LEOBOG_GM3_SLEEP_MINUTES_OFFSET",D(74.0));
c.define("m_leobog_onboard","LEOBOG_GM3_SLEEP_MAX_MINUTES",D(20.0));
c.define("m_leobog_onboard","LEOBOG_GM3_BATTERY_OFFSET",D(76.0));
c.define("m_leobog_onboard","OFFSET_POLLING",D(2.0));
c.define("m_leobog_onboard","OFFSET_STAGE_AND_COUNT",D(3.0));
c.define("m_leobog_onboard","OFFSET_DEBOUNCE",D(5.0));
c.define("m_leobog_onboard","DPI_TABLE_OFFSETS",c.list(&[D(7.0),D(27.0)]));
c.define("m_leobog_onboard","DPI_ENTRY_STRIDE",D(2.0));
c.define("m_leobog_onboard","readDpi",c.func(v_callback_67,false,Some(this),&[]));
c.define("m_leobog_onboard","writeDpi",c.func(v_callback_70,false,Some(this),&[]));
c.define("m_leobog_onboard","mutableCopy",c.func(v_callback_75,false,Some(this),&[]));
Ok(U)
}
// callback @ 85
fn v_callback_10(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
let v_payload_2=caps[0];
let v___11=Cell::new(U);
let v_stage_12=Cell::new(U);
store(&v___11,arg(args,0));
store(&v_stage_12,arg(args,1));
Ok(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"readDpi")?,U,&[c.val(v_payload_2),c.add(c.get(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_TABLE_OFFSETS")?,D(0.0))?,D(c.num(v_stage_12.get())*c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_ENTRY_STRIDE")?)))])?)
}
// leobogGm3DecodeOnboard @ 59
fn v_leobogGm3DecodeOnboard_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_2=c.slot(U);
c.assign(v_payload_2,arg(args,0));
{
let v_stageCount_3=Cell::new(U);
let v_activeStage_4=Cell::new(U);
let v_pollingIndex_5=Cell::new(U);
let v_debounceIndex_6=Cell::new(U);
let v_sleepMinutes_7=Cell::new(U);
let v_reportedBattery_8=Cell::new(U);
let v_dpiStages_9=Cell::new(U);
if c.truth(B(c.cmp(c.get(c.val(v_payload_2),S("length"))?,c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?)<0.0)){return Ok(Null);}
store(&v_stageCount_3,D((c.int(c.get(c.val(v_payload_2),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_STAGE_AND_COUNT")?)?)&c.int(D(15.0)))as f64));
store(&v_activeStage_4,D(c.num(D((c.int(c.get(c.val(v_payload_2),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_STAGE_AND_COUNT")?)?)>>(c.int(D(4.0))&31))as f64))-c.num(D(1.0))));
store(&v_pollingIndex_5,c.get(c.val(v_payload_2),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_POLLING")?)?);
store(&v_debounceIndex_6,c.get(c.val(v_payload_2),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_DEBOUNCE")?)?);
store(&v_sleepMinutes_7,c.get(c.val(v_payload_2),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_SLEEP_MINUTES_OFFSET")?)?);
store(&v_reportedBattery_8,c.get(c.val(v_payload_2),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_BATTERY_OFFSET")?)?);
if c.truth({let left=B(c.cmp(v_stageCount_3.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_stageCount_3.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_MAX_DPI_STAGES")?)>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.cmp(v_activeStage_4.get(),D(0.0))<0.0);if !c.truth(left){B(c.cmp(v_activeStage_4.get(),v_stageCount_3.get())>=0.0)}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.cmp(v_pollingIndex_5.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_pollingIndex_5.get(),c.get(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_POLLING_RATES")?,S("length"))?)>0.0)}else{left}}){return Ok(Null);}
if c.truth({let left=B(c.cmp(v_debounceIndex_6.get(),D(1.0))<0.0);if !c.truth(left){B(c.cmp(v_debounceIndex_6.get(),c.get(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DEBOUNCE_OPTIONS")?,S("length"))?)>0.0)}else{left}}){return Ok(Null);}
if c.truth(B(c.cmp(v_sleepMinutes_7.get(),D(120.0))>0.0)){return Ok(Null);}
if c.truth(B(!c.truth(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3DpiTablesAgree")?,U,&[c.val(v_payload_2)])?))){return Ok(Null);}
store(&v_dpiStages_9,{if c.truth(B(c.eq(c.get(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_TABLE_OFFSETS")?,D(0.0))?,U))){c.list(&[])}else{c.method(c.global("Array"),S("from"),&[c.obj(&[(S("length"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_MAX_DPI_STAGES")?)]),c.func(v_callback_10,false,Some(this),&[v_payload_2])])?}});
{let v_stage_14=Cell::new(U);store(&v_stage_14,D(0.0));'v_loop_13: while c.truth(B(c.cmp(v_stage_14.get(),v_stageCount_3.get())<0.0)){c.step()?;'v_loop_13_next: {{

if c.truth(B(!c.truth(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3IsDpiValue")?,U,&[c.get(v_dpiStages_9.get(),v_stage_14.get())?])?))){return Ok(Null);}
}}let _={let old=v_stage_14.get();let new=c.add(old,D(1.0));store(&v_stage_14,new);old};}}
return Ok(c.obj(&[(S("stageCount"),v_stageCount_3.get()),
(S("activeStage"),v_activeStage_4.get()),
(S("dpiStages"),v_dpiStages_9.get()),
(S("pollingRateHz"),c.get(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_POLLING_RATES")?,D(c.num(v_pollingIndex_5.get())-c.num(D(1.0))))?),
(S("debounceMs"),c.get(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DEBOUNCE_OPTIONS")?,D(c.num(v_debounceIndex_6.get())-c.num(D(1.0))))?),
(S("sleepMinutes"),v_sleepMinutes_7.get()),
(S("reportedBatteryPercent"),{if c.truth({let left=B(c.cmp(v_reportedBattery_8.get(),D(0.0))>0.0);if c.truth(left){B(c.cmp(v_reportedBattery_8.get(),D(100.0))<=0.0)}else{left}}){v_reportedBattery_8.get()}else{Null}})]));
}
Ok(U)
}
// leobogGm3DpiTablesAgree @ 103
fn v_leobogGm3DpiTablesAgree_15(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_16=Cell::new(U);
store(&v_payload_16,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_16.get(),S("length"))?,c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?)<0.0)){return Ok(B(false));}
{let v_stage_18=Cell::new(U);store(&v_stage_18,D(0.0));'v_loop_17: while c.truth(B(c.cmp(v_stage_18.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_17_next: {{
let v_offset_19=Cell::new(U);
store(&v_offset_19,D(c.num(v_stage_18.get())*c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_ENTRY_STRIDE")?)));
if c.truth(B(!c.eq(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"readDpi")?,U,&[v_payload_16.get(),c.add(c.get(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_TABLE_OFFSETS")?,D(0.0))?,v_offset_19.get())])?,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"readDpi")?,U,&[v_payload_16.get(),c.add(c.get(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_TABLE_OFFSETS")?,D(1.0))?,v_offset_19.get())])?))){{

return Ok(B(false));
}}
}}let _={let old=v_stage_18.get();let new=c.add(old,D(1.0));store(&v_stage_18,new);old};}}
return Ok(B(true));
}
Ok(U)
}
// leobogGm3IsDpiValue @ 115
fn v_leobogGm3IsDpiValue_20(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_dpi_21=Cell::new(U);
store(&v_dpi_21,arg(args,0));
{

return Ok({let left={let left={let left=c.method(c.global("Number"),S("isInteger"),&[v_dpi_21.get()])?;if c.truth(left){B(c.cmp(v_dpi_21.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?)>=0.0)}else{left}};if c.truth(left){B(c.cmp(v_dpi_21.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MAX")?)<=0.0)}else{left}};if c.truth(left){B(c.eq(D(c.num(D(c.num(v_dpi_21.get())-c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?)))%c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_STEP")?)),D(0.0)))}else{left}});
}
Ok(U)
}
// leobogGm3WithDpiStage @ 129
fn v_leobogGm3WithDpiStage_22(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_23=Cell::new(U);
let v_stage_24=Cell::new(U);
let v_dpi_25=Cell::new(U);
store(&v_payload_23,arg(args,0));
store(&v_stage_24,arg(args,1));
store(&v_dpi_25,arg(args,2));
{
let v_next_26=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_24.get()])?));if !c.truth(left){B(c.cmp(v_stage_24.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_24.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_MAX_DPI_STAGES")?)>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage out of range: "),v_stage_24.get(),S("")])])?);
}}
if c.truth(B(!c.truth(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"leobogGm3IsDpiValue")?,U,&[v_dpi_25.get()])?))){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI out of range: "),v_dpi_25.get(),S("")])])?);
}}
store(&v_next_26,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"mutableCopy")?,U,&[v_payload_23.get()])?);
{'v_loop_27: for elem in c.items(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_TABLE_OFFSETS")?)?{c.step()?;let v_table_28=Cell::new(U);store(&v_table_28,elem);'v_loop_27_next: {{

let _=c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"writeDpi")?,U,&[v_next_26.get(),c.add(v_table_28.get(),D(c.num(v_stage_24.get())*c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_ENTRY_STRIDE")?))),v_dpi_25.get()])?;
}}}}
return Ok(v_next_26.get());
}
Ok(U)
}
// leobogGm3WithActiveStage @ 147
fn v_leobogGm3WithActiveStage_29(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_30=Cell::new(U);
let v_stage_31=Cell::new(U);
store(&v_payload_30,arg(args,0));
store(&v_stage_31,arg(args,1));
{
let v_stageCount_32=Cell::new(U);
let v_next_33=Cell::new(U);
store(&v_stageCount_32,D((c.int(c.get(v_payload_30.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_STAGE_AND_COUNT")?)?)&c.int(D(15.0)))as f64));
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_stage_31.get()])?));if !c.truth(left){B(c.cmp(v_stage_31.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_stage_31.get(),v_stageCount_32.get())>=0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage "),v_stage_31.get(),S(" is outside this mouse's "),v_stageCount_32.get(),S("-stage cycle.")])])?);
}}
store(&v_next_33,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"mutableCopy")?,U,&[v_payload_30.get()])?);
let _={let obj=v_next_33.get();let key=c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_STAGE_AND_COUNT")?;c.set(obj,key,D((c.int(D((c.int(c.add(v_stage_31.get(),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(v_stageCount_32.get()))as f64))?};
return Ok(v_next_33.get());
}
Ok(U)
}
// leobogGm3WithStageCount @ 161
fn v_leobogGm3WithStageCount_34(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_35=Cell::new(U);
let v_count_36=Cell::new(U);
store(&v_payload_35,arg(args,0));
store(&v_count_36,arg(args,1));
{
let v_next_37=Cell::new(U);
let v_tableA_38=Cell::new(U);
let v_tableB_39=Cell::new(U);
let v_previousStageCount_40=Cell::new(U);
let v_fill_41=Cell::new(U);
let v_active_42=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_count_36.get()])?));if !c.truth(left){B(c.cmp(v_count_36.get(),D(1.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_count_36.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_MAX_DPI_STAGES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("DPI stage count out of range: "),v_count_36.get(),S("")])])?);
}}
store(&v_next_37,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"mutableCopy")?,U,&[v_payload_35.get()])?);
let v_v_43=c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_TABLE_OFFSETS")?;store(&v_tableA_38,c.get(v_v_43,D(0.0))?);store(&v_tableB_39,c.get(v_v_43,D(1.0))?);
store(&v_previousStageCount_40,D((c.int(c.get(v_next_37.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_STAGE_AND_COUNT")?)?)&c.int(D(15.0)))as f64));
store(&v_fill_41,c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?);
{let v_stage_45=Cell::new(U);store(&v_stage_45,D(0.0));'v_loop_44: while c.truth(B(c.cmp(v_stage_45.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_44_next: {{
let v_value_46=Cell::new(U);
store(&v_value_46,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"readDpi")?,U,&[v_next_37.get(),c.add(v_tableA_38.get(),D(c.num(v_stage_45.get())*c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_ENTRY_STRIDE")?)))])?);
if c.truth(B(c.cmp(v_value_46.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?)>0.0)){let _={store(&v_fill_41,v_value_46.get())};}
}}let _={let old=v_stage_45.get();let new=c.add(old,D(1.0));store(&v_stage_45,new);old};}}
store(&v_active_42,c.method(c.global("Math"),S("min"),&[D(c.num(D((c.int(c.get(v_next_37.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_STAGE_AND_COUNT")?)?)>>(c.int(D(4.0))&31))as f64))-c.num(D(1.0))),D(c.num(v_count_36.get())-c.num(D(1.0)))])?);
{let v_stage_48=Cell::new(U);store(&v_stage_48,D(0.0));'v_loop_47: while c.truth(B(c.cmp(v_stage_48.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_MAX_DPI_STAGES")?)<0.0)){c.step()?;'v_loop_47_next: {{
let v_blank_49=Cell::new(U);
store(&v_blank_49,{let left=B(c.cmp(v_stage_48.get(),v_previousStageCount_40.get())>=0.0);if c.truth(left){B(c.cmp(c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"readDpi")?,U,&[v_next_37.get(),c.add(v_tableA_38.get(),D(c.num(v_stage_48.get())*c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_ENTRY_STRIDE")?)))])?,c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DPI_MIN")?)<=0.0)}else{left}});
{'v_loop_50: for elem in c.items(c.list(&[v_tableA_38.get(),v_tableB_39.get()]))?{c.step()?;let v_table_51=Cell::new(U);store(&v_table_51,elem);'v_loop_50_next: {{
let v_offset_52=Cell::new(U);
store(&v_offset_52,c.add(v_table_51.get(),D(c.num(v_stage_48.get())*c.num(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"DPI_ENTRY_STRIDE")?))));
if c.truth(B(c.cmp(v_stage_48.get(),v_count_36.get())>=0.0)){{

let _={let obj=v_next_37.get();let key=v_offset_52.get();c.set(obj,key,D(0.0))?};
let _={let obj=v_next_37.get();let key=c.add(v_offset_52.get(),D(1.0));c.set(obj,key,D(0.0))?};
}}else{if c.truth(v_blank_49.get()){{

let _=c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"writeDpi")?,U,&[v_next_37.get(),v_offset_52.get(),v_fill_41.get()])?;
}}}
}}}}
}}let _={let old=v_stage_48.get();let new=c.add(old,D(1.0));store(&v_stage_48,new);old};}}
let _={let obj=v_next_37.get();let key=c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_STAGE_AND_COUNT")?;c.set(obj,key,D((c.int(D((c.int(c.add(v_active_42.get(),D(1.0)))<<(c.int(D(4.0))&31))as f64))|c.int(v_count_36.get()))as f64))?};
return Ok(v_next_37.get());
}
Ok(U)
}
// leobogGm3WithPollingRate @ 197
fn v_leobogGm3WithPollingRate_53(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_54=Cell::new(U);
let v_hz_55=Cell::new(U);
store(&v_payload_54,arg(args,0));
store(&v_hz_55,arg(args,1));
{
let v_index_56=Cell::new(U);
let v_next_57=Cell::new(U);
store(&v_index_56,c.method(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_POLLING_RATES")?,S("indexOf"),&[v_hz_55.get()])?);
if c.truth(B(c.cmp(v_index_56.get(),D(0.0))<0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse does not support "),v_hz_55.get(),S(" Hz; it offers "),c.method(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_POLLING_RATES")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
store(&v_next_57,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"mutableCopy")?,U,&[v_payload_54.get()])?);
let _={let obj=v_next_57.get();let key=c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_POLLING")?;c.set(obj,key,c.add(v_index_56.get(),D(1.0)))?};
return Ok(v_next_57.get());
}
Ok(U)
}
// leobogGm3WithDebounce @ 206
fn v_leobogGm3WithDebounce_58(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_59=Cell::new(U);
let v_ms_60=Cell::new(U);
store(&v_payload_59,arg(args,0));
store(&v_ms_60,arg(args,1));
{
let v_index_61=Cell::new(U);
let v_next_62=Cell::new(U);
store(&v_index_61,c.method(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DEBOUNCE_OPTIONS")?,S("indexOf"),&[v_ms_60.get()])?);
if c.truth(B(c.cmp(v_index_61.get(),D(0.0))<0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("This mouse does not support "),v_ms_60.get(),S(" ms debounce; it offers "),c.method(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_DEBOUNCE_OPTIONS")?,S("join"),&[S(", ")])?,S(".")])])?);
}}
store(&v_next_62,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"mutableCopy")?,U,&[v_payload_59.get()])?);
let _={let obj=v_next_62.get();let key=c.load("m_leobog_onboard",super::m_leobog_onboard::init,"OFFSET_DEBOUNCE")?;c.set(obj,key,c.add(v_index_61.get(),D(1.0)))?};
return Ok(v_next_62.get());
}
Ok(U)
}
// leobogGm3WithSleepMinutes @ 219
fn v_leobogGm3WithSleepMinutes_63(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_64=Cell::new(U);
let v_minutes_65=Cell::new(U);
store(&v_payload_64,arg(args,0));
store(&v_minutes_65,arg(args,1));
{
let v_next_66=Cell::new(U);
if c.truth({let left={let left=B(!c.truth(c.method(c.global("Number"),S("isInteger"),&[v_minutes_65.get()])?));if !c.truth(left){B(c.cmp(v_minutes_65.get(),D(0.0))<0.0)}else{left}};if !c.truth(left){B(c.cmp(v_minutes_65.get(),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_SLEEP_MAX_MINUTES")?)>0.0)}else{left}}){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("Auto-sleep must be off (0) or "),D(1.0),S("-"),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_SLEEP_MAX_MINUTES")?,S(" whole minutes, got "),v_minutes_65.get(),S(".")])])?);
}}
store(&v_next_66,c.call(c.load("m_leobog_onboard",super::m_leobog_onboard::init,"mutableCopy")?,U,&[v_payload_64.get()])?);
let _={let obj=v_next_66.get();let key=c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_SLEEP_MINUTES_OFFSET")?;c.set(obj,key,v_minutes_65.get())?};
return Ok(v_next_66.get());
}
Ok(U)
}
// callback @ 47
fn v_callback_67(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_68=Cell::new(U);
let v_offset_69=Cell::new(U);
store(&v_payload_68,arg(args,0));
store(&v_offset_69,arg(args,1));
Ok(c.add(D(c.num(D((c.int(c.get(v_payload_68.get(),v_offset_69.get())?)|c.int(D((c.int(c.get(v_payload_68.get(),c.add(v_offset_69.get(),D(1.0)))?)<<(c.int(D(8.0))&31))as f64)))as f64))*c.num(D(100.0))),D(100.0)))
}
// callback @ 49
fn v_callback_70(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_71=Cell::new(U);
let v_offset_72=Cell::new(U);
let v_dpi_73=Cell::new(U);
store(&v_payload_71,arg(args,0));
store(&v_offset_72,arg(args,1));
store(&v_dpi_73,arg(args,2));
{
let v_encoded_74=Cell::new(U);
store(&v_encoded_74,D(c.num(D(c.num(v_dpi_73.get())/c.num(D(100.0))))-c.num(D(1.0))));
let _={let obj=v_payload_71.get();let key=v_offset_72.get();c.set(obj,key,D((c.int(v_encoded_74.get())&c.int(D(255.0)))as f64))?};
let _={let obj=v_payload_71.get();let key=c.add(v_offset_72.get(),D(1.0));c.set(obj,key,D((c.int(D((c.int(v_encoded_74.get())>>(c.int(D(8.0))&31))as f64))&c.int(D(255.0)))as f64))?};
}
Ok(U)
}
// callback @ 122
fn v_callback_75(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_payload_76=Cell::new(U);
store(&v_payload_76,arg(args,0));
{

if c.truth(B(c.cmp(c.get(v_payload_76.get(),S("length"))?,c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?)<0.0)){{

return Err(c.new_(c.global("RangeError"),&[c.concat(&[S("The onboard block is "),c.get(v_payload_76.get(),S("length"))?,S(" bytes, not "),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?,S(".")])])?);
}}
return Ok(c.method(v_payload_76.get(),S("slice"),&[D(0.0),c.load("m_leobog_onboard",super::m_leobog_onboard::init,"LEOBOG_GM3_ONBOARD_LENGTH")?])?);
}
Ok(U)
}
