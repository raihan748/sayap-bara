uniform sampler2D uA; in vec2 vU; out vec4 oC;
float t(vec2 o){ return textureLod(uA,vU+o/1024.0,0.0).r; }
void main(){
  vec2 g=vec2(t(vec2(-1.0,0.0))-t(vec2(1.0,0.0)),t(vec2(0.0,-1.0))-t(vec2(0.0,1.0)))*2.6; vec3 n=normalize(vec3(g,1.0));
  oC=vec4(n.xy*0.5+0.5,t(vec2(0.0)),1.0);
}
