uniform vec4 uBentuk; layout(location=0) in vec4 aP; layout(location=1) in vec4 aQ; out vec2 vU; out vec3 vR; flat out vec3 vL; out float vF;
void main(){
  vec2 q=vec2(gl_VertexID&1,gl_VertexID>>1); vec3 k=aP.xyz-uKam.xyz; float d=length(k); vec3 z=-k/d;
  vec3 kanan=normalize(cross(vec3(0.0,1.0,0.0),z)); vec3 atas=normalize(mix(vec3(0.0,1.0,0.0),cross(z,kanan),0.75));
  vec2 s=(q-0.5)*aP.w*vec2(1.0,0.5*uBentuk.x); vec3 w=aP.xyz+kanan*s.x*aQ.z+atas*s.y; vR=w-uKam.xyz;
  vU=(aQ.xy+mix(vec2(0.004,0.008),vec2(0.996,0.992),q))*vec2(0.5,0.25);
  vL=vec3(dot(uCahaya.xyz,kanan)*aQ.z,dot(uCahaya.xyz,atas),dot(uCahaya.xyz,z));
  vF=smoothstep(aP.w*0.25,aP.w*0.9,d)*(1.0-smoothstep(3900.0,4500.0,max(abs(aP.x),abs(aP.z)))); gl_Position=uVP*vec4(w,1.0);
}
