layout(location=0) in vec4 aA; // tempat, jari
layout(location=1) in vec4 aB; // arah gerak, putar
layout(location=2) in vec4 aC; // warna
layout(location=3) in vec4 aD; // jenis, nyala, benih
out vec2 vU; flat out vec4 vC; flat out vec3 vD;
void main(){
  vec2 k=vec2(gl_VertexID&1,gl_VertexID>>1)*2.0-1.0; vec3 p=aA.xyz;
  vec3 z=uKam.xyz-p; float d=length(z); z/=max(d,0.001);
  vec3 kanan=cross(vec3(0.0,1.0,0.0),z); float n=length(kanan); kanan=n>0.001?kanan/n:vec3(1.0,0.0,0.0); vec3 atas=cross(z,kanan);
  float kecil=d*uLayar.w*1.2, r=max(aA.w,kecil), muncul=mix(1.0,aA.w/r,0.6);
  // melembut saat menyentuh kamera
  muncul*=clamp((d-0.8)/(aA.w*1.5+2.0),0.0,1.0);
  vec2 o=mat2(cos(aB.w),sin(aB.w),-sin(aB.w),cos(aB.w))*k*r; vec3 x=kanan, y=atas;
  if(aD.x>5.5&&aD.x<6.5){
    vec3 v=aB.xyz-z*dot(aB.xyz,z); float l=length(v);
    if(l>0.001){ y=v/l; x=cross(y,z); o=k*vec2(r*0.6,r*(1.0+min(l*0.12,4.0))); } else o*=vec2(0.6,1.6);
  }
  vU=k; vC=vec4(aC.rgb,aC.a*muncul); vD=aD.xyz;
  gl_Position=vC.a<0.004?vec4(2.0,2.0,2.0,1.0):uVP*vec4(p+x*o.x+y*o.y,1.0);
}
