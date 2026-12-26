// Paste as `code` in one use_figma call. Reads only, changes nothing. Set the frame id first.
const root=await figma.getNodeByIdAsync("207:18815");
const P='blendMode bottomLeftRadius bottomRightRadius characters boundVariables clipsContent cornerRadius counterAxisAlignContent counterAxisAlignItems counterAxisSpacing dashPattern strokeCap strokeJoin strokeMiterLimit effects fills fontName fontSize fontWeight height isMask maskType itemReverseZIndex itemSpacing layoutMode layoutPositioning layoutSizingHorizontal layoutSizingVertical layoutWrap letterSpacing lineHeight maxLines opacity paddingBottom paddingLeft paddingRight paddingTop primaryAxisAlignItems rotation scaleFactor strokes strokesIncludedInLayout textAlignHorizontal textAlignVertical textAutoResize textCase textTruncation topLeftRadius topRightRadius visible width x y strokeWeight strokeTopWeight strokeBottomWeight strokeLeftWeight strokeRightWeight strokeAlign layoutAlign relativeTransform absoluteTransform minWidth maxWidth minHeight maxHeight'.split(' ');
const SEG='fontName fontSize fontWeight fontStyle fills textCase letterSpacing lineHeight textDecoration hyperlink openTypeFeatures'.split(' ');
const enc=v=>v===figma.mixed||typeof v==='symbol'?{$source:'mixed'}:v===undefined?{$source:'unavailable'}:typeof v==='number'?(Number.isFinite(v)?v:{$source:String(v)}):v===null||typeof v!=='object'?v:Array.isArray(v)?v.map(enc):Object.fromEntries(Object.entries(v).filter(e=>typeof e[1]!=='function').map(([k,x])=>[k,enc(x)]));
const base={},svgs=[],hashes=new Set();
const walk=async n=>{const p={};for(const k of P)if(k in n){try{p[k]=enc(n[k])}catch(e){}}
for(const f of (Array.isArray(p.fills)?p.fills:[]))if(f.imageHash&&f.visible!==false)hashes.add(f.imageHash);
const b=base[n.type];let d=p,gone;if(!b)base[n.type]=p,d={};else{d={};for(const k in p)if(JSON.stringify(p[k])!==JSON.stringify(b[k]))d[k]=p[k];gone=Object.keys(b).filter(k=>!(k in p))}
const o={i:n.id,n:n.name,t:n.type,d};if(gone&&gone.length)o.g=gone;
if(n.type==='TEXT')o.s=enc(n.getStyledTextSegments(SEG));
if(/VECTOR|BOOLEAN|ELLIPSE|POLYGON|STAR|LINE/.test(n.type)){let s=await n.exportAsync({format:'SVG_STRING'});let q=svgs.indexOf(s);if(q<0)q=svgs.push(s)-1;o.v=q}
else if('children' in n){o.c=[];for(const c of n.children)if(c.visible)o.c.push(await walk(c))}return o};
const tree=await walk(root),images={};
for(const h of hashes){const m=figma.getImageByHash(h);if(m){const z=await m.getSizeAsync();images[h]={w:z.width,h:z.height,b:figma.base64Encode(await m.getBytesAsync())}}}
return JSON.stringify({f:1,base,svgs,images,tree});
