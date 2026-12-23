uniform sampler2D uA; uniform sampler2DArray uRinci; uniform float uTepi;
in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vU; flat in vec4 vS; out vec4 oC;
void main(){
  vec4 t=texture(uA,vU), k=texture(uRinci,vec3(vU,max(vS.x,0.0))); float daun=step(vS.x,-0.5);
  vec2 g=fwidth(vU)*512.0; float jenjang=max(log2(max(g.x,g.y)),0.0); float a=t.a*(1.0+jenjang*0.28);
  a=mix(1.0,clamp((a-0.45)/max(fwidth(a),0.02)+0.5,0.0,1.0),daun);
  if(a<uTepi||hilang(vS.z)) discard;
  vec3 al=mix(vC.rgb*(0.45+k.r*0.95),t.rgb*t.rgb*vC.rgb,daun); vec3 n=normalize(vN);
#if PANGGANG==1
  oC=vec4(sqrt(al),1.0);
#elif PANGGANG==2
  oC=vec4((mat3(uBayangM)*n)*0.5+0.5,vC.a);
#else
  al=lapisi(mix(al,ronaDaun(al,vS.w),daun),n);
  vec3 rel=vW-uKam.xyz; vec3 c=terangDaun(al,n,normalize(rel),vC.a,vS.y,daun);
  oC=vec4(kabut(tampil(c),rel),a);
#endif
}
