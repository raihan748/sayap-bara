uniform sampler2D uNormal, uBahan; uniform highp sampler2D uTinggi;
uniform sampler2DArray uRinci;
in vec3 vW; out vec4 oC;
const vec3 RUMPUT_A[7]=vec3[7](vec3(0.034,0.092,0.015),vec3(0.520,0.290,0.070),vec3(0.020,0.110,0.035),vec3(0.620,0.690,0.820),vec3(0.022,0.018,0.018),vec3(0.022,0.150,0.085),vec3(0.100,0.062,0.160));
const vec3 RUMPUT_B[7]=vec3[7](vec3(0.088,0.142,0.024),vec3(0.800,0.500,0.130),vec3(0.060,0.190,0.045),vec3(0.820,0.850,0.920),vec3(0.048,0.036,0.032),vec3(0.070,0.300,0.150),vec3(0.210,0.150,0.310));
const vec3 RUMPUT_C[7]=vec3[7](vec3(0.020,0.066,0.016),vec3(0.420,0.200,0.055),vec3(0.012,0.075,0.040),vec3(0.420,0.520,0.760),vec3(0.012,0.010,0.012),vec3(0.010,0.095,0.085),vec3(0.055,0.032,0.110));
const vec3 RUMPUT_D[7]=vec3[7](vec3(0.165,0.148,0.046),vec3(0.880,0.640,0.230),vec3(0.150,0.200,0.050),vec3(0.860,0.700,0.790),vec3(0.090,0.055,0.040),vec3(0.200,0.330,0.110),vec3(0.330,0.270,0.420));
const vec3 BATU_A[7]=vec3[7](vec3(0.118,0.104,0.096),vec3(0.250,0.075,0.030),vec3(0.110,0.125,0.120),vec3(0.070,0.095,0.170),vec3(0.012,0.010,0.011),vec3(0.130,0.120,0.170),vec3(0.040,0.022,0.075));
const vec3 BATU_B[7]=vec3[7](vec3(0.262,0.226,0.190),vec3(0.660,0.300,0.100),vec3(0.360,0.360,0.300),vec3(0.230,0.290,0.430),vec3(0.070,0.048,0.040),vec3(0.360,0.320,0.380),vec3(0.170,0.105,0.260));
const vec3 LUMUT[7]=vec3[7](vec3(0.085,0.130,0.040),vec3(0.720,0.430,0.130),vec3(0.030,0.140,0.040),vec3(0.800,0.840,0.920),vec3(0.045,0.030,0.028),vec3(0.035,0.230,0.120),vec3(0.260,0.200,0.380));
const vec3 TANAH_A[7]=vec3[7](vec3(0.400,0.265,0.140),vec3(0.780,0.600,0.300),vec3(0.640,0.540,0.360),vec3(0.230,0.500,0.660),vec3(0.085,0.072,0.070),vec3(0.520,0.430,0.330),vec3(0.450,0.420,0.580));
const vec3 TANAH_B[7]=vec3[7](vec3(0.560,0.430,0.255),vec3(0.640,0.420,0.180),vec3(0.860,0.780,0.560),vec3(0.360,0.420,0.520),vec3(0.045,0.038,0.040),vec3(0.600,0.520,0.420),vec3(0.300,0.250,0.420));
const vec3 HUTAN_A[7]=vec3[7](vec3(0.022,0.054,0.013),vec3(0.028,0.085,0.018),vec3(0.008,0.062,0.026),vec3(0.040,0.095,0.125),vec3(0.018,0.012,0.010),vec3(0.006,0.085,0.060),vec3(0.030,0.016,0.062));
const vec3 HUTAN_B[7]=vec3[7](vec3(0.062,0.092,0.022),vec3(0.085,0.170,0.030),vec3(0.035,0.140,0.040),vec3(0.200,0.300,0.380),vec3(0.065,0.035,0.018),vec3(0.030,0.190,0.100),vec3(0.095,0.045,0.160));
void main(){
  vec2 uv=petaUV(vW.xz); vec3 rel=vW-uKam.xyz; float d=length(rel); vec3 rd=rel/d;
  vec4 nt=texture(uNormal,uv), b=texture(uBahan,uv);
  // di luar Arunika saluran sawah menandai es, lahar, atau retakan cahaya
  const int p=PULAU; float khusus=b.a; if(p!=0) b.a=0.0;
  vec3 n; n.xz=nt.xy*2.0-1.0; n.y=sqrt(max(1.0-dot(n.xz,n.xz),0.02));
  vec4 m=texture(uDerau,vW.xz/760.0), m2=texture(uDerau,vW.zx/143.0);
  float jauh=smoothstep(30.0,190.0,d);

  // rincian permukaan; rumput dan batu memakai dua ukuran supaya ulangannya tidak terlihat
  vec4 rg=mix(texture(uRinci,vec3(vW.xz/5.4,RUMPUT)),texture(uRinci,vec3(vW.zx/37.0,HUTAN)),0.20+jauh*0.55);
  vec4 rt=texture(uRinci,vec3(vW.xz/5.2,TANAH));
  vec4 rh=texture(uRinci,vec3(vW.xz/mix(7.0,26.0,step(260.0,d)),HUTAN));
  vec4 rs=mix(texture(uRinci,vec3(vW.xz/8.0,SAWAH)),texture(uRinci,vec3(vW.zx/31.0,HUTAN)),smoothstep(60.0,260.0,d)*0.6);
  float sisi=smoothstep(0.35,0.65,abs(n.x)/(abs(n.x)+abs(n.z)+0.001));
  // batu dibaca dari samping; ukuran dekat dan jauh berbaur supaya tidak berjajar
  vec2 sb=mix(vW.xy,vW.zy,step(0.5,sisi))+m2.rg*9.0; float sj=smoothstep(90.0,420.0,d);
  vec4 rb=mix(texture(uRinci,vec3(sb/11.0,BATU)),texture(uRinci,vec3(sb.yx/vec2(118.0,83.0),BATU)),0.30+0.70*sj);

  // berbaur menurut tinggi: kerikil muncul di sela rumput, bukan memudar
  float g=max(1.0-b.r-b.g-b.b*0.85-b.a,0.0);
  vec4 w=vec4(b.r,b.g,b.b*0.85,b.a); vec4 hh=vec4(rb.a,rt.a,rh.a,rs.a);
  float hg=rg.a; vec4 q=w+hh*0.45*step(0.02,w); float qg=(g+hg*0.45*step(0.02,g));
  float t=max(max(max(q.x,q.y),max(q.z,q.w)),qg)-0.22;
  q=max(q-t,0.0); qg=max(qg-t,0.0); float s=1.0/(q.x+q.y+q.z+q.w+qg); q*=s; qg*=s;

  // warna (linear)
  vec3 rumput=mix(RUMPUT_A[p],RUMPUT_B[p],smoothstep(0.25,0.80,m.r));
  rumput=mix(rumput,RUMPUT_C[p],smoothstep(0.38,0.80,m2.g)*0.75);
  rumput=mix(rumput,RUMPUT_D[p],smoothstep(0.56,0.86,m.b*0.6+m2.r*0.4)*0.6);
  // angin berjalan sebagai gelombang terang di padang
  float angin=texture(uDerau,vW.xz/95.0-uKam.w*vec2(0.055,0.021)).r; rumput*=0.84+0.42*smoothstep(0.35,0.75,angin);
  // bunga liar berkelompok
  float kebun=(p==0||p==5?1.0:0.0)*smoothstep(0.58,0.72,m2.a)*(1.0-smoothstep(40.0,150.0,d)); vec4 bg=texture(uDerau,vW.xz/3.1);
  rumput=mix(rumput,mix(vec3(0.75,0.62,0.12),vec3(0.80,0.70,0.72),step(0.5,m.g)),kebun*smoothstep(0.80,0.90,bg.b*0.55+rg.a*0.5)*0.9);
  float lapis=sin(vW.y*0.11+m2.r*4.0+m.g*7.0)*0.5+0.5;
  vec3 batu=mix(BATU_A[p],BATU_B[p],lapis*0.45+m2.g*0.55);
  batu=mix(batu,LUMUT[p],smoothstep(0.60,0.92,n.y)*smoothstep(0.35,0.7,m2.b)*0.8);
  vec3 tanah=mix(TANAH_A[p],TANAH_B[p],smoothstep(6.0,2.0,vW.y));
  tanah*=1.0-0.45*smoothstep(1.1,0.1,vW.y);
  vec3 hutan=mix(HUTAN_A[p],HUTAN_B[p],m2.r);
  // tiap undakan sawah punya umur padi sendiri: tergenang, muda, atau siap panen
  float tg=vW.y;
  if(b.a>0.05){ // tinggi asli per piksel, supaya undakan tetap tajam di kejauhan
    vec2 p=uv*vec2(textureSize(uTinggi,0))-0.5, f=fract(p); ivec2 i=ivec2(floor(p));
    #define H(a,c) texelFetch(uTinggi,i+ivec2(a,c),0).r
    tg=mix(mix(H(0,0),H(1,0),f.x),mix(H(0,1),H(1,1),f.x),f.y);
  }
  float sela=abs(fract(tg/4.0+0.5)-0.5), datar=1.0-smoothstep(0.07,0.17,sela), undak=floor(tg/4.0+0.5);
  float umur=fract(sin(undak*12.989+floor(m.g*3.0)*4.7)*43758.5);
  vec3 padi=umur<0.80 ? mix(vec3(0.030,0.105,0.014),vec3(0.088,0.175,0.022),umur*1.25) : vec3(0.235,0.170,0.036);
  // pematang terang di bibir undakan, dinding rumput di bawahnya
  padi=mix(mix(vec3(0.044,0.078,0.018),vec3(0.185,0.165,0.062),1.0-smoothstep(0.17,0.30,sela)),padi,datar);
  float genang=b.a*datar*step(umur,0.30)*smoothstep(0.75,0.95,b.a);

  vec3 al=rumput*rg.r*1.55*qg+batu*rb.r*1.45*q.x+tanah*rt.r*1.25*q.y+hutan*rh.r*1.7*q.z+padi*rs.r*1.55*q.w;
  al*=0.86+0.28*m2.r;

  // lekuk halus dari rincian
  vec2 dn=(rg.yz*qg+rt.yz*q.y+rh.yz*q.z+rs.yz*q.w)-0.5*(qg+q.y+q.z+q.w);
  vec3 nb=n; nb.xz+=dn*1.1*(1.0-jauh*0.55);
  vec2 db=(rb.yz-0.5)*2.0*q.x; nb+=mix(vec3(db.x,db.y,0.0),vec3(0.0,db.y,db.x),sisi); nb=normalize(nb);

  float sinar=sinarSurya(uv)*bayangAwan(vW.xz); float ndl=max(dot(nb,uCahaya.xyz),0.0);
  if(d<500.0) sinar*=bayangNaga(vW);
  float ao=nt.z*(0.72+0.28*dot(vec2(qg,1.0-qg),vec2(rg.a,dot(q,hh)/max(1.0-qg,0.01))));
  vec3 amb=mix(uAmbB.rgb,uAmbA.rgb,nb.y*0.5+0.5)*ao;
  // rumput dan padi ikut tembus cahaya saat matahari di depan
  float tembus=(qg+q.w)*pow(max(dot(rd,uCahaya.xyz),0.0),3.0)*0.55*sinar;
  vec3 c=al*(uWarna.rgb*(ndl*sinar+tembus)+amb);
  c=tampil(c); float pijar=0.0;

  if(genang>0.01){ // petak tergenang memantulkan langit
    vec2 r=texture(uDerau,vW.xz/11.0+uKam.w*0.012).rg-0.5; vec3 nn=normalize(vec3(r.x*0.05,1.0,r.y*0.05)); vec3 rr=reflect(rd,nn); rr.y=abs(rr.y);
    float f=0.12+0.88*pow(1.0-max(dot(-rd,nn),0.0),4.0); float rumpun=smoothstep(0.35,0.7,rs.a)*(1.0-smoothstep(120.0,420.0,d)*0.6);
    vec3 air=mix(vec3(0.20,0.24,0.17)*(0.4+0.6*(1.0-uWarna.w)),langit(rr),f); float kilau=pow(max(dot(rr,uCahaya.xyz),0.0),500.0)*sinar;
    air+=uPijar.rgb*kilau*1.5; pijar=kilau*genang*(1.0-rumpun); c=mix(c,air,genang*(1.0-rumpun*0.85));
  }
  if(p==3&&khusus>0.3){ // es danau memantulkan langit
    vec3 rr=reflect(rd,normalize(vec3((m2.r-0.5)*0.04,1.0,(m2.g-0.5)*0.04))); rr.y=abs(rr.y);
    float f=0.10+0.75*pow(1.0-max(-rd.y,0.0),4.0), kilau=pow(max(dot(rr,uCahaya.xyz),0.0),300.0)*sinar, es=smoothstep(0.3,0.8,khusus)*smoothstep(0.85,0.97,n.y);
    c=mix(c,langit(rr),f*es)+uPijar.rgb*kilau*es; pijar=kilau*es*0.6;
  }
  if(p==4||p==6){
    float denyut=0.82+0.18*sin(uKam.w*1.4+m.g*20.0);
    // urat halus di tanah datar di sela aliran utama
    float urat=smoothstep(0.022,0.004,abs(m2.b-0.5))*smoothstep(0.55,0.70,m.r)*smoothstep(0.80,0.95,n.y)*step(2.0,vW.y)*(1.0-smoothstep(250.0,900.0,d));
    float nyala=max(smoothstep(0.12,0.65,khusus),urat*0.8);
    if(nyala>0.01){
      float alir=texture(uDerau,vW.xz/53.0+uKam.w*vec2(0.009,0.014)).r;
      vec3 lv=p==4 ? mix(vec3(0.62,0.07,0.01),vec3(1.0,0.66,0.14),smoothstep(0.32,0.68,alir)) : mix(vec3(0.55,0.28,0.95),vec3(1.0,0.86,0.55),smoothstep(0.35,0.70,alir));
      lv*=denyut; if(p==4) lv=mix(lv,vec3(0.10,0.03,0.02),smoothstep(0.56,0.72,m2.g)*0.7);
      c=mix(c,lv,nyala); pijar=nyala*denyut*(p==4?0.75:0.65)*(1.0-0.6*smoothstep(500.0,2500.0,d));
    }
  }
  oC=vec4(kabut(c,rel),pijar);
}
