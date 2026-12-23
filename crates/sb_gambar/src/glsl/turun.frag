uniform sampler2D uA; uniform vec4 uL; in vec2 vU; out vec4 oC;
vec3 ambil(vec2 o){ vec4 c=textureLod(uA,vU+o*uL.xy,0.0); return uL.z>0.5?c.rgb*c.a:c.rgb; }
void main(){ oC=vec4((ambil(vec2(-1.0,-1.0))+ambil(vec2(1.0,-1.0))+ambil(vec2(-1.0,1.0))+ambil(vec2(1.0,1.0)))*0.25,1.0); }
