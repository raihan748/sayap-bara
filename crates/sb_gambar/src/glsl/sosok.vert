// Benda dan makhluk: matriks 3x4 per salinan, gerak tanpa tulang.
layout(location=0) in vec4 aP; layout(location=1) in vec4 aN; layout(location=2) in vec4 aW; layout(location=3) in vec2 aU;
layout(location=4) in vec4 aM0; layout(location=5) in vec4 aM1; layout(location=6) in vec4 aM2; layout(location=7) in vec4 aC;
layout(location=8) in vec4 aE; // nyala, luka, fase, cadangan
uniform vec4 uKecil, uBesar, uGerak, uLampu; // lampu: letak di model, kuat
out vec3 vW; out vec3 vN; out vec4 vC; out vec2 vU; flat out vec4 vS; flat out vec2 vE; out float vP; out float vL;

void bergerak(inout vec3 p, inout vec3 n, float fase){
  int jenis=int(uGerak.x+0.5);
  if(jenis==1){
    // sayap berputar di engselnya, sejajar sumbu z
    float sisi=p.x<0.0?-1.0:1.0, w=abs(p.x)-uGerak.y;
    if(w>0.0){
      float a=sin(fase)*uGerak.w*smoothstep(0.0,0.2,w), c=cos(a), s=sin(a), y=p.y, nx=n.x*sisi, ny=n.y;
      p.x=sisi*(uGerak.y+w*c-y*s); p.y=w*s+y*c;
      n.x=sisi*(nx*c-ny*s); n.y=nx*s+ny*c;
    }
  } else if(jenis==2){
    float w=max((p.y-uGerak.y)*uGerak.z,0.0), t=fase-w*4.0;
    vec2 d=vec2(sin(t+p.z*3.0),cos(t*0.8+p.x*3.0))*w*uGerak.w;
    p.xz+=d;
  } else if(jenis==3){
    float k=sin(fase)*uGerak.w;
    p*=vec3(1.0+k,1.0+k*0.6,1.0+k);
  }
}

void main(){
  vec3 l=uKecil.xyz+aP.xyz*uBesar.xyz, n=aN.xyz;
  bergerak(l,n,aE.z);
  vec4 t=vec4(l,1.0);
  vec3 kl=uLampu.xyz-l; float jl=dot(kl,kl); vL=uLampu.w/(1.0+jl*9.0)*(0.45+0.55*max(dot(n,kl)*inversesqrt(jl+1e-5),0.0))*(0.35+0.65*uWarna.w);
  vec3 p=vec3(dot(aM0,t),dot(aM1,t),dot(aM2,t)), pusat=vec3(aM0.w,aM1.w,aM2.w);
  vec3 cx=vec3(aM0.x,aM1.x,aM2.x), cy=vec3(aM0.y,aM1.y,aM2.y), cz=vec3(aM0.z,aM1.z,aM2.z);
  // dibagi kuadrat skala supaya arah permukaan tetap benar pada skala tak seragam
  vN=cx*(n.x/dot(cx,cx))+cy*(n.y/dot(cy,cy))+cz*(n.z/dot(cz,cz));
  float besar=length(cx);
  vW=p; vU=aU*uBesar.w*besar; vC=vec4(aW.rgb*aW.rgb*aC.rgb*aC.rgb,aW.a); vP=max(aN.w,0.0); vE=aE.xy;
  // hanya benda (tak bergerak) yang terkena bayangan medan; makhluk melayang di atasnya
  float s=1.0;
  if(uGerak.x<0.5){ vec2 a=normalize(uCahaya.xz+1e-4)*besar; s=sinarSurya(petaUV(pusat.xz+a*3.0)); }
  vS=vec4(aP.w-1.0,s*bayangAwan(pusat.xz),aC.a,0.0);
  gl_Position=uVP*vec4(p,1.0);
}
