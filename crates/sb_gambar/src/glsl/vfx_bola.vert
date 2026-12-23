layout(location=0) in vec4 aA; // tengah, jari
layout(location=2) in vec4 aC; // warna
layout(location=3) in vec4 aD; // jenis, nyala
out vec3 vW; flat out vec4 vA; flat out vec4 vC; flat out vec3 vD;
void main(){
  vec2 k=vec2(gl_VertexID&1,gl_VertexID>>1)*2.0-1.0; int j=int(aD.x+0.5);
  vec3 p=aA.xyz, z=uKam.xyz-p; float d=length(z); z=d>0.001?z/d:vec3(0.0,0.0,1.0);
  // peluru tidak pernah lebih kecil dari beberapa piksel
  float r=j==7?max(aA.w,d*uLayar.w*5.0):aA.w;
  float luas=j==0?1.9:j==1?2.2:j==7?2.4:j==5?1.6:j==6?1.04:1.4;
  vec3 kanan=cross(vec3(0.0,1.0,0.0),z); float n=length(kanan); kanan=n>0.001?kanan/n:vec3(1.0,0.0,0.0); vec3 atas=cross(z,kanan);
  float R=r*luas, depan=d-r; vec3 w;
  if(depan>1.0&&R<d*0.9){ float s=depan*R/sqrt(d*d-R*R); w=uKam.xyz-z*depan+(kanan*k.x+atas*k.y)*s; }
  // kamera di dalam atau menempel: tutup seluruh pandangan
  else w=uKam.xyz-z*1.0+(kanan*k.x+atas*k.y)*6.0;
  vW=w; vA=vec4(p,r); vC=aC; vD=vec3(aD.x,aD.y,luas);
  gl_Position=uVP*vec4(w,1.0);
}
