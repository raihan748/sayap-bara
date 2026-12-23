uniform sampler2D uNormal, uBahan;
uniform sampler2DArray uRinci;
in vec3 vW; out vec4 oC;
void main(){
  vec2 uv=petaUV(vW.xz); vec3 rel=vW-uKam.xyz; float d=length(rel); vec3 rd=rel/d;
  vec4 nt=texture(uNormal,uv), b=texture(uBahan,uv);
  vec3 n; n.xz=nt.xy*2.0-1.0; n.y=sqrt(max(1.0-dot(n.xz,n.xz),0.02));
  vec4 m=texture(uDerau,vW.xz/760.0), m2=texture(uDerau,vW.zx/143.0);
  float jauh=smoothstep(30.0,190.0,d);

  // rincian permukaan; rumput dan batu memakai dua ukuran supaya ulangannya tidak terlihat
  vec4 rg=mix(texture(uRinci,vec3(vW.xz/4.6,RUMPUT)),texture(uRinci,vec3(vW.zx/31.0,RUMPUT)),jauh*0.75);
  vec4 rt=texture(uRinci,vec3(vW.xz/5.2,TANAH));
  vec4 rh=texture(uRinci,vec3(vW.xz/mix(7.0,26.0,step(260.0,d)),HUTAN));
  vec4 rs=texture(uRinci,vec3(vW.xz/9.0,SAWAH));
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
  vec3 rumput=mix(vec3(0.060,0.150,0.022),vec3(0.150,0.215,0.036),smoothstep(0.25,0.80,m.r));
  rumput=mix(rumput,vec3(0.040,0.118,0.026),smoothstep(0.42,0.85,m2.g)*0.75);
  rumput=mix(rumput,vec3(0.225,0.205,0.062),smoothstep(0.60,0.90,m.b*0.6+m2.r*0.4)*0.55);
  float lapis=sin(vW.y*0.11+m2.r*4.0+m.g*7.0)*0.5+0.5;
  vec3 batu=mix(vec3(0.118,0.104,0.096),vec3(0.262,0.226,0.190),lapis*0.45+m2.g*0.55);
  batu=mix(batu,vec3(0.085,0.130,0.040),smoothstep(0.60,0.92,n.y)*smoothstep(0.35,0.7,m2.b)*0.8);
  vec3 tanah=mix(vec3(0.400,0.265,0.140),vec3(0.560,0.430,0.255),smoothstep(6.0,2.0,vW.y));
  tanah*=1.0-0.45*smoothstep(1.1,0.1,vW.y);
  vec3 hutan=mix(vec3(0.040,0.095,0.020),vec3(0.105,0.150,0.035),m2.r);
  // tiap undakan sawah punya umur padi sendiri: tergenang, muda, atau siap panen
  float datar=smoothstep(0.90,0.985,n.y), undak=floor(vW.y/4.0+0.25);
  float umur=fract(sin(undak*12.989+floor(m.g*3.0)*4.7)*43758.5);
  vec3 padi=umur<0.62 ? mix(vec3(0.085,0.225,0.026),vec3(0.175,0.300,0.040),umur*1.6) : vec3(0.400,0.300,0.062);
  padi=mix(vec3(0.150,0.180,0.050),padi,datar);
  float genang=b.a*datar*step(umur,0.30)*smoothstep(0.75,0.95,b.a);

  vec3 al=rumput*rg.r*1.55*qg+batu*rb.r*1.45*q.x+tanah*rt.r*1.25*q.y+hutan*rh.r*1.7*q.z+padi*rs.r*1.55*q.w;
  al*=0.86+0.28*m2.r;

  // lekuk halus dari rincian
  vec2 dn=(rg.yz*qg+rt.yz*q.y+rh.yz*q.z+rs.yz*q.w)-0.5*(qg+q.y+q.z+q.w);
  vec3 nb=n; nb.xz+=dn*1.1*(1.0-jauh*0.55);
  vec2 db=(rb.yz-0.5)*2.0*q.x; nb+=mix(vec3(db.x,db.y,0.0),vec3(0.0,db.y,db.x),sisi); nb=normalize(nb);

  float sinar=sinarSurya(uv)*bayangAwan(vW.xz); float ndl=max(dot(nb,uCahaya.xyz),0.0);
  if(d<60.0) sinar*=bayangNaga(vW);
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
  oC=vec4(kabut(c,rel),pijar);
}
