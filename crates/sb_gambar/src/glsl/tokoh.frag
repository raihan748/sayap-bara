uniform sampler2D uA,uB;
#ifdef MUSUH
flat in vec4 vR; flat in vec4 vK; in float vP;
#define uRona vR
#define uKeadaan vK
#define uLampu vec4(0.0)
#else
uniform vec4 uRona, uKeadaan, uLampu;
#endif
// rona dan alfa; nyala, luka, kulit manusia, skala; letak lentera dan kuatnya
in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vU; flat in float vJ; in float vS; out vec4 oC;
void main(){
  if(hilang(uRona.a)) discard;
  vec3 rel=vW-uKam.xyz; float d=length(rel); vec3 rd=rel/d, n0=normalize(vN); if(dot(n0,rd)>0.35) n0=-n0;
  vec4 t=texture(uA,vU), k=texture(uB,vU); vec3 dx=dFdx(vW), dy=dFdy(vW); vec2 ux=dFdx(vU), uy=dFdy(vU);
  bool daun=vJ>0.5&&vJ<1.5, es=vJ>1.5&&vJ<2.5, kulit=vJ<0.5; // 3: jaring jauh, warnanya di titik
  vec3 al=(kulit?pow(t.rgb,vec3(2.2)):vec3(1.0))*vC.rgb*uRona.rgb, n=n0;
  float pijar=kulit?clamp((t.a-0.1)/0.9,0.0,1.0):0.0, kasar=kulit?clamp(k.w,0.06,1.0):(es?0.14:0.62), ao=vC.a*(kulit?k.z:1.0);
#ifdef MUSUH
  if(vJ>2.5) pijar=vP;
#endif
  if(kulit){ // kemiringan dari Blender, dibingkai turunan layar
    vec3 px=cross(dy,n0), py=cross(n0,dx), T=px*ux.x+py*uy.x, B=px*ux.y+py*uy.y;
    float q=inversesqrt(max(max(dot(T,T),dot(B,B)),1e-16)); vec2 m=(k.xy-0.5)*4.0*(1.0-smoothstep(25.0,80.0,d/uKeadaan.w));
    n=normalize(n0+(T*m.x+B*m.y)*q);
  }
  vec3 L=uCahaya.xyz; float nl=dot(n,L), ndv=clamp(-dot(n,rd),0.02,1.0), fr=pow(1.0-ndv,5.0);
  float tx=min(2.0/(512.0*max(length(vec3(uBayangM[0].x,uBayangM[1].x,uBayangM[2].x)),1e-5)),0.3);
  float sinar=vS*bayangNaga(vW+n0*tx*1.6+L*tx*1.8);
  // kulit manusia: cahaya merembes sedikit melewati batas gelap, merah lebih jauh
  vec3 lebar=vec3(0.22,0.11,0.07)*uKeadaan.z; vec3 dif=max((vec3(nl)+lebar)/(1.0+lebar),0.0);
  vec3 amb=mix(uAmbB.rgb*1.15,uAmbA.rgb,n.y*0.5+0.5)*ao;
  // di bayang bukit atau senja, langit tetap mengisi wajahnya dan menggaris tepinya
  float teduh=1.0-sinar*clamp(nl*2.0,0.0,1.0), depan=0.55+0.45*ndv;
  vec3 c=al*(uWarna.rgb*dif*sinar*mix(0.62,1.0,ao)+amb*(1.12+1.05*teduh*depan)+uWarna.rgb*(0.10*teduh*depan*ao));
  c+=(uAmbA.rgb*0.55+uWarna.rgb*0.10)*pow(1.0-ndv,3.0)*ao*(0.35+0.65*max(n.y*0.5+0.5,0.0));
  if(daun) c+=al*vec3(1.15,1.05,0.45)*uWarna.rgb*max(-nl,0.0)*0.55*sinar;
  // kilap menurut kekasaran bahan
  vec3 h=normalize(L-rd); float nh=max(dot(n,h),0.0), a=kasar*kasar, a2=a*a, f=nh*nh*(a2-1.0)+1.0;
  float kilap=min(a2/(3.14159*f*f)*0.25/max(mix(ndv,1.0,a)*mix(max(nl,0.0),1.0,a),0.05),24.0)*(0.04+0.96*pow(1.0-max(dot(h,-rd),0.0),5.0));
  c+=uWarna.rgb*kilap*max(nl,0.0)*sinar*3.0;
  float pantul=(0.04+0.96*fr)*(1.0-kasar)*(1.0-kasar)*ao; c+=langit(reflect(rd,n))*pantul*(es?2.2:1.0);
  c+=uWarna.rgb*max(dot(rd,L)*0.5+0.5,0.0)*0.12*fr*ao*vS;
  if(es){ // bilah es: tembus cahaya, tepinya terang
    vec3 tembus=langit(refract(rd,n,0.78)); c=c*0.45+tembus*al*0.55+al*(0.06+0.40*uKeadaan.x)*(0.30+fr); pijar=0.0;
  }
  vec3 kl=uLampu.xyz-vW; float jl=dot(kl,kl)/(uKeadaan.w*uKeadaan.w);
  c+=al*vec3(1.55,0.78,0.30)*uLampu.w/(1.0+jl*9.0)*(0.30+0.70*max(dot(n,kl)*inversesqrt(dot(kl,kl)+1e-6),0.0))*(0.35+0.65*uWarna.w)*mix(0.5,1.0,ao);
  float nyala=uKeadaan.x; c=mix(c,al*(1.0+2.6*nyala),pijar);
  // kena pukul: cahaya hangat menggaris tepinya, ukirannya tetap terbaca walau dihujani api
  float kena=uKeadaan.y*(0.12+0.62*pow(1.0-clamp(dot(n,-rd),0.0,1.0),1.8));
  vec3 layar=1.0-(1.0-clamp(tampil(c),0.0,1.0))*(1.0-kena*vec3(1.0,0.88,0.66));
  oC=vec4(kabut(layar,rel),clamp(max(max(pijar*(0.25+0.65*nyala),uKeadaan.y*0.10),es?(0.05+0.35*fr)*nyala:0.0),0.0,1.0));
}
