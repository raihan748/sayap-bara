uniform vec4 uTajuk;
out vec3 vW; out vec3 vN; out vec4 vC; out vec2 vU; flat out vec4 vS; out float vP;
void main(){
  vec3 l=lokal(); vU=aU*uBesar.w; float t=uKam.w, fase=aI.x*0.31+aI.z*0.17;
  // kain berkibar makin jauh dari palangnya; kedua sisinya bergerak bersama
  if(abs(aP.w-1.0-TENUN)<0.5){ vec3 a=aN.xyz*(aN.x+aN.z*0.6<0.0?-1.0:1.0); float j=clamp(vU.x,0.0,3.5); l+=a*(sin(t*1.9+fase-j*1.5)*0.10+sin(t*3.1+fase*2.0+l.y)*0.04)*j; }
  // perahu terayun ombak
  if(uTajuk.y>0.5){ float g=sin(t*0.75+fase)*0.035, h=sin(t*0.6+fase*1.7)*0.018; l+=vec3(-l.y*g,l.x*g-l.z*h+sin(t*0.9+fase)*0.22,l.y*h); }
  vec3 p=hadap(l)*aI.w+aI.xyz; vW=p; vN=hadap(aN.xyz); vC=vec4(aW.rgb*aW.rgb,aW.a); vP=aN.w;
  vec2 a=normalize(uCahaya.xz+1e-4)*aI.w; float s=sinarSurya(petaUV(aI.xz+a*(uTajuk.x+5.0)));
  vS=vec4(aP.w-1.0,s*bayangAwan(aI.xz),aJ.w,aJ.z); gl_Position=uVP*vec4(p,1.0);
}
