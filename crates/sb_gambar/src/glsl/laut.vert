layout(location=0) in vec2 aP; out vec3 vW;
void main(){
  vec2 p=aP+uKam.xz; float d=length(aP), k=1.0-smoothstep(60.0,420.0,d), t=uKam.w;
  float y=k*(sin(p.x*0.06+t*1.1)*0.32+sin(p.y*0.09-t*1.4)*0.24); vW=vec3(p.x,y,p.y); gl_Position=uVP*vec4(vW,1.0);
}
