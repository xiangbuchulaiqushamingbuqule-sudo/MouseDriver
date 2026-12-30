// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.
// drivers/endgame/stale-handle.js
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
c.define("m_drivers_endgame_stale_handle","isStaleHandleError",c.func(v_isStaleHandleError_1,false,None,&[]));
Ok(U)
}
// isStaleHandleError @ 8
fn v_isStaleHandleError_1(c:&Ctx, this:V, args:&[V], caps:&[V])->R{

let v_error_2=Cell::new(U);
store(&v_error_2,arg(args,0));
{
let v_name_3=Cell::new(U);
store(&v_name_3,'v_opt_4: {c.get({let optional=v_error_2.get();if optional.nil(){break 'v_opt_4 U;}optional},S("name"))?});
return Ok({let left=B(c.eq(v_name_3.get(),S("NetworkError")));if !c.truth(left){B(c.eq(v_name_3.get(),S("InvalidStateError")))}else{left}});
}
Ok(U)
}
