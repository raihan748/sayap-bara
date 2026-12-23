uniform vec4 uTajuk;
out vec3 vW; out vec3 vN; out vec4 vC; out vec2 vU; flat out vec4 vS; out float vP;
void main(){
  vec3 l=lokal(), p=hadap(l)*aI.w+aI.xyz; vW=p; vN=hadap(aN.xyz); vU=aU*uBesar.w; vC=vec4(aW.rgb*aW.rgb,aW.a); vP=aN.w;
  vec2 a=normalize(uCahaya.xz+1e-4)*aI.w; float s=sinarSurya(petaUV(aI.xz+a*(uTajuk.x+5.0)));
  vS=vec4(aP.w-1.0,s*bayangAwan(aI.xz),aJ.w,aJ.z); gl_Position=uVP*vec4(p,1.0);
}
