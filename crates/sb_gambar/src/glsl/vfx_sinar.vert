layout(location=0) in vec4 aA; // dari, tebal
layout(location=1) in vec4 aB; // ke, benih
layout(location=2) in vec4 aC; // warna
layout(location=3) in vec4 aD; // jenis
out vec3 vU; flat out vec4 vC; flat out vec4 vD;
void main(){
  float ujung=float(gl_VertexID>>1), sisi=float(gl_VertexID&1)*2.0-1.0; int j=int(aD.x+0.5);
  vec3 sumbu=aB.xyz-aA.xyz; float l=length(sumbu); vec3 u=sumbu/max(l,0.001);
  float W=aA.w*(j==1?6.0:j==0?2.5:2.0);
  vec3 p=mix(aA.xyz-u*W*0.3,aB.xyz+u*W*0.3,ujung), z=uKam.xyz-p; float d=length(z);
  vec3 s=cross(u,z); float n=length(s); s=n>0.001?s/n:vec3(1.0,0.0,0.0);
  float lebar=max(W,d*uLayar.w*(j==1?10.0:3.0));
  float x=mix(-W*0.3,l+W*0.3,ujung);
  vU=vec3(x,sisi,d); vC=aC; vD=vec4(aD.x,l,lebar,aB.w);
  gl_Position=uVP*vec4(p+s*sisi*lebar,1.0);
}
