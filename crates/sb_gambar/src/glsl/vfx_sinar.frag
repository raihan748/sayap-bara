in vec3 vU; flat in vec4 vC; flat in vec4 vD; out vec4 oC; // (meter sepanjang, sisi, jarak), (jenis, panjang, lebar, benih)
float acak(float n){ return fract(sin(n*12.9898+4.1414)*43758.5453); }
float gerigi(float x){ float i=floor(x); return mix(acak(i),acak(i+1.0),x-i)*2.0-1.0; }
void main(){
  float l=vD.y, x=clamp(vU.x/l,0.0,1.0), v=vU.y, t=uKam.w; int j=int(vD.x+0.5);
  float luar=max(-vU.x,vU.x-l)/(vD.z*0.3+0.001), ujung=smoothstep(1.0,0.0,luar);
  float inti=0.0, halo=0.0;
  if(j==0){
    float alir=0.88+0.12*sin(vU.x*1.7/max(vD.z,0.1)-t*14.0);
    inti=exp(-v*v*22.0)*alir; halo=exp(-v*v*4.0)*0.5*smoothstep(1.0,0.6,abs(v));
  } else if(j==1){
    float ruas=clamp(l/(vD.z*1.2),4.0,36.0), b=vD.w*17.0;
    float env=smoothstep(0.0,0.12,x)*smoothstep(1.0,0.88,x);
    float utama=(gerigi(x*ruas+b)*0.42+gerigi(x*ruas*2.7+b+51.0)*0.16)*env;
    float miring=max(fwidth(v),0.02), d=abs(v-utama);
    inti=smoothstep(0.07+miring,0.07-miring*0.5,d); halo=exp(-d*7.0)*0.55;
    for(int i=0;i<3;i++){
      float mulai=0.12+0.24*float(i)+acak(b+float(i))*0.14, s=(x-mulai)/0.24;
      if(s<0.0||s>1.0) continue;
      float pangkal=(gerigi(mulai*ruas+b)*0.42+gerigi(mulai*ruas*2.7+b+51.0)*0.16)*smoothstep(0.0,0.12,mulai)*smoothstep(1.0,0.88,mulai);
      float arah=acak(b+float(i)+9.0)<0.5?-1.0:1.0;
      float c=abs(v-pangkal-arah*s*0.55-gerigi(x*ruas*3.1+b+float(i)*13.0)*0.14*min(s*4.0,1.0));
      inti=max(inti,smoothstep(0.035+miring,0.035-miring*0.5,c)*(1.0-s)); halo=max(halo,exp(-c*11.0)*0.3*(1.0-s));
    }
    halo*=smoothstep(1.0,0.7,abs(v));
  } else {
    float d=abs(v-0.12*sin(x*6.28318*2.0+t*2.0+vD.w)*sin(3.14159*x));
    float aa=max(fwidth(v),0.02); inti=smoothstep(0.08+aa,0.08-aa,d);
    float kilau=pow(max(sin(vU.x*1.3-t*5.0+vD.w),0.0),24.0);
    halo=exp(-d*6.0)*(0.22+kilau*0.9)*smoothstep(1.0,0.6,abs(v));
  }
  float a=clamp(inti+halo,0.0,1.0)*ujung*vC.a*clamp((vU.z-0.6)/2.0,0.0,1.0); if(a<0.004) discard;
  vec3 c=mix(vC.rgb,vec3(1.0,0.97,0.90),inti*0.7);
  oC=vec4(c*a,a*0.65);
}
