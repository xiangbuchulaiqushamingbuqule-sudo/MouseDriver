// Development only. Translate OpenMouse into native Rust functions.
// No parser, bytecode, source program, or JS library is used by the application.
import fs from 'node:fs';
import path from 'node:path';
import {pathToFileURL} from 'node:url';
import {createRequire} from 'node:module';
const {parse}=createRequire(import.meta.url)('acorn');
const root=path.resolve(process.argv[2]),dist=path.join(root,'dist');
const pkg=JSON.parse(fs.readFileSync(path.join(root,'package.json')));
if(pkg.version!=='0.92.0'||pkg.name!=='@openmouse/protocol')throw Error('Expected @openmouse/protocol 0.92.0');
const out='protocol/src/translated';
fs.mkdirSync(out,{recursive:true});
const mods=new Map(),builtins=new Set(),calls=new Set();
const q=s=>JSON.stringify(String(s)).replace(/\\u([0-9a-f]{4})/g,'\\u{$1}');
const clean=s=>s.replace(/[^A-Za-z0-9_]/g,'_');
const names=p=>!p?[]:p.type==='Identifier'?[p.name]:p.type==='AssignmentPattern'?names(p.left):p.type==='RestElement'?names(p.argument):p.type==='ObjectPattern'?p.properties.flatMap(x=>names(x.value??x)):p.elements.flatMap(names);
const defined=d=>d?.type==='VariableDeclaration'?d.declarations.flatMap(x=>names(x.id)):['ClassDeclaration','FunctionDeclaration'].includes(d?.type)?[d.id.name]:[];
// Retain the send barrier in drivers that start multiple reads before
// awaiting the first reply. The generated Rust continuation is scheduled
// on the device's existing completion queue. Everything stays on one worker.
function lower(file, text) {
 const edit=(from,to)=>{
  if(!text.includes(from))throw Error('Stale protocol adaptation in '+file+': '+from);
  text=text.replace(from,()=>to);
 };
 // Lower a single await inside a named method to a continuation. Work before
 // the await remains in the caller, where it can start the rest of the batch.
 function split(method,statement,call,param,opener=false) {
  const at=text.indexOf('    async '+method+'(');
  const end=text.indexOf('\n    }',at);
  const old=text.slice(at,end);
  if(at<0||end<0||!old.includes(statement))throw Error('Missing '+method+' in '+file);
  let code=old.replace(statement,()=>`return ${call}.then(async (${param}) => {`)+'\n        });';
  if(opener)code=code.replace('await this.open();','return this.open().then(() => {')+'\n        });';
  edit(old,code);
 }
 if(file==='drivers/hyperx/hid.js'){
  const call='this.device.sendReport(0, buf)';
  split('sendQuery','await '+call+';',call,'',true);
  for(const [method,command] of Object.entries({getHardwareInfo:'GET_HARDWARE_INFO',getDpiSettings:'GET_DPI',getBattery:'GET_BATTERY',getConnection:'GET_CONNECTION'})){
   const query=`this.sendQuery(CMD.${command})`;
   split(method,'const resp = await '+query+';',query,'resp');
  }
 }
 if(file==='drivers/fantech/hid.js'){
  const call='this.device.sendFeatureReport(FANTECH_REPORT_ID, buf)';
  split('sendCommand','await '+call+';',call,'');
  for(const [method,query] of Object.entries({sendQuery:'this.sendCommand(cmd, ...payload)',getDpi:'this.sendQuery(CMD.GET_DPI, this.currentProfile)',getReportRate:'this.sendQuery(CMD.GET_REPORT_RATE)'}))
   split(method,'const resp = await '+query+';',query,'resp',method!=='sendQuery');
 }
 if(file==='drivers/angry-miao/am30-hid.js'){
  // A failed matrix read retries behind the firmware request that was
  // enqueued in the same allSettled batch. Defer the retry to that queue.
  const start=text.indexOf('    async getKeyMatrix(');
  const end=text.indexOf('\n    }',start);
  const old=text.slice(start,end);
  if(start<0 || !old.includes('reply[0] >= 0x80') || !old.includes('catch {'))throw Error('Unexpected AM30 matrix sequence');
  const validate=old.slice(old.indexOf('            if (reply[0]'),old.indexOf('            return reply;'));
  edit(old,`    async getKeyMatrix(profile = 0) {
        const read = () => this.command([AM30_CMD.GET_KEYMATRIX, profile], { echoes: false }).then(reply => {
${validate}            return reply;
        });
        return read().catch(() => read());`);
 }
 if(file==='drivers/ksnake/hid.js'){
  const start=text.indexOf('    async readValidated(');
  const end=text.indexOf('\n    }',start);
  if(start<0 || !text.slice(start,end).includes('attempt < 2'))throw Error('Unexpected K-snake retry count');
  edit(text.slice(start,end),`    async readValidated(read, valid) {
        const attempt = () => read().catch(() => null).then(value => value !== null && valid(value) ? value : null);
        return attempt().then(value => value ?? attempt());`);
 }
 if(file==='redragon/holtek.js'){
  // Up to 100 slots per read. Cache the immutable encoder output once,
  // preserving first-match ordering (several names can alias one chord).
  edit('    const decode = (value) => {','    let encodedOptions;\n    const decode = (value) => {');
  edit('const named = options.find((option) => same(encode(option)));',
       'encodedOptions ??= options.map(option => encode(option));\n        const named = options[encodedOptions.findIndex(same)];');
 }
 return text;
}
function source(file){
 if(mods.has(file))return mods.get(file);
 const text=lower(file,fs.readFileSync(path.join(dist,file),'utf8'));
 const ast=parse(text,{sourceType:'module',ecmaVersion:'latest',locations:true});
 const m={file,id:'m_'+clean(file.slice(0,-3)),text,body:[],decls:new Set(),imports:new Map(),exports:new Map(),star:[],code:[],serial:0,captured:new Set()};
 mods.set(file,m);
 const ref=s=>source(s.startsWith('.')?path.posix.join(path.posix.dirname(file),s):path.relative(dist,path.resolve(root,pkg.exports[s.replace(pkg.name,'.')].import)).replaceAll('\\','/'));
 for(let n of ast.body){
  const dep=n.source?ref(n.source.value):null;
  if(n.type==='ImportDeclaration'){for(const s of n.specifiers)m.imports.set(s.local.name,[dep,s.imported.name]);continue}
  if(n.type==='ExportAllDeclaration'){m.star.push(dep);continue}
  if(n.type==='ExportNamedDeclaration'){
   for(const s of n.specifiers)m.exports.set(s.exported.name,[dep??m,s.local.name]);
   if(!n.declaration)continue;
   n=n.declaration;for(const name of defined(n))m.exports.set(name,[m,name]);
  }
  for(const name of defined(n))m.decls.add(name);
  m.body.push(n);
 }
 return m;
}
function find(m,k,seen=new Set()){
 if(seen.has(m))return;
 seen.add(m);
 if(m.exports.has(k)){
  let [target,name]=m.exports.get(k);
  if(target===m&&m.decls.has(name))return [m,name];
  if(target===m&&m.imports.has(name))[target,name]=m.imports.get(name);
  return find(target,name,seen);
 }
 for(const target of m.star){const a=find(target,k,seen);if(a)return a}
}
function globalName(m,k){
 if(k==='undefined')return 'U';
 if(k==='NaN')return 'D(f64::NAN)';
 if(k==='Infinity')return 'D(f64::INFINITY)';
 let t=m,n=k;
 if(m.imports.has(k)){
  const imported=find(...m.imports.get(k));
  if(!imported)throw Error('unresolved '+m.file+' '+k);
  [t,n]=imported;
 }else if(!m.decls.has(k)){
  builtins.add(k);
  return `c.global(${q(k)})`;
 }
 return `c.load(${q(t.id)},super::${t.id}::init,${q(n)})?`;
}
function plain(n){
 if(n.type==='Literal'&&!n.regex)return n.value;
 if(n.type==='ArrayExpression')return n.elements.map(plain);
 if(n.type==='ObjectExpression')return Object.fromEntries(n.properties.map(p=>{
  if(p.type!=='Property'||p.computed)throw 0;
  return [p.key.name??p.key.value,plain(p.value)]
 }));
 throw 0;
}
class Scope{
 constructor(m,outer=null,fn=false){
  this.m=m;this.outer=outer;this.vars=new Map();this.fn=fn||!outer?this:outer.fn;
  this.caps=new Map();this.ctrl=fn?[]:[...outer?.ctrl??[]];
  this.tries=fn?0:outer?.tries??0;
  this.className=outer?.className;
 }
 unique(name='v'){return 'v_'+clean(name)+'_'+(++this.m.serial)}
 declare(name){
  if(!this.outer)return;
  const id=this.unique(name);
  this.vars.set(name,{id,fn:this.fn});
 }
 start(){
  return [...this.vars.values()].map(v=>`let ${v.id}=c.slot(U);`).join('\n')
 }
 local(name){
  const v=this.vars.get(name)??this.outer?.local(name);
  if(v&&v.fn!==this.fn){this.fn.caps.set(v.id,v);this.m.captured.add(v.id)}
  return v
 }
 read(name){
  let v=this.local(name);
  return !v?globalName(this.m,name):`c.val(${v.id})`;
 }
 write(name,rhs){
  let v=this.local(name);
  if(!v){
   if(!this.m.decls.has(name))throw Error('unknown target '+name);
   return `c.define(${q(this.m.id)},${q(name)},${rhs})`;
  }
  return `c.assign(${v.id},${rhs})`;
 }
 fail(n){throw Error(this.m.file+':'+n.loc.start.line+' '+n.type+' '+this.m.text.slice(n.start,n.end).slice(0,120))}
 key(n){return n.computed?this.e(n.property??n.key):`S(${q((n.property??n.key).name??n.key.value)})`}
 args(nodes){
  if(!nodes.some(n=>n?.type==='SpreadElement'))return `&[${nodes.map(n=>this.e(n)).join(',')}]`;
  const a=this.unique();
  return `&{let mut ${a}=Vec::new();${nodes.map(n=>n?.type==='SpreadElement'?`${a}.extend(c.items(${this.e(n.argument)})?);`:`${a}.push(${this.e(n)});`).join('')}${a}}`;
 }
 destruct(p,rhs){
  if(!p)return '';
  if(p.type==='Identifier')return this.write(p.name,rhs)+';';
  const id=this.unique();
  const head=`let ${id}=${rhs};`;
  if(p.type==='AssignmentPattern')return head+this.destruct(p.left,`if ${id}.undef(){${this.e(p.right)}}else{${id}}`);
  if(p.type==='ArrayPattern')return head+p.elements.map((x,i)=>x?.type==='RestElement'?this.destruct(x.argument,`c.rest(${id},${i})?`):this.destruct(x,`c.get(${id},D(${i}.0))?`)).join('');
  if(p.type==='ObjectPattern')return head+p.properties.map(x=>x.type==='RestElement'?this.destruct(x.argument,`c.except(${id},&[${p.properties.filter(y=>y!==x).map(y=>this.key(y))}])?`):this.destruct(x.value,`c.get(${id},${this.key(x)})?`)).join('');
  if(p.type==='MemberExpression')return `c.set(${this.e(p.object)},${this.key(p)},${rhs})?;`;
  this.fail(p)
 }
 func(n,name='callback',className){
  const fn=new Scope(this.m,this,true);
  if(className)fn.className=className;
  const id=this.unique(name);
  for(const p of n.params)for(const k of names(p))fn.declare(k);
  const params=n.params.map((p,i)=>p.type==='RestElement'?fn.destruct(p.argument,`c.list(args.get(${i}..).unwrap_or_default())`):fn.destruct(p,`arg(args,${i})`)).join('\n');
  const body=n.body.type==='BlockStatement'?fn.block(n.body.body)+'\nOk(U)':`Ok(${fn.e(n.body)})`;
  let caps=[...fn.caps.keys()];
  this.m.code.push(`// ${name} @ ${n.loc?.start.line??0}
fn ${id}(c:&Ctx, this:V, args:&[V], caps:&[V])->R{
${caps.map((x,i)=>`let ${x}=caps[${i}];`).join('\n')}
${fn.start()}
${params}
${body}
}`);
  const lex=n.type==='ArrowFunctionExpression'?'Some(this)':'None';
  return `c.func(${id},${!!n.async},${lex},&[${caps}])`;
 }
 klass(n){
  const k=n.id.name,base=n.superClass?this.e(n.superClass):'U',methods=[],fields=[],statics=[];
  let ctor='U';
  for(const x of n.body.body){
   if(x.computed)this.fail(x);
   const name=x.key.name??x.key.value;
   if(x.type==='PropertyDefinition'){
    if(x.static)statics.push(`c.set(class,S(${q(name)}),${this.e(x.value)})?;`);
    else fields.push({type:'ExpressionStatement',expression:{type:'AssignmentExpression',operator:'=',left:{type:'MemberExpression',object:{type:'ThisExpression'},property:x.key},right:x.value??{type:'Identifier',name:'undefined'}}});
   }else{
    const f=this.func(x.value,k+'_'+name,k);
    if(x.kind==='constructor')ctor=f;
    else methods.push(`(${x.static},${x.kind==='get'},${q(name)},${f})`);
   }
  }
  const init=fields.length?this.func({params:[],body:{type:'BlockStatement',body:fields}},k+'_fields',k):'U';
  const rhs=`{let class=c.class(${q(k)},${base},${init},${ctor},&[${methods.join(',\n')}]);${statics.join('')}class}`;
  return this.write(k,rhs)+';'
 }

 binary(op,a,b){
  const compare={'===':'eq','!==':'eq','==':'loose','!=':'loose','instanceof':'is_a','in':'has'};
  if(compare[op])return `B(${op[0]==='!'?'!':''}c.${compare[op]}(${a},${b}))`;
  if(op==='+')return `c.add(${a},${b})`;
  if(['<','>','>=','<='].includes(op))return `B(c.cmp(${a},${b})${op}0.0)`;
  if(['*','-','/','%'].includes(op))return `D(c.num(${a})${op}c.num(${b}))`;
  if(op==='**')return `D(c.num(${a}).powf(c.num(${b})))`;
  if(['&','|','^'].includes(op))return `D((c.int(${a})${op}c.int(${b}))as f64)`;
  if(op==='>>>')return `D(((c.int(${a})as u32)>>(c.int(${b})&31))as f64)`;
  if(op==='>>'||op==='<<')return `D((c.int(${a})${op}(c.int(${b})&31))as f64)`;
  if(['&&','||','??'].includes(op)){
   let test={'&&':'c.truth(left)','||':'!c.truth(left)','??':'left.nil()'}[op];
   return `{let left=${a};if ${test}{${b}}else{left}}`;
  }
  throw Error('operator '+op)
 }
 mutate(n){
  const p=n.left??n.argument,update=n.type==='UpdateExpression',op=n.operator.slice(0,-1);
  const rhs=update?'D(1.0)':this.e(n.right);
  if(['ArrayPattern','ObjectPattern'].includes(p.type))return `{let val=${rhs};${this.destruct(p,'val')}val}`;
  const member=p.type==='MemberExpression';
  const obj=member?`let obj=${this.e(p.object)};let key=${this.key(p)};`:'';
  const read=member?'c.get(obj,key)?':this.read(p.name);
  const wr=v=>member?`c.set(obj,key,${v})?`:this.write(p.name,v);
  if(!op)return `{${obj}${wr(rhs)}}`;
  const val=this.binary(op,'old',rhs);
  return `{${obj}let old=${read};let new=${val};${wr('new')};${update&&!n.prefix?'old':'new'}}`;
 }
 e(n,opt){
  if(!n)return 'U';
  const x=a=>this.e(a);
  const guard=(a,k)=>n.optional?`{let optional=${a};if optional.nil(){break '${k} U;}optional}`:a;
  switch(n.type){
   case 'Identifier':return this.read(n.name);
   case 'MetaProperty':return 'c.get(this,S("constructor"))?';
   case 'ThisExpression':return 'this';
   case 'Literal':
    if(n.regex)return `c.pattern(${q(n.regex.pattern)},${q(n.regex.flags)})`;
    if(n.value===null)return 'Null';
    if(typeof n.value==='number')return `D(${Number.isInteger(n.value)&&n.value<1e16?n.value+'.0':n.value})`;
    if(typeof n.value==='boolean')return `B(${n.value})`;
    return `S(${q(n.value)})`;
   case 'ArrowFunctionExpression':case 'FunctionExpression':return this.func(n,n.id?.name);
   case 'ArrayExpression':case 'ObjectExpression':{
    if(n.end-n.start>280){
     try{return `c.literal(${q(JSON.stringify(plain(n)))})?`}catch{}
    }
    if(n.type==='ArrayExpression')return `c.list(${this.args(n.elements)})`;
    if(!n.properties.some(p=>p.type==='SpreadElement'))return `c.obj(&[${n.properties.map(p=>`(${this.key(p)},${x(p.value)})`).join(',\n')}])`;
    const id=this.unique('obj');
    return `{let ${id}=c.obj(&[]);${n.properties.map(p=>p.type==='SpreadElement'?`c.copy(${id},${x(p.argument)})?;`:`c.set(${id},${this.key(p)},${x(p.value)})?;`).join('\n')}${id}}`;
   }
   case 'TemplateLiteral':return `c.concat(&[${n.quasis.map((t,i)=>`S(${q(t.value.cooked)})`+(i<n.expressions.length?','+x(n.expressions[i]):'')).join(',')}])`;
   case 'LogicalExpression':case 'BinaryExpression':return this.binary(n.operator,x(n.left),x(n.right));
   case 'ConditionalExpression':return `{if c.truth(${x(n.test)}){${x(n.consequent)}}else{${x(n.alternate)}}}`;
   case 'UnaryExpression':{
    const a=x(n.argument);
    switch(n.operator){
     case '!':return `B(!c.truth(${a}))`;
     case '~':return `D((!c.int(${a}))as f64)`;
     case '-':return `D(-c.num(${a}))`;
     case '+':return `D(c.num(${a}))`;
     case 'typeof':return `S(c.typeof_(${a}))`;
     case 'void':return `{let _=${a};U}`;
     case 'delete':return `c.delete(${x(n.argument.object)},${this.key(n.argument)})`;
    }break
   }
   case 'ChainExpression':{const label=this.unique('opt');return `'${label}: {${this.e(n.expression,label)}}`}
   case 'MemberExpression':{
    if(n.object.name==='globalThis'&&n.property.name==='OrbitalHostProtocol')return globalName(mods.get('drivers/orbital/host-protocol.js'),'OrbitalHostProtocol');
    if(n.object.type==='Super')return `c.super_get(${this.read(this.className)},this,${this.key(n)})?`;
    return `c.get(${guard(this.e(n.object,opt),opt)},${this.key(n)})?`;
   }
   case 'CallExpression':{
    const f=n.callee,args=this.args(n.arguments);
    if(f.type==='Super')return `c.base(${this.read(this.className)},this,${args})?`;
    if(f.type==='MemberExpression'){
     if(!f.computed)calls.add(f.property.name);
     if(f.object.type==='Super')return `c.call(${this.e(f,opt)},this,${args})?`;
     const obj=this.e(f.object,opt);
     if(n.optional)return `{let recv=${f.optional?`{let rc=${obj};if rc.nil(){break '${opt} U;}rc}`:obj};let meth=${guard(`c.get(recv,${this.key(f)})?`,opt)};c.call(meth,recv,${args})?}`;
     if(f.optional)return `{let recv=${obj};if recv.nil(){break '${opt} U;}c.method(recv,${this.key(f)},${args})?}`;
     return `c.method(${obj},${this.key(f)},${args})?`;
    }
    return `c.call(${guard(this.e(f,opt),opt)},U,${args})?`;
   }
   case 'NewExpression':return `c.new_(${x(n.callee)},${this.args(n.arguments)})?`;
   case 'AwaitExpression':return `c.wait(${x(n.argument)})?`;
   case 'AssignmentExpression':case 'UpdateExpression':return this.mutate(n);
  }
  this.fail(n)
 }

 block(body){
  const scope=new Scope(this.m,this);
  for(const n of body)for(const k of defined(n))scope.declare(k);
  const code=scope.stmts(body);return `{\n${scope.start()}\n${code}\n}`;
 }
 stmts(body){
  return [...body.filter(n=>n.type==='FunctionDeclaration'),...body.filter(n=>n.type!=='FunctionDeclaration')].map(n=>this.s(n)).join('\n');
 }
 transfer(what,value){
  if(what==='Return')return this.tries?`return Ok(Flow::Return(${value}));`:`return Ok(${value});`;
  const ctrl=this.ctrl.findLast(v=>what==='Break'||v.loop);
  if(!ctrl||ctrl.tries<this.tries)return `return Ok(Flow::${what});`;
  return what==='Break'?`break '${ctrl.label};`:`break '${ctrl.next};`;
 }
 s(n){
  const x=a=>this.e(a);
  switch(n.type){
   case 'VariableDeclaration':
    if(this.m.file==='drivers/utechsmart/hid.js'&&n.declarations[0].id.name==='BUTTON_OPTIONS')
     return this.write('BUTTON_OPTIONS',`c.new_(Built("Map"),&[c.literal(${q(JSON.stringify([...shortcuts]))})?])?`)+';';
    return n.declarations.map(d=>this.destruct(d.id,x(d.init))).join('\n');
   case 'ClassDeclaration':return this.klass(n);
   case 'FunctionDeclaration':return this.write(n.id.name,this.func(n,n.id.name))+';';
   case 'ExpressionStatement':if(n.expression.left?.object?.name==='globalThis'&&n.expression.left.property.name==='OrbitalHostProtocol')return '';return `let _=${x(n.expression)};`;
   case 'BlockStatement':return this.block(n.body);
   case 'IfStatement':return `if c.truth(${x(n.test)}){${this.s(n.consequent)}}`+(n.alternate?`else{${this.s(n.alternate)}}`:'');
   case 'ReturnStatement':return this.transfer('Return',x(n.argument));
   case 'ThrowStatement':return `return Err(${x(n.argument)});`;
   case 'BreakStatement':return this.transfer('Break');
   case 'ContinueStatement':return this.transfer('Continue');
   case 'WhileStatement':case 'ForStatement':case 'ForOfStatement':{
    const b=new Scope(this.m,this),label=this.unique('loop'),next=label+'_next';
    b.ctrl.push({loop:true,label,next,tries:b.tries});
    const init=n.init??n.left;
    for(const k of defined(init))b.declare(k);
    const of=n.type==='ForOfStatement';
    const head=of?`for elem in c.items(${x(n.right)})?`:`while ${n.test?`c.truth(${b.e(n.test)})`:'true'}`;
    const vars=of?b.destruct(n.left.declarations[0].id,'elem'):init?b.s(init):'';
    const code=b.s(n.body),update=n.update?`let _=${b.e(n.update)};`:'';
    return `{${of?'':b.start()+vars}'${label}: ${head}{c.step()?;${of?b.start()+vars:''}'${next}: {${code}}${update}}}`;
   }
   case 'SwitchStatement':{
    const b=new Scope(this.m,this),label=this.unique('switch');
    b.ctrl.push({loop:false,label,tries:b.tries});
    for(const arm of n.cases)for(const st of arm.consequent)for(const k of defined(st))b.declare(k);
    const cases=n.cases.map((arm,i)=>`if start<=${i} {${b.stmts(arm.consequent)}}`).join('\n');
    const idx=n.cases.findIndex(a=>!a.test);
    return `'${label}:{let disc=${x(n.discriminant)};let start=${n.cases.map((arm,i)=>arm.test?`if c.eq(disc,${x(arm.test)}){${i}}else `:'').join('')}{${idx<0?n.cases.length:idx}};${b.start()}${cases}}`;
   }
   case 'TryStatement':{
    const t=new Scope(this.m,this);t.tries++;
    const wrap=body=>`(||->Result<Flow,V>{${body}Ok(Flow::Next)})()`;
    let expr=wrap(t.s(n.block));
    if(n.handler){
     const p=n.handler.param;
     if(p)t.declare(p.name);
     const assign=p?t.destruct(p,'caught'):'';
     const code=t.s(n.handler.body);
     expr=`match ${expr}{Err(caught)=>${wrap(t.start()+assign+code)},other=>other}`;
    }
    const br=this.ctrl.length?this.transfer('Break'):this.tries?'return Ok(Flow::Break);':'unreachable!();';
    const cont=this.ctrl.some(v=>v.loop)?this.transfer('Continue'):this.tries?'return Ok(Flow::Continue);':'unreachable!();';
    return `{let result=${expr};${n.finalizer?this.s(n.finalizer):''}match result? {Flow::Next=>{},Flow::Return(v)=>{${this.transfer('Return','v')}},Flow::Break=>{${br}},Flow::Continue=>{${cont}}}}`;
   }
  }
  this.fail(n)
 }
}
const registry=source('drivers/registry.js');
const upstream=async file=>import(pathToFileURL(path.join(dist,file)));
const {DEVICE_DRIVERS}=await upstream('drivers/registry.js');
const {SUPPORTED_HID_FILTERS,VENDOR_ID}=await upstream('drivers/vendors.js');
// Resolve the expensive static shortcut table ahead of time. Constructing it on
// the HID worker would allocate millions of short-lived values during discovery.
const utech=await upstream('utechsmart/venus.js');
const keys=await upstream('redragon/keys.js');
const shortcuts=new Map(utech.UTECHSMART_VENUS_BUTTON_ACTIONS.map(([name])=>[name,{kind:'action',name}]));
for(const [,usage] of [...keys.KEY_USAGES,...keys.NUMPAD_USAGES]){
 for(let modifiers=0;modifiers<=15;modifiers++){
  const item=modifiers?{kind:'combo',modifiers,usage}:{kind:'key',usage};
  shortcuts.set(utech.utechsmartVenusButtonActionName(item),item);
 }
}
function trimVendors(m){
 // Preserve only the vendor definitions reachable from the client imports.
 const needed=new Set();
 for(const x of mods.values())for(const [dep,k]of x.imports.values())if(dep===m)needed.add(k);
 let last=0;
 while(last!==needed.size){
  last=needed.size;
  for(const n of m.body)if(defined(n).some(s=>needed.has(s))){
   for(const word of m.text.slice(n.start,n.end).match(/\b\w+\b/g))if(m.decls.has(word))needed.add(word);
  }
 }
 m.body=m.body.filter(n=>defined(n).some(s=>needed.has(s)));
}
function nativeLocals(file,m){
 // Only bindings that escape into callbacks need session lifetime. All other
 // temporaries stay on the Rust stack, including tight packet-processing loops.
 return file.replace(/let (v_\w+)=c\.slot\(U\);/g,(s,x)=>m.captured.has(x)?s:'let '+x+'=Cell::new(U);')
  .replace(/c\.val\((v_\w+)\)/g,(s,x)=>m.captured.has(x)?s:x+'.get()')
  .replace(/c\.assign\((v_\w+),/g,(s,x)=>m.captured.has(x)?s:'store(&'+x+',');
}
const header='// Native Rust port of @openmouse/protocol 0.92.0. AGPL-3.0-or-later. See tools/translate.mjs.\n';
const index=[header,'#![allow(unused, non_snake_case, unreachable_code, unused_assignments, unused_braces, while_true, clippy::all)]','use crate::*;'];
for(const m of [...mods.values()].sort((a,b)=>a.id.localeCompare(b.id,'en'))){
 const scope=new Scope(m);
 if(m.file==='drivers/vendors.js')trimVendors(m);
 if(m.file==='drivers/utechsmart/hid.js')m.body=m.body.filter(n=>n.type!=='ForOfStatement');
 const code=scope.stmts(m.body);
 const file=`${header}// ${m.file}
use crate::*;
pub(super) fn init(c:&Ctx)->R{
let this=U;
${code}
Ok(U)
}
${m.code.join('\n')}`;
 const output=out+'/'+m.id+'.rs';
 const rust=nativeLocals(file,m).trimEnd()+'\n';
 if(!fs.existsSync(output)||fs.readFileSync(output,'utf8')!==rust)fs.writeFileSync(output,rust);
 index.push('mod '+m.id+';');
}
index.push(`pub(crate) fn registry(c:&Ctx)->R{Ok(${globalName(registry,'DEVICE_DRIVERS').replace('super::','')})}`);
const vids=[...new Set([...SUPPORTED_HID_FILTERS.map(x=>x.vendorId),...Object.values(VENDOR_ID)])].filter(Number.isInteger).sort((a,b)=>a-b);
index.push(`pub const VENDORS:&[u16]=&[${vids.map(x=>'0x'+x.toString(16))}];`);
// For each known vendor, remove only predicates that reject using the VID
// alone. An access to any other property makes the result inconclusive. In
// particular, never use a list of sampled product IDs to exclude new mice.
function possibleForVendor(vendorId, driver) {
 let used=false,other=false;
 const stop=()=>{other=true;throw new Error('Needs other HID fields')};
 const device=new Proxy({},{
  get(_,key){if(key==='vendorId'){used=true;return vendorId}return stop()},
  has:stop,ownKeys:stop,getPrototypeOf:stop,getOwnPropertyDescriptor:stop
 });
 try {
  const result=driver.supports(device);
  return result!==false||!used||other;
 } catch {return true}
}
const groups=vids.map(vid=>DEVICE_DRIVERS.flatMap((driver,i)=>possibleForVendor(vid,driver)?[i]:[]));
index.push('pub(crate) const BY_VENDOR:&[&[usize]]=&[\n'+groups.map(group=>'&['+group.join(',')+'],').join('\n')+'\n];');
const ds=registry.body.find(n=>n.declarations?.[0].id.name==='DEVICE_DRIVERS').declarations[0].init.elements;
const entries=ds.map((d,i)=>{
 const ctor=d.properties.find(p=>p.key.name==='create').value;
 const cls=ctor.body?.callee?.name??ctor.body?.alternate?.callee?.name??ctor.name;
 const from=registry.imports.get(cls)[0].file;
 return [DEVICE_DRIVERS[i].brand,cls,from];
});
index.push(`pub const ENTRIES:&[(&str,&str,&str)]=&[${entries.map(a=>'('+a.map(q)+')').join(',\n')}];`);
fs.writeFileSync(out+'/mod.rs',index.join('\n')+'\n');
console.log(mods.size+' modules, '+entries.length+' registry entries, '+vids.length+' vendor IDs');
console.log('Globals',Array.from(builtins).sort().join(' '));
