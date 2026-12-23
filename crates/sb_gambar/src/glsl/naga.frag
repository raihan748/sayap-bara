uniform sampler2D uA,uB; uniform vec4 uDaya; // isi pamungkas, bukaan rahang, tahap, kekuatan tubuh cahaya
uniform vec4 uSisik, uSelaput, uMotif; // rona linear, w = kekuatan pengganti
in vec3 vW; in vec3 vN; in vec4 vC; in vec2 vU; flat in float vJ; in float vS; out vec4 oC;
void main(){
  vec3 rel=vW-uKam.xyz; float d=length(rel); vec3 rd=rel/d, n0=normalize(vN); vec4 t=texture(uA,vU), k=texture(uB,vU); float nyala=clamp((t.a-0.1)/0.9,0.0,1.0);
  bool mata=abs(vJ-2.0)<0.5, sayap=abs(vJ-1.0)<0.5, kain=vJ>2.5;
#if HANTU
  // tubuh cahaya: tepi menyala dan motif; warna sudah dikalikan kekuatan, alfa = bloom
  float tepi=pow(1.0-min(abs(dot(n0,rd)),1.0),2.0), alir=0.82+0.18*sin(uKam.w*3.0-vU.y*26.0+vU.x*9.0);
  float tubuh=(0.07+0.9*tepi+(kain?0.0:0.6*nyala))*alir*uDaya.w;
  if(tubuh<0.004) discard;
  oC=vec4(tampil(uMotif.rgb*tubuh*1.3)*exp(-d/2500.0),clamp((0.03+0.35*tepi+0.25*nyala)*uDaya.w,0.0,0.8));
#else
  // rona diganti, terang-gelap dan rinciannya tetap
  vec3 al=pow(t.rgb,vec3(2.2));
  if(!mata&&!kain){
    float terang=dot(al,vec3(0.2126,0.7152,0.0722)); vec4 dasar=sayap?uSelaput:uSisik;
    vec3 ganti=dasar.rgb*min(terang/0.12,2.0)+vec3(0.18*smoothstep(0.3,0.75,terang));
    al=mix(al,ganti,dasar.a);
    al=mix(al,uMotif.rgb*min(terang/0.4,1.5),nyala*uMotif.a*(sayap?1.0:0.6));
  }
  // purba: garis emas di sepanjang pinggang dan pada motif sayap
  float emas=0.0;
  if(uDaya.z>1.5&&!mata&&!kain){
    float g=vU.y*4.0; float p=(g-0.66)/0.018, r=(g-0.72)/0.009; emas=sayap?smoothstep(0.55,0.9,nyala):(vU.y<0.25?max(exp(-p*p),exp(-r*r)):0.0);
    al=mix(al,vec3(1.0,0.66,0.16),emas);
  }
  al*=vC.rgb;
  if(mata){ // iris menyala dengan celah pupil tegak
    float r=length(vU), celah=smoothstep(0.16,0.06,abs(vU.x-0.12)-0.10*(1.0-vU.y*vU.y)); vec3 iris=mix(vec3(1.0,0.72,0.10),vec3(0.95,0.22,0.02),smoothstep(0.2,0.85,r)); iris*=0.75+0.5*texture(uDerau,vec2(atan(vU.y,vU.x)*0.9,r*0.12)).b;
    vec3 c=mix(iris,vec3(0.02,0.005,0.0),max(celah,smoothstep(0.80,0.95,r))); c+=smoothstep(0.20,0.05,length(vU-vec2(0.34,0.40)))*0.9; oC=vec4(kabut(c*(0.80+0.6*uWarna.w),rel),(1.0-celah)*smoothstep(0.95,0.5,r)*(0.25+0.45*uWarna.w+0.3*uDaya.x)); return;
  }
  // garis singgung dari turunan layar
  vec3 dx=dFdx(vW), dy=dFdy(vW); vec2 ux=dFdx(vU), uy=dFdy(vU); vec3 px=cross(dy,n0), py=cross(n0,dx); vec3 T=px*ux.x+py*uy.x, B=px*ux.y+py*uy.y;
  float q=inversesqrt(max(max(dot(T,T),dot(B,B)),1e-14)); vec2 m=(k.xy-0.5)*2.0*(1.0-smoothstep(30.0,90.0,d)); vec3 n=normalize(n0+(kain?vec3(0.0):(T*m.x+B*m.y)*q*(sayap?0.45:0.95)));
  if(dot(n0,rd)>0.0) n=-n;
  vec3 L=uCahaya.xyz; float nl=dot(n,L), ndv=max(-dot(n,rd),0.0), fr=pow(1.0-ndv,4.0); float sinar=vS*mix(1.0,bayangNaga(vW+n*0.10+L*0.12),0.9);
  float ao=vC.a*(kain||sayap?1.0:mix(0.55,1.08,k.z)); vec3 amb=mix(uAmbB.rgb,uAmbA.rgb,n.y*0.5+0.5)*ao;
  vec3 c=al*(uWarna.rgb*max(nl,0.0)*sinar+amb*1.12);
  if(sayap){ float tembus=max(-nl,0.0)*0.62+pow(max(dot(rd,L),0.0),4.0)*0.35; c+=al*vec3(1.25,0.85,0.55)*uWarna.rgb*tembus*vS; }
  // kilap sisik dan garis tepi yang menangkap langit
  vec3 h=normalize(L-rd); float nh=max(dot(n,h),0.0), kasar=sayap?18.0:(kain?10.0:46.0); c+=uWarna.rgb*(0.035+0.5*fr)*pow(nh,kasar)*(sayap?0.35:(kain?0.12:1.15))*sinar*step(0.0,nl);
  c+=(langit(reflect(rd,n))*0.16+uWarna.rgb*max(dot(rd,L)*0.5+0.5,0.0)*0.10)*fr*(sayap?0.5:1.0)*ao;
  // bara dari dalam: menyala mengikuti isi pamungkas, berdenyut ke luar sepanjang sayap
  float denyut=0.72+0.28*sin(uKam.w*3.2-vU.y*26.0+vU.x*9.0); float isi=sayap?(0.10*uWarna.w+uDaya.x*uDaya.x*1.0):(0.16*uWarna.w+0.06+uDaya.x*0.75+uDaya.y*0.5);
  float e=kain?0.0:nyala*isi*denyut*(1.0+0.45*uDaya.z); vec3 bara=mix(vec3(2.6,0.62,0.08),vec3(2.8,1.35,0.34),sayap?0.8:nyala*0.5); c+=mix(bara,uMotif.rgb*2.8,uMotif.a)*e*1.7;
  c+=vec3(0.55,0.34,0.06)*emas*(0.7+0.3*denyut);
  oC=vec4(kabut(tampil(c),rel),clamp(e*0.95+emas*0.25,0.0,1.0));
#endif
}
