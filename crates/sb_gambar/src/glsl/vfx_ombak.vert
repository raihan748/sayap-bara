// Dinding air melengkung dari nomor titik: 32 lajur x 8 tingkat.
layout(location=0) in vec4 aA; // dasar tengah, lebar
layout(location=1) in vec4 aB; // arah (datar), tinggi
layout(location=2) in vec4 aC; // warna
out vec2 vU; out vec3 vR; flat out vec4 vC; flat out vec2 vD;
void main(){
  int i=gl_VertexID/6, c=gl_VertexID%6;
  vec2 o=vec2(c==1||c==2||c==4?1.0:0.0,c==2||c==4||c==5?1.0:0.0);
  vec2 uv=(vec2(float(i%32),float(i/32))+o)/vec2(32.0,8.0);
  float s=uv.x*2.0-1.0, h=uv.y, t=uKam.w; vec3 arah=aB.xyz, kanan=vec3(-arah.z,0.0,arah.x);
  float env=(1.0-s*s*s*s)*(0.86+0.14*sin(s*9.0+t*2.3));
  // punggung menggulung ke depan, sayap tertinggal di belakang
  float maju=aB.w*(sin(h*2.4)*0.28+pow(h,4.0)*0.42)-s*s*aA.w*0.14+sin(s*13.0-t*3.1+h*3.0)*aB.w*0.04;
  float naik=aB.w*env*(h-pow(h,6.0)*0.16);
  vec3 p=aA.xyz+kanan*s*aA.w*0.5+vec3(0.0,naik,0.0)+arah*maju;
  vU=vec2(s*aA.w*0.5,h); vR=p-uKam.xyz; vC=aC; vD=vec2(s,aB.w);
  gl_Position=uVP*vec4(p,1.0);
}
