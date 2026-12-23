// Cahaya, ambien, dan kabut mengikuti rumah.frag.
uniform sampler2DArray uRinci; in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vU; flat in vec4 vS; flat in vec2 vE; in float vP; in float vL; out vec4 oC;
void main(){
  if(hilang(vS.z)) discard;
  vec3 rel=vW-uKam.xyz; float d=length(rel); vec3 rd=rel/d, n=normalize(vN); float b=vS.x;
  float sk=b==KAYU||b==BATU?0.55:0.42; vec4 t=texture(uRinci,vec3(vU*sk,max(b,0.0))); float ada=step(-0.5,b);
  vec3 dx=dFdx(vW), dy=dFdy(vW); vec2 ux=dFdx(vU), uy=dFdy(vU); vec3 px=cross(dy,n), py=cross(n,dx);
  vec3 T=px*ux.x+py*uy.x, B=px*ux.y+py*uy.y; float k=inversesqrt(max(max(dot(T,T),dot(B,B)),1e-12)); vec2 m=(t.yz-0.5)*ada*(1.0-smoothstep(90.0,260.0,d));
  n=normalize(n+(T*m.x+B*m.y)*k*1.9);
  vec3 al=vC.rgb*mix(1.0,0.38+t.r*1.02,ada);
  float sinar=vS.y; if(d<250.0) sinar*=bayangNaga(vW);
  float ndl=max(dot(n,uCahaya.xyz),0.0); vec3 h=normalize(uCahaya.xyz-rd); float kilap=pow(max(dot(n,h),0.0),24.0)*0.10*(b==SISIK?1.0:0.4);
  vec3 amb=mix(uAmbB.rgb*1.25,uAmbA.rgb,n.y*0.5+0.5)*vC.a;
  vec3 c=al*(uWarna.rgb*ndl*sinar*mix(0.6,1.0,vC.a)+amb)+uWarna.rgb*kilap*sinar;
  // cahaya lentera di tangannya sendiri
  c+=al*vec3(1.55,0.78,0.30)*vL;
  // mata, retakan, dan inti: selalu terbaca, makin terang dan berpendar menurut nyala
  float nyala=clamp(vE.x,0.0,1.0);
  c=mix(c,al*(1.0+2.2*nyala),vP);
  vec3 layar=mix(tampil(c),vec3(1.0),vE.y*0.85);
  oC=vec4(kabut(layar,rel),max(vP*nyala*0.85,vE.y*0.35));
}
