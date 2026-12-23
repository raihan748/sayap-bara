uniform vec4 uTajuk; // jari tajuk, tinggi
out vec3 vW; out vec3 vN; out vec4 vC; out vec2 vU; flat out vec4 vS;
void main(){
  vec3 l=lokal(); float g=max(aN.w,0.0), t=uKam.w; vec3 p=hadap(l)*aI.w+aI.xyz;
  float f=t*1.15+aI.x*0.021+aI.z*0.017; vec2 ayun=vec2(sin(f)+0.4*sin(f*2.7),cos(f*0.8)*0.6)*0.10*g*g*l.y*0.12;
  p.xz+=ayun; p+=vec3(sin(t*3.1+p.x*1.7+p.z),sin(t*3.7+p.z*1.9),cos(t*2.9+p.x))*0.045*g;
  vW=p; vN=hadap(aN.xyz); vU=aU*uBesar.w; vC=vec4(aW.rgb*aW.rgb,aW.a);
  // pohon tidak boleh gelap oleh bayangannya sendiri: baca cahaya di sisi yang menghadap matahari
  vec2 a=normalize(uCahaya.xz+1e-4)*aI.w; float r=uTajuk.x;
  float s1=sinarSurya(petaUV(aI.xz+a*(r+4.0))), s2=sinarSurya(petaUV(aI.xz+a*(r+15.0)));
  float s=mix(s1,max(s1,s2),clamp(l.y/uTajuk.y*1.6,0.0,1.0))*bayangAwan(aI.xz);
  vS=vec4(aP.w-1.0,s,aJ.w,aJ.z); gl_Position=uVP*vec4(p,1.0);
}
