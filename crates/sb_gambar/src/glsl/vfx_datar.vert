layout(location=0) in vec4 aA; // tengah, jari
layout(location=1) in vec4 aB; // normal, putar
layout(location=2) in vec4 aC; // warna
layout(location=3) in vec4 aD; // motif (-1 cincin), tebal, buka
out vec2 vU; out vec3 vR; flat out vec4 vC; flat out vec4 vD;
void main(){
  vec2 k=vec2(gl_VertexID&1,gl_VertexID>>1)*2.0-1.0; vec3 n=aB.xyz;
  vec3 x=normalize(cross(abs(n.y)<0.99?vec3(0.0,1.0,0.0):vec3(0.0,0.0,1.0),n)), y=cross(n,x);
  float s=aD.x<-0.5?aA.w+aD.y*3.0:aA.w*1.08;
  vU=k*s/aA.w; vec3 w=aA.xyz+(x*k.x+y*k.y)*s; vR=w-uKam.xyz; vC=aC; vD=vec4(aD.x,aD.y/aA.w,aD.z,aB.w);
  gl_Position=uVP*vec4(w,1.0);
}
