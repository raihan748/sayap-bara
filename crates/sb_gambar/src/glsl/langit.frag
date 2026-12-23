uniform sampler2D uDerau; in vec2 vU; out vec4 oC;
float acak(vec3 p){ return fract(sin(dot(p,vec3(12.99,78.23,37.72)))*43758.5453); }
void main(){
  vec4 h=uBalik*vec4(vU*2.0-1.0,1.0,1.0); vec3 rd=normalize(h.xyz/h.w);
  vec3 c=langit(rd); float naik=max(rd.y,0.0), nt=uWarna.w, a=0.0;
  const int pl=PULAU;
  // bintang terakhir masih tinggal di atas saat fajar
  float bintang=max(nt,0.85*smoothstep(0.13,0.0,abs(uMatahari.y))*smoothstep(0.10,0.55,rd.y));
  if(bintang>0.02&&rd.y>0.0){
    vec3 g=floor(rd*170.0), f=fract(rd*170.0)-0.5; float k=acak(g);
    float s=step(pl==6?0.9900:0.9968,k)*smoothstep(0.42,0.0,length(f))*(0.55+0.45*sin(uKam.w*2.0+k*900.0))*(0.4+0.6*fract(k*7919.0));
    c+=vec3(0.85,0.92,1.0)*s*bintang*smoothstep(0.0,0.25,rd.y)*1.9; a+=s*bintang*0.35;
    vec2 bp=vec2(rd.x+rd.z*0.4,rd.y-rd.z*0.7); float bima=texture(uDerau,bp*0.55).r*0.65+texture(uDerau,bp*1.7).g*0.35;
    float pita=exp(-pow((rd.x*0.6+rd.z*0.5-rd.y*0.35+0.1)*3.2,2.0));
    c+=mix(vec3(0.13,0.15,0.34),vec3(0.42,0.32,0.46),pita)*smoothstep(0.42,0.85,bima)*(0.25+pita)*nt*naik*0.8;
  }
  if(pl==3&&nt>0.05&&rd.y>0.02){ // aurora: tirai hijau ke merah muda
    vec2 q=rd.xz/(rd.y+0.35); float liuk=texture(uDerau,q*0.17+uKam.w*0.0025).r;
    float tirai=pow(0.5+0.5*sin(q.x*3.1+q.y*1.3+liuk*11.0+uKam.w*0.05),7.0)*(0.45+0.9*texture(uDerau,vec2(q.x*1.9+liuk,q.y*0.21)).g);
    float k=tirai*nt*smoothstep(0.02,0.22,rd.y)*smoothstep(0.95,0.35,rd.y);
    c+=mix(vec3(0.10,0.85,0.55),vec3(0.75,0.30,0.70),smoothstep(0.18,0.62,rd.y))*k*0.75; a+=k*0.22;
  }
  if(pl==6&&rd.y>0.0){ // retakan cahaya di langit malam abadi
    vec2 q=rd.xz/(rd.y+0.4); float u=texture(uDerau,q*0.31+0.37).r+(texture(uDerau,q*1.3).g-0.5)*0.10;
    float k=smoothstep(0.014,0.001,abs(u-0.52))*smoothstep(0.45,0.68,texture(uDerau,q*0.12+0.8).b)*smoothstep(0.05,0.3,rd.y);
    k*=0.75+0.25*sin(uKam.w*0.9+q.x*7.0);
    c+=vec3(0.90,0.70,1.0)*k; a+=k*0.6;
  }
  float sd=dot(rd,uMatahari.xyz), siang=1.0-nt;
  float cakram=smoothstep(0.99930,0.99958,sd)*siang; c+=vec3(1.0,0.94,0.80)*cakram*1.2+uPijar.rgb*pow(max(sd,0.0),420.0)*0.55*siang; a+=cakram+pow(max(sd,0.0),900.0)*0.5*siang;
  float md=dot(rd,uBulan.xyz);
  if(md>0.98){ float m=smoothstep(0.99950,0.99964,md); float k=texture(uDerau,rd.xz*7.0).g; c=mix(c,vec3(0.95,0.94,0.84)*(0.70+0.42*k),m*(0.25+0.75*nt)); c+=vec3(0.34,0.40,0.56)*pow(md,700.0)*nt*0.7; a+=m*nt*0.55; }
  // awan tipis tinggi, searah angin
  if(rd.y>0.015){
    vec2 p=rd.xz/(rd.y+0.16); float n=texture(uDerau,p*vec2(0.055,0.10)+uKam.w*0.0007).r*0.62+texture(uDerau,p.yx*vec2(0.30,0.11)-uKam.w*0.0011).b*0.40;
    float k=smoothstep(pl==4?0.34:pl==1?0.66:0.50,0.92,n)*smoothstep(0.015,0.28,rd.y); float s=max(dot(rd,uCahaya.xyz),0.0);
    vec3 cc=mix(uCakra.rgb,vec3(1.0),0.55*siang)+uPijar.rgb*0.35*s*s*s; if(pl==4) cc=mix(vec3(0.16,0.12,0.13),uCakra.rgb*0.8,n*0.5);
    c=mix(c,cc,k*(pl==4?0.85:0.55)*(1.0-0.55*nt));
  }
  // butiran halus menghapus garis-garis gradasi
  c+=(acak(vec3(gl_FragCoord.xy,1.0))-0.5)/200.0;
  oC=vec4(c,clamp(a,0.0,1.0));
}
