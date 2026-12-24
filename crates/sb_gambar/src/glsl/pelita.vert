// Pelita terbang dari Blender: satu salinan per pelita, letaknya sudah dihitung oleh cahaya.rs.
layout(location=0) in vec4 aP; layout(location=1) in vec4 aN; layout(location=2) in vec4 aW;
layout(location=4) in vec4 aI; // letak, jari
layout(location=5) in vec4 aJ; // kuat, biru, acak, kerlip
uniform vec4 uKecil, uBesar;
out vec3 vL; out vec3 vN; out vec4 vC; out vec3 vR; out float vP; flat out vec4 vJ;
void main(){
  vec3 l=uKecil.xyz+aP.xyz*uBesar.xyz; l=vec3(l.x,l.y-0.52,l.z)*2.0; vL=l;
  float t=uKam.w, g=aJ.z, h=g*6.2832+t*(g-0.5)*0.25, a=sin(t*0.6+g*60.0)*0.10, b=cos(t*0.47+g*35.0)*0.08;
  mat3 m=mat3(cos(h),0.0,-sin(h),0.0,1.0,0.0,sin(h),0.0,cos(h));
  m=mat3(cos(a),sin(a),0.0,-sin(a),cos(a),0.0,0.0,0.0,1.0)*mat3(1.0,0.0,0.0,0.0,cos(b),sin(b),0.0,-sin(b),cos(b))*m;
  vN=m*aN.xyz; vC=vec4(aW.rgb*aW.rgb,aW.a); vP=max(aN.w,0.0); vJ=aJ;
  vec3 p=aI.xyz+m*l*aI.w; vR=p-uKam.xyz; gl_Position=uVP*vec4(p,1.0);
}
