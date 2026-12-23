uniform sampler2D uNormal, uA, uDerau; uniform vec4 uJejak;
in vec3 vW; out vec4 oC;
const vec3 DASAR[7]=vec3[7](vec3(0.020,0.255,0.430),vec3(0.050,0.230,0.330),vec3(0.000,0.330,0.420),vec3(0.035,0.150,0.320),vec3(0.035,0.040,0.055),vec3(0.0),vec3(0.055,0.025,0.150));
const vec3 DANGKAL[7]=vec3[7](vec3(0.150,0.700,0.640),vec3(0.260,0.640,0.520),vec3(0.080,0.850,0.720),vec3(0.400,0.680,0.800),vec3(0.180,0.120,0.100),vec3(0.0),vec3(0.280,0.160,0.520));
const vec3 PASIR[7]=vec3[7](vec3(0.800,0.830,0.640),vec3(0.940,0.740,0.420),vec3(0.820,0.940,0.760),vec3(0.780,0.880,0.940),vec3(0.190,0.130,0.100),vec3(0.0),vec3(0.640,0.540,0.820));
void main(){
  vec3 rel=vW-uKam.xyz; float d=length(rel); vec3 rd=rel/d; vec2 p=vW.xz; float t=uKam.w;
  vec2 n1=texture(uA,p/21.0+t*vec2(0.024,0.014)).yz-0.5, n2=texture(uA,p.yx/57.0-t*vec2(0.010,0.015)).yz-0.5, n3=texture(uA,p/290.0+t*0.003).yz-0.5;
  float dekat=1.0-smoothstep(120.0,1300.0,d);
  int pl=pulau();
  if(pl==5){ // Langit Mega: lautan awan, bukan air
    float a=texture(uDerau,p/820.0+t*vec2(0.0016,0.0009)).r*0.65+texture(uDerau,p.yx/230.0-t*0.0022).g*0.35;
    float gumpal=smoothstep(0.28,0.74,a+(n2.x+n3.y)*0.10), s=max(dot(rd,uCahaya.xyz),0.0);
    vec3 cc=mix(uCakra.rgb*vec3(0.70,0.76,0.90),mix(uCakra.rgb,vec3(1.0),0.75*(1.0-uWarna.w)),gumpal)+uPijar.rgb*(0.10+0.25*s*s*s)*gumpal;
    oC=vec4(kabut(min(cc,vec3(1.0)),rel),0.0); return;
  }
  vec3 n=normalize(vec3((n1.x*dekat+n2.x*0.9+n3.x*0.6)*0.55,1.0,(n1.y*dekat+n2.y*0.9+n3.y*0.6)*0.55));
  vec2 uv=petaUV(p); vec2 luar=abs(uv-0.5); float dalamPeta=step(max(luar.x,luar.y),0.499);
  float dal=mix(14.0,(0.7778-textureLod(uNormal,uv,0.0).a)*18.0,dalamPeta);
  float sinar=mix(1.0,sinarSurya(uv),dalamPeta)*bayangAwan(p); if(d<500.0) sinar*=bayangNaga(vW);

  float siang=1.0-uWarna.w; vec3 lum=mix(vec3(0.20,0.27,0.42),mix(vec3(0.62,0.68,0.80),vec3(1.0),sinar),siang);
  lum*=mix(vec3(1.0),0.55+0.6*uPijar.rgb,0.35*siang);
  vec3 dasar=DASAR[pl], dangkal=DANGKAL[pl], pasir=PASIR[pl];
  float k=exp(-max(dal,0.0)*0.24); vec3 badan=mix(dasar,dangkal,k); badan=mix(badan,pasir,smoothstep(0.62,0.98,k)*0.55);
  float kau=texture(uA,p/9.0+n1*0.4+t*0.02).a; badan+=vec3(0.20,0.24,0.16)*smoothstep(0.42,0.75,kau)*smoothstep(0.35,0.8,k)*dekat*sinar*siang;
  badan*=lum; badan+=vec3(0.02,0.12,0.11)*lum*max(0.0,dot(n.xz,uCahaya.xz)*2.0+0.2);

  float f=0.025+0.975*pow(1.0-max(dot(-rd,n),0.0),5.0); vec3 rr=reflect(rd,n); rr.y=abs(rr.y)+0.02;
  vec3 c=mix(badan,langit(normalize(rr)),clamp(f,0.0,0.92));
  vec3 hh=normalize(uCahaya.xyz-rd); float kilau=pow(max(dot(n,hh),0.0),260.0)*sinar*smoothstep(-0.02,0.1,uCahaya.y);
  c+=(uPijar.rgb*0.5+0.5)*kilau*1.6*mix(1.0,0.6,uWarna.w);

  float fn=texture(uA,p/15.0-t*0.02).a, ombak=0.5+0.5*sin(dal*2.4+t*1.2+n3.x*14.0);
  float buih=smoothstep(1.9,0.2,dal)*smoothstep(0.30,0.58,fn+ombak*0.36)+smoothstep(0.5,0.0,dal)*0.75;
  buih+=smoothstep(0.60,0.86,fn+n3.y*0.6)*0.20*dekat;
  if(uJejak.w>0.01){ vec2 q=p-uJejak.xy; float r=length(q); buih+=uJejak.w*smoothstep(14.0,3.0,r)*smoothstep(0.25,0.6,fn+0.3*sin(r*2.2-t*9.0))*0.9; }
  buih=clamp(buih,0.0,0.92); c=mix(c,vec3(0.97,1.0,1.0)*lum,buih);
  oC=vec4(kabut(c,rel),clamp(kilau*1.1*(1.0-buih),0.0,1.0));
}
