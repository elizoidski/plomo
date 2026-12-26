// Draws what the Rust module puts in its buffers. WebGL2: detailed materials, shadows, HDR, bloom, weather, particles.
// The models and textures come from the Blender scripts in art/; see art/build.py.
'use strict';
window.Render = (() => {
  const HEAD = `#version 300 es
precision highp float; precision highp int; precision highp sampler2DShadow; precision highp sampler2DArray;
uniform vec4 u[90];
#define VP mat4(u[0],u[1],u[2],u[3])
#define LVP mat4(u[4],u[5],u[6],u[7])
#define EYE u[8].xyz
#define TIME u[8].w
#define SUN u[9].xyz
#define SUNC u[10].rgb
#define NIGHT u[10].w
#define SKY u[11].rgb
#define MAPID u[11].w
#define GND u[12].rgb
#define FOG u[13]
#define WATER u[14]
#define RIGHT u[16].xyz
#define UP u[17].xyz
#define SNOW u[42].x
#define WET u[42].y
#define LIQUID u[42].z
#define WEATHER u[43].x
#define STORM u[43].y
float h2(vec2 p){p=fract(p*vec2(123.34,345.45));p+=dot(p,p+34.345);return fract(p.x*p.y);}
float vn(vec2 p){vec2 i=floor(p),f=fract(p);f=f*f*(3.-2.*f);return mix(mix(h2(i),h2(i+vec2(1,0)),f.x),mix(h2(i+vec2(0,1)),h2(i+vec2(1,1)),f.x),f.y);}
`;
  // What light does, shared by models, ground and water.
  const LIGHT = `
uniform sampler2DShadow sm; uniform float useShadow,direct;
float shade(vec3 p,vec3 n){
  if(useShadow<.5) return 1.;
  vec4 l=LVP*vec4(p+n*.07,1.); vec3 s=l.xyz*.5+.5;
  if(any(lessThan(s.xy,vec2(.002)))||any(greaterThan(s.xy,vec2(.998)))) return 1.;
  float b=.0007+.0013*(1.-max(dot(n,SUN),0.)),r=0.; vec2 e=vec2(1./2048.); float a=h2(gl_FragCoord.xy)*6.28; mat2 m=mat2(cos(a),sin(a),-sin(a),cos(a));
  for(int i=0;i<5;i++){ vec2 d=i==0?vec2(0.):m*vec2(i<3?float(i*2-3):0.,i<3?0.:float(i*2-7))*1.25; r+=texture(sm,vec3(s.xy+d*e,s.z-b)); }
  vec2 f=smoothstep(.42,.5,abs(s.xy-.5)); return mix(r*.2,1.,max(f.x,f.y));
}
vec3 sky(vec3 d,float r){
  float k=smoothstep(-.35-r*.5,.3+r*.5,d.y); vec3 hor=mix(FOG.rgb,SKY*1.5,.45);
  vec3 c=mix(GND*1.1,mix(hor,SKY*1.45,smoothstep(0.,.75,d.y)),k);
  // Soft cloud shapes give metal and glass something to reflect.
  if(r<.6) c*=1.+(1.-r*1.6)*(.55*smoothstep(.35,.7,vn(d.xz/(abs(d.y)+.35)*2.2))-.18)*k;
  return c;
}
vec3 light(vec3 p,vec3 n,vec3 v,vec3 base,float r,float metal,float ao,float wrap,float sh){
  vec3 f0=mix(vec3(.04),base,metal),dif=base*(1.-metal); float nv=max(dot(n,v),.02),nl=dot(n,SUN);
  float dl=max(nl*(1.-wrap)+wrap,0.); nl=max(nl,0.);
  vec3 h=normalize(SUN+v); float nh=max(dot(n,h),0.),a=r*r,d=nh*nh*(a*a-1.)+1.; float D=a*a/(3.1416*d*d+1e-5);
  float k=(r+1.)*(r+1.)*.125,G=1./((nl*(1.-k)+k)*(nv*(1.-k)+k)*4.); vec3 F=f0+(1.-f0)*pow(1.-max(dot(h,v),0.),5.);
  vec3 c=SUNC*sh*(dif*dl+F*min(D*G,12.)*nl*2.);
  vec3 amb=mix(GND,SKY,n.y*.5+.5)*ao; c+=dif*amb;
  vec4 q=r*vec4(-1.,-.0275,-.572,.022)+vec4(1.,.0425,1.04,-.04); float x=min(q.x*q.x,exp2(-9.28*nv))*q.x+q.y; vec2 ab=vec2(-1.04,1.04)*x+q.zw;
  c+=sky(reflect(-v,n),r)*(f0*ab.x+ab.y)*mix(ao,1.,.25);
  for(int i=0;i<12;i++){ vec4 L=u[18+i*2]; vec3 e=L.xyz-p; float w=dot(e,e)/(L.w*L.w); if(w<1.){ float t=(1.-w)*(1.-w)/(1.+dot(e,e)*.25); e=normalize(e);
    vec3 lc=u[19+i*2].rgb*t; c+=lc*dif*(max(dot(n,e),0.)*.8+.2); c+=lc*f0*pow(max(dot(n,normalize(e+v)),0.),2./(a*a+.002))*.35/(a+.05); } }
  return c;
}
vec3 fog(vec3 c,vec3 p,vec3 v){
  float w=FOG.w*(1.+STORM*.7); if(w<=0.) return c;
  float d=max(length(EYE-p)-40.*(1.-STORM*.35),0.)*w,f=1.-exp(-d*d*1.4); vec3 fc=FOG.rgb+SUNC*.12*pow(max(dot(-v,SUN),0.),6.); return mix(c,fc,clamp(f,0.,.96)); }
vec3 last(vec3 c){ if(direct>.5){ c*=u[42].w; c=c*(2.51*c+.03)/(c*(2.43*c+.59)+.14); c=pow(clamp(c,0.,1.),vec3(.4545)); c=mix(c,c*c*(3.-2.*c),.3); } return clamp(c,0.,40.); }
`;
  const MESH_VS = HEAD + `
layout(location=0) in vec3 p; layout(location=1) in uint mt; layout(location=2) in vec3 n; layout(location=3) in float wear; layout(location=4) in vec4 c; layout(location=5) in vec2 uv; layout(location=6) in uvec4 bw;
layout(location=7) in vec4 r0; layout(location=8) in vec4 r1; layout(location=9) in vec4 r2; layout(location=10) in vec4 t; layout(location=11) in vec4 an;
uniform float shadowPass,half_,skin; uniform highp sampler2D bones;
out vec3 wp; out vec3 lp; out vec3 ln; out vec4 vc; out vec4 vt; out vec3 vu; out mat3 rot; flat out uint vm;
mat3x4 bone(uint b,float f){ int x=int(b)*3,y=int(f+.5); return mat3x4(texelFetch(bones,ivec2(x,y),0),texelFetch(bones,ivec2(x+1,y),0),texelFetch(bones,ivec2(x+2,y),0)); }
void main(){
  vec3 q=p*half_; lp=q; ln=n; vec4 a=vec4(q,1.); mat3 R=mat3(r0.x,r1.x,r2.x,r0.y,r1.y,r2.y,r0.z,r1.z,r2.z);
  if(skin>.5){ float w=float(bw.z)/max(float(bw.z+bw.w),1.);
    mat3x4 A=bone(bw.x,an.x)*w+bone(bw.y,an.x)*(1.-w),B=bone(bw.x,an.y)*w+bone(bw.y,an.y)*(1.-w),M=A*(1.-an.z)+B*an.z;
    a=vec4(a*M,1.); R=R*transpose(mat3(M[0].xyz,M[1].xyz,M[2].xyz)); }
  vec3 w=vec3(dot(r0,a),dot(r1,a),dot(r2,a)); uint id=mt&63u;
  if((mt&128u)!=0u){ float k=max(a.y,0.); k=min(k*k*.02+k*.03,.4)*(1.+STORM*1.5+WET*.4);
    float g=TIME*(1.7+STORM*2.)+w.x*.35+w.z*.27; w.xz+=vec2(sin(g)+.4*sin(g*2.7),cos(g*.8))*k*.6; }
  if(id==42u){ float g=TIME*5.+w.x*2.+w.y; w.xz+=vec2(cos(g),sin(g*1.1))*.05*min(abs(q.x)+abs(q.z),1.); }
  wp=w; vc=vec4(pow(c.rgb,vec3(2.2)),c.a); if((mt&64u)!=0u) vc.rgb*=t.rgb; vt=vec4(t.rgb,t.a); vu=vec3(uv,wear); vm=id; rot=R;
  gl_Position=(shadowPass>.5?LVP:VP)*vec4(w,1.);
}`;
  const MESH_FS = HEAD + LIGHT + `
in vec3 wp; in vec3 lp; in vec3 ln; in vec4 vc; in vec4 vt; in vec3 vu; in mat3 rot; flat in uint vm; out vec4 o;
uniform vec4 ma[46],mb[46]; uniform sampler2DArray detail,rough; uniform sampler2D leaves; uniform float hq,skin;
void main(){
  int m=int(vm); vec4 A=ma[m],B=mb[m]; vec3 a=vc.rgb,l=normalize(ln+vec3(1e-6)); float ao=vc.a,alpha=1.;
  if(m==41){ vec4 q=texture(leaves,vu.xy); if(q.a<.42) discard; if(abs(dot(normalize(cross(dFdx(wp),dFdy(wp))),normalize(EYE-wp)))<.13) discard; // a leaf seen from its edge is only a line
    ao=max(ao,.5); // thin cards that touch the ground bake to black on one side
    a*=q.rgb*q.rgb*2.0; a=mix(vec3(dot(a,vec3(.3,.6,.1))),a,.86); }
  // Box mapping: the surface pattern is laid on from the side each face looks at.
  vec3 s=lp*A.y,w=abs(l); float yr=A.x; vec3 bump=vec3(0.); float br=.5,ro=.5;
  { vec2 ux=vec2(s.z,-s.y),uy=s.xz,uz=vec2(s.x,-s.y); vec3 dx=dFdx(s),dy=dFdy(s);
    bool X=w.x>w.y&&w.x>w.z,Y=!X&&w.y>w.z;
    vec2 q=X?ux:Y?uy:uz,gx=X?vec2(dx.z,-dx.y):Y?dx.xz:vec2(dx.x,-dx.y),gy=X?vec2(dy.z,-dy.y):Y?dy.xz:vec2(dy.x,-dy.y);
    vec3 d=textureGrad(detail,vec3(q,yr),gx,gy).rgb; ro=textureGrad(rough,vec3(q,yr),gx,gy).r; vec2 k=d.xy*2.-1.; br=d.z;
    bump=X?vec3(0.,-k.y,k.x):Y?vec3(k.x,0.,k.y):vec3(k.x,-k.y,0.);
    if(hq>.5&&A.z>.25){ // Second side, blended in on rounded shapes so there is no seam.
      float big=X?w.x:Y?w.y:w.z,nx=X?max(w.y,w.z):Y?max(w.x,w.z):max(w.x,w.y),t=.5*smoothstep(.3,0.,big-nx);
      if(t>.01){ bool X2=w.x==nx,Y2=!X2&&w.y==nx; q=X2?ux:Y2?uy:uz; gx=X2?vec2(dx.z,-dx.y):Y2?dx.xz:vec2(dx.x,-dx.y); gy=X2?vec2(dy.z,-dy.y):Y2?dy.xz:vec2(dy.x,-dy.y);
        vec3 e=textureGrad(detail,vec3(q,yr),gx,gy).rgb; k=e.xy*2.-1.; br=mix(br,e.z,t); bump=mix(bump,X2?vec3(0.,-k.y,k.x):Y2?vec3(k.x,0.,k.y):vec3(k.x,-k.y,0.),t); } } }
  bool scr=vt.a>1.5&&vt.a<3.5;
  vec3 n=rot*(l+bump*A.z*1.15); float nn=length(n); n=nn>1e-6?n/nn:vec3(0.,1.,0.);
  vec3 v=normalize(EYE-wp),g=normalize(cross(dFdx(wp),dFdy(wp))); if(dot(g,v)<0.) g=-g; if(m==41){ n=normalize(vec3(n.x,abs(n.y)+.45,n.z)); } else if(dot(n,g)<-.02) n=-n; // leaves are lit from above on both sides
 
  a*=mix(1.,.45+1.1*br,A.w); float r=clamp(B.x*(.62+.76*ro),.05,1.),metal=B.y;
  // Paint worn off on edges, dirt gathered in corners.
  float e=smoothstep(.45,.8,vu.z*(.55+br*.9))*B.z*(vt.a>5.5?0.:1.); vec3 bare=metal>.4?a*1.7+.06:m<3?vec3(.30,.27,.24):a*1.45+.03; a=mix(a,bare,e*.75); if(m<3){ metal=mix(metal,.7,e*.8); r=mix(r,.45,e*.6); }
  float dirt=(1.-smoothstep(.25,.85,ao))*(skin>.5?.35:.6); a=mix(a,a*vec3(.42,.36,.30),dirt); r=mix(r,.95,dirt*.6);
  if(skin<.5&&m!=38&&m!=39&&m!=43&&!scr&&direct<.5){
    if(SNOW>.01&&m!=20){ float k=smoothstep(.45,.72,g.y*.35+n.y*.65+(vn(wp.xz*2.3)-.5)*.35)*SNOW*smoothstep(.3,.7,ao); a=mix(a,vec3(.86,.90,.97),k*.92); r=mix(r,.8,k); metal*=1.-k; }
    if(WET>.01){ a*=1.-WET*.28*(1.-metal); r=mix(r,r*.35+.04,WET*(.55+.45*g.y)); }
  }
  float wrap=(m==30||m==41)?.45:(m==18||m==31||m==34)?.15:0.; vec3 em=vec3(0.);
  if(vt.a>5.5&&metal>.5){ // foil and gilding catch bands of light as they turn
    vec3 q=reflect(-v,n); float k=pow(.5+.5*sin(q.x*9.+q.y*7.+TIME*.6),6.)+.7*pow(.5+.5*sin(q.x*4.-q.y*11.),10.); em+=a*k*1.5+a*.22; }
  if(m==38) em=a*3.2; else if(m==39) em=a*(.25+NIGHT*3.4); else if(m==43){ float k=vn(lp.xz*5.+lp.y*3.+TIME*.15); em=vec3(3.6,.75,.08)*smoothstep(.5,.75,k+.25*(1.-br)); a*=.4; }
  else if(m==44){ em=a*(.35+.9*pow(1.-max(dot(n,v),0.),2.)); } else if(m==12) a*=.5;
  if(vt.a<-.5){ a=mix(a*.1,vec3(.03),.5); em*=0.; metal=0.; r=.95; }
  if(vt.a>4.5&&vt.a<5.5){ float k=.5+.5*br; a=mix(a,vec3(.55,.8,.95),.72); r=.12; metal=0.; em+=vec3(.05,.12,.18)*k; }
  float sh=dot(n,SUN)>-wrap?shade(wp,g):0.;
  vec3 c=light(wp,n,v,a,r,metal,ao,wrap,sh)+em;
  if(wrap>.3) c+=a*SUNC*sh*pow(max(dot(-v,SUN),0.),3.)*.35; // light through leaves
  if(vt.a>0.&&vt.a<=1.) c=mix(c,vec3(1.8,1.5,1.2)/max(u[42].w,.3)*.6,vt.a*.7);
  if(scr){ vec3 q=vt.a<2.5?vec3(.35,1.,.45):vec3(1.,.2,.15); if(fract((gl_FragCoord.x+gl_FragCoord.y)*.25)<.28) discard; c=mix(c,q*(.5+.5*pow(1.-max(dot(n,v),0.),2.))/max(u[42].w,.4),.6); }
  if(vt.a>3.5&&vt.a<4.5){ if(fract(gl_FragCoord.x*.5+gl_FragCoord.y*.25+TIME*2.)<.62) discard; c=mix(c,vec3(.7,.9,1.1)/max(u[42].w,.5),.5); }
  o=vec4(last(direct>.5?c:fog(c,wp,v)),1.);
}`;
  const DEPTH_FS = `#version 300 es
precision highp float; precision highp int; flat in uint vm; in vec3 vu; uniform sampler2D leaves; void main(){ if(vm==41u&&texture(leaves,vu.xy).a<.42) discard; }`;
  // ---- ground: four surfaces laid out by the map, joined where their height maps meet ----
  const LAND_VS = HEAD + `layout(location=0) in vec3 p; layout(location=1) in vec3 n; out vec3 wp; out vec3 wn; void main(){ wp=p; wn=n; gl_Position=VP*vec4(p,1.); }`;
  const LAND_FS = HEAD + LIGHT + `
in vec3 wp; in vec3 wn; out vec4 o; uniform sampler2DArray col,nor; uniform sampler2D splat; uniform float hq; uniform vec4 tile;
void main(){
  vec4 sp=texture(splat,vec2((wp.x+80.)/160.,(wp.z+62.)/108.)); vec3 n=normalize(wn),v=normalize(EYE-wp);
  vec2 uv=n.y>.62?wp.xz:abs(n.x)>abs(n.z)?wp.zy:wp.xy; vec2 dx=dFdx(wp.xz),dy=dFdy(wp.xz); if(n.y<=.62){ dx*=1.6; dy*=1.6; }
  float far=vn(wp.xz*.11+3.); mat2 R=mat2(.8,.6,-.6,.8);
  vec4 w=vec4(1.-sp.r,sp.r,0.,0.)*(1.-sp.g)*(1.-sp.b); w.z=sp.g; w.w=sp.b*(1.-sp.g);
  vec3 a=vec3(0.),nm=vec3(0.); float tw=0.,top=0.; vec3 cs[4]; vec3 ns[4]; float hs[4];
  for(int i=0;i<4;i++){ hs[i]=0.; cs[i]=vec3(0.); ns[i]=vec3(0.); if(w[i]>.004){ float z=1./abs(tile[i]); vec3 q=vec3(uv*z,float(i)); vec2 gx=dx*z,gy=dy*z;
      vec3 c=textureGrad(col,q,gx,gy).rgb, m=textureGrad(nor,q,gx,gy).rgb; c*=c;
      // Take out the slow blotches of the picture, so its repeats do not show from above.
      vec3 lo=textureLod(col,q,6.).rgb,av=textureLod(col,q,10.).rgb; c*=mix(vec3(1.),clamp(av*av/max(lo*lo,.002),.4,2.5),.85);
      if(hq>.5&&tile[i]>0.){ vec3 q2=vec3(R*uv*z*.37+.31,float(i)); vec3 c2=textureGrad(col,q2,gx*.37,gy*.37).rgb; c2*=c2; c=mix(c,c2,.35+.3*smoothstep(.3,.7,far)); }
      cs[i]=c; ns[i]=vec3(m.xy*2.-1.,m.z); hs[i]=w[i]+m.z*.45*step(.02,w[i]); top=max(top,hs[i]); } }
  for(int i=0;i<4;i++){ float k=max(hs[i]-top+.18,0.)*step(.004,w[i]); a+=cs[i]*k; nm+=ns[i]*k; tw+=k; } a/=max(tw,1e-4); nm/=max(tw,1e-4);
  a*=.55+sp.a*.75; a*=.86+.28*far;
  if(n.y<.62) a*=.75;
  vec3 b=normalize(n+vec3(nm.x,0.,nm.y)*.85); float r=.93-.12*nm.z,wet=0.;
  if(WET>.01){ float pd=smoothstep(.52,.62,vn(wp.xz*.35+7.)*.75+(1.-nm.z)*.3)*WET*step(.9,n.y)*(MAPID==4.?0.:1.); wet=pd; a*=1.-WET*.35; r=mix(r*(1.-.45*WET),.05,pd); vec2 rp=vec2(vn(wp.xz*9.+TIME*3.)-.5,vn(wp.xz*9.+5.-TIME*3.)-.5)*.05; b=normalize(mix(b,normalize(n+vec3(rp.x,0.,rp.y)),pd)); }
  if(WATER.w>-5.&&LIQUID!=1.){ float k=smoothstep(WATER.w+.5,WATER.w+.05,wp.y); a*=1.-.5*k; r=mix(r,.35,k); }
  if(LIQUID==1.){ float k=smoothstep(WATER.w+1.1,WATER.w,wp.y); a*=1.-.6*k; }
  float ao=.72+.28*nm.z,sh=shade(wp,n);
  vec3 c=light(wp,b,v,a,r,0.,ao,0.,sh);
  if(LIQUID==1.) c+=vec3(2.4,.45,.05)*smoothstep(WATER.w+.55,WATER.w,wp.y)*(1.2-nm.z);
  o=vec4(last(fog(c,wp,v)),1.);
}`;
  const WATER_VS = HEAD + `out vec3 wp; void main(){ vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.; wp=vec3(q.x*150.,mix(WATER.w,.08,min(u[43].w*8.,1.)),q.y*110.); gl_Position=VP*vec4(wp,1.); }`;
  const WATER_FS = HEAD + LIGHT + `in vec3 wp; out vec4 o; uniform sampler2D hgt;
float fb(vec2 p){ return vn(p)*.5+vn(p*2.1+3.)*.3+vn(p*4.3-1.)*.2; }
void main(){ vec2 p=wp.xz; float t=TIME; vec3 v=normalize(EYE-wp);
  vec2 q=vec2((p.x+80.)/160.,(p.y+62.)/108.); float dep=WATER.w-textureLod(hgt,(q*vec2(200.,135.)+.5)/vec2(201.,136.),0.).r; if(any(lessThan(q,vec2(0.)))||any(greaterThan(q,vec2(1.)))) dep=2.;
  if(u[43].w>0.){ float zf=21.-14.*u[43].w+(vn(p*vec2(.35,.1)+3.)-.5)*3.+(vn(p*1.7)-.5)*.5; dep=max(dep,min((p.y-zf)*.10,.5)); } // the big wave spreads a thin sheet over the sand
  if(dep<-.02) discard; float edge=smoothstep(0.,.22,dep);
  if(LIQUID==1.){ // lava: dark plates drifting over the glow
    vec2 f=p*.42+vec2(t*.05,t*.03); float a=fb(f+fb(f*1.7+t*.04)*1.6),k=smoothstep(.40,.62,a),h=fb(p*3.1); vec3 hot=mix(vec3(5.2,1.5,.12),vec3(3.,.42,.03),smoothstep(.2,.5,a));
    vec3 c=mix(hot,vec3(.045,.03,.028)*(1.+h)+hot*.05,k*(.75+.25*h)); c+=vec3(4.,1.,.1)*smoothstep(.25,0.,dep); o=vec4(last(fog(c,wp,v)),1.); return; }
  float s=LIQUID==2.?.35:1.; vec2 e=vec2(.35,0.); float A=t*.35*s;
  vec2 g=vec2(vn(p*.7+A)-vn(p*.7+e+A),vn(p*.7+A)-vn(p*.7+e.yx+A))+.55*vec2(vn(p*2.1-A*1.7)-vn(p*2.1+e-A*1.7),vn(p*2.1-A*1.7)-vn(p*2.1+e.yx-A*1.7));
  if(WEATHER==6.) g+=vec2(vn(p*7.+t*4.)-.5,vn(p*7.-t*4.)-.5)*.35;
  vec3 n=normalize(vec3(g.x*s,.95,g.y*s)); float fr=.03+.97*pow(1.-max(dot(n,v),0.),5.); float sh=shade(wp,vec3(0.,1.,0.));
  vec3 deep=WATER.rgb,shal=mix(WATER.rgb*2.6+vec3(.02,.05,.045),deep,.0); vec3 body=mix(shal,deep,smoothstep(.1,LIQUID==3.?2.6:1.4,dep))*(SUNC*.28*(.35+.65*sh)+SKY*.9);
  vec3 c=mix(body,sky(reflect(-v,n),.1),fr); c+=SUNC*sh*pow(max(dot(n,normalize(SUN+v)),0.),240.)*3.;
  float foam=smoothstep(.30,.02,dep+(vn(p*2.6+t*.5)-.5)*.3)*.7;
  float clear=1.;
  if(LIQUID<.5){ // ponds: clear at the shore, dark in the middle, wind ripples, light net on the bottom, leaves on top
    vec2 w=p*1.5; float r1=vn(w+vec2(A*2.4,A)),r2=vn(w*2.3-vec2(A,A*2.)); vec2 gg=vec2(r1-vn(w+vec2(.2+A*2.4,A)),r1-vn(w+vec2(A*2.4,.2+A)))*1.5+vec2(r2-vn(w*2.3+vec2(.2,0.)-vec2(A,A*2.)),r2-vn(w*2.3+vec2(0.,.2)-vec2(A,A*2.)))*.8;
    n=normalize(vec3(gg.x,1.,gg.y)); fr=.04+.96*pow(1.-max(dot(n,v),0.),4.); float dp=smoothstep(.05,1.1,dep);
    vec3 lit=SUNC*.26*(.3+.7*sh)+SKY*.7; body=mix(WATER.rgb*1.9+vec3(.03,.035,.015),WATER.rgb*.55,dp)*lit;
    float net=pow(1.-abs(vn(p*2.6+n.xz*2.+t*.35)*2.-1.),7.); body+=WATER.rgb*SUNC*net*sh*(1.-dp)*.5;
    c=mix(body,sky(reflect(-v,n),.05)*.8,clamp(fr*1.25,0.,1.)); c+=SUNC*sh*pow(max(dot(n,normalize(SUN+v)),0.),420.)*5.;
    clear=mix(.38,.97,smoothstep(.0,.75,dep)); foam=smoothstep(.09,.0,abs(dep-.05+(vn(p*3.+t*.4)-.5)*.08))*.28;
    if(WEATHER!=6.&&SNOW<.1){ vec2 lc=floor(p*1.15+vec2(t*.012,0.)); vec2 lf=fract(p*1.15+vec2(t*.012,0.))-.5-(vec2(h2(lc),h2(lc+9.))-.5)*.6; float an=h2(lc+4.)*6.28; lf=mat2(cos(an),sin(an),-sin(an),cos(an))*lf; float leaf=step(.72,h2(lc+17.))*smoothstep(.012,.0,length(vec2(lf.x*2.3,lf.y))+lf.y*.12-.11)*smoothstep(.1,.3,dep);
      c=mix(c,mix(vec3(.34,.13,.02),vec3(.30,.27,.04),h2(lc+2.))*(1.-.5*smoothstep(.012,.0,abs(lf.x)))*(SUNC*.4*(.2+.8*sh)+SKY*.7),leaf); clear=max(clear,leaf); }
  }
  if(LIQUID==3.){ // surf rolling up the beach
    for(int i=0;i<3;i++){ float ph=fract(t*.085+float(i)/3.),at=mix(2.3,-.05,ph),wd=.16+.22*(1.-ph); float L=dep+(fb(p*vec2(.22,.5)+float(i)*7.)-.5)*1.1; float b=smoothstep(wd,0.,abs(L-at))*smoothstep(0.,.25,ph)*smoothstep(1.,.85,ph); foam+=b*(.45+.55*smoothstep(.35,.6,fb(p*2.3+float(i)*3.)));
      foam+=.35*smoothstep(at-.02,at+.55,L)*smoothstep(at+1.,at+.3,L)*smoothstep(.5,.62,fb(p*3.1-float(i)))*smoothstep(1.,.6,ph); } }
  if(LIQUID==2.){ float k=smoothstep(.50,.60,fb(p*.55+2.)+.25*vn(p*5.)-.12)*smoothstep(.05,.4,dep); float d=vn(p*9.); vec3 weed=vec3(.10,.19,.03)*(.6+.8*d); c=mix(c,weed*(SUNC*.45*sh+SKY),k*.92); foam*=.25; }
  c=mix(c,vec3(.85,.92,.95)*(SUNC*.33*(.3+.7*sh)+SKY*.8),clamp(foam,0.,1.)*.9);
  for(int i=0;i<12;i++){ vec4 L=u[18+i*2]; vec3 d=L.xyz-wp; float w=dot(d,d)/(L.w*L.w*4.); if(w<1.) c+=u[19+i*2].rgb*(1.-w)*pow(max(dot(n,normalize(normalize(d)+v)),0.),60.)*.8; }
  float al=max(edge*clear,clamp(foam,0.,1.)*.8); al=max(al,LIQUID==2.?edge*.95:0.); o=vec4(last(fog(c,wp,v))*al,al); }`;
  const PART_VS = HEAD + `
layout(location=0) in vec4 a; layout(location=1) in vec4 c; layout(location=2) in vec4 e;
out vec2 q; out vec4 vc; flat out vec4 ve; out float dist;
void main(){
  q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.; vc=c; ve=e; float k=e.w; vec3 w;
  if(k>9.5) w=a.xyz+vec3(q.x,0.,-q.y)*a.w;
  else if(k>1.5&&k<2.5){ vec3 d=e.xyz; float l=length(d); vec3 s=normalize(cross(d+vec3(1e-4),EYE-a.xyz)); w=a.xyz+s*q.x*a.w*(1.+length(EYE-a.xyz)*.012)+d*q.y; }
  else if(k>2.5&&k<3.5) w=a.xyz+RIGHT*q.x*a.w+UP*q.y*e.y;
  else if(k>3.5&&k<4.5){ float s=sin(e.x),o=cos(e.x); vec3 x=vec3(o,s*.6,s),y=normalize(vec3(-s,o*.5,o)); w=a.xyz+(x*q.x+y*q.y*.5)*a.w; }
  else { float s=sin(e.x),o=cos(e.x); vec2 r=k>.5?vec2(q.x*o-q.y*s,q.x*s+q.y*o):q; w=a.xyz+(RIGHT*r.x+UP*r.y)*a.w; }
  dist=length(EYE-w); gl_Position=VP*vec4(w,1.);
  if(k<9.5) gl_Position.z-=.0006*gl_Position.w;
}`;
  const PART_FS = HEAD + `
in vec2 q; in vec4 vc; flat in vec4 ve; in float dist; out vec4 o;
void main(){
  float k=ve.w,r=length(q); vec3 lit=(SUNC*.33+SKY*.75)*mix(1.,.8,NIGHT);
  if(k<.5){ float a=max(1.-r,0.); a=a*a*vc.a; vec3 c=mix(vc.rgb,vec3(1.,.95,.8),smoothstep(.55,1.,1.-r)*.6); o=vec4(c*a*2.4,0.); return; }
  if(k<1.5||(k>4.5&&k<5.5)){ float n=vn(q*2.2+ve.x*7.)*.6+vn(q*5.+ve.x*3.)*.4; float a=smoothstep(1.,.25,r+n*.42)*vc.a; vec3 c=vc.rgb*(k>4.?1.1+SKY:lit*(.75+.5*q.y*.5+n*.4)); o=vec4(c*a,k>4.?a*.55:a); return; }
  if(k<2.5){ float a=(1.-abs(q.x))*smoothstep(-1.,.6,q.y)*vc.a; o=vec4(vc.rgb*a*3.2,0.); return; }
  if(k<3.5){ vec2 p=q*.5+.5; float on=step(p.x,ve.x); vec2 b=smoothstep(vec2(1.),vec2(.93,.7),abs(q)); vec3 c=mix(vec3(.06,.02,.03),vc.rgb*1.15,on*min(b.x,b.y)); o=vec4(c,.95); return; }
  if(k<4.5){ vec2 p=abs(q); float e=step(.86,p.x)+step(.72,p.y); vec3 c=mix(vc.rgb,vec3(.8,.95,.7),e>0.?.5:0.); c=mix(c,vec3(.85,1.,.8),smoothstep(.34,.28,length(q*vec2(1.,.55)))); o=vec4(c*lit*1.1*vc.a,vc.a); return; }
  float an=atan(q.y,q.x)+ve.x, px=fwidth(r)*1.2;
  if(k<10.5){ float a=smoothstep(.08+px,.0,abs(r-.9))*(.35+.65*step(.35,fract(an*.95493)))*vc.a; o=vec4(vc.rgb*a*1.3,a*.5); return; }
  if(k<11.5){ float a=smoothstep(1.,.93,r)*vc.a; o=vec4(vc.rgb*a*.6,a*.6); return; }
  if(k<12.5){ float n=vn(q*3.+ve.x*5.)*.55; float a=smoothstep(1.,.2,r+n)*vc.a; o=vec4(vc.rgb*a,a); return; }
  if(k<13.5){ float s=sin(-ve.x),c=cos(-ve.x); vec2 p=vec2(q.x*c-q.y*s,-(q.x*s+q.y*c)); p.y=-p.y; float d=abs(p.y-(.35-abs(p.x)*.8)); float a=smoothstep(.2,.13,d)*step(abs(p.x),.72)*vc.a; o=vec4(vc.rgb*a,a*.8); return; }
  float ring=smoothstep(.012+px,.0,abs(r-.985)); float a=ring+(1.-step(1.,r))*(.09+.05*step(.5,fract(an*3.8197))*smoothstep(.8,1.,r)*3.);
  a*=vc.a; if(a<.004) discard; o=vec4(vc.rgb*a*1.15,a*.55);
}`;
  // ---- weather: a box of quads around the camera, all moved by the shader ----
  const SKY_VS = HEAD + `out vec2 q; out vec4 vc; flat out float vk; flat out float vs;
float h1(float n){ return fract(sin(n*12.9898)*43758.5453); }
void main(){
  float i=float(gl_InstanceID),K=WEATHER,t=TIME; q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.-1.; vk=K; vs=h1(i+.5);
  vec3 r=vec3(h1(i),h1(i+71.3),h1(i+213.7)),box=vec3(52.,20.,40.),vel=vec3(0.); float sz=.05,al=1.; vec3 col=vec3(1.); vec2 st=vec2(1.); vec3 wob=vec3(0.);
  if(K==1.){ vel=vec3(-1.6,-2.6,.6); wob=vec3(sin(t*1.3+i),0.,cos(t*1.1+i))*.35; sz=.035+.05*vs; col=vec3(.95,.97,1.)*(SUNC*.3+SKY*.7); }
  else if(K==2.){ vel=vec3(.5,0.,.12); box.y=3.5; sz=4.5+3.*vs; al=.055; col=FOG.rgb*1.15; }
  else if(K==3.){ bool em=vs>.7; vel=em?vec3(.6,1.7,-.3):vec3(-.7,-1.1,.3); wob=vec3(sin(t*2.+i),0.,cos(t*1.7+i))*.4; sz=em?.035:.045+.03*vs; col=em?vec3(6.,1.7,.25)*(.6+.4*sin(t*9.+i)):vec3(.17,.15,.15); if(em) vk=3.5; }
  else if(K==4.){ vel=vec3(-1.1,-.95,.4); wob=vec3(sin(t*1.6+i)*.9,sin(t*3.1+i)*.15,cos(t*1.2+i)*.7); sz=.075; col=mix(vec3(.38,.42,.10),vec3(.55,.34,.08),r.x)*(SUNC*.3+SKY*.6); al=vs>.72?1.:0.; }
  else if(K==6.){ vel=vec3(-3.5,-24.,1.); sz=.012; st=vec2(1.,38.); al=.30; col=SKY*1.6+SUNC*.3+vec3(.06); }
  else if(K==7.){ vel=vec3(3.2,.05,.5); wob=vec3(0.,sin(t+i)*.3,0.); box.y=6.; sz=vs>.93?3.6:.03; al=vs>.93?.05:.45; col=FOG.rgb*1.1; if(vs>.93) vk=2.; }
  else if(K==8.){ vel=vec3(-.9,-.7,.35); wob=vec3(sin(t*1.4+i)*.8,sin(t*2.7+i)*.2,cos(t*1.1+i)*.6); sz=.07; al=vs>.5?1.:0.; col=vec3(1.,.36,.03)*(SUNC*.5+SKY*.9+vec3(.1)); vk=4.; }
  else if(K==9.){ vel=vec3(1.4,0.,.2); box.y=4.; sz=5.; al=.035; col=FOG.rgb*1.2; vk=2.; }
  else if(K==10.){ vel=vec3(.15,.1,.1); box.y=5.; wob=vec3(sin(t*.7+i*3.),sin(t*.9+i),cos(t*.6+i*2.))*1.2; sz=.045; al=vs>.8?1.:0.; col=vec3(.5,3.,1.2)*max(0.,sin(t*1.3+i*5.)); vk=3.5; }
  else { vel=vec3(-1.,.5,0.); al=0.; }
  if(STORM>0.){ float k=step(vs,.55); vel=mix(vel,vec3(17.,-.3,4.),k); if(k>.5){ vk=2.; sz=vs<.12?5.5:.05; st=vec2(1.); al=(vs<.12?.16:.7)*STORM; col=FOG.rgb*.95; box.y=9.; wob=vec3(0.,sin(t*3.+i)*.5,0.); } }
  vec3 c=vec3(u[44].x,0.,u[44].z),b=fract(r+vel*t/box); b=fract(b-c/box*vec3(1.,0.,1.)); vec3 w=(b-vec3(.5,0.,.5))*box+c+wob; w.y-=.3;
  float n=.5; al*=smoothstep(0.,.06,b.x)*smoothstep(1.,.94,b.x)*smoothstep(0.,.06,b.z)*smoothstep(1.,.94,b.z);
  if(vk==4.){ float a=t*2.2+i; vec3 x=vec3(cos(a),sin(a*.7),sin(a)),y=normalize(cross(x,vec3(.3,1.,.2))); w+=(x*q.x+y*q.y*.6)*sz; } else if(K==6.&&STORM<=0.) w+=RIGHT*q.x*sz-normalize(vel)*q.y*sz*st.y; else w+=(RIGHT*q.x+UP*q.y)*sz;
  vc=vec4(col,al); gl_Position=al<=.001?vec4(2.,2.,2.,1.):VP*vec4(w,1.);
}`;
  const SKY_FS = HEAD + `in vec2 q; in vec4 vc; flat in float vk; flat in float vs; out vec4 o;
void main(){ float r=length(q),a; if(vk==6.) a=(1.-abs(q.x))*(1.-q.y*q.y); else if(vk==4.) a=step(abs(q.y),(1.-q.x*q.x)*.9); else if(vk==2.){ a=max(1.-r,0.); a*=a*(.5+vn(q*2.+vs*40.+TIME*.1)); } else a=smoothstep(1.,.2,r);
  a*=vc.a; if(a<.003) discard; o=vk==3.5?vec4(vc.rgb*a,0.):vec4(vc.rgb*a,a); }`;
  const QUAD_VS = `#version 300 es
out vec2 uv; void main(){ uv=vec2((gl_VertexID<<1)&2,gl_VertexID&2); gl_Position=vec4(uv*2.-1.,0.,1.); }`;
  const DOWN_FS = `#version 300 es
precision highp float; in vec2 uv; out vec4 o; uniform sampler2D t; uniform vec2 px; uniform float first;
void main(){ vec3 c=texture(t,uv).rgb*4.; c+=texture(t,uv+px).rgb+texture(t,uv-px).rgb+texture(t,uv+vec2(px.x,-px.y)).rgb+texture(t,uv+vec2(-px.x,px.y)).rgb; c/=8.;
 if(first>.5){ float l=max(c.r,max(c.g,c.b)); if(!(l<1e4)) c=vec3(0.),l=0.; c=min(c,vec3(8.))*smoothstep(1.5,3.2,l); } o=vec4(c,1.); }`;
  const UP_FS = `#version 300 es
precision highp float; in vec2 uv; out vec4 o; uniform sampler2D t; uniform vec2 px;
void main(){ vec3 c=vec3(0.); for(int i=-1;i<=1;i++)for(int j=-1;j<=1;j++) c+=texture(t,uv+vec2(i,j)*px).rgb*float((2-abs(i))*(2-abs(j))); o=vec4(c/16.,1.); }`;
  const POST_FS = HEAD + `in vec2 uv; out vec4 o; uniform sampler2D t,b; uniform float bloom;
void main(){ vec4 g=u[15]; vec2 d=uv-.5; float r2=dot(d,d); float ca=.0012+g.x*.007+g.z*.003;
  vec2 q=uv+d*sin(TIME*14.)*g.x*.006;
  vec3 c=vec3(texture(t,q+d*ca).r,texture(t,q).g,texture(t,q-d*ca).b);
  vec3 bl=texture(b,uv).rgb; c+=bl*bloom*(1.+g.x*.8);
  c*=u[42].w; c=c*(2.51*c+.03)/(c*(2.43*c+.59)+.14); c=pow(clamp(c,0.,1.),vec3(.4545));
  float l=dot(c,vec3(.3,.59,.11)); c=mix(vec3(l),c,1.12+g.x*.45); c=mix(c,c*c*(3.-2.*c),.32);
  c+=g.x*.07*vec3(1.); c*=1.-r2*.62; c=mix(c,vec3(.75,.02,.08),g.y*smoothstep(.12,.55,r2)*(.45+.25*sin(TIME*6.)));
  c+=(h2(uv*vec2(917.,653.)+fract(TIME))-.5)*.022; o=vec4(c,1.); }`;


  // ---- Ultra low: the same scene for machines with hardly any graphics card ----
  // All the light is worked out per corner of a model, so a pixel only copies a colour. No shadows, surface patterns, HDR or glow.
  const LITE = `
vec3 tone(vec3 c){ c*=u[42].w; c=c*(2.51*c+.03)/(c*(2.43*c+.59)+.14); c=pow(clamp(c,0.,1.),vec3(.4545)); float l=dot(c,vec3(.3,.59,.11)); c=mix(vec3(l),c,1.12); return clamp(mix(c,c*c*(3.-2.*c),.32),0.,1.); }
vec3 lamps(vec3 p,vec3 n,int k){ vec3 c=vec3(0.); for(int i=0;i<k;i++){ vec4 L=u[18+i*2]; vec3 e=L.xyz-p; float d=dot(e,e),w=d/(L.w*L.w); if(w<1.) c+=u[19+i*2].rgb*(1.-w)*(1.-w)/(1.+d*.25)*(max(dot(n,e*inversesqrt(d+1e-4)),0.)*.8+.2); } return c; }
float haze(vec3 p){ float w=FOG.w*(1.+STORM*.7),d=max(length(EYE-p)-40.*(1.-STORM*.35),0.)*w; return clamp(1.-exp(-d*d*1.4),0.,.96); }
`;
  const LITE_VS = HEAD + LITE + `
layout(location=0) in vec3 p; layout(location=1) in uint mt; layout(location=2) in vec3 n; layout(location=4) in vec4 c; layout(location=5) in vec2 uv; layout(location=6) in uvec4 bw;
layout(location=7) in vec4 r0; layout(location=8) in vec4 r1; layout(location=9) in vec4 r2; layout(location=10) in vec4 t; layout(location=11) in vec4 an;
uniform float half_,skin,direct; uniform highp sampler2D bones; uniform vec4 mb[46]; out mediump vec3 vc; out mediump vec3 vl;
mat3x4 bone(uint b,float f){ int x=int(b)*3,y=int(f+.5); return mat3x4(texelFetch(bones,ivec2(x,y),0),texelFetch(bones,ivec2(x+1,y),0),texelFetch(bones,ivec2(x+2,y),0)); }
void main(){
  vec4 a=vec4(p*half_,1.); vec3 l=n;
  if(skin>.5){ uint b=bw.z>=bw.w?bw.x:bw.y; mat3x4 M=bone(b,an.x)*(1.-an.z)+bone(b,an.y)*an.z; a=vec4(a*M,1.); l=l*mat3(M[0].xyz,M[1].xyz,M[2].xyz); }
  vec3 w=vec3(dot(r0,a),dot(r1,a),dot(r2,a)),N=normalize(vec3(dot(r0.xyz,l),dot(r1.xyz,l),dot(r2.xyz,l))+vec3(0.,1e-5,0.)),V=normalize(EYE-w); uint id=mt&63u; int m=int(id);
  vec3 b=pow(c.rgb,vec3(2.2)); if((mt&64u)!=0u) b*=t.rgb; float ao=c.a,metal=mb[m].y; vec3 em=vec3(0.);
  if((mt&128u)!=0u) w.x+=sin(TIME*(1.7+STORM*2.)+w.x*.35+w.z*.27)*min(max(a.y,0.)*.03,.3)*(1.+STORM);
  bool leaf=m==41; if(leaf){ N=normalize(vec3(N.x,abs(N.y)+.45,N.z)); ao=max(ao,.5); }
  if(skin<.5&&direct<.5&&!leaf) b=mix(b,vec3(.86,.90,.97),smoothstep(.45,.72,N.y)*SNOW*smoothstep(.3,.7,ao)*.9);
  b*=mix(.55,1.,smoothstep(.2,.8,ao))*(1.-WET*.2*(1.-direct));
  if(m==38) em=b*3.2; else if(m==39) em=b*(.25+NIGHT*3.4); else if(m==43) em=vec3(1.8,.4,.05); else if(m==44) em=b*.7; else if(m==12) b*=.5;
  if(t.a<-.5){ b=b*.05+.015; em*=0.; metal=0.; }
  if(t.a>4.5&&t.a<5.5){ b=mix(b,vec3(.55,.8,.95),.72); em+=vec3(.05,.12,.18); }
  if(t.a>5.5&&metal>.5) em+=b*(.35+.6*pow(.5+.5*sin(dot(reflect(-V,N),vec3(9.,7.,0.))+TIME*.6),6.));
  float wr=leaf||m==30?.45:.1; vec3 d=b*(1.-metal*.7);
  vec3 q=d*(SUNC*max(dot(N,SUN)*(1.-wr)+wr,0.)*(leaf?.85:.92)+mix(GND,SKY,N.y*.5+.5)*ao+lamps(w,N,6)); vec3 R=reflect(-V,N);
  q+=mix(vec3(.03),b,metal)*mix(GND,SKY*1.6,smoothstep(-.3,.6,R.y))*ao+em; if(metal>.5) q+=b*SUNC*pow(max(dot(R,SUN),0.),12.)*.8;
  if(direct<.5) q=mix(q,FOG.rgb,haze(w));
  q=tone(q);
  // Signals that must read at a glance: hit flash, build ghost good or bad, and units you cannot see yet.
  if(t.a>0.&&t.a<=1.) q=mix(q,vec3(1.,.95,.85),t.a*.7); else if(t.a>1.5&&t.a<2.5) q=mix(q,vec3(.45,1.,.5),.6); else if(t.a>2.5&&t.a<3.5) q=mix(q,vec3(1.,.3,.25),.6); else if(t.a>3.5&&t.a<4.5) q=mix(q,vec3(.8,.92,1.),.6);
  vc=q; vl=vec3(uv,leaf?1.:0.); gl_Position=VP*vec4(w,1.);
}`;
  const LITE_FS = `#version 300 es
precision mediump float; in vec3 vc; out vec4 o; void main(){ o=vec4(vc,1.); }`;
  const LEAF_FS = `#version 300 es
precision mediump float; in vec3 vc; in vec3 vl; out vec4 o; uniform sampler2D leaves; void main(){ vec3 c=vc; if(vl.z>.5){ vec4 q=texture(leaves,vl.xy); if(q.a<.42) discard; c*=q.rgb*1.8; } o=vec4(c,1.); }`;
  // The ground of a map is painted once into a single picture when the map starts.
  const BAKE_FS = `#version 300 es
precision highp float; precision highp sampler2DArray; in vec2 uv; out vec4 o; uniform sampler2DArray col; uniform sampler2D splat; uniform vec4 tile;
void main(){ vec4 sp=texture(splat,uv),w=vec4(1.-sp.r,sp.r,0.,0.)*(1.-sp.g)*(1.-sp.b); w.z=sp.g; w.w=sp.b*(1.-sp.g); vec2 p=uv*vec2(160.,108.); vec3 a=vec3(0.); float tw=0.;
  for(int i=0;i<4;i++){ vec3 q=vec3(p/abs(tile[i]),float(i)),c=texture(col,q).rgb,lo=textureLod(col,q,5.).rgb,av=textureLod(col,q,9.).rgb; c*=c; c*=mix(vec3(1.),clamp(av*av/max(lo*lo,.002),.4,2.5),.85); float k=max(w[i]+dot(c,vec3(.4))*.3*step(.02,w[i])-.25,0.)+w[i]*.02; a+=c*k; tw+=k; }
  a/=max(tw,1e-4); a*=.55+sp.a*.75; o=vec4(sqrt(clamp(a,0.,1.)),1.); }`;
  const LAND2_VS = HEAD + LITE + `layout(location=0) in vec3 p; layout(location=1) in vec3 n; out vec2 q; out vec3 lit; out vec4 add;
void main(){ q=vec2((p.x+80.)/160.,(p.z+62.)/108.); lit=(SUNC*max(dot(n,SUN),0.)+mix(GND,SKY,n.y*.5+.5)*.9+lamps(p,n,12))*(n.y<.62?.75:1.)*(1.-WET*.35);
  if(WATER.w>-5.) lit*=1.-(LIQUID==1.?.6*smoothstep(WATER.w+1.1,WATER.w,p.y):.5*smoothstep(WATER.w+.5,WATER.w+.05,p.y));
  float f=haze(p); lit*=1.-f; add=vec4(FOG.rgb*f,1.); if(LIQUID==1.) add.rgb+=vec3(1.6,.3,.03)*smoothstep(WATER.w+.55,WATER.w,p.y); gl_Position=VP*vec4(p,1.); }`;
  const LAND2_FS = HEAD + LITE + `in vec2 q; in vec3 lit; in vec4 add; out vec4 o; uniform sampler2D ground; void main(){ vec3 a=texture(ground,q).rgb; o=vec4(tone(a*a*lit+add.rgb),1.); }`;
  const WATER2_FS = HEAD + LITE + `in vec3 wp; out vec4 o; uniform sampler2D hgt;
void main(){ vec2 p=wp.xz,q=vec2((p.x+80.)/160.,(p.y+62.)/108.); float t=TIME,dep=WATER.w-texture(hgt,(q*vec2(200.,135.)+.5)/vec2(201.,136.)).r; if(any(lessThan(q,vec2(0.)))||any(greaterThan(q,vec2(1.)))) dep=2.;
  float n=sin(p.x*1.1+t*.7+sin(p.y*.9-t*.4)*1.6)*sin(p.y*1.4-t*.6+sin(p.x*.7+t*.3)*1.8);
  if(u[43].w>0.) dep=max(dep,min((p.y-21.+14.*u[43].w+n)*.10,.5));
  if(dep<-.02) discard; float edge=smoothstep(0.,.22,dep),al=edge; vec3 c;
  if(LIQUID==1.) c=mix(vec3(3.6,.75,.06),vec3(.07,.035,.03),smoothstep(-.35,.25,n))+vec3(3.,.8,.1)*smoothstep(.25,0.,dep);
  else { c=mix(WATER.rgb*2.4+vec3(.02,.05,.045),WATER.rgb,smoothstep(.1,LIQUID==3.?2.6:1.4,dep))*(SUNC*.25+SKY*.9)+SKY*(.10+.05*n); if(LIQUID!=2.) c+=SUNC*.10*smoothstep(.75,.95,n);
    float f=smoothstep(.26,.04,dep+n*.05)*.5; if(LIQUID==3.) for(int i=0;i<2;i++){ float ph=fract(t*.085+float(i)*.5); f+=smoothstep(.3,0.,abs(dep+n*.18-mix(2.3,-.05,ph)))*smoothstep(0.,.25,ph)*smoothstep(1.,.85,ph)*.6; }
    if(LIQUID==2.){ c=mix(c,vec3(.10,.19,.03)*(SUNC*.4+SKY),smoothstep(.1,.35,n)*.8); f*=.3; } else if(LIQUID<.5) al*=mix(.5,.95,smoothstep(0.,.75,dep));
    c=mix(c,vec3(.85,.92,.95)*(SUNC*.3+SKY*.8),min(f,1.)); al=max(al,min(f,1.)*.7); }
  o=vec4(tone(mix(c,FOG.rgb,haze(wp)))*al,al); }`;
  // Smoke is a soft disc, and light is added after the colours are already made for the screen.
  const soft = fs => fs.replace(/vn\([^;]*?\)\*\.6\+vn\([^;]*?\)\*\.4/, '.5').replace('vn(q*3.+ve.x*5.)', '.5');
  const PART2_FS = soft(PART_FS).replace('void main(){', LITE + 'void glow();\nvoid main(){ glow(); o.rgb=tone(o.rgb/max(o.a,.25))*max(o.a,min(1.,max(o.r,max(o.g,o.b)))); }\nvoid glow(){');

  let gl, W, lite = false, progs = {}, meshes = [], vaoP, bufs = {}, tex = {}, fb = {}, size = [0, 0], hdr, msaa = 4, quality = 2, scale = 1, mats = null, land = null, ids = {}, have = {}, U0, ready = false;
  const f32 = (p, n) => new Float32Array(W.memory.buffer, p, n), u32 = (p, n) => new Uint32Array(W.memory.buffer, p, n);
  function prog(v, f) {
    const p = gl.createProgram();
    for (const [t, s] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]]) {
      const x = gl.createShader(t); gl.shaderSource(x, s); gl.compileShader(x);
      if (!gl.getShaderParameter(x, gl.COMPILE_STATUS) && !gl.isContextLost()) throw Error(gl.getShaderInfoLog(x));
      gl.attachShader(p, x);
    }
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS) && !gl.isContextLost()) throw Error(gl.getProgramInfoLog(p));
    const l = new Proxy({}, { get: (o, k) => k in o ? o[k] : (o[k] = gl.getUniformLocation(p, k)) });
    return { p, l };
  }
  function init(canvas, wasm, light) {
    lite = !!light; gl = canvas.getContext('webgl2', { antialias: !lite, alpha: false, powerPreference: 'high-performance' });
    if (!gl) return false;
    W = wasm;
    hdr = !!gl.getExtension('EXT_color_buffer_float') || !!gl.getExtension('EXT_color_buffer_half_float');
    tex.aniso = gl.getExtension('EXT_texture_filter_anisotropic');
    progs = lite ? { mesh: prog(LITE_VS, LITE_FS), leaf: prog(LITE_VS, LEAF_FS), bake: prog(QUAD_VS, BAKE_FS), land: prog(LAND2_VS, LAND2_FS), water: prog(WATER_VS, WATER2_FS), part: prog(PART_VS, PART2_FS), sky: prog(SKY_VS, SKY_FS.replace('vn(q*2.+vs*40.+TIME*.1)', '.5')) }
      : { mesh: prog(MESH_VS, MESH_FS), depth: prog(MESH_VS, DEPTH_FS), land: prog(LAND_VS, LAND_FS), water: prog(WATER_VS, WATER_FS), part: prog(PART_VS, PART_FS), sky: prog(SKY_VS, SKY_FS), down: prog(QUAD_VS, DOWN_FS), up: prog(QUAD_VS, UP_FS), post: prog(QUAD_VS, POST_FS) };
    for (const k of ['inst', 'part', 'land', 'landi']) bufs[k] = gl.createBuffer();
    vaoP = gl.createVertexArray(); gl.bindVertexArray(vaoP); gl.bindBuffer(gl.ARRAY_BUFFER, bufs.part);
    for (let k = 0; k < 3; k++) { gl.enableVertexAttribArray(k); gl.vertexAttribPointer(k, 4, gl.FLOAT, false, 48, k * 16); gl.vertexAttribDivisor(k, 1); }
    gl.bindVertexArray(null); if (lite) return true;
    tex.sm = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, tex.sm); gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, 2048, 2048);
    params(gl.TEXTURE_2D, gl.LINEAR, gl.LINEAR, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    fb.sm = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, fb.sm);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, tex.sm, 0);
    gl.drawBuffers([gl.NONE]); gl.readBuffer(gl.NONE); gl.bindFramebuffer(gl.FRAMEBUFFER, null);
    return true;
  }
  function params(t, min, mag, wrap) { for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, min], [gl.TEXTURE_MAG_FILTER, mag], [gl.TEXTURE_WRAP_S, wrap], [gl.TEXTURE_WRAP_T, wrap]]) gl.texParameteri(t, k, v); }
  function sharp(t, n) { if (tex.aniso) gl.texParameterf(t, tex.aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(n, gl.getParameter(tex.aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT))); }

  // ---- loading ----
  const script = src => new Promise((ok, no) => { const s = document.createElement('script'); s.src = src; s.onload = ok; s.onerror = () => no(Error('missing ' + src)); document.head.append(s); });
  const again = async (f, n = 3) => { for (let i = 0; ; i++) try { return await f(); } catch (e) { if (i >= n - 1) throw e; await new Promise(r => setTimeout(r, 400 * (i + 1))); } };
  async function picture(src, opt = {}) {
    const im = new Image(); im.decoding = 'async';
    await again(() => new Promise((ok, no) => { im.onload = ok; im.onerror = () => no(Error('missing ' + src));
      // Read as a file first, so the picture stays usable on the graphics card inside a locked-down frame. Opened from disk, only the plain way works.
      fetch(src).then(r => r.ok ? r.blob() : Promise.reject()).then(b => { im.src = URL.createObjectURL(b); }).catch(() => { im.src = src; }); }));
    if (im.src.startsWith('blob:')) await im.decode().finally(() => URL.revokeObjectURL(im.src));
    return async (x, y, w, h, s) => {
      x ??= 0; y ??= 0; w ??= im.naturalWidth; h ??= im.naturalHeight;
      try { return await createImageBitmap(im, x, y, w, h, { colorSpaceConversion: 'none', premultiplyAlpha: 'none', ...(s ? { resizeWidth: s, resizeHeight: s } : {}), ...opt }); }
      catch { const c = document.createElement('canvas'); c.width = s || w; c.height = s || h; c.getContext('2d').drawImage(im, x, y, w, h, 0, 0, c.width, c.height); return c; }
    };
  }
  // Browsers without the built-in unpacker get this small one.
  async function unpack(z) {
    if (window.DecompressionStream) try { return await new Response(new Blob([z]).stream().pipeThrough(new DecompressionStream('deflate-raw'))).arrayBuffer(); } catch (e) { console.warn(e); }
    return inflate(z).buffer;
  }
  function inflate(z) {
    let out = new Uint8Array(z.length * 4), n = 0, p = 0, hold = 0, cnt = 0;
    const need = k => { if (n + k > out.length) { const b = new Uint8Array(Math.max(out.length * 2, n + k)); b.set(out.subarray(0, n)); out = b; } }, bits = k => { while (cnt < k) { hold |= z[p++] << cnt; cnt += 8; } const v = hold & (1 << k) - 1; hold >>>= k; cnt -= k; return v; };
    const tree = L => { const c = new Uint16Array(16), o = new Uint16Array(16), s = new Uint16Array(L.length); for (const x of L) c[x]++; c[0] = 0; for (let i = 1; i < 16; i++) o[i] = o[i - 1] + c[i - 1]; L.forEach((x, i) => { if (x) s[o[x]++] = i; }); return { c, s }; };
    const sym = t => { let code = 0, first = 0, at = 0; for (let l = 1; l < 16; l++) { code |= bits(1); const c = t.c[l]; if (code - c < first) return t.s[at + code - first]; at += c; first = first + c << 1; code <<= 1; } throw Error('bad data'); };
    const LB = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258], LX = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0], DB = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577], DX = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];
    for (let end = 0; !end;) {
      end = bits(1); const kind = bits(2); let lt, dt;
      if (kind === 0) { hold = cnt = 0; const l = z[p] | z[p + 1] << 8; p += 4; need(l); out.set(z.subarray(p, p + l), n); n += l; p += l; continue; }
      if (kind === 1) { const l = new Uint8Array(288).fill(8); l.fill(9, 144, 256); l.fill(7, 256, 280); lt = tree(l); dt = tree(new Uint8Array(30).fill(5)); }
      else { const hl = bits(5) + 257, hd = bits(5) + 1, hc = bits(4) + 4, cl = new Uint8Array(19); for (let i = 0; i < hc; i++) cl[[16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15][i]] = bits(3); const ct = tree(cl), l = new Uint8Array(hl + hd); for (let i = 0; i < hl + hd;) { const s = sym(ct); if (s < 16) l[i++] = s; else { const v = s === 16 ? l[i - 1] : 0, r = s === 16 ? 3 + bits(2) : s === 17 ? 3 + bits(3) : 11 + bits(7); l.fill(v, i, i + r); i += r; } } lt = tree(l.subarray(0, hl)); dt = tree(l.subarray(hl)); }
      for (;;) { const s = sym(lt); if (s < 256) { need(1); out[n++] = s; } else if (s === 256) break; else { const l = LB[s - 257] + bits(LX[s - 257]), d = sym(dt), q = DB[d] + bits(DX[d]); need(l); for (let i = 0; i < l; i++, n++) out[n] = out[n - q]; } }
    }
    return out.slice(0, n);
  }
  // A stack of square pictures of one size.
  async function stack(unit, list, s, fmt) {
    const t = gl.createTexture(), all = await Promise.all(list); gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(gl.TEXTURE_2D_ARRAY, t);
    gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL, false); gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE);
    gl.texStorage3D(gl.TEXTURE_2D_ARRAY, Math.log2(s) + 1, fmt || gl.RGBA8, s, s, all.length);
    all.forEach((b, i) => { gl.texSubImage3D(gl.TEXTURE_2D_ARRAY, 0, 0, 0, i, s, s, 1, gl.RGBA, gl.UNSIGNED_BYTE, b); b.close?.(); });
    gl.generateMipmap(gl.TEXTURE_2D_ARRAY); params(gl.TEXTURE_2D_ARRAY, gl.LINEAR_MIPMAP_LINEAR, gl.LINEAR, gl.REPEAT); sharp(gl.TEXTURE_2D_ARRAY, 4); return t;
  }
  async function pack(key) {
    if (have[key]) return have[key];
    return have[key] = (async () => { const era = age;
      const file = (lite ? 'lite-' : '') + key; if (!window.PACKS?.[file]) await again(() => script(`packs/${file}.js`));
      const s = atob(PACKS[file]); delete PACKS[file]; const z = new Uint8Array(s.length); for (let i = 0; i < z.length; i++) z[i] = s.charCodeAt(i);
      const raw = await unpack(z); if (era !== age) throw Error('stale');
      const [hl, vl, il] = new Uint32Array(raw, 0, 3), head = JSON.parse(new TextDecoder().decode(new Uint8Array(raw, 12, hl))), pl = new Uint8Array(raw, 12 + hl, vl), n = vl / 24, vb = new Uint8Array(vl);
      for (let k = 0; k < 24; k++) { let a = 0; for (let i = 0, p = k * n, o = k; i < n; i++, o += 24) vb[o] = a = a + pl[p++] & 255; }
      const V = gl.createBuffer(), I = gl.createBuffer(), mine = { set: {}, V, I, vaos: [] }; gl.bindVertexArray(null); gl.bindBuffer(gl.ARRAY_BUFFER, V); gl.bufferData(gl.ARRAY_BUFFER, vb, gl.STATIC_DRAW);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, I); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint8Array(raw, 12 + hl + vl, il), gl.STATIC_DRAW);
      for (const name in head.meshes) {
        const m = head.meshes[name], id = ids[name]; if (id === undefined) continue;
        const make = ([vs, , is, ic, half]) => {
          const vao = gl.createVertexArray(), o = vs * 24; mine.vaos.push(vao); gl.bindVertexArray(vao); gl.bindBuffer(gl.ARRAY_BUFFER, V); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, I); for (let k = 0; k < 12; k++) gl.enableVertexAttribArray(k);
          gl.vertexAttribPointer(0, 3, gl.SHORT, true, 24, o); gl.vertexAttribIPointer(1, 1, gl.UNSIGNED_SHORT, 24, o + 6); gl.vertexAttribPointer(2, 3, gl.BYTE, true, 24, o + 8); gl.vertexAttribPointer(3, 1, gl.UNSIGNED_BYTE, true, 24, o + 11);
          gl.vertexAttribPointer(4, 4, gl.UNSIGNED_BYTE, true, 24, o + 12); gl.vertexAttribPointer(5, 2, gl.UNSIGNED_SHORT, true, 24, o + 16); gl.vertexAttribIPointer(6, 4, gl.UNSIGNED_BYTE, 24, o + 20);
          for (let k = 7; k < 12; k++) gl.vertexAttribDivisor(k, 1);
          return { vao, first: is * 2, n: ic, half, skin: m.skin };
        };
        const hi = make(m.hi); mine.set[id * 2] = hi; mine.set[id * 2 + 1] = m.lo ? make(m.lo) : hi; hi.leaf = /Grass|Flower|Twigs|Fern|Shells/.test(name); hi.holes = m.leaf; hi.skip = lite && /Grass|Twigs|Shells/.test(name);
      }
      gl.bindVertexArray(null); if (key === 'core') Object.assign(meshes, mine.set);
      if (head.bones) {
        const b = atob(head.bones), q = new Uint8Array(b.length); for (let i = 0; i < q.length; i++) q[i] = b.charCodeAt(i);
        tex.bones = gl.createTexture(); gl.activeTexture(gl.TEXTURE4); gl.bindTexture(gl.TEXTURE_2D, tex.bones); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA32F, head.nb * 3, head.frames, 0, gl.RGBA, gl.FLOAT, new Float32Array(q.buffer)); params(gl.TEXTURE_2D, gl.NEAREST, gl.NEAREST, gl.CLAMP_TO_EDGE);
        const A = new Float32Array(46 * 4), B = new Float32Array(46 * 4); head.mats.forEach((m, i) => { A.set([m[0], m[1], m[2], m[3]], i * 4); B.set([m[4], m[5], m[6], 0], i * 4); }); mats = [A, B];
        for (const p of [progs.mesh, lite ? progs.leaf : progs.depth]) { gl.useProgram(p.p); gl.uniform4fv(p.l.ma, A); gl.uniform4fv(p.l.mb, B); }
      }
      return mine;
    })().catch(e => { delete have[key]; throw e; });
  }
  // Everything that is on every map. `small` halves the textures for phones.
  async function core(names, small) {
    names.forEach((n, i) => ids[n] = i);
    const leaves = l => { tex.leaves = gl.createTexture(); gl.activeTexture(gl.TEXTURE3); gl.bindTexture(gl.TEXTURE_2D, tex.leaves); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, l); gl.generateMipmap(gl.TEXTURE_2D); params(gl.TEXTURE_2D, gl.LINEAR_MIPMAP_LINEAR, gl.LINEAR, gl.CLAMP_TO_EDGE); };
    if (lite) { const [, l] = await Promise.all([pack('core'), picture('tex/leaves-lite.webp').then(p => p())]); leaves(l); ready = true; return; }
    const S = small ? 256 : 512, cells = async src => { const p = await picture(src); return Array.from({ length: 36 }, (_, i) => p(i % 6 * 512, (i / 6 | 0) * 512, 512, 512, S)).slice(0, 23); };
    const [, d, r, l] = await Promise.all([pack('core'), cells('tex/detail.jpg'), cells('tex/rough.jpg'), picture('tex/leaves.webp').then(p => p())]);
    tex.detail = await stack(1, d, S); tex.rough = await stack(2, r, S, gl.RGBA8);
    leaves(l);
    ready = true;
  }
  // Metres one picture covers. Negative: it has a laid pattern, so it is never blended with a turned copy.
  const TILE = { pavers: -3.2, cobble: -3.6, ruin: -5, cracked: -4, concrete: -8, salt: -7, lavarock: -5, ice: 7, asphalt: 5 };
  let want = 0, tile = new Float32Array([6, 6, 6, 6]); let grounds = {}, recent = [], age = 0;
  // Forget everything that lived on the graphics card, before it is all made again.
  function reset() { age++; want++; progs = {}; meshes = []; bufs = {}; tex = {}; fb = {}; size = [0, 0]; mats = land = null; have = {}; grounds = {}; recent = []; ready = false; empty = null; }
  // Loads what one map needs. Resolves to false if another map was asked for meanwhile.
  async function map(id, ground, small) {
    const me = ++want, S = lite ? 256 : small ? 512 : 1024;
    const g = grounds[id] ||= (async () => [await stack(5, ground.map(n => picture(`tex/${n}.jpg`).then(p => p(null, null, null, null, S))), S), lite ? null : await stack(6, ground.map(n => picture(`tex/${n}_n.jpg`).then(p => p(null, null, null, null, 512))), 512)])();
    try {
      const [t, p] = await Promise.all([g, pack('map' + id)]); if (me !== want) return false; Object.assign(meshes, p.set); recent = [id, ...recent.filter(x => x !== id)];
      // Only this map and the one before stay on the graphics card.
      for (const old of recent.splice(2)) { const k = 'map' + old, q = have[k], y = grounds[old]; delete have[k]; delete grounds[old]; if (y) y.then(l => l.forEach(x => x && gl.deleteTexture(x)), () => {}); if (q) q.then(m => { for (const i in m.set) if (meshes[i] === m.set[i]) delete meshes[i]; m.vaos.forEach(v => gl.deleteVertexArray(v)); gl.deleteBuffer(m.V); gl.deleteBuffer(m.I); }, () => {}); }
      [tex.gcol, tex.gnor] = t; tile = new Float32Array(ground.map(n => TILE[n] || 6)); return true;
    }
    catch (e) { delete grounds[id]; throw e; }
  }
  // Heights and surface plan of the map the game has just started.
  function setMap() {
    const X = 201, Z = 136, n = W.land_len(), v = f32(W.land_ptr(), n);
    if (!land) {
      const st = lite ? 2 : 1, ix = new Uint16Array(Math.ceil((X - 1) / st) * Math.ceil((Z - 1) / st) * 6); let k = 0; for (let j = 0; j < Z - 1; j += st) for (let i = 0; i < X - 1; i += st) { const a = j * X + i, r = Math.min(st, X - 1 - i), d = Math.min(st, Z - 1 - j) * X; ix.set([a, a + d, a + r, a + r, a + d, a + d + r], k); k += 6; }
      land = { vao: gl.createVertexArray(), n: k }; gl.bindVertexArray(land.vao); gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, bufs.landi); gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, ix, gl.STATIC_DRAW);
      gl.bindBuffer(gl.ARRAY_BUFFER, bufs.land); for (const [q, o] of [[0, 0], [1, 12]]) { gl.enableVertexAttribArray(q); gl.vertexAttribPointer(q, 3, gl.FLOAT, false, 24, o); } gl.bindVertexArray(null);
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, bufs.land); gl.bufferData(gl.ARRAY_BUFFER, v, gl.STATIC_DRAW);
    const h = new Float32Array(X * Z); for (let i = 0; i < h.length; i++) h[i] = v[i * 6 + 1];
    for (const k of ['splat', 'hgt']) if (tex[k]) gl.deleteTexture(tex[k]);
    tex.hgt = gl.createTexture(); gl.activeTexture(gl.TEXTURE7); gl.bindTexture(gl.TEXTURE_2D, tex.hgt); gl.pixelStorei(gl.UNPACK_ALIGNMENT, 4); gl.texImage2D(gl.TEXTURE_2D, 0, gl.R16F, X, Z, 0, gl.RED, gl.FLOAT, h); params(gl.TEXTURE_2D, gl.LINEAR, gl.LINEAR, gl.CLAMP_TO_EDGE);
    tex.splat = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, tex.splat); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1024, 692, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array(W.memory.buffer, W.ground_ptr(), 1024 * 692 * 4)); gl.generateMipmap(gl.TEXTURE_2D); params(gl.TEXTURE_2D, gl.LINEAR_MIPMAP_LINEAR, gl.LINEAR, gl.CLAMP_TO_EDGE); sharp(gl.TEXTURE_2D, 8);
    if (lite) bake();
  }
  function bake() {
    const w = 2048, h = 1382, f = gl.createFramebuffer(); if (tex.ground) gl.deleteTexture(tex.ground);
    tex.ground = gl.createTexture(); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tex.ground); gl.texStorage2D(gl.TEXTURE_2D, 12, gl.RGBA8, w, h);
    gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, tex.ground, 0);
    gl.viewport(0, 0, w, h); gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND); gl.disable(gl.SCISSOR_TEST);
    const l = progs.bake.l; gl.useProgram(progs.bake.p); bind(l, [['col', 5, TA, tex.gcol], ['splat', 7, T2, tex.splat]]); gl.uniform4fv(l.tile, tile); gl.bindVertexArray(vaoE()); gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.deleteFramebuffer(f); gl.bindVertexArray(null); gl.activeTexture(gl.TEXTURE0); gl.bindTexture(gl.TEXTURE_2D, tex.ground); gl.generateMipmap(gl.TEXTURE_2D); params(gl.TEXTURE_2D, gl.LINEAR_MIPMAP_LINEAR, gl.LINEAR, gl.CLAMP_TO_EDGE); sharp(gl.TEXTURE_2D, 2);
  }
  function target(w, h, depth) {
    const t = gl.createTexture(), f = gl.createFramebuffer(); gl.bindTexture(gl.TEXTURE_2D, t);
    gl.texImage2D(gl.TEXTURE_2D, 0, hdr ? gl.RGBA16F : gl.RGBA8, w, h, 0, gl.RGBA, hdr ? gl.HALF_FLOAT : gl.UNSIGNED_BYTE, null);
    for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, k, v);
    gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
    return { t, f, w, h };
  }
  function resize(w, h) {
    if (size[0] === w && size[1] === h && fb.msaa === msaa) return;
    size = [w, h];
    for (const x of [fb.main, ...(fb.b || [])]) if (x) { gl.deleteTexture(x.t); gl.deleteFramebuffer(x.f); }
    if (fb.ms) { gl.deleteFramebuffer(fb.ms); gl.deleteRenderbuffer(fb.rc); gl.deleteRenderbuffer(fb.rd); }
    gl.activeTexture(gl.TEXTURE0);
    fb.main = target(w, h); fb.b = []; fb.msaa = msaa;
    for (let i = 1; i <= 5; i++) fb.b.push(target(Math.max(2, w >> i), Math.max(2, h >> i)));
    fb.ms = gl.createFramebuffer(); fb.rc = gl.createRenderbuffer(); fb.rd = gl.createRenderbuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb.ms);
    const s = Math.min(msaa, gl.getParameter(gl.MAX_SAMPLES));
    for (const [r, f, a] of [[fb.rc, hdr ? gl.RGBA16F : gl.RGBA8, gl.COLOR_ATTACHMENT0], [fb.rd, gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT]]) {
      gl.bindRenderbuffer(gl.RENDERBUFFER, r); gl.renderbufferStorageMultisample(gl.RENDERBUFFER, s, f, w, h);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, a, gl.RENDERBUFFER, r);
    }
    if (gl.checkFramebufferStatus(gl.FRAMEBUFFER) !== gl.FRAMEBUFFER_COMPLETE && msaa) { msaa = 0; size = [0, 0]; resize(w, h); }
  }

  // Near and far copies are the same model here, so neighbours in the list go out in one call. holes: 0 solid models, 1 the ones with leaves.
  function batches2(l, list, holes) {
    gl.bindBuffer(gl.ARRAY_BUFFER, bufs.inst);
    for (let i = 0; i < list.length; i += 3) {
      const m = meshes[list[i]], o = list[i + 1] * 80; let n = list[i + 2];
      if (list[i + 3] === (list[i] | 1) && list[i + 3] !== list[i]) { n += list[i + 5]; i += 3; }
      if (!m || m.skip || !!m.holes !== holes) continue;
      gl.bindVertexArray(m.vao); gl.uniform1f(l.half_, m.half); gl.uniform1f(l.skin, m.skin);
      for (let k = 0; k < 5; k++) gl.vertexAttribPointer(7 + k, 4, gl.FLOAT, false, 80, o + k * 16);
      gl.drawElementsInstanced(gl.TRIANGLES, m.n, gl.UNSIGNED_SHORT, m.first, n);
    }
  }
  function models2(list, direct) {
    let l = use(progs.mesh); gl.uniform1f(l.direct, direct); bind(l, [['bones', 4, T2, tex.bones]]); batches2(l, list, false);
    l = use(progs.leaf); gl.uniform1f(l.direct, direct); bind(l, [['leaves', 3, T2, tex.leaves], ['bones', 4, T2, tex.bones]]); batches2(l, list, true);
  }
  // Straight to the screen in one pass.
  function draw2(w, h) {
    if (!tex.ground) return; const list = pull(), un = f32(W.buf_ptr(5), 360), wet = un[59] > -5; let l;
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, w, h); gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.disable(gl.BLEND); gl.disable(gl.SCISSOR_TEST);
    gl.clearColor(...[52, 53, 54].map(i => { const c = un[i] * un[171]; return Math.min(1, c * (2.51 * c + .03) / (c * (2.43 * c + .59) + .14)) ** .4545; }), 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    models2(list, 0);
    l = use(progs.land); bind(l, [['ground', 0, T2, tex.ground]]); gl.bindVertexArray(land.vao); gl.drawElements(gl.TRIANGLES, land.n, gl.UNSIGNED_SHORT, 0);
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false); gl.bindVertexArray(vaoE());
    if (wet) { l = use(progs.water); bind(l, [['hgt', 7, T2, tex.hgt]]); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); }
    const np = W.buf_len(2) / 12;
    if (np) { gl.bindVertexArray(vaoP); gl.bindBuffer(gl.ARRAY_BUFFER, bufs.part); gl.bufferData(gl.ARRAY_BUFFER, f32(W.buf_ptr(2), np * 12), gl.STREAM_DRAW); use(progs.part); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, np); }
    // Only weather made of small bits. The big sheets of mist would cost more than everything else.
    const k = un[172], storm = un[173], bits = storm > 0 ? 0 : [0, 260, 0, 160, 130, 0, 320, 0, 160, 0, 80][k]; if (bits) { use(progs.sky); gl.bindVertexArray(vaoE()); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, bits); }
    gl.disable(gl.BLEND); gl.depthMask(true); gl.bindVertexArray(null); gl.activeTexture(gl.TEXTURE0);
  }
  function batches(l, list, shadow) {
    gl.bindBuffer(gl.ARRAY_BUFFER, bufs.inst);
    for (let i = 0; i < list.length; i += 3) {
      const m = meshes[shadow ? list[i] | 1 : list[i]], o = list[i + 1] * 80;
      if (!m || (shadow && meshes[list[i] & ~1].leaf)) continue;
      gl.bindVertexArray(m.vao); gl.uniform1f(l.half_, m.half); gl.uniform1f(l.skin, m.skin);
      for (let k = 0; k < 5; k++) gl.vertexAttribPointer(7 + k, 4, gl.FLOAT, false, 80, o + k * 16);
      gl.drawElementsInstanced(gl.TRIANGLES, m.n, gl.UNSIGNED_SHORT, m.first, list[i + 2]);
    }
  }
  function use(p) { gl.useProgram(p.p); gl.uniform4fv(p.l.u, f32(W.buf_ptr(5), 360)); return p.l; }
  function pull() {
    gl.bindBuffer(gl.ARRAY_BUFFER, bufs.inst); gl.bufferData(gl.ARRAY_BUFFER, f32(W.buf_ptr(0), W.buf_len(0)), gl.STREAM_DRAW);
    return Array.from(u32(W.buf_ptr(1), W.buf_len(1)));
  }
  const T2 = 3553, TA = 35866;
  function bind(l, list) { for (const [name, unit, kind, t] of list) { gl.activeTexture(gl.TEXTURE0 + unit); gl.bindTexture(kind, t); gl.uniform1i(l[name], unit); } }
  const surf = () => [['sm', 0, T2, tex.sm], ['detail', 1, TA, tex.detail], ['rough', 2, TA, tex.rough], ['leaves', 3, T2, tex.leaves], ['bones', 4, T2, tex.bones]];
  function draw(cw, ch) {
    if (!ready || !tex.gcol || !land || gl.isContextLost()) return;
    if (lite) return draw2(cw, ch);
    const w = Math.max(2, Math.min(4096, Math.round(cw * scale))), h = Math.max(2, Math.min(4096, Math.round(ch * scale)));
    resize(w, h);
    const list = pull(); let l;
    gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.disable(gl.BLEND); gl.disable(gl.SCISSOR_TEST);
    if (quality > 0) {
      gl.bindFramebuffer(gl.FRAMEBUFFER, fb.sm); gl.viewport(0, 0, 2048, 2048); gl.clear(gl.DEPTH_BUFFER_BIT);
      l = use(progs.depth); gl.uniform1f(l.shadowPass, 1); bind(l, [['leaves', 3, T2, tex.leaves], ['bones', 4, T2, tex.bones]]);
      gl.enable(gl.POLYGON_OFFSET_FILL); gl.polygonOffset(1.5, 3); batches(l, list, true); gl.disable(gl.POLYGON_OFFSET_FILL);
    }
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb.ms); gl.viewport(0, 0, w, h);
    const un = f32(W.buf_ptr(5), 360), wet = un[59] > -5; gl.clearColor(un[52], un[53], un[54], 1); gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    const hq = quality > 1 ? 1 : 0, sh = quality > 0 ? 1 : 0;
    l = use(progs.mesh); gl.uniform1f(l.shadowPass, 0); gl.uniform1f(l.direct, 0); gl.uniform1f(l.useShadow, sh); gl.uniform1f(l.hq, hq); bind(l, surf()); batches(l, list);
    l = use(progs.land); gl.uniform1f(l.direct, 0); gl.uniform1f(l.useShadow, sh); gl.uniform1f(l.hq, hq); bind(l, [['sm', 0, T2, tex.sm], ['col', 5, TA, tex.gcol], ['nor', 6, TA, tex.gnor], ['splat', 7, T2, tex.splat]]);
    gl.uniform4fv(l.tile, tile); gl.bindVertexArray(land.vao); gl.drawElements(gl.TRIANGLES, land.n, gl.UNSIGNED_SHORT, 0);
    gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA); gl.depthMask(false); gl.bindVertexArray(vaoP);
    if (wet) { l = use(progs.water); gl.uniform1f(l.direct, 0); gl.uniform1f(l.useShadow, sh); bind(l, [['sm', 0, T2, tex.sm], ['hgt', 7, T2, tex.hgt]]); gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4); }
    const np = W.buf_len(2) / 12;
    if (np) { gl.bindBuffer(gl.ARRAY_BUFFER, bufs.part); gl.bufferData(gl.ARRAY_BUFFER, f32(W.buf_ptr(2), np * 12), gl.STREAM_DRAW); use(progs.part); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, np); }
    const k = un[172], storm = un[173]; if (k || storm > 0) { use(progs.sky); gl.bindVertexArray(vaoE()); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, Math.round((storm > 0 ? 700 : [0, 1300, 60, 620, 260, 0, 1500, 300, 420, 50, 150][k]) * [.4, .7, 1][quality])); }
    gl.disable(gl.BLEND); gl.depthMask(true);
    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, fb.ms); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, fb.main.f);
    gl.blitFramebuffer(0, 0, w, h, 0, 0, w, h, gl.COLOR_BUFFER_BIT, gl.NEAREST);
    gl.disable(gl.DEPTH_TEST); gl.activeTexture(gl.TEXTURE0); gl.bindVertexArray(vaoE());
    // Bloom pyramid.
    l = progs.down.l; gl.useProgram(progs.down.p); let src = fb.main;
    fb.b.forEach((d, i) => { gl.bindFramebuffer(gl.FRAMEBUFFER, d.f); gl.viewport(0, 0, d.w, d.h); gl.bindTexture(gl.TEXTURE_2D, src.t); gl.uniform1i(l.t, 0); gl.uniform2f(l.px, 1 / src.w, 1 / src.h); gl.uniform1f(l.first, i ? 0 : 1); gl.drawArrays(gl.TRIANGLES, 0, 3); src = d; });
    l = progs.up.l; gl.useProgram(progs.up.p); gl.uniform1i(l.t, 0); gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
    for (let i = fb.b.length - 1; i > 0; i--) { const d = fb.b[i - 1], s = fb.b[i]; gl.bindFramebuffer(gl.FRAMEBUFFER, d.f); gl.viewport(0, 0, d.w, d.h); gl.bindTexture(gl.TEXTURE_2D, s.t); gl.uniform2f(l.px, 1 / s.w, 1 / s.h); gl.drawArrays(gl.TRIANGLES, 0, 3); }
    gl.disable(gl.BLEND);
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.viewport(0, 0, cw, ch); l = use(progs.post);
    bind(l, [['t', 0, T2, fb.main.t], ['b', 1, T2, fb.b[0].t]]); gl.uniform1f(l.bloom, .15); gl.drawArrays(gl.TRIANGLES, 0, 3); gl.activeTexture(gl.TEXTURE0);
  }
  let empty; const vaoE = () => empty ||= gl.createVertexArray();
  // Studio shot straight to the canvas inside a pixel rectangle (portrait, shop icons, card packs).
  function studio(x, y, w, h, bg, keep) {
    if (!ready || gl.isContextLost()) return;
    const list = pull();
    gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.enable(gl.SCISSOR_TEST); gl.scissor(x, y, w, h); gl.viewport(x, y, w, h); gl.depthMask(true);
    if (bg) gl.clearColor(...bg, 1); gl.clear((keep ? 0 : gl.COLOR_BUFFER_BIT) | gl.DEPTH_BUFFER_BIT); gl.enable(gl.DEPTH_TEST); gl.disable(gl.BLEND);
    if (lite) { models2(list, 1); gl.bindVertexArray(null); gl.disable(gl.SCISSOR_TEST); return; }
    const l = use(progs.mesh); gl.uniform1f(l.shadowPass, 0); gl.uniform1f(l.direct, 1); gl.uniform1f(l.useShadow, 0); gl.uniform1f(l.hq, 1); bind(l, surf());
    batches(l, list); gl.bindVertexArray(null); gl.disable(gl.SCISSOR_TEST);
  }
  return { init, reset, core, map, setMap, inflate, get lite() { return lite; }, get gone() { return !gl || gl.isContextLost(); }, draw, studio, set: (q, s, m) => { quality = q; scale = s; msaa = m; }, get gl() { return gl; }, has: id => !!meshes[id * 2] };
})();
