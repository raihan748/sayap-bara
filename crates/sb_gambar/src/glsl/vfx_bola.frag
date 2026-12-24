in vec3 vW; flat in vec4 vA; flat in vec4 vC; flat in vec3 vD; out vec4 oC;
float acak(vec3 p){ return fract(sin(dot(p,vec3(12.99,78.23,37.72)))*43758.5453); }
float derau(vec3 p){
  vec3 i=floor(p), f=fract(p); f=f*f*(3.0-2.0*f); vec2 e=vec2(1.0,0.0);
  return mix(mix(mix(acak(i),acak(i+e.xyy),f.x),mix(acak(i+e.yxy),acak(i+e.xxy),f.x),f.y),mix(mix(acak(i+e.yyx),acak(i+e.xyx),f.x),mix(acak(i+e.yxx),acak(i+e.xxx),f.x),f.y),f.z);
}
void main(){
  vec3 rd=normalize(vW-uKam.xyz), oc=uKam.xyz-vA.xyz; float r=vA.w, b=dot(oc,rd);
  vec3 dekat=oc-rd*b; float h=length(dekat), q=h/r, t=uKam.w; int j=int(vD.x+0.5);
  float w=fwidth(q)+0.004; bool dalam=length(oc)<r;
  if(q>vD.z||(b>0.0&&!dalam)) discard;
  float kena=dalam?1.0:smoothstep(1.0+w,1.0-w,q), s=sqrt(max(r*r-h*h,0.0));
  vec3 n=normalize(dekat+rd*(dalam?s:-s)); vec3 pinggir=dekat/max(h,0.001);
  float muka=abs(dot(n,rd)), tepi=1.0-muka, habis=smoothstep(vD.z,mix(1.0,vD.z,0.4),q), luar=max(q-1.0,0.0);
  vec3 c=vec3(0.0), sinar=vec3(0.0); float a=0.0, pijar=0.0; // badan (warna, alfa) dan cahaya tambahan
  if(j==0){
    float g=derau(n*6.0+vec3(0.0,t*0.25,0.0))*0.6+derau(n*14.0-vec3(t*0.4))*0.4;
    c=mix(vC.rgb*vec3(0.95,0.55,0.30),mix(vC.rgb,vec3(1.0,0.96,0.72),0.75),smoothstep(0.30,0.72,g))*(0.72+0.28*muka)+vC.rgb*tepi*tepi*0.5; a=kena;
    float lidah=derau(pinggir*4.0+vec3(t*0.5-luar*3.0));
    pijar=exp(-luar*(7.0-5.0*lidah))*(1.0-kena)*habis; sinar=mix(vC.rgb,vec3(1.0,0.85,0.45),exp(-luar*9.0))*pijar;
  } else if(j==1){
    c=vec3(0.012,0.008,0.028); a=kena;
    float serat=derau(pinggir*5.0+vec3(0.0,t*0.12,luar))*0.7+derau(pinggir*13.0-vec3(t*0.08))*0.3;
    float mahkota=(exp(-luar*22.0)+exp(-luar*(5.5-4.0*serat))*serat*0.8)*(1.0-kena)*habis;
    vec3 sumbu=normalize(cross(vec3(0.0,1.0,0.0),-rd)+vec3(0.0,0.9,0.0)); float berlian=exp(-dot(dekat/r-sumbu,dekat/r-sumbu)*45.0);
    pijar=min(mahkota+berlian*1.3,1.0); sinar=mix(vC.rgb,vec3(1.0,0.97,0.90),exp(-luar*16.0)*0.7+berlian)*pijar;
  } else if(j==2){
    vec3 g=floor(n*3.2+0.5); float f=acak(g); vec3 m=normalize(n+vec3(acak(g+1.0),acak(g+2.0),acak(g+3.0))*0.7-0.35);
    float kilau=pow(max(dot(reflect(rd,m),uCahaya.xyz),0.0),18.0);
    c=mix(vC.rgb*(0.55+0.45*f),vec3(0.92,0.98,1.0),tepi*tepi+kilau); a=kena*(0.72+0.25*tepi);
    sinar=vec3(0.8,0.93,1.0)*kilau*kena*0.6; pijar=kilau*kena*0.6+exp(-luar*9.0)*(1.0-kena)*0.35*habis; sinar+=vC.rgb*exp(-luar*9.0)*(1.0-kena)*0.35*habis;
  } else if(j==3){
    vec3 g=n+vec3(derau(n*3.0+t*1.3),derau(n*3.0+7.0-t),derau(n*3.0+19.0+t*0.7))*0.35-0.17;
    vec3 m=normalize(g); vec3 bias=refract(rd,m,0.75); vec3 pantul=reflect(rd,m); float f=0.08+0.92*pow(tepi,3.0);
    c=mix(langit(bias)*mix(vec3(1.0),vC.rgb,0.75),langit(vec3(pantul.x,abs(pantul.y),pantul.z)),f); a=kena*(0.78+0.2*f);
    float kilau=pow(max(dot(pantul,uCahaya.xyz),0.0),60.0)+pow(max(dot(pantul,normalize(vec3(-0.4,0.8,0.3))),0.0),30.0)*0.5;
    sinar=(vec3(1.0)*kilau+vC.rgb*tepi*0.35)*kena; pijar=(kilau*0.6+tepi*0.2)*kena;
  } else if(j==4){
    float u=derau(n*3.5+vec3(t*1.7,0.0,-t))+derau(n*8.0-vec3(t*2.3))*0.45;
    float urat=pow(clamp(1.0-abs(u-0.72)*4.5,0.0,1.0),3.0);
    c=vC.rgb*(0.22+0.5*tepi); a=kena*0.82;
    float lompat=pow(clamp(1.0-abs(derau(pinggir*5.0+vec3(t*3.0,q*4.0,0.0))-0.5)*9.0,0.0,1.0),2.0)*(1.0-kena)*habis;
    pijar=min(urat*kena+lompat+exp(-luar*7.0)*(1.0-kena)*0.35*habis,1.0); sinar=mix(vC.rgb,vec3(0.95,0.97,1.0),urat*kena+lompat*0.6)*pijar;
  } else if(j==5){
    vec3 g=dekat/r; float u=derau(g*2.6+vec3(0.0,-t*0.6,t*0.3)); float v=derau(g*5.0+u*2.0+vec3(t*0.4));
    vec3 ungu=mix(vec3(0.42,0.14,0.72),vC.rgb,0.5);
    c=mix(vec3(0.035,0.015,0.11),ungu,smoothstep(0.42,0.85,v)*0.8+tepi*tepi*0.6);
    a=max(kena*0.95,smoothstep(vD.z,0.85,q+(0.6-v)*0.6)*(0.4+0.6*v))*habis;
    pijar=pow(clamp(1.0-abs(v-0.55)*6.0,0.0,1.0),2.0)*0.45*habis; sinar=mix(ungu,vec3(0.75,0.55,1.0),0.5)*pijar;
  } else if(j==6){
    vec2 p=vec2(atan(n.z,n.x)*2.5465+t*0.25,asin(clamp(n.y,-1.0,1.0))*2.5465); // 16 sel melingkar
    vec2 s=abs(fract(p)-0.5); vec2 e=vec2(s.x+s.y-0.5,s.x-s.y)*0.7071;
    float kawung=length(vec2(e.x/0.30,e.y/0.17))-1.0; float aa=0.07+fwidth(n.x+n.y+n.z)*4.0;
    float garis=smoothstep(aa*2.0,aa*0.5,abs(kawung))*smoothstep(1.0,0.82,abs(n.y));
    float rim=pow(tepi,2.5); c=vC.rgb; a=kena*(0.05+rim*0.45);
    pijar=(rim*0.8+garis*(0.12+rim*0.6))*kena; sinar=mix(vC.rgb,vec3(1.0,0.95,0.78),rim*0.6)*pijar;
  } else {
    // dari dekat bening, supaya pecahan arang di dalamnya terlihat; dari jauh padat, supaya selalu terbaca
    float padat=smoothstep(64.0,16.0,r/max(length(oc)*uLayar.w,1e-6));
    float inti=smoothstep(1.0,0.2,q)*padat, denyut=0.92+0.08*sin(t*14.0);
    c=mix(vC.rgb,vec3(1.0,0.98,0.90),inti); a=kena*mix(0.10+0.45*tepi*tepi,1.0,padat);
    pijar=exp(-luar*2.6)*(1.0-kena)*habis*denyut; sinar=vC.rgb*pijar;
  }
  a=clamp(a,0.0,1.0)*vC.a; sinar*=vC.a; pijar=clamp(pijar*vC.a,0.0,1.0);
  vec3 hasil=c*a+sinar*(1.0-a*0.5);
  float alfa=clamp(a*mix(0.15,0.8,vD.y)+pijar*mix(0.15,0.6,vD.y),0.0,1.0);
  // bagian yang menutup tetap menutup, sekalipun nyalanya kecil
  alfa=max(alfa,a); if(alfa<0.004&&max(hasil.r,max(hasil.g,hasil.b))<0.004) discard;
  oC=vec4(hasil,alfa);
}
