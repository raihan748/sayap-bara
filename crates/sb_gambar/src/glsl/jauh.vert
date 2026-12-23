layout(location=0) in vec4 aI; layout(location=1) in vec4 aJ; // jenis, cermin, rona, pudar
uniform vec4 uTipe[6]; // setengah lebar, tinggi, tinggi tengah, jari tajuk
const float E[3]=float[3](0.05,0.60,1.25);
out vec2 vU; out vec3 vW; flat out vec3 vX; flat out vec3 vY; flat out vec3 vZ; flat out vec4 vS;
void main(){
  vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1)*2.0-1.0; vec4 t=uTipe[int(aJ.x)];
  vec3 p=aI.xyz+vec3(0.0,t.z*aI.w,0.0); vZ=normalize(uKam.xyz-p);
  float e=asin(clamp(vZ.y,-1.0,1.0))+(aJ.z-0.5)*0.15; int b=e<0.31?0:(e<0.93?1:2);
  vec3 kanan=normalize(cross(vec3(0.0,1.0,0.0),vZ)); vY=cross(vZ,kanan); vX=kanan*aJ.y;
  float hh=t.y*0.5*cos(E[b])+t.x*sin(E[b]); vW=p+(kanan*q.x*t.x+vY*q.y*hh)*1.06*aI.w;
  vU=(vec2(aJ.x,float(b))+vec2(q.x*aJ.y,q.y)*0.5+0.5)/vec2(6.0,3.0);
  vec2 a=normalize(uCahaya.xz+1e-4)*aI.w; float s1=sinarSurya(petaUV(aI.xz+a*(t.w+4.0))), s2=sinarSurya(petaUV(aI.xz+a*(t.w+15.0)));
  vS=vec4(mix(s1,max(s1,s2),0.75)*bayangAwan(aI.xz),aJ.z,aJ.w,aJ.x==5.0?0.0:1.0); gl_Position=uVP*vec4(vW,1.0);
}
