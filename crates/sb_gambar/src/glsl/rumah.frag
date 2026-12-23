uniform sampler2DArray uRinci; uniform vec4 uLapis; in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vU; flat in vec4 vS; in float vP; out vec4 oC;
void main(){
  if(hilang(vS.z)) discard;
  vec3 rel=vW-uKam.xyz; float d=length(rel); vec3 rd=rel/d, n=normalize(vN); float b=vS.x;
  float sk=b==KAYU||b==JERAMI?0.55:(b==SISIK?0.42:(b==UKIRAN?0.46:(b==TENUN?0.36:0.30))); vec4 t=texture(uRinci,vec3(vU*sk,max(b,0.0))); float ada=step(-0.5,b);
  // arah permukaan dari turunan layar, jadi model tidak perlu menyimpan garis singgung
  vec3 dx=dFdx(vW), dy=dFdy(vW); vec2 ux=dFdx(vU), uy=dFdy(vU); vec3 px=cross(dy,n), py=cross(n,dx);
  vec3 T=px*ux.x+py*uy.x, B=px*ux.y+py*uy.y; float k=inversesqrt(max(max(dot(T,T),dot(B,B)),1e-12)); vec2 m=(t.yz-0.5)*ada*(1.0-smoothstep(90.0,260.0,d));
  n=normalize(n+(T*m.x+B*m.y)*k*1.9);
  vec3 al=vC.rgb*mix(1.0,0.38+t.r*1.02,ada)*(0.88+0.24*vS.w);
  if(b>UKIRAN-0.5){
    // tiga tingkat warna: dasar gelap, warna bidang, dan garis emas; pada batu hanya terang gelapnya
    float besar=max(vC.r,max(vC.g,vC.b)), jenuh=1.0-min(vC.r,min(vC.g,vC.b))/max(besar,0.01), warna=smoothstep(0.66,0.82,jenuh);
    vec3 emas=besar>0.45?vec3(0.30,0.035,0.02):vec3(0.72,0.48,0.17); vec3 u=mix(vC.rgb*0.30,vC.rgb*1.15,smoothstep(0.16,0.42,t.r));
    al=mix(vC.rgb*(0.52+0.75*t.r),mix(u,emas,smoothstep(0.60,0.86,t.r)*(b==TENUN?0.9:0.75)),warna);
  }
  if(b<TENUN-0.5) al=mix(al,uLapis.rgb,uLapis.w*smoothstep(0.30,0.85,n.y)*(1.0-vP));
  float sinar=vS.y; if(d<250.0) sinar*=bayangNaga(vW);
  float ndl=max(dot(n,uCahaya.xyz),0.0); vec3 h=normalize(uCahaya.xyz-rd); float kilap=pow(max(dot(n,h),0.0),24.0)*0.10*(b==SISIK?1.0:0.4);
  vec3 amb=mix(uAmbB.rgb*1.25,uAmbA.rgb,n.y*0.5+0.5)*vC.a;
  vec3 c=al*(uWarna.rgb*ndl*sinar*mix(0.6,1.0,vC.a)+amb)+uWarna.rgb*kilap*sinar;
  // jendela dan lampion: redup di siang hari, hangat di malam hari
  float nyala=vP*smoothstep(0.02,0.55,uWarna.w+smoothstep(0.32,0.0,abs(uCahaya.y))*0.35), kedip=0.93+0.07*sin(uKam.w*3.0+vS.w*40.0+vW.x);
  c=mix(c,mix(vec3(0.05,0.032,0.02),c,0.25),vP*(1.0-nyala)); c+=vec3(2.1,1.02,0.34)*nyala*kedip;
  // cahaya tungku membias ke tiang dan lantai di dekat tanah
  c+=al*vec3(1.4,0.55,0.16)*uWarna.w*(1.0-vC.a)*0.55;
  oC=vec4(kabut(tampil(c),rel),nyala*0.62);
}
