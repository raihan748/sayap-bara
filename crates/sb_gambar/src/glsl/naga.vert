layout(location=6) in uvec4 aT; layout(location=7) in vec4 aB;
uniform vec4 uTulang[TULANG]; uniform float uKembung;
#if BAYANG==0
out vec3 vW; out vec3 vN; out vec4 vC; out vec2 vU; flat out float vJ; out float vS;
#endif
void main(){
  uvec4 t=aT*3u;
  vec4 a=uTulang[t.x]*aB.x+uTulang[t.y]*aB.y+uTulang[t.z]*aB.z+uTulang[t.w]*aB.w;
  vec4 b=uTulang[t.x+1u]*aB.x+uTulang[t.y+1u]*aB.y+uTulang[t.z+1u]*aB.z+uTulang[t.w+1u]*aB.w;
  vec4 c=uTulang[t.x+2u]*aB.x+uTulang[t.y+2u]*aB.y+uTulang[t.z+2u]*aB.z+uTulang[t.w+2u]*aB.w;
  vec4 l=vec4(lokal(),1.0); l.y+=max(aN.w,0.0)*uKembung; vec3 w=vec3(dot(a,l),dot(b,l),dot(c,l));
#if BAYANG==1
  gl_Position=uBayangM*vec4(w,1.0);
#else
  vW=w; vN=vec3(dot(a.xyz,aN.xyz),dot(b.xyz,aN.xyz),dot(c.xyz,aN.xyz)); vC=vec4(aW.rgb*aW.rgb,aW.a); vU=aU*uBesar.w; vJ=aP.w-1.0;
  // makin tinggi terbang, makin tidak terkena bayangan bukit
  vec2 uv=petaUV(w.xz); vS=mix(sinarSurya(uv),1.0,smoothstep(30.0,140.0,w.y))*mix(bayangAwan(w.xz),1.0,smoothstep(150.0,420.0,w.y));
  gl_Position=uVP*vec4(w,1.0);
#endif
}
