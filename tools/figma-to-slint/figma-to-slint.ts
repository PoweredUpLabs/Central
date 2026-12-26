import fs from 'node:fs';import path from 'node:path';
import {convertCapture} from './src/preview/convert-capture';
const [,,input,outdir]=process.argv;
const cap=JSON.parse(fs.readFileSync(input,'utf8'));
const expand=(o:any):any=>{const p={...cap.base[o.t],...o.d};for(const k of o.g??[])delete p[k];
 const r:any={id:o.i,name:o.n,type:o.t,properties:p,errors:[]};if(o.s)r.segments={value:o.s};
 if(o.v!==undefined)r.exports={svg:{value:cap.svgs[o.v]}};if(o.c)r.children=o.c.map(expand);return r};
const images:any={};for(const [h,i] of Object.entries<any>(cap.images))images[h]={value:{bytes:[...Buffer.from(i.b,'base64')],width:i.w,height:i.h}};
const source={sourceVersion:1,root:expand(cap.tree),exportScale:1,pngEnabled:false,images};
const r:any=await convertCapture({type:'preview-capture',revision:1,captureJson:JSON.stringify(source)} as any);
for(const d of r.diagnostics??r.warnings??[])console.log(d.severity,d.code,d.nodeName??'',d.message);
if(!r.exportPackage){process.exitCode=1}else{fs.mkdirSync(outdir,{recursive:true});
 fs.writeFileSync(path.join(outdir,'main.slint'),r.exportPackage.source);
 for(const f of r.exportPackage.files){const q=path.join(outdir,f.path);fs.mkdirSync(path.dirname(q),{recursive:true});fs.writeFileSync(q,f.encoding==='base64'?Buffer.from(f.data,'base64'):f.data)}
 console.log('wrote',outdir,r.exportPackage.files.map((f:any)=>f.path).join(' '))}
